// Original two-bar phrase. The two takes differ only at the bass fundamental.
use std::{f64::consts::TAU, fs::File, io::{self, Write}};
fn main() -> io::Result<()> {
    for (name, bass_gain) in [("before", 0.43), ("after", 0.19)] {
        let rate = 44100_u32;
        let size = rate * 4 * 2;
        let mut file = File::create(format!("media/{name}.wav"))?;
        file.write_all(b"RIFF")?;
        file.write_all(&(36 + size).to_le_bytes())?;
        file.write_all(b"WAVEfmt \x10\0\0\0\x01\0\x01\0")?;
        file.write_all(&rate.to_le_bytes())?;
        file.write_all(&(2 * rate).to_le_bytes())?;
        file.write_all(b"\x02\0\x10\0data")?;
        file.write_all(&size.to_le_bytes())?;
        for i in 0..rate * 4 {
            let time = f64::from(i) / f64::from(rate);
            let beat = time % 0.5;
            let tick = time % 0.25;
            let note = [369.99, 440., 554.37, 493.88][(time * 2.) as usize % 4];
            let env = (1. - (-beat * 170.).exp()) * (-beat * 6.).exp();
            let bass = bass_gain * (TAU * 123.47 * beat).sin();
            let pluck = 0.16 * (TAU * note * beat).sin() + 0.055 * (TAU * 2. * note * beat).sin();
            let tap = 0.06 * (tick * TAU * 2200.).sin() * (-tick * 70.).exp();
            let fade = ((4. - time) * 40.).min(1.);
            file.write_all(&(((env * (bass + pluck) + tap) * fade * 32767.) as i16).to_le_bytes())?;
        }
    }
    Ok(())
}
