// Fixed listening desk. The musical phrase and its time axis repeat with the A/B switch.
use fframes::{FFramesContext, Svgr, svgr};
use std::fmt::Write;
use std::sync::OnceLock;

const INK: &str = "#1D2524";
const ENAMEL: &str = "#E8E2CD";
const WHITE: &str = "#FFF6DB";
const SAGE: &str = "#8C9C8D";
const AMBER: &str = "#FFB568";
const GLASS: &str = "#15221E";
const PHOSPHOR: &str = "#CEF1AE";
const LEAD_IN: f32 = 6.;
const PASS_SECONDS: usize = 16;
const FRAMES_PER_SECOND: usize = 30;
const TRACK: &str = "danse-macabre.m4a";

fn text(x: i32, y: i32, size: i32, fill: &'static str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-weight="500" font-size={size} fill={fill}>{words}</text>)
}

struct Phrase {
    line: String,
    levels: Vec<f32>,
}
fn phrase(ctx: &FFramesContext<'_, '_>) -> &'static Phrase {
    static DATA: OnceLock<Phrase> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut levels = vec![0.; PASS_SECONDS * FRAMES_PER_SECOND];
        if let Some(recording) = ctx.get_audio(TRACK) {
            let first = (super::score::GUIDED_OFFSET * 30.).round() as usize;
            let block = recording.sample_rate() as usize / 30;
            for (i, power) in levels.iter_mut().enumerate() {
                let samples = recording.get_frame_data(block, first + i, 30);
                *power = (samples.iter().map(|s| s * s).sum::<f32>() / samples.len().max(1) as f32)
                    .sqrt();
            }
        }
        let max = levels.iter().copied().fold(0.001, f32::max);
        for level in &mut levels {
            *level = (*level / max).sqrt();
        }
        let mut line = String::new();
        for (i, &height) in levels.iter().enumerate() {
            let x = 190. + i as f32 * 968. / (levels.len() - 1) as f32;
            let h = 2. + height * 81.;
            let _ = write!(line, "M{x:.1} {:.1}v{:.1} ", 580. - h, 2. * h);
        }
        Phrase { line, levels }
    })
}

pub fn listen(t: f32, ctx: &FFramesContext<'_, '_>) -> Svgr<'static> {
    let pickup = t < LEAD_IN;
    let switch = LEAD_IN + PASS_SECONDS as f32;
    let correction = t >= switch;
    let phrase = phrase(ctx);
    let elapsed = if correction {
        t - switch
    } else {
        (t - LEAD_IN).max(0.)
    };
    let level = phrase.levels[((elapsed * 30.) as usize).min(phrase.levels.len() - 1)];
    let progress = (elapsed / PASS_SECONDS as f32).clamp(0., 1.);
    let cursor = 190. + 968. * progress;
    let slide = ((t - switch + 0.12) / 0.28).clamp(0., 1.);
    let glide = slide * slide * (3. - 2. * slide);
    let angle = -36. + 72. * glide;
    let ticks=(0..=16).map(|i|{
        let x=190.+968.*i as f32/16.;
        let big=i%4==0;
        svgr!(<path d={format!("M{x:.1} 712v{}",if big{15}else{6})} stroke={SAGE} stroke-width="2"/>)
    }).collect::<Vec<_>>();
    let dial_ticks=(0..=12).map(|i|{
        let a=-48.+i as f32*8.;
        svgr!(<g transform={format!("rotate({a} 1502 594)")}><path d={if i%3==0{"M1502 428v14"}else{"M1502 432v8"}} stroke={INK} stroke-width={if i%3==0{5}else{2}}/></g>)
    }).collect::<Vec<_>>();
    let range_marks=(0..5).map(|i|svgr!(<path d={format!("M{} 495v170",190+i*242)} stroke="#31433B" stroke-width="2"/>)).collect::<Vec<_>>();
    let grille = (0..14)
        .map(|i| svgr!(<rect x={1413+i*21} y="222" width="8" height="31" rx="4" fill="#777B6A"/>))
        .collect::<Vec<_>>();
    let (status, cue) = if pickup {
        (
            "Listen for the violin",
            "You’ll hear the same passage twice.",
        )
    } else if correction {
        ("B   Corrected", "Hear how the next notes separate.")
    } else {
        ("A   Original", "Listen for the nasal ring on the violin.")
    };
    let light = if correction { PHOSPHOR } else { AMBER };
    let screws=[(119,221),(1801,221),(119,829),(1801,829)].map(|(x,y)|svgr!(<g transform={format!("translate({x} {y})")}><circle r="9" fill="#939183"/><path d="M-5 3l10 -6" stroke={INK} stroke-width="2"/></g>));
    svgr!(<g>
      <rect width="1920" height="1080" fill="#353C37"/>
      <path d="M0 0h1920v105H0Z" fill={INK}/>
      {text(98,72,37,WHITE,"ROOMFORM    /    LISTENING DESK")}
      {text(1488,72,37,SAGE,"SIMULATED ROOM")}
      <rect x="83" y="185" width="1756" height="687" rx="25" fill="#151B18"/>
      <rect x="83" y="177" width="1756" height="677" rx="25" fill={ENAMEL}/>
      <path d="M109 181h1705" stroke="#FFFAE7" stroke-width="4"/>{Vec::from(screws)}{grille}
      {text(153,257,50,INK,"Danse Macabre")}
      {text(154,304,31,"#575E53","Violins   /   16-second passage")}
      <rect x="148" y="354" width="1057" height="433" rx="14" fill="#AEB09E"/>
      <rect x="151" y="359" width="1051" height="427" rx="11" fill={GLASS}/>
      {text(190,455,if pickup{70}else{91},WHITE,status)}
      {range_marks}<path d="M190 580H1158" stroke="#617768" stroke-width="2"/>
      <path d={phrase.line.as_str()} fill="none" stroke="#829686" stroke-width="1.5"/>
      <g opacity={if pickup{0.}else{1.}}><path d={format!("M{cursor} 484v202")} stroke={light} stroke-width="4"/>
      <circle cx={cursor} cy={580.} r={5.+level*3.} fill={light}/></g>
      <path d="M190 712H1158" stroke={SAGE} stroke-width="2"/>{ticks}
      {text(190,759,26,SAGE,"0:00")}{text(1103,759,26,SAGE,"0:16")}
      <path d="M1262 348v437" stroke="#AAA998" stroke-width="2"/>
      {text(1362,371,36,INK,"ROOM CORRECTION")}
      {dial_ticks}
      <g transform="translate(1502 597)">
        <circle cy="10" r="127" fill="#929282"/><circle r="128" fill={INK}/>
        <circle cy="-3" r="116" fill="#4B554C"/><circle cy="-3" r="99" fill="#38443B"/>
      </g>
      <g transform={format!("rotate({angle} 1502 594)")}>
        <path d="M1489 487q13 -9 26 0l11 132q-25 23 -48 1Z" fill="#232E28"/>
        <path d="M1493 485q10 -4 18 0l7 127q-14 14 -33 0Z" fill="#728274"/>
        <path d="M1502 492v35" stroke={WHITE} stroke-width="8" stroke-linecap="round"/>
      </g>
      <circle cx="1307" cy="748" r="8" fill={if correction{"#777B6A"}else{"#B35E1D"}}/>
      {text(1327,758,33,INK,"A   Original")}
      <circle cx="1529" cy="748" r="8" fill={if correction{"#44723B"}else{"#777B6A"}}/>
      {text(1548,758,33,INK,"B   Corrected")}
      {text(95,984,68,WHITE,cue)}
    </g>)
}
