// Each furnishing and both acoustic paths share the same room coordinates.
use super::{AMBER, PAPER, SAGE, ease, mark, text};
use fframes::{Svgr, svgr};

type Point = (f32, f32, f32);
fn project((x, y, z): Point) -> (f32, f32) {
    (877. + 0.97 * x - 0.98 * y, 389. + 0.25 * x + 0.44 * y - z)
}
fn polygon<'a>(points: &[Point], color: &'static str) -> Svgr<'a> {
    let points = points
        .iter()
        .map(|p| {
            let (x, y) = project(*p);
            format!("{x:.1},{y:.1}")
        })
        .collect::<Vec<_>>()
        .join(" ");
    svgr!(<polygon points={points} fill={color}/>)
}
fn block<'a>((x, y, z): Point, (w, d, h): Point, c: [&'static str; 3]) -> Svgr<'a> {
    let (a, b, t) = (x + w, y + d, z + h);
    svgr!(<g>{polygon(&[(x,b,z),(a,b,z),(a,b,t),(x,b,t)],c[1])}
      {polygon(&[(a,y,z),(a,b,z),(a,b,t),(a,y,t)],c[2])}
      {polygon(&[(x,y,t),(a,y,t),(a,b,t),(x,b,t)],c[0])}</g>)
}
fn floor(x: f32, y: f32, z: f32) -> String {
    let (a, b) = project((x, y, z));
    format!("matrix(.97 .25 -.98 .44 {a} {b})")
}
fn back(x: f32, y: f32, z: f32) -> String {
    let (a, b) = project((x, y, z));
    format!("matrix(.97 .25 0 -1 {a} {b})")
}
fn side(x: f32, y: f32, z: f32) -> String {
    let (a, b) = project((x, y, z));
    format!("matrix(-.98 .44 0 -1 {a} {b})")
}
const OAK: [&str; 3] = ["#d69d67", "#a26b46", "#815138"];
const VELVET: [&str; 3] = ["#9cb9a0", "#789c86", "#527b69"];
const BLACK: [&str; 3] = ["#404b43", "#273a37", "#172b29"];

fn speaker<'a>(y: f32) -> Svgr<'a> {
    svgr!(<g>{block((84.,y,61.),(64.,58.,89.),OAK)}
      <g transform={side(149.,y+3.,65.)}><rect width="52" height="80" fill="#26342e"/>
        <circle cx="26" cy="27" r="20" fill="#101d19" stroke="#ba9369" stroke-width="2"/>
        <circle cx="26" cy="27" r="9" fill="#706b52"/><circle cx="26" cy="65" r="7" fill="#c6a579"/>
      </g></g>)
}

fn furnishings<'a>() -> Svgr<'a> {
    let floorboards = (1..20)
        .map(|i| svgr!(<path d={format!("M{} 0v620",i*48)} stroke="#b48b69" stroke-width="2"/>))
        .collect::<Vec<_>>();
    let book_colors = ["#d59162", "#b5c5a2", "#e4c990", "#738e83", "#bc7865"];
    let records = (0..23)
        .map(|i| svgr!(<rect x={i*6} y="0" width="4" height={28+i%5} fill={book_colors[i%5]}/>))
        .collect::<Vec<_>>();
    let stripes = (0..8)
        .map(|i| svgr!(<path d={format!("M0 {}h447",i*14)} stroke="#d7a07a" stroke-width="4"/>))
        .collect::<Vec<_>>();
    svgr!(<g>
      {block((0.,0.,-23.),(940.,620.,23.),["#d7b68b","#977454","#805d48"])}
      <g transform={floor(0.,0.,0.)}>{floorboards}</g>
      {polygon(&[(0.,0.,0.),(0.,620.,0.),(0.,620.,204.),(0.,0.,204.)],"#8da69a")}
      {polygon(&[(0.,0.,0.),(940.,0.,0.),(940.,0.,204.),(0.,0.,204.)],"#e5d2ab")}
      <g transform={back(0.,0.,0.)}>
        <rect width="940" height="8" fill="#ac9c7d"/>
        <rect x="86" y="58" width="242" height="122" fill="#89684a"/>
        <rect x="92" y="64" width="230" height="110" fill="#afc7b5"/>
        <circle cx="269" cy="146" r="17" fill="#f3d9a1"/>
        <path d="M92 68l67 66 40 -32 40 29 83 -54v-13H92Z" fill="#779887"/>
        <path d="M206 63v112 M92 118h231" stroke="#ece0bd" stroke-width="6"/>
        <rect x="540" y="57" width="91" height="113" fill="#987650"/><rect x="545" y="62" width="81" height="103" fill="#eee2be"/>
        <circle cx="583" cy="116" r="30" fill="#a94d39"/><path d="M555 85l51 56M560 81l51 56" stroke="#e9be8e" stroke-width="4"/>
        <rect x="659" y="70" width="71" height="86" fill="#73694e"/><rect x="664" y="75" width="61" height="76" fill="#9ab4a1"/>
        <path d="M668 80l23 58 26 -58Z" fill="#3b6559"/>
      </g>
      <g transform={side(1.,196.,57.)}><rect width="200" height="115" rx="4" fill="#35443d"/><rect x="5" y="5" width="190" height="105" fill="#182a27"/>
        <path d="M17 15l110 80h20L37 15Z" fill="#2c4039"/></g>
      <g transform={floor(280.,135.,1.)}><rect width="457" height="380" rx="17" fill="#b46f51"/>
        <rect x="8" y="8" width="441" height="364" rx="13" fill="none" stroke="#e9bf94" stroke-width="5"/>
        <g transform="translate(5 231)">{stripes}</g></g>
      {block((52.,93.,0.),(105.,418.,61.),OAK)}
      <g transform={side(158.,184.,12.)}><rect width="148" height="36" fill="#504636"/>{records}</g>
      {speaker(134.)}{speaker(420.)}
      {block((72.,255.,61.),(77.,85.,8.),BLACK)}
      <g transform={floor(110.,300.,70.)}><circle r="30" fill="#111c19"/><circle r="22" fill="none" stroke="#647367" stroke-width="1.5"/><circle r="8" fill="#d88b58"/><path d="M26 -30L13 3" stroke="#d2c8a9" stroke-width="3"/></g>
      {block((684.,155.,0.),(152.,290.,21.),OAK)}
      {block((675.,146.,20.),(163.,307.,34.),VELVET)}
      {block((790.,145.,51.),(50.,309.,65.),VELVET)}
      {block((674.,146.,51.),(128.,19.,41.),VELVET)}
      {block((674.,434.,51.),(128.,19.,41.),VELVET)}
      {block((681.,170.,52.),(105.,125.,15.),VELVET)}
      {block((681.,299.,52.),(105.,127.,15.),VELVET)}
      {block((754.,178.,67.),(28.,71.,40.),["#e2af79","#ba8056","#a16d4b"])}
      {block((754.,349.,67.),(26.,66.,38.),["#e9d8b7","#c7b694","#af9d80"])}
      {block((443.,258.,0.),(77.,112.,36.),BLACK)}
      {block((414.,230.,36.),(137.,163.,9.),OAK)}
      {block((434.,244.,45.),(63.,66.,6.),["#e1ba7d","#bc8f5d","#997351"])}
      <g transform={floor(505.,340.,46.)}><circle r="13" fill="#efe0b9"/><circle r="9" fill="#654b39"/></g>
      {block((824.,38.,0.),(58.,58.,53.),["#b67e58","#a96f4a","#83583e"])}
      <g transform={format!("translate({} {})",project((853.,65.,50.)).0,project((853.,65.,50.)).1)}>
        <path d="M0 0Q-39 -30 -48 -98Q-14 -88 0 0 M0 0Q-14 -99 14 -139Q29 -64 0 0 M0 0Q30 -83 62 -87Q45 -33 0 0" fill="#4a715b"/>
        <path d="M0 0Q-48 -16 -68 -54Q-26 -56 0 0 M0 0Q13 -67 40 -61Q29 -21 0 0" fill="#759372"/>
      </g>
    </g>)
}

