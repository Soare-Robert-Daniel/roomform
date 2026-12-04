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

fn ease(t: f32, start: f32, end: f32) -> f32 {
    let u = ((t - start) / (end - start)).clamp(0., 1.);
    u * u * (3. - 2. * u)
}

// A seven-inch single travels from the mugshot into the loudspeaker cone.
fn single(t: f32, x: f32, y: f32, r: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({x} {y}) scale({}) rotate({})",r/100.,t*110.)}>
      <circle r="100" fill={INK}/><circle r="95" fill="none" stroke={VIOLET} stroke-width=".7"/>
      <circle r="90" fill="none" stroke={VIOLET} stroke-width=".8"/>
      <circle r="77" fill="none" stroke={VIOLET} stroke-width=".9"/>
      <path d="M-91 -22Q-77 -72 -39 -84L-30 -69Q-62 -54 -76 -18Z M91 22Q77 72 39 84L30 69Q62 54 76 18Z" fill={VIOLET}/>
      <circle r="31" fill={RED}/><path d="M-28 -10q8 -21 29 -21v8q-17 1 -21 16Z" fill={LIME}/>
      <circle r="5" fill={PAPER}/>
    </g>)
}

fn note(t: f32) -> Svgr<'static> {
    let bop = (t * TAU * 101. / 60.).sin();
    let shrug = ease(t, 0.65, 1.05) * (1. - ease(t, 1.5, 1.85));
    let flick = ease(t, 4.7, 4.94) * (1. - ease(t, 5., 5.46));
    let blink = 1. - 0.92 * (1. - ((t % 2.7 - 1.42) / 0.11).abs()).max(0.);
    let wave = (t * TAU * 1.35).sin() * 8. + 38. * flick;
    let foot = (t * TAU * 101. / 120.).sin().max(0.);
    svgr!(<g stroke={INK} stroke-width="8" stroke-linejoin="round" stroke-linecap="round">
      <g transform={format!("translate(0 {}) rotate({} 165 260)",bop*5.,bop*2.5)}>
        <path d="M172 332Q167 367 136 391" fill="none" stroke-width="15"/>
        <g transform={format!("rotate({} 242 314)",-13.*foot)}><path d="M241 315Q268 348 283 365" fill="none" stroke-width="15"/>
        <path d="M278 350Q290 337 311 348L348 361Q369 368 358 379Q343 393 282 388L267 376Z" fill={PAPER}/>
        <path d="M281 379Q335 384 356 372" fill="none" stroke-width="4"/></g>
        <path d="M141 377Q121 366 97 387L71 399Q53 411 80 421Q113 426 157 408L162 393Z" fill={PAPER}/>
        <path d="M75 414Q109 423 156 402" fill="none" stroke-width="4"/>
        <path d="M230 220L203 49Q255 81 286 64Q315 47 305 1Q345 32 337 77Q332 118 277 129L298 252Q307 317 217 345Q123 372 103 321Q82 267 159 231Q196 214 230 220Z" fill={LIME}/>
        <g transform={format!("rotate({} 115 276)",24.*shrug-3.*bop)}>
          <path d="M116 276Q80 258 57 272Q37 282 26 308" fill="none" stroke-width="12"/>
          <path d="M13 299Q0 306 6 317Q12 329 24 316Q20 340 35 333Q45 332 48 314Q55 326 63 318Q73 308 54 293Z" fill={PAPER}/>
        </g>
        <g transform={format!("rotate({} 291 257)",wave)}>
          <path d="M291 257Q331 234 347 188" fill="none" stroke-width="12"/>
          <g transform={format!("rotate({} 347 188)",-wave*0.36)}>
            <path d="M337 187L325 166Q320 151 329 149Q339 145 349 161L350 136Q350 122 360 124Q369 127 366 151L378 140Q392 132 394 142Q395 155 381 170L360 196Z" fill={PAPER}/>
          </g>
        </g>
        <path d="M141 260L180 252M203 246L242 232" fill="none" stroke-width="10"/>
        <g transform={format!("translate(0 {}) scale(1 {})",(1.-blink)*263.,blink)}><ellipse cx="169" cy="271" rx="8" ry="15" fill={INK}/><ellipse cx="226" cy="255" rx="8" ry="15" fill={INK}/></g>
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
    let incoming = ease(t, 0., 0.55);
    let throw = ease(t, 5.08, 6.);
    let radius = 95. + 1110. * throw.powi(3);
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
      <g transform={format!("translate({} {}) rotate({} 1460 500)",200.*(1.-incoming),-120.*(1.-incoming),4.+12.*(1.-incoming))}>
        <rect x="1082" y="126" width="692" height="757" fill={INK}/>
        <rect x="1067" y="111" width="692" height="757" fill={PAPER} stroke={INK} stroke-width="8"/>
        <rect x="1092" y="137" width="641" height="636" fill={VIOLET}/>
        <path d="M1092 250h641M1092 354h641M1092 458h641M1092 562h641M1092 666h641" stroke={INK} stroke-width="3"/>
        <g transform="translate(1126 142) scale(1.43)">{note(t)}</g>
        {label(1112,837,43,INK,"EXHIBIT A    /    A LOUD NOTE")}
      </g>
      <g opacity={stamp} transform={format!("translate(1252 {}) rotate({}) scale({})",924.-100.*(1.-stamp),-8.+18.*(1.-stamp),1.+0.34*(1.-stamp))}>
        <rect width="460" height="99" fill={LIME} stroke={INK} stroke-width="8"/>{label(20,65,35,INK,"DISTURBING THE PEACE")}
      </g>
      <g opacity={ease(t,4.99,5.16)}>{single(t,1640.-680.*throw,403.+137.*throw-130.*(throw*std::f32::consts::PI).sin(),radius)}</g>
    </g>)
}

