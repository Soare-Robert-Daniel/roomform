mod room;
use fframes::{
    AudioMap, AudioTimestamp::*, AudioTrack, Color, Duration, FFramesContext, Frame, Scene, Scenes,
    Svgr, Video, include_media_dir, svgr,
};

include_media_dir!(pub struct RoomformFilmMedia, "media", stereo);
pub const WIDTH: usize = 1920;
pub const HEIGHT: usize = 1080;
const FONT: &str = "DM Sans";
const PAPER: &str = "#f3eee1";
const INK: &str = "#1c2a29";
const COPPER: &str = "#f3aa77";

#[derive(Debug, Clone, Copy)]
enum Shot {
    Seat,
    Setup,
    Measure,
    Curve,
    Target,
    Calibrate,
    Listen,
    Kitchen,
}
use Shot::*;

impl Shot {
    fn seconds(self) -> f32 {
        match self {
            Seat | Setup => 8.5,
            Measure | Curve => 9.,
            Target => 9.,
            Calibrate => 10.,
            Listen => 16.,
            Kitchen => 9.,
        }
    }
    fn voice(self) -> &'static str {
        match self {
            Seat => "seat.wav",
            Setup => "check.wav",
            Measure => "measure.wav",
            Curve => "curve.wav",
            Target => "target.wav",
            Calibrate => "auto.wav",
            Listen => "listen.wav",
            Kitchen => "export.wav",
        }
    }
}

