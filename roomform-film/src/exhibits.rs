//! A physical chart recorder connects the mic placement, sweep and retest.
use fframes::{Svgr, svgr};
use std::{fmt::Write, sync::LazyLock};

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const RED: &str = "#FF503B";
const LIME: &str = "#D8FF43";
const VIOLET: &str = "#8964F6";
const PLUM: &str = "#402F4B";
const BLUE: &str = "#2E5481";
const GRAPHITE: &str = "#6E6064";

fn text(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} font-weight="500" fill={color}>{words}</text>)
}
fn ease(x: f32) -> f32 {
    let p = x.clamp(0., 1.);
    p * p * (3. - 2. * p)
}

// Frequency and gain follow the same synthetic seat response and fitted filters
// used by the film's listening demonstration. The retest is illustrative.
type Band = (f64, f64, f64);
const ROOM: [Band; 2] = [(480., 9., 1.6), (900., 9., 3.)];
const GENTLE: [Band; 2] = [(486., -1., 3.84), (892., -1.5, 5.76)];
const FIT: [Band; 2] = [(461., -7.4, 1.99), (981., -9.4, 1.13)];
const CUTS: [&[Band]; 4] = [&[], &GENTLE, &FIT, &FIT];
fn db_at(freq: f64, bands: &[Band]) -> f64 {
    ROOM.iter()
        .chain(bands)
        .map(|&(hz, g, q)| {
            let a = 10f64.powf(g / 40.);
            let w = (std::f64::consts::PI * freq / 48000.).tan()
                / (std::f64::consts::PI * hz / 48000.).tan();
            let d = (1. - w * w).powi(2);
            let z = (w / q).powi(2);
            10. * ((d + z * a * a) / (d + z / (a * a))).log10()
        })
        .sum()
}
fn point(u: f32, pass: usize) -> (f32, f32) {
    let hz = 30. * 400f64.powf(u as f64);
    (90. + 880. * u, 242. - db_at(hz, CUTS[pass]) as f32 * 11.6)
}
static PATHS: LazyLock<[String; 4]> = LazyLock::new(|| {
    std::array::from_fn(|i| {
        let mut path = String::new();
        for n in 0..=360 {
            let (x, y) = point(n as f32 / 360., i);
            let _ = write!(path, "{} {x:.1} {y:.1}", if n == 0 { 'M' } else { 'L' });
        }
        path
    })
});

fn terrace(title: &'static str, line: &'static str, small: &'static str) -> Svgr<'static> {
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
      <path d="M0 971Q360 949 702 971T1355 969T1920 965V1080H0Z" fill="#E5D6B4"/>
      <rect x="77" y="60" width="13" height="51" fill={RED}/>{text(109,99,36,PLUM,title)}
      {text(72,235,96,INK,line)}{text(80,316,47,PLUM,small)}</g>)
}

fn room(t: f32) -> Svgr<'static> {
    let arm = 31. * (1. - ease(t / 3.6));
    let wave=(0..3).map(|i|{
        let u=((t-6.)*0.68+i as f32/3.).rem_euclid(1.);
        svgr!(<path d={format!("M{} {}q{} 41 2 80",103.+99.*u,147.-16.*u,10.+27.*u)} fill="none" stroke={BLUE} stroke-width="5" opacity={(1.-u)*0.84}/>)
    }).collect::<Vec<_>>();
    svgr!(<g transform="translate(73 472)" stroke-linecap="round" stroke-linejoin="round">
      <path d="M0 397Q316 383 662 398" fill="none" stroke="#A49887" stroke-width="4"/>
      <path d="M33 223h55v148H33Z" fill={PLUM}/><path d="M11 379l50-18 50 18Z" fill={INK}/>
      <path d="M6 105l85-5 16 13v118L21 242 6 225Z" fill={VIOLET} stroke={INK} stroke-width="7"/>
      <path d="M22 117l75-4v109l-75 9Z" fill={PLUM}/><ellipse cx="60" cy="182" rx="25" ry="28" fill={INK} stroke={PAPER} stroke-width="4"/>
      <ellipse cx="60" cy="141" rx="8" ry="9" fill={PAPER}/>
      {if (6.0..10.0).contains(&t){svgr!(<g>{wave}</g>)}else{Svgr::empty()}}
      <path d="M194 201q-6-75 27-85q71-20 174-13q66 4 73 35l-1 75 13 45-278 16Z" fill={RED} stroke={INK} stroke-width="9"/>
      <path d="M218 215q48-23 111-17q76-15 129-5l-2 49-231 20Z" fill="#FF956A" stroke={INK} stroke-width="7"/>
      <path d="M195 195q16-10 34 8l13 53 187-13 12-56q10-14 28-11l21 8-7 98-272 21-40-26-5-67q1-15 13-16Z" fill={RED} stroke={INK} stroke-width="9"/>
      <path d="M209 303l-5 27 16 1 11-27m221-22 8 24 12-2-2-24" fill={INK}/>
      <path d="M327 113l6 73m-108-38q7-15 28-17" stroke={INK} stroke-width="4" fill="none"/>
      <path d="M565 171v197l-47 15m47-15 51 9" fill="none" stroke={INK} stroke-width="9"/>
      <g transform={format!("rotate({arm} 565 171)")}>
        <path d="M565 171L385 69" fill="none" stroke={INK} stroke-width="9"/>
        <g transform="translate(375 67) rotate(25)"><rect x="-28" y="-11" width="91" height="26" rx="13" fill={LIME} stroke={INK} stroke-width="6"/><path d="M-15-6v15m7-15v15m7-15v15" fill="none" stroke={INK} stroke-width="3"/></g></g>
      <circle cx="565" cy="171" r="11" fill={PAPER} stroke={INK} stroke-width="6"/>
      <path d="M573 175q35 16 27 94t23 111q49 16 91-25l55-66" fill="none" stroke={INK} stroke-width="5"/>
    </g>)
}

