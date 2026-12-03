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
    name: "Even balance",
    use: "Choose this if you want bass, middle and high notes to have equal emphasis.",
    bass: 0,
    tilt: 0,
  },
  {
    id: "tilt",
    name: "A little more bass",
    use: "Choose this if you like bass notes to stand out a little more than bright sounds like cymbals.",
    bass: 0,
    tilt: 0.65,
  },
  {
    id: "house",
    name: "Fuller drums and bass",
    use: "Choose this if you like the thump of a kick drum and want the bass line to be easy to follow.",
    bass: 4,
    tilt: 0.3,
  },
  {
    id: "cinema",
    name: "Deep bass for movies",
    use: "Choose this if you enjoy deep rumbles in movie scenes or low notes in electronic music.",
    bass: 6,
    tilt: 0,
  },
] as const;
export type TargetId = (typeof targets)[number]["id"];
export const defaults = {
  target: "flat" as TargetId,
  maxCut: 4,
  q: 1.4,
  maxHz: 500,
};
export function targetLevels(id: TargetId) {
  const shape = targets.find((t) => t.id === id)!;
  return Array.from({ length: 81 }, (_, i) => {
    const f = freq(i);
    return shape.bass / (1 + (f / 110) ** 3) - shape.tilt * Math.log2(f / 1000);
  });
}
export const Profile = Schema.Struct({
  version: Schema.Literal(2),
  settings: Schema.Struct({
    target: Schema.String,
    maxCut: Schema.Finite,
    q: Schema.Finite,
    maxHz: Schema.Finite,
  }),
  targetLevels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  decaySeconds: Schema.optional(Schema.NullOr(Schema.Finite)),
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
