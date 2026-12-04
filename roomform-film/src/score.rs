use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack, FadeCurve};
use std::ops::Range;

const FUNK: &str = "funkorama.m4a";
const ORCHESTRA: &str = "danse-macabre.m4a";
const BEAT: &str = "cipher.m4a";
pub const GUIDED_OFFSET: f32 = 8.;

fn cue(file: &'static str, range: Range<f32>, offset: f32, gain: f32) -> AudioTrack<'static> {
    AudioTrack::new(file, Second(range.start)..Second(range.end))
        .offset(offset)
        .gain_db(gain)
        .fade_in(0.012)
        .fade_out(0.035)
}

fn phone_bed(range: Range<f32>, source_time: f32, gain: f32) -> AudioTrack<'static> {
    cue(FUNK, range, source_time, gain)
        .peak(480., 9., 1.6)
        .peak(900., 9., 3.)
        .fade_curve(FadeCurve::SCurve)
}

fn fitted_bed(range: Range<f32>, source_time: f32) -> AudioTrack<'static> {
    phone_bed(range, source_time, -2.6)
        .peak(461., -7.4, 1.99)
        .peak(981., -9.4, 1.13)
}

pub fn music() -> AudioMap<'static> {
    const PHONE: f32 = 124.;
    const BENCH_FADE: f32 = 0.09;
    const EQ_SWITCH: f32 = PHONE + 17.45 * 1.9;
    const HALF_FADE: f32 = 0.075;
    // At 124s the preceding settings track reaches 37.900s. Cross to its
    // matching attack, then repeat the same edit once during the phone lesson.
    const OUTGOING_DOWNBEAT: f32 = 37.90;
    const INCOMING_DOWNBEAT: f32 = 9.381;
    const SPLICE: f32 = PHONE + OUTGOING_DOWNBEAT - INCOMING_DOWNBEAT;
    const SEAM: f32 = 0.045;

    AudioMap::from([
        cue(ORCHESTRA, 0. ..29.24, 7.55, -1.5)
            .fade_in(0.06)
            .fade_out(3.24),
        cue("sweep.wav", 29. ..33., 0., 1.)
            .fade_in(0.15)
            .fade_out(0.36),
        cue(BEAT, 32.78..59.10, 7.64, 0.8)
            .fade_in(0.78)
            .fade_out(1.40),
        // Hear the orchestra's actual pickup, then hear the complete phrase twice.
        cue(ORCHESTRA, 58. ..64., GUIDED_OFFSET - 6., 10.5)
            .fade_in(0.95)
            .fade_out(0.20),
        cue(ORCHESTRA, 64. ..80., GUIDED_OFFSET, -2.95).peak(900., 9., 3.),
        cue(ORCHESTRA, 80. ..96., GUIDED_OFFSET, -0.75),
        phone_bed(
            PHONE - BENCH_FADE..SPLICE + SEAM,
            INCOMING_DOWNBEAT - BENCH_FADE,
            -4.7,
        )
        .fade_in(BENCH_FADE)
        .fade_out(SEAM * 2.),
        phone_bed(
            SPLICE - SEAM..EQ_SWITCH + HALF_FADE,
            INCOMING_DOWNBEAT - SEAM,
            -4.7,
        )
        .fade_in(SEAM * 2.)
        .fade_out(HALF_FADE * 2.),
        fitted_bed(
            EQ_SWITCH - HALF_FADE..172.,
            INCOMING_DOWNBEAT + EQ_SWITCH - HALF_FADE - SPLICE,
        )
        .fade_in(HALF_FADE * 2.)
        .fade_out(1.7),
    ])
}
