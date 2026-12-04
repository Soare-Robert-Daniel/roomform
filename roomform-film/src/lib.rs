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
    Mic,
    Sweep,
    Curve,
    Target,
    Verify,
    Compare,
    Kitchen,
}
use Shot::*;

fn text<'a>(x: i32, y: i32, size: i32, color: &'a str, words: &'a str) -> Svgr<'a> {
    svgr!(<text x={x} y={y} font-family={FONT} font-size={size} font-weight="500" fill={color}>{words}</text>)
}
fn ease(t: f32) -> f32 {
    let n = t.clamp(0., 1.);
    n * n * (3. - 2. * n)
}
fn mark<'a>(color: &'a str) -> Svgr<'a> {
    svgr!(<g><path d="M104 94v13m13-29v45m13-61v76m13-55v39m13-25v12" fill="none" stroke={color} stroke-width="7" stroke-linecap="round"/>
        {text(182,116,48,color,"Roomform")}</g>)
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
            Mic => "Microphone",
            Sweep => "Sweep",
            Curve => "Response",
            Target => "Target",
            Verify => "Calibrate",
            Compare => "Compare",
            Kitchen => "Kitchen",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Frames(if matches!(self, Compare) {
            2 * BAR_PAIR
        } else {
            BAR_PAIR
        })
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let phase = frame.index as f32 / BAR_PAIR as f32;
        let paper = matches!(self, Mic | Target | Kitchen);
        let fg = if paper { GREEN } else { PAPER };
        let bg = if paper { PAPER } else { GREEN };
        let art = match self {
            Seat | Mic | Kitchen => {
                let kitchen = matches!(self, Kitchen);
                let mic = matches!(self, Mic);
                let (top, bottom) = match self {
                    Seat => ("Bass booming", "on the sofa?"),
                    Mic => ("Mic at", "ear height."),
                    _ => ("Tune your", "listening spot."),
                };
                let zoom = if mic {
                    1.17 + 0.20 * ease(phase)
                } else {
                    1.0 + 0.045 * ease(phase)
                };
                // Keep the listener's head stationary as the camera moves closer.
                let pivot = if mic { 750. } else { 474. };
                let offset = if mic { 8. } else { 0. };
                let drawing = room::interior(if mic { 4. + t } else { t }, kitchen);
                svgr!(<g>{mark(if paper{GREEN}else{AMBER})}
                  {text(105,414,98,fg,top)}{text(105,530,98,fg,bottom)}
                  <defs><clipPath id="window"><rect x="852" y="214" width="948" height="590" rx="18"/></clipPath></defs>
                  <g clip-path="url(#window)"><g transform={format!("translate({} {}) scale({zoom})",852.+(1.-zoom)*pivot,214.+offset+(1.-zoom)*260.)}>{drawing}</g></g>
                  {if kitchen {svgr!(<g>{text(109,659,39,"#845032","Try “Hear an example”")}
                    {text(108,951,29,"#475e54","Music  /  Bossa Antigua · Kevin MacLeod · CC BY 4.0")}</g>)}else{Svgr::empty()}}
                </g>)
            }
            Sweep => {
                let sweep = ease(phase);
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
                let captions = ["Original", "Test corrections", "Verify"];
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
                    <path d={format!("M133 653h{}",1132.*ease(phase*1.35))} fill="none" stroke={AMBER} stroke-width="4"/>{pass}</g>)
            }
            Compare => {
                let on = frame.index >= BAR_PAIR;
                let switches=[("A","Original"),("S","Corrected")].into_iter().enumerate().map(|(i,(key,name))|{
                    let selected=(i==1)==on;
                    let x=109+850*i as i32;
                    svgr!(<g transform={format!("translate({x} 480)")}>
                        <rect width="844" height="221" rx="10" fill={if selected{"#a8734c"}else{"#43534e"}}/>
                        <rect x="2" y={if selected{6}else{1}} width="840" height="211" rx="9" fill={if selected{"#4d3e31"}else{"#283b37"}}/>
                        {text(42,138,67,if selected{PAPER}else{SAGE},name)}
                        <rect x="694" y="68" width="76" height="76" rx="6" fill="none" stroke={if selected{AMBER}else{SAGE}} stroke-width="3"/>
                        {text(714,123,45,if selected{AMBER}else{SAGE},key)}</g>)
                }).collect::<Vec<_>>();
                svgr!(<g>{mark(AMBER)}{text(105,337,102,PAPER,"Hear the difference.")}{switches}
                    {text(110,882,34,SAGE,"Example EQ · same track")}</g>)
            }
        };
        svgr!(<g><rect width="1920" height="1080" fill={bg}/>{art}</g>)
    }
}

#[derive(Debug)]
pub struct RoomformFilmVideo {
    shots: [Shot; 8],
}
impl RoomformFilmVideo {
    pub fn new() -> Self {
        Self {
            shots: [Seat, Mic, Sweep, Curve, Target, Verify, Compare, Kitchen],
        }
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
        // Keep source time continuous across the audition switch. Only the bell changes.
        let switch = (7 * BAR_PAIR) as f32 / 30.;
        let end = (9 * BAR_PAIR) as f32 / 30.;
        let overlap = 0.025;
        AudioMap::from([
            AudioTrack::new(MUSIC, Second(0.)..Second(switch + overlap))
                .gain_db(4.)
                .fade_in(0.10)
                .fade_out(overlap),
            AudioTrack::new(MUSIC, Second(switch)..Second(end))
                .offset(switch)
                .peak(130., -6., 1.1)
                .gain_db(4.)
                .fade_in(overlap)
                .fade_out(1.1),
        ])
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
