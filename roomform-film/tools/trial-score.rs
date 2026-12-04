// Original score for The People vs the Room. Run from roomform-film:
// rustc -O tools/trial-score.rs -o /tmp/trial-score && /tmp/trial-score
use std::{
    f64::consts::TAU,
    fs::File,
    io::{self, BufWriter, Write},
};
const RATE: usize = 44100;
type Mix = Vec<[f64; 2]>;

struct Noise(u32);
impl Noise {
    fn next(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0 as f64 / u32::MAX as f64 * 2. - 1.
    }
}
fn mix(seconds: f64) -> Mix {
    vec![[0.; 2]; (seconds * RATE as f64).round() as usize]
}
fn hz(note: i32) -> f64 {
    440. * 2f64.powf((note - 69) as f64 / 12.)
}
fn env(t: f64, duration: f64, attack: f64, release: f64) -> f64 {
    (t / attack).clamp(0., 1.) * ((duration - t) / release).clamp(0., 1.)
}
fn sound(
    m: &mut Mix,
    start: f64,
    len: f64,
    vol: f64,
    pan: f64,
    mut oscillator: impl FnMut(f64) -> f64,
) {
    let at = (start * RATE as f64).round() as usize;
    let gains = [
        ((1. - pan) / 2.).sqrt() * vol,
        ((1. + pan) / 2.).sqrt() * vol,
    ];
    for (i, sample) in m
        .iter_mut()
        .skip(at)
        .take((len * RATE as f64) as usize)
        .enumerate()
    {
        let v = oscillator(i as f64 / RATE as f64);
        for ch in 0..2 {
            sample[ch] += v * gains[ch];
        }
    }
}
fn kick(m: &mut Mix, at: f64, vol: f64) {
    sound(m, at, 0.34, vol, 0., |t| {
        let phase = TAU * (47. * t + 3.1 * (1. - (-t * 35.).exp()));
        (phase.sin() * (-t * 14.).exp() + 0.17 * (TAU * 1350. * t).sin() * (-t * 160.).exp())
            * env(t, 0.34, 0.001, 0.04)
    });
}
fn snare(m: &mut Mix, at: f64, vol: f64, seed: u32) {
    let mut noise = Noise(seed);
    let mut prev = 0.;
    sound(m, at, 0.24, vol, 0.05, |t| {
        let n = noise.next();
        let h = n - 0.65 * prev;
        prev = n;
        let snap = (-t * 31.).exp()
            + 0.55 * (-(t - 0.016).abs() * 140.).exp()
            + 0.4 * (-(t - 0.030).abs() * 130.).exp();
        (0.63 * h * snap
            + (TAU * (173. * t + 0.55 * (1. - (-t * 62.).exp()))).sin() * (-t * 26.).exp())
            * env(t, 0.24, 0.001, 0.02)
    });
}
fn hat(m: &mut Mix, at: f64, vol: f64, open: bool, seed: u32) {
    let mut rng = Noise(seed);
    let mut last = 0.;
    let len = if open { 0.24 } else { 0.072 };
    sound(m, at, len, vol, if open { -0.42 } else { 0.36 }, |t| {
        let n = rng.next();
        let h = n - last;
        last = n;
        (h * 0.68 + 0.12 * ((TAU * t * 4217.).sin() * (TAU * t * 3701.).sin()).signum())
            * (-t * if open { 15. } else { 64. }).exp()
            * env(t, len, 0.001, 0.016)
    });
}
#[derive(Clone, Copy)]
enum Voice {
    Bass,
    Clav,
    Horn,
    Pizz,
    Bell,
    Siren,
}
fn note(m: &mut Mix, at: f64, midi: i32, len: f64, vol: f64, pan: f64, voice: Voice) {
    let f = hz(midi);
    sound(m, at, len, vol, pan, |t| {
        let phase = TAU * f * t;
        let wave = match voice {
            Voice::Bass => {
                (phase.sin()
                    + 0.49 * (2. * phase).sin()
                    + 0.15 * (3. * phase).sin() * (-t * 7.).exp())
                .tanh()
                    * (0.6 + 0.4 * (-t * 9.).exp())
            }
            Voice::Clav => {
                (phase + 2.7 * (-t * 16.).exp() * (phase * 2.).sin()).sin() * (-t * 10.).exp()
            }
            Voice::Pizz => {
                ((phase + 1.1 * (phase * 2.).sin() * (-t * 9.).exp()).sin()
                    + 0.35 * (2.004 * phase).sin())
                    * (-t * 6.8).exp()
            }
            Voice::Horn => {
                let p = phase + 0.018 * f * (TAU * 5.5 * t).sin() * t.min(0.35);
                ((p.sin() + 0.5 * (2. * p).sin() + 0.28 * (3. * p).sin() + 0.12 * (5. * p).sin())
                    * 1.35)
                    .tanh()
                    * (0.65 + 0.35 * (-t * 8.).exp())
            }
            Voice::Bell => {
                ((phase + 1.6 * (phase * 2.39).sin() * (-t * 4.).exp()).sin()
                    + 0.19 * (phase * 3.01).sin())
                    * (-t * 3.).exp()
            }
            Voice::Siren => (phase + 2.4 * (t * TAU * 3.).sin()).sin() * (-t * 2.).exp(),
        };
        wave * env(
            t,
            len,
            if matches!(voice, Voice::Horn) {
                0.026
            } else {
                0.003
            },
            if matches!(voice, Voice::Horn) {
                0.065
            } else {
                0.026
            },
        )
    });
}
fn guitar(m: &mut Mix, at: f64, notes: &[i32], len: f64, vol: f64) {
    for (i, &n) in notes.iter().enumerate() {
        note(
            m,
            at + i as f64 * 0.004,
            n,
            len,
            vol,
            0.19 + i as f64 * 0.14,
            Voice::Clav,
        );
    }
}
fn brass(m: &mut Mix, at: f64, root: i32, len: f64, vol: f64) {
    for (offset, pan, delay) in [(0, -0.43, 0.), (7, 0.4, 0.009), (12, -0.08, 0.018)] {
        note(m, at + delay, root + offset, len, vol, pan, Voice::Horn);
    }
}
fn groove(m: &mut Mix, start: f64, bars: usize, beat: f64, level: f64) {
    for bar in 0..bars {
        let b = start + bar as f64 * 4. * beat;
        for (off, amp) in [(0., 1.), (1.75, 0.65), (2.5, 0.83)] {
            kick(m, b + off * beat, 0.73 * amp * level);
        }
        for (j, off) in [1.035, 3.03, 3.78].iter().enumerate() {
            snare(
                m,
                b + off * beat,
                level * [0.43, 0.51, 0.11][j],
                113 + bar as u32 * 12 + j as u32,
            );
        }
        for j in 0..8 {
            hat(
                m,
                b + (j as f64 * 0.5 + if j % 2 == 1 { 0.025 } else { 0. }) * beat,
                level * if j % 2 == 0 { 0.115 } else { 0.073 },
                j == 7,
                675 + j as u32 * 13,
            );
        }
        let last = if bar % 2 == 0 { 58 } else { 55 };
        for (off, n, d, v) in [
            (0., 48, 0.92, 1.),
            (1.22, 48, 0.21, 0.72),
            (1.54, 60, 0.28, 0.93),
            (2.04, 55, 0.34, 0.77),
            (2.52, 48, 0.75, 1.),
            (3.55, last, 0.35, 0.83),
        ] {
            note(
                m,
                b + off * beat,
                n,
                d * beat,
                level * 0.49 * v,
                -0.04,
                Voice::Bass,
            );
        }
        let chord = if bar % 2 == 0 {
            [63, 67, 70]
        } else {
            [62, 65, 69]
        };
        for off in [0.55, 1.8, 2.77, 3.49] {
            guitar(m, b + off * beat, &chord, 0.13, 0.13 * level);
        }
    }
}
fn room(m: &mut Mix) {
    for (seconds, gain) in [(0.081, 0.085), (0.139, 0.06)] {
        let d = (seconds * RATE as f64) as usize;
        for i in (d..m.len()).rev() {
            let dry = m[i - d];
            m[i][0] += dry[1] * gain;
            m[i][1] += dry[0] * gain;
        }
    }
}
// Two peaking filters model the room. A constant audition trim matches the takes'
// integrated loudness while preserving their different spectral balances.
fn peak_eq(phrase: &mut Mix, center: f64, q: f64, db: f64) {
    let a = 10f64.powf(db / 40.);
    let w = TAU * center / RATE as f64;
    let alpha = w.sin() / (2. * q);
    let denom = 1. + alpha / a;
    let (b0, b1, b2, a1, a2) = (
        (1. + alpha * a) / denom,
        -2. * w.cos() / denom,
        (1. - alpha * a) / denom,
        -2. * w.cos() / denom,
        (1. - alpha / a) / denom,
    );
    let mut z = [[0.; 2]; 2];
    for s in phrase {
        for ch in 0..2 {
            let v = b0 * s[ch] + z[ch][0];
            z[ch][0] = b1 * s[ch] - a1 * v + z[ch][1];
            z[ch][1] = b2 * s[ch] - a2 * v;
            s[ch] = v;
        }
    }
}
fn place(song: &mut Mix, phrase: &Mix, start: usize, seconds: usize, gain_db: f64) {
    let g = 10f64.powf(gain_db / 20.);
    for (i, s) in phrase.iter().take(seconds * RATE).enumerate() {
        let scale = g * env(i as f64 / RATE as f64, seconds as f64, 0.004, 0.025);
        song[start * RATE + i] = [s[0] * scale, s[1] * scale];
    }
}
fn guitar_hook(m: &mut Mix, at: f64, pitch: i32, level: f64) {
    for (off, delta, len) in [
        (0., 0, 0.26),
        (0.37, 0, 0.14),
        (0.56, 3, 0.33),
        (1.04, -5, 0.28),
        (1.44, -2, 0.22),
        (1.74, 0, 0.22),
    ] {
        note(m, at + off, pitch + delta, len, level, -0.16, Voice::Clav);
    }
}
fn reed_hook(m: &mut Mix, at: f64, pitch: i32, level: f64) {
    for (off, delta, len) in [
        (0.13, 0, 0.29),
        (0.57, -5, 0.21),
        (0.85, -3, 0.52),
        (1.56, 0, 0.32),
    ] {
        note(m, at + off, pitch + delta, len, level, 0.19, Voice::Horn);
    }
}
fn main() -> io::Result<()> {
    let mut song = mix(79.);
    // The prosecutor interrupts a three-bar garage band.
    groove(&mut song, 0., 3, 0.5, 0.88);
    for (t, n, l) in [
        (0.02, 60, 0.20),
        (0.37, 63, 0.14),
        (0.75, 65, 0.36),
        (1.52, 60, 0.15),
        (2.02, 60, 0.2),
        (2.37, 63, 0.15),
        (2.75, 66, 0.38),
        (3.52, 65, 0.23),
        (4.03, 67, 0.22),
        (4.51, 70, 0.12),
        (4.76, 67, 0.32),
        (5.5, 60, 0.35),
    ] {
        brass(&mut song, t, n, l, 0.16);
    }
    // The room gives evidence: a left/right plucked-string exchange and a celesta reply.
    for i in 0..13 {
        let t = 6. + i as f64 * 0.5;
        let pitch = [48, 55, 60, 51, 50, 57, 62, 54, 53, 60, 63, 55, 47][i];
        note(&mut song, t, pitch, 0.46, 0.46, -0.46, Voice::Pizz);
        note(
            &mut song,
            t + 0.153,
            pitch + 12,
            0.31,
            0.16,
            0.64,
            Voice::Pizz,
        );
        if i % 4 == 2 {
            note(
                &mut song,
                t + 0.25,
                pitch + 19,
                0.9,
                0.18,
                0.26,
                Voice::Bell,
            );
        }
    }
    for (t, n) in [
        (13., 72),
        (13.5, 72),
        (14., 72),
        (14.5, 84),
        (19.35, 72),
        (19.55, 79),
        (19.8, 82),
    ] {
        note(&mut song, t, n, 0.24, 0.24, 0., Voice::Bell);
    }
    // Calibration motor: half-time kicks under a climbing acid arpeggio.
    for i in 0..64 {
        let t = 21. + i as f64 * 0.125;
        let chord = if i < 32 {
            [48, 55, 63, 70]
        } else {
            [50, 57, 65, 72]
        };
        let p = chord[[0, 1, 2, 1, 3, 2, 1, 2][i % 8]];
        note(
            &mut song,
            t,
            p,
            0.105,
            0.29,
            if i % 2 == 0 { -0.35 } else { 0.35 },
            Voice::Clav,
        );
        if i % 4 == 0 {
            kick(&mut song, t, 0.63);
        }
        if i % 8 == 4 {
            snare(&mut song, t + 0.01, 0.43, 337 + i as u32);
        }
        if i % 2 == 1 {
            hat(&mut song, t, 0.095, i % 8 == 7, 446 + i as u32);
        }
        if i % 8 == 0 {
            note(
                &mut song,
                t,
                if i < 32 { 36 } else { 38 },
                0.75,
                0.40,
                0.,
                Voice::Bass,
            );
        }
    }
    for (t, n) in [(27.5, 67), (27.75, 70), (28., 72), (28.25, 75), (28.5, 79)] {
        note(&mut song, t, n, 0.20, 0.20, 0.2, Voice::Siren);
    }
    // Two witness solos introduce the timbres before the blind comparison.
    let mut box_solo = mix(4.);
    let mut reed_solo = mix(4.);
    for bar in [0., 2.] {
        guitar_hook(&mut box_solo, bar, 71, 0.83);
        reed_hook(&mut reed_solo, bar, 81, 0.53);
    }
    peak_eq(&mut box_solo, 480., 3.5, 8.);
    peak_eq(&mut reed_solo, 900., 3.5, 8.);
    place(&mut song, &box_solo, 29, 4, -3.);
    place(&mut song, &reed_solo, 33, 4, -4.);
    for i in 0..8 {
        let t = 37. + 0.5 * i as f64;
        if i % 2 == 0 {
            kick(&mut song, t, 0.62);
        } else {
            snare(&mut song, t, 0.38, 817 + i);
        }
        hat(&mut song, t + 0.25, 0.13, false, 342 + i);
    }
    groove(&mut song, 53., 2, 0.5, 0.47);
    for i in 0..8 {
        note(
            &mut song,
            53. + i as f64 * 0.5,
            [60, 62, 63, 67][i % 4],
            0.2,
            0.21,
            -0.33,
            Voice::Pizz,
        );
    }
    groove(&mut song, 65., 3, 0.5, 0.76);
    for i in 0..12 {
        let t = 65. + 0.5 * i as f64;
        note(
            &mut song,
            t,
            [72, 75, 79, 77][i % 4],
            0.28,
            0.21,
            0.33,
            Voice::Bell,
        );
    }
    for i in 0..6 {
        snare(
            &mut song,
            71. + i as f64 * 0.14,
            0.2 + i as f64 * 0.045,
            1234 + i,
        );
    }
    groove(&mut song, 72., 3, 0.44, 0.94);
    for (t, n, l) in [
        (72., 60, 0.15),
        (72.33, 63, 0.15),
        (72.66, 65, 0.28),
        (73.32, 67, 0.25),
        (73.76, 65, 0.15),
        (74.09, 67, 0.15),
        (74.42, 70, 0.28),
        (75.08, 72, 0.25),
        (75.52, 72, 0.16),
        (75.85, 75, 0.18),
        (76.18, 77, 0.35),
        (76.84, 75, 0.18),
        (77.28, 72, 0.82),
    ] {
        brass(&mut song, t, n, l, 0.175);
    }
    kick(&mut song, 77.28, 0.85);
    snare(&mut song, 77.28, 0.49, 804);
    note(&mut song, 77.28, 48, 0.96, 0.55, 0., Voice::Bass);
    for (n, p) in [(72, -0.45), (79, 0.44), (82, -0.2)] {
        note(&mut song, 77.29, n, 1.56, 0.20, p, Voice::Bell);
    }
    room(&mut song);
    let mut phrase = mix(6.);
    groove(&mut phrase, 0., 3, 0.5, 0.98);
    for bar in [0., 2., 4.] {
        guitar_hook(&mut phrase, bar, 71, 0.48);
        reed_hook(&mut phrase, bar, 81, 0.28);
    }
    room(&mut phrase);
    let mut original = phrase.clone();
    peak_eq(&mut original, 480., 1.6, 9.);
    peak_eq(&mut original, 900., 3.0, 9.);
    let original_trim = -6.45;
    for (start, seconds) in [(41, 6), (57, 2), (61, 2)] {
        place(&mut song, &original, start, seconds, original_trim);
    }
    for (start, seconds) in [(47, 6), (59, 2), (63, 2)] {
        place(&mut song, &phrase, start, seconds, 0.);
    }
    // Gently round the loudest instrumental transients before mastering.
    // The blind takes and all four replays remain strictly linear.
    for (i, s) in song.iter_mut().enumerate() {
        let t = i as f64 / RATE as f64;
        if !(41. ..53.).contains(&t) && !(57. ..65.).contains(&t) {
            for x in s {
                let a = x.abs();
                if a > 0.82 {
                    *x = x.signum() * (0.82 + 0.20 * ((a - 0.82) / 0.20).tanh());
                }
            }
        }
    }
    let peak = song.iter().flatten().map(|x| x.abs()).fold(0., f64::max);
    let gain = 0.82 / peak;
    let mut out = BufWriter::new(File::create("media/people-vs-130.wav")?);
    let size = (song.len() * 4) as u32;
    out.write_all(b"RIFF")?;
    out.write_all(&(36 + size).to_le_bytes())?;
    out.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x02\0")?;
    out.write_all(&(RATE as u32).to_le_bytes())?;
    out.write_all(&(RATE as u32 * 4).to_le_bytes())?;
    out.write_all(b"\x04\0\x10\0data")?;
    out.write_all(&size.to_le_bytes())?;
    for s in song.iter().flatten() {
        out.write_all(&((s * gain * 32767.).round() as i16).to_le_bytes())?;
    }
    Ok(())
}
