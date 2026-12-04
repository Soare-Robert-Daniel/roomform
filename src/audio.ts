import { Data, Effect } from "effect";
import { makeProbe, probeSeconds, type Probe } from "./probe";
import { freq, type Band } from "./profile";

class AudioFailure extends Data.TaggedError("AudioFailure")<{
  message: string;
}> {}
// Browser media errors carry a name; turn it into what the listener can do next.
const advice: Record<string, string> = {
  NotAllowedError: "Microphone access is blocked. Allow it from the icon in your browser's address bar, then try again.",
  NotFoundError: "No microphone was found. Connect one or choose another input, then try again.",
  OverconstrainedError: "That microphone is no longer available. Choose another input, then try again.",
  NotReadableError: "Another app is using the microphone. Close it, then try again.",
};
const attempt = <T>(run: () => Promise<T>) =>
  Effect.tryPromise({
    try: run,
    catch: (e) =>
      new AudioFailure({
        message:
          (e instanceof Error && advice[e.name]) ||
          (e instanceof Error ? e.message : String(e)),
      }),
  });
export const canChooseOutput =
  typeof AudioContext !== "undefined" && "setSinkId" in AudioContext.prototype;

async function routeOutput(ctx: AudioContext, id: string) {
  if (!id) return;
  try {
    await (ctx as AudioContext & { setSinkId(id: string): Promise<void> }).setSinkId(id);
  } catch {
    throw Error("Could not use that speaker. Reconnect it or choose another output in Setup.");
  }
}

const context = Effect.acquireRelease(
  Effect.sync(() => new AudioContext()),
  (ctx) => Effect.promise(() => ctx.close()),
);
const microphone = (id: string, signal: AbortSignal) =>
  Effect.acquireRelease(
    attempt(async () => {
      if (!navigator.mediaDevices)
        throw Error(
          "Open the studio on localhost or HTTPS to connect a microphone.",
        );
      const stream = await navigator.mediaDevices.getUserMedia({
        audio: {
          deviceId: id ? { exact: id } : undefined,
          channelCount: 1,
          echoCancellation: false,
          noiseSuppression: false,
          autoGainControl: false,
        },
      });
      if (signal.aborted) {
        stream.getTracks().forEach((t) => t.stop());
        signal.throwIfAborted();
      }
      return stream;
    }),
    (stream) => Effect.sync(() => stream.getTracks().forEach((t) => t.stop())),
  );

export function capture(
  id: string,
  measure: boolean,
  output: string,
  signal: AbortSignal,
  level: (db: number) => void,
  status: (text: string) => void,
  method: Probe,
  bands: Band[] = [],
  onTrace?: (seconds: number, rmsDb: number) => void,
) {
  return Effect.runPromise(
    Effect.scoped(
      Effect.gen(function* () {
        const ctx = yield* context;
        yield* attempt(() => ctx.resume());
        if (measure) yield* attempt(() => routeOutput(ctx, output));
        const stream = yield* microphone(id, signal);
        yield* attempt(() =>
          ctx.audioWorklet.addModule(import.meta.env.BASE_URL + "capture.js"),
        );
        const channels = ctx.createMediaStreamSource(stream);
        const capture = new AudioWorkletNode(ctx, "roomform-capture");
        const rate = ctx.sampleRate;
        const reference = measure ? makeProbe(method, rate) : new Float32Array();
        const mic = yield* attempt(
          () =>
            new Promise<Float32Array>((resolve, reject) => {
              const chunks: Float32Array[] = [];
              let count = 0;
              let probeStart = 0;
              const required = Math.ceil(rate * (measure ? 6.7 : 1.2));
              const timer = window.setTimeout(
                () =>
                  reject(
                    Error(
                      "Audio capture timed out. Check the input and keep this tab active.",
                    ),
                  ),
                14000,
              );
              const stop = () => window.clearTimeout(timer);
              signal.addEventListener("abort", stop, { once: true });
              capture.port.onmessage = ({
                data,
              }: MessageEvent<{ samples: Float32Array; endTime: number }>) => {
                const samples = data.samples;
                if (signal.aborted) return;
                if (count === 0) {
                  status(
                    measure
                      ? "Recording the test sound…"
                      : "Checking microphone input…",
                  );
                  if (measure) {
                    const buffer = ctx.createBuffer(1, reference.length, rate);
                    buffer.getChannelData(0).set(reference);
                    const source = ctx.createBufferSource();
                    source.buffer = buffer;
                    connectFilters(ctx, source, ctx.destination, bands, true);
                    probeStart = ctx.currentTime + 0.5;
                    source.start(probeStart);
                  }
                }
                let peak = 0;
                for (const x of samples) peak = Math.max(peak, Math.abs(x));
                const elapsed = data.endTime - samples.length / (2 * rate) - probeStart;
                if (onTrace && elapsed >= 0 && elapsed <= probeSeconds) {
                  const energy = samples.reduce((sum, x) => sum + x * x, 0) / samples.length;
                  onTrace(elapsed, 10 * Math.log10(Math.max(energy, 1e-10)));
                }
                level(20 * Math.log10(Math.max(peak, 1e-5)));
                chunks.push(samples);
                count += samples.length;
                if (count >= required) {
                  stop();
                  signal.removeEventListener("abort", stop);
                  capture.port.onmessage = null;
                  const joined = new Float32Array(count);
                  let offset = 0;
                  for (const chunk of chunks) {
                    joined.set(chunk, offset);
                    offset += chunk.length;
                  }
                  resolve(joined);
                }
              };
              channels.connect(capture);
              capture.connect(ctx.destination);
            }),
        );
        if (!measure) {
          if (!mic.some((v) => Math.abs(v) > 0.0001))
            throw new Error(
              "No input detected. Speak near the microphone and check again.",
            );
          if (mic.some((v) => Math.abs(v) > 0.985))
            throw new Error(
              "Input clipped. Lower the input gain and try again.",
            );
          return {
            device: stream.getAudioTracks()[0].label,
            decaySeconds: null,
            correlation: null,
            levels: [],
            detail: null,
          };
        }
        stream.getTracks().forEach((t) => t.stop());
        status("Analyzing the recording…");
        const worker = yield* Effect.acquireRelease(
          Effect.sync(
            () =>
              new Worker(new URL("./worker.ts", import.meta.url), {
                type: "module",
              }),
          ),
          (w) => Effect.sync(() => w.terminate()),
        );
        const result = yield* attempt(
          () =>
            new Promise<{
              levels: number[];
              detail: number[];
              correlation: number;
              decaySeconds: number | null;
            }>((resolve, reject) => {
              worker.onerror = (e) => reject(Error(e.message));
              worker.onmessage = ({ data }) =>
                data.error ? reject(Error(data.error)) : resolve(data);
              worker.postMessage({ mic, reference, rate }, [
                mic.buffer,
                reference.buffer,
              ]);
            }),
        );
        return { device: stream.getAudioTracks()[0].label, ...result };
      }),
    ),
    { signal },
  );
}

