use fframes::{FFramesContext, Svgr, svgr};
use std::sync::LazyLock;

const INK: &str = "#191424";
const PAPER: &str = "#FFF0CE";
const TOMATO: &str = "#FF503B";
const ACID: &str = "#D8FF43";
const PURPLE: &str = "#8964F6";

fn type_at(x: i32, y: i32, size: i32, color: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} font-weight="500" fill={color}>{words}</text>)
}

fn docket(tag: &'static str) -> Svgr<'static> {
    svgr!(<g transform="translate(98 68)"><rect width="285" height="58" fill={INK}/>
        {type_at(19,41,33,PAPER,tag)}
        <path d="M300 4v50m10-50v50m6-50v50m14-50v50m7-50v50m13-50v50m7-50v50" stroke={INK} stroke-width="4"/>
    </g>)
}

// A seating-level microphone, printed as two displaced spot-color plates.
fn stand(t: f32) -> Svgr<'static> {
    let arm = 33. * (1. - (t / 1.25).clamp(0., 1.)).powi(2);
    svgr!(<g transform="translate(91 535)" stroke-linejoin="round" stroke-linecap="round">
        <path d="M33 176q0-34 34-34h47V73q0-33 34-33h235q36 0 36 36v83h44q30 0 30 33v100H33Z" fill={PURPLE} stroke={INK} stroke-width="12"/>
        <path d="M109 146v55h289v-48M251 55v128M66 292l-13 37m409-37 12 37" fill="none" stroke={INK} stroke-width="10"/>
        <path d="M531 316V130" fill="none" stroke={INK} stroke-width="11"/>
        <path d="M523 316l-46 17m47-17h53" fill="none" stroke={INK} stroke-width="9"/>
        <g transform={format!("rotate({arm} 531 130)")}><path d="M531 130l-126-88" fill="none" stroke={INK} stroke-width="11"/><g transform="translate(365 14) rotate(34)"><rect x="-28" y="-15" width="145" height="35" rx="17" fill={ACID} stroke={INK} stroke-width="8"/><path d="M-9-10V13M0-10V13M9-10V13" stroke={INK} stroke-width="4"/></g></g>
        <path d="M198 15H319" fill="none" stroke={INK} stroke-width="4" stroke-dasharray="12 9"/>
    </g>)
}

static CHIRP: LazyLock<String> = LazyLock::new(|| {
    let mut path = String::new();
    use std::fmt::Write;
    for i in 0..=850 {
        let u = i as f32 / 850.;
        let phase = (4.0_f32.powf(2.4 * u) - 1.) * 4.;
        let y = 677. - 86. * phase.sin();
        write!(
            path,
            "{}{} {:.1}",
            if i == 0 { "M" } else { "L" },
            110 + i * 2,
            y
        )
        .unwrap();
    }
    path
});

pub fn measure<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    // Let the scope appear while the orchestra is still decaying. The cursor
    // stays at the start frequency until the actual playback begins.
    if (1.45..2.).contains(&t) {
        let opacity = (t - 1.45) / 0.55;
        return super::wipe(
            measure_shot(t, ctx),
            measure_shot(2., ctx),
            opacity,
            "sweepEdge",
        );
    }
    if (6.0..6.4).contains(&t) {
        return super::wipe(
            measure_shot(5.999, ctx),
            measure_shot(t, ctx),
            (t - 6.) / 0.4,
            "captureEdge",
        );
    }
    measure_shot(t, ctx)
}

