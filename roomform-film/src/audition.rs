// Fixed listening desk. The musical phrase and its time axis repeat with the A/B switch.
use fframes::{FFramesContext, Svgr, svgr};
use std::fmt::Write;
use std::sync::OnceLock;

const INK: &str = "#1D2524";
const ENAMEL: &str = "#E8E2CD";
const WHITE: &str = "#FFF6DB";
const SAGE: &str = "#8C9C8D";
const AMBER: &str = "#FFB568";
const GLASS: &str = "#15221E";
const PHOSPHOR: &str = "#CEF1AE";
const LEAD_IN: f32 = 6.;
const PASS_SECONDS: usize = 16;
const FRAMES_PER_SECOND: usize = 30;
const TRACK: &str = "danse-macabre.m4a";

fn text(x: i32, y: i32, size: i32, fill: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-weight="500" font-size={size} fill={fill}>{words}</text>)
}

struct Phrase {
    line: String,
    levels: Vec<f32>,
}
fn phrase(ctx: &FFramesContext<'_, '_>) -> &'static Phrase {
    static DATA: OnceLock<Phrase> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut levels = vec![0.; PASS_SECONDS * FRAMES_PER_SECOND];
        if let Some(recording) = ctx.get_audio(TRACK) {
            let first = (super::score::GUIDED_OFFSET * 30.).round() as usize;
            let block = recording.sample_rate() as usize / 30;
            for (i, power) in levels.iter_mut().enumerate() {
                let samples = recording.get_frame_data(block, first + i, 30);
                *power = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32)
                    .sqrt();
            }
        }
        let max = levels.iter().copied().fold(0.001, f32::max);
        for level in &mut levels {
            *level = (*level / max).sqrt();
        }
        let mut line = String::new();
        for (i, &height) in levels.iter().enumerate() {
            let x = 1160. + i as f32 * 550. / (levels.len() - 1) as f32;
            let h = 1. + height * 19.;
            let _ = write!(line, "M{x:.1} {:.1}v{:.1} ", 263. - h, 2. * h);
        }
        Phrase { line, levels }
    })
}

// The exact peaking and S=1 shelf transfer functions used by the soundtrack,
// before its loudness-match gain. The axis is logarithmic from 225 Hz to 7.2 kHz.
fn room_curve(sample_rate: f64) -> Vec<f64> {
    use std::f64::consts::TAU;
    let (center, db, q) = super::score::GUIDED_BELL;
    let (shelf, shelf_db) = super::score::GUIDED_HIGH_SHELF;
    let w = TAU * f64::from(center) / sample_rate;
    let amp = 10_f64.powf(f64::from(db) / 40.);
    let alpha = w.sin() / (2. * f64::from(q));
    let bell = (
        [1. + alpha * amp, -2. * w.cos(), 1. - alpha * amp],
        [1. + alpha / amp, -2. * w.cos(), 1. - alpha / amp],
    );
    let w = TAU * f64::from(shelf) / sample_rate;
    let a = 10_f64.powf(f64::from(shelf_db) / 40.);
    let c = w.cos();
    let k = a.sqrt() * w.sin() * std::f64::consts::SQRT_2;
    let shelf = (
        [
            a * ((a + 1.) + (a - 1.) * c + k),
            -2. * a * ((a - 1.) + (a + 1.) * c),
            a * ((a + 1.) + (a - 1.) * c - k),
        ],
        [
            (a + 1.) - (a - 1.) * c + k,
            2. * ((a - 1.) - (a + 1.) * c),
            (a + 1.) - (a - 1.) * c - k,
        ],
    );
    let mut levels = Vec::with_capacity(301);
    for i in 0..=300 {
        let u = i as f64 / 300.;
        let theta = TAU * 225. * 2_f64.powf(5. * u) / sample_rate;
        let power = |[a, b, c]: [f64; 3]| {
            let re = a + b * theta.cos() + c * (2. * theta).cos();
            let im = b * theta.sin() + c * (2. * theta).sin();
            re * re + im * im
        };
        let db = 10. * (power(bell.0) / power(bell.1) * power(shelf.0) / power(shelf.1)).log10();
        levels.push(db);
    }
    levels
}

fn trace(levels: &[f64], gain: f64) -> String {
    let mut path = String::new();
    for (i, &db) in levels.iter().enumerate() {
        let x = 290. + 1375. * i as f64 / (levels.len() - 1) as f64;
        let y = 610. - 11. * gain * db;
        let _ = write!(path, "{} {x:.2} {y:.2} ", if i == 0 { "M" } else { "L" });
    }
    path
}

