import assert from "node:assert";
import { algorithms, bandResponse, defaults, demo, demoDetail, fineFs, optimize, targetAt, targetLevels } from "../src/profile.ts";
// Score on the fine grid, 40-500 Hz: RMS error and the tallest remaining peak.
const score = (bands: any[], s = defaults) => {
  const r = demoDetail.map((d, i) => d + bands.reduce((a, b) => a + bandResponse(fineFs[i], b), 0) - targetAt(s.target, fineFs[i]))
    .filter((_, i) => fineFs[i] <= 500);
  return { rms: Math.sqrt(r.reduce((a, v) => a + v * v, 0) / r.length), peak: Math.max(...r) };
};
const base = score([]);
console.log("before".padEnd(9), "rms", base.rms.toFixed(2), "peak", base.peak.toFixed(1));
for (const a of algorithms) {
  const s = { ...defaults, algorithm: a.id };
  const t0 = performance.now();
  const fine = optimize(demo, targetLevels(s.target), s, demoDetail);
  const ms = performance.now() - t0;
  const coarse = optimize(demo, targetLevels(s.target), s, null);
  const f = score(fine), c = score(coarse);
  console.log(a.id.padEnd(9), `detail: ${fine.length} bands rms ${f.rms.toFixed(2)} peak ${f.peak.toFixed(1)} (${ms.toFixed(0)} ms)`, `| 81-pt: rms ${c.rms.toFixed(2)} peak ${c.peak.toFixed(1)}`);
  assert(f.peak < base.peak && f.rms < base.rms * 1.05, a.id + " must lower the peaks without adding error");
  assert(fine.every((b) => b.gain >= -s.maxCut && b.gain <= s.maxBoost), a.id + " within gain limits");
}
const auto = optimize(demo, targetLevels("flat"), defaults, demoDetail);
console.log("auto bands:", auto.map((b) => `${b.frequency}Hz ${b.gain} Q${b.q}`).join(" | "));
assert(score(auto).peak < 2.5, "auto must flatten the modes");
const boost = optimize(demo, targetLevels("flat"), { ...defaults, maxBoost: 3 }, demoDetail);
console.log("auto +3 boost:", boost.map((b) => `${b.frequency}Hz ${b.gain} Q${b.q}`).join(" | "), "rms", score(boost).rms.toFixed(2));
assert(boost.every((b) => b.gain <= 0 || b.q <= 2), "boosts stay broad");
assert(!boost.some((b) => b.gain > 0 && Math.abs(Math.log2(b.frequency / 131)) < 0.1), "never boosts the narrow 131 Hz null");
// A wide, shallow dip (−4 dB, Q 0.9 at 200 Hz) is the one kind of dip a boost can fill.
const dipped = demoDetail.map((d, i) => d + bandResponse(fineFs[i], { frequency: 200, gain: -4, q: 0.9 }));
const filled = optimize(demo, targetLevels("flat"), { ...defaults, maxBoost: 3 }, dipped);
const lift = filled.find((b) => b.gain > 0);
console.log("wide dip +3:", filled.map((b) => `${b.frequency}Hz ${b.gain} Q${b.q}`).join(" | "));
assert(lift && lift.q <= 2 && lift.gain <= 3, "fills the wide dip with a broad boost");
assert(!filled.some((b) => b.gain > 0 && Math.abs(Math.log2(b.frequency / 131)) < 1 / 8), "keeps boosts off the 131 Hz null");
assert(!optimize(demo, targetLevels("flat"), defaults, dipped).some((b) => b.gain > 0), "no boosts when max boost is 0");
console.log("all checks passed");

// Graphic EQ: the sliders must still carry the 92 Hz mode, not read ~0.
import { fitGraphic } from "../src/profile.ts";
{
  const auto = optimize(demo, targetLevels("flat"), defaults, demoDetail);
  const g = fitGraphic(auto, [63, 125, 250, 500, 1000, 2000, 4000], 1.41);
  console.log("graphic EQ", g.join(" "));
  assert(Math.min(g[0], g[1]) <= -2, "graphic EQ should carry the bass modes");
  assert(g.slice(4).every((v) => Math.abs(v) <= 0.5), "graphic EQ should stay flat above the correction range");
}
