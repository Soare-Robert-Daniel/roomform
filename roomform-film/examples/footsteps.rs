use fframes::cli::clap;
use fframes::{
    AudioMap, AudioTimestamp::Second, AudioTrack, Color, Duration, EncoderOptions, FFramesContext,
    Frame, RenderOptions, StaticMediaProvider, Svgr, Video, cli, include_media_dir, svgr,
};
use fframes_skia_renderer::{SkiaFFramesRenderer, SkiaPipelineConfig, metal::SkiaMetalCtx};

include_media_dir!(pub struct Media, "listening-media", stereo);
const BAR_PAIR: f32 = 5.52;
const END: f32 = 19.5;
const PAPER: &str = "#F3E6C7";
const INK: &str = "#201B26";

#[derive(Debug)]
struct Listening;
impl Video for Listening {
    const FPS: usize = 30;
    const WIDTH: usize = 1280;
    const HEIGHT: usize = 720;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(END)
    }
    fn audio(&self) -> AudioMap<'_> {
        let cue = |start: f32, end: f32, offset: f32, trim: f32| {
            AudioTrack::new("sneaky-snitch.mp3", Second(start)..Second(end))
                .offset(offset)
                .gain_db(trim)
                .fade_in(0.012)
                .fade_out(0.015)
        };
        AudioMap::from([
            cue(0., BAR_PAIR, 0., -1.).fade_in(0.06),
            cue(BAR_PAIR, 2. * BAR_PAIR, BAR_PAIR, -4.2).peak(430., 10., 1.),
            cue(2. * BAR_PAIR, END, BAR_PAIR, -1.).fade_out(0.65),
        ])
    }
    fn render_frame<'a>(&'a self, frame: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        let (tag, big, second, caption) = if t < BAR_PAIR {
            ("SNEAKY SNITCH", "Hear the", "footsteps?", "Follow the little plucked notes.")
        } else if t < 2. * BAR_PAIR {
            ("TAKE A", "Room sound", "switched on.", "An exaggerated room resonance.")
        } else if t < 3. * BAR_PAIR {
            ("TAKE B", "Same steps.", "Listen again.", "Can you pick out each pluck?")
        } else {
            ("THE REVEAL", "Take B was", "corrected.", "The extra room resonance is gone.")
        };
        // Restart the projected walk with the repeated musical phrase.
        let local = if t < BAR_PAIR { t } else if t < 2. * BAR_PAIR { t - BAR_PAIR } else { t - 2. * BAR_PAIR };
        let beat = 60. / 87.;
        let prints = (0..8).map(|i| {
            let age = local - i as f32 * beat;
            let alpha = if age < 0. { 0. } else { (age / 0.09).min(1.) * (1. - 0.6 * (age / 1.5).min(1.)) };
            let x = 660 + 70 * i + if i % 2 == 0 { 14 } else { -14 };
            let y = 538 - 52 * i + if i % 2 == 0 { 19 } else { -19 };
            let rotation = if i % 2 == 0 { 42 } else { 60 };
            svgr!(<g transform={format!("translate({x} {y}) rotate({rotation})")} opacity={alpha}>
                <path d="M-15 -7 C-26 -45 -13 -57 2 -56 C25 -55 24 -29 14 -6 Q0 2 -15 -7Z" fill={INK}/>
                <path d="M-13 2 Q0 7 12 2 L11 17 Q0 27 -12 17Z" fill={INK}/>
            </g>)
        }).collect::<Vec<_>>();
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720">
            <rect width="1280" height="720" fill={PAPER}/>
            <rect x="588" width="692" height="643" fill="#ABC9AB"/>
            <path d="M588 124H1280 M588 312H1280 M588 500H1280 M758 0V124 M1090 0V124 M895 124V312 M730 312V500 M1080 312V500 M895 500V643" fill="none" stroke="#90B39A" stroke-width="2"/>
            {prints}
            <g font-family="DM Sans" fill={INK}>
              <text x="54" y="78" font-size="29">"Roomform"</text>
              <path d="M55 108H531" stroke="#988979" stroke-width="2"/>
              <text x="57" y="212" font-size="22" letter-spacing="2">{tag}</text>
              <text x="50" y="334" font-size="64">{big}</text>
              <text x="50" y="421" font-size="64">{second}</text>
              <text x="57" y="564" font-size={if t>=3.*BAR_PAIR {23}else{26}}>{caption}</text>
            </g>
            <rect y="643" width="1280" height="77" fill={INK}/>
            <g fill={PAPER} font-family="DM Sans" font-size="21">
              <text x="55" y="691">"Sneaky Snitch   /   Kevin MacLeod"</text>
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
