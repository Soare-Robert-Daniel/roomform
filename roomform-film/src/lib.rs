mod audition;
mod exhibits;
mod trial;

use fframes::{
    AudioMap, AudioTimestamp::Second, AudioTrack, Color, Duration, FFramesContext, Frame, Scene,
    Scenes, Svgr, Video, include_media_dir, svgr,
};

include_media_dir!(pub struct RoomformFilmMedia, "media", stereo);
pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const SCORE: &str = "people-vs-130.wav";

#[derive(Debug)]
enum Act {
    Charge,
    Witness,
    Measure,
    Calibrate,
    Listen,
    Verdict,
}
use Act::*;

impl Scene for Act {
    fn name(&self) -> &'static str {
        match self {
            Charge => "The charge",
            Witness => "The witness",
            Measure => "Take a measurement",
            Calibrate => "Test the candidates",
            Listen => "The listening test",
            Verdict => "The verdict",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(match self {
            Charge => 6.,
            Witness | Verdict => 7.,
            Measure | Calibrate => 8.,
            Listen => 12.,
        })
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        match self {
            Charge => trial::opening(t),
            Witness => trial::room(t),
            Measure => exhibits::measure(t, ctx),
            Calibrate => exhibits::calibrate(t, ctx),
            Listen => audition::listen(t, ctx),
            Verdict => trial::verdict(t),
        }
    }
}

#[derive(Debug)]
pub struct RoomformFilmVideo;
impl RoomformFilmVideo {
    pub fn new() -> Self {
        Self
    }
}
impl Video for RoomformFilmVideo {
    const FPS: usize = 30;
    const WIDTH: usize = WIDTH;
    const HEIGHT: usize = HEIGHT;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> {
        Duration::Auto
    }
    fn audio(&self) -> AudioMap<'_> {
        AudioMap::from([
            AudioTrack::new(SCORE, Second(0.)..Second(48.)),
            AudioTrack::new("sweep.wav", Second(15.)..Second(19.)).gain_db(-3.),
        ])
    }
    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(vec![
            &Charge as &dyn Scene,
            &Witness,
            &Measure,
            &Calibrate,
            &Listen,
            &Verdict,
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">{ctx.render_scenes(&frame)}</svg>)
    }
}
