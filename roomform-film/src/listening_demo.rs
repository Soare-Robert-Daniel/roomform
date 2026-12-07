use fframes::{AudioTimestamp::Second, AudioTrack, Svgr, svgr};
use std::sync::OnceLock;
const INK: &str = "#1A2527";
const PAPER: &str = "#FFF1D6";
const AMBER: &str = "#FFB369";
const MINT: &str = "#94E4C2";
const SWEEPS: [f32; 3] = [2., 7., 12.];
const PHRASE: f32 = 14.;
const PIANO: [f32; 2] = [21., 21. + PHRASE];
fn label(x: i32, y: i32, size: i32, color: &str, s: &str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} fill={color.to_owned()}>{s.to_owned()}</text>)
}
fn levels() -> &'static [f32] {
    static DATA: OnceLock<Vec<f32>> = OnceLock::new();
    DATA.get_or_init(|| {
        include_str!("../examples/sync/levels.csv")
            .lines()
            .map(|v| v.parse().unwrap())
            .collect()
    })
}
fn trail(t: f32, start: f32, len: f32, y: i32, color: &str, name: &str) -> Svgr<'static> {
    let elapsed = (t - start).clamp(0., len);
    let frames = (len * 30.) as usize;
    let left = 330.;
    let dx = 844. / (frames - 1) as f32;
    let mut outline = String::new();
    for (i, v) in levels()[(start * 30.) as usize..][..frames]
        .iter()
        .enumerate()
    {
        outline.push_str(&format!(
            "{} {:.1} {:.1}",
            if i == 0 { "M" } else { "L" },
            left + i as f32 * dx,
            y as f32 - 68. * v
        ));
    }
    let width = 844. * elapsed / len;
    let head = left + width;
    let clip = format!("played-{y}");
    let replay = if start == PIANO[0] {
        PIANO[1]
    } else if start == SWEEPS[1] {
        SWEEPS[2]
    } else {
        start
    };
    let cursor = ((t - replay) * 30.).floor() as isize;
    let marker = if cursor >= 0 && cursor < (len * 30.) as isize {
        let v = levels()
            .get((start * 30.) as usize + cursor as usize)
            .copied()
            .unwrap_or(0.);
        svgr!(<circle cx={left+cursor as f32*dx} cy={y as f32-68.*v} r="9" fill={PAPER} stroke={color.to_owned()} stroke-width="4"/>)
    } else {
        Svgr::empty()
    };
    svgr!(<g>{label(68,y-14,35,PAPER,name)}
      <path d={format!("M330 {y}h844")} stroke="#566060" stroke-width="2"/>
      <defs><clipPath id={clip.clone()}><rect x="327" y={y-80} width={if width>0. {width+3.} else {0.}} height="90"/></clipPath></defs>
      <path d={outline.clone()} fill="none" stroke="#828C8C" stroke-width="4" stroke-linejoin="round"/>
      <g clip-path={format!("url(#{clip})")}>
        <path d={format!("{outline} L1174 {y} H330 Z")} fill={color.to_owned()} opacity=".32"/>
        <path d={outline} fill="none" stroke={color.to_owned()} stroke-width="6" stroke-linejoin="round"/>
      </g>{marker}
      {if (start..start+len).contains(&t){svgr!(<path d={format!("M{head} {}v92",y-78)} stroke={PAPER} stroke-width="2"/>)}else{Svgr::empty()}}</g>)
}
pub const SWEEP_DURATION: f32 = 17.;
pub const DURATION: f32 = 50.;
pub fn sweeps(offset: f32) -> Vec<AudioTrack<'static>> {
    let mut tracks = Vec::new();
    for (i, s) in SWEEPS.into_iter().enumerate() {
        let room = AudioTrack::new("sweep.wav", Second(offset + s)..Second(offset + s + 4.))
            .peak(900., 22., 1.15)
            .gain_db(-14.)
            .fade_in(0.06)
            .fade_out(0.12);
        tracks.push(if i == 0 {
            room
        } else {
            room.peak(900., -21., 1.15)
        });
    }
    tracks
}
pub fn piano(offset: f32) -> Vec<AudioTrack<'static>> {
    let mut tracks = Vec::new();
    let timeline = offset - SWEEP_DURATION;
    let piano = |s: f32, n: f32, offset: f32| {
        AudioTrack::new(
            "gymnopedie.mp3",
            Second(timeline + s)..Second(timeline + s + n),
        )
        .offset(offset)
        .fade_in(0.06)
        .fade_out(0.28)
    };
    tracks.push(piano(17., 4., 4.).gain_db(-1.));
    for (i, s) in PIANO.into_iter().enumerate() {
        let room = piano(s, PHRASE, 8.).peak(480., 9., 1.6).peak(900., 9., 3.);
        tracks.push(if i == 0 {
            room.peak(480., 23., 3.)
                .low_shelf(390., -30.)
                .high_shelf(650., -30.)
                .gain_db(-1.4)
        } else {
            room.peak(461., -7.4, 1.99)
                .peak(981., -9.4, 1.13)
                .gain_db(0.)
        });
    }
    tracks
}
// Selected bass attacks and the eight-note melody, timed against the source
// recording. Durations govern the visual cue, not the pianist's key releases.
const GUIDE: &[(f32, u8)] = &[
    (4.68, 43), (7.01, 38), (9.35, 43), (10.18, 78), (10.93, 81),
    (11.74, 38), (11.74, 79), (12.50, 78), (13.30, 73), (14.05, 43),
    (14.05, 71), (14.84, 73), (15.62, 74), (16.39, 38), (18.69, 43), (21.05, 38),
];
fn keyboard(source: f32) -> Svgr<'static> {
    let white = |n: u8| !matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    let mut keys = Vec::new();
    for naturals in [true, false] {
        let mut whites = 0;
        for pitch in 36..=83 {
            let natural = white(pitch);
            let edge = 66 + 41 * whites;
            if natural { whites += 1; }
            if natural != naturals { continue; }
            let x = if natural { edge } else { edge - 13 };
            let (w,h) = if natural { (40,90) } else { (26,55) };
            let played = GUIDE.iter().any(|&(on,n)| n == pitch && (0.0..0.55).contains(&(source-on)));
            let ahead = GUIDE.iter().any(|&(on,n)| n == pitch && (0.0..0.75).contains(&(on-source)));
            let fill = if played { MINT } else if natural { PAPER } else { "#283234" };
            keys.push(svgr!(<g><rect x={x} y="313" width={w} height={h} rx="3" fill={fill} stroke={INK} stroke-width="2"/>
                {if played || ahead {svgr!(<circle cx={x+w/2} cy={313+h-12} r="5" fill={if played {INK} else {"#85918F"}}/>)} else {Svgr::empty()}}</g>));
        }
    }
    svgr!(<g>{label(66,290,25,PAPER,"Pianist  /  follow the lit keys")}{keys}</g>)
}

