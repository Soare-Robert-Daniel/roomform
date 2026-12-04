mod paths;
mod result;
mod room;
use fframes::{
    AudioMap, AudioTimestamp::Second, AudioTrack, Color, Duration, FFramesContext, Frame, Scene,
    Scenes, Svgr, Video, include_media_dir, svgr,
};
use std::sync::LazyLock;

include_media_dir!(pub struct RoomformFilmMedia, "media", stereo);
pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const PAPER: &str = "#f3eee1";
const GREEN: &str = "#192927";
const AMBER: &str = "#f4ad78";
const SAGE: &str = "#b5caba";
const FONT: &str = "DM Sans";
// Eight pulses of the playlist excerpt, rounded to the closest 30 fps frame.
const BAR_PAIR: usize = 103;
const MUSIC: &str = "BossaAntigua.m4a";

#[derive(Debug, Clone, Copy)]
enum Shot {
    Seat,
    Propagation,
    Mic,
    Setup,
    Sweep,
    Curve,
    Target,
    Verify,
    Compare,
    Export,
    Payoff,
    Kitchen,
}
use Shot::*;

const CUT: [Shot; 12] = [
    Seat,
    Propagation,
    Mic,
    Setup,
    Sweep,
    Curve,
    Target,
    Verify,
    Compare,
    Payoff,
    Export,
    Kitchen,
];
const HIT: f32 = BAR_PAIR as f32 / 30. / 2.;
impl Shot {
    fn frames(self) -> usize {
        BAR_PAIR
            * match self {
                Propagation => 3,
                Compare => 4,
                Seat | Sweep | Verify | Kitchen => 2,
                _ => 1,
            }
    }
    fn seconds(self) -> f32 {
        self.frames() as f32 / 30.
    }
}
fn text<'a>(x: i32, y: i32, size: i32, color: &'a str, words: &'a str) -> Svgr<'a> {
    svgr!(<text x={x} y={y} font-family={FONT} font-size={size} font-weight="500" fill={color}>{words}</text>)
}
fn rattle(t: f32) -> f32 {
    [HIT, HIT * 2., HIT * 3.]
        .into_iter()
        .filter(|hit| t >= *hit)
        .map(|hit| {
            let age = t - hit;
            5. * (-8. * age).exp() * (age * 65.).sin()
        })
        .sum()
}
fn ease(t: f32) -> f32 {
    let n = t.clamp(0., 1.);
    n * n * (3. - 2. * n)
}
fn mark<'a>(color: &'a str) -> Svgr<'a> {
    svgr!(<g><path d="M104 94v13m13-29v45m13-61v76m13-55v39m13-25v12" fill="none" stroke={color} stroke-width="7" stroke-linecap="round"/>
        {text(182,116,48,color,"Roomform")}</g>)
}
// A two-colour bossa record jacket. The sleeve stays still while the record turns.
fn sleeve<'a>(t: f32) -> Svgr<'a> {
    let grooves = (0..7)
        .map(|i| svgr!(<circle r={72+i*5} fill="none" stroke="#718378" stroke-width="1.2"/>))
        .collect::<Vec<_>>();
    svgr!(<g transform="translate(116 693)">
      <g transform={format!("translate(179 99) rotate({})",t*55.)}>
        <circle r="107" fill="#162621"/>{grooves}<circle r="37" fill="#f3c48e"/>
        <path d="M-31 -12L18 -31L31 -9L-17 14Z" fill="#b75539"/><circle r="5" fill="#162621"/>
      </g>
      <g transform="rotate(-5 92 100)"><rect width="179" height="198" fill="#f3e7c7"/>
        <path d="M0 164Q59 127 73 66Q85 13 179 0V38Q125 53 114 99Q96 173 32 198H0Z" fill="#b35138"/>
        <path d="M0 104Q41 71 52 33Q59 13 76 0H120Q88 28 79 63Q60 120 0 151Z" fill="#436d60"/>
        <circle cx="142" cy="150" r="20" fill="#dca34e"/></g>
      {text(321,88,43,GREEN,"Bossa Antigua")}{text(323,140,31,"#514a37","Kevin MacLeod")}
    </g>)
}
static WAVE: LazyLock<String> = LazyLock::new(|| {
    (0..700)
        .map(|i| {
            let u = i as f32 / 699.;
            let amp = 124. * (u * 8.).min(1.).min((1. - u) * 8.);
            let y = 655. - amp * (u * 11. + u * u * 100.).sin();
            format!(
                "{}{:.1} {y:.1}",
                if i == 0 { "M" } else { "L" },
                110. + 1700. * u
            )
        })
        .collect::<Vec<_>>()
        .join(" ")
});

