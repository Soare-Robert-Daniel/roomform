use fframes::{Svgr, svgr};

pub const BAR_PAIR: f32 = 5.52;
pub const END: f32 = 19.5;
const PAPER: &str = "#F3E6C7";
const INK: &str = "#201B26";

pub fn listen(t: f32) -> Svgr<'static> {
        let (headline, first, second, accent) = if t < BAR_PAIR {
            ("Each step", "marks a pluck", "on the strings.", "#F5BC70")
        } else if t < 2. * BAR_PAIR {
            ("TAKE A", "Room sound.", "Follow each pluck.", "#F5BC70")
        } else if t < 3. * BAR_PAIR {
            ("TAKE B", "Same footsteps.", "Hear each pluck?", "#ABC9AB")
        } else {
            ("TAKE B", "Correction on.", "The ring is softer.", "#ABC9AB")
        };
        // Restart the projected walk with the repeated musical phrase.
        let local = if t < BAR_PAIR { t } else if t < 2. * BAR_PAIR { t - BAR_PAIR } else { t - 2. * BAR_PAIR };
        // Accented string attacks measured in the opening and the repeated excerpt.
        let attacks = if t < BAR_PAIR {
            [0.085, 0.595, 1.430, 2.100, 2.775, 3.485, 4.190, 4.845]
        } else {
            [0.070, 0.780, 1.420, 2.090, 2.780, 3.585, 4.185, 4.835]
        };
        let prints = (0..8).map(|i| {
            let age = local - attacks[i];
            let alpha = if age < 0. { 0. } else { (age / 0.025).min(1.) * (1. - 0.6 * (age / 1.5).min(1.)) };
            let x = 660 + 70 * i as i32 + if i % 2 == 0 { 14 } else { -14 };
            let y = 538 - 52 * i as i32 + if i % 2 == 0 { 19 } else { -19 };
            let rotation = if i % 2 == 0 { 42 } else { 60 };
            svgr!(<g transform={format!("translate({x} {y}) rotate({rotation})")} opacity={alpha}>
                <path d="M-15 -7 C-26 -45 -13 -57 2 -56 C25 -55 24 -29 14 -6 Q0 2 -15 -7Z" fill={INK}/>
                <path d="M-13 2 Q0 7 12 2 L11 17 Q0 27 -12 17Z" fill={INK}/>
            </g>)
        }).collect::<Vec<_>>();
        svgr!(<g transform="scale(1.5)">
            <rect width="1280" height="720" fill={PAPER}/>
            <rect x="588" width="692" height="643" fill="#ABC9AB"/>
            <path d="M588 124H1280 M588 312H1280 M588 500H1280 M758 0V124 M1090 0V124 M895 124V312 M730 312V500 M1080 312V500 M895 500V643" fill="none" stroke="#90B39A" stroke-width="2"/>
            {prints}
            <g font-family="DM Sans" fill={INK}>
              <text x="54" y="78" font-size="29">"Roomform"</text>
              <path d="M55 108H531" stroke="#988979" stroke-width="2"/>
              <rect x="39" y="158" width="516" height="160" rx="9" fill={INK}/>
              <text x="64" y="273" font-size={if t < BAR_PAIR {90} else {117}} fill={accent}>{headline}</text>
              <text x="54" y="426" font-size="57">{first}</text>
              <text x="54" y="503" font-size="54">{second}</text>
            </g>
            <rect y="643" width="1280" height="77" fill={INK}/>
            <g fill={PAPER} font-family="DM Sans" font-size="21">
              <text x="55" y="691">"Sneaky Snitch   /   Kevin MacLeod"</text>
              <text x="730" y="691">"CC BY 4.0   ·   Excerpt, EQ and level edits"</text>
            </g>
        </g>)
}