fn sofa(t: f32, impact: f32) -> Svgr<'static> {
    let twitch = (t * TAU * 1.6).sin();
    let squeeze = 1. - 0.055 * impact;
    svgr!(<g stroke={INK} stroke-width="8" stroke-linejoin="round" stroke-linecap="round">
      <path d="M56 202L48 234H68L80 208M355 205L365 234H384L381 201" fill={INK}/>
      <g transform={format!("translate(0 {}) scale({} {})",213.*(1.-squeeze),1.+impact*0.012,squeeze)}>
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
      <path d="M133 39l26 7M172 43l25 -13M152 101q13 -17 29 -6" fill="none" stroke-width="5"/></g>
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
    let arrive = |dist: f32| {
        let elapsed = (travel - dist) / 700.;
        if (0.0..0.42).contains(&elapsed) {
            (elapsed * 22.).sin() * (-6. * elapsed).exp()
        } else {
            0.
        }
    };
    let impact = arrive(direct) + arrive(incident + return_path);
    let cone = ease(t, 0., 0.85);
    let draw_direct = 1. - ease(t, 0.6, 1.64);
    let draw_reflected = 1. - ease(t, 0.7, 2.1);
    let frameswing = 8. * (t * 9.).sin() * (-0.75 * t).exp() + impact * 1.8;
    let bolt = ease(t, 4.2, 4.5) * (1. - ease(t, 5.8, 6.12));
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
      <g transform={format!("translate(640 422) rotate({} 58 2)",-4.+frameswing)}>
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
      <g transform="translate(1180 579) scale(.99)">{sofa(t,impact)}</g>
      <path d="M518 697L1477 639" stroke-dasharray="965" stroke-dashoffset={965.*draw_direct} fill="none" stroke={INK} stroke-width="8"/>
      <path d="M518 697L1045 323L1477 639" stroke-dasharray="1200" stroke-dashoffset={1200.*draw_reflected} fill="none" stroke={PAPER} stroke-width="12"/>
      <path d="M518 697L1045 323L1477 639" opacity={1.-draw_reflected} fill="none" stroke={INK} stroke-dasharray="16 12" stroke-width="5"/>
      <circle opacity={if travel<direct {1.}else{0.}} cx={direct_x} cy={direct_y} r="12" fill={LIME} stroke={INK} stroke-width="4"/>
      <circle opacity={if travel<incident+return_path {1.}else{0.}} cx={ray_x} cy={ray_y} r="13" fill={RED} stroke={INK} stroke-width="4"/>
      <g transform="rotate(-3 1030 324)"><path d="M1014 321l-18 -26m34 14l-2 -31m22 22l13 -28" stroke={INK} stroke-width="7"/></g>
      <circle cx="1477" cy="639" r="10" fill={RED} stroke={INK} stroke-width="4"/>
      <g transform="translate(700 720) rotate(-3)"><rect width="275" height="53" fill={INK}/>{label(14,39,33,PAPER,"DIRECT SOUND")}</g>
      <g transform="translate(1051 374) rotate(5)"><rect width="233" height="51" fill={PAPER}/>{label(13,38,33,INK,"REFLECTION")}</g>
      <g opacity={bolt} transform={format!("translate(1500 {}) rotate(-5)",552.-16.*bolt)}>
        <path d="M0 -81h242l-1 75H68L40 19l2 -25H0Z" fill={PAPER} stroke={INK} stroke-width="5"/>
        {label(18,-27,38,INK,"Right here!")}
      </g>
      {label(125,1026,56,INK,if t<4.4{"Some notes get louder right where you sit."}else{"Next, a rising tone measures the room."})}
      <g opacity={1.-ease(t,0.77,1.05)}>{single(t+6.,960.-550.*cone,540.+175.*cone,1205.-1151.*cone)}</g>
    </g>)
}

