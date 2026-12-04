import { Schema } from "effect";
export const freq = (i: number) => 40 * 2 ** (i / 10);
/** Detail grid: 1/48 octave from 40 Hz to 10.24 kHz (matches the Rust analysis). */
export const DETAIL = 385;
export const fineFreq = (i: number) => 40 * 2 ** (i / 48);
export const fineFs = Array.from({ length: DETAIL }, (_, i) => fineFreq(i));
/** Sample a detail curve on the 81-point display grid (every 4.8 detail points). */
export const toDisplay = (fine: readonly number[]) =>
  Array.from({ length: 81 }, (_, i) => {
    const x = i * 4.8, j = Math.min(DETAIL - 2, Math.floor(x));
    return fine[j] + (fine[j + 1] - fine[j]) * (x - j);
  });
// Example room: narrow bass modes (Q 4-9), one cancellation null, gentle ripple above.
const demoModes: Band[] = [
  { frequency: 46, gain: 5, q: 5 },
  { frequency: 92, gain: 9, q: 7 },
  { frequency: 131, gain: -9, q: 9 },
  { frequency: 178, gain: 5, q: 6 },
  { frequency: 320, gain: 5.5, q: 4 },
  { frequency: 560, gain: -3, q: 3 },
];
export const demoDetail = fineFs.map((f) => {
  const ripple = 1.1 * Math.sin(Math.log2(f / 40) * 6.3) * Math.min(1, f / 600);
  const tilt = f > 1000 ? -0.3 * Math.log2(f / 1000) : 0;
  return demoModes.reduce((sum, m) => sum + bandResponse(f, m), 0) + ripple + tilt;
});
export const demo = toDisplay(demoDetail);
export const targets = [
  {
    id: "flat",
    technical: "Flat response · 0 dB",
    name: "Even balance",
    genres: "Jazz · Classical · Acoustic · Podcasts",
    use: "Choose this if you want bass, middle and high notes to have equal emphasis.",
    bass: 0,
    tilt: 0,
  },
  {
    id: "tilt",
    technical: "Downward tilt · 0.65 dB/octave",
    name: "A little more bass",
    genres: "Pop · Rock · Indie · Singer-songwriter",
    use: "Choose this if you like bass notes to stand out a little more than bright sounds like cymbals.",
    bass: 0,
    tilt: 0.65,
  },
  {
    id: "house",
    technical: "Bass shelf + gentle tilt",
    name: "Fuller drums and bass",
    genres: "Hip-hop · R&B · Funk · Disco",
    use: "Choose this if you like the thump of a kick drum and want the bass line to be easy to follow.",
    bass: 4,
    tilt: 0.3,
  },
  {
    id: "cinema",
    technical: "Bass shelf · +6 dB",
    name: "Deep bass for movies",
    genres: "Movies · EDM · Trap · Dubstep",
    use: "Choose this if you enjoy deep rumbles in movie scenes or low notes in electronic music.",
    bass: 6,
    tilt: 0,
  },
  { id: "bk", name: "Gentler high notes", genres: "Orchestral · Opera · Bright old recordings", technical: "Brüel & Kjær house curve", use: "Try this if bright strings or cymbals stand out too much. Bass gets a gentle lift relative to voices.", source: "https://housecurve.com/curves/B%26K.txt" },
  { id: "harman", name: "A warmer overall balance", genres: "Soul · Pop · Easy listening", technical: "Harman-inspired tilt · HouseCurve version", use: "Gives progressively more weight to lower notes. Try it if you want a bass line to stand out beneath a melody.", source: "https://housecurve.com/curves/Harman.txt" },
  { id: "rew", name: "Keep the deepest rumble", genres: "Reggae · Dub · House · Organ music", technical: "Room EQ Wizard · example subwoofer house curve", use: "Leaves more room for deep bass below 80 Hz while keeping the goal flat above it.", source: "https://www.roomeqwizard.com/help/help_en-GB/html/dialogs/housecurvehelp.html" },
] as const;
export type TargetId = (typeof targets)[number]["id"];
export const algorithms = [
  { id: "auto", name: "Auto match", technical: "REW / AutoEq-style · joint f, gain, Q fit · up to 10 bands", use: "Places a filter on the biggest bump, then re-tunes every filter together until the curve sits within your flatness goal. Narrow filters for bass modes, wider ones higher up." },
  { id: "peaks", name: "Tame the loudest notes", technical: "Peak-based EQ", use: "Start here if one or two bass notes boom. It targets separate peaks, so a whole stretch of slightly loud notes may stay uneven." },
  { id: "gentle", name: "Light touch", technical: "Local peak prominence · up to 2 partial cuts", use: "Softens up to two notes that stand out from their neighbors. It leaves broad changes in tone and quiet dips alone." },
  { id: "smooth", name: "Ignore tiny spikes", technical: "1/3-octave smoothed peaks", use: "Averages each note with its neighbours before choosing cuts, so narrow spikes that change with every step you take are left alone." },
  { id: "fit", name: "Balance nearby notes", technical: "Greedy least-squares EQ", use: "Try this if several low notes sound heavy together. It checks how each cut affects its neighbors. An isolated peak may stay louder to keep the notes around it closer to your goal." },
  { id: "precise", name: "Closest match", technical: "Greedy least-squares · per-cut Q · 5 cuts", use: "Tries every width for every cut and keeps the best, up to five cuts. Ignores the Width setting." },
] as const;
type Algorithm = (typeof algorithms)[number]["id"];
export const defaults = {
  target: "flat" as TargetId,
  algorithm: "auto" as Algorithm,
  maxCut: 10,
  /** 0 = Auto: each filter's width follows the width of the bump it fixes. */
  q: 0,
  maxHz: 500,
  /** Auto match stops once every point is within ± this many dB of the target. */
  flatness: 1.5,
  /** 0 = cuts only (WiiM "non-boost mode"). Boosts go only on wide dips. */
  maxBoost: 0,
  maxBands: 10,
};
export type Settings = typeof defaults;
export function targetLevels(id: TargetId) {
  return Array.from({ length: 81 }, (_, i) => targetAt(id, freq(i)));
}
export function targetAt(id: TargetId, f: number) {
  const shape = targets.find((t) => t.id === id)!;
  {
    if (shape.id === "rew") return Math.max(0, Math.min(6, 3 * Math.log2(80 / f)));
    if (shape.id === "harman") return -10 * Math.log(f / 1000) / Math.log(1000);
    if (shape.id === "bk") {
      const points = [[20,0],[31,0.5],[63,0.75],[125,0.4],[250,-0.25],[500,-1],[1000,-1.75],[2000,-2.5],[4000,-3.4],[8000,-4.45],[16000,-5.45],[20000,-5.8]];
      const hi = points.findIndex(([hz]) => hz >= f);
      const [a, low] = points[hi - 1], [b, high] = points[hi];
      return low + (high - low) * Math.log(f / a) / Math.log(b / a) + 1.75;
    }
    return shape.bass / (1 + (f / 110) ** 3) - shape.tilt * Math.log2(f / 1000);
  }
}
export const Profile = Schema.Struct({
  version: Schema.Literal(2),
  settings: Schema.Struct({
    target: Schema.String,
    algorithm: Schema.optional(Schema.Literal("auto", "peaks", "gentle", "smooth", "fit", "precise")),
    maxCut: Schema.Finite,
    q: Schema.Finite,
    maxHz: Schema.Finite,
    flatness: Schema.optional(Schema.Finite),
    maxBoost: Schema.optional(Schema.Finite),
    maxBands: Schema.optional(Schema.Finite),
  }),
  targetLevels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  decaySeconds: Schema.optional(Schema.NullOr(Schema.Finite)),
  measurementMethod: Schema.optional(Schema.Literal("sweep", "pink", "white")),
  checkedLevels: Schema.optional(Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81))),
  peakSweepCorrelation: Schema.NullOr(Schema.Finite),
  source: Schema.Literal("demo", "measurement"),
  frequenciesHz: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  levels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  /** 1/48-octave response, 40 Hz to 10.24 kHz, REW-style variable smoothing. */
  detailLevels: Schema.optional(Schema.Array(Schema.Finite).pipe(Schema.itemsCount(385))),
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
  settings: Settings,
  detail?: readonly number[] | null,
): Band[] {
  // Work on the 1/48-octave detail curve when there is one: narrow modes keep their real height.
  const fs = detail ? fineFs : levels.map((_, i) => freq(i));
  const delta = detail
    ? detail.map((db, i) => db - targetAt(settings.target, fs[i]))
    : levels.map((db, i) => db - target[i]);
  const ppo = detail ? 48 : 10;
  const byFrequency = (bands: Band[]) => bands.sort((a, b) => a.frequency - b.frequency);
  switch (settings.algorithm) {
    case "auto":
      return byFrequency(autoMatch(delta, fs, settings));
    case "fit":
      return byFrequency(fit(delta, fs, settings, settings.q ? [settings.q] : [0.7, 1, 1.4, 2, 3, 4, 6, 8, 10], 3));
    case "precise":
      return byFrequency(fit(delta, fs, settings, [0.7, 1, 1.4, 2, 3, 4, 6, 8, 10], 5));
    case "gentle":
      return byFrequency(lightTouch(delta, fs, settings, ppo));
    case "smooth": {
      // Average each point over 1/3 octave before choosing peaks.
      const half = Math.round(ppo / 6);
      const smooth = delta.map((_, i) => {
        const part = delta.slice(Math.max(0, i - half), i + half + 1);
        return part.reduce((a, b) => a + b, 0) / part.length;
      });
      return byFrequency(peaks(smooth, fs, settings, 0.6, 3));
    }
    default:
      return byFrequency(peaks(delta, fs, settings, 0.6, 3));
  }
}
/** REW's limit: Q up to 10 below 200 Hz, easing to 3 at 10 kHz. Narrow filters only where room modes live. */
export const maxQ = (f: number) => (f <= 200 ? 10 : 10 * 0.3 ** (Math.log(f / 200) / Math.log(50)));
const clampNum = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const octaves = (a: number, b: number) => Math.abs(Math.log2(a / b));
/** Q from the bump's width at half its height (f0 / bandwidth), within REW's limits. */
function widthQ(r: readonly number[], fs: readonly number[], k: number, baseline = 0) {
  const halfHeight = (r[k] + baseline) / 2;
  let lo = k, hi = k;
  while (lo > 0 && r[lo - 1] > halfHeight) lo--;
  while (hi < r.length - 1 && r[hi + 1] > halfHeight) hi++;
  const width = Math.max(fs[hi] - fs[lo], fs[k] * (2 ** (1 / 48) - 1));
  return Math.round(clampNum(fs[k] / width, 0.7, maxQ(fs[k])) * 100) / 100;
}

