use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack};
use std::ops::Range;

pub const SONG: &str = "sneaky-snitch.mp3";
const SWEEP_START: f32 = 25.;
pub const LISTEN_START: f32 = SWEEP_START + super::listening_demo::SWEEP_DURATION;
const PIANO_START: f32 = LISTEN_START + super::audition::END;
pub const SETTINGS_START: f32 = PIANO_START + super::listening_demo::DURATION - super::listening_demo::SWEEP_DURATION;
const PURPOSE_START: f32 = SETTINGS_START + super::settings::INTRO + 2. * super::settings::TAKE;
const PHONE_START: f32 = PURPOSE_START + super::settings::EXPLAIN;

pub fn cue(range: Range<f32>, offset: f32, gain: f32) -> AudioTrack<'static> {
    track(SONG, range, offset, gain)
}

pub fn track(file: &'static str, range: Range<f32>, offset: f32, gain: f32) -> AudioTrack<'static> {
    AudioTrack::new(file, Second(range.start)..Second(range.end))
        .offset(offset).gain_db(gain).fade_in(0.012).fade_out(0.025)
}

pub fn music() -> AudioMap<'static> {
    let pair = super::audition::BAR_PAIR;
    let phone_switch = PHONE_START + 17.45 * 1.4;
    let concept_source = super::settings::SOURCE + super::settings::TAKE;
    let phone_source = concept_source + super::settings::EXPLAIN;
    let corrected = |range: Range<f32>| {
        let offset = concept_source + range.start - PURPOSE_START;
        track("gymnopedie.mp3", range, offset, -0.7).peak(480., 9., 1.6).peak(900., 9., 3.).peak(461., -7.4, 1.99).peak(981., -9.4, 1.13)
    };
    let phone = |range: Range<f32>, gain| {
        let offset = phone_source + range.start - PHONE_START;
        track("gymnopedie.mp3", range, offset, gain).peak(480., 9., 1.6).peak(900., 9., 3.)
    };
    let mut tracks = vec![
        cue(0. ..4., 0., -3.).fade_in(0.1),
        cue(4. ..5.43, 4., -5.).peak(450., 4.5, 0.8).high_shelf(1550., -12.),
        cue(5.43..12., 5.43, -3.).fade_out(1.0),
        cue(11.0..17.2, 11.0, -24.).fade_in(1.0).fade_out(1.4),
        AudioTrack::new("sweep.wav", Second(12.)..Second(16.)).gain_db(-5.).fade_in(0.15).fade_out(0.36),
        cue(15.8..SWEEP_START + 1.5, 15.8, -3.).fade_in(1.8).fade_out(0.55),
        cue(LISTEN_START..LISTEN_START + pair, 0., -1.6),
        cue(LISTEN_START + pair..LISTEN_START + 2. * pair, pair, -4.9).peak(430., 10., 1.),
        cue(LISTEN_START + 2. * pair..PIANO_START, pair, -1.6).fade_out(0.55),
        track("gymnopedie.mp3", SETTINGS_START..SETTINGS_START + super::settings::INTRO, super::settings::SOURCE - super::settings::INTRO, -0.5).fade_in(0.65).fade_out(0.07),
        corrected(PURPOSE_START..PURPOSE_START + 6.15).fade_out(0.30),
        corrected(PURPOSE_START + 5.85..PHONE_START).low_shelf(180., 3.).fade_in(0.30).fade_out(0.18),
        phone(PHONE_START..phone_switch, -9.).fade_in(0.08),
        phone(phone_switch..PHONE_START + 36., -1.)
            .peak(461., -7.4, 1.99).peak(981., -9.4, 1.13).fade_out(1.75),
    ];
    tracks.extend(super::listening_demo::sweeps(SWEEP_START));
    tracks.extend(super::listening_demo::piano(PIANO_START));
    AudioMap::from(tracks)
}
