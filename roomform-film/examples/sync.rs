use fframes::cli::clap;
use fframes::{
    AudioMap, AudioTimestamp::Second, AudioTrack, Color, Duration, EncoderOptions, FFramesContext,
    Frame, RenderOptions, StaticMediaProvider, Svgr, Video, cli, svgr,
};
use fframes_skia_renderer::{SkiaFFramesRenderer, SkiaPipelineConfig, metal::SkiaMetalCtx};
use roomform_film::RoomformFilmMedia;
use std::sync::OnceLock;
const INK: &str = "#1A2527";
const PAPER: &str = "#FFF1D6";
const AMBER: &str = "#FFB369";
const MINT: &str = "#94E4C2";
const SWEEPS: [f32; 3] = [2., 7., 12.];
const PIANO: [f32; 2] = [21., 28.];
fn label(x: i32, y: i32, size: i32, color: &str, s: &str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} fill={color.to_owned()}>{s.to_owned()}</text>)
}
fn levels() -> &'static [f32] {
    static DATA: OnceLock<Vec<f32>> = OnceLock::new();
    DATA.get_or_init(|| {
        include_str!("sync/levels.csv")
            .lines()
            .map(|v| v.parse().unwrap())
            .collect()
    })
}
fn trail(t: f32, start: f32, len: f32, y: i32, color: &str, name: &str) -> Svgr<'static> {
    let elapsed = (t - start).clamp(0., len);
    let frames = (len * 30.) as usize;
    let left = 330.;
    let dx = 844. / (frames - 1) as f32;
    let mut outline = String::new();
    for (i, v) in levels()[(start*30.) as usize..][..frames].iter().enumerate() {
        outline.push_str(&format!("{} {:.1} {:.1}", if i==0 {"M"} else {"L"}, left+i as f32*dx, y as f32-68.*v));
    }
    let width = 844. * elapsed / len;
    let head = left + width;
    let clip = format!("played-{y}");
    let replay = if start == PIANO[0] {
        PIANO[1]
    } else if start == SWEEPS[1] {
        SWEEPS[2]
    } else {
        start
    };
    let cursor = ((t - replay) * 30.).floor() as isize;
    let marker = if cursor >= 0 && cursor < (len * 30.) as isize {
        let v = levels()
            .get((start * 30.) as usize + cursor as usize)
            .copied()
            .unwrap_or(0.);
        svgr!(<circle cx={left+cursor as f32*dx} cy={y as f32-68.*v} r="9" fill={PAPER} stroke={color.to_owned()} stroke-width="4"/>)
    } else {
        Svgr::empty()
    };
    svgr!(<g>{label(68,y-14,35,PAPER,name)}
      <path d={format!("M330 {y}h844")} stroke="#566060" stroke-width="2"/>
      <defs><clipPath id={clip.clone()}><rect x="327" y={y-80} width={if width>0. {width+3.} else {0.}} height="90"/></clipPath></defs>
      <path d={outline.clone()} fill="none" stroke="#828C8C" stroke-width="4" stroke-linejoin="round"/>
      <g clip-path={format!("url(#{clip})")}>
        <path d={format!("{outline} L1174 {y} H330 Z")} fill={color.to_owned()} opacity=".32"/>
        <path d={outline} fill="none" stroke={color.to_owned()} stroke-width="6" stroke-linejoin="round"/>
      </g>{marker}
      {if (start..start+len).contains(&t){svgr!(<path d={format!("M{head} {}v92",y-78)} stroke={PAPER} stroke-width="2"/>)}else{Svgr::empty()}}</g>)
}
struct Study;
impl Video for Study {
    const FPS: usize = 30;
    const WIDTH: usize = 1280;
    const HEIGHT: usize = 720;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(36.)
    }
    fn audio(&self) -> AudioMap<'_> {
        let mut tracks = Vec::new();
        for (i, s) in SWEEPS.into_iter().enumerate() {
            let room = AudioTrack::new("sweep.wav", Second(s)..Second(s + 4.))
                .peak(900., 22., 1.15)
                .gain_db(-14.)
                .fade_in(0.06)
                .fade_out(0.12);
            tracks.push(if i == 0 {
                room
            } else {
                room.peak(900., -21., 1.15)
            });
        }
        let piano = |s: f32, n: f32, offset: f32| {
            AudioTrack::new("gymnopedie.mp3", Second(s)..Second(s + n))
                .offset(offset)
                .fade_in(0.06)
                .fade_out(0.28)
        };
        tracks.push(piano(17., 4., 4.).gain_db(-1.));
        for (i, s) in PIANO.into_iter().enumerate() {
            let room = piano(s, 7., 8.).peak(480., 9., 1.6).peak(900., 9., 3.);
            tracks.push(if i == 0 {
                room.peak(480., 17., 3.).low_shelf(390., -24.).high_shelf(650., -24.).gain_db(-3.6)
            } else {
                room.peak(461., -7.4, 1.99)
                    .peak(981., -9.4, 1.13)
                    .gain_db(0.)
            });
        }
        AudioMap::from(tracks)
    }
    fn render_frame<'a>(&'a self, frame: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let sweep = t < 17.;
        let (tag, title, sub) = if t < 7. {
            (
                "ROOM CHECK   /   SIMULATED",
                "Hear the tone swell?",
                "Gray shows what’s ahead. Color follows the tone.",
            )
        } else if t < 12. {
            (
                "ROOM CHECK   /   CORRECTION ON",
                "The swell gets smaller.",
                "Same rising tone. Same playback setting.",
            )
        } else if sweep {
            (
                "ROOM CHECK   /   REPEAT",
                "Does it work twice?",
                "Listen again. The last two traces should match.",
            )
        } else if t < 21. {
            (
                "PIANO   /   GET YOUR EAR IN",
                "Follow the low piano notes.",
                "Watch the line rise as the low notes sound.",
            )
        } else if t < 28. {
            (
                "PIANO   /   EXAGGERATED ROOM",
                "Hear the hollow piano?",
                "A taller trace means more of this pitch in the chord.",
            )
        } else {
            (
                "PIANO   /   CORRECTED DEMO",
                "Same notes. Full piano.",
                "Compare the lower trace with the same moment above.",
            )
        };
        let traces = if sweep {
            svgr!(<g>{trail(t,2.,4.,365,AMBER,"Room")}{trail(t,7.,4.,465,MINT,"Corrected")}{trail(t,12.,4.,565,MINT,"Check again")}</g>)
        } else if t < 21. {
            trail(t, 17., 4., 450, MINT, "Piano")
        } else {
            svgr!(<g>{trail(t,21.,7.,410,AMBER,"Boxy room")}{trail(t,28.,7.,545,MINT,"Corrected")}</g>)
        };
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720">
            <rect width="1280" height="720" fill={INK}/><rect width="1280" height="231" fill={PAPER}/>
            {label(64,61,28,INK,tag)}{label(59,168,75,INK,title)}
            {traces}<path d="M66 610H1214" stroke="#586566" stroke-width="2"/>
            {label(65,664,35,PAPER,sub)}
            {if !sweep{label(66,707,19,MINT,"Gymnopédie No. 1 · Kevin MacLeod · CC BY 4.0 · excerpt and EQ edits")}else{Svgr::empty()}}
        </svg>)
    }
}
#[derive(Debug, clap::Args)]
struct Args {}
fn main() -> std::process::ExitCode {
    let args = cli::parse::<Args>();
    let media = RoomformFilmMedia::prepare().expect("film media");
    let gpu = SkiaMetalCtx::new(1280, 720).expect("GPU");
    cli::new(
        &Study,
        RenderOptions {
            media: Some(&media),
            video_encoder_options: EncoderOptions {
                preferred_encoder: Some("libx264"),
                ..Default::default()
            },
            ..Default::default()
        },
    )
    .args(args)
    .backend(SkiaFFramesRenderer::new_metal(&gpu, SkiaPipelineConfig::default()).expect("renderer"))
    .run()
}
