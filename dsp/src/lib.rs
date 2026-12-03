use rustfft::{num_complex::Complex32, FftPlanner};
use wasm_bindgen::prelude::*;

pub const BANDS: usize = 81;
fn power(samples: &[f32]) -> f32 {
    samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32
}

// Magnitude ratios cancel the logarithmic sweep's unequal energy per octave.
// Relative levels include the microphone and speaker responses.
#[wasm_bindgen]
pub struct Sweep {
    levels: Vec<f32>,
    pub correlation: f32,
    pub decay_seconds: Option<f32>,
}
#[wasm_bindgen]
impl Sweep {
    pub fn levels(&self) -> Vec<f32> {
        self.levels.clone()
    }
}

// Fit the -5 to -25 dB portion of a backward-integrated impulse response.
fn decay_time(impulse: &[Complex32], rate: usize) -> Option<f32> {
    let block = rate / 200;
    let mut energy: Vec<f64> = impulse
        .chunks_exact(block)
        .map(|part| part.iter().map(|x| (x.re as f64).powi(2)).sum())
        .collect();
    if energy.len() < 60 {
        return None;
    }
    let noise = energy[energy.len() - 20..].iter().sum::<f64>() / 20.;
    let total = energy.iter().sum::<f64>();
    if total <= 0. || noise * energy.len() as f64 > total * 0.0003 {
        return None;
    }
    let mut sum = 0.;
    for e in energy.iter_mut().rev() {
        sum += *e;
        *e = 10. * (sum / total).log10();
    }
    let start = energy.iter().position(|v| *v <= -5.)?;
    let end = energy.iter().position(|v| *v <= -25.)?;
    if end < start + 6 || end + 20 >= energy.len() {
        return None;
    }
    let points = &energy[start..=end];
    let center = (points.len() - 1) as f64 / 2.;
    let mean = points.iter().sum::<f64>() / points.len() as f64;
    let (mut xx, mut xy, mut yy) = (0., 0., 0.);
    for (i, v) in points.iter().enumerate() {
        let x = i as f64 - center;
        xx += x * x;
        xy += x * (v - mean);
        yy += (v - mean).powi(2);
    }
    if !xy.is_finite() || !yy.is_finite() || xy >= 0. || xy * xy < 0.98 * xx * yy {
        return None;
    }
    Some((-60. * xx / xy * block as f64 / rate as f64) as f32)
}

fn response(mic: &[f32], reference: &[f32], rate: usize) -> Result<Sweep, &'static str> {
    if !(22050..=192000).contains(&rate)
        || reference.len() < rate
        || mic.len() < reference.len() + rate / 3
        || mic.len() > rate * 10
    {
        return Err("Incomplete capture. Keep the tab active and repeat the sweep.");
    }
    if mic.iter().any(|s| !s.is_finite() || s.abs() >= 0.985) {
        return Err("Input clipped. Lower the speaker or microphone level and try again.");
    }
    let noise = power(&mic[..rate / 4]);
    let signal = power(&mic[rate / 3..]);
    if signal < 1e-8 || signal < noise * 16.0 {
        return Err(
            "The sweep was too quiet relative to the room. Check the microphone and retry.",
        );
    }
    let size = (mic.len() + reference.len()).next_power_of_two();
    let mut planner = FftPlanner::new();
    let fft = planner.plan_fft_forward(size);
    let spectrum = |samples: &[f32]| {
        let mut data = vec![Complex32::default(); size];
        for (bin, s) in data.iter_mut().zip(samples) {
            bin.re = *s;
        }
        fft.process(&mut data);
        data
    };
    let input = spectrum(mic);
    let source = spectrum(reference);
    let mut cross: Vec<_> = input
        .iter()
        .zip(&source)
        .map(|(a, b)| a * b.conj())
        .collect();
    planner.plan_fft_inverse(size).process(&mut cross);
    let max_corr = cross[..mic.len() - reference.len() + 1]
        .iter()
        .map(|c| c.re.abs())
        .fold(0., f32::max);
    let energy = (power(mic) * mic.len() as f32 * power(reference) * reference.len() as f32).sqrt();
    let correlation = (max_corr / (size as f32 * energy.max(1e-12))).min(1.0);
    if correlation < 0.10 {
        return Err(
            "The microphone did not clearly pick up the test sweep. Check the selected input.",
        );
    }
    let mut levels = Vec::with_capacity(BANDS);
    for i in 0..BANDS {
        let f = 40. * 2f32.powf(i as f32 / 10.);
        let bin = f * size as f32 / rate as f32;
        let lo = (bin / 2f32.powf(1. / 6.)).round() as usize;
        let hi = ((bin * 2f32.powf(1. / 6.)).round() as usize).min(size / 2);
        let sum = |bins: &[Complex32]| bins[lo..=hi].iter().map(|c| c.norm_sqr()).sum::<f32>();
        levels.push(10. * (sum(&input).max(1e-12) / sum(&source).max(1e-12)).log10());
    }
    let mut mid = levels[36..=56].to_vec();
    mid.sort_by(f32::total_cmp);
    let baseline = mid[mid.len() / 2];
    levels.iter_mut().for_each(|v| *v -= baseline);
    let available = mic.len() - reference.len();
    let direct = cross[..=available]
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| a.re.abs().total_cmp(&b.re.abs()))
        .unwrap()
        .0;
    let floor = source.iter().map(|v| v.norm_sqr()).fold(0., f32::max) * 1e-6;
    for (i, bin) in cross.iter_mut().enumerate() {
        let hz = i.min(size - i) as f32 * rate as f32 / size as f32;
        // Taper the band edges to limit ringing from the analysis filter.
        let taper = ((hz - 200.) / 100.).clamp(0., 1.) * ((4500. - hz) / 500.).clamp(0., 1.);
        *bin = input[i] * source[i].conj() * (taper / (source[i].norm_sqr() + floor));
    }
    planner.plan_fft_inverse(size).process(&mut cross);
    let decay_seconds = decay_time(&cross[direct..available], rate);
    Ok(Sweep {
        levels,
        correlation,
        decay_seconds,
    })
}