fn kit(t: f32) -> Svgr<'static> {
    let beat = t * 101. / 60.;
    let angle = |phase: f32| {
        let p = (beat + phase).fract();
        -48. * (-7. * p).exp() + 10. * (p * TAU).sin()
    };
    svgr!(<g stroke={INK} stroke-width="8" stroke-linejoin="round" stroke-linecap="round">
      <path d="M37 298v89m-32 19 32 -21 38 14M379 220v150m-31 16 31 -18 26 15" fill="none" stroke={PAPER} stroke-width="5"/>
      <g transform={format!("rotate({} 380 205)",0.20*angle(0.5))}><path d="M301 204q77 -34 156 -1q-61 25 -156 1Z" fill={LIME}/><circle cx="380" cy="197" r="6" fill={INK}/></g>
      <g transform={format!("translate(0 {})",4.*(beat*TAU).sin())}>
        <path d="M146 208q-59 -97 39 -132q82 -17 99 55q4 56 -33 81Z" fill={RED}/>
        <path d="M142 115q-7 -67 65 -81q52 -5 72 43l29 13q-19 20 -83 19q-37 0 -81 26Z" fill={INK}/>
        <path d="M146 111q46 -30 105 -30" fill="none" stroke={LIME} stroke-width="6"/>
        <ellipse cx="187" cy="143" rx="8" ry="13" fill={INK}/><ellipse cx="226" cy="136" rx="8" ry="13" fill={INK}/>
        <path d="M179 177q25 12 52 -7" fill="none" stroke-width="5"/>
        <path d="M152 208q35 -28 80 -25l26 52 -75 39 -48 -20Z" fill={PAPER}/>
      </g>
      <g transform={format!("rotate({} 156 215)",angle(0.))}><path d="M156 215q-32 30 -62 12" fill="none" stroke-width="13"/><path d="M88 228l-51 -65" stroke={PAPER} stroke-width="7"/><ellipse cx="95" cy="225" rx="15" ry="11" fill={LIME}/></g>
      <g transform={format!("rotate({} 237 211)",-angle(0.5))}><path d="M237 211q36 24 74 9" fill="none" stroke-width="13"/><path d="M305 220l68 -79" stroke={PAPER} stroke-width="7"/><ellipse cx="308" cy="218" rx="15" ry="11" fill={LIME}/></g>
      <path d="M15 254l98 -3 1 50 -97 4Z" fill={VIOLET}/><ellipse cx="65" cy="254" rx="51" ry="10" fill={PAPER}/>
      <circle cx="217" cy="307" r="88" fill={RED}/><circle cx="217" cy="307" r="72" fill={PAPER}/>
      <path d="M164 308h20l10 -21 18 42 17 -54 14 29h26" fill="none" stroke-width="8"/>
    </g>)
}

