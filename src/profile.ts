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
export const Profile = Schema.Struct({
  version: Schema.Literal(1),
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
export function optimize(levels: readonly number[]): Band[] {
  const peaks = levels
    .map((db, i) => ({ db, i }))
    .filter(
      ({ db, i }) =>
        i > 0 &&
        freq(i) <= 500 &&
        db > 2 &&
        db >= levels[i - 1] &&
        db > levels[i + 1],
    )
    .sort((a, b) => b.db - a.db);
  const bands: Band[] = [];
  for (const { db, i } of peaks) {
    if (bands.every((b) => Math.abs(Math.log2(freq(i) / b.frequency)) > 0.65))
      bands.push({
        frequency: Math.round(freq(i)),
        gain: -Math.min(4, Math.round(db * 6) / 10),
        q: 1.4,
      });
    if (bands.length === 3) break;
  }
  return bands.sort((a, b) => a.frequency - b.frequency);
}
