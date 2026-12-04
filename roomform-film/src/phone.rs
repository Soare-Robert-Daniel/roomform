use fframes::{Svgr, svgr};
use std::{f64::consts::TAU, fmt::Write};

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const LIME: &str = "#D8FF43";
const RED: &str = "#FF503B";
const VIOLET: &str = "#8964F6";
const PANEL: &str = "#282333";
const MUTED: &str = "#C2BACC";

fn text(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} font-weight="500" fill={color}>{words}</text>)
}

fn ramp(t: f32, start: f32, span: f32) -> f32 {
    let x = ((t - start) / span).clamp(0., 1.);
    x * x * (3. - 2. * x)
}

#[derive(Clone, Copy)]
struct Bell {
    hz: f64,
    db: f64,
    q: f64,
}

impl Bell {
    // Digital peaking biquad (48 kHz). Evaluate numerator and denominator at
    // each plotted frequency; cascaded filters add in the decibel domain.
    fn response(self, hz: f64) -> f64 {
        let omega = TAU * self.hz / 48000.;
        let a = 10f64.powf(self.db / 40.);
        let alpha = omega.sin() / (2. * self.q);
        let w = TAU * hz / 48000.;
        let power = |k: f64| {
            let re = 2. * (w.cos() - omega.cos());
            let im = 2. * k * w.sin();
            re * re + im * im
        };
        10. * (power(alpha * a) / power(alpha / a)).log10()
    }
}

const PLOT_X: f64 = 112.;
const PLOT_WIDTH: f64 = 946.;
fn x_of(hz: f64) -> f64 {
    PLOT_X + PLOT_WIDTH * (hz / 40.).ln() / 200f64.ln()
}
fn y_of(db: f64) -> f64 {
    235. - db * 10.4
}
fn draw_curve(bands: &[Bell]) -> String {
    let mut path = String::new();
    for i in 0..=260 {
        let u = i as f64 / 260.;
        let hz = 40. * 200f64.powf(u);
        let db = bands.iter().map(|b| b.response(hz)).sum();
        write!(
            path,
            "{} {:.2} {:.2}",
            if i == 0 { "M" } else { "L" },
            PLOT_X + u * PLOT_WIDTH,
            y_of(db)
        )
        .unwrap();
    }
    path
}

fn touch(x: i32, y: i32, age: f32) -> Svgr<'static> {
    if !(0.0..0.74).contains(&age) {
        return Svgr::empty();
    }
    let p = age / 0.74;
    svgr!(<g transform={format!("translate({x} {y})")} opacity={1.-p}>
        <circle r={15.+44.*p} fill="none" stroke={LIME} stroke-width="6"/><circle r="8" fill={PAPER}/>
    </g>)
}

fn player(t: f32) -> Svgr<'static> {
    let bars=(0..23).map(|i|{
        let angle=i as f32 * 0.63 + t*4.;
        let height=17.+62.*angle.sin().abs();
        svgr!(<rect x={115+i*39} y={304.-height/2.} width="13" height={height} rx="5" fill={if i<8{LIME}else{MUTED}}/>)
    }).collect::<Vec<_>>();
    svgr!(<g>{text(72,108,38,MUTED,"NOW PLAYING")}{text(73,228,82,PAPER,"Funkorama")}{bars}
      <rect x="72" y="393" width="1068" height="106" rx="19" fill={PANEL}/>
      <path d="M113 431h70m-70 23h70m-47-34v22m29 0v24" fill="none" stroke={LIME} stroke-width="6"/>
      {text(214,466,49,PAPER,"Equalizer")}{text(1066,465,52,MUTED,"›")}{touch(812,445,t-1.13)}</g>)
}

fn mode(t: f32) -> Svgr<'static> {
    let picked = t >= 3.;
    svgr!(<g>{text(72,120,59,PAPER,"Equalizer mode")}
      <rect x="74" y="179" width="1062" height="118" rx="18" fill={PANEL}/>
      {text(116,257,50,PAPER,"Graphic EQ")}<circle cx="1064" cy="239" r="18" fill="none" stroke={MUTED} stroke-width="3"/>
      <rect x="74" y="320" width="1062" height="118" rx="18" fill={if picked{"#363B2B"}else{PANEL}} stroke={if picked{LIME}else{PANEL}} stroke-width="3"/>
      {text(116,399,50,PAPER,"Parametric EQ")}<circle cx="1064" cy="379" r="18" fill="none" stroke={LIME} stroke-width="3"/>
      {if picked{svgr!(<circle cx="1064" cy="379" r="9" fill={LIME}/>)}else{Svgr::empty()}}{touch(1029,380,t-2.85)}</g>)
}