// Compare each peak with both shoulders (1/4 to 1/2 octave away). A median
// keeps a single deep null beside a peak from exaggerating its prominence.
function lightTouch(delta: readonly number[], fs: readonly number[], settings: Settings, ppo: number): Band[] {
  const inner = Math.ceil(ppo / 4), outer = Math.floor(ppo / 2);
  const median = (values: number[]) => {
    values.sort((a, b) => a - b);
    const mid = Math.floor(values.length / 2);
    return (values[mid] + values[Math.floor((values.length - 1) / 2)]) / 2;
  };
  const candidates = [];
  for (let i = inner; i + inner < delta.length && fs[i] <= settings.maxHz; i++) {
    if (delta[i] <= delta[i - 1] || delta[i] < delta[i + 1]) continue;
    const left = median(delta.slice(Math.max(0, i - outer), i - inner + 1));
    const right = median(delta.slice(i + inner, i + outer + 1));
    const baseline = Math.max(0, left, right);
    const height = delta[i] - baseline;
    if (height > Math.max(2, settings.flatness)) candidates.push({ i, height, baseline });
  }
  candidates.sort((a, b) => b.height - a.height);
  const bands: Band[] = [];
  for (const { i, height, baseline } of candidates) {
    if (bands.length >= Math.min(2, settings.maxBands) || settings.maxCut <= 0) break;
    const frequency = Math.round(fs[i]);
    if (bands.some((band) => octaves(frequency, band.frequency) <= 0.65)) continue;
    bands.push({
      frequency,
      gain: -Math.min(settings.maxCut, Math.round(height * 0.35 * 10) / 10),
      q: settings.q || widthQ(delta, fs, i, baseline),
    });
  }
  return bands;
}

