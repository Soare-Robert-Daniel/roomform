use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack};
use std::ops::Range;

pub const SONG: &str = "sneaky-snitch.mp3";
pub const LISTEN_START: f32 = 50.;
pub const SETTINGS_START: f32 = LISTEN_START + super::audition::END;
const PHONE_START: f32 = SETTINGS_START + 2. * super::settings::TAKE;

pub fn cue(range: Range<f32>, offset: f32, gain: f32) -> AudioTrack<'static> {
    AudioTrack::new(SONG, Second(range.start)..Second(range.end))
        .offset(offset).gain_db(gain).fade_in(0.012).fade_out(0.025)
}

pub fn music() -> AudioMap<'static> {
    let pair = super::audition::BAR_PAIR;
    let phone_switch = PHONE_START + 17.45 * 1.4;
    let phone_source = super::settings::SOURCE + super::settings::TAKE;
    let phone = |range: Range<f32>, gain| {
        let offset = phone_source + range.start - PHONE_START;
        cue(range, offset, gain).peak(480., 9., 1.6).peak(900., 9., 3.)
    };
    AudioMap::from([
        cue(0. ..9., 0., -3.).fade_in(0.1),
        cue(9. ..13., 9., -5.).peak(450., 4.5, 0.8).high_shelf(1550., -12.),
        cue(13. ..29., 13., -3.).fade_out(2.5),
        cue(26.5..34.6, 26.5, -24.).fade_in(2.5).fade_out(1.7),
        AudioTrack::new("sweep.wav", Second(29.)..Second(33.)).gain_db(-5.).fade_in(0.15).fade_out(0.36),
        cue(32.8..LISTEN_START, 32.8, -3.).fade_in(1.8).fade_out(0.55),
        cue(LISTEN_START..LISTEN_START + pair, 0., -1.6),
        cue(LISTEN_START + pair..LISTEN_START + 2. * pair, pair, -4.9).peak(430., 10., 1.),
        cue(LISTEN_START + 2. * pair..SETTINGS_START, pair, -1.6).fade_out(0.55),
        phone(PHONE_START..phone_switch, -5.).fade_in(0.08),
        phone(phone_switch..PHONE_START + 36., -2.5)
            .peak(461., -7.4, 1.99).peak(981., -9.4, 1.13).fade_out(1.75),
    ])
}
