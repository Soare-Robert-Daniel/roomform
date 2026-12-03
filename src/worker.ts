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
    self.postMessage({
      levels: Array.from(analyze(data.mic, data.reference, data.rate)),
    });
  } catch (error) {
    self.postMessage({ error: String(error) });
  }
};
