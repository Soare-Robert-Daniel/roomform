use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack, FadeCurve};
use std::ops::Range;

#[path = "../tools/motif.rs"]
mod motif;
pub use motif::GUIDED_ONSETS;

pub const GUIDED_TRACK: &str = "three-lights.wav";
pub const GUIDED_OFFSET: f32 = 56.;
// Exaggerated teaching example. The listening desk draws the transfer from these values.
pub const GUIDED_BELL: (f32, f32, f32) = (450., 4.5, 0.8);
pub const GUIDED_HIGH_SHELF: (f32, f32) = (1550., -12.);

fn cue(file: &'static str, range: Range<f32>, offset: f32, gain: f32) -> AudioTrack<'static> {
    AudioTrack::new(file, Second(range.start)..Second(range.end))
        .offset(offset)
        .gain_db(gain)
        .fade_in(0.012)
        .fade_out(0.035)
}

fn radio(track: AudioTrack<'static>) -> AudioTrack<'static> {
    let (hz, db, q) = GUIDED_BELL;
    track
        .peak(hz, db, q)
        .high_shelf(GUIDED_HIGH_SHELF.0, GUIDED_HIGH_SHELF.1)
}

// Use one playback clock for each part of the arrangement. The paired cues
// on each clock allow a change of EQ or gain without cutting the performance.
fn opening(range: Range<f32>, gain: f32) -> AudioTrack<'static> {
    let offset = range.start;
    cue(GUIDED_TRACK, range, offset, gain).fade_curve(FadeCurve::SCurve)
}

// The audition repeats one 16-second section. The continuous arrangement
// resumes at its next bar: timeline 88s is source 72s.
pub fn backing(range: Range<f32>, offset_from_settings: f32, gain: f32) -> AudioTrack<'static> {
    cue(GUIDED_TRACK, range, 72. + offset_from_settings, gain).fade_curve(FadeCurve::SCurve)
}

fn phone_bed(range: Range<f32>, gain: f32) -> AudioTrack<'static> {
    let offset = range.start - 88.;
    backing(range, offset, gain)
        .peak(480., 9., 1.6)
        .peak(900., 9., 3.)
}

pub fn music() -> AudioMap<'static> {
    const ROOM_SWITCH: f32 = 13.;
    const PHONE_SWITCH: f32 = 108. + 17.45 * 1.4;
    const HALF_FADE: f32 = 0.075;

    AudioMap::from([
        opening(0. ..9. + HALF_FADE, -7.5)
            .fade_in(0.10)
            .fade_out(HALF_FADE * 2.),
        radio(opening(9. - HALF_FADE..ROOM_SWITCH + HALF_FADE, -10.5))
            .fade_in(HALF_FADE * 2.)
            .fade_out(HALF_FADE * 2.),
        opening(ROOM_SWITCH - HALF_FADE..28.95, -8.5)
            .fade_in(HALF_FADE * 2.)
            .fade_out(2.6),
        // The ensemble plays on quietly underneath the probe. The return
        // continues from the exact bar where this backing cue leaves off.
        opening(26.35..34.6, -27.).fade_in(2.6).fade_out(1.8),
        cue("sweep.wav", 29. ..33., 0., -5.)
            .fade_in(0.15)
            .fade_out(0.36),
        opening(32.8..56., -8.5).fade_in(1.8).fade_out(0.025),
        radio(cue(GUIDED_TRACK, 56. ..72., GUIDED_OFFSET, -10.7)),
        // Keep the full corrected phrase and continue its release beneath the opening of Settings.
        cue(GUIDED_TRACK, 72. ..90., GUIDED_OFFSET, -9.1)
            .fade_curve(FadeCurve::SCurve)
            .fade_out(2.),
        // The settings scene uses this recording and the same playback clock.
        phone_bed(107.91..PHONE_SWITCH + HALF_FADE, -11.9)
            .fade_in(0.09)
            .fade_out(HALF_FADE * 2.),
        phone_bed(PHONE_SWITCH - HALF_FADE..144., -9.6)
            .peak(461., -7.4, 1.99)
            .peak(981., -9.4, 1.13)
            .fade_in(HALF_FADE * 2.)
            .fade_out(2.0),
    ])
}
