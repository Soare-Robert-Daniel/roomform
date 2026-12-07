use fframes::{FFramesContext, Svgr, svgr};

pub const LENGTH: f32 = 22.;

pub fn draw<'a>(t: f32, ctx: &FFramesContext<'a, '_>) -> Svgr<'a> {
    let chart = ctx.get_image("room-response.png").expect("room response chart");
    let phase = if t < 6. { 0 } else if t < 11. { 1 } else if t < 16. { 2 } else { 3 };
    let (headline, caption) = [
        ("Read the room from left to right.", "Bass is on the left. Treble is on the right. Height shows relative level in dB."),
        ("Find the dashed target.", "At 80 Hz, the goal here is 0 dB. A point above it means extra bass."),
        ("80 Hz before: +11.6 dB", "The blue dot is the measurement at the seat. This bass note stands out."),
        ("80 Hz after: +2.0 dB estimated", "Orange is the prediction. The gap shrinks by 9.6 dB. A seat check measures the result."),
    ][phase];
    let u = ((t - 5.7) / 1.2).clamp(0., 1.);
    let zoom = u*u*(3.-2.*u);
    let scale = 1.30 + 1.65*zoom;
    let x = 89. - 68.*scale;
    let y = 234. - 135.*scale - 179.*zoom;
    let marker_y = [395.,395.,277.,375.][phase];
    let accent = ["#FFF1D6","#DBDDD3","#68AFFF","#FF995B"][phase];
    svgr!(<g font-family="DM Sans">
      <rect width="1920" height="1080" fill="#192022"/>
      <text x="90" y="77" fill="#B9C9C6" font-size="35">"ROOM RESPONSE   /   READING THE GRAPH"</text>
      <text x="85" y="183" fill={accent} font-size="86">{headline}</text>
      <defs><clipPath id="graph-window"><rect x="88" y="232" width="1744" height="660" rx="8"/></clipPath></defs>
      <g clip-path="url(#graph-window)">
        <g transform={format!("translate({x} {y}) scale({scale})")}>
          <image href={chart.href()} width="1462" height="746"/>
          {if phase>0 {svgr!(<circle cx="292" cy={marker_y} r="9" stroke={accent} stroke-width="2" fill="none"/>)}else{Svgr::empty()}}
        </g>
      </g>
      <text x="90" y="992" font-size="39" fill="#FFF1D6">{caption}</text>
    </g>)
}
