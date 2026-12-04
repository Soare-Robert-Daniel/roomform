use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack};
use std::ops::Range;

const FUNK: &str = "funkorama.m4a";
const ORCHESTRA: &str = "danse-macabre.m4a";
const BEAT: &str = "cipher.m4a";
pub const TAKE_OFFSET: f32 = 25.72;

fn cue(file: &'static str, range: Range<f32>, offset: f32, gain: f32) -> AudioTrack<'static> {
    AudioTrack::new(file, Second(range.start)..Second(range.end))
        .offset(offset)
        .gain_db(gain)
        .fade_in(0.012)
        .fade_out(0.035)
}

fn take(start: f32, seconds: f32, colored: bool) -> AudioTrack<'static> {
    let dry = cue(FUNK, start..start + seconds, TAKE_OFFSET, -0.5);
    if colored {
        // The two-second excerpt has less midrange energy than the whole phrase.
        let trim = if seconds == 2. { -2. } else { -3.2 };
        dry.peak(480., 9., 1.6).peak(900., 9., 3.).gain_db(trim)
    } else {
        dry
    }
}

pub fn music() -> AudioMap<'static> {
    AudioMap::from([
        cue(FUNK, 0. ..6.05, 13.52, -0.8).fade_out(0.12),
        cue(ORCHESTRA, 5.94..15., 7.44, -2.4)
            .fade_in(0.14)
            .fade_out(0.65),
        cue("sweep.wav", 15. ..19., 0., 1.),
        cue(BEAT, 19. ..29., 16.60, 0.8)
            .fade_in(0.045)
            .fade_out(0.22),
        cue(FUNK, 29. ..33., TAKE_OFFSET, -1.6).peak(480., 9., 1.6),
        cue(FUNK, 33. ..37., TAKE_OFFSET, -1.2).peak(900., 9., 3.),
        cue(ORCHESTRA, 37. ..41., 17.4, 1.7)
            .fade_in(0.22)
            .fade_out(0.34),
        take(41., 6., true),
        take(47., 6., false),
        cue(ORCHESTRA, 53. ..57., 7.4, -2.3)
            .fade_in(0.18)
            .fade_out(0.32),
        take(57., 2., true),
        take(59., 2., false),
        take(61., 2., true),
        take(63., 2., false),
        // The algorithm demonstration supplies its own scene-local music at 65–81s.
        cue(FUNK, 81. ..95., 30.18, -0.8)
            .fade_in(0.05)
            .fade_out(0.9),
    ])
}
