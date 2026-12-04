// Three Lights. Original electronic instrumental, composed for Roomform.
// From roomform-film: rustc -O tools/compose.rs -o /tmp/compose-three-lights
// and run the compiled program. The WAV contains one continuous 128s performance.
mod motif;
use std::{
    f64::consts::TAU,
    fs::File,
    io::{self, BufWriter, Write},
};

const RATE: usize = 32_000;
const SECONDS: usize = 128;
type Stem = Vec<f32>;
fn stem() -> Stem {
    vec![0.; RATE * SECONDS]
}
fn freq(key: i32) -> f64 {
    440. * 2f64.powf((key - 69) as f64 / 12.)
}
fn gate(t: f64, len: f64, attack: f64, release: f64) -> f64 {
    (t / attack).clamp(0., 1.) * ((len - t) / release).clamp(0., 1.)
}
fn play(track: &mut Stem, at: f64, len: f64, level: f64, mut synth: impl FnMut(f64) -> f64) {
    let start = (at * RATE as f64).round() as usize;
    for (i, s) in track
        .iter_mut()
        .skip(start)
        .take((len * RATE as f64).round() as usize)
        .enumerate()
    {
        *s += (level * synth(i as f64 / RATE as f64)) as f32;
    }
}
struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f64 / u32::MAX as f64) * 2. - 1.
    }
}
fn kick(track: &mut Stem, at: f64, velocity: f64) {
    play(track, at, 0.42, velocity, |t| {
        let p = TAU * (49. * t + 1.6 * (1. - (-t * 45.).exp()) + 0.38 * (1. - (-t * 150.).exp()));
        (p.sin() * (-t * 12.).exp() + 0.16 * (p * 1.7).sin() * (-t * 60.).exp())
            * gate(t, 0.42, 0.0015, 0.05)
    });
}
fn rim(track: &mut Stem, at: f64, v: f64, seed: u32) {
    let mut noise = Noise(seed);
    let mut last = 0.;
    play(track, at, 0.22, v, |t| {
        let n = noise.next();
        let h = n - 0.64 * last;
        last = n;
        let hand = (-t * 37.).exp()
            + 0.7 * (-(t - 0.014).abs() * 185.).exp()
            + 0.35 * (-(t - 0.028).abs() * 130.).exp();
        let stick = 0.76 * (TAU * t * 218.).sin() * (-t * 28.).exp()
            + 0.38 * (TAU * t * 846.).sin() * (-t * 72.).exp();
        (0.66 * h * hand + stick) * gate(t, 0.22, 0.0007, 0.03)
    });
}
fn hat(track: &mut Stem, at: f64, long: bool, v: f64, seed: u32) {
    let mut rng = Noise(seed);
    let mut last = 0.;
    let len = if long { 0.25 } else { 0.079 };
    play(track, at, len, v, |t| {
        let n = rng.next();
        let high = n - last;
        last = n;
        let metal = (TAU * 4417. * t).sin() * (TAU * 2689. * t).sin()
            + 0.35 * (TAU * 6983. * t).sin() * (TAU * 3197. * t).sin();
        (0.61 * high + 0.26 * metal)
            * (-t * if long { 16. } else { 57. }).exp()
            * gate(t, len, 0.002, 0.019)
    });
}
fn bass(track: &mut Stem, at: f64, key: i32, len: f64, v: f64, slide: bool) {
    let f = freq(key);
    play(track, at, len, v, |t| {
        let p = TAU
            * f
            * (t + if slide {
                0.011 * (1. - (-t * 25.).exp())
            } else {
                0.
            });
        let pick = (-t * 10.).exp();
        let body = p.sin()
            + 0.42 * (2. * p).sin()
            + 0.18 * (3. * p + 0.12).sin()
            + pick * 0.23 * (4. * p).sin();
        (body * 1.2).tanh() * (0.62 + 0.38 * pick) * gate(t, len, 0.009, 0.074)
    });
}
fn epiano(track: &mut Stem, at: f64, key: i32, len: f64, v: f64) {
    let f = freq(key);
    let phase = (key % 5) as f64 * 0.071;
    play(track, at, len, v, |t| {
        let p = TAU * f * t;
        let tine = (p + 1.09 * (-t * 5.8).exp() * (p * 2.002 + phase).sin()).sin();
        let bell = (p * 2.006 + 0.43 * (p * 3.98).sin()).sin();
        (tine * (0.4 + 0.6 * (-t * 2.6).exp()) + 0.27 * bell * (-t * 4.).exp())
            * gate(t, len, 0.012, 0.19)
    });
}
// The lead has a mallet attack and a reed-like sustained body: enough energy
// near 900 Hz to expose the demo resonance on small speakers.
fn lantern(track: &mut Stem, at: f64, key: i32, len: f64, v: f64) {
    let f = freq(key);
    play(track, at, len, v, |t| {
        let vib = (TAU * 4.8 * t).sin() * (1. - (-t * 2.1).exp());
        let p = TAU * f * t + 0.14 * vib;
        let snap = (-t * 12.).exp();
        let body = 0.69 * p.sin()
            + 0.46 * (2. * p + 0.24).sin()
            + 0.20 * (3. * p + 0.31).sin()
            + 0.09 * (4. * p - 0.2).sin()
            + 0.047 * (6. * p).sin();
        let tine = (p * 3.014 + (p * 1.995).sin() * 1.8 * snap).sin();
        let buzz = (p * 8.01).sin() + 0.43 * (p * 10.99).sin();
        (body * (0.61 + 0.39 * (-t * 2.7).exp())
            + 0.21 * tine * snap
            + 0.11 * buzz * (-t * 5.).exp())
            * gate(t, len, 0.0045, 0.110)
    });
}
fn pad(track: &mut Stem, at: f64, key: i32, len: f64, v: f64) {
    let f = freq(key);
    play(track, at, len, v, |t| {
        let p = TAU * f * t;
        let swell = (0.80 + 0.20 * (TAU * 0.53 * t).cos()) * (1. - (-t * 4.).exp());
        (p.sin() + 0.5 * (1.0018 * p).sin() + 0.15 * (2. * p).sin())
            * swell
            * gate(t, len, 0.14, 0.48)
    });
}
fn delay(track: &mut Stem, seconds: f64, gain: f32) {
    let offset = (RATE as f64 * seconds) as usize;
    for i in (offset..track.len()).rev() {
        track[i] += gain * track[i - offset];
    }
}
fn hook(track: &mut Stem, start: f64, count: usize, level: f64, variant: usize) {
    let notes = [
        69, 72, 76, 74, 72, 67, 69, 67, 69, 72, 76, 79, 77, 76, 72, 69,
    ];
    let lengths = [
        0.58, 0.74, 0.96, 0.48, 0.72, 0.43, 0.75, 0.28, 0.57, 0.78, 1.08, 0.39, 0.91, 0.42, 0.63,
        0.57,
    ];
    for (i, &t) in motif::GUIDED_ONSETS.iter().enumerate().take(count) {
        let n = match (variant, i) {
            (1, 3) => 67,
            (1, 10) => 74,
            (2, 11) => 72,
            (2, 13) => 67,
            _ => notes[i],
        };
        let v = [1., 0.83, 0.96, 0.69][i % 4];
        lantern(track, start + f64::from(t), n, lengths[i], level * v);
    }
}
fn arrangement() -> Stem {
    let mut leads = stem();
    let mut keys = stem();
    let mut rhythm = stem();
    let mut low = stem();
    // Guitar-width electric-piano voicings. The fifth chord is the home cadence.
    let chords = [
        [53, 60, 64, 69],
        [53, 57, 62, 69],
        [53, 58, 62, 69],
        [52, 57, 62, 67],
        [50, 57, 60, 65],
    ];
    let roots = [38, 34, 43, 33, 38];
    for bar in 0..64 {
        let at = bar as f64 * 2.;
        let end = bar >= 62;
        let suspended = (13..17).contains(&bar);
        let pickup = (25..28).contains(&bar);
        let open = bar < 2;
        let voice = if end { 4 } else { (bar / 2) % 4 };
        let chord = chords[voice];
        let root = roots[voice];
        let energy = if open {
            0.52
        } else if suspended {
            0.22
        } else if pickup {
            0.64
        } else if (19..25).contains(&bar) {
            0.94
        } else {
            0.83
        };
        // Half-time pocket with a slightly late handclap and occasional ghost kick.
        if !end {
            for (off, vel) in [(0., 1.), (0.778, 0.54), (1.51, 0.78)] {
                if open && off != 0. || suspended && off != 0. {
                    continue;
                }
                kick(&mut rhythm, at + off, 0.9 * vel * energy);
            }
            if !suspended {
                rim(
                    &mut rhythm,
                    at + 1.018,
                    0.55 * energy,
                    3469 + bar as u32 * 7,
                );
                if bar % 4 == 3 {
                    rim(&mut rhythm, at + 1.783, 0.18 * energy, 723 + bar as u32);
                }
                for n in 0..8 {
                    if open && n % 2 == 1 {
                        continue;
                    }
                    let swing = if n % 2 == 1 { 0.021 } else { 0. };
                    hat(
                        &mut rhythm,
                        at + n as f64 * 0.25 + swing,
                        n == 7 && bar % 2 == 1,
                        energy * if n % 2 == 0 { 0.119 } else { 0.083 },
                        8991 + bar as u32 * 32 + n,
                    );
                }
            }
        }
        if !open && !end {
            bass(
                &mut low,
                at,
                root,
                if suspended { 1.72 } else { 0.71 },
                0.66 * energy,
                false,
            );
            if !suspended {
                bass(&mut low, at + 0.843, root + 12, 0.23, 0.35 * energy, false);
                bass(
                    &mut low,
                    at + 1.26,
                    if bar % 2 == 0 { root + 7 } else { root },
                    0.57,
                    0.50 * energy,
                    true,
                );
            }
        }
        if !open && !end {
            let gain = if suspended { 0.058 } else { 0.083 };
            for (i, n) in chord.iter().enumerate() {
                epiano(
                    &mut keys,
                    at + 0.031 + i as f64 * 0.009,
                    *n,
                    if suspended { 1.66 } else { 0.87 },
                    gain,
                );
                if !suspended && bar % 2 == 1 {
                    epiano(
                        &mut keys,
                        at + 1.284 + i as f64 * 0.007,
                        *n + 12,
                        0.37,
                        gain * 0.61,
                    );
                }
            }
        }
        if !open && (bar % 2 == 0 || end) {
            for n in [chord[0], chord[1] + 12] {
                pad(
                    &mut keys,
                    at,
                    n,
                    if end { 1.8 } else { 3.8 },
                    if suspended { 0.036 } else { 0.026 },
                );
            }
        }
        if (19..25).contains(&bar) || (45..49).contains(&bar) {
            // Small electronic counterline for the calibration / settings machine.
            for i in 0..8 {
                let n = chord[[0, 2, 1, 3, 1, 2, 0, 1][i]];
                epiano(&mut keys, at + i as f64 * 0.25, n + 12, 0.17, 0.079);
            }
        }
    }
    for (start, count, vol, variant) in [
        (0., 16, 0.49, 0),
        (16., 12, 0.41, 1),
        (32., 16, 0.34, 2),
        (48., 8, 0.38, 1),
        (56., 16, 0.53, 0),
        (72., 16, 0.41, 1),
        (88., 16, 0.44, 2),
        (104., 16, 0.48, 0),
        (120., 4, 0.50, 0),
    ] {
        hook(&mut leads, start, count, vol, variant);
    }
    // The final answer resolves the three-note question on D rather than looping.
    kick(&mut rhythm, 124., 0.69);
    bass(&mut low, 124., 38, 2.4, 0.45, false);
    for (i, n) in [50, 57, 60, 65, 69, 76].iter().enumerate() {
        epiano(&mut keys, 124. + i as f64 * 0.035, *n, 2.65, 0.12);
    }
    lantern(&mut leads, 124., 74, 2.08, 0.48);
    delay(&mut leads, 0.375, 0.13);
    delay(&mut leads, 0.071, 0.061);
    delay(&mut keys, 0.1875, 0.14);
    delay(&mut keys, 0.054, 0.085);
    delay(&mut rhythm, 0.043, 0.039);
    for i in 0..leads.len() {
        let v = (leads[i] + keys[i] + rhythm[i] + low[i]) * 1.39;
        leads[i] = 0.91 * v.tanh();
    }
    leads
}
fn main() -> io::Result<()> {
    let samples = arrangement();
    let mut out = BufWriter::new(File::create("media/three-lights.wav")?);
    let size = (samples.len() * 2) as u32;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + size).to_le_bytes())?;
    out.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0")?;
    out.write_all(&(RATE as u32).to_le_bytes())?;
    out.write_all(&((RATE * 2) as u32).to_le_bytes())?;
    out.write_all(b"\x02\0\x10\0data")?;
    out.write_all(&size.to_le_bytes())?;
    for s in samples {
        out.write_all(&((s * 32767.).round() as i16).to_le_bytes())?;
    }
    Ok(())
}
