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
// A felt beater, a short clap and a brushed off-beat provide the room kit.
fn kick(track: &mut Stem, at: f64, velocity: f64) {
    play(track, at, 0.39, velocity, |t| {
        let p = TAU * (50.5 * t + 1.13 * (1. - (-t * 36.).exp()) + 0.24 * (1. - (-t * 105.).exp()));
        let body = p.sin() + 0.20 * (2. * p).sin() * (-t * 25.).exp();
        body.tanh() * (-t * 11.4).exp() * gate(t, 0.39, 0.0025, 0.058)
    });
}
fn clap(track: &mut Stem, at: f64, level: f64, seed: u32) {
    let mut noise = Noise(seed);
    let mut silk = 0.;
    let mut base = 0.;
    play(track, at, 0.22, level, |t| {
        silk += 0.43 * (noise.next() - silk);
        base += 0.12 * (silk - base);
        let hands = (-t * 26.).exp()
            + 0.66 * (-(t - 0.017).abs() * 140.).exp()
            + 0.37 * (-(t - 0.030).abs() * 143.).exp();
        let palm = (TAU * 179. * t).sin() * (-t * 31.).exp()
            + 0.28 * (TAU * 391. * t).sin() * (-t * 45.).exp();
        (0.63 * palm + 1.32 * (silk - base) * hands) * gate(t, 0.22, 0.0014, 0.04)
    });
}
fn brush(track: &mut Stem, at: f64, len: f64, level: f64, seed: u32) {
    let mut noise = Noise(seed);
    let mut air = 0.;
    let mut mid = 0.;
    let mut fabric = 0.;
    play(track, at, len, level, |t| {
        air += 0.53 * (noise.next() - air);
        mid += 0.25 * (air - mid);
        fabric += 0.56 * ((air - mid) - fabric);
        fabric * (-t * 3. / len).exp() * gate(t, len, 0.012, 0.032)
    });
}
fn bass(track: &mut Stem, at: f64, note: i32, len: f64, level: f64, slide: bool) {
    let f = freq(note);
    play(track, at, len, level, |t| {
        let p = TAU
            * f
            * (t + if slide {
                0.0038 * (1. - (-t * 23.).exp())
            } else {
                0.
            });
        let pick = (-t * 8.).exp();
        let body = p.sin()
            + (0.28 + 0.12 * pick) * (2.002 * p).sin()
            + 0.19 * (3.003 * p).sin()
            + 0.09 * pick * (4.008 * p).sin();
        (1.14 * body).tanh() * (0.66 + 0.34 * pick) * gate(t, len, 0.007, 0.043)
    });
}