impl Scene for Shot {
    fn name(&self) -> &'static str {
        match self {
            Seat => "Seat",
            Propagation => "Reflections",
            Mic => "Microphone",
            Setup => "Devices",
            Export => "Export",
            Payoff => "Back at the sofa",
            Sweep => "Sweep",
            Curve => "Response",
            Target => "Target",
            Verify => "Calibrate",
            Compare => "Compare",
            Kitchen => "Kitchen",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Frames(self.frames())
    }
    fn audio(&self) -> AudioMap<'_> {
        let cue = |file, at, gain| {
            AudioTrack::new(file, Second(at)..fframes::AudioTimestamp::Eof).gain_db(gain)
        };
        let tracks = match self {
            Seat => [HIT, HIT * 2., HIT * 3.]
                .iter()
                .map(|&at| cue("frame-rattle.wav", at, -7.))
                .collect(),
            Sweep => vec![cue("sweep.wav", 0.9, 0.)],
            Target => vec![cue("switch-click.wav", self.seconds() * 0.46, -5.)],
            Verify => vec![cue("settled.wav", self.seconds() * 0.72, -8.)],
            Payoff => vec![cue("settled.wav", 0.2, -11.)],
            _ => vec![],
        };
        AudioMap::from(tracks)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let phase = frame.index as f32 / self.frames() as f32;
        let paper = matches!(self, Seat | Mic | Setup | Target | Export | Kitchen);
        let fg = if paper { GREEN } else { PAPER };
        let bg = if matches!(self, Seat) {
            "#e6aa77"
        } else if paper {
            PAPER
        } else {
            GREEN
        };
        let art = match self {
            Propagation => paths::overhead(t),
            Setup | Export => {
                let setup = matches!(self, Setup);
                let Some(image) = ctx.get_image(if setup { "setup.png" } else { "eq.png" }) else {
                    return Svgr::empty();
                };
                let width = if setup { 1410. } else { 1700. };
                let height = if setup { 545. } else { 348. };
                let left = (1920. - width) / 2.;
                svgr!(<g>{mark(GREEN)}{text(106,293,88,GREEN,if setup{"Check mic and speakers."}else{"Take your EQ with you."})}
                  <image href={image.href()} x={left} y="347" width={width} height={height}/>
                  {text(110,952,34,"#486152",if setup{"Use the speakers you normally play."}else{"Copy the settings into a compatible player."})}</g>)
            }
            Seat | Mic | Payoff | Kitchen => {
                let kitchen = matches!(self, Kitchen);
                let mic = matches!(self, Mic);
                let (top, bottom) = match self {
                    Seat => ("Bass booming", "on the sofa?"),
                    Payoff => ("Even the frame", "has settled."),
                    Mic => ("Mic at", "ear height."),
                    _ if phase < 0.48 => ("Listening in", "the kitchen?"),
                    _ => ("Measure", "here too."),
                };
                let zoom = if mic {
                    1.17 + 0.20 * ease(phase)
                } else {
                    1.0 + 0.045 * ease(phase)
                };
                // Keep the listener's head stationary as the camera moves closer.
                let pivot = if mic { 750. } else { 474. };
                let offset = if mic { 8. } else { 0. };
                let drawing = room::interior(
                    if mic || matches!(self, Payoff) {
                        4. + t
                    } else {
                        t
                    },
                    kitchen,
                    if matches!(self, Seat) { rattle(t) } else { 0. },
                );
                svgr!(<g>{mark(if paper{GREEN}else{AMBER})}
                  {text(105,414,98,fg,top)}{text(105,530,98,fg,bottom)}
                  <defs><clipPath id="window"><rect x="852" y="214" width="948" height="590" rx="18"/></clipPath></defs>
                  <g clip-path="url(#window)"><g transform={format!("translate({} {}) scale({zoom})",852.+(1.-zoom)*pivot,214.+offset+(1.-zoom)*260.)}>{drawing}</g></g>
                  {if matches!(self,Seat) {sleeve(t)} else {Svgr::empty()}}
                  {if kitchen {svgr!(<g>{text(109,659,39,"#845032","Try “Hear an example”")}
                    {text(108,951,29,"#475e54","Music  /  Bossa Antigua · Kevin MacLeod · CC BY 4.0")}</g>)}else{Svgr::empty()}}
                </g>)
            }
            Sweep => {
                let sweep = ((t - 0.9) / 4.).clamp(0., 1.);
                let x = 110. + 1700. * sweep;
                svgr!(<g>{mark(AMBER)}{text(106,379,102,PAPER,"Measure your room.")}
                  <path d="M110 655H1810" stroke="#51685f" stroke-width="2"/>
                  <path d={WAVE.as_str()} fill="none" stroke="#526962" stroke-width="5"/>
                  <defs><clipPath id="scan"><rect x="100" y="480" width={10.+1700.*sweep} height="365"/></clipPath></defs>
                  <path d={WAVE.as_str()} fill="none" stroke={AMBER} stroke-width="7" clip-path="url(#scan)"/>
                  <circle cx={x} cy="844" r="8" fill={AMBER}/>
                </g>)
            }
            Curve => {
                let Some(img) = ctx.get_image("response.png") else {
                    return Svgr::empty();
                };
                let grow = 1. + 0.035 * ease(phase);
                svgr!(<g>{mark(AMBER)}{text(105,320,99,PAPER,"Find the bass peak.")}
                    <g transform={format!("translate(108 400) scale({grow})")}><image href={img.href()} width="1640" height="470"/></g>
                    {text(110,958,32,SAGE,"Example room measurement")}
                </g>)
            }
            Target => {
                let picked = phase > 0.46;
                let keys = [
                    ("Even balance", "M32 79H495"),
                    ("A little more bass", "M32 53L495 104"),
                ];
                let caps=keys.into_iter().enumerate().map(|(i,(name,path))|{
                    let on=(i==1)==picked;
                    let x=112+i*844;
                    let y=474+if on {7}else{0};
                    svgr!(<g transform={format!("translate({x} {y})")}>
                      <rect width="810" height="227" rx="13" fill="#90998c"/>
                      <rect width="810" height={if on{225}else{217}} rx="13" fill={if on{GREEN}else{"#d9ddd1"}}/>
                      <path d={path} fill="none" stroke={if on{AMBER}else{"#34443c"}} stroke-width="6" stroke-linecap="round"/>
                      {text(32,172,46,if on{PAPER}else{GREEN},name)}
                    </g>)
                }).collect::<Vec<_>>();
                svgr!(<g>{mark(GREEN)}{text(105,340,104,GREEN,"Pick your target.")}{caps}</g>)
            }
            Verify => {
                let index = (phase * 3.).floor().min(2.) as usize;
                let captions = ["Measure Original", "Try up to three", "Retest the best"];
                let pass = captions
                    .into_iter()
                    .enumerate()
                    .map(|(i, s)| {
                        let x = 110 + 566 * i as i32;
                        let fill = if i <= index { AMBER } else { "#5e7167" };
                        svgr!(<g><circle cx={x+22} cy="653" r="16" fill={fill}/>
                      {text(x,759,52,if i==index{PAPER}else{SAGE},s)}</g>)
                    })
                    .collect::<Vec<_>>();
                svgr!(<g>{mark(AMBER)}{text(105,375,103,PAPER,"Auto calibrate.")}
                    <path d="M133 653H1265" fill="none" stroke="#5e7167" stroke-width="4"/>
                    <path d={format!("M133 653h{}",1132.*ease(phase*1.35))} fill="none" stroke={AMBER} stroke-width="4"/>{pass}
                    {text(108,927,34,SAGE,"Keep Original if the improvement doesn’t repeat.")}</g>)
            }
            Compare => result::comparison(t, self.seconds()),
        };
        svgr!(<g><rect width="1920" height="1080" fill={bg}/>{art}</g>)
    }
}