fn bass_player(t: f32) -> Svgr<'static> {
    let beat = t * 101. / 60.;
    let pluck = (-6. * (beat * 2.).fract()).exp();
    let fret = (beat.floor() as i32 % 4) as f32 * 8.;
    svgr!(<g stroke={INK} stroke-width="8" stroke-linejoin="round" stroke-linecap="round">
      <g transform={format!("rotate({} 150 258)",2.6*(beat*TAU/2.).sin())}>
        <path d="M112 238l-26 77m111-87 20 80" fill="none" stroke={PAPER} stroke-width="14"/>
        <path d="M82 302q-24 -6 -37 18q-4 19 54 7l7 -18Z M207 299q25 -5 45 14q13 17 -41 17l-15 -13Z" fill={LIME}/>
        <path d="M102 164q35 -36 84 -22l28 94 -116 11Z" fill={VIOLET}/>
        <path d="M91 70q-1 -38 63 -43q65 -2 69 44l-1 48q-7 38 -70 41q-58 3 -60 -35Z" fill={LIME}/>
        <path d="M86 89l139 -12 -3 37q-27 21 -51 -3l-9 -12 -9 18q-24 24 -57 7Z" fill={INK}/>
        <path d="M105 95l29 -4m49 -5 24 -2" stroke={PAPER} stroke-width="4"/>
        <path d="M126 140q18 5 35 -3" fill="none" stroke-width="4"/>
        <path d="M133 174q24 -13 38 16q17 7 28 -12l21 20 -25 33q-11 38 -57 44q-53 5 -59 -29q-7 -20 11 -33q18 -10 18 -25q0 -13 25 -14Z" fill={RED}/>
        <path d="M164 211l112 -106 16 15 -111 111Z" fill={PAPER}/><path d="M269 103l19 -31 35 14 -31 36Z" fill={RED}/>
        <path d="M297 86l10 -10m-3 20 13 -9M130 239l150 -128" fill="none" stroke-width="4"/>
        <path d={format!("M108 173q-30 38 {} {}",21.+pluck*8.,52.+pluck*7.)} fill="none" stroke-width="13"/>
        <circle cx={129.+pluck*8.} cy={225.+pluck*7.} r="12" fill={LIME}/>
        <path d={format!("M195 163q12 40 {} {}",33.+fret,9.-fret)} fill="none" stroke-width="13"/>
        <ellipse cx={228.+fret} cy={172.-fret} rx="13" ry="10" fill={LIME}/>
      </g>
    </g>)
}

pub fn verdict(t: f32) -> Svgr<'static> {
    let end_card = ease(t, 2.55, 3.55);
    let brand = ease(t, 3.28, 3.73);
    let beat = t * 101. / 60.;
    let lamp = (beat * TAU / 4.).sin();
    svgr!(<g>
      <rect width="1920" height="1080" fill="#53415E"/>
      <path d={format!("M380 0l{} 871h-606Z",90.+92.*lamp)} fill={VIOLET}/>
      <path d={format!("M1105 0l{} 859h-635Z",483.-82.*lamp)} fill={RED}/>
      <path d={format!("M1728 0l{} 860h-475Z",-37.+65.*lamp)} fill={VIOLET}/>
      <g transform="translate(40 14)">{pattern(VIOLET)}</g>
      <path d="M0 886q843 -175 1920 -25v219H0Z" fill={PAPER}/>
      <path d="M0 930q1018 -180 1920 -18v168H0Z" fill={RED}/>
      <g transform={format!("translate({} {}) scale({})",-15.+1110.*end_card,142.+246.*end_card,1.66-0.94*end_card)}>
        {kit(t)}
      </g>
      <g transform={format!("translate({} {}) scale({})",672.+684.*end_card,188.+452.*end_card,1.48-0.71*end_card)}>
        {note(t+2.)}
      </g>
      <g transform={format!("translate({} {}) scale({})",1324.+224.*end_card,245.+211.*end_card,1.71-0.79*end_card)}>
        {bass_player(t)}
      </g>
      <g opacity={1.-end_card} transform="translate(108 158) rotate(-4)">
        <path d="M-21 -94l1016 9 -26 105 -996 -14Z" fill={LIME}/>
        {label(0,0,71,INK,"Case closed. Cue the band.")}
      </g>
      <g opacity={end_card} transform={format!("translate({} 0)",-35.*(1.-end_card))}>
        <path d="M0 0h1190l-98 1080H0Z" fill={VIOLET}/>
        <g transform="translate(775 72)">{pattern(INK)}</g>
        <g transform="translate(98 184) rotate(-4)">
          <path d="M0 -69h683v99H0Z" fill={PAPER}/>{label(21,0,44,INK,"JURY OF ONE   /   YOUR SOFA")}
        </g>
        <g transform="rotate(-4 520 520)">
          <path d="M76 321l940 -2 17 141 -965 7Z M60 473l998 -7 -12 145 -997 11Z" fill={INK}/>
          {label(100,438,124,LIME,"Case closed.")}{label(91,591,124,PAPER,"Cue the band.")}
        </g>
        <g transform={format!("translate(86 {}) rotate(-3)",801.+65.*(1.-brand))} opacity={brand}>
          <path d="M0 -116h904l-32 142H-13Z" fill={RED}/>{label(22,0,126,INK,"Roomform")}
        </g>
        <g opacity={brand}>
          {label(83,944,31,INK,"Music by Kevin MacLeod  ·  CC BY 4.0")}
          {label(83,989,30,INK,"Funkorama  /  Danse Macabre  /  Cipher")}
        </g>
      </g>
    </g>)
}