// Model the plucking hand and pickup separately. Their positions cancel different
// harmonics on each string; the fretting hand damps the chord at the end of a chop.
fn guitar_string(track: &mut Stem, at: f64, note: i32, len: f64, level: f64, string: usize) {
    let f = freq(note);
    let pick = 0.22 + 0.035 * string as f64;
    let pickup = 0.36 - 0.019 * string as f64;
    let mut gains = [0.; 8];
    for (i, g) in gains.iter_mut().enumerate() {
        let h = (i + 1) as f64;
        *g = (0.5 * TAU * h * pick).sin() * (0.5 * TAU * h * pickup).sin() / h.powf(1.38);
    }
    let mut lp = 0.;
    play(track, at, len, level, |t| {
        let phase = TAU * f * t;
        let mut v = 0.;
        for (i, g) in gains.iter().enumerate() {
            let h = (i + 1) as f64;
            v += g * (phase * h * (1. + 0.00006 * h * h)).sin() * (-t * (2.2 + 1.5 * h)).exp();
        }
        lp += 0.36 * (v - lp);
        1.7 * lp * gate(t, len, 0.0038, 0.047)
    });
}
fn strum(track: &mut Stem, at: f64, chord: &[i32; 4], len: f64, level: f64, up: bool) {
    for (i, &note) in chord.iter().enumerate() {
        let order = if up { 3 - i } else { i };
        guitar_string(
            track,
            at + order as f64 * 0.0058,
            note,
            len,
            level * (1. - 0.06 * i as f64),
            i,
        );
    }
}
// Soft lower-register electric keys. The gentle tuning spread and damped
// third harmonic give a little amplifier colour without a bell-like attack.
fn keyboard(track: &mut Stem, at: f64, note: i32, len: f64, level: f64) {
    let f = freq(note);
    let mut lp = 0.;
    play(track, at, len, level, |t| {
        let p = TAU * f * t + 0.037 * (TAU * 3.9 * t).sin();
        let front = (-t * 6.8).exp();
        let core = 0.67 * p.sin()
            + 0.36 * (p * 1.0019 + 0.21).sin()
            + (0.21 + 0.08 * front) * (p * 2.002 + 0.2).sin()
            + 0.17 * (p * 3.004 + 0.32).sin()
            + 0.045 * front * (p * 4.009).sin();
        lp += 0.22 * (core - lp);
        lp * (0.48 + 0.52 * (-t * 2.6).exp()) * gate(t, len, 0.026, 0.14)
    });
}
fn velvet(track: &mut Stem, at: f64, n: i32, len: f64, level: f64) {
    let f = freq(n);
    play(track, at, len, level, |t| {
        let p = TAU * f * t;
        let chorused = 0.60 * (p + 0.09 * (TAU * 0.64 * t).sin()).sin()
            + 0.32 * (p * 0.9981).sin()
            + 0.33 * (p * 1.0028).sin();
        (chorused + 0.18 * (2. * p).sin() + 0.08 * (3. * p).sin()) * gate(t, len, 0.32, 0.45)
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
        keyboard(
            track,
            start + f64::from(t),
            n - 12,
            lengths[i] + 0.10,
            level * v,
        );
    }
}
fn arrangement() -> Stem {
    let mut lead = stem();
    let mut guitars = stem();
    let mut rhythm = stem();
    let mut low = stem();
    let mut strings = stem();
    // Am9 / D13 / Gmaj9 / Cmaj9. Independent bass and guitar motion gives the
    // loop its lift; the root returns on the following downbeat.
    let voicings = [
        [55, 59, 60, 64],
        [54, 59, 60, 64],
        [54, 57, 59, 62],
        [52, 55, 59, 62],
    ];
    let roots = [45, 38, 43, 36];
    for bar in 0..62 {
        let at = bar as f64 * 2.;
        let intro = bar < 2;
        let breakbeat = (13..17).contains(&bar);
        let lift = (19..25).contains(&bar) || (46..50).contains(&bar);
        let reprise = (56..62).contains(&bar);
        let groove = if intro {
            0.78
        } else if breakbeat {
            0.50
        } else {
            0.94
        };
        let chord_id = (bar / 2) % 4;
        let root = roots[chord_id];
        let chord = voicings[chord_id];
        // Straight quarter-note kick. The upbeats lean a few milliseconds late.
        for beat in 0..4 {
            kick(
                &mut rhythm,
                at + beat as f64 * 0.5,
                groove * [0.94, 0.82, 0.89, 0.82][beat],
            );
            if beat % 2 == 1 && !breakbeat {
                clap(
                    &mut rhythm,
                    at + beat as f64 * 0.5 + 0.012,
                    0.46 * groove,
                    1739 + bar as u32 * 4 + beat as u32,
                );
            }
            if !breakbeat {
                brush(
                    &mut rhythm,
                    at + beat as f64 * 0.5 + 0.257,
                    if beat == 3 { 0.16 } else { 0.109 },
                    if intro { 0.13 } else { 0.21 },
                    1123 + bar as u32 * 32 + beat as u32,
                );
            }
        }
        if breakbeat {
            strum(&mut guitars, at + 0.262, &chord, 0.68, 0.21, false);
            bass(&mut low, at + 0.115, root, 1.22, 0.44, false);
        } else {
            // Alternating up-/downstrokes and short ghost strokes: one fretting
            // hand releases the whole chord for the crisp disco articulation.
            let stroke_level = if intro { 0.12 } else { 0.275 };
            for (off, len, vel, up) in [
                (0.262, 0.19, 1., true),
                (0.639, 0.105, 0.56, false),
                (0.864, 0.102, 0.66, true),
                (1.262, 0.20, 0.92, true),
                (1.761, 0.14, 0.84, true),
            ] {
                strum(&mut guitars, at + off, &chord, len, stroke_level * vel, up);
            }
            if !intro {
                let approach = if bar % 2 == 0 {
                    root + 7
                } else {
                    roots[((bar + 1) / 2) % 4] - 1
                };
                for (off, n, len, v) in [
                    (0.018, root, 0.35, 1.),
                    (0.39, root + 12, 0.125, 0.57),
                    (0.655, root + 7, 0.22, 0.78),
                    (0.924, root, 0.26, 0.89),
                    (1.274, root + 12, 0.20, 0.88),
                    (1.61, root + 7, 0.16, 0.65),
                    (1.815, approach, 0.156, 0.66),
                ] {
                    bass(&mut low, at + off, n, len, 0.56 * v, off > 1.8);
                }
            } else if bar == 1 {
                bass(&mut low, at + 0.52, root, 0.86, 0.35, false);
            }
        }
        if bar % 2 == 0 && !intro {
            for n in [chord[0] - 12, chord[1], chord[3]] {
                velvet(
                    &mut strings,
                    at,
                    n,
                    3.98,
                    if lift || reprise { 0.067 } else { 0.043 },
                );
            }
        }
        if lift || reprise {
            // Answer the chop with an occasional short legato counterline well
            // below the lead. It opens the filter section without adding noise.
            for (offset, n) in [(0.518, chord[1]), (1.531, chord[2])] {
                keyboard(&mut strings, at + offset, n, 0.33, 0.065);
            }
        }
    }
    for (start, count, level, variant) in [
        (0., 16, 0.43, 0),
        (16., 12, 0.35, 1),
        (32., 16, 0.30, 2),
        (48., 8, 0.36, 1),
        (56., 16, 0.40, 0),
        (72., 16, 0.35, 1),
        (88., 16, 0.36, 2),
        (104., 16, 0.39, 0),
        (120., 4, 0.39, 0),
    ] {
        hook(&mut lead, start, count, level, variant);
    }
    kick(&mut rhythm, 124., 0.88);
    bass(&mut low, 124., 45, 1.64, 0.52, false);
    strum(&mut guitars, 124.032, &voicings[0], 1.76, 0.30, false);
    for n in [48, 55, 59, 64] {
        velvet(&mut strings, 124., n, 2.77, 0.079);
    }
    keyboard(&mut lead, 124.06, 57, 1.65, 0.34);
    delay(&mut guitars, 0.046, 0.10);
    delay(&mut guitars, 0.1875, 0.073);
    delay(&mut lead, 0.094, 0.115);
    delay(&mut lead, 0.375, 0.082);
    delay(&mut rhythm, 0.031, 0.026);
    let mut previous_guitar = 0f32;
    let mut after_amp = 0f32;
    for i in 0..lead.len() {
        let t = i as f64 / RATE as f64;
        let beat = t % 0.5;
        let recovery = 1. - 0.21 * (-beat * 12.).exp();
        // Slow sweep across the chopped guitar's low mids, like opening a
        // sampled record on a mixer. Smooth both sides of the simulated amplifier.
        let cutoff = 1550. + 650. * (TAU * t / 16. - 0.8).sin() + 250. * (TAU * t / 7.).sin();
        let alpha = (1. - (-TAU * cutoff / RATE as f64).exp()) as f32;
        previous_guitar += alpha * (guitars[i] - previous_guitar);
        after_amp += 0.52 * (previous_guitar - after_amp);
        let bed = after_amp + strings[i] + lead[i];
        let mix = bed * recovery as f32 + low[i] * (0.86 + 0.14 * recovery as f32) + rhythm[i];
        lead[i] = 0.90 * (1.34 * mix).tanh();
    }
    lead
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
