use fframes::{AudioMap, Svgr, svgr};
use std::fmt::Write;

const TAKE: f32 = 10.;
pub const DURATION: f32 = TAKE * 3.;
const INK: &str = "#191424";
const PAPER: &str = "#fff0ce";
const GREEN: &str = "#d8ff43";

// Same bass shelf and dB/octave tilt as the three presets in src/profile.ts.
const TARGETS: [(&str, f32, f32, &str); 3] = [
    (
        "Even balance",
        0.,
        0.,
        "Find the bass line under the short guitar chords.",
    ),
    (
        "A little more bass",
        0.,
        0.65,
        "Same phrase. Hear the guitar soften against the bass.",
    ),
    (
        "Fuller drums and bass",
        4.,
        0.3,
        "Listen for the extra weight behind each low note.",
    ),
];

pub fn audio() -> AudioMap<'static> {
    let tracks = TARGETS
        .iter()
        .enumerate()
        .map(|(i, &(_, bass, tilt, _))| {
            let start = i as f32 * TAKE;
            let mut track = super::score::track(
                "sunday-dub.m4a",
                start..start + TAKE,
                12.,
                [-8.4, -13.6, -13.6][i],
            )
            .fade_in(if i == 0 { 0.6 } else { 0.08 })
            .fade_out(if i == 2 { 0.65 } else { 0.12 });
            if tilt > 0. {
                // One shallow shelf per octave approximates a constant slope.
                for hz in [
                    31.25, 62.5, 125., 250., 500., 1000., 2000., 4000., 8000., 16000.,
                ] {
                    track = track.low_shelf(hz, tilt);
                }
            }
            if bass > 0. {
                track = track.low_shelf(110., bass);
            }
            track
        })
        .collect::<Vec<_>>();
    AudioMap::from(tracks)
}

fn line(x: i32, y: i32, size: i32, color: &str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} fill={color.to_string()}>{words}</text>)
}

// RMS below 140 Hz in the reference phrase, on the 30 fps picture clock.
const BASS_PULSE: [u8; 300] = [
    1, 7, 48, 64, 71, 84, 99, 113, 122, 126, 118, 36, 198, 180, 199, 186, 193, 198, 192, 159, 241,
    165, 204, 178, 184, 191, 181, 181, 184, 171, 176, 174, 160, 184, 167, 173, 153, 220, 168, 204,
    207, 210, 194, 215, 189, 211, 200, 199, 204, 205, 193, 186, 70, 46, 21, 38, 227, 240, 196, 215,
    202, 200, 204, 204, 185, 125, 45, 18, 11, 10, 8, 6, 200, 182, 53, 29, 17, 22, 20, 11, 12, 19,
    29, 12, 10, 10, 12, 11, 11, 13, 236, 116, 38, 27, 19, 20, 15, 8, 8, 82, 217, 212, 194, 187,
    184, 180, 79, 93, 191, 233, 203, 184, 213, 197, 197, 210, 197, 206, 203, 194, 206, 203, 196,
    208, 128, 63, 112, 222, 205, 206, 194, 197, 204, 186, 202, 194, 191, 174, 96, 47, 18, 18, 18,
    193, 100, 36, 25, 25, 19, 15, 16, 13, 20, 15, 17, 16, 18, 14, 15, 16, 104, 225, 68, 39, 25, 27,
    19, 17, 20, 20, 31, 21, 20, 19, 18, 13, 12, 11, 215, 193, 218, 197, 213, 184, 209, 195, 199,
    201, 204, 196, 216, 160, 53, 16, 6, 4, 67, 199, 245, 208, 205, 208, 206, 198, 219, 190, 214,
    202, 181, 91, 47, 16, 8, 105, 179, 64, 29, 26, 17, 13, 7, 3, 12, 17, 8, 8, 8, 9, 3, 2, 2, 195,
    138, 45, 30, 19, 17, 10, 6, 6, 67, 216, 216, 196, 188, 185, 189, 80, 59, 213, 171, 224, 198,
    202, 210, 191, 207, 202, 197, 201, 201, 194, 210, 190, 159, 82, 31, 87, 255, 218, 212, 218,
    200, 220, 207, 199, 219, 147, 35, 17, 11, 3, 2, 2, 189, 115, 42, 28, 22, 16, 9, 6, 4, 56, 231,
    232, 193, 188, 123, 55,
];

