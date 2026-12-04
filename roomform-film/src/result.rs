use super::{AMBER, PAPER, SAGE, ease, mark, text};
use fframes::{Svgr, svgr};
pub fn comparison<'a>(time: f32, duration: f32) -> Svgr<'a> {
    let corrected = time >= duration / 2.;
    let age = if corrected {
        time - duration / 2.
    } else {
        time
    };
    let change = if corrected { ease(age / 0.35) } else { 0. };
    let db = 8. - 6. * change;
    // Magnitude of an analog peaking EQ on a logarithmic frequency axis.
    let path = |gain: f32| {
        let a = 10f32.powf(gain / 40.);
        (0..201)
            .map(|i| {
                let u = i as f32 / 200.;
                let hz = 40. * 10f32.powf(u);
                let f = hz / 130.;
                let detune = (1. - f * f).powi(2);
                let w = (f / 1.1).powi(2);
                let magnitude = 10. * ((detune + w * a * a) / (detune + w / (a * a))).log10();
                format!(
                    "{}{:.1} {:.1}",
                    if i == 0 { "M" } else { "L" },
                    130. + 1220. * u,
                    730. - magnitude * 31.
                )
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let before = path(8.);
    let trace = path(db);
    let progress = ease((age / (duration / 2.)).min(1.));
    svgr!(<g>{mark(AMBER)}
      {text(108,290,90,PAPER,if corrected{"Same phrase. Less boom."}else{"Listen to the bass line."})}
      <rect x="106" y="358" width="1705" height="502" rx="18" fill="#243633"/>
      <path d="M130 730H1350 M130 606H1350 M130 482H1350" fill="none" stroke="#52685c" stroke-width="2" stroke-dasharray="7 9"/>
      <path d={before} fill="none" stroke="#8ab6cf" stroke-width="4"/>
      <path d={trace} fill="none" stroke={if corrected{AMBER}else{"#8ab6cf"}} stroke-width="7"/>
      {text(1404,516,52,PAPER,if corrected{"S  Corrected"}else{"A  Original"})}
      {text(1404,604,54,if corrected{AMBER}else{"#8ab6cf"},if corrected{"+2 dB"}else{"+8 dB"})}
      {text(1406,668,32,SAGE,"at 130 Hz")}
      <path d="M1406 741H1740" stroke="#63796a" stroke-width="5"/>
      <path d={format!("M1406 741h{}",1.+333.*progress)} stroke={PAPER} stroke-width="5"/>
      {text(109,955,33,SAGE,"Simulated room · identical music excerpt")}
    </g>)
}
