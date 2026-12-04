// Spot-color illustrations for the opening, the listening-room witness and the verdict.
use fframes::{Svgr, svgr};
use std::f32::consts::TAU;

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const RED: &str = "#FF503B";
const LIME: &str = "#D8FF43";
const VIOLET: &str = "#8964F6";

fn label(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-weight="500" font-size={size} fill={color}>{words}</text>)
}

// Four chunky cut-paper letters share a slightly uneven baseline.
fn room_title() -> Svgr<'static> {
    svgr!(<g fill={LIME} fill-rule="evenodd">
        <path d="M0 5H65Q145 1 144 77Q147 118 105 137L152 222H86L58 151V222H0ZM58 53V102H69Q89 102 89 78Q89 54 68 53Z"/>
        <path d="M152 113Q150 0 220 0Q294 0 293 115Q293 226 222 226Q152 226 152 113ZM209 114Q209 174 222 174Q238 174 237 114Q237 51 221 51Q209 51 209 114Z"/>
        <path d="M299 113Q299 -2 373 0Q444 0 442 114Q441 225 372 226Q298 227 299 113ZM356 114Q355 174 372 174Q387 174 386 114Q386 51 371 51Q356 51 356 114Z"/>
        <path d="M451 223L455 3H514L541 78L565 3H624L632 222H577L573 116L545 181H534L507 117L506 223Z"/>
    </g>)
}

fn note(t: f32) -> Svgr<'static> {
    let bop = (t * TAU * 2.).sin();
    svgr!(<g stroke={INK} stroke-width="8" stroke-linejoin="round" stroke-linecap="round">
      <g transform={format!("translate(0 {}) rotate({} 165 260)",bop*5.,bop*2.5)}>
        <path d="M172 332Q167 367 136 391M241 315Q268 348 283 365" fill="none" stroke-width="15"/>
        <path d="M141 377Q121 366 97 387L71 399Q53 411 80 421Q113 426 157 408L162 393Z M278 350Q290 337 311 348L348 361Q369 368 358 379Q343 393 282 388L267 376Z" fill={PAPER}/>
        <path d="M75 414Q109 423 156 402M281 379Q335 384 356 372" fill="none" stroke-width="4"/>
        <path d="M230 220L203 49Q255 81 286 64Q315 47 305 1Q345 32 337 77Q332 118 277 129L298 252Q307 317 217 345Q123 372 103 321Q82 267 159 231Q196 214 230 220Z" fill={LIME}/>
        <path d="M116 276Q80 258 57 272Q37 282 26 308 M291 257Q331 234 347 188" fill="none" stroke-width="12"/>
        <path d="M13 299Q0 306 6 317Q12 329 24 316Q20 340 35 333Q45 332 48 314Q55 326 63 318Q73 308 54 293Z M337 187L325 166Q320 151 329 149Q339 145 349 161L350 136Q350 122 360 124Q369 127 366 151L378 140Q392 132 394 142Q395 155 381 170L360 196Z" fill={PAPER}/>
        <path d="M141 260L180 252M203 246L242 232" fill="none" stroke-width="10"/>
        <ellipse cx="169" cy="271" rx="8" ry="15" fill={INK}/><ellipse cx="226" cy="255" rx="8" ry="15" fill={INK}/>
        <path d="M159 303Q196 328 243 280Q210 347 159 303Z" fill={PAPER} stroke-width="5"/>
      </g>
    </g>)
}