fn measure_shot<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    if t < 2.0 {
        let Some(mic) = ctx.get_image("setup.png") else {
            return Svgr::empty();
        };
        let rise = 55. * (-8. * t).exp();
        return svgr!(<g><rect width="1920" height="1080" fill={ACID}/>{docket("EXHIBIT A / 01")}
          {type_at(90,306,124,INK,"Mic at ear height.")}{type_at(94,408,79,INK,"At your seat.")}{stand(t)}
          <g transform={format!("translate(787 {}) rotate(-3 510 222)",453.+rise)}>
            <rect x="15" y="16" width="1008" height="415" fill={INK}/><rect width="1008" height="415" fill={PAPER} stroke={INK} stroke-width="7"/>
            <image x="15" y="15" width="978" height="385" href={mic.href()}/>
            <path d="M398 -13l139 -7 -1 39 -144 4z" fill={TOMATO}/></g>
        </g>);
    }
    if t < 6.0 {
        let progress = ((t - 2.) / 4.).clamp(0., 1.);
        let cursor = 110. + 1700. * progress;
        // This time axis follows the audible probe. The graphic abbreviates its cycles.
        let hz = 30. * 400.0_f32.powf(progress);
        let readout = if hz < 1000. {
            format!("{hz:.0} Hz")
        } else {
            format!("{:.1} kHz", hz / 1000.)
        };
        return svgr!(<g><rect width="1920" height="1080" fill={INK}/>
          <path d="M0 0H1920L1920 120L0 180Z" fill={TOMATO}/>
          {type_at(100,102,46,INK,"ROOMFORM   /   TEST SIGNAL")}
          {type_at(92,390,150,PAPER,"Hear the tone rise.")}
          <path d="M110 677H1810" stroke={PURPLE} stroke-width="3" stroke-dasharray="8 12"/>
          <path d={CHIRP.as_str()} fill="none" stroke="#595069" stroke-width="5"/>
          <defs><clipPath id="exhibitInk"><rect x="105" y="522" width={10.+1700.*progress} height="290"/></clipPath></defs>
          <path d={CHIRP.as_str()} fill="none" stroke={ACID} stroke-width="9" clip-path="url(#exhibitInk)"/>
          <path d={format!("M{cursor} 553v254")} stroke={TOMATO} stroke-width="5"/>
          {type_at(105,921,47,PAPER,"LOW")}{type_at(1660,921,47,PAPER,"HIGH")}
          <text x="956" y="930" text-anchor="middle" font-family="DM Sans" font-size="64" fill={ACID}>{readout}</text>
        </g>);
    }
    let Some(response) = ctx.get_image("response.png") else {
        return Svgr::empty();
    };
    let drawn = ((t - 6.18) / 0.67).clamp(0., 1.);
    let lift = 65. * (-11. * (t - 6.)).exp();
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>{docket("EXHIBIT A / 02")}
      {type_at(88,328,127,INK,"There’s the peak.")}
      <g transform={format!("translate(95 {}) rotate(-1.5 865 250)",410.+lift)}>
        <rect x="12" y="18" width="1729" height="508" fill={PURPLE}/>
        <rect width="1729" height="508" fill={INK}/><image x="10" y="9" width="1710" height="490" href={response.href()}/>
        <ellipse cx="309" cy="158" rx="66" ry="69" transform="rotate(-15 309 158)" fill="none" stroke={ACID} stroke-width="7" stroke-dasharray="450 450" stroke-dashoffset={450.*(1.-drawn)}/>
      </g>{type_at(99,1010,31,INK,"Example room measurement")}</g>)
}

fn pointer(x: f32, y: f32, tap: f32) -> Svgr<'static> {
    svgr!(<g transform={format!("translate({x} {y}) scale({})",1.-0.16*tap)}>
        <path d="M0 0l11 105 27-27 21 41 22-12-22-40 40-3Z" fill={ACID} stroke={INK} stroke-width="8" stroke-linejoin="round"/>
    </g>)
}