fn eq(t: f32) -> Svgr<'static> {
    let present1 = t >= 4.8;
    let present2 = t >= 10.8;
    let on = t >= 17.45;
    let b1 = Bell {
        hz: (750. - 289. * ramp(t, 5.25, 0.78)) as f64,
        db: (-7.4 * ramp(t, 6.45, 1.14)) as f64,
        q: (0.70 + 1.29 * ramp(t, 8.05, 1.22)) as f64,
    };
    let b2 = Bell {
        hz: (750. + 231. * ramp(t, 11.02, 0.75)) as f64,
        db: (-9.4 * ramp(t, 12.04, 1.1)) as f64,
        q: (0.70 + 0.43 * ramp(t, 13.55, 1.14)) as f64,
    };
    let band = if present2 { b2 } else { b1 };
    let both = [b1, b2];
    let bands = &both[..if present2 {
        2
    } else if present1 {
        1
    } else {
        0
    }];
    let ticks=[(100.,"100"),(500.,"500"),(1000.,"1k"),(5000.,"5k")].into_iter().map(|(freq,s)|{
       let x=x_of(freq);svgr!(<g><path d={format!("M{x} 201v175")} stroke="#514859" stroke-width="2"/>
       <text x={x} y="402" text-anchor="middle" font-family="DM Sans" font-size="25" fill={MUTED}>{s}</text></g>)
    }).collect::<Vec<_>>();
    let handles=bands.iter().enumerate().map(|(i,b)|{
        let y=y_of(bands.iter().map(|p|p.response(b.hz)).sum());
        svgr!(<g><circle cx={x_of(b.hz)} cy={y} r="15" fill={if i==0{VIOLET}else{RED}} stroke={PAPER} stroke-width="3"/></g>)
    }).collect::<Vec<_>>();
    let fields = [
        ("Frequency", format!("{:.0} Hz", band.hz)),
        ("Gain", format!("−{:.1} dB", -band.db)),
        ("Q", format!("{:.2}", band.q)),
    ];
    let selected = if (5.25..6.3).contains(&t) || (11.02..12.).contains(&t) {
        0
    } else if (6.45..7.95).contains(&t) || (12.04..13.4).contains(&t) {
        1
    } else if (8.05..9.6).contains(&t) || (13.55..15.).contains(&t) {
        2
    } else {
        3
    };
    let controls=fields.into_iter().enumerate().map(|(i,(key,val))|{
        let x=82+i as i32*355;
        svgr!(<g><rect x={x} y="444" width="335" height="105" rx="12" fill={PANEL} stroke={if selected==i{LIME}else{PANEL}} stroke-width="4"/>
          {text(x+15,478,27,MUTED,key)}<text x={x+14} y="528" font-family="DM Sans" font-size="46" fill={PAPER}>{val}</text></g>)
    }).collect::<Vec<_>>();
    svgr!(<g>{text(69,96,55,PAPER,"Parametric EQ")}
       <rect x="915" y="50" width="187" height="61" rx="30" fill={if on{LIME}else{PANEL}}/>
       {text(939,92,32,if on{INK}else{MUTED},if on{"EQ on"}else{"EQ off"})}
       <circle cx={if on{1076}else{1060}} cy="80" r="17" fill={if on{INK}else{MUTED}}/>
       {touch(1051,84,t-17.24)}
       <rect x="71" y="139" width="182" height="48" rx="8" fill={if present1{VIOLET}else{PANEL}}/>
       {text(88,174,31,if present1{INK}else{MUTED},if present1{"Bell 1"}else{"+ Bell"})}
       {if present1{svgr!(<g><rect x="274" y="139" width="182" height="48" rx="8" fill={if present2{RED}else{PANEL}}/>
        {text(291,174,31,if present2{INK}else{MUTED},if present2{"Bell 2"}else{"+ Bell"})}</g>)}else{Svgr::empty()}}
       {touch(170,165,t-4.62)}{touch(362,165,t-10.55)}
       {ticks}<path d="M112 235h946m-946 62h946m-946 62h946" fill="none" stroke="#514859" stroke-width="2" stroke-dasharray="6 8"/>
       {text(55,242,24,MUTED,"0")}{text(42,305,24,MUTED,"−6")}{text(29,367,24,MUTED,"−12")}
       <path d={draw_curve(bands)} fill="none" stroke={if on{LIME}else{PAPER}} stroke-width="6"/>{handles}
       {if present1 {svgr!(<g>{controls}</g>)}else{Svgr::empty()}}
    </g>)
}