fn dial(t: f32) -> Svgr<'static> {
    let angle = -62. + 62. * ease(t / 2.5);
    let ticks=(0..11).map(|i|svgr!(<path d="M0-112v14" transform={format!("rotate({})",-125+i*25)} stroke={PAPER} stroke-width="5"/>)).collect::<Vec<_>>();
    svgr!(<g transform="translate(90 537) rotate(-3 290 150)" stroke-linejoin="round">
      <rect x="12" y="15" width="583" height="326" rx="28" fill={INK}/>
      <rect width="583" height="326" rx="28" fill={VIOLET} stroke={INK} stroke-width="8"/>
      <rect x="18" y="16" width="546" height="288" rx="17" fill={PLUM}/>
      <g transform="translate(176 164)">{ticks}<circle r="85" fill={INK} stroke={PAPER} stroke-width="5"/>
        <g transform={format!("rotate({angle})")}><circle cy="-57" r="11" fill={LIME}/><path d="M0-38v27" stroke={LIME} stroke-width="7" stroke-linecap="round"/></g>
      </g>
      {text(301,111,28,PAPER,"TARGET")}{text(300,170,44,PAPER,"Even")}{text(299,222,44,PAPER,"balance")}
      <path d="M303 247h178" stroke={LIME} stroke-width="7" stroke-linecap="round"/>
    </g>)
}

#[derive(Clone, Copy)]
struct Pass {
    index: usize,
    progress: f32,
}
const COLORS: [&str; 4] = [BLUE, "#995020", "#30613E", "#3F6659"];