fn pattern(color: &'static str) -> Svgr<'static> {
    let rows = (0..13).map(|r| {
        let dots = (0..16).map(|c| svgr!(<circle cx={c*22+(r%2)*11} cy={r*21} r={1.+(12-r) as f32*0.52} fill={color}/>)).collect::<Vec<_>>();
        svgr!(<g>{dots}</g>)
    }).collect::<Vec<_>>();
    svgr!(<g>{rows}</g>)
}

pub fn opening(t: f32) -> Svgr<'static> {
    let snap = (1. - t / 0.55).clamp(0., 1.).powi(3);
    let stamp = ((t - 2.8) / 0.28).clamp(0., 1.);
    svgr!(<g>
      <rect width="1920" height="1080" fill={RED}/>
      <path d="M0 0H1070L952 1080H0Z" fill={INK}/>
      <g transform="translate(407 892)">{pattern(VIOLET)}</g>
      <g transform="translate(1515 22)">{pattern(INK)}</g>
      <g transform={format!("translate({} 0)",-60.*snap)}>
        <path d="M77 164L846 110L850 221L82 276Z" fill={PAPER}/>
        <g transform="rotate(-4 95 241)">{label(96,239,85,INK,"THE PEOPLE")}</g>
        <g transform="rotate(-6 232 371)">{label(128,385,106,RED,"versus")}</g>
        <g transform="translate(85 492) rotate(-4) scale(1.34)">{room_title()}</g>
        <g transform="rotate(-4 153 477)">{label(100,473,67,PAPER,"THE")}</g>
        {label(86,983,38,PAPER,"A Roomform sound trial")}
      </g>
      <g transform="rotate(4 1460 500)">
        <rect x="1082" y="126" width="692" height="757" fill={INK}/>
        <rect x="1067" y="111" width="692" height="757" fill={PAPER} stroke={INK} stroke-width="8"/>
        <rect x="1092" y="137" width="641" height="636" fill={VIOLET}/>
        <path d="M1092 250h641M1092 354h641M1092 458h641M1092 562h641M1092 666h641" stroke={INK} stroke-width="3"/>
        <g transform="translate(1126 142) scale(1.43)">{note(t)}</g>
        {label(1112,837,43,INK,"EXHIBIT A    /    A LOUD NOTE")}
      </g>
      <g opacity={stamp} transform={format!("translate(1252 {}) rotate(-8)",924.+30.*(1.-stamp))}>
        <rect width="460" height="99" fill={LIME} stroke={INK} stroke-width="8"/>{label(20,65,35,INK,"DISTURBING THE PEACE")}
      </g>
    </g>)
}

fn sofa(t: f32) -> Svgr<'static> {
    let twitch = (t * TAU * 1.6).sin();
    svgr!(<g stroke={INK} stroke-width="8" stroke-linejoin="round" stroke-linecap="round">
      <path d="M56 202L48 234H68L80 208M355 205L365 234H384L381 201" fill={INK}/>
      <path d="M48 128L45 62Q43 30 88 27Q204 11 345 29Q378 32 379 65L382 136Z" fill={RED}/>
      <path d="M212 34L215 120M70 52Q92 43 122 42M350 46L363 55" stroke-width="4" fill="none"/>
      <path d="M57 131Q126 109 217 121Q281 107 365 123L378 172H48Z" fill={PAPER}/>
      <path d="M215 121L217 157" stroke-width="5"/>
      <path d="M12 102Q38 84 62 110L77 147H350L367 105Q381 85 406 94Q428 101 424 125L414 190Q411 211 385 213H54Q29 209 25 193L5 132Q-1 116 12 102Z" fill={VIOLET}/>
      <path d="M47 186Q209 200 393 187" stroke-width="4" fill="none"/>
      <g transform={format!("translate({} 0)",twitch*3.)}>
        <ellipse cx="149" cy="68" rx="14" ry="20" fill={PAPER} stroke-width="4"/>
        <ellipse cx="182" cy="66" rx="14" ry="20" fill={PAPER} stroke-width="4"/>
        <circle cx="143" cy="71" r="5" fill={INK}/><circle cx="176" cy="69" r="5" fill={INK}/>
      </g>
      <path d="M133 39l26 7M172 43l25 -13M152 101q13 -17 29 -6" fill="none" stroke-width="5"/>
    </g>)
}

