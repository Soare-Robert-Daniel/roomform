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
const TRACK: &str = "danse-macabre.m4a";

fn text(x: i32, y: i32, size: i32, fill: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-weight="500" font-size={size} fill={fill}>{words}</text>)
}

// Accents in Danse Macabre, relative to source 8.00 s. Local positive spectral
// flux maxima were checked in both 100–3600 Hz and the 250–1600 Hz violin band.
// The second staff marks accents in the sustained passage, not every note.
const ACCENTS: [f32; 31] = [
    0.74, 1.66, 2.56, 3.15, 3.44, 4.02, 4.29, 4.55, 4.84, 5.14, 5.43, 5.72, 5.99, 6.27, 6.56, 6.84,
    7.12, 7.40, 7.66, 8.58, 9.16, 10.00, 10.85, 11.98, 12.25, 12.78, 13.90, 14.18, 14.48, 15.58,
    15.86,
];

fn rhythm(elapsed: f32, pickup: bool, accent: &'static str) -> Svgr<'static> {
    const LEFT: f32 = 245.;
    const WIDTH: f32 = 1435.;
    let rail = |row| 430. + row as f32 * 117.;
    let x_for = |t: f32| LEFT + WIDTH * (t % 8.) / 8.;
    let marks=ACCENTS.iter().enumerate().map(|(i,&t)|{
        let row=usize::from(t>=8.);
        let y=rail(row);
        let x=x_for(t);
        let age=elapsed-t;
        let hit=!pickup&&(0.0..0.24).contains(&age);
        let color=if hit{WHITE}else if !pickup && age>=0.{accent}else{"#899C8D"};
        if i<3 {
            let number=["1","2","3"][i];
            svgr!(<g><circle cx={x} cy={y} r={if hit{30}else{26}} fill={color}/>
              <text x={x} y={y+13.} text-anchor="middle" font-family="DM Sans" font-size="38" fill={INK}>{number}</text></g>)
        }else{
            let h=if row==0 {31.}else{23.};
            svgr!(<path d={format!("M{} {}l11 -{}",x-5.,y+h/2.,h)} stroke={color} stroke-width={if hit{15}else{9}} stroke-linecap="round"/>)
        }
    }).collect::<Vec<_>>();
    let row = usize::from(elapsed >= 8.);
    let x = if elapsed >= 16. {
        LEFT + WIDTH
    } else {
        x_for(elapsed)
    };
    let y = rail(row);
    svgr!(<g>
      <rect x="149" y="350" width="1624" height="253" rx="10" fill={GLASS}/>
      <path d="M245 430H1680M245 547H1680" stroke="#799084" stroke-width="3"/>
      {text(165,443,35,SAGE,"0s")}{text(165,560,35,SAGE,"8s")}
      {marks}
      <g opacity={if pickup{0.}else{1.}}>
        <path d={format!("M{x:.1} {:.1}v29m0 43v14",y-49.)} stroke={WHITE} stroke-width="4"/>
        <path d={format!("M{} {}l9 12 9 -12Z",x-9.,y-48.)} fill={WHITE}/>
      </g>
    </g>)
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
        let x = 605. + 1030. * i as f64 / (levels.len() - 1) as f64;
        let y = 742. - 5.35 * gain * db;
        let _ = write!(path, "{} {x:.2} {y:.2} ", if i == 0 { "M" } else { "L" });
    }
    path
}

pub fn listen(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let pickup = t < LEAD_IN;
    let switch = LEAD_IN + PASS_SECONDS as f32;
    let correction = t >= switch;
    let elapsed = if correction {
        t - switch
    } else {
        (t - LEAD_IN).max(0.)
    };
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
        "M605 742H1635".to_owned()
    } else {
        trace(curve, 1. - mix)
    };
    let (status, cue) = if pickup {
        (
            "Learn the opening rhythm",
            "Count along when 1, 2 and 3 light up.",
        )
    } else if correction {
        ("B   Corrected", "Can you hear where each note starts?")
    } else {
        (
            "A   Original",
            "Hear the violin as if through a closed door.",
        )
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
      {text(1188,265,38,INK,"SAME 16-SECOND PASSAGE")}
      {rhythm(elapsed,pickup,light)}
      <rect x="149" y="620" width="1624" height="194" rx="9" fill={GLASS}/>
      {text(175,683,44,WHITE,"Room response")}
      <path d="M178 728h50" stroke={AMBER} stroke-width="7"/>{text(247,739,36,AMBER,"Original")}
      <path d="M178 776h50" stroke={PHOSPHOR} stroke-width="7"/>{text(247,787,36,PHOSPHOR,"Corrected")}
      <path d="M605 742H1635" stroke="#51655B" stroke-width="3"/>
      <path d="M1017 645v145" stroke="#5C7567" stroke-width="3" stroke-dasharray="6 8"/>
      <path d={original.as_str()} fill="none" stroke={AMBER} stroke-width="4" stroke-dasharray="12 10"/>
      <path d="M605 742H1635" fill="none" stroke={PHOSPHOR} stroke-width="4" stroke-dasharray="12 10"/>
      <path d={active} fill="none" stroke={light} stroke-width="8" stroke-linejoin="round"/>
      {text(1033,805,32,SAGE,"900 Hz")}
      {text(95,984,68,WHITE,cue)}
    </g>)
}
