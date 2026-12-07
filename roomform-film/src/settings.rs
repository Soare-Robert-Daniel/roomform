use fframes::{AudioMap, Svgr, svgr};


// Four bars at the recording’s 87 BPM. Both styles replay this phrase.
pub const TAKE: f32 = 16. * 60. / 87.;
pub const SOURCE: f32 = 2. * TAKE;

type Bell = (f32, f32, f32); // frequency, gain, Q
const ROOM: &[Bell] = &[(480., 9., 1.6), (900., 9., 3.)];

// Output from src/profile.ts::optimize on ROOM sampled at fineFs,
// Even balance, default limits except for the selected algorithm and maxHz.
const FITS: [&[Bell]; 2] = [
    &[(486., -1., 3.84), (892., -1.5, 5.76)],
    &[(461., -7.4, 1.99), (981., -9.4, 1.13)],
];
const INK: &str = "#191424";
const PAPER: &str = "#fff0ce";
const GREEN: &str = "#d8ff43";

pub fn audio() -> AudioMap<'static> {
    let tracks = FITS
        .iter()
        .enumerate()
        .map(|(i, cuts)| {
            let start = i as f32 * TAKE;
            let mut track = super::score::cue(start..start + TAKE, SOURCE, [-3.5, -1.0][i])
                .fade_in(0.06)
                .fade_out(0.06);
            for &(hz, gain, q) in ROOM.iter().chain(cuts.iter()) {
                track = track.peak(hz, gain, q);
            }
            track
        })
        .collect::<Vec<_>>();
    AudioMap::from(tracks)
}


fn line(x: i32, y: i32, size: i32, color: &str, words: &'static str) -> Svgr<'static> {
    svgr!(<text x={x} y={y} font-family="DM Sans" font-size={size} fill={color.to_string()}>{words}</text>)
}

// Two printed record sleeves share one turntable. The replay starts on the same groove.
fn sleeve(second: bool, t: f32) -> Svgr<'static> {
    let (stock, sticker, name, key, cue, sub) = if second {
        ("#B9D2BC", "#F5BE81", "Auto match", "1", "Hear the softer knock?", "It pulls the loud notes closer to the target.")
    } else {
        ("#F2C489", "#BAA9CF", "Light touch", "3", "Listen for the low knock.", "It turns two loud notes down a little.")
    };
    let rings = (0..15).map(|i| svgr!(<circle cx="1520" cy="485" r={120+i*15}
        fill="none" stroke="#525651" stroke-width={if i%3==0{3}else{1}}/>)).collect::<Vec<_>>();
    svgr!(<g><rect width="1920" height="1080" fill={stock}/>
        <circle cx="1520" cy="485" r="362" fill="#232726"/>{rings}
        <g transform={format!("rotate({} 1520 485)",t*65.)}>
          <circle cx="1520" cy="485" r="112" fill={sticker}/>
          <path d="M1454 440q53 -72 120 -5" fill="none" stroke={INK} stroke-width="9"/>
          <circle cx="1520" cy="485" r="11" fill={INK}/>
        </g>
        <path d="M0 0H1200V296Q1060 485 1200 674V1080H0Z" fill={PAPER} stroke={INK} stroke-width="7"/>
        {line(90,118,46,INK,"CORRECTION STYLE")}
        {line(82,350,145,INK,name)}
        <rect x="91" y="426" width="72" height="72" rx="8" fill={INK}/>
        {line(115,479,47,PAPER,key)}{line(188,477,47,INK,"on your keyboard")}
        {line(88,685,65,INK,cue)}{line(92,780,42,INK,sub)}
        <rect y="930" width="1920" height="150" fill={INK}/>
        {line(93,1025,47,PAPER,if second {"Same four bars  /  second listen"} else {"Sneaky Snitch  /  first listen"})}
    </g>)
}

pub fn bench(t: f32) -> Svgr<'static> {
    let progress = ((t - TAKE + 0.45) / 0.9).clamp(0., 1.);
    let slide = progress * progress * (3. - 2. * progress);
    svgr!(<g>{sleeve(false,t)}<g transform={format!("translate({} 0)",1920.*(1.-slide))}>{sleeve(true,t-TAKE)}</g></g>)
}

pub const EXPLAIN: f32 = 12.;
pub fn purpose(t: f32) -> Svgr<'static> {
    let taste = ((t - 5.7) / 0.65).clamp(0., 1.);
    let lift = taste*taste*(3.-2.*taste);
    let curve = format!("M155 {} H445 C630 {} 635 760 930 760 H1755",760.-105.*lift,760.-105.*lift);
    svgr!(<g><rect width="1920" height="1080" fill={PAPER}/>
      {line(100,114,48,INK,"ONE EQUALIZER / TWO USES")}
      {line(92,305,114,INK,if t<6. {"Room correction"}else{"Personal EQ"})}
      {line(100,417,60,INK,if t<6. {"Measure the room. Aim for a target."}else{"Want more bass? Add it to taste."})}
      <rect x="95" y="518" width="1730" height="366" rx="16" fill={INK}/>
      {line(150,596,39,PAPER,if t<6. {"Example target: even balance"}else{"Same correction, with a bass lift"})}
      <path d="M155 760H1755" fill="none" stroke={PAPER} stroke-width="4" stroke-dasharray="14 12"/>
      <path d={curve} fill="none" stroke={GREEN} stroke-width="10"/>
      {line(155,843,39,PAPER,"Low notes")}{line(1510,843,39,PAPER,"High notes")}
      {line(99,989,51,INK,if t<6. {"Roomform finds the EQ settings for that job."}else{"Entering the Roomform filters once applies the correction."})}
    </g>)
}