// Cuts on the tallest separate peaks; depth is a share of each peak's height.
function peaks(delta: readonly number[], fs: readonly number[], settings: Settings, depth: number, count: number) {
  const found = delta
    .map((db, i) => ({ db, i }))
    .filter(({ db, i }) => i > 0 && fs[i] <= settings.maxHz && db > 2 && db >= delta[i - 1] && db > delta[i + 1])
    .sort((a, b) => b.db - a.db);
  const bands: Band[] = [];
  for (const { db, i } of found) {
    if (bands.every((b) => octaves(fs[i], b.frequency) > 0.65))
      bands.push({
        frequency: Math.round(fs[i]),
        gain: -Math.min(settings.maxCut, Math.round(db * depth * 10) / 10),
        q: settings.q || widthQ(delta, fs, i),
      });
    if (bands.length === count) break;
  }
  return bands;
}
// Greedy least squares: each round adds the one cut (frequency, depth, Q) that lowers the error most.
// Candidates are local maxima only, which keeps it fast on the 385-point grid.
function fit(delta: readonly number[], fs: readonly number[], settings: Settings, qs: readonly number[], count: number) {
  const bands: Band[] = [];
  let residual = [...delta];
  const inRange = fs.map((f) => f <= settings.maxHz * 1.2);
  const loss = (values: number[]) => values.reduce((sum, v, i) => sum + (inRange[i] ? v * v : 0), 0);
  const apply = (values: number[], band: Band) => values.map((v, i) => v + bandResponse(fs[i], band));
  while (bands.length < count) {
    let best: Band | undefined;
    let next = residual;
    let bestLoss = loss(residual);
    for (let i = 1; i < residual.length - 1 && fs[i] <= settings.maxHz; i++) {
      const frequency = Math.round(fs[i]);
      if (residual[i] <= 2 || residual[i] < residual[i - 1] || residual[i] < residual[i + 1]) continue;
      if (bands.some((b) => octaves(frequency, b.frequency) < 0.3)) continue;
      for (const q of qs) {
        if (q > maxQ(frequency)) continue;
        for (let cut = 0.5; cut <= settings.maxCut; cut += 0.5) {
          const band = { frequency, gain: -cut, q };
          const trial = apply(residual, band);
          const score = loss(trial);
          if (score < bestLoss) {
            bestLoss = score;
            best = band;
            next = trial;
          }
        }
      }
    }
    if (!best) break;
    bands.push(best);
    residual = next;
  }
  return bands;
}
/**
 * Auto match, after REW's "match response to target" and AutoEq's PEQ optimizer:
 * 1. Put a filter on the worst in-range deviation; guess Q from the width at half height.
 * 2. Re-tune frequency (±10%), gain and Q of every filter together (coordinate descent).
 * 3. Repeat until within ±flatness dB or out of bands.
 * Peaks weigh 3x more than dips: dips are often cancellations that EQ cannot fill.
 */
