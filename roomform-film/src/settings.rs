use fframes::{AudioMap, AudioTimestamp::Second, AudioTrack, Svgr, svgr};
use std::fmt::Write;

type Bell = (f32, f32, f32); // frequency, gain, Q
const ROOM: &[Bell] = &[(480., 9., 1.6), (900., 9., 3.)];

// Output from src/profile.ts::optimize on ROOM sampled at fineFs,
// Even balance, default limits except for the selected algorithm and maxHz.
const FITS: [&[Bell]; 4] = [
    &[],
    &[(486., -1., 3.84)],
    &[(480., -9.5, 1.61)],
    &[(461., -7.4, 1.99), (981., -9.4, 1.13)],
];
const INK: &str = "#191424";
const PAPER: &str = "#fff0ce";
const GREEN: &str = "#d8ff43";
const RED: &str = "#ff503b";
const PURPLE: &str = "#8964f6";

pub fn audio() -> AudioMap<'static> {
    let tracks = FITS
        .iter()
        .enumerate()
        .map(|(i, cuts)| {
            let start = 4. * i as f32;
            let mut track = AudioTrack::new("funkorama.m4a", Second(start)..Second(start + 4.))
                .offset(25.72)
                .gain_db([-3.3, -3.2, -1.9, -1.6][i])
                .fade_in(0.018)
                .fade_out(0.035);
            for &(hz, gain, q) in ROOM.iter().chain(cuts.iter()) {
                track = track.peak(hz, gain, q);
            }
            track
        })
        .collect::<Vec<_>>();
    AudioMap::from(tracks)
}

fn response(f: f32, bands: &[Bell]) -> f32 {
    bands
        .iter()
        .map(|&(hz, g, q)| {
            let a = 10f32.powf(g / 40.);
            let r = f / hz;
            let d = (1. - r * r).powi(2);
            let w = (r / q).powi(2);
            10. * ((d + w * a * a) / (d + w / (a * a))).log10()
        })
        .sum()
}

fn label(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} fill={color}>{words}</text>)
}

pub fn bench(t: f32) -> Svgr<'static> {
    let i = ((t / 4.) as usize).min(3);
    let age = t % 4.;
    let ease = 1. - (-age * 12.).exp();
    let x = |f: f32| 720. + 990. * (f / 200.).log2() / 3.;
    let mut before = String::new();
    let mut now = String::new();
    for n in 0..180 {
        let f = 200. * 2f32.powf(n as f32 / 179. * 3.);
        let untreated = response(f, ROOM);
        let old = response(f, FITS[i.saturating_sub(1)]);
        let cuts = old + (response(f, FITS[i]) - old) * ease;
        let op = if n == 0 { "M" } else { "L" };
        let _ = write!(before, "{op}{:.1} {:.1} ", x(f), 679. - untreated * 23.);
        let _ = write!(
            now,
            "{op}{:.1} {:.1} ",
            x(f),
            679. - (untreated + cuts) * 23.
        );
    }
    let names = ["Original", "Light touch", "Auto match", "Auto match"];
    let details = ["BYPASS", "500 Hz", "500 Hz", "1 kHz"];
    let explanation = [
        "Hear both peaks in the uncorrected riff.",
        "Light touch makes one small cut near 480 Hz.",
        "Auto match cuts the lower peak more deeply.",
        "Raise the limit. Auto match can reach both peaks.",
    ];
    // Indexed rotary switch: three fixed positions, with a damped step between limits.
    let positions = [-118., -25., -25., 63.];
    let dial =
        positions[i.saturating_sub(1)] + (positions[i] - positions[i.saturating_sub(1)]) * ease;
    let depths = [0., 1., 9.5, 9.4];
    let meter = -58.
        + (depths[i.saturating_sub(1)] + (depths[i] - depths[i.saturating_sub(1)]) * ease) * 10.;
    let ticks=(0..=10).map(|k|svgr!(<path transform={format!("rotate({} 350 0)", -58+k*10)} d="M350 -133v15" stroke={INK} stroke-width="4"/>)).collect::<Vec<_>>();
    let dial_ticks=(0..=20).map(|k|svgr!(<path transform={format!("rotate({} 310 652)", -127+k*11)} d="M310 532v9" stroke={PAPER} stroke-width="3"/>)).collect::<Vec<_>>();
    let grid=(0..=10).map(|n|svgr!(<path d={format!("M{} 421V772",720+n*99)} stroke="#627869" opacity=".35" stroke-width="2"/>)).collect::<Vec<_>>();
    let limit = x(if i == 3 { 500. + 500. * ease } else { 500. });
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
      <path d="M0 0H1920V218L0 270Z" fill={PURPLE}/>
      {label(92,105,38,INK,"CROSS-EXAMINATION    /    SIMULATED ROOM")}
      {label(85,208,92,INK,"One riff. Four settings.")}
      <rect x="78" y="281" width="1756" height="596" rx="26" fill="#c6bdab" stroke={INK} stroke-width="7"/>
      <rect x="104" y="309" width="478" height="541" rx="12" fill="#332c3d"/>
      <rect x="127" y="330" width="432" height="151" rx="8" fill="#edd3a1" stroke={INK} stroke-width="5"/>
      <g transform="translate(-10 495)">{ticks}
        <path transform={format!("rotate({meter} 350 0)")} d="M346 0L350 -129L354 0Z" fill="#a43425"/>
      </g>
      <rect x="117" y="478" width="453" height="39" fill="#332c3d"/>
      {label(159,467,27,INK,"0")}{label(245,465,24,INK,"DEEPEST CUT")}{label(447,467,24,INK,"10 dB")}
      {dial_ticks}
      <circle cx="310" cy="657" r="87" fill={INK}/><circle cx="310" cy="648" r="79" fill="#a49e97" stroke={INK} stroke-width="5"/>
      <circle cx="310" cy="646" r="63" fill="#d0c9b8" stroke="#887d73" stroke-width="3"/>
      <path d="M310 632v-56" transform={format!("rotate({dial} 310 652)")} stroke={INK} stroke-width="9"/>
      {label(137,733,23,PAPER,"RANGE")} {label(437,733,27,GREEN,details[i])}
      <rect x="129" y="765" width="426" height="67" rx="5" fill="#151c18"/>
      <circle cx="154" cy="798" r="7" fill={if i==0{RED}else{GREEN}}/>
      {label(180,813,37,GREEN,names[i])}
      <rect x="611" y="307" width="1191" height="544" rx="18" fill="#625b58"/>
      <rect x="622" y="318" width="1167" height="522" rx="12" fill="#15241f"/>{grid}
      <path d="M720 445H1710M720 560H1710M720 794H1710" stroke="#627869" stroke-width="2" opacity=".45"/>
      {label(700,366,36,PAPER,"Room response")} {label(1444,366,32,PAPER,"Even balance")}
      <path d="M720 679H1710" stroke={PAPER} stroke-width="3" stroke-dasharray="9 10"/>
      <path d={format!("M{limit} 400V765")} opacity={if i==0{0.}else{0.7}} stroke={PURPLE} stroke-width="5" stroke-dasharray="12 9"/>
      <path d={before} fill="none" stroke={RED} stroke-width="5" stroke-dasharray="8 8"/>
      <path d={now} fill="none" stroke={if i==0{RED}else{GREEN}} stroke-width="10"/>
      {label(1070,828,35,PAPER,"480 Hz")}{label(1380,828,35,PAPER,"900 Hz")}
      {label(93,987,53,INK,explanation[i])}
    </g>)
}
