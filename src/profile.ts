import { Schema } from "effect";
export const freq = (i: number) => 40 * 2 ** (i / 10);
export const demo = Array.from(
  { length: 81 },
  (_, i) =>
    6.8 * Math.exp(-((i - 12) ** 2) / 24) +
    4 * Math.exp(-((i - 29) ** 2) / 15) +
    1.8 * Math.sin(i * 0.68) +
    1.2 * Math.cos(i * 0.32) -
    0.035 * i,
);
export const targets = [
  {
    id: "flat",
    technical: "Flat response · 0 dB",
    name: "Even balance",
    use: "Choose this if you want bass, middle and high notes to have equal emphasis.",
    bass: 0,
    tilt: 0,
  },
  {
    id: "tilt",
    technical: "Downward tilt · 0.65 dB/octave",
    name: "A little more bass",
    use: "Choose this if you like bass notes to stand out a little more than bright sounds like cymbals.",
    bass: 0,
    tilt: 0.65,
  },
  {
    id: "house",
    technical: "Bass shelf + gentle tilt",
    name: "Fuller drums and bass",
    use: "Choose this if you like the thump of a kick drum and want the bass line to be easy to follow.",
    bass: 4,
    tilt: 0.3,
  },
  {
    id: "cinema",
    technical: "Bass shelf · +6 dB",
    name: "Deep bass for movies",
    use: "Choose this if you enjoy deep rumbles in movie scenes or low notes in electronic music.",
    bass: 6,
    tilt: 0,
  },
  { id: "bk", name: "Gentler high notes", technical: "Brüel & Kjær house curve", use: "Try this if bright strings or cymbals stand out too much. Bass gets a gentle lift relative to voices.", source: "https://housecurve.com/curves/B%26K.txt" },
  { id: "harman", name: "A warmer overall balance", technical: "Harman-inspired tilt · HouseCurve version", use: "Gives progressively more weight to lower notes. Try it if you want a bass line to stand out beneath a melody.", source: "https://housecurve.com/curves/Harman.txt" },
  { id: "rew", name: "Keep the deepest rumble", technical: "Room EQ Wizard · example subwoofer house curve", use: "Leaves more room for deep bass below 80 Hz while keeping the goal flat above it.", source: "https://www.roomeqwizard.com/help/help_en-GB/html/dialogs/housecurvehelp.html" },
] as const;
export type TargetId = (typeof targets)[number]["id"];
export const algorithms = [
  { id: "peaks", name: "Tame the loudest notes", technical: "Peak-based EQ", use: "Start here if one or two bass notes boom. It targets separate peaks, so a whole stretch of slightly loud notes may stay uneven." },
  { id: "fit", name: "Balance nearby notes", technical: "Greedy least-squares EQ", use: "Try this if several low notes sound heavy together. It checks how each cut affects its neighbors. An isolated peak may stay louder to keep the notes around it closer to your goal." },
] as const;
type Algorithm = (typeof algorithms)[number]["id"];
export const defaults = {
  target: "flat" as TargetId,
  algorithm: "peaks" as Algorithm,
  maxCut: 4,
  q: 1.4,
  maxHz: 500,
};
export function targetLevels(id: TargetId) {
  const shape = targets.find((t) => t.id === id)!;
  return Array.from({ length: 81 }, (_, i) => {
    const f = freq(i);
    if (shape.id === "rew") return Math.max(0, Math.min(6, 3 * Math.log2(80 / f)));
    if (shape.id === "harman") return -10 * Math.log(f / 1000) / Math.log(1000);
    if (shape.id === "bk") {
      const points = [[20,0],[31,0.5],[63,0.75],[125,0.4],[250,-0.25],[500,-1],[1000,-1.75],[2000,-2.5],[4000,-3.4],[8000,-4.45],[16000,-5.45],[20000,-5.8]];
      const hi = points.findIndex(([hz]) => hz >= f);
      const [a, low] = points[hi - 1], [b, high] = points[hi];
      return low + (high - low) * Math.log(f / a) / Math.log(b / a) + 1.75;
    }
    return shape.bass / (1 + (f / 110) ** 3) - shape.tilt * Math.log2(f / 1000);
  });
}
export const Profile = Schema.Struct({
  version: Schema.Literal(2),
  settings: Schema.Struct({
    target: Schema.String,
    algorithm: Schema.optional(Schema.Literal("peaks", "fit")),
    maxCut: Schema.Finite,
    q: Schema.Finite,
    maxHz: Schema.Finite,
  }),
  targetLevels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  decaySeconds: Schema.optional(Schema.NullOr(Schema.Finite)),
  measurementMethod: Schema.optional(Schema.Literal("sweep", "pink", "white")),
  checkedLevels: Schema.optional(Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81))),
  peakSweepCorrelation: Schema.NullOr(Schema.Finite),
  source: Schema.Literal("demo", "measurement"),
  frequenciesHz: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  levels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  filters: Schema.Array(
    Schema.Struct({
      frequency: Schema.Finite,
      gain: Schema.Finite,
      q: Schema.Finite,
    }),
  ),
});
export type Band = { frequency: number; gain: number; q: number };
export function optimize(
  levels: readonly number[],
  target: readonly number[],
  settings: typeof defaults,
): Band[] {
  const delta = levels.map((db, i) => db - target[i]);
  if (settings.algorithm === "fit") {
    const bands: Band[] = [];
    let residual = delta;
    const loss = (values: number[]) => values.reduce((sum, v) => sum + v * v, 0);
    while (bands.length < 3) {
      let best: Band | undefined;
      let next = residual;
      let bestLoss = loss(residual);
      for (let i = 0; i < residual.length && freq(i) <= settings.maxHz; i++) {
        const frequency = Math.round(freq(i));
        if (residual[i] <= 2 || bands.some(b => Math.abs(Math.log2(frequency / b.frequency)) < 0.65)) continue;
        for (let cut = 0.5; cut <= settings.maxCut; cut += 0.5) {
          const band = { frequency, gain: -cut, q: settings.q };
          const trial = predicted(residual, [band]);
          const score = loss(trial);
          if (score < bestLoss) {
            bestLoss = score;
            best = band;
            next = trial;
          }
        }
      }
      if (!best) break;
      bands.push(best);
      residual = next;
    }
    return bands.sort((a, b) => a.frequency - b.frequency);
  }
  const peaks = delta
    .map((db, i) => ({ db, i }))
    .filter(
      ({ db, i }) =>
        i > 0 &&
        freq(i) <= settings.maxHz &&
        db > 2 &&
        db >= delta[i - 1] &&
        db > delta[i + 1],
    )
    .sort((a, b) => b.db - a.db);
  const bands: Band[] = [];
  for (const { db, i } of peaks) {
    if (bands.every((b) => Math.abs(Math.log2(freq(i) / b.frequency)) > 0.65))
      bands.push({
        frequency: Math.round(freq(i)),
        gain: -Math.min(settings.maxCut, Math.round(db * 6) / 10),
        q: settings.q,
      });
    if (bands.length === 3) break;
  }
  return bands.sort((a, b) => a.frequency - b.frequency);
}

export function predicted(levels: readonly number[], bands: readonly Band[]) {
  return levels.map((db, i) =>
    bands.reduce((value, band) => {
      const ratio =
        Math.tan((Math.PI * freq(i)) / 48000) /
        Math.tan((Math.PI * band.frequency) / 48000);
      const base = (1 - ratio * ratio) ** 2;
      const width = (ratio / band.q) ** 2;
      const gain = 10 ** (band.gain / 20);
      return (
        value + 10 * Math.log10((base + width * gain) / (base + width / gain))
      );
    }, db),
  );
}
