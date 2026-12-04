mod audition;
mod exhibits;
mod jury;
mod trial;
mod witnesses;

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
    Lineup,
    Instructions,
    Listen,
    Vote,
    Reveal,
    Export,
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
            Lineup => "Meet the resonances",
            Instructions => "Jury instructions",
            Listen => "Blind listening test",
            Vote => "Cast your vote",
            Reveal => "The replay",
            Export => "Take the settings home",
            Verdict => "The verdict",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(match self {
            Charge => 6.,
            Witness | Export | Verdict => 7.,
            Instructions | Vote => 4.,
            Measure | Calibrate | Lineup | Reveal => 8.,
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
            Lineup => witnesses::lineup(t),
            Instructions => jury::instruction(t),
            Listen => audition::listen(t, ctx),
            Vote => jury::vote(t),
            Reveal => audition::reveal(t),
            Export => jury::export(t),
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
            AudioTrack::new(SCORE, Second(0.)..Second(79.)),
            AudioTrack::new("sweep.wav", Second(15.)..Second(19.)).gain_db(-3.),
        ])
    }
    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(vec![
            &Charge as &dyn Scene,
            &Witness,
            &Measure,
            &Calibrate,
            &Lineup,
            &Instructions,
            &Listen,
            &Vote,
            &Reveal,
            &Export,
            &Verdict,
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">{ctx.render_scenes(&frame)}</svg>)
    }
}
