// Two instrument portraits give each short ear-training example a visual identity.
use fframes::{Svgr, svgr};

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const RED: &str = "#FF503B";
const LIME: &str = "#D8FF43";
const VIOLET: &str = "#8964F6";

fn type_at(x: i32, y: i32, px: i32, color: &'static str, text: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-size={px} font-family="DM Sans" font-weight="500" fill={color}>{text}</text>)
}

fn box_keys(t: f32) -> Svgr<'static> {
    let knock = (-8. * (t * 2.).fract()).exp();
    let keys = (0..7)
        .map(|k| {
            let hit = (t * 4.) as i32 % 7 == k;
            svgr!(<g transform={format!("translate({} {})",k*36,if hit{7.}else{0.})}>
          <path d="M0 0h34v67l-34 4Z" fill={if hit{LIME}else{PAPER}} stroke={INK} stroke-width="4"/>
          </g>)
        })
        .collect::<Vec<_>>();
    svgr!(<g stroke={INK} stroke-width="8" stroke-linecap="round" stroke-linejoin="round">
      <path d="M186 329l-35 88m145-86 46 69" fill="none" stroke-width="15"/>
      <path d="M158 398q-21 -12 -41 8l-29 12q-23 13 0 25q36 8 81 -14l6 -17Z M333 391q13 -19 33 -7l39 22q18 17 -10 23q-53 4 -78 -12Z" fill={PAPER}/>
      <g transform={format!("translate({} {}) rotate({} 255 220)",-7.*knock,-8.*knock,-3.*knock)}>
        <path d="M101 127l197 -52 112 56 -4 182 -218 62 -92 -59Z" fill={RED}/>
        <path d="M101 127l197 -52 112 56 -215 65Z" fill={PAPER}/>
        <path d="M98 128l95 66 -4 179 -92 -59Z" fill={VIOLET}/>
        <path d="M185 102l80 57 41 -12 -82 -57Z" fill={LIME} stroke-width="4"/>
        <path d="M108 258l66 45m-64 -27 63 43m-63 -23 57 38" fill="none" stroke-width="3"/>
        <g transform="matrix(.79 -.22 0 .76 196 264)">{keys}</g>
        <path d="M230 216l41 -7m38 -14 46 -20" fill="none" stroke-width="10"/>
        <ellipse cx="255" cy="225" rx="8" ry="13" fill={INK}/><ellipse cx="337" cy="197" rx="8" ry="13" fill={INK}/>
        <path d="M105 197Q52 163 39 211m359-30q41 5 54 -44" fill="none" stroke-width="12"/>
        <path d="M34 198q-13 -2 -17 13q-4 14 9 18q3 10 13 10q13 -2 17 -18l-3 -18Z M439 143l-8 -21q-1 -13 8 -11l9 12l4 -26q4 -9 12 -5l2 27l11 -7q12 -6 15 3q-1 14 -16 26l-15 12Z" fill={PAPER}/>
      </g>
    </g>)
}