#[wasm_bindgen]
pub fn analyze(mic: &[f32], reference: &[f32], rate: usize) -> Result<Sweep, JsValue> {
    response(mic, reference, rate).map_err(JsValue::from_str)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> (usize, Vec<f32>, Vec<f32>) {
        let rate = 24000;
        let reference: Vec<_> = (0..rate)
            .map(|i| (25.0 * ((i as f32 / rate as f32 * 6.).exp() - 1.)).sin() * 0.1)
            .collect();
        let mut mic = vec![0.; rate / 2];
        mic.extend(reference.iter().map(|x| x * 0.5));
        (rate, reference, mic)
    }
    #[test]
    fn delayed_flat_room() {
        let (r, s, m) = fixture();
        let result = response(&m, &s, r).unwrap();
        assert!(result.correlation > 0.99);
        assert!(result.levels.iter().all(|v| v.abs() < 0.01));
    }
    #[test]
    fn recovers_decay_from_reverberant_sweep() {
        let (rate, reference, _) = fixture();
        let mut mic = vec![0.; rate * 3];
        let offset = rate / 2;
        for tap in 0..180 {
            let delay = tap * 97;
            let seconds = delay as f32 / rate as f32;
            let gain =
                0.07 * 10f32.powf(-3. * seconds / 0.55) * if tap % 3 == 0 { 1. } else { -1. };
            for (dst, s) in mic[offset + delay..].iter_mut().zip(&reference) {
                *dst += s * gain;
            }
        }
        let estimate = response(&mic, &reference, rate)
            .unwrap()
            .decay_seconds
            .unwrap();
        assert!((estimate - 0.55).abs() < 0.06, "estimated {estimate}");
    }
    #[test]
    fn withholds_decay_for_silence_noise_and_single_reflections() {
        let rate = 24000;
        let mut ir = vec![Complex32::default(); rate];
        assert!(decay_time(&ir, rate).is_none());
        ir[0].re = 1.;
        ir[rate / 10].re = 0.4;
        assert!(decay_time(&ir, rate).is_none());
        for v in &mut ir {
            v.re += 0.01
        }
        assert!(decay_time(&ir, rate).is_none());
    }
    #[test]
    fn rejects_bad_captures() {
        let (r, s, mut m) = fixture();
        m[0] = 1.;
        assert!(response(&m, &s, r).is_err());
        m.fill(0.);
        assert!(response(&m, &s, r).is_err());
        assert!(response(&[], &s, r).is_err());
    }
}
