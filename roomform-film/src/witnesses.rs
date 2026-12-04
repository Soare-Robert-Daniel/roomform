// Funkorama's ensemble plays the same passage under both band boosts.
use fframes::{Svgr, svgr};
use std::f32::consts::TAU;

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const RED: &str = "#FF503B";
const LIME: &str = "#D8FF43";
const VIOLET: &str = "#8964F6";

fn text(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} font-weight="500" fill={color}>{words}</text>)
}

// A cut-paper electric guitar dancing on its jack lead. The flyaway plectrum,
// strings and cable move separately from the body on every strum.
fn guitar(beat: f32, pulse: f32) -> Svgr<'static> {
    let strum = (beat * 2.).fract();
    let recoil = (-9. * strum).exp();
    let bounce = (beat * TAU).cos();
    let strings = (0..5).map(|i| {
        let y=200.+i as f32*6.;
        svgr!(<path d={format!("M145 {y}Q286 {} 399 {}L633 {}",y-1.-10.*recoil, y-18., y-35.)} fill="none" stroke={PAPER} stroke-width="2.5"/>)
    }).collect::<Vec<_>>();
    let frets = (0..9)
        .map(|i| {
            let x = 365 + i * 29;
            svgr!(<path d={format!("M{x} {}l4 55",171-i*2)} stroke={PAPER} stroke-width="4"/>)
        })
        .collect::<Vec<_>>();
    svgr!(<g transform={format!("translate(185 {}) rotate({} 290 245)",178.+14.*bounce, -19.+4.*bounce+3.*pulse)} stroke={INK} stroke-linejoin="round" stroke-linecap="round">
       <path d={format!("M154 316Q120 {} 212 413T438 428q88 -22 130 21",399.+25.*bounce)} fill="none" stroke-width="10"/>
       <path d="M67 198Q51 167 78 146Q109 119 146 136Q185 158 216 122Q243 90 272 83Q257 127 286 141Q310 154 341 141L354 226Q304 208 285 233Q269 256 289 286Q249 289 213 266Q173 248 145 277Q90 329 43 291Q7 262 36 228Z" fill={RED} stroke-width="12"/>
       <path d="M111 202Q131 150 178 166Q209 178 240 147Q244 178 283 177L326 176L329 216L257 219Q224 227 221 246Q186 221 148 244Z" fill={PAPER} stroke-width="6"/>
       <path d="M282 172L606 143l8 61-326 28Z" fill={INK}/>{frets}
       <path d="M599 141l47-18 71 4 5 38-69 45-44-8Z" fill={LIME} stroke-width="8"/>
       <path d="M640 121l-4-16m28 15-3-18m27 20 1-17m-53 99 5 15m21-26 8 13m16-27 10 13" fill="none" stroke-width="8"/>
       <path d="M145 187l3 52m31-63 7 62m48-72 7 58" fill="none" stroke-width="13"/>{strings}
       <circle cx="208" cy="260" r="8" fill={LIME} stroke-width="4"/>
       <g transform={format!("translate(239 {}) rotate({})",128.+70.*recoil,-25.+50.*strum)}>
         <path d="M0 -21Q27 -25 31 -8L14 31Q5 41 -1 31L-26 -1Q-32 -19 0 -21Z" fill={VIOLET} stroke-width="7"/>
       </g></g>)
}