fn horn(t: f32) -> Svgr<'static> {
    let ring = (t * 16.).sin() * (-1.6 * (t % 1.)).exp();
    let ripple=(0..3).map(|n|{
        let phase=(t*1.35+n as f32/3.).fract();
        svgr!(<path d={format!("M{} {}q{} -62 12 -128",418.+55.*phase,151.+33.*phase,54.+20.*phase)}
          fill="none" stroke={PAPER} stroke-width={5.-3.*phase} opacity={1.-phase}/>)
    }).collect::<Vec<_>>();
    svgr!(<g stroke={INK} stroke-width="8" stroke-linejoin="round" stroke-linecap="round">
      <path d="M200 341q4 33 -24 68m92 -73q-1 44 43 62" fill="none" stroke-width="14"/>
      <path d="M183 399q-16 -9 -43 4l-38 19q-17 16 11 22q48 3 82 -18Z M300 391q15 -17 32 -9l42 19q20 16 -5 22q-42 9 -77 -10Z" fill={PAPER}/>
      <g transform={format!("rotate({} 230 280)",3.8*ring)}>
        <path d="M98 166q49 -3 74 53l40 74q15 26 39 18q27 -9 15 -38l-27 -57q-23 -52 31 -85q42 -25 94 -41l30 80q-70 9 -107 27q-13 9 -6 24l21 49q30 69 -32 96q-69 27 -104 -36l-47 -93q-10 -20 -33 -23Z" fill={LIME}/>
        <path d="M358 102q47 -16 57 -62q34 25 41 73q11 61 -21 101q-15 -28 -55 -41Z" fill={RED}/>
        <ellipse cx="426" cy="130" rx="23" ry="82" transform="rotate(-8 426 130)" fill={INK}/>
        <path d="M79 164l25 -3 -12 54 -28 -6Z" fill={PAPER}/>
        <path d="M168 255l93 -52m-86 67 92 -52m-83 66 92 -52" fill="none" stroke-width="5"/>
        <path d="M189 237l-13 -25m36 12 -13 -25m37 12 -13 -25" fill="none" stroke-width="8"/>
        <path d="M168 215l14 -9m9 -4 14 -9m10 -4 14 -9" fill="none" stroke={PAPER} stroke-width="7"/>
        <ellipse cx="285" cy="143" rx="13" ry="20" fill={PAPER} stroke-width="4"/>
        <ellipse cx="316" cy="132" rx="13" ry="20" fill={PAPER} stroke-width="4"/>
        <circle cx="288" cy="146" r="4" fill={INK}/><circle cx="320" cy="135" r="4" fill={INK}/>
        <path d="M268 126l21 -12m11 1 24 -7" fill="none" stroke-width="6"/>
      </g>{ripple}
    </g>)
}

pub fn lineup(t: f32) -> Svgr<'static> {
    let first = t < 4.;
    let age = if first { t } else { t - 4. };
    let spot = if first { RED } else { LIME };
    let stage = if first { LIME } else { VIOLET };
    let marks=(0..8).map(|n|svgr!(<path d={format!("M0 {}h832",n*77+40)} stroke={INK} stroke-width="3" opacity=".27"/>)).collect::<Vec<_>>();
    let print = (0..12)
        .map(|n| svgr!(<path d={format!("M{} 0l-116 150",n*24+5)} stroke={INK} stroke-width="4"/>))
        .collect::<Vec<_>>();
    let snap = (1. - (age / 0.23).min(1.)).powi(2);
    svgr!(<g>
      <rect width="1920" height="1080" fill={INK}/>
      <path d="M0 0H1070L952 1080H0Z" fill={stage}/>
      <g transform="translate(78 30)">{print}</g>
      <g transform={format!("translate({} 148) rotate(-3 418 385)",95.+snap*68.)}>
        <rect x="14" y="18" width="856" height="771" fill={INK}/>
        <rect width="856" height="771" fill={PAPER} stroke={INK} stroke-width="8"/>
        <g transform="translate(12 13)"><rect width="832" height="630" fill={if first{VIOLET}else{RED}}/>{marks}</g>
        <g transform="translate(45 0) scale(1.48)">{if first{box_keys(age)}else{horn(age)}}</g>
        {type_at(37,728,54,INK,if first{"THE BOX   /   480 Hz"}else{"THE RINGER   /   900 Hz"})}
      </g>
      <g transform="rotate(2 1450 450)">
        <path d="M1046 205h738v82h-738Z" fill={spot}/>
        {type_at(1066,265,50,INK,"THE FREQUENCY LINEUP")}
        {type_at(1042,471,123,PAPER,if first{"Hear that"}else{"Catch that"})}
        {type_at(1037,632,128,spot,if first{"boxy knock?"}else{"ring?"})}
        <path d="M1051 699h704" stroke={PAPER} stroke-width="6"/>
        {type_at(1050,794,51,PAPER,if first{"The keys sound hollow."}else{"The horn hangs in the air."})}
      </g>
    </g>)
}
