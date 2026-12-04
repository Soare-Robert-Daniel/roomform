use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack, FadeCurve};
use std::ops::Range;

const FUNK: &str = "funkorama.m4a";
const ORCHESTRA: &str = "danse-macabre.m4a";
const BEAT: &str = "cipher.m4a";
pub const TAKE_OFFSET: f32 = 25.72;
pub const GUIDED_OFFSET: f32 = 8.;

fn cue(file: &'static str, range: Range<f32>, offset: f32, gain: f32) -> AudioTrack<'static> {
    AudioTrack::new(file, Second(range.start)..Second(range.end))
        .offset(offset)
        .gain_db(gain)
        .fade_in(0.012)
        .fade_out(0.035)
}

fn phone_bed(range: Range<f32>, gain: f32) -> AudioTrack<'static> {
    let source_time = 16.95 + (range.start - 65.);
    cue(FUNK, range, source_time, gain)
        .peak(480., 9., 1.6)
        .peak(900., 9., 3.)
        .fade_curve(FadeCurve::SCurve)
}

pub fn music() -> AudioMap<'static> {
    const EQ_SWITCH: f32 = 82.45;
    const HALF_FADE: f32 = 0.075;
    AudioMap::from([
        // The ensemble is already playing on the first frame; let the orchestra
        // taper over the entire approach to the microphone sweep.
        cue(ORCHESTRA, 0. ..15.24, 7.55, -1.5)
            .fade_in(0.06)
            .fade_out(2.84),
        cue("sweep.wav", 15. ..19., 0., 1.)
            .fade_in(0.15)
            .fade_out(0.36),
        cue(BEAT, 18.78..29.12, 16.38, 0.8)
            .fade_in(0.78)
            .fade_out(0.48),
        cue(FUNK, 29. ..33.15, TAKE_OFFSET, -1.2)
            .peak(900., 9., 3.)
            .fade_in(0.06)
            .fade_out(0.34),
        // The orchestra's quiet pickup leads into the same six-second phrase.
        cue(ORCHESTRA, 33. ..37., GUIDED_OFFSET - 4., 10.5)
            .fade_in(0.36)
            .fade_out(0.25),
        cue(ORCHESTRA, 37. ..43., GUIDED_OFFSET, -2.9).peak(900., 9., 3.),
        cue(ORCHESTRA, 43. ..49., GUIDED_OFFSET, 0.7),
        // The settings scene owns 49–65s. The phone's two tracks share an
        // uninterrupted source clock; complementary fades switch EQ mid-note.
        phone_bed(65. ..EQ_SWITCH + HALF_FADE, -4.7)
            .fade_in(0.16)
            .fade_out(HALF_FADE * 2.),
        phone_bed(EQ_SWITCH - HALF_FADE..92., -2.6)
            .peak(461., -7.4, 1.99)
            .peak(981., -9.4, 1.13)
            .fade_in(HALF_FADE * 2.)
            .fade_out(1.38),
    ])
}
