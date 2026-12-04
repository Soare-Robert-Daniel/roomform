use fframes::{Svgr, svgr};

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const RED: &str = "#FF503B";
const ACID: &str = "#D8FF43";
const PURPLE: &str = "#8964F6";

fn text(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} font-weight="500" fill={color}>{words}</text>)
}

// A brass ear trumpet. The concentric lip and curled tubing share one pivot
// so the court can turn the horn toward the audience.
fn ear_trumpet(t: f32) -> Svgr<'static> {
    let pivot = (t * 3.).sin() * 2.5;
    svgr!(<g transform={format!("translate(995 195) rotate({pivot} 400 367)")} stroke={INK} stroke-linejoin="round" stroke-linecap="round">
      <path d="M211 295Q406 302 495 258Q602 209 642 271Q687 347 617 403Q564 446 509 404Q466 364 512 324Q544 302 559 327Q571 345 545 358Q542 378 563 382Q601 388 622 359Q645 327 626 302Q608 279 577 293Q438 371 238 444Z" fill={ACID} stroke-width="15"/>
      <path d="M217 295Q374 298 479 264M253 420Q410 354 476 333" fill="none" stroke-width="5"/>
      <g transform="rotate(-20 220 355)"><ellipse cx="217" cy="355" rx="141" ry="232" fill={RED} stroke-width="16"/>
      <ellipse cx="209" cy="350" rx="111" ry="200" fill={INK} stroke-width="4"/>
      <ellipse cx="205" cy="349" rx="77" ry="150" fill={PURPLE} stroke-width="8"/>
      <ellipse cx="212" cy="350" rx="35" ry="90" fill={INK} stroke-width="4"/>
      <path d="M145 218Q110 293 122 355" fill="none" stroke={PAPER} stroke-width="7"/></g>
      <path d="M533 442q10 40 52 46l5 22 -83 18 -15-18q30-38 15-61Z" stroke-width="10" fill={PAPER}/>
    </g>)
}

pub fn instruction(t: f32) -> Svgr<'static> {
    let rays = (0..5).map(|i| {
        let angle = -55 + 27*i;
        let len = 56.+14.*(t*7.-i as f32*0.7).sin();
        svgr!(<path transform={format!("translate(1190 555) rotate({angle})")} d={format!("M-235 0h-{len}")} stroke={PAPER} stroke-width="11" stroke-linecap="round"/>)
    }).collect::<Vec<_>>();
    svgr!(<g><rect width="1920" height="1080" fill={INK}/>
      <path d="M1108 0H1920V1080H882Z" fill={PURPLE}/>
      <g transform="translate(95 117) rotate(-4)"><rect width="616" height="82" fill={RED}/>{text(21,59,48,INK,"LISTENING INSTRUCTIONS")}</g>
      {text(91,401,133,PAPER,"Listen to the")}
      {text(91,568,120,ACID,"high strings.")}
      {text(96,907,38,PAPER,"One note rings out. Follow it into the replay.")}
      <g transform="translate(80 0)">{rays}{ear_trumpet(t)}</g>
    </g>)
}