pub fn picture(t: f32) -> Svgr<'static> {
    let sweep = t < 17.;
    let (tag, title, sub) = if t < 7. {
        (
            "ROOM CHECK   /   SIMULATED",
            "Listen for one loud spot.",
            "The pitch climbs. One note gets louder, then quieter.",
        )
    } else if t < 12. {
        (
            "ROOM CHECK   /   CORRECTION ON",
            "Same climb. Steadier volume.",
            "Listen where the first sweep jumped in volume.",
        )
    } else if sweep {
        (
            "ROOM CHECK   /   REPEAT",
            "Does the loud spot return?",
            "The pitch should keep rising smoothly at an even volume.",
        )
    } else if t < 21. {
        (
            "PIANO   /   GET YOUR EAR IN",
            "Picture playing these keys.",
            "A gray dot cues the next note. The key lights as it sounds.",
        )
    } else if t < PIANO[1] {
        (
            "TAKE A   /   EXAGGERATED ROOM",
            "Hear the hollow piano?",
            "Listen for the hollow ring that covers the other notes.",
        )
    } else {
        (
            "TAKE B   /   CORRECTED DEMO",
            "Same notes. Full piano.",
            "Same fingers, same timing. Can you follow the tune more easily?",
        )
    };
    let traces = if sweep {
        svgr!(<g><path d="M812 279V568" stroke="#65716F" stroke-dasharray="4 8" stroke-width="2"/>{label(827,281,24,PAPER,"Loud spot in the first sweep")}{trail(t,2.,4.,365,AMBER,"Room")}{trail(t,7.,4.,465,MINT,"Corrected")}{trail(t,12.,4.,565,MINT,"Check again")}</g>)
    } else if t < 21. {
        svgr!(<g>{keyboard(4. + t - 17.)}{trail(t,17.,4.,555,MINT,"Ring in sound")}</g>)
    } else {
        let take = if t < PIANO[1] { 0 } else { 1 };
        let start = PIANO[take];
        svgr!(<g>{keyboard(8. + t - start)}
          {label(66,462,25,PAPER,"Listener  /  how much of the hollow ring reaches your seat")}
          {trail(t,start,PHRASE,574,if take == 0 {AMBER} else {MINT},if take == 0 {"Boxy room"} else {"Corrected"})}</g>)
    };
    svgr!(<g>
            <rect width="1280" height="720" fill={INK}/><rect width="1280" height="231" fill={PAPER}/>
            {label(64,61,28,INK,tag)}{label(59,168,75,INK,title)}
            {traces}<path d="M66 610H1214" stroke="#586566" stroke-width="2"/>
            {label(65,664,35,PAPER,sub)}
            {if !sweep{label(66,707,19,MINT,"Gymnopédie No. 1 · Kevin MacLeod · CC BY 4.0 · excerpt and EQ edits")}else{Svgr::empty()}}
        </g>)
}