pub fn overhead<'a>(time: f32) -> Svgr<'a> {
    // Mirror (149,163) across the back wall y=0. Both packets travel
    // at the same illustrated speed and meet the receiver at (737,305).
    let s = (149., 163.);
    let r = (737., 305.);
    let dx: f32 = r.0 - s.0;
    let dy: f32 = r.1 - s.1;
    let direct = dx.hypot(dy);
    let reflected = dx.hypot(r.1 + s.1);
    let hit = s.0 + dx * s.1 / (s.1 + r.1);
    let show = ease((time - 2.6) / 0.55);
    let distance = (time * 208.) % 940.;
    let progress = |len: f32| (distance / len).min(1.);
    let d = progress(direct);
    let b = progress(reflected);
    let heading = if time < 2.8 {
        "First, the direct sound."
    } else if time < 6.9 {
        "Then, the wall reflection."
    } else {
        "Some notes get louder at the sofa."
    };
    let arcs = (0..4)
        .map(|i| {
            let rad = 1. + (time * 208. + i as f32 * 235.) % 940.;
            let alpha = 0.42 * (1. - rad / 1100.);
            svgr!(<g fill="none" stroke-width="1.7">
            <circle cx={s.0} cy={s.1} r={rad} stroke="#136271" opacity={alpha}/>
            <circle cx={s.0} cy={-s.1} r={rad} stroke="#ad4926" opacity={alpha*show}/>
        </g>)
        })
        .collect::<Vec<_>>();
    let camera = 1. + 0.038 * ease(time / 10.);
    svgr!(<g>{mark(AMBER)}{text(565,112,58,PAPER,heading)}
      <g transform={format!("translate({} {}) scale({camera})",960.*(1.-camera),555.*(1.-camera))}>
        {furnishings()}
        <g transform={floor(0.,0.,94.)}>
          <defs><clipPath id="room-plane"><rect width="940" height="620"/></clipPath></defs>
          <g clip-path="url(#room-plane)">{arcs}</g>
          <path d="M149 163L737 305" stroke="#f9edcb" stroke-width="10" fill="none"/>
          <path d="M149 163L737 305" stroke="#155c6a" stroke-width="5" fill="none"/>
          <g opacity={show}><path d={format!("M149 163L{hit} 0L737 305")} fill="none" stroke="#f9dfae" stroke-width="10"/>
            <path d={format!("M149 163L{hit} 0L737 305")} fill="none" stroke="#a14127" stroke-width="5" stroke-dasharray="14 8"/>
            <circle cx={s.0+dx*b} cy={(-s.1+(s.1+r.1)*b).abs()} r="12" fill="#ffb073" stroke="#6b402a" stroke-width="3"/></g>
          <circle cx={s.0+dx*d} cy={s.1+dy*d} r="11" fill="#b7e3df" stroke="#184c57" stroke-width="3"/>
          <circle cx="737" cy="305" r="18" fill="none" stroke="#203b32" stroke-width="3"/>
        </g>
      </g>
      {text(110,977,32,SAGE,"One listening position · slowed down")}
      <path d="M1100 965h52" stroke="#acd3cf" stroke-width="5"/>{text(1169,976,33,PAPER,"Direct")}
      <g opacity={show}><path d="M1377 965h60" stroke={AMBER} stroke-width="5" stroke-dasharray="10 5"/>{text(1450,976,33,PAPER,"Reflected")}</g>
    </g>)
}
