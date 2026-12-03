import init, { analyze } from "../dsp/pkg/roomform_dsp";
self.onmessage = async ({
  data,
}: MessageEvent<{
  mic: Float32Array;
  reference: Float32Array;
  rate: number;
}>) => {
  try {
    await init();
    const sweep = analyze(data.mic, data.reference, data.rate);
    try {
      self.postMessage({
        levels: Array.from(sweep.levels()),
        detail: Array.from(sweep.detail()),
        correlation: sweep.correlation,
        decaySeconds: sweep.decay_seconds ?? null,
      });
    } finally {
      sweep.free();
    }
  } catch (error) {
    self.postMessage({ error: String(error) });
  }
};