fn kit(beat: f32, pulse: f32) -> Svgr<'static> {
    let kick = (-9. * beat.fract()).exp();
    let backbeat = (-9. * (beat * 0.5 + 0.5).fract()).exp();
    let hat = (-8. * (beat * 2.).fract()).exp();
    svgr!(<g transform="translate(134 149)" stroke={INK} stroke-linecap="round" stroke-linejoin="round">
      <path d="M122 204v295m0-60-79 63m79-63 72 56M577 185v311m0-74-63 80m63-80 65 67" fill="none" stroke-width="11"/>
      <g transform={format!("rotate({} 120 193)",hat*11.-3.)}><path d="M4 197q67-29 113-23q59-7 131 17q-82 21-244 6Z" fill={LIME} stroke-width="9"/><path d="M21 218q109 17 202-2" fill="none" stroke-width="10"/></g>
      <g transform={format!("rotate({} 570 172)",backbeat*10.-3.)}><path d="M448 177q83-32 119-35q76-3 138 27q-95 34-257 8Z" fill={LIME} stroke-width="9"/></g>
      <g transform={format!("translate(0 {})",pulse*6.)}>
        <path d="M153 254l8 79q62 23 138-3l11-78Z" fill={PAPER} stroke-width="10"/>
        <ellipse cx="231" cy="253" rx="80" ry="22" fill={VIOLET} stroke-width="9"/>
        <path d="M169 276l26 57 23-52 25 54 32-56" fill="none" stroke-width="5"/>
        <path d="M451 236l12 94q54 24 113 4l13-87Z" fill={RED} stroke-width="10"/>
        <ellipse cx="519" cy="241" rx="70" ry="21" fill={PAPER} stroke-width="8"/>
      </g>
      <g transform={format!("translate(374 395) scale({})",1.+0.065*kick+0.035*pulse)}>
        <path d="M-85-96l-48 41q-56 95 18 153l44 29Z" fill={RED} stroke-width="10"/>
        <circle r="125" fill={LIME} stroke-width="13"/><circle r="105" fill={INK} stroke-width="3"/>
        <circle r={53.+22.*kick} fill="none" stroke={PAPER} stroke-width="9"/><circle r="17" fill={RED} stroke-width="4"/>
      </g>
      <g transform={format!("rotate({} 118 69)",-22.+43.*hat)}><path d="M115 69l109 132" stroke-width="16"/><path d="M115 69l109 132" stroke={PAPER} stroke-width="7"/></g>
      <g transform={format!("rotate({} 382 84)",23.-48.*backbeat)}><path d="M382 84l-111 121" stroke-width="16"/><path d="M382 84l-111 121" stroke={PAPER} stroke-width="7"/></g>
    </g>)
}

pub fn lineup(t: f32, pulse: f32) -> Svgr<'static> {
    let first = t < 4.;
    let age = t % 4.;
    let beat = age / 0.59;
    let pulse = pulse.clamp(0., 1.);
    let spot = if first { LIME } else { RED };
    let stage = if first { VIOLET } else { RED };
    let enter = (1. - age / 0.38).clamp(0., 1.).powi(3);
    let wave=(0..3).map(|i|{
        let p=(beat*0.5+i as f32/3.).fract();
        let r=75.+p*487.;
        svgr!(<ellipse cx="488" cy="420" rx={r} ry={0.69*r} fill="none" stroke={PAPER} opacity={0.7*(1.-p)} stroke-width={5.+pulse*9.}/>)
    }).collect::<Vec<_>>();
    let ticks=(0..15).map(|i|{
        let x=1093+i*45;
        let active=(i as f32) < (pulse*12.+2.);
        svgr!(<rect x={x} y="834" width="32" height="42" fill={if active{spot}else{"#453d50"}}/>)
    }).collect::<Vec<_>>();
    svgr!(<g><rect width="1920" height="1080" fill={INK}/>
      <path d="M0 0H1070L952 1080H0Z" fill={stage}/>
      <defs><clipPath id="clubStage"><path d="M56 185L984 120L897 848L74 908Z"/></clipPath></defs>
      <g clip-path="url(#clubStage)"><rect x="50" y="114" width="946" height="809" fill={INK}/>
        <path d={format!("M{} 110l-198 740 732-21L{} 110Z",440.+130.*(age*0.9).sin(),765.+58.*(age*1.1).cos())} fill={stage}/>
        <g transform="translate(20 30)">{wave}</g>
        <g transform={format!("translate({} 64)",-210.*enter)}>{if first{guitar(beat,pulse)}else{kit(beat,pulse)}}</g>
      </g>
      <g transform="rotate(-3 480 834)"><rect x="80" y="815" width="808" height="110" fill={PAPER} stroke={INK} stroke-width="8"/>
        {text(110,889,58,INK,if first{"EXHIBIT C  /  480 Hz"}else{"EXHIBIT D  /  900 Hz"})}</g>
      <rect x="1087" y="189" width="646" height="76" fill={spot}/>{text(1106,244,45,INK,"FUNKORAMA   /   ROOM TEST")}
      {text(1079,446,109,PAPER,if first{"Hear that"}else{"Catch that"})}
      {text(1078,585,109,spot,if first{"boxy sound?"}else{"nasal ring?"})}
      {text(1089,713,47,PAPER,if first{"One band boosted."}else{"Same riff. Higher peak."})}{ticks}
    </g>)
}
