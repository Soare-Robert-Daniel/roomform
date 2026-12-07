use fframes::cli::clap;
use fframes::{
    AudioMap, Color, Duration, EncoderOptions, FFramesContext,
    Frame, RenderOptions, StaticMediaProvider, Svgr, Video, cli, svgr,
};
use fframes_skia_renderer::{SkiaFFramesRenderer, SkiaPipelineConfig, metal::SkiaMetalCtx};
use roomform_film::RoomformFilmMedia;
use roomform_film::listening_demo;
struct Study;
impl Video for Study {
    const FPS: usize = 30;
    const WIDTH: usize = 1280;
    const HEIGHT: usize = 720;
    const BACKGROUND_COLOR: Color = Color::BLACK;
    fn duration(&self) -> Duration<'_> {
        Duration::Seconds(listening_demo::DURATION)
    }
    fn audio(&self) -> AudioMap<'_> {
        let mut tracks = listening_demo::sweeps(0.);
        tracks.extend(listening_demo::piano(listening_demo::SWEEP_DURATION));
        AudioMap::from(tracks)
    }
    fn render_frame<'a>(&'a self, frame: Frame, _: &FFramesContext<'a, '_>) -> Svgr<'a> {
        let t = frame.seconds() as f32;
        svgr!(<svg xmlns="http://www.w3.org/2000/svg" width="1280" height="720">{listening_demo::picture(t)}</svg>)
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