#[derive(Debug)]
pub struct RoomformFilmVideo {
    shots: [Shot; 12],
}
impl RoomformFilmVideo {
    pub fn new() -> Self {
        Self { shots: CUT }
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
        let mut start = 0.;
        let mut bed = Vec::new();
        // Bring the playlist out around the acoustic sweep. For A/B, replay
        // exactly the same samples at identical gain with just the bell changed.
        let music = |at: f32, length: f32, offset: f32| {
            AudioTrack::new(MUSIC, Second(at)..Second(at + length))
                .offset(offset)
                .gain_db(2.)
                .fade_in(0.035)
                .fade_out(0.05)
        };
        for shot in self.shots {
            match shot {
                Sweep => bed.push(music(0., start, 0.).peak(130., 4., 1.1).fade_out(0.45)),
                Compare => {
                    let mid = shot.seconds() / 2.;
                    let post_sweep: f32 = CUT
                        .iter()
                        .take_while(|s| !matches!(s, Sweep))
                        .map(|s| s.seconds())
                        .sum::<f32>()
                        + Sweep.seconds();
                    let reentry = post_sweep - 1.65;
                    bed.push(music(reentry, start - reentry, 3.43).fade_in(0.65));
                    bed.push(music(start, mid, 13.73).peak(130., 8., 1.1));
                    bed.push(music(start + mid, mid, 13.73).peak(130., 2., 1.1));
                    let tail = Payoff.seconds() + Export.seconds() + Kitchen.seconds();
                    bed.push(music(start + 2. * mid, tail, 13.73 + mid).fade_out(1.3));
                }
                _ => {}
            }
            start += shot.seconds();
        }
        AudioMap::from(bed)
    }
    fn define_scenes(&self) -> Scenes<'_> {
        Scenes::from(
            self.shots
                .iter()
                .map(|s| s as &dyn Scene)
                .collect::<Vec<_>>(),
        )
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1920" height="1080">{ctx.render_scenes(&frame)}</svg>)
    }
}
