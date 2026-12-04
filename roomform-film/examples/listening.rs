use fframes::cli::clap;
use fframes::{
    AudioMap, AudioTimestamp::Second, AudioTrack, Color, Duration, EncoderOptions, FFramesContext,
    Frame, RenderOptions, StaticMediaProvider, Svgr, Video, cli, include_media_dir, svgr,
};
use fframes_skia_renderer::{SkiaFFramesRenderer, SkiaPipelineConfig, metal::SkiaMetalCtx};

include_media_dir!(pub struct Media, "listening-media", stereo);
const BAR_PAIR: f32 = 4.8;
const SOURCE: f32 = 9.6;
const PAPER: &str = "#F3E6C7";
const INK: &str = "#201B26";
const CORAL: &str = "#F57652";

#[derive(Debug)]
struct Listening;
impl Video for Listening {
    const FPS: usize = 30;
    const WIDTH: usize = 1280;
    const HEIGHT: usize = 720;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(19.2)
    }
    fn audio(&self) -> AudioMap<'_> {
        let cue = |start: f32, end: f32, offset: f32, trim: f32| {
            AudioTrack::new("funk-trunk.mp3", Second(start)..Second(end))
                .offset(offset)
                .gain_db(trim)
                .fade_in(0.012)
                .fade_out(0.015)
        };
        AudioMap::from([
            cue(0., BAR_PAIR, SOURCE - BAR_PAIR, -6.).fade_in(0.14),
            cue(BAR_PAIR, 2. * BAR_PAIR, SOURCE, -6.8)
                .peak(450., 4.5, 0.8)
                .high_shelf(1550., -12.),
            cue(2. * BAR_PAIR, 4. * BAR_PAIR, SOURCE, -6.).fade_out(0.85),
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let (tag, big, second, caption) = if t < BAR_PAIR {
            (
                "LISTEN FOR THE DRUMS",
                "Hear that",
                "sharp snap?",
                "Keep that sound in mind.",
            )
        } else if t < 2. * BAR_PAIR {
            (
                "FIRST TAKE",
                "Same groove.",
                "Take A.",
                "Listen to the snap over the bass.",
            )
        } else if t < 3. * BAR_PAIR {
            (
                "SECOND TAKE",
                "Same groove.",
                "Take B.",
                "Can you hear the snap more clearly?",
            )
        } else {
            (
                "THE REVEAL",
                "Take B was",
                "corrected.",
                "A added room EQ. B played the recording.",
            )
        };
        let sticks = (0..10).map(|i| {
            let x=642+i*56;
            svgr!(<g><path d={format!("M{x} 406v88")} stroke={INK} stroke-width="8"/>
                <rect x={x-8} y="436" width="16" height="25" rx="4" fill="#F6C486" stroke={INK} stroke-width="4"/></g>)
        }).collect::<Vec<_>>();
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720">
            <rect width="1280" height="720" fill={PAPER}/>
            <rect x="588" y="0" width="692" height="643" fill="#743948"/>
            <g transform="rotate(-13 930 365)">
              <ellipse cx="966" cy="500" rx="307" ry="68" fill="#532936"/>
              <path d="M629 359Q930 449 1213 359V477C1190 581 654 576 629 474Z" fill={CORAL} stroke={INK} stroke-width="9"/>
              {sticks}
              <ellipse cx="921" cy="362" rx="292" ry="89" fill="#F7DC9C" stroke={INK} stroke-width="9"/>
              <ellipse cx="921" cy="360" rx="272" ry="72" fill="none" stroke="#BC8567" stroke-width="4"/>
              <path d="M630 474C649 565 1180 573 1213 480" fill="none" stroke={INK} stroke-width="11"/>
              <path d="M859 330L1181 118" stroke={INK} stroke-width="18" stroke-linecap="round"/>
              <path d="M855 326L1178 115" stroke="#F0BE7F" stroke-width="11" stroke-linecap="round"/>
            </g>
            <g font-family="DM Sans" fill={INK}>
              <text x="54" y="78" font-size="29">"Roomform"</text>
              <path d="M55 108H531" stroke="#988979" stroke-width="2"/>
              <text x="57" y="212" font-size="22" letter-spacing="2">{tag}</text>
              <text x="50" y="334" font-size="79">{big}</text>
              <text x="50" y="421" font-size="79">{second}</text>
              <text x="57" y="564" font-size={if t>=3.*BAR_PAIR {23}else{26}}>{caption}</text>
            </g>
            <rect y="643" width="1280" height="77" fill={INK}/>
            <g fill={PAPER} font-family="DM Sans" font-size="21">
              <text x="55" y="691">"Funk Trunk   /   Ketsa"</text>
              <text x="730" y="691">"CC BY 4.0   ·   Excerpt, EQ and level edits"</text>
            </g>
        </svg>)
    }
}

#[derive(Debug, clap::Args)]
struct Args {}
fn main() -> std::process::ExitCode {
    let args = cli::parse::<Args>();
    let media = Media::prepare().expect("music and font");
    let gpu = SkiaMetalCtx::new(1280, 720).expect("GPU context");
    cli::new(
        &Listening,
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