pub fn room(t: f32) -> Svgr<'static> {
    let bounce_x = 1045.;
    let bounce_y = 323.;
    let source = (518., 697.);
    let end = (1477., 639.);
    // At equal speed the reflection reaches the sofa later.
    let travel = (t * 700.) % 1440.;
    let distance = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0).hypot(b.1 - a.1);
    let direct = distance(source, end);
    let incident = distance(source, (bounce_x, bounce_y));
    let return_path = distance((bounce_x, bounce_y), end);
    let outward = (travel / direct).min(1.);
    let reflected = (travel / (incident + return_path)).min(1.);
    let split = incident / (incident + return_path);
    let direct_x = source.0 + (end.0 - source.0) * outward;
    let direct_y = source.1 + (end.1 - source.1) * outward;
    let (a, b, u) = if reflected < split {
        (source, (bounce_x, bounce_y), reflected / split)
    } else {
        (
            (bounce_x, bounce_y),
            end,
            (reflected - split) / (1. - split),
        )
    };
    let ray_x = a.0 + (b.0 - a.0) * u;
    let ray_y = a.1 + (b.1 - a.1) * u;
    svgr!(<g>
      <rect width="1920" height="1080" fill={LIME}/>
      <path d="M0 156L1920 91V0H0Z" fill={INK}/>
      <g transform="rotate(-2 90 123)">{label(90,119,76,PAPER,"The sofa takes the stand.")}</g>
      <g transform="translate(1535 112)">{pattern(INK)}</g>
      <path d="M91 267L1600 218L1825 317L1810 902L127 952Z" fill={INK}/>
      <path d="M123 281L1598 239L1789 323L1768 871L153 924Z" fill={VIOLET}/>
      <path d="M153 924L180 785L1543 748L1768 871Z" fill={PAPER} stroke={INK} stroke-width="6"/>
      <path d="M1543 748L1598 239L1789 323L1768 871Z" fill={RED} stroke={INK} stroke-width="6"/>
      <path d="M123 281L1598 239L1548 303L180 349Z" fill={PAPER} stroke={INK} stroke-width="6"/>
      <path d="M234 862L1590 817L1655 847L218 895Z" fill={VIOLET}/>
      <g transform="translate(247 380) rotate(-3)">
        <rect width="228" height="184" fill={PAPER} stroke={INK} stroke-width="6"/>
        <rect x="14" y="13" width="199" height="156" fill={INK}/>
        <circle cx="158" cy="67" r="25" fill={LIME}/>
        <path d="M15 169L78 91L114 126L141 107L213 168Z" fill={VIOLET}/>
        <path d="M113 12v159M13 92h202" stroke={PAPER} stroke-width="7"/>
      </g>
      <g transform="translate(640 422) rotate(-4)">
        <rect width="119" height="113" fill={INK}/>
        <rect x="7" y="7" width="105" height="99" fill={PAPER}/>
        <circle cx="58" cy="55" r="34" fill={RED}/>
        <path d="M33 87l63 -61" stroke={INK} stroke-width="7"/>
      </g>
      <g transform="translate(1655 637)" stroke={INK} stroke-width="5">
        <path d="M0 98Q-14 3 -65 -61Q-74 -11 -7 53Q-36 -30 11 -92Q33 -44 7 28Q34 -32 63 -43Q78 2 15 57L13 97Z" fill={LIME}/>
        <path d="M-39 72h84l-13 67h-56Z" fill={PAPER}/>
      </g>
      <g transform="rotate(-2 419 720)">
        <path d="M280 583l104 -27 131 15 -10 215 -206 15Z" fill={INK}/>
        <path d="M309 594l198 -13 -10 196 -182 12Z" fill={PAPER} stroke={INK} stroke-width="7"/>
        <circle cx="407" cy="636" r="21" fill={INK}/>
        <circle cx="410" cy="715" r="54" fill={INK}/><circle cx="410" cy="715" r="40" fill={VIOLET}/>
        <circle cx="410" cy="715" r={19.+2.*(t*TAU*2.).sin()} fill={INK}/>
        <path d="M399 795v47m-62 7l135 -10" fill="none" stroke={INK} stroke-width="12"/>
      </g>
      <g transform="translate(1180 579) scale(.99)">{sofa(t)}</g>
      <path d="M518 697L1477 639" fill="none" stroke={INK} stroke-width="8"/>
      <path d="M518 697L1045 323L1477 639" fill="none" stroke={PAPER} stroke-width="12"/>
      <path d="M518 697L1045 323L1477 639" fill="none" stroke={INK} stroke-dasharray="16 12" stroke-width="5"/>
      <circle opacity={if travel<direct {1.}else{0.}} cx={direct_x} cy={direct_y} r="12" fill={LIME} stroke={INK} stroke-width="4"/>
      <circle opacity={if travel<incident+return_path {1.}else{0.}} cx={ray_x} cy={ray_y} r="13" fill={RED} stroke={INK} stroke-width="4"/>
      <g transform="rotate(-3 1030 324)"><path d="M1014 321l-18 -26m34 14l-2 -31m22 22l13 -28" stroke={INK} stroke-width="7"/></g>
      <circle cx="1477" cy="639" r="10" fill={RED} stroke={INK} stroke-width="4"/>
      <g transform="translate(700 720) rotate(-3)"><rect width="275" height="53" fill={INK}/>{label(14,39,33,PAPER,"DIRECT SOUND")}</g>
      <g transform="translate(1051 374) rotate(5)"><rect width="233" height="51" fill={PAPER}/>{label(13,38,33,INK,"REFLECTION")}</g>
      {label(125,1026,56,INK,"Some notes get louder right where you sit.")}
    </g>)
}