function autoMatch(delta: readonly number[], fs: readonly number[], settings: Settings): Band[] {
  const n = fs.length;
  // Narrow nulls (≥ 4 dB below their 1/3-octave surroundings) are cancellations no EQ can fill.
  // Like REW, ignore them entirely so no filter is drawn towards them.
  const third = Math.max(1, Math.round(n / Math.log2(fs[n - 1] / fs[0]) / 6));
  const local = delta.map((_, i) => {
    const part = delta.slice(Math.max(0, i - third), i + third + 1);
    return part.reduce((a, b) => a + b, 0) / part.length;
  });
  // A null's shoulders count too: grow each one while the curve stays below its surroundings.
  const unfixable = delta.map((d, i) => d - local[i] < -4);
  for (let i = 0; i < n; i++)
    if (unfixable[i])
      for (const step of [-1, 1])
        for (let j = i + step; j >= 0 && j < n && !unfixable[j] && delta[j] - local[j] < -1; j += step) unfixable[j] = true;
  const inRange = fs.map((f, i) => f >= 40 && f <= settings.maxHz && !unfixable[i]);
  const nearNull = (f: number) => fs.some((g, i) => unfixable[i] && octaves(f, g) < 1 / 6);
  const weight = (r: number) => (r > 0 ? 1 : 0.33);
  type Slot = { band: Band; origin: number; curve: Float64Array };
  const slots: Slot[] = [];
  const total = new Float64Array(n);
  const curveOf = (band: Band) => Float64Array.from(fs, (f) => bandResponse(f, band));
  const lossWith = (skip: Slot | null, curve: Float64Array | null) => {
    let sum = 0;
    for (let i = 0; i < n; i++) {
      if (!inRange[i]) continue;
      let r = delta[i] + total[i];
      if (skip) r += (curve ? curve[i] : 0) - skip.curve[i];
      sum += weight(r) * r * r;
    }
    return sum;
  };
  const legal = (band: Band, origin: number): Band => {
    const boost = band.gain > 0;
    const frequency = clampNum(band.frequency, Math.max(40, origin / 1.1), Math.min(settings.maxHz, origin * 1.1));
    return {
      frequency,
      // No boost near a null: it would only burn amplifier power into a cancellation.
      gain: clampNum(band.gain, -settings.maxCut, nearNull(frequency) ? 0 : settings.maxBoost),
      // Boosts stay broad (Q ≤ 2) so they never ring like an artificial resonance.
      q: clampNum(band.q, 0.5, boost ? Math.min(2, maxQ(frequency)) : maxQ(frequency)),
    };
  };
  const refine = () => {
    let steps = { f: 0.04, g: 0.5, q: 0.2 };
    for (let round = 0; round < 40 && steps.g > 0.05; round++) {
      let improved = false;
      for (const slot of slots) {
        for (const key of ["f", "g", "q"] as const) {
          for (const dir of [1, -1]) {
            const b = slot.band;
            const trial = legal(
              {
                frequency: key === "f" ? b.frequency * 2 ** (dir * steps.f) : b.frequency,
                gain: key === "g" ? b.gain + dir * steps.g : b.gain,
                q: key === "q" ? b.q * 2 ** (dir * steps.q) : b.q,
              },
              slot.origin,
            );
            const curve = curveOf(trial);
            if (lossWith(slot, curve) < lossWith(null, null) - 1e-9) {
              for (let i = 0; i < n; i++) total[i] += curve[i] - slot.curve[i];
              slot.band = trial;
              slot.curve = curve;
              improved = true;
            }
          }
        }
      }
      if (!improved) steps = { f: steps.f / 2, g: steps.g / 2, q: steps.q / 2 };
    }
  };
  const residual = () => delta.map((d, i) => d + total[i]);
  while (slots.length < settings.maxBands) {
    const r = residual();
    // Worst peak first; a dip only if boosts are allowed and the dip is wide (≥ 1/3 octave).
    // One filter per bump: never stack a second filter on top of an existing one.
    const free = fs.map((f, i) => inRange[i] && slots.every((sl) => octaves(f, sl.band.frequency) > 1 / 6));
    let k = -1;
    for (let i = 0; i < n; i++) if (free[i] && (k < 0 || r[i] > r[k])) k = i;
    let sign = 1;
    let shape = r;
    if (k < 0 || r[k] <= settings.flatness) {
      if (settings.maxBoost <= 0) break;
      // Dips: look at a 1/3-octave average so narrow cancellation nulls vanish and only wide dips remain.
      shape = r.map((_, i) => {
        const part = r.slice(Math.max(0, i - third), i + third + 1).filter((_, j) => inRange[Math.max(0, i - third) + j]);
        return part.length ? part.reduce((a, b) => a + b, 0) / part.length : 0;
      });
      k = -1;
      for (let i = 0; i < n; i++)
        if (free[i] && fs[i] <= 300 && !nearNull(fs[i]) && shape[i] < -settings.flatness && (k < 0 || shape[i] < shape[k])) k = i;
      if (k < 0) break;
      sign = -1;
    }
    const height = sign * shape[k];
    let lo = k, hi = k;
    while (lo > 0 && sign * shape[lo - 1] > height / 2) lo--;
    while (hi < n - 1 && sign * shape[hi + 1] > height / 2) hi++;
    if (sign < 0 && octaves(fs[hi], fs[lo]) < 1 / 3) break;
    const width = Math.max(fs[hi] - fs[lo], fs[k] * (2 ** (1 / 48) - 1));
    const origin = fs[k];
    const band = legal({ frequency: origin, gain: -sign * height, q: origin / width }, origin);
    const before = lossWith(null, null);
    const slot = { band, origin, curve: curveOf(band) };
    slots.push(slot);
    for (let i = 0; i < n; i++) total[i] += slot.curve[i];
    refine();
    // Stop if the new filter barely helps (< 0.5%): more bands would only chase noise.
    if (lossWith(null, null) > before * 0.995) {
      slots.pop();
      for (let i = 0; i < n; i++) total[i] -= slot.curve[i];
      break;
    }
  }
  return slots
    .map(({ band }) => ({
      frequency: Math.round(band.frequency),
      gain: Math.round(band.gain * 10) / 10,
      q: Math.round(band.q * 100) / 100,
    }))
    .filter((b) => Math.abs(b.gain) >= 0.3);
}

