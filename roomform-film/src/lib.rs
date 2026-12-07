pub mod listening_demo;
mod controls;
mod graph_guide;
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
// A close-up of a piece of the outgoing instrument carries the cut. The
// needle belongs to the listening desk; the paper belongs to the EQ handoff.
fn handoff<'a>(old: Svgr<'a>, next: Svgr<'a>, p: f32, paper: bool) -> Svgr<'a> {
    let edge = -210. + 2390. * p;
    let mask = format!("M-240 0H{}L{} 1080H-240Z", edge + 82., edge - 82.);
    let prop = if paper {
        svgr!(<g><path d="M-65 -120H100V1210H-65Z" fill="#F8E7C3" stroke="#302738" stroke-width="5"/>
          <path d="M-45 0v1080" stroke="#BB8762" stroke-width="5" stroke-dasharray="14 16"/>
          <path d="M12 0v1080" stroke="#C8B99A" stroke-width="3"/></g>)
    } else {
        svgr!(<g><path d="M-16 -100H16V1210H-16Z" fill="#181E1B"/>
          <path d="M-5 -100H5V1210H-5Z" fill="#FFB568"/>
          <path d="M-47 320h94v111l-47 45-47-45Z" fill="#EDF0D9" stroke="#191424" stroke-width="6"/>
          <path d="M-24 352h48m-48 18h48" stroke="#6B786D" stroke-width="5"/></g>)
    };
    svgr!(<g>{old}<defs><clipPath id="handoff"><path d={mask}/></clipPath></defs>
      <g clip-path="url(#handoff)">{next}</g>
      <g transform={format!("translate({} 0) skewX(-8.64)",edge+82.)}>{prop}</g></g>)
}

#[derive(Debug)]
enum Act {
    Charge,
    Witness,
    Measure,
    Calibrate,
    SweepCheck,
    GraphGuide,
    PianoCheck,
    Targets,
    Purpose,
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
            SweepCheck => "Hear the room resonance",
            GraphGuide => "Read the room response graph",
            PianoCheck => "Hear the piano ring",
            Targets => "Choose a listening target",
            Purpose => "Apply the filters once",
            Export => "Take the settings home",
            Verdict => "The verdict",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(self.seconds())
    }
    fn audio(&self) -> AudioMap<'_> {
        if matches!(self, Targets) {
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
            SweepCheck => &Calibrate,
            GraphGuide => &SweepCheck,
            PianoCheck => &GraphGuide,
            Targets => &PianoCheck,
            Purpose => &Targets,
            Export => &Purpose,
            Verdict => &Export,
            Witness => &Charge,
            Charge => return current,
        };
        let span = if matches!(self, PianoCheck) { 1.4 } else { 1.05 };
        if t < span {
            let u = (t / span).clamp(0., 1.);
            let p = u * u * (3. - 2. * u);
            let old = previous.draw(previous.seconds() - 1. / 30., ctx);
            // The same recorder stays on the desk across both steps.
            if matches!(self, PianoCheck | Purpose | Witness) {
                // Expand from the recorder pen, record label or opening note.
                let (x,y) = match self { PianoCheck => (1360,640), Purpose => (1520,485), _ => (960,540) };
                return svgr!(<g>{old}<defs><clipPath id="record-reveal"><circle cx={x} cy={y} r={2050.*p}/></clipPath></defs>
                    <g clip-path="url(#record-reveal)">{current}</g>
                    <circle cx={x} cy={y} r={2050.*p} fill="none" stroke="#F2C489" stroke-width={11.*(1.-p)}/>
                </g>);
            }
            if matches!(self, Calibrate | Verdict) {
                return svgr!(<g>{old}<g opacity={p}>{current}</g></g>);
            }
            return handoff(old, current, p, matches!(self, Measure | Export));
        }
        current
    }
}

impl Act {
    fn seconds(&self) -> f32 {
        match self {
            Charge => 6.,
            Witness => 7.,
            Measure => 11.,
            Calibrate => 9.,
            SweepCheck => listening_demo::SWEEP_DURATION,
            GraphGuide => graph_guide::LENGTH,
            PianoCheck => listening_demo::DURATION - listening_demo::SWEEP_DURATION,
            Purpose => settings::EXPLAIN,
            Export => 28.,
            Targets => settings::DURATION,
            Verdict => 8.,
        }
    }
    fn draw<'a>(&'a self, t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        match self {
            Charge => trial::opening(t),
            Witness => trial::room(t),
            Measure => controls::insert(exhibits::measure(t + 1.), (t - 2.).max(0.), false, ctx),
            Calibrate => controls::insert(exhibits::calibrate(t * 12. / 9.), t * 12. / 9., true, ctx),
            SweepCheck | PianoCheck => {
                let offset = if matches!(self, PianoCheck) { listening_demo::SWEEP_DURATION } else { 0. };
                svgr!(<g transform="scale(1.5)">{listening_demo::picture(t + offset)}</g>)
            }
            GraphGuide => graph_guide::draw(t, ctx),
            Targets => settings::bench(t),
            Purpose => settings::purpose(),
            Export => phone::enter(t / 1.4),
            Verdict => trial::verdict(t * 0.875),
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
            &SweepCheck,
            &GraphGuide,
            &PianoCheck,
            &Targets,
            &Purpose,
            &Export,
            &Verdict,
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">{ctx.render_scenes(&frame)}</svg>)
    }
}
