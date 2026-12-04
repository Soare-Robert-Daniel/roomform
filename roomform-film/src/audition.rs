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
    let corrected = t >= 6.;
    let age = t % 6.;
    let accent = if corrected { LIME } else { RED };
    let side = if corrected { "S" } else { "A" };
    let data = ctx
        .get_audio(super::SCORE)
        .map(|a| a.get_frame_data(1400, ((29. + t) * 30.).round() as usize, 30))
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
    let tilt = if corrected { 3. } else { -5. };
    let screws = [(34,34),(866,34),(34,475),(866,475)].map(|(x,y)| svgr!(<g transform={format!("translate({x} {y})")}><circle r="12" fill={PAPER}/><path d="M-7 0H7M0 -7V7" stroke={INK} stroke-width="3"/></g>));
    let ribbon = (0..15).map(|i|svgr!(<rect x={i*135-110} y="0" width="43" height="45" transform="skewX(-35)" fill={INK}/>)).collect::<Vec<_>>();
    svgr!(<g>
      <rect width="1920" height="1080" fill={PAPER}/>
      <path d="M1080 0H1920V1080H840Z" fill={VIOLET}/>
      <g transform="translate(0 29)"><rect width="1920" height="45" fill={accent}/>{ribbon}</g>
      {label(88,208,38,INK,"THE LISTENING TEST     /     SIMULATED ROOM")}
      {label(81,405,132,INK,if corrected{"Corrected."}else{"Original."})}
      {label(90,513,51,INK,if corrected{"Same riff. Same gain."}else{"Listen for the bass note"})}
      {label(90,583,51,INK,if corrected{"Less boom at the sofa."}else{"that takes over."})}
      <rect x="92" y="672" width="76" height="70" rx="9" fill={INK}/>
      {label(111,725,51,PAPER,side)} {label(190,722,36,INK,if corrected{"Hear the correction"}else{"Hear the original"})}
      <path d="M94 905H780" stroke={INK} stroke-width="2"/><path d={trace} fill="none" stroke={INK} stroke-width="6"/>
      <g transform={format!("translate(910 273) rotate({tilt} 450 250)")}>
        <rect x="15" y="25" width="900" height="510" rx="30" fill={INK}/>
        <rect width="900" height="510" rx="30" fill={accent} stroke={INK} stroke-width="12"/>
        <rect x="49" y="43" width="802" height="335" rx="21" fill={PAPER} stroke={INK} stroke-width="7"/>
        {label(84,118,48,INK,if corrected{"SIDE S     /     CORRECTED"}else{"SIDE A     /     ORIGINAL"})}
        <path d="M65 142H836" stroke={INK} stroke-width="6"/>
        <rect x="122" y="158" width="656" height="194" rx="95" fill={INK}/>
        {spool(252,t,86.-3.*age)} {spool(649,t,67.+3.*age)}
        <path d="M324 261H577" stroke={accent} stroke-width="4"/>
        <path d="M148 504L198 405H702L753 504Z" fill={VIOLET} stroke={INK} stroke-width="7"/>
        <circle cx="252" cy="471" r="13" fill={INK}/><circle cx="650" cy="471" r="13" fill={INK}/>
        {label(324,469,37,INK,"EXHIBIT   130 Hz")}{Vec::from(screws)}
      </g>
      <rect x="90" y="1005" width="1740" height="8" fill={INK}/>
      <rect x="90" y="995" width={1.+1740.*age/6.} height="18" fill={accent} stroke={INK} stroke-width="3"/>
    </g>)
}