fn recorder(passes: &[Pass], target: bool, tag: &'static str) -> Svgr<'static> {
    let last = passes.last().copied().unwrap_or(Pass {
        index: 0,
        progress: 0.,
    });
    let (pen_x, pen_y) = point(last.progress, last.index);
    let cols = (0..=16)
        .map(|i| svgr!(<path d={format!("M{} 84v234",90+i*55)} stroke="#D8C8A7" stroke-width="2"/>))
        .collect::<Vec<_>>();
    let rows = (0..=8)
        .map(|i| svgr!(<path d={format!("M90 {}h880",86+i*29)} stroke="#D8C8A7" stroke-width="2"/>))
        .collect::<Vec<_>>();
    let traces=passes.iter().filter(|p|p.progress>0.).map(|p|{
        let id=format!("paperTrace{}",p.index);let past=p.index!=last.index;
        svgr!(<g><defs><clipPath id={id.clone()}><rect x="88" y="76" width={4.+880.*p.progress} height="244"/></clipPath></defs>
            <path d={PATHS[p.index].as_str()} fill="none" stroke={COLORS[p.index]} stroke-width={if past{4}else{7}} opacity={if past{0.65}else{1.}} clip-path={format!("url(#{id})")}/></g>)
    }).collect::<Vec<_>>();
    let shafts=[(74,49),(964,50),(53,355),(985,355)].map(|(x,y)|svgr!(<g transform={format!("translate({x} {y})")}><circle r="8" fill={INK}/><path d="M-3 -3l6 6" stroke={PAPER} stroke-width="2"/></g>));
    let ticks=[(30.,"30 Hz"),(100.,"100"),(1000.,"1k"),(12000.,"12k Hz")].map(|(f,s): (f32,&str)|{
       let x=90.+880.*(f/30.).ln()/400f32.ln();
       svgr!(<text x={x} y="343" font-family="DM Sans" font-size="24" text-anchor="middle" fill={GRAPHITE}>{s}</text>)
    });
    svgr!(<g transform="translate(756 415)">
      <path d="M20 31l22-27h972l31 33v435l-24 35H20Z" fill={PLUM} stroke={INK} stroke-width="9"/>
      <rect x="11" y="23" width="1017" height="447" rx="24" fill={VIOLET} stroke={INK} stroke-width="9"/>
      <rect x="41" y="55" width="955" height="309" rx="5" fill={PAPER} stroke={INK} stroke-width="5"/>
      {rows}{cols}<path d="M90 242h880" stroke={if target{INK}else{GRAPHITE}} stroke-width={if target{4}else{2}} stroke-dasharray="12 9"/>
      {Vec::from(ticks)}{traces}{Vec::from(shafts)}
      <rect x="55" y="36" width="929" height="15" rx="7" fill={INK}/><path d="M65 39h907" stroke="#A99AC5" stroke-width="3"/>
      <g transform={format!("translate({pen_x} 0)")}>
        <path d={format!("M-5 50v{}l5 13 5-13V50",pen_y-64.)} fill="#B8A7BE" stroke={INK} stroke-width="3"/>
        <rect x="-17" y="31" width="34" height="31" rx="5" fill={PLUM} stroke={INK} stroke-width="3"/>
        <circle cy={pen_y-1.} r="4" fill={INK}/></g>
      <rect x="54" y="388" width="78" height="28" rx="9" fill={INK}/><circle cx="76" cy="402" r="7" fill={if passes.is_empty(){PAPER}else{LIME}}/>
      {text(160,424,41,INK,tag)}
      <path d="M846 375v50m14-50v50m14-50v50m14-50v50m14-50v50m14-50v50" stroke={PLUM} stroke-width="6"/>
      {text(58,562,30,PLUM,"Illustrative seat response")}
    </g>)
}

pub fn measure(t: f32) -> Svgr<'static> {
    let (line, small) = if t < 6. {
        (
            "Place the mic where you listen.",
            "Set it at ear height on the sofa.",
        )
    } else if t < 10. {
        (
            "Play the four-second sweep.",
            "The pitch rises from low to high.",
        )
    } else {
        (
            "Read what the room adds.",
            "These two peaks mark notes that arrive louder at the seat.",
        )
    };
    let progress = ((t - 6.) / 4.).clamp(0., 1.);
    let trace = [Pass { index: 0, progress }];
    svgr!(<g>{terrace("MEASURE THE ROOM",line,small)}{room(t)}{recorder(if t<6.{&[]}else{&trace},false,if t<6.{"Ready"}else if t<10.{"Recording"}else{"Original"})}</g>)
}

pub fn calibrate(t: f32) -> Svgr<'static> {
    let (line, small) = if t < 5. {
        (
            "Choose Even balance.",
            "The dashed line is the target at your seat.",
        )
    } else if t < 11. {
        (
            "Compare the corrections.",
            "Roomform measures each candidate against that target.",
        )
    } else {
        (
            "Retest the closest match.",
            "Keep the correction if the improvement repeats.",
        )
    };
    let trace = [
        Pass {
            index: 0,
            progress: 1.,
        },
        Pass {
            index: 1,
            progress: ((t - 5.) / 2.5).clamp(0., 1.),
        },
        Pass {
            index: 2,
            progress: ((t - 8.) / 2.5).clamp(0., 1.),
        },
        Pass {
            index: 3,
            progress: ((t - 11.4) / 3.2).clamp(0., 1.),
        },
    ];
    let n = if t < 5. {
        1
    } else if t < 8. {
        2
    } else if t < 11.4 {
        3
    } else {
        4
    };
    svgr!(<g>{terrace("AUTO CALIBRATION",line,small)}{dial(t)}{recorder(&trace[..n],true,["Original","Candidate 1","Candidate 2","Repeat measurement"][n-1])}</g>)
}