pub fn bench(t: f32) -> Svgr<'static> {
    let i = ((t / TAKE) as usize).min(2);
    let (name, bass, tilt, cue) = TARGETS[i];
    let color = ["#F5BE81", "#A9DCC8", GREEN][i];
    let mut path = String::new();
    for n in 0..=160 {
        let x = n as f32 / 160.;
        let hz = 30. * 400_f32.powf(x);
        let db = bass / (1. + (hz / 110.).powi(3)) - tilt * (hz / 1000.).log2();
        write!(
            path,
            "{}{} {}",
            if n == 0 { "M" } else { "L" },
            155. + 1610. * x,
            651. - 31. * db
        )
        .unwrap();
    }
    let elapsed = (t - i as f32 * TAKE) / TAKE;
    let bars = BASS_PULSE.chunks(3).enumerate().map(|(index, chunk)| {
        let height = 4. + 55. * f32::from(*chunk.iter().max().unwrap()) / 255.;
        let x = 718 + 11 * index;
        svgr!(<rect x={x} y={956.-height} width="8" height={height} rx="2" fill={if (index as f32) < elapsed*100. {INK} else {"#AFA597"}}/>)
    }).collect::<Vec<_>>();
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
        {line(95,105,43,INK,"SUNDAY DUB   /   TARGET CURVE AUDITION")}
        {line(88,276,116,INK,name)}
        {line(96,365,50,INK,cue)}
        <rect x="95" y="426" width="1730" height="432" rx="14" fill={INK}/>
        <path d="M155 651H1765" stroke="#78747A" fill="none" stroke-width="4" stroke-dasharray="10 13"/>
        <path d={path} fill="none" stroke={color} stroke-width="10" stroke-linecap="round"/>
        {line(150,806,39,PAPER,"Low notes")}{line(835,806,39,PAPER,"Middle")}{line(1540,806,39,PAPER,"High notes")}
        {line(96,957,43,INK,"Follow the bass pulse")}
        {bars}

        {line(96,1033,28,INK,"Sunday Dub · Kevin MacLeod · CC BY 4.0 · excerpt and EQ edits")}
    </g>)
}

pub const EXPLAIN: f32 = 18.;
pub fn purpose(t: f32) -> Svgr<'static> {
    let taste = ((t - 5.7) / 0.65).clamp(0., 1.);
    let lift = taste * taste * (3. - 2. * taste);
    if t >= 12. {
        return svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
          {line(96,140,48,INK,"IN A PLAYER WITH ONE EQ")}
          {line(90,358,110,INK,"Apply the filters once.")}
          {line(96,530,61,INK,"Enter Roomform’s values in your player’s EQ.")}
          {line(96,640,61,INK,"Those filters are your room correction.")}
          <path d="M102 834H1735m-38-25 38 25-38 25" stroke={INK} stroke-width="7" fill="none"/></g>);
    }
    let curve = format!(
        "M155 {} H445 C630 {} 635 760 930 760 H1755",
        760. - 105. * lift,
        760. - 105. * lift
    );
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
      {line(100,114,48,INK,"WIIM EXAMPLE   /   TWO SEPARATE CONTROLS")}
      {line(92,305,114,INK,if t<6. {"1. RoomFit"}else{"2. Personal EQ"})}
      {line(100,417,51,INK,if t<6. {"The mic measures your seat. RoomFit aims for your target."}else{"Keep RoomFit on. Add bass with the separate EQ."})}
      <rect x="95" y="518" width="1730" height="366" rx="16" fill={INK}/>
      {line(150,596,39,PAPER,if t<6. {"Example target: even balance"}else{"Same correction, with a bass lift"})}
      <path d="M155 760H1755" fill="none" stroke={PAPER} stroke-width="4" stroke-dasharray="14 12"/>
      <path d={curve} fill="none" stroke={GREEN} stroke-width="10"/>
      {line(155,843,39,PAPER,"Low notes")}{line(1510,843,39,PAPER,"High notes")}
      {line(99,989,51,INK,if t<6. {"Room correction follows the measurement."}else{"The bass lift plays on top of the room correction."})}
    </g>)
}