pub fn listen(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let pickup = t < LEAD_IN;
    let switch = LEAD_IN + PASS_SECONDS as f32;
    let correction = t >= switch;
    let phrase = phrase(ctx);
    let elapsed = if correction {
        t - switch
    } else {
        (t - LEAD_IN).max(0.)
    };
    let level = phrase.levels[((elapsed * 30.) as usize).min(phrase.levels.len() - 1)];
    let progress = (elapsed / PASS_SECONDS as f32).clamp(0., 1.);
    let cursor = 1160. + 550. * progress;
    static CURVE: OnceLock<Vec<f64>> = OnceLock::new();
    let curve = CURVE.get_or_init(|| {
        room_curve(
            ctx.get_audio(TRACK)
                .map(|a| a.sample_rate() as f64)
                .filter(|r| *r > 0.)
                .unwrap_or(44100.),
        )
    });
    static ORIGINAL: OnceLock<String> = OnceLock::new();
    let original = ORIGINAL.get_or_init(|| trace(curve, 1.));
    let glide = f64::from(((t - switch) / 0.42).clamp(0., 1.));
    let mix = glide * glide * (3. - 2. * glide);
    let active = if mix == 0. {
        original.clone()
    } else if mix == 1. {
        "M290 610H1665".to_owned()
    } else {
        trace(curve, 1. - mix)
    };
    let grid=(0..=5).map(|i|svgr!(<path d={format!("M{} 433V738",290.+275.*i as f32)} stroke="#35463C" stroke-width="2"/>)).collect::<Vec<_>>();
    let (status, cue) = if pickup {
        (
            "Listen for the violin",
            "You’ll hear the same passage twice.",
        )
    } else if correction {
        (
            "B   Corrected",
            "Hear the bright edge return to the strings.",
        )
    } else {
        ("A   Original", "Hear the nasal ring and muffled highs.")
    };
    let light = if correction { PHOSPHOR } else { AMBER };
    let screws=[(119,221),(1801,221),(119,829),(1801,829)].map(|(x,y)|svgr!(<g transform={format!("translate({x} {y})")}><circle r="9" fill="#939183"/><path d="M-5 3l10 -6" stroke={INK} stroke-width="2"/></g>));
    svgr!(<g>
      <rect width="1920" height="1080" fill="#353C37"/>
      <path d="M0 0h1920v105H0Z" fill={INK}/>
      {text(98,72,37,WHITE,"ROOMFORM    /    LISTENING DESK")}
      {text(1488,72,37,SAGE,"SIMULATED ROOM")}
      <rect x="83" y="185" width="1756" height="687" rx="25" fill="#151B18"/>
      <rect x="83" y="177" width="1756" height="677" rx="25" fill={ENAMEL}/>
      <path d="M109 181h1705" stroke="#FFFAE7" stroke-width="4"/>{Vec::from(screws)}
      {text(153,286,if pickup{79}else{90},INK,status)}
      {text(156,330,32,"#575E53","Danse Macabre    /    Violin passage")}
      {text(1160,222,31,INK,"SAME 16 SECONDS")}
      <rect x="1144" y="235" width="584" height="59" rx="8" fill={GLASS}/>
      <path d={phrase.line.as_str()} fill="none" stroke="#90A494" stroke-width="1"/>
      <g opacity={if pickup{0.}else{1.}}><path d={format!("M{cursor} 239v50")} stroke={light} stroke-width="4"/>
      <circle cx={cursor} cy="263" r={3.+level*2.} fill={light}/></g>
      <rect x="148" y="361" width="1625" height="449" rx="11" fill={GLASS}/>
      {grid}
      <path d="M290 445H1665M290 720H1665" stroke="#35463C" stroke-width="2"/>
      {text(153,459,40,WHITE,"+15 dB")}{text(192,623,40,WHITE,"0 dB")}{text(153,733,40,WHITE,"−10 dB")}
      <path d={original.as_str()} fill="none" stroke={AMBER} stroke-width="5" stroke-dasharray="14 12"/>
      <path d="M290 610H1665" fill="none" stroke={PHOSPHOR} stroke-width="5" stroke-dasharray="14 12"/>
      <path d={active} fill="none" stroke={light} stroke-width="11" stroke-linejoin="round"/>
      {text(885,460,48,AMBER,"Original")}{text(1215,589,48,PHOSPHOR,"Corrected")}
      {text(287,784,44,WHITE,"225 Hz")}{text(765,784,46,WHITE,"900 Hz")}{text(1520,784,44,WHITE,"7.2 kHz")}
      {text(95,984,68,WHITE,cue)}
    </g>)
}