export function bandResponse(f: number, band: Band) {
  const ratio =
    Math.tan((Math.PI * f) / 48000) /
    Math.tan((Math.PI * band.frequency) / 48000);
  const base = (1 - ratio * ratio) ** 2;
  const width = (ratio / band.q) ** 2;
  const gain = 10 ** (band.gain / 20);
  return 10 * Math.log10((base + width * gain) / (base + width / gain));
}

export function predicted(levels: readonly number[], bands: readonly Band[]) {
  return levels.map((db, i) =>
    bands.reduce((value, band) => value + bandResponse(freq(i), band), db),
  );
}

// Graphic EQ sliders that best match a parametric correction: least squares on
// the 1/48-octave grid, one slider at a time (Gauss-Seidel; peaking curves are
// close to linear in dB gain). A narrow cut the sliders cannot shape is spread
// over its neighbours instead of being missed at the slider centres.
export function fitGraphic(bands: readonly Band[], hzs: readonly number[], q: number, limit = 6) {
  const want = fineFs.map((f) => bands.reduce((s, b) => s + bandResponse(f, b), 0));
  const basis = hzs.map((hz) => fineFs.map((f) => bandResponse(f, { frequency: hz, gain: 1, q })));
  const norm = basis.map((b) => b.reduce((s, v) => s + v * v, 0));
  const gains = hzs.map(() => 0);
  const have = fineFs.map(() => 0);
  for (let round = 0; round < 30; round++)
    basis.forEach((b, k) => {
      const step = b.reduce((s, v, i) => s + v * (want[i] - have[i]), 0) / norm[k];
      const next = Math.max(-limit, Math.min(limit, gains[k] + step));
      b.forEach((v, i) => (have[i] += v * (next - gains[k])));
      gains[k] = next;
    });
  return gains.map((g) => Math.round(g * 2) / 2 || 0);
}

