mod audition;
mod exhibits;
mod phone;
mod score;
mod settings;
mod trial;

use fframes::{
    AudioMap, Color, Duration, FFramesContext, Frame, Scene, Scenes, Svgr, Video,
    include_media_dir, svgr,
};

include_media_dir!(pub struct RoomformFilmMedia, "media", stereo);
pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
// A travelling diagonal edge keeps small type readable on either side of the edit.
fn wipe<'a>(previous: Svgr<'a>, next: Svgr<'a>, p: f32, id: &'static str) -> Svgr<'a> {
    let edge = -90. + 2100. * p.clamp(0., 1.);
    let mask = format!("M-200 0H{}L{} 1080H-200Z", edge + 75., edge - 75.);
    svgr!(<g>{previous}<defs><clipPath id={id}><path d={mask}/></clipPath></defs>
        <g clip-path={format!("url(#{id})")}>{next}</g></g>)
}

#[derive(Debug)]
enum Act {
    Charge,
    Witness,
    Measure,
    Calibrate,
    Listen,
    Settings,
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
            Listen => "Listen for the ring",
            Settings => "The filter bench",
            Export => "Take the settings home",
            Verdict => "The verdict",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(self.seconds())
    }
    fn audio(&self) -> AudioMap<'_> {
        if matches!(self, Settings) {
            settings::audio()
        } else {
            AudioMap::none()
        }
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let current = self.draw(t, ctx);
        let previous = match self {
            Measure => &Witness,
            Calibrate => &Measure,
            Listen => &Calibrate,
            Settings => &Listen,
            Export => &Settings,
            Verdict => &Export,
            Charge | Witness => return current,
        };
        if t < 0.8 {
            let p = (t / 0.8).clamp(0., 1.);
            return wipe(
                previous.draw(previous.seconds() - 1. / 30., ctx),
                current,
                p * p * (3. - 2. * p),
                "sceneEdge",
            );
        }
        current
    }
}

impl Act {
    fn seconds(&self) -> f32 {
        match self {
            Charge => 9.,
            Witness => 14.,
            Measure => 18.,
            Calibrate => 17.,
            Listen | Export => 38.,
            Settings => 28.,
            Verdict => 10.,
        }
    }
    fn draw<'a>(&'a self, t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        match self {
            Charge => trial::opening(t * 6. / 9.),
            Witness => trial::room(t * 0.5),
            Measure => exhibits::measure(t),
            Calibrate => exhibits::calibrate(t),
            Listen => audition::listen(t, ctx),
            Settings => settings::bench(t),
            Export => phone::enter(t / 1.9),
            Verdict => trial::verdict(t * 0.7),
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
        score::music()
    }
    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(vec![
            &Charge as &dyn Scene,
            &Witness,
            &Measure,
            &Calibrate,
            &Listen,
            &Settings,
            &Export,
            &Verdict,
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">{ctx.render_scenes(&frame)}</svg>)
    }
}
