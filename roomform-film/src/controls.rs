use fframes::{FFramesContext, Svgr, svgr};

fn capture<'a>(
    ctx: &FFramesContext<'a, '_>,
    file: &str,
    x: i32,
    y: i32,
    w: i32,
    h: i32,
) -> Svgr<'a> {
    let Some(bitmap) = ctx.get_image(file) else {
        return Svgr::empty();
    };
    svgr!(<image href={bitmap.href()} x={x} y={y} width={w} height={h}/>)
}

fn pointer(x: f32, y: f32, age: f32) -> Svgr<'static> {
    let approach = (1. - age / 0.65).clamp(0., 1.).powi(2);
    let pulse = ((age - 0.65) / 0.6).clamp(0., 1.);
    svgr!(<g transform={format!("translate({} {})",x+44.*approach,y+55.*approach)}>
        <circle r={10.+30.*pulse} fill="none" stroke="#6743C3" stroke-width="5" opacity={if age<0.65{0.}else{1.-pulse}}/>
        <path d="M0 0l11 48 10-16 17 20 9-9-18-19 18-4Z" fill="#D8FF43" stroke="#191424" stroke-width="5" stroke-linejoin="round"/>
    </g>)
}

// Hold the real control at presentation size. The paper insert slides out to reveal
// the recorder in the same position in the story.
pub fn insert<'a>(
    base: Svgr<'a>,
    t: f32,
    calibration: bool,
    ctx: &FFramesContext<'a, '_>,
) -> Svgr<'a> {
    let (start, end) = if calibration { (0., 7.2) } else { (0., 2.85) };
    if t < start || t >= end {
        return base;
    }
    let age = t - start;
    let edge = (age.min(end - t) / 0.38).clamp(0., 1.);
    let p = edge * edge * (3. - 2. * edge);
    let modal = calibration && age >= 2.85;
    let (title, line) = if modal {
        (
            "Start calibration",
            "Press Start calibration when the room is quiet.",
        )
    } else if calibration {
        (
            "Choose Auto calibrate",
            "Keep the microphone where you listen.",
        )
    } else {
        (
            "Use your phone or laptop mic",
            "Put it at ear height. Play the tone through your speakers.",
        )
    };
    let face = if modal {
        svgr!(<g>{capture(ctx,"calibration-confirm.png",161,243,825,665)}
          <g transform="translate(1072 412)" font-family="DM Sans" fill="#191424">
          <text y="0" font-size="52">"What you’ll hear"</text>
          <path d="M0 31h580" stroke="#BCB19D" stroke-width="3"/>
          <text y="114" font-size="45">"1. A rising tone"</text>
          <text y="200" font-size="45">"2. A few settings to compare"</text>
          <text y="286" font-size="45">"3. One last check"</text></g>
          {pointer(881.,844.,age-2.85)}</g>)
    } else {
        svgr!(<g><rect x="176" y="338" width="1575" height="458" rx="14" fill="#191424"/>
          <rect x="168" y="328" width="1575" height="458" rx="14" fill="#ECEBE6" stroke="#191424" stroke-width="6"/>
          {capture(ctx,"measure-head.png",232,351,1424,80)}
          {capture(ctx,"test-sound.png",232,433,1424,252)}
          {capture(ctx,"start-row.png",232,672,1424,114)}
          {if calibration {pointer(932.,405.,age)} else if age<1.6 {pointer(433.,548.,age)} else {pointer(1510.,744.,age-1.6)}}
        </g>)
    };
    svgr!(<g>{base}<g transform={format!("translate(0 {})",1080.*(1.-p))}>
        <rect width="1920" height="1080" fill="#FFF0CE"/>
        <path d="M0 0h1920v22H0Z" fill="#8964F6"/>
        <text x="128" y="102" font-family="DM Sans" font-size="35" fill="#50495B">"IN ROOMFORM"</text>
        <text x="122" y="209" font-family="DM Sans" font-size="89" fill="#191424">{title}</text>
        {face}<text x="125" y="961" font-family="DM Sans" font-size="52" fill="#191424">{line}</text>
    </g></g>)
}