type SweepResult = { levels: number[]; detail: number[] | null; correlation: number | null; decaySeconds: number | null };
type Trial = { name: string; score: number };
/** Compare relative response on the same log-frequency grid and within the user's correction range. */
export async function calibrateRoom(
  settings: Settings,
  measure: (bands: Band[], label: string) => Promise<SweepResult>,
) {
  const baseline = await measure([], "Measuring original sound");
  const target = targetLevels(settings.target);
  const frequencies = baseline.detail ? fineFs : baseline.levels.map((_, i) => freq(i));
  const goal = frequencies.map(hz => targetAt(settings.target, hz));
  const count = frequencies.filter(hz => hz <= settings.maxHz).length;
  function score(values: number[]) {
    if (!count || values.length !== frequencies.length || values.some(v => !Number.isFinite(v)))
      throw new Error("The sweep returned an incomplete response. Try again.");
    return Math.sqrt(values.slice(0, count).reduce((sum, db, i) => sum + (db - goal[i]) ** 2, 0) / count);
  }
  const original = baseline.detail ?? baseline.levels;
  const originalScore = score(original);
  const candidates = algorithms.map(style => {
    const bands = optimize(baseline.levels, target, { ...settings, algorithm: style.id }, baseline.detail);
    const estimate = original.map((v, i) => bands.reduce((db, b) => db + bandResponse(frequencies[i], b), v));
    return { style, bands, estimate: score(estimate) };
  }).sort((a, b) => a.estimate - b.estimate);
  const tested = new Set<string>();
  const trials: Trial[] = [{ name: "Original", score: originalScore }];
  let best: typeof candidates[number] | undefined;
  let bestScore = originalScore;
  for (const candidate of candidates) {
    const key = JSON.stringify(candidate.bands);
    if (!candidate.bands.length || tested.has(key)) continue;
    tested.add(key);
    const trial = await measure(candidate.bands, "Testing " + candidate.style.name);
    const error = score(trial.detail ?? trial.levels);
    trials.push({ name: candidate.style.name, score: error });
    if (error < bestScore) { best = candidate; bestScore = error; }
    if (tested.size === 3) break;
  }
  if (best) {
    const check = await measure(best.bands, "Confirming " + best.style.name);
    const repeatScore = score(check.detail ?? check.levels);
    trials.push({ name: best.style.name + " (repeat)", score: repeatScore });
    if (repeatScore < originalScore)
      return { baseline, winner: best.style, check, trials };
  }
  return { baseline, winner: null, check: null, trials };
}