pub fn verdict(t: f32) -> Svgr<'static> {
    let rotation = t * 34.;
    let settle = ((t - 2.55) / 0.46).clamp(0., 1.);
    let disc_lines = (0..7)
        .map(|i| svgr!(<circle r={278-i*16} fill="none" stroke={VIOLET} stroke-width="2"/>))
        .collect::<Vec<_>>();
    svgr!(<g>
      <rect width="1920" height="1080" fill={VIOLET}/>
      <path d="M0 905L1544 0H1920V1080H0Z" fill={INK}/>
      <g transform="translate(60 50)">{pattern(INK)}</g>
      <g transform="translate(1516 800)">{pattern(RED)}</g>
      <g transform="translate(1465 462)">
        <circle r="338" fill={RED} stroke={INK} stroke-width="10"/>
        <circle r="302" fill={INK}/>{disc_lines}
        <g transform={format!("rotate({rotation})")}>
          <path d="M-285 -78Q-252 -203 -98 -264L-72 -187Q-174 -143 -201 -49Z" fill={PAPER} opacity=".42"/>
          <path d="M278 85Q239 202 108 262L85 199Q183 146 205 72Z" fill={RED} opacity=".55"/>
          <circle r="98" fill={LIME}/><path d="M-94 24Q-96 -70 -15 -94L-8 -36Q-47 -19 -45 15Z" fill={RED}/>
          <circle r="13" fill={INK}/>
        </g>
      </g>
      <g transform="translate(108 200) rotate(-4)">
        <rect width="640" height="96" fill={PAPER}/>{label(22,68,43,INK,"JURY OF ONE   /   YOUR SOFA")}
      </g>
      <g transform="rotate(-4 500 510)">
        <path d="M75 366L1114 381L1132 544L66 529Z M67 535L1166 554L1149 721L61 699Z" fill={INK}/>
        {label(95,514,142,LIME,"Case closed.")}
        {label(95,679,142,PAPER,"Cue the band.")}
      </g>
      <g transform={format!("translate(108 {}) rotate(-3)",866.+16.*(1.-settle))} opacity={settle}>
        <path d="M0 -116H892L865 49H-15Z" fill={RED}/>
        {label(23,11,132,INK,"Roomform")}
      </g>
      <g transform="translate(1353 642) scale(.77)">{note(t)}</g>
    </g>)
}
