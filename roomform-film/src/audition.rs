use fframes::{FFramesContext, Svgr, svgr};
use std::fmt::Write;

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const LIME: &str = "#D8FF43";
const RED: &str = "#FF503B";
const VIOLET: &str = "#8964F6";

fn label(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} font-weight="500" fill={color}>{words}</text>)
}

fn spool(x: i32, t: f32, radius: f32) -> Svgr<'static> {
    let holes = (0..6).map(|i| svgr!(<rect transform={format!("rotate({})", i * 60)} x="-9" y="-44" width="18" height="22" rx="4" fill={INK}/>)).collect::<Vec<_>>();
    svgr!(<g transform={format!("translate({x} 255)")}>
        <circle r={radius} fill="#574439" stroke={INK} stroke-width="8"/>
        <circle r={radius-11.} fill="none" stroke="#846C52" stroke-width="3"/>
        <g transform={format!("rotate({})", t*126.)}>
            <circle r="57" fill={PAPER} stroke={INK} stroke-width="6"/>{holes}<circle r="18" fill={INK}/>
        </g>
    </g>)
}

pub fn listen(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let second = t >= 6.;
    let age = t % 6.;
    let accent = LIME;
    let side = if second { "2" } else { "1" };
    // Display the same source waveform for both takes so the graphic cannot reveal the vote.
    let data = ctx
        .get_audio("funkorama.m4a")
        .map(|a| {
            a.get_frame_data(
                1400,
                ((super::score::TAKE_OFFSET + age) * 30.).round() as usize,
                30,
            )
        })
        .unwrap_or(&[]);
    let mut trace = String::new();
    for (i, &v) in data.iter().step_by(8).enumerate() {
        let _ = write!(
            trace,
            "{} {:.1} {:.1} ",
            if i == 0 { "M" } else { "L" },
            94. + i as f32 * 3.9,
            905. - v * 118.
        );
    }
    let tilt = -4.;
    let screws = [(34,34),(866,34),(34,475),(866,475)].map(|(x,y)| svgr!(<g transform={format!("translate({x} {y})")}><circle r="12" fill={PAPER}/><path d="M-7 0H7M0 -7V7" stroke={INK} stroke-width="3"/></g>));
    let ribbon = (0..15).map(|i|svgr!(<rect x={i*135-110} y="0" width="43" height="45" transform="skewX(-35)" fill={INK}/>)).collect::<Vec<_>>();
    svgr!(<g>
      <rect width="1920" height="1080" fill={PAPER}/>
      <path d="M1080 0H1920V1080H840Z" fill={VIOLET}/>
      <g transform="translate(0 29)"><rect width="1920" height="45" fill={accent}/>{ribbon}</g>
      {label(88,208,38,INK,"THE LISTENING TEST     /     SIMULATED ROOM")}
      {label(81,405,132,INK,if second{"Take two."}else{"Take one."})}
      {label(90,513,51,INK,"Listen for the knock")}
      {label(90,583,51,INK,"and the nasal ring.")}
      <rect x="92" y="672" width="76" height="70" rx="9" fill={INK}/>
      {label(111,725,51,PAPER,side)} {label(190,722,36,INK,"Blind audition")}
      <path d="M94 905H780" stroke={INK} stroke-width="2"/><path d={trace} fill="none" stroke={INK} stroke-width="6"/>
      <g transform={format!("translate(910 273) rotate({tilt} 450 250)")}>
        <rect x="15" y="25" width="900" height="510" rx="30" fill={INK}/>
        <rect width="900" height="510" rx="30" fill={accent} stroke={INK} stroke-width="12"/>
        <rect x="49" y="43" width="802" height="335" rx="21" fill={PAPER} stroke={INK} stroke-width="7"/>
        {label(84,118,48,INK,if second{"WITNESS TAPE   /   02"}else{"WITNESS TAPE   /   01"})}
        <path d="M65 142H836" stroke={INK} stroke-width="6"/>
        <rect x="122" y="158" width="656" height="194" rx="95" fill={INK}/>
        {spool(252,t,86.-3.*age)} {spool(649,t,67.+3.*age)}
        <path d="M324 261H577" stroke={accent} stroke-width="4"/>
        <path d="M148 504L198 405H702L753 504Z" fill={VIOLET} stroke={INK} stroke-width="7"/>
        <circle cx="252" cy="471" r="13" fill={INK}/><circle cx="650" cy="471" r="13" fill={INK}/>
        {label(324,469,37,INK,"JURY COPY")}{Vec::from(screws)}
      </g>
      <rect x="90" y="1005" width="1740" height="8" fill={INK}/>
      <rect x="90" y="995" width={1.+1740.*age/6.} height="18" fill={accent} stroke={INK} stroke-width="3"/>
    </g>)
}

/// Measured bands are shown on a log-frequency axis. This graph depicts the
/// simulated filters alone, before the presentation's playback loudness match.
pub fn reveal(t: f32) -> Svgr<'static> {
    let corrected = ((t / 2.) as usize) % 2 == 1;
    let accent = if corrected { LIME } else { RED };
    let x = |hz: f32| 230. + 1480. * (hz / 220.).log2() / 3.;
    let bell = |hz: f32, center: f32, q: f32, db: f32| {
        let a = 10_f32.powf(db / 40.);
        let r = hz / center;
        let delta = (1. - r * r).powi(2);
        let width = (r / q).powi(2);
        10. * ((delta + width * a * a) / (delta + width / (a * a))).log10()
    };
    let path = |gain| {
        let mut line = String::new();
        for i in 0..250 {
            let hz = 220. * 2_f32.powf(3. * i as f32 / 249.);
            let db = bell(hz, 480., 1.6, gain) + bell(hz, 900., 3., gain);
            let _ = write!(
                line,
                "{} {:.1} {:.1} ",
                if i == 0 { "M" } else { "L" },
                x(hz),
                800. - db * 27.
            );
        }
        line
    };
    let markers = [(480., "480 Hz"), (900., "900 Hz")].map(|(hz,name)| {
        let xx = x(hz);
        svgr!(<g><path d={format!("M{xx} 456V815")} stroke={PAPER} opacity=".35" stroke-width="2" stroke-dasharray="9 12"/>
        <text x={xx} y="883" text-anchor="middle" fill={PAPER} font-family="DM Sans" font-size="44">{name}</text></g>)
    });
    let cursor = 230. + 1480. * (t % 2.) / 2.;
    svgr!(<g>
      <rect width="1920" height="1080" fill={INK}/>
      <path d="M75 82L1120 56L1126 151L79 167Z" fill={LIME}/>
      {label(99,133,45,INK,"VERDICT     /     TAKE 2 WAS CORRECTED")}
      {label(81,337,118,PAPER,if corrected{"Take 2. Peaks cut."}else{"Take 1. Peaks exposed."})}
      <rect x="83" y="406" width="1750" height="522" fill="#30263F" stroke={VIOLET} stroke-width="5"/>
      <path d="M230 800H1710" stroke={PAPER} stroke-width="3" stroke-dasharray="12 10"/>
      {Vec::from(markers)}
      <path d={path(9.)} fill="none" stroke={RED} opacity={if corrected{0.45}else{0.8}} stroke-width="6" stroke-dasharray="13 10"/>
      <path d={path(if corrected{0.}else{9.})} stroke={accent} fill="none" stroke-width="12"/>
      <circle cx={cursor} cy="906" r="7" fill={accent}/>
      {label(87,1007,42,PAPER,"Same two seconds on repeat. Two EQ cuts change the tone.")}
    </g>)
}
