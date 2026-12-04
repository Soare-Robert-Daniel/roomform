export const probes = {
  sweep: { name: "Rising tone", cue: "One note slides from low to high. Start here for a first measurement. It spends time on each part of the range, which helps low notes stand out from background noise." },
  pink: { name: "Pink noise", cue: "A steady, low rush, like heavy rain. Try it if you prefer a steady sound with plenty of bass. Each octave gets similar energy, but individual notes are harder to hear." },
  white: { name: "White noise", cue: "A bright hiss, like radio static. Try it to check brighter sounds together. It puts less energy into deep bass, so a quiet room matters more." },
} as const;
export type Probe = keyof typeof probes;

export const probeSeconds = 4;
export const sweepStartHz = 30;
export const sweepEndHz = 12000;

const sweepLogRatio = Math.log(sweepEndHz / sweepStartHz);
export const sweepFrequency = (seconds: number) => sweepStartHz * Math.exp(sweepLogRatio * seconds / probeSeconds);

export function makeProbe(method: Probe, rate: number) {
  const samples = new Float32Array(rate * probeSeconds);
  let seed = 2027, sum = 0, peak = 0;
  const rows = new Float32Array(16);
  const random = () => {
    seed = (Math.imul(seed, 1664525) + 1013904223) >>> 0;
    return seed / 2147483648 - 1;
  };
  for (let i = 0; i < samples.length; i++) {
    let v: number;
    if (method === "sweep") {
      v = Math.sin(2 * Math.PI * probeSeconds * sweepStartHz / sweepLogRatio * Math.expm1(i / samples.length * sweepLogRatio));
    } else if (method === "white") {
      v = random();
    } else {
      // Update slow rows less often to give each octave similar energy.
      const row = Math.min(15, 31 - Math.clz32((i + 1) & -(i + 1)));
      sum -= rows[row];
      rows[row] = random();
      sum += rows[row];
      v = sum + random();
    }
    samples[i] = v * Math.min(1, i / (rate * 0.035), (samples.length - 1 - i) / (rate * 0.035));
    peak = Math.max(peak, Math.abs(samples[i]));
  }
  for (let i = 0; i < samples.length; i++) samples[i] *= 0.055 / peak;
  return samples;
}
