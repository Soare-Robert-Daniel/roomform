mod audition;
mod exhibits;
mod jury;
mod phone;
mod score;
mod settings;
mod trial;
mod witnesses;

use fframes::{
    AudioMap, Color, Duration, FFramesContext, Frame, Scene, Scenes, Svgr, Video,
    include_media_dir, svgr,
};

include_media_dir!(pub struct RoomformFilmMedia, "media", stereo);
pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
fn music_pulse(t: f32, ctx: &FFramesContext<'_, '_>) -> f32 {
    let Some(audio) = ctx.get_audio("funkorama.m4a") else {
        return 0.;
    };
    let samples = audio.get_frame_data(1400, (t * 30.).round() as usize, 30);
    let power = samples.iter().map(|v| v * v).sum::<f32>() / samples.len().max(1) as f32;
    (power.sqrt() * 4.).clamp(0., 1.)
}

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
    Lineup,
    Instructions,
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
            Lineup => "Meet the resonances",
            Instructions => "Jury instructions",
            Listen => "Listen for the ring",
            Settings => "The filter bench",
            Export => "Take the settings home",
            Verdict => "The verdict",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(match self {
            Charge => 6.,
            Witness | Verdict => 7.,
            Export => 20.,
            Lineup | Instructions => 4.,
            Measure | Calibrate => 8.,
            Listen => 12.,
            Settings => 16.,
        })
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
            Measure => Some((&Witness, 7.)),
            Calibrate => Some((&Measure, 8.)),
            Lineup => Some((&Calibrate, 8.)),
            Instructions => Some((&Lineup, 4.)),
            Listen => Some((&Instructions, 4.)),
            Settings => Some((&Listen, 12.)),
            Export => Some((&Settings, 16.)),
            Verdict => Some((&Export, 20.)),
            _ => None,
        };
        if let Some((previous, duration)) = previous.filter(|_| t < 0.4) {
            let p = (t / 0.4).clamp(0., 1.);
            let opacity = p * p * (3. - 2. * p);
            return wipe(
                previous.draw(duration - 1. / 30., ctx),
                current,
                opacity,
                "sceneEdge",
            );
        }
        current
    }
}

impl Act {
    fn draw<'a>(&'a self, t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        match self {
            Charge => trial::opening(t),
            Witness => trial::room(t),
            Measure => exhibits::measure(t, ctx),
            Calibrate => exhibits::calibrate(t, ctx),
            Lineup => witnesses::lineup(t, music_pulse(score::TAKE_OFFSET + t % 4., ctx)),
            Instructions => jury::instruction(t),
            Listen => audition::listen(t, ctx),
            Settings => settings::bench(t),
            Export => phone::enter(t),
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
        score::music()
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
            &Settings,
            &Export,
            &Verdict,
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">{ctx.render_scenes(&frame)}</svg>)
    }
}
