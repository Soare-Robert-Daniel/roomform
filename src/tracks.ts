import energy from "./track-energy.json";
import { freq } from "./profile";

export const tracks = [
  {
    genre: "Jazz & acoustic",
    file: "local-forecast.mp3",
    title: "Local Forecast",
    cue: "Listen to the low notes behind the piano. Can you hear where one note ends and the next begins?",
    isrc: "USUAN1300010",
  },
  {
    genre: "Jazz & acoustic",
    file: "carefree.mp3",
    title: "Carefree",
    cue: "Listen for the strummed strings and the short notes that sound like someone tapping blocks of wood.",
    isrc: "USUAN1400037",
  },
  {
    genre: "Classical",
    file: "canon-in-d.mp3",
    title: "Canon in D Major",
    isrc: "USUAN1100301",
    cue: "Follow the repeating low notes as more violins join in. Can you still pick them out?",
  },
  {
    genre: "Classical",
    file: "gymnopedie.mp3",
    title: "Gymnopédie No. 1",
    isrc: "USUAN1100787",
    cue: "Listen to a low piano note, then the softer notes above it. Notice how long each one hangs in the air.",
  },
  {
    genre: "Techno & electronic",
    file: "cut-trance.mp3",
    title: "Cut Trance",
    isrc: "USUAN1100273",
    cue: "Tap along with the low beat. Listen for the little gap between one thump and the next.",
  },
  {
    genre: "Techno & electronic",
    file: "egmont.mp3",
    title: "Variation on Egmont",
    isrc: "USUAN1100027",
    cue: "Follow the piano tune over the electronic beat. Can you hear both clearly at the same time?",
  },
  {
    genre: "Film score",
    file: "movement-proposition.mp3",
    title: "Movement Proposition",
    isrc: "USUAN1100778",
    cue: "Listen to the quick drum hits beneath the horns. Are they easy to count when the music gets busy?",
  },

  {
    genre: "Blues & funk",
    file: "whiskey-on-the-mississippi.m4a",
    title: "Whiskey on the Mississippi",
    isrc: "USUAN1100709",
    cue: "Follow the bouncing low notes as the guitar and organ take turns playing the tune.",
  },
  {
    genre: "Blues & funk",
    file: "funkorama.m4a",
    title: "Funkorama",
    isrc: "USUAN1100474",
    cue: "Tap along with the bass. Can you hear the drum hit separately from the low note?",
  },
  {
    genre: "Blues & funk",
    file: "cantina-blues.m4a",
    title: "Cantina Blues",
    isrc: "USUAN1100407",
    cue: "Listen to the plucked strings, then switch A/B and see how easily they stand out over the bass.",
  },
  {
    genre: "Rock",
    file: "rock-on-chicago.m4a",
    title: "Rock on Chicago",
    isrc: "USUAN1100093",
    cue: "Listen to how the guitar sits above the steady beat. Can you follow both?",
  },
  {
    genre: "Reggae & dub",
    file: "sunday-dub.m4a",
    title: "Sunday Dub",
    isrc: "USUAN1700031",
    cue: "Follow the low bass line beneath the short guitar chords.",
  },
  {
    genre: "Jazz & acoustic",
    file: "bossa-antigua.m4a",
    title: "Bossa Antigua",
    isrc: "USUAN1700069",
    cue: "Listen for the soft guitar strokes between the drum beats.",
  },
  {
    genre: "Techno & electronic",
    file: "edm-detection-mode.m4a",
    title: "EDM Detection Mode",
    isrc: "USUAN1500026",
    cue: "Listen for the space between the low thumps as the beat repeats.",
  },
  {
    genre: "Techno & electronic",
    file: "future-cha-cha.m4a",
    title: "Future Cha Cha",
    isrc: "USUAN1100374",
    cue: "Try following the drum beat while the brighter sounds play over it.",
  },
  {
    genre: "R&B & beats",
    file: "cipher.m4a",
    title: "Cipher",
    isrc: "USUAN1100844",
    cue: "Hum the repeating tune. Notice whether the low beat makes any of its notes hard to hear.",
  },
  {
    genre: "Classical",
    file: "danse-macabre.m4a",
    title: "Danse Macabre",
    isrc: "USUAN1100546",
    cue: "Follow one instrument as the orchestra grows louder around it.",
  },
  {
    genre: "Folk",
    file: "fiddles-mcginty.m4a",
    title: "Fiddles McGinty",
    isrc: "USUAN1400051",
    cue: "Follow the high tune over the quick taps and strums underneath.",
  },
  {
    genre: "Folk",
    file: "the-britons.m4a",
    title: "The Britons",
    isrc: "USUAN2600004",
    cue: "Listen for the sound of fingers plucking strings underneath the flute.",
  },
  {
    genre: "Ambient",
    file: "pamgaea.m4a",
    title: "Pamgaea",
    isrc: "USUAN1300036",
    cue: "Pick out the short bright sounds against the soft sound that hangs behind them.",
  },
  {
    genre: "Ambient",
    file: "decisions.m4a",
    title: "Decisions",
    isrc: "USUAN1100756",
    cue: "Listen for the long choir sounds behind the little taps. Which ones stand out at your seat?",
  },
];

export function listeningPicks(change: readonly number[]) {
  if (!change.some(v => Math.abs(v) > 0.01)) return [];
  const spectra: Record<string, number[]> = energy;
  return tracks.map(track => {
    const impact = spectra[track.file].map((share, i) => share * Math.abs(1 - 10 ** (change[i] / 10)));
    const strongest = impact.indexOf(Math.max(...impact));
    return { track, hz: Math.round(freq(strongest)), score: impact.reduce((a, b) => a + b, 0) };
  }).sort((a, b) => b.score - a.score).slice(0, 3);
}