pub fn enter(t: f32) -> Svgr<'static> {
    let (a, b, c, detail) = if t < 1.8 {
        ("Open your", "player’s EQ.", "", "Use Roomform’s EQ values below")
    } else if t < 4. {
        ("Choose", "parametric", "EQ.", "")
    } else if t < 6.45 {
        ("Add a bell", "at 461 Hz.", "", "Filter 1 of 2")
    } else if t < 8.05 {
        ("Gain sets", "the depth.", "", "Cut by 7.4 dB")
    } else if t < 10.35 {
        ("Higher Q,", "narrower", "cut.", "Set Q to 1.99")
    } else if t < 12.04 {
        ("Add the", "second bell.", "", "Filter 2 of 2")
    } else if t < 15.95 {
        ("981 Hz", "−9.4 dB", "Q 1.13", "Filter 2 of 2")
    } else if t < 17.45 {
        ("Both cuts,", "one curve.", "", "Ready to enable")
    } else {
        ("Switch", "EQ on.", "", "Play your music")
    };
    let step = if t < 1.8 {
        player(t)
    } else if t < 2.12 {
        let p = ramp(t, 1.8, 0.32);
        svgr!(<g><g opacity={(1.-2.*p).max(0.)}>{player(1.79)}</g><g transform={format!("translate({} 0)",55.*(1.-p))} opacity={(2.*p-1.).max(0.)}>{mode(t)}</g></g>)
    } else if t < 4. {
        mode(t)
    } else if t < 4.32 {
        let p = ramp(t, 4., 0.32);
        svgr!(<g><g opacity={(1.-2.*p).max(0.)}>{mode(3.99)}</g><g transform={format!("translate({} 0)",55.*(1.-p))} opacity={(2.*p-1.).max(0.)}>{eq(t)}</g></g>)
    } else {
        eq(t)
    };
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
      <path d="M966 0H1920V1080H643Z" fill={VIOLET}/>
      <g transform="translate(81 107) rotate(-3)"><rect width="519" height="79" fill={INK}/>{text(23,55,43,LIME,"TRANSFER THE FILTERS")}</g>
      <g transform="translate(80 800) rotate(-1)">
        <path d="M0 0h520v205l-17-7-17 7-17-7-17 7-17-7-17 7H0Z" fill="#EFE1BF" stroke={INK} stroke-width="3"/>
        {text(20,46,29,INK,"ROOMFORM   /   EQ VALUES")}
        <path d="M20 66H495" stroke={INK} stroke-width="2" stroke-dasharray="6 6"/>
        {text(20,116,34,INK,"461 Hz     −7.4 dB     Q 1.99")}
        {text(20,172,34,INK,"981 Hz     −9.4 dB     Q 1.13")}
      </g>
      {text(80,407,83,INK,a)}{text(80,501,83,INK,b)}{text(80,595,83,INK,c)}{text(83,738,38,INK,detail)}
      <g transform="translate(635 223)"><rect x="11" y="18" width="1215" height="628" rx="66" fill={INK}/>
       <rect width="1215" height="628" rx="66" fill="#4C415B" stroke={INK} stroke-width="9"/>
       <rect x="13" y="13" width="1189" height="601" rx="56" fill={INK}/>
       <rect x="20" y="274" width="15" height="77" rx="8" fill="#403748"/>
       {step}<rect x="483" y="586" width="244" height="6" rx="4" fill={MUTED}/>
      </g>{text(818,967,34,INK,"Illustrative phone player with parametric EQ")}
    </g>)
}