export function testTone(signal: AbortSignal, output: string) {
  return Effect.runPromise(
    Effect.scoped(
      Effect.gen(function* () {
        const ctx = yield* context;
        yield* attempt(() => ctx.resume());
        yield* attempt(() => routeOutput(ctx, output));
        const osc = ctx.createOscillator(),
          gain = ctx.createGain(),
          now = ctx.currentTime;
        osc.frequency.value = 440;
        gain.gain.setValueAtTime(0, now);
        gain.gain.linearRampToValueAtTime(0.07, now + 0.12);
        gain.gain.setValueAtTime(0.07, now + 2.2);
        gain.gain.linearRampToValueAtTime(0, now + 2.4);
        osc.connect(gain).connect(ctx.destination);
        osc.start();
        osc.stop(now + 2.4);
        yield* Effect.sleep("2500 millis");
      }),
    ),
    { signal },
  );
}

function connectFilters(ctx: AudioContext, src: AudioNode, destination: AudioNode, bands: Band[], enabled: boolean) {
  let previous: AudioNode = src;
  const filters = bands.map((b) => {
    const f = ctx.createBiquadFilter();
    f.type = "peaking";
    f.frequency.value = b.frequency;
    f.Q.value = b.q;
    f.gain.value = enabled ? b.gain : 0;
    previous.connect(f);
    previous = f;
    return f;
  });
  previous.connect(destination);
  return filters;
}

// Seventeen peaking slots (up to 10 auto bands + 7 fader trims), retuned in place so a
// target or fader change is heard without restarting playback.
export function player(el: HTMLAudioElement, output: string) {
  const ctx = new AudioContext(),
    src = ctx.createMediaElementSource(el),
    gain = ctx.createGain(),
    analyser = ctx.createAnalyser();
  analyser.fftSize = 4096;
  analyser.smoothingTimeConstant = 0.82;
  const filters = connectFilters(ctx, src, gain, Array.from({ length: 17 }, () => ({ frequency: 1000, gain: 0, q: 1 })), false);
  gain.gain.value = 0.35;
  gain.connect(analyser);
  const fft = new Float32Array(analyser.frequencyBinCount);
  const time = new Float32Array(256);
  let connected = false;
  return {
    resume: async () => {
      await ctx.resume();
      await routeOutput(ctx, output);
      if (!connected) {
        analyser.connect(ctx.destination);
        connected = true;
      }
    },
    set: (bands: Band[], on: boolean) =>
      filters.forEach((f, i) => {
        const b = bands[i];
        if (b) {
          // Glide all three parameters when a slot is reassigned during playback.
          f.frequency.setTargetAtTime(b.frequency, ctx.currentTime, 0.025);
          f.Q.setTargetAtTime(b.q, ctx.currentTime, 0.025);
        }
        f.gain.setTargetAtTime(on && b ? b.gain : 0, ctx.currentTime, 0.025);
      }),
    spectrum: (out: number[]) => {
      analyser.getFloatFrequencyData(fft);
      analyser.getFloatTimeDomainData(time);
      const binHz = ctx.sampleRate / analyser.fftSize;
      for (let i = 0; i < 81; i++) {
        const f = freq(i);
        const lo = Math.max(1, Math.floor((f * 0.94) / binHz));
        const hi = Math.min(fft.length - 1, Math.max(lo, Math.ceil((f * 1.06) / binHz)));
        let peak = -120;
        for (let k = lo; k <= hi; k++) if (fft[k] > peak) peak = fft[k];
        out[i] = Math.max(0, Math.min(1, (peak + 88) / 68));
      }
      let rms = 0;
      for (let i = 0; i < time.length; i++) rms += time[i] * time[i];
      rms = Math.sqrt(rms / time.length);
      return Math.max(0, Math.min(1, (20 * Math.log10(Math.max(rms, 1e-4)) + 54) / 48));
    },
    close: () => ctx.close(),
  };
}
