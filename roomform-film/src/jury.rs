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
      <g transform="translate(95 117) rotate(-4)"><rect width="493" height="82" fill={RED}/>{text(21,59,48,INK,"JURY INSTRUCTIONS")}</g>
      {text(91,401,133,PAPER,"Two takes.")}
      {text(91,568,120,ACID,"Which sounds")}{text(91,704,120,ACID,"clearer?")}
      {text(96,907,48,PAPER,"Listen past the volume.")}
      <g transform="translate(80 0)">{rays}{ear_trumpet(t)}</g>
    </g>)
}

pub fn vote(t: f32) -> Svgr<'static> {
    let index = t.floor().clamp(0., 3.) as usize;
    let wobble = 7. * (-7. * t.fract()).exp();
    let count = ["3", "2", "1", "?"][index];
    let paper_y = 32. * (-4. * t).exp();
    svgr!(<g><rect width="1920" height="1080" fill={RED}/>
      <path d="M0 0H850L692 1080H0Z" fill={INK}/>
      <g transform={format!("translate(122 {}) rotate(-4 280 350)",206.+paper_y)}>
        <rect x="16" y="17" width="545" height="654" fill={PURPLE}/>
        <path d="M0 0H545V654L526 640l-22 14-22-14-23 14-23-14-23 14-23-14-23 14-23-14-23 14-23-14-23 14-23-14-23 14-23-14-23 14-23-14-23 14-23-14-23 14-23-14-23 14-23-14-22 14Z" fill={PAPER}/>
        {text(47,93,64,INK,"JURY BALLOT")}
        <path d="M46 124h443" stroke={INK} stroke-width="7"/>
        <rect x="55" y="210" width="64" height="64" fill="none" stroke={INK} stroke-width="7"/>{text(157,268,69,INK,"Take 1")}
        <rect x="55" y="333" width="64" height="64" fill="none" stroke={INK} stroke-width="7"/>{text(157,391,69,INK,"Take 2")}
        <path d="M49 496h436" stroke={INK} stroke-width="3" stroke-dasharray="9 11"/>
        {text(51,579,43,INK,"Both work? Call a tie.")}
      </g>
      {text(867,265,90,INK,"Cast your vote.")}
      <g transform={format!("rotate({wobble} 1330 570)")}>
        <circle cx="1330" cy="564" r="200" fill={ACID} stroke={INK} stroke-width="13"/>
        <text x="1330" y="675" text-anchor="middle" font-family="DM Sans" font-size="325" fill={INK}>{count}</text></g>
      {text(890,918,58,INK,"Pause to decide.")}
    </g>)
}

pub fn export(t: f32) -> Svgr<'static> {
    let progress = ((t - 0.18) / 1.05).clamp(0., 1.);
    let fed = 1. - (1. - progress).powi(3);
    let lamp = if t < 2.45 { PAPER } else { ACID };
    let paper_clip = (555. * fed).max(0.01);
    let teeth = "l-12 -7 -12 7".repeat(30);
    svgr!(<g><rect width="1920" height="1080" fill={INK}/>
      <g transform="translate(86 105) rotate(-3)"><rect width="485" height="85" fill={ACID}/>{text(18,59,47,INK,"COURT TRANSCRIPT")}</g>
      {text(85,397,111,PAPER,"Take the")}{text(85,522,108,PAPER,"verdict home.")}
      {text(90,701,53,PAPER,"Copy each filter into")}{text(90,770,53,PAPER,"your player’s EQ.")}
      <g transform="translate(902 100) rotate(2 456 420)">
        <rect x="13" y="18" width="884" height="223" rx="10" fill={PURPLE}/>
        <rect width="884" height="223" rx="10" fill={RED} stroke={INK} stroke-width="7"/>
        <circle cx="52" cy="60" r="13" fill={lamp} stroke={INK} stroke-width="4"/>
        {text(85,77,43,INK,"ROOMFORM  /  PARAMETRIC EQ")}
        <rect x="43" y="139" width="798" height="42" rx="18" fill={INK}/>
        <defs><clipPath id="verdictPrinter"><rect x="66" y="160" width="753" height={paper_clip}/></clipPath></defs>
        <g clip-path="url(#verdictPrinter)"><g transform={format!("translate(68 {})",160.-555.*(1.-fed))}>
          <path d={format!("M0 0H750V540H736{teeth}H0Z")} fill={PAPER}/>
          {text(37,87,52,INK,"FILTER SLIP")}
          {text(39,146,34,INK,"Auto match    /    1 kHz limit")}
          <path d="M37 181H716" stroke={INK} stroke-width="4" stroke-dasharray="14 8"/>
          {text(39,244,36,INK,"Frequency")}{text(343,244,36,INK,"Gain")}{text(597,244,36,INK,"Q")}
          {text(38,330,53,INK,"461 Hz")}{text(343,330,53,INK,"−7.4 dB")}{text(595,330,53,INK,"1.99")}
          {text(38,431,53,INK,"981 Hz")}{text(343,431,53,INK,"−9.4 dB")}{text(595,431,53,INK,"1.13")}
          <path d="M38 473h678" stroke={INK} stroke-width="4" stroke-dasharray="14 8"/>
        </g></g>
      </g>
    </g>)
}
