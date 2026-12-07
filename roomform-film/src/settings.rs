use fframes::{AudioMap, Svgr, svgr};
use std::fmt::Write;

const TAKE: f32 = 10.;
pub const DURATION: f32 = TAKE * 2.;
const INK: &str = "#191424";
const PAPER: &str = "#fff0ce";
const GREEN: &str = "#d8ff43";

// The app's “Gentler high notes” target, referenced to 1 kHz.
// Exaggerate the target contrast for this listening illustration.
const EMPHASIS: f32 = 2.5;
const SHAPE: [(f32, f32); 12] = [
    (20., 1.75),
    (31., 2.25),
    (63., 2.5),
    (125., 2.15),
    (250., 1.5),
    (500., 0.75),
    (1000., 0.),
    (2000., -0.75),
    (4000., -1.65),
    (8000., -2.7),
    (16000., -3.7),
    (20000., -4.05),
];

fn target_db(hz: f32) -> f32 {
    let pair = SHAPE.windows(2).find(|pair| hz <= pair[1].0).unwrap();
    let [(lo, a), (hi, b)] = [pair[0], pair[1]];
    EMPHASIS * (a + (b - a) * (hz / lo).ln() / (hi / lo).ln())
}

pub fn audio() -> AudioMap<'static> {
    let phrase = |start, trim| {
        super::score::track("fiddles-mcginty.m4a", start..start + TAKE, 12., trim)
            .fade_in(0.2)
            .fade_out(0.3)
    };
    let mut softer = phrase(TAKE, -6.7);
    for pair in SHAPE.windows(2) {
        let [(lo, a), (hi, b)] = [pair[0], pair[1]];
        softer = softer.high_shelf((lo * hi).sqrt(), EMPHASIS * (b - a));
    }
    AudioMap::from([phrase(0., -7.5), softer])
}

fn line(x: i32, y: i32, size: i32, color: &str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} fill={color.to_string()}>{words}</text>)
}

// 100 ms RMS from the two rendered takes, 1.8–4.5 kHz, shared scale.
const BRIGHTNESS: [[u8; 100]; 2] = [
    [
        68, 145, 167, 134, 146, 177, 212, 182, 194, 206, 153, 147, 157, 148, 149, 148, 155, 140,
        210, 255, 207, 176, 170, 149, 160, 193, 232, 213, 147, 131, 125, 131, 184, 209, 186, 235,
        152, 153, 173, 136, 168, 153, 195, 145, 140, 148, 227, 215, 163, 122, 145, 130, 134, 151,
        163, 141, 172, 182, 203, 227, 213, 211, 183, 179, 249, 211, 143, 148, 168, 174, 144, 188,
        143, 201, 255, 213, 165, 164, 165, 164, 178, 249, 215, 154, 151, 138, 100, 134, 196, 172,
        226, 180, 160, 157, 130, 173, 168, 169, 124, 50,
    ],
    [
        36, 77, 88, 71, 77, 93, 113, 93, 97, 104, 79, 78, 86, 79, 78, 81, 84, 75, 106, 126, 103,
        92, 89, 78, 80, 101, 121, 104, 75, 67, 65, 70, 99, 110, 98, 118, 79, 78, 86, 73, 89, 80,
        99, 78, 77, 79, 115, 107, 83, 65, 72, 66, 69, 81, 87, 75, 88, 94, 104, 115, 109, 110, 95,
        91, 122, 105, 72, 79, 89, 92, 79, 102, 79, 102, 130, 105, 85, 86, 87, 83, 90, 118, 100, 77,
        80, 73, 51, 68, 101, 88, 112, 94, 83, 79, 69, 91, 87, 86, 65, 27,
    ],
];

pub fn bench(t: f32) -> Svgr<'static> {
    let softer = t >= TAKE;
    let (name, cue, color) = if softer {
        (
            "Gentler high notes",
            "Same tune. Hear the softer edge on each stroke?",
            GREEN,
        )
    } else {
        (
            "Even balance",
            "Listen for the bright edge of the fiddle.",
            "#F5BE81",
        )
    };
    let mut path = String::new();
    for n in 0..=160 {
        let x = n as f32 / 160.;
        let hz = 30. * 400_f32.powf(x);
        let db = if softer { target_db(hz) } else { 0. };
        write!(
            path,
            "{}{} {}",
            if n == 0 { "M" } else { "L" },
            155. + 1610. * x,
            604. - 18. * db
        )
        .unwrap();
    }
    let elapsed = (t % TAKE) / TAKE;
    let bars = BRIGHTNESS[usize::from(softer)].iter().enumerate().map(|(i, value)| {
        let height = 4. + 66. * f32::from(*value) / 255.;
        svgr!(<rect x={715+11*i} y={966.-height} width="8" height={height} rx="2" fill={if (i as f32)<100.*elapsed {INK} else {"#AFA597"}}/>)
    }).collect::<Vec<_>>();
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
        {line(95,105,43,INK,"FIDDLES McGINTY   /   LISTEN TO THE HIGH NOTES")}
        {line(88,276,116,INK,name)}
        {line(96,365,50,INK,cue)}
        <rect x="95" y="426" width="1730" height="432" rx="14" fill={INK}/>
        <path d="M155 604H1765" stroke="#78747A" fill="none" stroke-width="4" stroke-dasharray="10 13"/>
        <path d={path} fill="none" stroke={color} stroke-width="10" stroke-linecap="round"/>
        {line(150,806,39,PAPER,"Low notes")}{line(835,806,39,PAPER,"Middle")}{line(1540,806,39,PAPER,"High notes")}
        {line(96,957,43,INK,"Bright edge of the sound")}
        {bars}

        {line(96,1033,28,INK,"Fiddles McGinty · Kevin MacLeod · CC BY 4.0 · Target differences exaggerated for this demo")}
    </g>)
}

pub const EXPLAIN: f32 = 6.;
pub fn purpose() -> Svgr<'static> {
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
          {line(96,140,48,INK,"IN A PLAYER WITH ONE EQ")}
          {line(90,358,110,INK,"Apply the filters once.")}
          {line(96,530,61,INK,"Enter Roomform’s values in your player’s EQ.")}
          {line(96,640,61,INK,"Those filters are your room correction.")}
          <path d="M102 834H1735m-38-25 38 25-38 25" stroke={INK} stroke-width="7" fill="none"/></g>)
}