fn label<'a>(x: i32, y: i32, size: i32, color: &'static str, text: &'static str) -> Svgr<'a> {
    svgr!(<text x={x} y={y} font-family={FONT} font-weight="500" font-size={size} fill={color}>{text}</text>)
}
fn photo<'a>(ctx: &FFramesContext<'a, '_>, name: &str, x: i32, y: i32, w: i32, h: i32) -> Svgr<'a> {
    let Some(img) = ctx.get_image(name) else {
        return Svgr::empty();
    };
    svgr!(<image href={img.href()} x={x} y={y} width={w} height={h} preserveAspectRatio="xMidYMid meet"/>)
}
fn ease(t: f32) -> f32 {
    let n = t.clamp(0., 1.);
    n * n * (3. - 2. * n)
}
fn title<'a>(a: &'static str, b: &'static str) -> Svgr<'a> {
    svgr!(<g>{label(104,340,88,PAPER,a)}{label(104,435,88,PAPER,b)}</g>)
}
impl Scene for Shot {
    fn name(&self) -> &'static str {
        match self {
            Seat => "Seat",
            Setup => "Setup",
            Measure => "Sweep",
            Curve => "Response",
            Target => "Target",
            Calibrate => "Verify",
            Listen => "Audition",
            Kitchen => "Kitchen",
        }
    }
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(self.seconds())
    }
    fn audio(&self) -> AudioMap<'_> {
        let mut tracks = vec![AudioTrack::new(self.voice(), Second(0.35)..Eof).voice()];
        if matches!(self, Measure) {
            tracks.push(AudioTrack::new("sweep.wav", Second(4.5)..Eof).gain_db(-4.));
        }
        if matches!(self, Listen) {
            tracks.push(AudioTrack::new("before.wav", Second(8.)..Second(12.)).gain_db(-2.));
            tracks.push(AudioTrack::new("after.wav", Second(12.)..Second(16.)).gain_db(-2.));
        }
        AudioMap::from(tracks)
    }
    fn render_frame<'a>(&'a self, frame: Frame, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let enter = ease(t / 0.55);
        let rise = 14. * (1. - enter);
        let light = matches!(self, Setup | Curve | Listen);
        let fg = if light { INK } else { PAPER };
        let secondary = if light { "#455b55" } else { "#becbc1" };
        let chapter = match self {
            Seat => "The listening seat",
            Setup => "Input and output",
            Measure => "The measurement",
            Curve => "Example room",
            Target => "Listening target",
            Calibrate => "Auto calibration",
            Listen => "Simulated listening example",
            Kitchen => "A different listening position",
        };
        let art = match self {
            Seat | Kitchen => {
                let kitchen = matches!(self, Kitchen);
                let scene = room::interior(t, kitchen);
                let (l1, l2, desc, desc2) = if kitchen {
                    (
                        "Take the EQ",
                        "with you.",
                        "Copy the settings into your player.",
                        "Measure again for a new listening spot.",
                    )
                } else {
                    (
                        "Why is the",
                        "bass booming?",
                        "The speakers play the same notes.",
                        "Roomform measures what reaches you.",
                    )
                };
                let footer = if kitchen {
                    photo(ctx, "eq.png", 104, 692, 686, 139)
                } else {
                    Svgr::empty()
                };
                let tag = if kitchen {
                    "Kitchen counter"
                } else {
                    "Soundbar or bookshelf speakers"
                };
                svgr!(<g>{title(l1,l2)}{label(108,549,33,"#c5d0c6",desc)}{label(108,596,33,"#c5d0c6",desc2)}
                    <g transform="translate(845 206)">{scene}</g>
                    {label(849,850,30,"#acbfb3",tag)}{footer}
                    {if kitchen {label(106,927,35,COPPER,"Try “Hear an example” in Roomform.")} else {Svgr::empty()}}
                </g>)
            }
            Setup => {
                let highlight = 331. + 200. * ease((t - 4.) / 0.55);
                svgr!(<g>
                    {label(104,264,83,INK,"Start where you listen.")}
                    {photo(ctx,"setup.png",704,270,1096,456)}
                    {label(108,427,42,INK,"Microphone at ear height.")}
                    {label(108,507,34,secondary,"Choose your input, then play")}
                    {label(108,553,34,secondary,"a test tone through your speakers.")}
                    <path d={format!("M673 {highlight}v65")} stroke="#b36139" stroke-width="8" stroke-linecap="round"/>
                    {label(710,784,30,secondary,"Setup  /  Microphone and speaker checks")}
                </g>)
            }
            Measure => {
                let scan = ((t - 4.5) / 4.).clamp(0., 1.);
                let wave = (0..560)
                    .map(|i| {
                        let u = i as f32 / 559.;
                        let x = 112. + 1690. * u;
                        let env = (u * 12.).min(1.).min((1. - u) * 12.);
                        let y = 640. - (u * 8. + u * u * 110.).sin() * 95. * env;
                        format!("{}{x:.1} {y:.1}", if i == 0 { "M" } else { "L" })
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                svgr!(<g>{label(104,278,86,PAPER,"Send a tone through the room.")}
                  {label(108,366,38,secondary,"The microphone records four seconds of rising pitch.")}
                  <path d="M110 640H1808" stroke="#667570" stroke-width="2"/>
                  <path d={wave} fill="none" stroke={COPPER} stroke-width="5"/>
                  <rect x={115.+scan*1688.} y="520" width={(1.-scan)*1688.+1.} height="239" fill="#192927" opacity="0.86"/>
                  <path d={format!("M{} 510v257",113.+scan*1688.)} stroke="#f0efdc" stroke-width="3"/>
                  {label(108,837,34,secondary,"Low frequencies")}{label(1512,837,34,secondary,"High frequencies")}
                </g>)
            }
            Curve => {
                let x = 190. + ease((t - 1.) / 2.5) * 230.;
                svgr!(<g>{label(104,258,84,INK,"See which notes stand out.")}
                  {label(108,337,36,secondary,"Blue is the example measurement. Orange estimates the change against the target.")}
                  {photo(ctx,"response.png",108,392,1704,490)}
                  <path d={format!("M{x:.1} 902h94")} stroke="#346994" stroke-width="5"/>
                  {label(108,954,30,secondary,"Example data  /  Room response at one listening position")}
                </g>)
            }
            Target => {
                let move_to_style = ease((t - 3.8) / 0.65);
                let key_x = 478. + 1012. * move_to_style;
                let key_width = 331. - 38. * move_to_style;
                svgr!(<g>{label(104,260,84,PAPER,"Choose the sound you want.")}
                    {label(108,341,36,secondary,"Shift + 1–4 changes the target. Keys 1–6 choose the correction style.")}
                    {photo(ctx,"presets.png",108,393,1704,411)}
                    <rect x={key_x} y="450" width={key_width} height="105" rx="8" fill="none" stroke={COPPER} stroke-width="5"/>
                    {label(110,920,34,COPPER,"Try A little more bass, then Light touch.")}
                </g>)
            }
            Calibrate => {
                let pass = if t < 2.8 {
                    0
                } else if t < 6.4 {
                    1
                } else {
                    2
                };
                let stages = [
                    "Measure Original",
                    "Try up to three settings",
                    "Repeat the best result",
                ];
                let steps=stages.into_iter().enumerate().map(|(i,s)|{
                    let y=515+88*i as i32;
                    svgr!(<g><circle cx="125" cy={y-10} r="9" fill={if i==pass {COPPER}else{"#63766c"}}/>
                        {label(158,y,42,if i==pass{PAPER}else{"#a7b8ac"},s)}</g>)
                }).collect::<Vec<_>>();
                svgr!(<g>{label(104,278,86,PAPER,"Test the correction.")}{label(108,360,37,secondary,"Choose a target, then press Auto calibrate.")}
                  {steps}{photo(ctx,"calibrate.png",1040,249,695,560)}
                  {label(108,902,33,"#becbc1","Roomform keeps Original if the improvement doesn’t repeat.")}
                </g>)
            }
            Listen => {
                let corrected = t >= 12.;
                let stamp = if corrected {
                    "S   /   Corrected"
                } else {
                    "A   /   Original"
                };
                let source = if corrected {
                    "corrected.png"
                } else {
                    "player.png"
                };
                let progress = if t < 8. { 0. } else { ((t - 8.) % 4.) / 4. };
                svgr!(<g>{label(104,263,84,INK,"Switch on the same passage.")}
                  {label(108,342,36,secondary,"Use A and S to compare while the music plays.")}
                  {photo(ctx,source,108,430,1704,230)}
                  {label(110,786,54,INK,stamp)}
                  <path d="M665 768H1800" stroke="#c5cabb" stroke-width="9"/>
                  <path d={format!("M665 768h{}",1.+1135.*progress)} stroke="#b56c47" stroke-width="9"/>
                  {label(110,915,32,secondary,"Simulated A/B  /  Same phrase twice. Listen to the weight of the bass.")}
                </g>)
            }
        };
        svgr!(<g>
          <rect width="1920" height="1080" fill={if light {PAPER}else{"#192927"}}/>
          <path d="M108 87v12m11-25v39m11-57v69m11-49v37m11-27v14" fill="none" stroke={if light{"#a75e38"}else{COPPER}} stroke-width="6" stroke-linecap="round"/>
          {label(177,106,38,fg,"Roomform")}{label(1280,103,30,secondary,chapter)}
          <path d="M108 151H1812" stroke={if light {"#b4beb2"}else{"#4b6159"}} stroke-width="2"/>
          <g transform={format!("translate(0 {rise:.1})")}>{art}</g>
        </g>)
    }
}

#[derive(Debug)]
pub struct RoomformFilmVideo {
    shots: [Shot; 8],
}
impl RoomformFilmVideo {
    pub fn new() -> Self {
        Self {
            shots: [
                Seat, Setup, Measure, Curve, Target, Calibrate, Listen, Kitchen,
            ],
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
        AudioMap::none()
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