// A mechanical strip-chart recorder follows the three actions in the real dialog.
// This mini plot illustrates the protocol, while the measurement above is captured UI.
fn recorder(age: f32) -> Svgr<'static> {
    let pass = ((age - 1.6) / 0.8).clamp(0., 4.);
    let verified = age >= 3.2;
    let labels = ["Original", "Trial 1", "Trial 2", "Retest"];
    let strips = labels.into_iter().enumerate().map(|(i, label)|{
        let progress=(pass-i as f32+0.4).clamp(0.,1.);
        let y=110+i as i32*101;
        let h=[78,52,24,24][i];
        let curve=format!("M231 {y}h82q19 0 42 -{}q22 -{} 47 0q26 {} 48 {}h206",h/2,h,h/2,h/2);
        svgr!(<g>{type_at(35,y+9,36,PAPER,label)}
          <path d={format!("M228 {y}h430")} fill="none" stroke="#8c7896" stroke-width="3" stroke-dasharray="6 9"/>
          <defs><clipPath id={format!("trace{i}")}><rect x="226" y={y-110} width={(440.*progress).max(0.01)} height="160"/></clipPath></defs>
          <path d={curve} fill="none" stroke={if i==0 {TOMATO} else {ACID}} stroke-width="7" clip-path={format!("url(#trace{i})")}/>
        </g>)
    }).collect::<Vec<_>>();
    svgr!(<g><rect width="740" height="493" fill={INK}/>{strips}
      {type_at(32,473,26,PAPER,if verified{"Example retest"}else{"Example trials"})}
    </g>)
}

pub fn calibrate<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    if t < 3. {
        let Some(target) = ctx.get_image("presets.png") else {
            return Svgr::empty();
        };
        let glide = (1. - (t / 1.4).clamp(0., 1.)).powi(2);
        let tap = (-8. * (t - 1.45).abs()).exp();
        let tilt = -3.2 + 5.0 * (-5. * t).exp();
        return svgr!(<g><rect width="1920" height="1080" fill={PURPLE}/>{docket("EXHIBIT B / 01")}
          {type_at(91,330,128,INK,"Pick a target.")}
          <g transform={format!("rotate({tilt} 938 665)")}>
            <rect x="135" y="415" width="1654" height="615" fill={INK}/>
            <rect x="116" y="395" width="1654" height="615" fill={PAPER} stroke={INK} stroke-width="7"/>
            <defs><clipPath id="targetWindow"><rect x="160" y="435" width="1567" height="531"/></clipPath></defs>
            <g clip-path="url(#targetWindow)"><image x="158" y="405" width="3660" height="868" href={target.href()}/></g>
            {pointer(780.+590.*glide,650.+194.*glide,tap)}
          </g></g>);
    }
    let Some(auto) = ctx.get_image("calibrate.png") else {
        return Svgr::empty();
    };
    let age = t - 3.;
    let y = 125. + 115. * (-8. * age).exp();
    let highlight = if age < 1.6 {
        0
    } else if age < 3.25 {
        1
    } else {
        2
    };
    let press = (-9. * (age - 1.09).abs()).exp();
    let items = ["Measure Original.", "Test up to three.", "Retest the best."];
    let list = items.into_iter().enumerate().map(|(i, words)| {
        let yy = 471+i as i32*110;
        let selected = i == highlight;
        svgr!(<g><circle cx="131" cy={yy-18} r="25" fill={if selected {ACID} else {PAPER}} stroke={INK} stroke-width="5"/>
        {if selected {svgr!(<circle cx="131" cy={yy-18} r="9" fill={INK}/>)} else {Svgr::empty()}}
        {type_at(190,yy,57,INK,words)}</g>)
    }).collect::<Vec<_>>();
    svgr!(<g><rect width="1920" height="1080" fill={TOMATO}/>{docket("EXHIBIT B / 02")}
      {type_at(91,314,103,INK,"Auto calibrate.")}{list}
      <g transform={format!("translate(920 {y}) rotate(2 431 355)")}>
        <rect x="16" y="20" width="866" height="741" fill={INK}/><rect width="866" height="741" fill={PAPER} stroke={INK} stroke-width="7"/>
        {if age < 1.6 {svgr!(<g><image x="16" y="20" width="834" height="676" href={auto.href()}/>{pointer(719.+85.*(-3.*age).exp(),633.+114.*(-3.*age).exp(),press)}</g>)} else {svgr!(<g>{type_at(45,109,55,INK,"Compare the traces.")}<g transform="translate(37 162) scale(1.07)">{recorder(age)}</g></g>)}}
        <path d="M65 -16l200 -8 -2 39 -201 12Z" fill={ACID}/>
      </g>
      {type_at(98,979,44,INK,"For this demo, set “Correct up to” to 1 kHz.")}
    </g>)
}
