import { render } from "solid-js/web";
import {
  batch,
  createEffect,
  createMemo,
  createSignal,
  For,
  Index,
  Show,
  onMount,
  onCleanup,
} from "solid-js";
import { Schema } from "effect";
import {
  AudioLines,
  Check,
  Sun,
  Moon,
  CircleHelp,
  FlaskConical,
  LockKeyhole,
  Mic,
  Pause,
  Play,
  Radio,
  Square,
  Download,
  Copy,
  History,
  SkipForward,
  FileAudio,
} from "lucide-solid";
import { canChooseOutput, capture, testTone, player } from "./audio";
import {
  demo,
  demoDetail,
  fineFs,
  fitGraphic,
  toDisplay,
  freq,
  optimize,
  calibrateRoom,
  Profile,
  defaults,
  targets,
  algorithms,
  targetLevels,
  predicted,
  bandResponse,
  type Band,
  type Settings,
  type TargetId,
} from "./profile";
import { Curve, CutCurve } from "./Visual";
import "./style.css";

import { probes, makeProbe, sweepFrequency, probeSeconds, sweepStartHz, sweepEndHz, type Probe } from "./probe";
import { tracks, listeningPicks } from "./tracks";
import { registerStudioTools } from "./webmcp";
const formatLimitHz = (hz: number) => hz >= 1000 ? hz / 1000 + " kHz" : hz + " Hz";
const genres = [...new Set(tracks.map((track) => track.genre))];
const trackUrl = (file: string) => import.meta.env.BASE_URL + "music/" + file;
const steps = ["Setup", "Measure", "Tune & listen"];
const titles = ["Check your setup", "Measure your room", "Tune and listen"];
const descriptions = [
  "Confirm that Roomform hears your microphone and plays through your speakers.",
  "Place the microphone at ear height and keep the room quiet while the test sound plays.",
];
// One line each; the long explanations stay in probe.ts for the guide and tools.
const probeLines: Record<Probe, string> = {
  sweep: "A tone slides from low to high. Best first choice.",
  pink: "A steady rush with plenty of bass.",
  white: "A bright hiss. Needs a quiet room.",
};
const savedKey = "roomform-last-measurement-v1";
const Measurement = Schema.Struct({
  levels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  detail: Schema.optional(Schema.NullOr(Schema.Array(Schema.Finite).pipe(Schema.itemsCount(385)))),
  correlation: Schema.Finite.pipe(Schema.between(0, 1)),
  date: Schema.String,
  method: Schema.optional(Schema.Literal("sweep", "pink", "white")),
  decaySeconds: Schema.optional(Schema.NullOr(Schema.Finite)),
});
function lastMeasurement() {
  try {
    return Schema.decodeUnknownSync(Measurement)(
      JSON.parse(localStorage.getItem(savedKey) ?? "null"),
    );
  } catch {
    return null;
  }
}
const clock = (s: number) =>
  Math.floor(s / 60) + ":" + String(Math.floor(s % 60)).padStart(2, "0");
const sparkCache = new Map<TargetId, string>();
function targetSparkPath(id: TargetId) {
  let d = sparkCache.get(id);
  if (d) return d;
  const vals = targetLevels(id);
  d = vals
    .map((v, idx, arr) => {
      const px = (idx / (arr.length - 1)) * 90 + 3;
      const py = 20 - v * 2.8;
      return (idx ? "L" : "M") + px.toFixed(1) + " " + py.toFixed(1);
    })
    .join(" ");
  sparkCache.set(id, d);
  return d;
}
const demoSilhouette = (() => {
  const pts = demo.map((v, i) => {
    const px = 14 + (i / 80) * 652;
    const py = 36 - Math.max(-8, Math.min(8, v)) * 3.2;
    return (i ? "L" : "M") + px.toFixed(1) + " " + py.toFixed(1);
  });
  return pts.join(" ");
})();
const eqBands = [
  { hz: 63, label: "63" },
  { hz: 125, label: "125" },
  { hz: 250, label: "250" },
  { hz: 500, label: "500" },
  { hz: 1000, label: "1k" },
  { hz: 2000, label: "2k" },
  { hz: 4000, label: "4k" },
] as const;
// Graphic EQ: the room cuts translated to the fixed sliders of a stereo, car or phone EQ.
// Each slider starts on its recommended mark; moving it adds a one-octave trim on top of the cuts.
// Sliders stop at +3 dB: a boost cannot fill a dip the room cancels, it only costs headroom.
const trimQ = 1.41;
const trimRange = { max: 3 };
const signedDb = (db: number) => (Math.abs(db) < 0.05 ? "0.0" : (db > 0 ? "+" : "−") + Math.abs(db).toFixed(1));
const GraphicEq = (props: {
  trims: readonly number[];
  rec: readonly number[];
  applied: boolean;
  onTrim: (index: number, db: number) => void;
  onReset: () => void;
}) => {
  const values = createMemo(() =>
    eqBands.map((b, i) => {
      const db = props.rec[i] + props.trims[i];
      return { ...b, db, rec: props.rec[i], trim: props.trims[i], clamped: Math.max(-6, Math.min(6, db)) };
    }),
  );
  const trimmed = () => props.trims.some((t) => t !== 0);
  const live = () => props.applied && (trimmed() || props.rec.some((r) => r !== 0));
  return (
    <div class="geqBay" classList={{ engaged: live() }}>
      <div class="geqHead">
        <span class="engraved" id="geq-title">Slider positions · dB</span>
        <span class="geqStatus">
          <Show when={trimmed()}>
            <button class="geqReset" onClick={props.onReset}>Back to marks</button>
          </Show>
          <i class="geqLed" aria-hidden="true" />
          <span class="engraved">{live() ? "In circuit" : "Bypass"}</span>
        </span>
      </div>
      <div class="geqBody">
        <div class="geqScale num" aria-hidden="true">
          <span>+6</span>
          <span class="zero">0</span>
          <span>−6</span>
        </div>
        <div class="geqBank" role="group" aria-labelledby="geq-title">
          <div class="geqDetent" aria-hidden="true" />
          <Index each={values()}>
            {(item, i) => {
              const v = item;
              const pct = () => ((6 - v().clamped) / 12) * 100;
              const fillTop = () => (v().clamped >= 0 ? pct() : 50);
              const fillHeight = () => Math.abs(pct() - 50);
              return (
                <div class="fader" classList={{ active: Math.abs(v().db) >= 0.15, trimmed: v().trim !== 0 }}>
                  <span class="faderVal num" aria-hidden="true">{signedDb(v().db)}</span>
                  <div class="faderTrack">
                    <div class="faderSlot" aria-hidden="true">
                      <div class="faderFill" style={{ top: fillTop().toFixed(1) + "%", height: fillHeight().toFixed(1) + "%" }} />
                    </div>
                    <i class="faderRec" aria-hidden="true" style={{ top: (((6 - v().rec) / 12) * 100).toFixed(1) + "%" }} />
                    <div class="faderCap" aria-hidden="true" style={{ top: pct().toFixed(1) + "%" }}>
                      <i />
                    </div>
                    <input
                      type="range"
                      min="-6"
                      max="6"
                      step="0.5"
                      value={v().db.toFixed(1)}
                      aria-label={v().label + " Hz"}
                      aria-valuetext={
                        signedDb(v().db) + " dB" + (v().trim ? ", mark " + signedDb(v().rec) + " dB" : "")
                      }
                      onInput={(e) => {
                        const total = Number(e.currentTarget.value);
                        const next = Math.round(Math.max(-6, Math.min(trimRange.max, total)) * 10) / 10;
                        const trim = Math.round((next - v().rec) * 10) / 10;
                        props.onTrim(i, Math.abs(trim) < 0.05 ? 0 : trim);
                        // Keep the native thumb on the clamped value so the cap never lies.
                        e.currentTarget.value = String(next);
                      }}
                      onDblClick={() => props.onTrim(i, 0)}
                    />
                  </div>
                  <span class="faderHz engraved num" aria-hidden="true">{v().label}</span>
                </div>
              );
            }}
          </Index>
        </div>
      </div>
      <p class="geqNote">Other bands on your EQ? Use the nearest slider. Move a slider to taste and Corrected plays it; double-click returns it to its mark.</p>
    </div>
  );
};
// Analog VU dial for the input level, -60..0 dBFS across a 104° arc.
// Zones are a measuring guide: below -45 the mic barely hears the test, above -6 it may clip.
const vuGeom = (() => {
  const cx = 160,
    cy = 168,
    r = 128,
    minDeg = -52,
    maxDeg = 52;
  // Like a real VU, the scale opens up near 0 so the loud end is easy to read.
  const dbToDeg = (db: number) => minDeg + Math.max(0, (db + 60) / 60) ** 1.35 * (maxDeg - minDeg);
  const pt = (db: number, radius: number) => {
    const rad = ((dbToDeg(db) - 90) * Math.PI) / 180;
    return [cx + Math.cos(rad) * radius, cy + Math.sin(rad) * radius];
  };
  const f = (n: number) => n.toFixed(2);
  const arc = (db0: number, db1: number, radius: number) => {
    const [x0, y0] = pt(db0, radius);
    const [x1, y1] = pt(db1, radius);
    return `M${f(x0)} ${f(y0)} A ${radius} ${radius} 0 0 1 ${f(x1)} ${f(y1)}`;
  };
  const ticks = [] as { x1: string; y1: string; x2: string; y2: string; kind: string; hot: boolean }[];
  for (let db = -60; db <= 0; db += 1.5) {
    const kind = db % 6 === 0 ? "major" : db % 3 === 0 ? "mid" : "minor";
    // The low end is compressed; skip its finest ticks so it doesn't turn into a comb.
    if (kind === "minor" && db < -42) continue;
    const len = kind === "major" ? 12 : kind === "mid" ? 8 : 5;
    const [x1, y1] = pt(db, r - len);
    const [x2, y2] = pt(db, r);
    ticks.push({ x1: f(x1), y1: f(y1), x2: f(x2), y2: f(y2), kind, hot: db > -6 });
  }
  const label = (db: number, radius: number, text: string) => {
    const [x, y] = pt(db, radius);
    return { x: f(x), y: f(y + 3), text, db };
  };
  return {
    cx,
    cy,
    r,
    dbToDeg,
    scale: arc(-60, 0, r),
    zones: [
      { cls: "low", d: arc(-60, -45, r + 5) },
      { cls: "good", d: arc(-36, -12, r + 5) },
      { cls: "hot", d: arc(-6, 0, r + 5) },
    ],
    ticks,
    labels: [-60, -48, -36, -24, -18, -12, -6, 0].map((db) => ({
      ...label(db, r - 22, db < 0 ? "−" + -db : "0"),
      hot: db >= -6,
      optional: db === -18,
    })),
    // Zone names ride on their own arcs just outside the coloured bands.
    // Each word is centred on the angular middle of its band, on a 30° arc so it never clips.
    zoneLabels: [
      { id: "vu-low", band: [-60, -45], text: "LOW", cls: "low" },
      { id: "vu-good", band: [-36, -12], text: "GOOD", cls: "good" },
      { id: "vu-clip", band: [-6, 0], text: "CLIP", cls: "hot" },
    ].map((z) => {
      const mid = (dbToDeg(z.band[0]) + dbToDeg(z.band[1])) / 2;
      const at = (deg: number) => {
        const rad = ((deg - 90) * Math.PI) / 180;
        return f(cx + Math.cos(rad) * (r + 14)) + " " + f(cy + Math.sin(rad) * (r + 14));
      };
      return { ...z, d: `M${at(mid - 15)} A ${r + 14} ${r + 14} 0 0 1 ${at(mid + 15)}` };
    }),
    needle: `${cx - 1.6},${cy} ${cx + 1.6},${cy} ${cx + 0.4},${cy - r - 4} ${cx - 0.4},${cy - r - 4}`,
    peakMark: (db: number) => {
      const [x, y] = pt(db, r + 1);
      const [x1, y1] = pt(db - 0.9, r + 9);
      const [x2, y2] = pt(db + 0.9, r + 9);
      return `${f(x)},${f(y)} ${f(x1)},${f(y1)} ${f(x2)},${f(y2)}`;
    },
  };
})();
const TargetSpark = (props: { id: TargetId }) => (
  <svg class="targetSpark" viewBox="0 0 96 34" width="96" height="34" aria-hidden="true">
    <path d="M3 20H93 M25 3V31 M70 3V31" class="sparkZero" />
    <path d={targetSparkPath(props.id)} class="sparkLine" />
  </svg>
);
const probePaths = new Map<Probe, string>();
function probePath(kind: Probe) {
  const cached = probePaths.get(kind);
  if (cached) return cached;
  const count = 48;
  let heights: number[];
  if (kind === "sweep") {
    heights = Array.from({ length: count }, (_, i) =>
      (sweepFrequency(probeSeconds * i / (count - 1)) - sweepStartHz) / (sweepEndHz - sweepStartHz));
  } else {
    // One millisecond of the deterministic test signal, beyond its fade-in.
    const samples = makeProbe(kind, 48000).subarray(48000, 48000 + count);
    const peak = Math.max(...samples.map(Math.abs));
    heights = Array.from(samples, sample => 0.5 + 0.5 * sample / peak);
  }
  const path = heights.map((h, i) => (i ? "L" : "M") + (i + 1) + " " + (15 - h * 13).toFixed(2)).join(" ");
  probePaths.set(kind, path);
  return path;
}
const ProbeGlyph = (props: { kind: Probe }) => (
  <svg class="probeGlyph" viewBox="0 0 50 18" width="50" height="18" aria-hidden="true">
    <title>{props.kind === "sweep" ? "Sweep frequency over four seconds" : "One millisecond of the noise waveform"}</title>
    <path d={probePath(props.kind)} />
  </svg>
);
const stepHashes = ["#setup", "#measure", "#tune"];
const sessionKey = "roomform-tab-v1";
const tabSettings = Schema.Struct({
  target: Schema.Literal(...targets.map(t => t.id)),
  algorithm: Schema.Literal(...algorithms.map(a => a.id)),
  maxHz: Schema.Finite, maxCut: Schema.Finite, maxBoost: Schema.Finite,
  q: Schema.Finite, flatness: Schema.Finite, maxBands: Schema.Finite,
});
const tabTrims = Schema.Array(Schema.Finite).pipe(Schema.itemsCount(eqBands.length));
const tabState = Schema.Struct({
  step: Schema.Literal(0, 1, 2), unlocked: Schema.Literal(0, 1, 2),
  demo: Schema.Boolean, settings: tabSettings, trims: tabTrims,
  slots: Schema.Array(Schema.NullOr(Schema.Struct({ settings: tabSettings, trims: tabTrims }))).pipe(Schema.itemsCount(2)),
  selectedSlot: Schema.NullOr(Schema.Literal(0, 1)),
  baseline: Schema.NullOr(Schema.Struct({
    levels: Measurement.fields.levels, detail: Measurement.fields.detail,
    correlation: Schema.NullOr(Schema.Finite), decay: Schema.NullOr(Schema.Finite),
    method: Schema.Literal("sweep", "pink", "white"),
  })),
  track: Schema.String, time: Schema.Finite, corrected: Schema.Boolean, limitsOpen: Schema.Boolean,
});
function readTabState() {
  try {
    return Schema.decodeUnknownSync(tabState)(JSON.parse(sessionStorage.getItem(sessionKey) ?? "null"));
  } catch { return null; }
}

// Keep chart jumps and keyboard focus below the pinned controls as labels wrap.
function sizePlaybackDock(dock: HTMLDivElement) {
  const update = () => {
    const pinned = getComputedStyle(dock).position === "sticky" ? dock : dock.firstElementChild!;
    document.documentElement.style.setProperty("--playback-height", pinned.getBoundingClientRect().height + "px");
  };
  const observer = new ResizeObserver(update);
  onMount(() => {
    observer.observe(dock);
    observer.observe(dock.querySelector(".player")!);
  });
  onCleanup(() => {
    observer.disconnect();
    document.documentElement.style.removeProperty("--playback-height");
  });
}

function App() {
  const systemTheme = matchMedia("(prefers-color-scheme: dark)");
  const [dark, setDark] = createSignal(systemTheme.matches);
  let customTheme = false;
  function showTheme(value: boolean) {
    setDark(value);
    document.documentElement.dataset.theme = value ? "dark" : "light";
    document
      .querySelector('meta[name="theme-color"]')
      ?.setAttribute("content", value ? "#111214" : "#f2f0ea");
  }
  function toggleTheme() {
    customTheme = true;
    showTheme(!dark());
    try {
      localStorage.setItem("roomform-theme", dark() ? "dark" : "light");
    } catch {}
  }
  onMount(() => {
    let saved: string | null = null;
    try {
      saved = localStorage.getItem("roomform-theme");
    } catch {}
    customTheme = saved === "dark" || saved === "light";
    showTheme(customTheme ? saved === "dark" : systemTheme.matches);
    const follow = (event: MediaQueryListEvent) => {
      if (!customTheme) showTheme(event.matches);
    };
    systemTheme.addEventListener("change", follow);
    onCleanup(() => systemTheme.removeEventListener("change", follow));
  });
  const [step, setStep] = createSignal(0),
    [unlocked, unlock] = createSignal(0),
    [isDemo, setDemo] = createSignal(false);
  const [devices, setDevices] = createSignal<MediaDeviceInfo[]>([]),
    [output, setOutput] = createSignal(""),
    [device, setDevice] = createSignal(""),
    [name, setName] = createSignal("");
  const [tone, setTone] = createSignal(false),
    [heard, setHeard] = createSignal(false),
    [busy, setBusy] = createSignal(""),
    [error, setError] = createSignal(""),
    [task, setTask] = createSignal(""),
    [errorAt, setErrorAt] = createSignal(""),
    [level, setLevel] = createSignal(-100),
    [peakLevel, setPeakLevel] = createSignal(-100);
  let peakTimer: number | undefined;
  createEffect(() => {
    const cur = level();
    if (cur <= -100) {
      window.clearTimeout(peakTimer);
      setPeakLevel(-100);
      return;
    }
    if (cur >= peakLevel()) {
      setPeakLevel(cur);
      window.clearTimeout(peakTimer);
      peakTimer = window.setTimeout(() => setPeakLevel(level()), 1400);
    }
  });
  onCleanup(() => window.clearTimeout(peakTimer));
  const [limitsOpen, setLimitsOpen] = createSignal(false);
  const [activeBand, setActiveBand] = createSignal<number | null>(null);
  const [spectrum, setSpectrum] = createSignal<number[] | null>(null);
  const [outLevel, setOutLevel] = createSignal(0);
  const [levels, setLevels] = createSignal<number[]>([]),
    // 1/48-octave curve behind the 81 display points; null for old saved measurements.
    [detail, setDetail] = createSignal<readonly number[] | null>(null),
    [settings, setSettings] = createSignal({ ...defaults }),
    [correlation, setCorrelation] = createSignal<number | null>(null);
  const [decay, setDecay] = createSignal<number | null>(null);
  const [saved, setSaved] = createSignal(lastMeasurement());
  const [reused, setReused] = createSignal(false);
  const [method, setMethod] = createSignal<Probe>("sweep");
  const [baselineMethod, setBaselineMethod] = createSignal<Probe>("sweep");
  const [followup, setFollowup] = createSignal<{ key: string; levels: number[] }>();
  function skipStep() {
    if (step() === 0) {
      next();
      return;
    }
    resetComparison();
    const previous = saved();
    if (previous && !isDemo()) {
      setBaselineMethod(previous.method ?? "sweep");
      setLevels([...previous.levels]);
      setDetail(previous.detail ?? null);
      setCorrelation(previous.correlation);
      setDecay(previous.decaySeconds ?? null);
      setReused(true);
    } else {
      setLevels([...demo]);
      setDetail(demoDetail);
      setCorrelation(null);
      setDecay(null);
      setDemo(true);
      setReused(false);
    }
    next();
  }
  const plainTargets = targets.filter((t) => !("source" in t));
  const curveTargets = targets.filter((t) => "source" in t);
  const target = createMemo(() => targetLevels(settings().target));
  // Reuse fits when recalling a setup or switching between its already computed styles.
  let fittedStyles = new WeakMap<Settings, Band[][]>();
  const styleResults = createMemo(() => {
    const config = settings();
    const baseline = levels();
    const fine = detail();
    return fittedStyles.get(config) ??
      algorithms.map((a) => optimize(baseline, target(), { ...config, algorithm: a.id }, fine));
  });
  // Every style is computed once for the previews; the chosen one is reused.
  const bands = createMemo(() => styleResults()[algorithms.findIndex((a) => a.id === settings().algorithm)] ?? []);
  const [trims, setTrims] = createSignal<number[]>(eqBands.map(() => 0));
  type SetupSlot = { settings: Settings; trims: number[] };
  const [slots, setSlots] = createSignal<(SetupSlot | null)[]>([null, null]);
  const [selectedSlot, setSelectedSlot] = createSignal<number | null>(null);
  const [slotNotice, setSlotNotice] = createSignal("");
  function resetComparison() {
    setCalibrationReport("");
    fittedStyles = new WeakMap();
    setFollowup(undefined);
    setSlots([null, null]);
    setSelectedSlot(null);
    setSlotNotice("");
  }
  const nameOfTarget = (id: TargetId) => targets.find((t) => t.id === id)!.name;
  const targetName = () => nameOfTarget(settings().target);
  function slotName(i: number) {
    const saved = slots()[i];
    if (!saved) return "Empty";
    const style = algorithms.find((a) => a.id === saved.settings.algorithm)!.name;
    return nameOfTarget(saved.settings.target) + " · " + style;
  }
  const slotMatches = (i: number) => {
    const saved = slots()[i];
    return selectedSlot() === i && !!saved &&
      JSON.stringify(saved.settings) === JSON.stringify(settings()) &&
      saved.trims.every((value, band) => value === trims()[band]);
  };
  function storeSetup(i: number) {
    if (busy() || step() !== 2) return;
    const snapshot = { settings: { ...settings() }, trims: [...trims()] };
    fittedStyles.set(snapshot.settings, styleResults());
    batch(() => {
      setSlots(slots().map((slot, index) => index === i ? snapshot : slot));
      setSelectedSlot(i);
      setSlotNotice("Stored setup " + (i + 1));
    });
  }
  function recallSetup(i: number) {
    if (busy() || step() !== 2) return;
    const saved = slots()[i];
    if (!saved) return;
    batch(() => {
      setSettings(saved.settings);
      setTrims(saved.trims);
      setSelectedSlot(i);
      setApplied(true);
      setSlotNotice("");
    });
  }
  const trimBands = createMemo(() =>
    eqBands.flatMap((b, i) => (trims()[i] ? [{ frequency: b.hz, gain: trims()[i], q: trimQ }] : [])),
  );
  const recFaders = createMemo(() => fitGraphic(bands(), eqBands.map((b) => b.hz), trimQ));
  // Everything that shapes the sound: auto cuts first, then your fader trims.
  const filters = createMemo(() => [...bands(), ...trimBands()]);
  // Predict on the detail curve, then sample it: a narrow cut on a narrow mode stays exact.
  const estimated = createMemo(() => {
    const fine = detail();
    if (!fine) return predicted(levels(), filters());
    return toDisplay(fine.map((v, i) => filters().reduce((sum, b) => sum + bandResponse(fineFs[i], b), v)));
  });
  const picks = createMemo(() => listeningPicks(estimated().map((v, i) => v - levels()[i])));
  const checkKey = () => JSON.stringify([settings(), trims(), device(), output()]);
  const checkedLevels = () => followup()?.key === checkKey() ? followup()?.levels : undefined;
  const staleCheck = () => !!followup() && !checkedLevels();
  const gain = (g: number) => (g < 0 ? "−" : "+") + Math.abs(g).toFixed(1) + " dB";
  const deepest = () =>
    bands().reduce((a, b) => (b.gain < a.gain ? b : a), bands()[0]);
  const [notice, setNotice] = createSignal("");
  async function copyCuts() {
    const text = [
      "Graphic EQ sliders:",
      ...eqBands.map((b, i) => "  " + b.label + " Hz: " + gain(recFaders()[i] + trims()[i])),
      "Parametric EQ:",
      ...filters().map((b, i) => "  " + (i < bands().length ? "Cut " + (i + 1) : "Trim") + ": " + b.frequency + " Hz, " + gain(b.gain) + ", Q " + b.q),
    ].join("\n");
    try {
      await navigator.clipboard.writeText(text);
      setNotice("Copied graphic and parametric EQ values");
    } catch {
      setNotice("Copy failed. Select the table and copy it instead.");
    }
  }
  const [url, setUrl] = createSignal(""),
    [fileName, setFileName] = createSignal(""),
    [applied, setApplied] = createSignal(false),
    [playing, setPlaying] = createSignal(false),
    [time, setTime] = createSignal(0),
    [duration, setDuration] = createSignal(0);
  let controller: AbortController | undefined,
    help!: HTMLDialogElement,
    calibrationPreview!: HTMLDialogElement,
    audio: HTMLAudioElement | undefined,
    playback: ReturnType<typeof player> | undefined;
  function audibleStatus() {
    const prefix = playing() ? "Hearing " : "Paused · ";
    if (!applied()) {
      if (!filters().length) return prefix + "Original · No EQ changes";
      const cue = window.matchMedia("(pointer: coarse)").matches ? "Choose Corrected" : "Press S";
      return prefix + "Original · " + cue + " for " + targetName();
    }
    const i = selectedSlot();
    const setup = i !== null && slotMatches(i) ? "Setup " + (i + 1) : "Corrected";
    const style = algorithms.find((option) => option.id === settings().algorithm)!.name;
    return prefix + setup + " · " + (filters().length ? targetName() + " · " + style : "No EQ changes");
  }
  // Retune the live filters whenever the cuts change, so a new target is heard at once.
  createEffect(() => {
    const cuts = filters(), on = applied();
    playback?.set(cuts, on);
  });
  // Reset inspected band when the band count shrinks or settings change.
  createEffect(() => {
    const count = bands().length;
    if (activeBand() !== null && activeBand()! >= count) setActiveBand(null);
  });
  // Live FFT spectrum silhouette & output activity while a track plays.
  createEffect(() => {
    if (!playing()) {
      setSpectrum(null);
      setOutLevel(0);
      return;
    }
    const reduced = matchMedia("(prefers-reduced-motion: reduce)").matches;
    if (reduced) return;
    let raf = 0;
    const scratch = new Array<number>(81).fill(0);
    const tick = () => {
      if (!playing()) return;
      if (playback) {
        const rms = playback.spectrum(scratch);
        setSpectrum([...scratch]);
        setOutLevel(rms);
      }
      raf = requestAnimationFrame(tick);
    };
    raf = requestAnimationFrame(tick);
    onCleanup(() => cancelAnimationFrame(raf));
  });
  const refresh = async () => {
    const list = (await navigator.mediaDevices?.enumerateDevices()) ?? [];
    setDevices(list);
    if (output() && !list.some((item) => item.deviceId === output())) {
      stop();
      setTone(false);
      setHeard(false);
      setErrorAt("");
      setError("Your selected speaker is unavailable. Reconnect it or choose another output in Setup.");
    }
  };
  const refreshDevices = () => void refresh().catch(() => {});
  async function startPlayback(media: HTMLAudioElement) {
    if (media !== audio || media.paused) return;
    setPlaying(true);
    const requestedUrl = url();
    try {
      const engine = playback ??= player(media, output());
      await engine.resume();
      if (engine === playback && requestedUrl === url() && !media.paused) engine.set(filters(), applied());
    } catch (error) {
      if (media !== audio || requestedUrl !== url() || media.paused) return;
      media.pause();
      setError(error instanceof Error ? error.message : "Audio playback could not start.");
    }
  }
  function playTrack(media: HTMLAudioElement) {
    const requestedUrl = url();
    void media.play().catch((error: unknown) => {
      // Another selection, a pause, or leaving Tune can interrupt a pending play request.
      if (audio !== media || url() !== requestedUrl || (error instanceof DOMException && error.name === "AbortError")) return;
      setError("Playback could not start. Press Play to try again, or choose another track.");
    });
  }
  function togglePlay() {
    if (!audio || !url()) return;
    if (audio.paused) playTrack(audio);
    else audio.pause();
  }
  function chooseStyle(algorithm: Settings["algorithm"]) {
    if (algorithm === settings().algorithm) return;
    const updated = { ...settings(), algorithm };
    fittedStyles.set(updated, styleResults());
    setSettings(updated);
  }
  function nextTrack(step = 1) {
    const list = picks().length ? picks().map((p) => p.track) : tracks;
    const i = list.findIndex((t) => t.file === track()?.file);
    selectTrack(list[(Math.max(i, step > 0 ? -1 : 0) + step + list.length) % list.length].file, true);
  }
  onMount(() => {
    const keys = (e: KeyboardEvent) => {
      const el = e.target as HTMLElement;
      if (calibrationPreview.open || help.open || e.altKey || e.defaultPrevented || e.isComposing || el.isContentEditable) return;
      const key = e.key.toLowerCase();
      if (e.repeat && key !== "z" && key !== "x") return;
      const go = () => {
        const primary = document.querySelector<HTMLButtonElement>("[data-main]");
        if (primary && !primary.disabled) {
          e.preventDefault();
          primary.click();
        }
      };
      if ((e.metaKey || e.ctrlKey) && e.key === "Enter") return go();
      if (e.metaKey || e.ctrlKey) return;
      if (key === "escape" && el instanceof HTMLSelectElement && step() === 2 && !busy()) {
        document.getElementById("audition-play")?.focus();
        return;
      }
      if (el.closest("textarea, select, input:not([type=radio]):not([type=checkbox]):not([type=range])")) return;
      if (e.key === "Escape" && busy()) return stop();
      if (step() === 2 && !busy()) {
        // Shift changes the printed character. Use the number-row position for both banks.
        const digit = /^Digit([1-6])$/.exec(e.code)?.[1] ?? (/^[1-6]$/.test(key) ? key : undefined);
        if (digit) {
          const index = Number(digit) - 1;
          if (!e.shiftKey) chooseStyle(algorithms[index].id);
          else if (plainTargets[index]) setSettings({ ...settings(), target: plainTargets[index].id });
          else return;
          e.preventDefault();
          return;
        }
        if (key === "v" || key === "b") {
          e.preventDefault();
          const i = key === "v" ? 0 : 1;
          if (e.shiftKey) storeSetup(i);
          else recallSetup(i);
          return;
        }
        if (key === "l" && !e.shiftKey) {
          document.getElementById("audition-play")?.focus();
          return;
        }
      }
      if (e.key === "?") return help.showModal();
      if (e.shiftKey && (key === "q" || key === "e")) {
        const i = step() + (key === "q" ? -1 : 1);
        if (i >= 0 && i <= unlocked() && i < steps.length && !busy()) navigate(i);
        return;
      }
      if (e.shiftKey && key === "f" && step() === 2 && !busy()) return nextTrack(-1);
      if (e.shiftKey) return;
      if (key === "g") return go();
      if (step() !== 2 || busy()) return;
      // Left hand on the home row: A original, S corrected, D flip, F next track.
      if (key === "a") apply(false);
      else if (key === "s" && filters().length) apply(true);
      else if (key === "d" && filters().length) apply(!applied());
      else if (key === "f") nextTrack();
      else if (key === " " && !el.closest("button, a, summary, label")) {
        e.preventDefault();
        togglePlay();
      } else if ((key === "z" || key === "x") && audio) {
        audio.currentTime = Math.max(0, audio.currentTime + (key === "z" ? -5 : 5));
      }
    };
    window.addEventListener("keydown", keys);
    onCleanup(() => window.removeEventListener("keydown", keys));
  });
  onMount(() => {
    refreshDevices();
    navigator.mediaDevices?.addEventListener("devicechange", refreshDevices);
    window.addEventListener("pagehide", stop);
  });
  function stop() {
    if (task() === "calibration") setCalibrationReport("Calibration stopped. Your previous settings are still active.");
    if (controller && (task() === "calibration" || task() === "sweep") && traceOutcome() === "Recording") setTraceOutcome("Stopped");
    controller?.abort();
    controller = undefined;
    setBusy("");
    setTask("");
    setLevel(-100);
    audio?.pause();
  }
  // Returning to Tune resumes the last library track where it stopped.
  const resume = { url: "", time: 0 };
  function clearPlayer() {
    if (url() && !url().startsWith("blob:"))
      Object.assign(resume, { url: url(), time: audio?.currentTime ?? 0 });
    audio?.pause();
    void playback?.close();
    playback = undefined;
    if (url().startsWith("blob:")) URL.revokeObjectURL(url());
    setUrl("");
    setFileName("");
    setApplied(false);
    setPlaying(false);
  }
  onCleanup(() => {
    stop();
    clearPlayer();
    navigator.mediaDevices?.removeEventListener("devicechange", refreshDevices);
    window.removeEventListener("pagehide", stop);
  });
  onMount(() => {
    const tab = readTabState();
    const previous = saved();
    const route = location.hash === "#room-response" ? 2 : stepHashes.indexOf(location.hash);
    const requested = route >= 0 ? route : tab?.step ?? (previous ? 2 : 0);
    const baseline = tab?.baseline;
    if (tab?.demo) {
      setDemo(true);
      setLevels([...demo]);
      setDetail(demoDetail);
    } else if (baseline || (!tab && previous && requested === 2)) {
      const room = baseline ?? previous!;
      setLevels([...room.levels]);
      setDetail(room.detail ?? null);
      setCorrelation(room.correlation);
      setBaselineMethod(room.method ?? "sweep");
      setDecay(baseline ? baseline.decay : previous?.decaySeconds ?? null);
      setReused(true);
    }
    if (tab) {
      setSettings(tab.settings);
      setTrims([...tab.trims]);
      setSlots(tab.slots.map(slot => slot && ({ settings: slot.settings, trims: [...slot.trims] })));
      setSelectedSlot(tab.selectedSlot);
      if (tracks.some(t => trackUrl(t.file) === tab.track))
        Object.assign(resume, { url: tab.track, time: tab.time });
    }
    const available = levels().length ? 2 : requested === 1 || (tab?.unlocked ?? 0) >= 1 ? 1 : 0;
    unlock(available);
    const initial = Math.min(requested, available);
    setStep(initial);
    if (initial === 2) {
      setUrl(resume.url || trackUrl((picks()[0]?.track ?? tracks[0]).file));
      setApplied(tab?.corrected ?? false);
      setLimitsOpen(tab?.limitsOpen ?? false);
    }
    if (location.hash !== "#room-response") history.replaceState(history.state, "", stepHashes[initial]);
    const saveTab = () => {
      try {
        sessionStorage.setItem(sessionKey, JSON.stringify({
          step: step(), unlocked: unlocked(), demo: isDemo(), settings: settings(), trims: trims(),
          slots: slots(), selectedSlot: selectedSlot(),
          baseline: !isDemo() && levels().length ? { levels: levels(), detail: detail(), correlation: correlation(), decay: decay(), method: baselineMethod() } : null,
          track: url() || resume.url, time: audio?.currentTime ?? resume.time, corrected: applied(), limitsOpen: limitsOpen(),
        }));
      } catch {}
    };
    window.addEventListener("pagehide", saveTab);
    import.meta.hot?.on("vite:beforeUpdate", saveTab);
    onCleanup(() => {
      window.removeEventListener("pagehide", saveTab);
      import.meta.hot?.off("vite:beforeUpdate", saveTab);
    });
  });
  function navigate(i: number) {
    if (i === 2 && step() === 2) return;
    stop();
    clearPlayer();
    setError("");
    setErrorAt("");
    setNotice("");
    if (i === 2) setUrl(resume.url || trackUrl((picks()[0]?.track ?? tracks[0]).file));
    history.replaceState(history.state, "", stepHashes[i]);
    setStep(i);
    window.scrollTo(0, 0);
    queueMicrotask(() => document.querySelector<HTMLElement>("main h1")?.focus({ preventScroll: true }));
  }
  function next() {
    const i = step() + 1;
    unlock(Math.max(i, unlocked()));
    navigate(i);
  }
  function mode() {
    if (
      !isDemo() &&
      levels().length &&
      !confirm("Open the demo? Your current measurement and settings on this page will be cleared.")
    )
      return;
    navigate(0);
    Object.assign(resume, { url: "", time: 0 });
    setDemo(!isDemo());
    unlock(0);
    setTone(false);
    setHeard(false);
    setName("");
    resetComparison();
    setLevels([]);
    setDetail(null);
    setCorrelation(null);
    setDecay(null);
    setSettings({ ...defaults });
    setTrims(eqBands.map(() => 0));
    setReused(false);
    // The demo has nothing to set up or measure, so it opens on the result.
    if (isDemo()) {
      setLevels([...demo]);
      setDetail(demoDetail);
      unlock(2);
      navigate(2);
    }
  }
  function acceptBaseline(result: Omit<Awaited<ReturnType<typeof capture>>, "device">, probe: Probe) {
    setBaselineMethod(probe);
    setDemo(false);
    resetComparison();
    setLevels(result.levels);
    setDetail(result.detail);
    setCorrelation(result.correlation);
    setDecay(result.decaySeconds);
    setReused(false);
    if (result.correlation !== null) {
      const entry = {
        levels: result.levels,
        detail: result.detail,
        correlation: result.correlation,
        decaySeconds: result.decaySeconds,
        method: probe,
        date: new Date().toLocaleString(),
      };
      setSaved(entry);
      try {
        localStorage.setItem(savedKey, JSON.stringify(entry));
      } catch {}
    }
  }
  const [calibrationReport, setCalibrationReport] = createSignal("");
  const [calibrationStage, setCalibrationStage] = createSignal("");
  const CalibrationButton = () => (
    <button class="primary small calibrateKey" aria-haspopup="dialog" aria-controls="calibration-preview"
      disabled={!!busy()} onClick={() => calibrationPreview.showModal()}>
      <Radio size={15} /> Auto calibrate
    </button>
  );
  const CalibrationPanel = () => (
    <section class="calibrationPanel" aria-label="Auto calibration"
      hidden={task() !== "calibration" && !calibrationReport() && !(errorAt() === "calibration" && error())}>
      <Show when={task() === "calibration"}>
        <div class="calibrationActions"><button class="secondary" onClick={stop}>Stop</button>
          <span role="status">{calibrationStage()} · {busy()}</span></div>
      </Show>
      <Show when={errorAt() === "calibration" && error()}>
        <p role="alert" class="inlineError">Calibration stopped during “{calibrationStage()}”. {error()}</p>
      </Show>
      <Show when={calibrationReport()}><p class="hint" role="status">{calibrationReport()}</p></Show>
    </section>
  );
  async function autoCalibrate() {
    if (busy()) return;
    stop();
    const active = new AbortController();
    controller = active;
    const config = { ...settings() };
    const mic = device(), speakers = output();
    setCalibrationReport("");
    setError("");
    setErrorAt("");
    setMethod("sweep");
    setTask("calibration");
    setBusy("Opening microphone…");
    try {
      const result = await calibrateRoom(config, async (bands, stage) => {
        active.signal.throwIfAborted();
        setCalibrationStage(stage);
        setTrace([]);
        setTraceOutcome("Recording");
        setBusy("Opening microphone…");
        const recording = await capture(mic, true, speakers, active.signal, setLevel, setBusy, "sweep", bands, recordTrace);
        active.signal.throwIfAborted();
        return recording;
      });
      active.signal.throwIfAborted();
      batch(() => {
        setTraceOutcome("Captured");
        acceptBaseline(result.baseline, "sweep");
        setTrims(eqBands.map(() => 0));
        setSettings({ ...config, algorithm: result.winner?.id ?? config.algorithm });
        if (step() !== 2) {
          setTask("");
          unlock(2);
          navigate(2);
        }
        setApplied(!!result.winner);
        if (result.check) setFollowup({ key: checkKey(), levels: result.check.levels });
        const outcome = result.winner ? result.winner.name + " applied." : "Original selected. No correction showed a repeatable improvement.";
        setCalibrationReport(outcome + " Measured error for " + nameOfTarget(config.target) + " (40 Hz–" + formatLimitHz(config.maxHz) + "): " +
          result.trials.map(t => t.name + " " + t.score.toFixed(2) + " dB").join(" · "));
      });
    } catch (error) {
      if (!active.signal.aborted) {
        setTraceOutcome("Capture failed");
        setErrorAt("calibration");
        setError(error instanceof Error ? error.message : String(error));
      }
    } finally {
      if (controller === active) {
        controller = undefined;
        setBusy("");
        setTask("");
        setLevel(-100);
      }
    }
  }
  const [trace, setTrace] = createSignal<{ seconds: number; db: number }[]>([]);
  function recordTrace(seconds: number, db: number) {
    setTrace(points => [...points, { seconds, db }]);
  }
  const [traceOutcome, setTraceOutcome] = createSignal("Ready");
  function LiveCaptureChart() {
    const sweep = () => method() === "sweep";
    const ticks = () => sweep() ? [sweepStartHz, 100, 1000, sweepEndHz] : [0, 1, 2, 3, probeSeconds];
    const x = (n: number) => sweep() ? Math.log(n / sweepStartHz) / Math.log(sweepEndHz / sweepStartHz) : n / probeSeconds;
    const last = () => trace().at(-1);
    const y = (db: number) => Math.max(0, Math.min(96, -db));
    const points = createMemo(() => trace().map(p => (p.seconds / probeSeconds * 1000).toFixed(2) + "," + y(p.db).toFixed(2)).join(" "));
    const live = () => task() === "calibration" || task() === "sweep";
    const state = () => live() ? (task() === "calibration" ? calibrationStage() : busy()) : traceOutcome();
    return <figure class="captureChart" aria-label="Microphone input level during the test sound">
      <figcaption>
        <div><strong>Microphone trace</strong><span role="status">{state()}</span></div>
        <span class="traceValue" aria-label="Latest input level">{last()?.db.toFixed(1) ?? "—"} <small>dBFS RMS</small></span>
      </figcaption>
      <div class="captureGrid">
        <div class="captureScale" aria-hidden="true"><For each={[0, -24, -48, -72, -96]}>{db =>
          <span style={{ top: (-db / 96 * 100) + "%" }}>{db}</span>}</For></div>
        <div class="captureScreen">
          <svg viewBox="0 0 1000 96" preserveAspectRatio="none" aria-hidden="true">
            <For each={ticks()}>{v => <line x1={x(v)*1000} x2={x(v)*1000} y1="0" y2="96" />}</For>
            <For each={[0,24,48,72,96]}>{v => <line x1="0" x2="1000" y1={v} y2={v}/>}</For>
            <Show when={last()}>{point => <>
              <polygon points={trace()[0].seconds / probeSeconds * 1000 + ",96 " + points() + " " + point().seconds / probeSeconds * 1000 + ",96"} />
              <polyline points={points()} />
            </>}</Show>
          </svg>
          <Show when={last()}>{p => <i class="traceTip" style={{ left: (p().seconds / probeSeconds * 100) + "%", top: (y(p().db) / 96 * 100) + "%" }} />}</Show>
        </div>
        <div class="captureTicks"><For each={ticks()}>{v => <span style={{ left: (100 * x(v)) + "%" }}>{sweep() ? formatLimitHz(v) : v + " s"}</span>}</For></div>
      </div>
    </figure>;
  }
  async function run(kind: "mic" | "tone" | "sweep" | "verify") {
    stop();
    setError("");
    setErrorAt("");
    setTask(kind);
    if (kind === "sweep") { setTrace([]); setTraceOutcome("Recording"); }
    const key = checkKey();
    const active = new AbortController();
    controller = active;
    if (kind === "mic") {
      setName("");
      unlock(0);
    }
    setBusy(kind === "tone" ? "Playing a soft tone…" : "Opening microphone…");
    // ponytail: fixed 3 s guess for a pending permission prompt; no API reports it directly.
    const waiting = setTimeout(() => {
      if (controller === active && busy() === "Opening microphone…")
        setBusy("Waiting for microphone access. Check the prompt in your browser's address bar.");
    }, 3000);
    try {
      if (kind === "tone") {
        await testTone(active.signal, output());
        if (!active.signal.aborted) setTone(true);
      } else {
        const result = await capture(
          device(),
          kind !== "mic",
          output(),
          active.signal,
          setLevel,
          setBusy,
          kind === "verify" ? baselineMethod() : method(),
          kind === "verify" ? filters() : [],
          kind === "sweep" ? recordTrace : undefined,
        );
        if (active.signal.aborted) return;
        if (kind === "mic") {
          setName(result.device || "Default microphone");
          await refresh().catch(() => {});
        } else if (kind === "verify") {
          setFollowup({ key, levels: result.levels });
        } else {
          setTraceOutcome("Captured");
          acceptBaseline(result, method());
          next();
        }
      }
    } catch (e) {
      if (!active.signal.aborted) {
        if (kind === "sweep") setTraceOutcome("Capture failed");
        setErrorAt(kind);
        setError(String(e instanceof Error ? e.message : e).split("\n")[0]);
      }
    } finally {
      clearTimeout(waiting);
      if (controller === active) {
        controller = undefined;
        setBusy("");
        setTask("");
        setLevel(-100);
      }
    }
  }
  // From the demo, a real measurement starts clean at Setup.
  const measureRoom = () => (isDemo() ? mode() : navigate(1));
  function loadFile(file?: File) {
    if (!file) return;
    audio?.pause();
    if (url().startsWith("blob:")) URL.revokeObjectURL(url());
    setFileName(file.name);
    setUrl(URL.createObjectURL(file));
    setError("");
  }
  const track = () => tracks.find((t) => url() === trackUrl(t.file));
  function selectTrack(file: string, keepPlaying = false) {
    if (track()?.file === file) return;
    const continuePlaying = keepPlaying && audio && !audio.paused && !audio.ended;
    audio?.pause();
    if (url().startsWith("blob:")) URL.revokeObjectURL(url());
    setFileName("");
    setError("");
    setUrl(trackUrl(file));
    if (continuePlaying && audio) {
      audio.load();
      playTrack(audio);
    }
  }
  function apply(on: boolean) {
    setApplied(on);
  }
  function exportFile() {
    const profile = Schema.decodeUnknownSync(Profile)({
      version: 2,
      settings: settings(),
      targetLevels: target(),
      peakSweepCorrelation: correlation(),
      decaySeconds: decay(),
      source: isDemo() ? "demo" : "measurement",
      frequenciesHz: levels().map((_, i) => freq(i)),
      levels: levels(),
      detailLevels: detail() ?? undefined,
      filters: filters(),
      measurementMethod: isDemo() ? undefined : baselineMethod(),
      checkedLevels: checkedLevels(),
    });
    const link = document.createElement("a");
    link.href = URL.createObjectURL(
      new Blob([JSON.stringify(profile, null, 2)], {
        type: "application/json",
      }),
    );
    link.download = "roomform-" + profile.source + ".json";
    link.click();
    setNotice("Saved " + link.download);
    setTimeout(() => URL.revokeObjectURL(link.href), 1000);
  }
  const completedChecks = () => Number(Boolean(name())) + Number(heard());
  const ready = () => step() !== 0 || isDemo() || completedChecks() === 2;
  onMount(() => {
    function requireStep(index: number) {
      if (busy() || step() !== index)
        throw Error(
          "Open " + steps[index] + " and finish any running check first.",
        );
    }
    const dispose = registerStudioTools({
      state: () => ({
        step: steps[step()],
        busy: Boolean(busy()),
        response: !levels().length
          ? "none"
          : isDemo()
            ? "example"
            : reused()
              ? "saved measurement"
              : "measurement",
        settings: settings(),
        filters: filters(),
        peakSweepCorrelation: correlation(),
        decaySeconds: decay(),
        track: step() === 2 ? (track()?.file ?? "local file") : null,
        playback: step() === 2 ? (applied() ? "corrected" : "original") : null,
      }),
      openDemo: () => {
        requireStep(0);
        if (levels().length) throw Error("A response is already loaded.");
        mode();
      },
      chooseTarget: (target) => {
        requireStep(2);
        setSettings({ ...settings(), target });
      },
      chooseTrack: (file) => {
        requireStep(2);
        selectTrack(file);
      },
      compare: (corrected) => {
        requireStep(2);
        apply(corrected);
      },
    });
    onCleanup(dispose);
  });
  const source = () =>
    isDemo()
      ? "Example room"
      : reused()
        ? "Saved measurement · " + saved()?.date
        : "Measured " + (saved()?.date ?? "this session");
  const Status = (props: { kind: string }) => (
    <>
      <Show when={task() === props.kind && busy()}>
        <p class="inlineStatus" role="status">
          {busy()} <button class="tertiary small" onClick={stop}>Cancel</button>
        </p>
      </Show>
      <Show when={errorAt() === props.kind && error()}>
        <p class="inlineError" role="alert">{error()}</p>
      </Show>
    </>
  );
  // What actually happened on each step, so the stepper never claims a skipped check.
  const stepNote = (i: number) => {
    if (unlocked() <= i || isDemo() && i === 0) return "";
    if (i === 0) return completedChecks() === 2 ? "" : "Skipped";
    if (i === 1 && isDemo()) return "Example";
    return "";
  };
  const selectedTarget = () => targets.find((t) => t.id === settings().target)!;
  const selectedStyle = () => algorithms.find((a) => a.id === settings().algorithm)!;
  const TargetChoice = (t: (typeof targets)[number], key?: number) => (
    <label class="tuneKey">
      <input type="radio" name="target" aria-keyshortcuts={key ? "Shift+" + key : undefined} value={t.id} checked={settings().target === t.id}
        onChange={() => setSettings({ ...settings(), target: t.id })} />
      <span class="tuneKeyTop"><TargetSpark id={t.id} /><Show when={key}><kbd aria-hidden="true" title={"Shift + " + key}>⇧{key}</kbd></Show></span>
      <strong>{t.name}</strong>
    </label>
  );
  const Meter = () => {
    const active = () => level() > -100;
    const clamped = () => Math.max(-60, Math.min(0, active() ? level() : -60));
    const needleDeg = () => vuGeom.dbToDeg(clamped());
    const statusLabel = () => {
      if (busy() === "Recording the test sound…") return "Recording";
      if (busy() === "Checking microphone input…") return "Listening";
      return "";
    };
    return (
      <section class="meterPanel" classList={{ sweeping: task() === "sweep", live: active() }} aria-label="Input level meter">
        <div class="meterHead">
          <div class="meterLabel">
            <span class="engraved">Input level</span>
            <span class="meterState" role="status">
              <Show when={statusLabel()}><i class="meterLed" aria-hidden="true" />{statusLabel()}</Show>
            </span>
          </div>
          <span class="meterPeak num">
            Peak {peakLevel() > -60 ? "−" + Math.abs(Math.round(peakLevel())) : "—"} <small>dBFS</small>
          </span>
        </div>
        <div class="vuWindow" aria-hidden="true">
          <svg viewBox="0 0 320 182" class="vuDial">
            <For each={vuGeom.zones}>{(z) => <path class={"vuZone " + z.cls} d={z.d} />}</For>
            <path class="vuArc" d={vuGeom.scale} />
            <For each={vuGeom.ticks}>
              {(t) => <line class={"vuTick " + t.kind} classList={{ hot: t.hot }} x1={t.x1} y1={t.y1} x2={t.x2} y2={t.y2} />}
            </For>
            <For each={vuGeom.labels}>
              {(l) => (
                <text class="vuNum" classList={{ hot: l.hot, optional: l.optional }} x={l.x} y={l.y} text-anchor="middle">
                  {l.text}
                </text>
              )}
            </For>
            <For each={vuGeom.zoneLabels}>
              {(l) => (
                <>
                  <path id={l.id} d={l.d} fill="none" />
                  <text class={"vuZoneLabel " + l.cls}>
                    <textPath href={"#" + l.id} startOffset="50%" text-anchor="middle">
                      {l.text}
                    </textPath>
                  </text>
                </>
              )}
            </For>
            <text class="vuValue num" x={vuGeom.cx} y="112" text-anchor="middle">
              {active() ? (level() < 0 ? "−" + Math.abs(Math.round(level())) : Math.round(level())) : "—"}
            </text>
            <text class="vuCaption" x={vuGeom.cx} y="128" text-anchor="middle">dBFS</text>
            <Show when={peakLevel() > -60}>
              <polygon class="vuPeak" points={vuGeom.peakMark(Math.min(0, peakLevel()))} />
            </Show>
            <g class="vuNeedle" style={{ transform: `rotate(${needleDeg().toFixed(1)}deg)` }}>
              <polygon points={vuGeom.needle} />
            </g>
            <circle class="vuPivotOuter" cx={vuGeom.cx} cy={vuGeom.cy} r="9" />
            <circle class="vuPivotInner" cx={vuGeom.cx} cy={vuGeom.cy} r="3.5" />
          </svg>
        </div>
        <Show when={task() === "sweep"}>
          <div class="sweepTrack" aria-hidden="true">
            <div class="sweepFill" />
          </div>
        </Show>
      </section>
    );
  };
  const StepActions = () => (
    <div class="actions">
      <Show when={step() === 0 && !ready() && !busy()}>
        <button class="secondary" onClick={skipStep}>
          <SkipForward size={16} /> Go straight to measurement
        </button>
        <p class="hint actionsHint">
          {!name() ? "Check the microphone" : !tone() ? "Play the test tone" : "Confirm you heard the tone"} to continue.
        </p>
      </Show>
      <Show when={step() === 1 && !busy()}>
        <button class="secondary" onClick={isDemo() ? mode : skipStep}>
          {isDemo() ? <Mic size={16} /> : saved() ? <History size={16} /> : <FlaskConical size={16} />}
          {isDemo() ? "Measure my room instead" : saved() ? "Use saved measurement" : "Try with example data"}
        </button>
      </Show>
      <Show
        when={task() === "sweep"}
        fallback={
          <button
            class="primary"
            data-main
            aria-keyshortcuts="G Control+Enter Meta+Enter"
            disabled={!ready() || !!busy()}
            onClick={() => (step() === 0 ? next() : isDemo() ? skipStep() : void run("sweep"))}
          >
            {step() === 0 ? "Continue" : isDemo() ? "Load example room" : "Start measurement"}
            <kbd class="onAccent" aria-hidden="true">G</kbd>
          </button>
        }
      >
        <p class="inlineStatus" role="status">{busy()}</p>
        <button class="primary" onClick={stop} aria-keyshortcuts="Escape">
          <Square size={14} /> Stop <kbd class="onAccent" aria-hidden="true">Esc</kbd>
        </button>
      </Show>
    </div>
  );
  return (
    <>
      <header>
        <div class="top">
          <div class="brand">
            <AudioLines aria-hidden="true" />
            Roomform
          </div>
          <nav class="stepper" aria-label="Calibration steps">
            <For each={steps}>
              {(s, i) => (
                <button
                  classList={{ active: step() === i(), done: unlocked() > i() }}
                  disabled={i() > unlocked() || !!busy()}
                  aria-current={step() === i() ? "step" : undefined}
                  title={stepNote(i()) === "Skipped" ? "Setup checks skipped" : undefined}
                  aria-label={stepNote(i()) === "Skipped" ? "Setup, checks skipped" : undefined}
                  onClick={() => navigate(i())}
                >
                  <span class="stepNum">
                    <Show when={unlocked() > i() && !stepNote(i()) && step() !== i()} fallback={stepNote(i()) === "Skipped" ? <SkipForward size={12} aria-hidden="true" /> : i() + 1}>
                      <Check size={12} aria-label={"Step " + (i() + 1) + " complete"} />
                    </Show>
                  </span>
                  {s}
                  <Show when={stepNote(i()) === "Example"}>
                    <small>{stepNote(i())}</small>
                  </Show>
                </button>
              )}
            </For>
          </nav>
          <div class="tools">
            <button class="demo" disabled={!!busy()} classList={{ on: isDemo() }} onClick={mode}>
              <FlaskConical size={16} />
              {isDemo() ? "Exit demo" : "Hear an example"}
            </button>
            <button
              class="icon"
              aria-label={dark() ? "Use light theme" : "Use dark theme"}
              title={dark() ? "Use light theme" : "Use dark theme"}
              onClick={toggleTheme}
            >
              {dark() ? <Sun /> : <Moon />}
            </button>
            <button class="icon" aria-label="Open guide and shortcuts" title="Guide and shortcuts (?)" onClick={() => help.showModal()}>
              <CircleHelp />
            </button>
          </div>
        </div>
      </header>
      <main classList={{ wide: step() === 2 }}>
        <Show when={step() < 2}>
          <div class="sessionTitle">
            <h1 tabindex="-1">{titles[step()]}</h1>
            <Show when={step() === 1 && !isDemo()}><CalibrationButton /></Show>
          </div>
          <p class="intro">
            {isDemo()
              ? step() === 0
                ? "Demo mode uses an example room, so no microphone or speaker check is needed."
                : "Demo mode loads an example room instead of playing a test sound."
              : descriptions[step()]}
          </p>
        </Show>
        <Show when={step() === 0 && !isDemo()}>
          <ol class="checks">
            <li classList={{ done: !!name() }}>
              <span class="mark">{name() ? <Check size={14} aria-label="Checked" /> : 1}</span>
              <div>
                <label class="checkTitle" for="mic">Microphone</label>
                <p class="hint">Place it at ear height where you listen. Speak briefly during the check.</p>
                <div class="inputRow">
                  <select
                    id="mic"
                    disabled={!!busy()}
                    value={device()}
                    onChange={(e) => {
                      setDevice(e.currentTarget.value);
                      setName("");
                      unlock(0);
                    }}
                  >
                    <option value="">System default microphone</option>
                    <For each={devices().filter((d) => d.kind === "audioinput" && d.deviceId && d.deviceId !== "default")}>
                      {(d, i) => <option value={d.deviceId}>{d.label || "Microphone " + (i() + 1)}</option>}
                    </For>
                  </select>
                  <button class={name() ? "secondary" : "primary"} disabled={!!busy()} onClick={() => void run("mic")}>
                    <Mic size={16} />
                    {name() ? "Check again" : "Check microphone"}
                  </button>
                </div>
                <Status kind="mic" />
              </div>
            </li>
            <li classList={{ done: heard() }}>
              <span class="mark">{heard() ? <Check size={14} aria-label="Checked" /> : 2}</span>
              <div>
                <h2 class="checkTitle" id="speaker-title">Speakers</h2>
                <p class="hint">
                  {canChooseOutput
                    ? "Set a low volume, play the tone and confirm you heard it."
                    : "Choose speakers in your device's sound settings. Set a low volume, play the tone and confirm you heard it."}
                </p>
                <div class="inputRow">
                  <Show when={canChooseOutput}>
                    <select
                      aria-labelledby="speaker-title"
                      disabled={!!busy()}
                      onChange={(e) => {
                        setOutput(e.currentTarget.value);
                        setTone(false);
                        setHeard(false);
                        setError("");
                        unlock(0);
                      }}
                    >
                      <option value="" selected={!output()}>System default speakers</option>
                      <Show when={output() && !devices().some((d) => d.deviceId === output())}>
                        <option value={output()} selected disabled>Selected speaker unavailable</option>
                      </Show>
                      <For each={devices().filter((d) => d.kind === "audiooutput" && d.deviceId && d.deviceId !== "default")}>
                        {(d, i) => <option value={d.deviceId} selected={output() === d.deviceId}>{d.label || "Speaker " + (i() + 1)}</option>}
                      </For>
                    </select>
                  </Show>
                  <Show
                    when={tone() && !heard()}
                    fallback={
                      <button class={name() && !tone() ? "primary" : "secondary"} disabled={!!busy()} onClick={() => void run("tone")}>
                        <Play size={16} />
                        {tone() ? "Replay tone" : "Play test tone"}
                      </button>
                    }
                  >
                    <button class="secondary" disabled={!!busy()} onClick={() => void run("tone")}>
                      <Play size={16} />Replay
                    </button>
                    <button class="primary" disabled={!!busy()} onClick={() => setHeard(true)}>
                      <Check size={16} />I heard it
                    </button>
                  </Show>
                </div>
                <Status kind="tone" />
              </div>
            </li>
          </ol>
          <Meter />
        </Show>
        <Show when={step() === 0 && isDemo()}>
          <section class="demoPlate" aria-label="Demo session overview">
            <div class="demoPlateHead">
              <span class="demoTag"><FlaskConical size={14} /> Example session</span>            </div>
            <p class="demoPlateNote">
              Hardware checks are bypassed in demo mode. Continue to inspect a typical small-room bass resonance and audition live parametric EQ cuts on music.
            </p>
          </section>
        </Show>
        <Show when={step() === 1 && isDemo()}>
          <section class="demoPlate" aria-label="Example room response preview">
            <div class="demoPlateHead">
              <span class="demoTag"><FlaskConical size={14} /> Example room capture</span>            </div>
            <svg class="demoWave" viewBox="0 0 680 72" width="100%" height="72" preserveAspectRatio="none" aria-hidden="true">
              <line x1="14" x2="666" y1="36" y2="36" class="demoZero" />
              <path d={demoSilhouette} class="demoTrace" />
            </svg>
            <p class="demoPlateNote">
              Narrow room modes at <span class="num">46</span>, <span class="num">92</span>, <span class="num">178</span> and <span class="num">320 Hz</span>, plus a cancellation dip at <span class="num">131 Hz</span> that no EQ can fill.
            </p>
          </section>
        </Show>
        <Show when={step() === 1 && !isDemo()}>
          <CalibrationPanel />
          <div class="probePanel">
          <fieldset class="probes" disabled={!!busy()}>
            <legend>Test sound</legend>
            <For each={Object.entries(probes) as [Probe, (typeof probes)[Probe]][]}>
              {([id, probe]) => (
                <label class="probe">
                  <input type="radio" name="test-sound" value={id} checked={method() === id} onChange={() => { setMethod(id); setTrace([]); setTraceOutcome("Ready"); }} />
                  <span class="probeHead">
                    <strong>{probe.name}</strong>
                    <ProbeGlyph kind={id} />
                  </span>
                </label>
              )}
            </For>
          </fieldset>
          <p class="probeDescription" aria-live="polite">{probeLines[method()]}</p>
          </div>
          <p class="hint">Start at low volume. The test takes four seconds; stay quiet until it ends.</p>
          <Show when={saved()}>
            <p class="hint">Last measured {saved()?.date}.</p>
          </Show>
          <Show when={errorAt() === "sweep" && error()}>
            <p class="inlineError" role="alert">{error()}</p>
          </Show>
          <Meter />
          <LiveCaptureChart />
        </Show>
        <Show when={step() < 2}>
          <StepActions />
        </Show>
        <Show when={step() === 2}>
          <div class="session">
            <div class="sessionIntro">
              <div class="sessionTitle">
                <h1 tabindex="-1">{titles[2]}</h1>
                <CalibrationButton />
                <Show when={!isDemo()}>
                  <button class="tertiary small" disabled={!!busy()} onClick={measureRoom} title="Return to Measure. Your current result stays until a new measurement finishes.">
                    <Radio size={15} /> Measure again
                  </button>
                </Show>
              </div>
              <p class="meta">
                <Show when={isDemo()} fallback={source()}>
                  <span class="badge"><FlaskConical size={13} /> Example room</span>
                </Show>
                <Show when={correlation() !== null}>
                  <span title="How closely the recording matched the test sound, from 0 to 1. Higher is better.">
                    Test match <b class="num">{correlation()?.toFixed(2)}</b>
                  </span>
                </Show>
                <Show when={decay() !== null}>
                  <span title="How long sound takes to fade by 60 dB at your seat. Long times make words run together.">
                    Sound lingers <b class="num">{decay()?.toFixed(2)} s</b>
                  </span>
                </Show>
              </p>
            </div>
          </div>
          <CalibrationPanel />
          <div class="bench">
            <div class="playbackDock" inert={task() === "calibration"} ref={sizePlaybackDock}>
            <section class="player" aria-label="Audio player">
              <button
                id="audition-play"
                class="play"
                classList={{ engaged: playing() }}
                aria-label={playing() ? "Pause" : "Play"}
                aria-keyshortcuts="Space"
                disabled={!url()}
                onClick={togglePlay}
              >
                {playing() ? <Pause size={16} aria-hidden="true" /> : <Play size={16} aria-hidden="true" />}
                <span>{playing() ? "Pause" : "Play"}</span>
                <kbd aria-hidden="true">Space</kbd>
              </button>
              <div class="trackPick">
                <label for="listening-track">Change track</label>
                <select id="listening-track" aria-keyshortcuts="F Shift+F" onChange={(e) => selectTrack(e.currentTarget.value)}>
                  <Show when={fileName() && !track()}>
                    <option value="" selected>{fileName()}</option>
                  </Show>
                  <Show when={picks().length}>
                    <optgroup label="Best for hearing your cuts">
                      <For each={picks()}>
                        {({ track: pick, hz }) => (
                          <option value={pick.file} selected={track()?.file === pick.file}>
                            {pick.title} · {hz < 160 ? "deep beats" : hz < 500 ? "low notes" : "middle notes"}
                          </option>
                        )}
                      </For>
                    </optgroup>
                  </Show>
                  <For each={genres}>
                    {(genre) => (
                      <optgroup label={genre}>
                        <For each={tracks.filter((t) => t.genre === genre && !picks().some((p) => p.track.file === t.file))}>
                          {(t) => <option value={t.file} selected={track()?.file === t.file}>{t.title}</option>}
                        </For>
                      </optgroup>
                    )}
                  </For>
                </select>
              </div>
              <div class="scrubRow">
                <span class="time num">{clock(time())}</span>
                <input
                  class="scrub"
                  type="range"
                  min="0"
                  max={duration() || 1}
                  step="0.1"
                  value={time()}
                  disabled={!duration()}
                  style={{ "--progress": (duration() ? (time() / duration()) * 100 : 0) + "%" }}
                  aria-label="Playback position"
                  aria-valuetext={clock(time()) + " of " + clock(duration())}
                  onInput={(e) => audio && (audio.currentTime = Number(e.currentTarget.value))}
                />
                <span class="time num">{clock(duration())}</span>
              </div>
              <label class="tertiary fileButton" title="Play a file from this device">
                <FileAudio size={16} /> <span class="fileLabel">Your file</span>
                <input type="file" accept="audio/*" onChange={(e) => loadFile(e.currentTarget.files?.[0])} />
              </label>
              <audio
                ref={audio}
                src={url() || undefined}
                preload="metadata"
                onLoadedMetadata={() => {
                  setDuration(audio!.duration || 0);
                  if (resume.url === url() && resume.time) audio!.currentTime = resume.time;
                  resume.time = 0;
                }}
                onTimeUpdate={() => setTime(audio!.currentTime)}
                onEmptied={() => {
                  setTime(0);
                  setDuration(0);
                  setPlaying(false);
                }}
                onPause={() => setPlaying(false)}
                onError={() => {
                  if (url()) setError("This file could not be played. Try a WAV or MP3 file.");
                }}
                onPlay={(event) => void startPlayback(event.currentTarget)}
              />
            </section>
            <section class="audition" aria-label="Sound and setup comparison">
              <div class="auditionOutput">
                <div class="auditionReadout">
                  <p class="auditionStatus" role="status">{audibleStatus()}</p>
                  <a class="chartJump" href="#room-response">View chart</a>
                </div>
                <div class="ab" classList={{ on: applied() }} role="group" aria-label="Compare original and corrected sound">
                  <button aria-pressed={!applied()} aria-keyshortcuts="A D" disabled={!url()} onClick={() => apply(false)}>
                    <i class="abDot before" aria-hidden="true" /> Original <kbd aria-hidden="true">A</kbd>
                  </button>
                  <button aria-pressed={applied()} aria-keyshortcuts="S D" disabled={!url() || !filters().length} onClick={() => apply(true)}>
                    <i class="abDot after" aria-hidden="true" /> Corrected <kbd aria-hidden="true">S</kbd>
                  </button>
                </div>
              </div>
              <div class="auditionMemory">
                <div class="memoryHeading">
                  <h2>Compare setups</h2>
                  <span role="status">{slotNotice() || "Session memory"}</span>
                </div>
                <div class="memorySlots">
                  <For each={["V", "B"]}>{(key, index) => (
                    <div class="memorySlot" classList={{ empty: !slots()[index()] }}>
                      <Show when={slots()[index()]}>
                        <button
                          class="recallSetup"
                          aria-label={"Recall setup " + (index() + 1)}
                          aria-describedby={"setup-summary-" + index()}
                          aria-keyshortcuts={key}
                          aria-pressed={slotMatches(index()) && applied()}
                          title={slotName(index())}
                          disabled={!!busy()}
                          onClick={() => recallSetup(index())}
                        >
                          <span class="slotIndex" aria-hidden="true">0{index() + 1}</span> Recall <kbd aria-hidden="true">{key}</kbd>
                        </button>
                      </Show>
                      <button
                        class="storeSetup"
                        aria-label={(slots()[index()] ? "Replace" : "Store") + " setup " + (index() + 1)}
                        aria-keyshortcuts={"Shift+" + key}
                        title={"Store current settings in setup " + (index() + 1) + " (Shift+" + key + ")"}
                        disabled={!!busy()}
                        onClick={() => storeSetup(index())}
                      >
                        <Show when={!slots()[index()]} fallback="Replace">
                          <span class="slotIndex" aria-hidden="true">0{index() + 1}</span> Store setup <kbd aria-hidden="true">⇧{key}</kbd>
                        </Show>
                      </button>
                      <Show when={slots()[index()]}>
                        <span class="slotSummary" id={"setup-summary-" + index()}>{slotName(index())}</span>
                      </Show>
                    </div>
                  )}</For>
                </div>
              </div>
            </section>
            </div>
            <section class="tuningDeck" aria-label="Listening targets and correction styles">
              <section class="tunePicker" aria-labelledby="tune-target">
                <header><h2 id="tune-target">Target</h2><span class="bankLegend">Shift + 1–4</span></header>
                <div class="tuneOptions">
                  <fieldset class="targetKeys" disabled={!!busy()}>
                    <legend class="visuallyHidden">Listening target</legend>
                    <For each={plainTargets}>{(t, i) => TargetChoice(t, i() + 1)}</For>
                  </fieldset>
                  <details class="tuneDetails" open={curveTargets.some((t) => t.id === settings().target)}>
                    <summary>Published curves</summary>
                    <fieldset class="targetKeys publishedKeys" disabled={!!busy()}>
                      <legend class="visuallyHidden">Published target curves</legend>
                      <For each={curveTargets}>{(t) => TargetChoice(t)}</For>
                    </fieldset>
                  </details>
                  <details class="tuneDetails">
                    <summary>About this target</summary>
                    <p class="tuneNote">{selectedTarget().use}</p>
                    <p class="hint">{selectedTarget().technical} · {selectedTarget().genres}</p>
                    <Show when={selectedTarget()} keyed>{t => "source" in t &&
                      <a class="hint" href={t.source} target="_blank" rel="noreferrer">Curve data source</a>}
                    </Show>
                  </details>
                </div>
              </section>
              <section class="tunePicker" aria-labelledby="tune-style">
                <header><h2 id="tune-style">Correction style</h2></header>
                <div class="tuneOptions">
                  <fieldset class="styleKeys" disabled={!!busy()}>
                    <legend class="visuallyHidden">Correction style</legend>
                    <For each={algorithms}>{(style, i) => {
                      const fits = () => styleResults()[i()];
                      return (
                        <label class="tuneKey">
                          <input type="radio" name="algorithm" value={style.id} checked={settings().algorithm === style.id}
                            aria-keyshortcuts={String(i() + 1)} onChange={() => chooseStyle(style.id)} />
                          <span class="tuneKeyTop"><strong>{style.name}</strong><kbd aria-hidden="true">{i() + 1}</kbd></span>
                          <span class="tuneMeta">{fits().length ? fits().length + (fits().length === 1 ? " cut" : " cuts") + " · " + gain(Math.min(...fits().map(b => b.gain))) : "No cuts"}</span>
                        </label>
                      );
                    }}</For>
                  </fieldset>
                  <details class="tuneDetails">
                    <summary>About this style</summary>
                    <p class="tuneNote">{selectedStyle().use}</p>
                    <p class="hint">{selectedStyle().technical}</p>
                  </details>
                </div>
              </section>
              <div class="tuneUtilities">
              <details class="limitBank" open={limitsOpen()} onToggle={e => setLimitsOpen(e.currentTarget.open)}>
                <summary class="limitStrip">
                  <strong>Correction limits</strong>
                  <span class="limitReadout">
                    <span>Up to {formatLimitHz(settings().maxHz)}</span>
                    <span>Cut −{settings().maxCut} dB</span>
                    <span>{settings().maxBoost ? "Boost +" + settings().maxBoost + " dB" : "Boost off"}</span>
                    <span>Goal ±{settings().flatness} dB</span>
                    <span>{settings().maxBands} bands</span>
                    <span>Q {settings().q || "auto"}</span>
                  </span>
                </summary>
                <fieldset class="limits" disabled={!!busy()}>
                  <legend class="visuallyHidden">Limits</legend>
                  {(() => {
                    const field = <K extends "flatness" | "maxHz" | "maxCut" | "maxBoost" | "q" | "maxBands">(
                      key: K,
                      label: string,
                      options: number[],
                      text: (n: number) => string,
                    ) => (
                      <label>
                        {label}
                        <select value={settings()[key]} onChange={(e) => setSettings({ ...settings(), [key]: Number(e.currentTarget.value) })}>
                          <For each={options}>{(n) => <option value={n} selected={settings()[key] === n}>{text(n)}</option>}</For>
                        </select>
                      </label>
                    );
                    return (
                      <>
                        {field("maxHz", "Correct up to", [160, 250, 500, 1000, 2000, 4000], formatLimitHz)}
                        {field("maxCut", "Maximum cut", [3, 4, 6, 8, 10, 12], (n) => "−" + n + " dB")}
                        {field("flatness", "Flatness goal", [1, 1.5, 2, 3], (n) => n + " dB")}
                        {field("maxBands", "Band limit", [3, 5, 8, 10], String)}
                        {field("maxBoost", "Maximum boost", [0, 1, 2, 3], (n) => n ? "+" + n + " dB" : "Cuts only")}
                        {field("q", "Filter width (Q)", [0, 0.7, 1, 1.4, 2, 3, 4, 6], (n) => n ? String(n) : "Auto")}
                      </>
                    );
                  })()}
                </fieldset>
                <p class="hint">Band limit and boost apply to Auto match. Auto match and Closest match choose their own filter widths.</p>
              </details>
              </div>
            </section>
            <section id="room-response" class="scope" tabindex="-1" aria-label="Room response">
                <Curve
                  levels={levels()}
                  target={target()}
                  checked={checkedLevels()}
                  estimated={estimated()}
                  bands={bands()}
                  applied={applied()}
                  activeBand={activeBand()}
                  onBandHover={setActiveBand}
                  spectrum={spectrum()}
                />
                <p class="cue">
                  {!filters().length
                    ? "No cuts with these settings, so Original and Corrected sound the same."
                    : track()?.cue ?? "Switch between Original and Corrected during the same passage."}
                  <small class="credit">
                      <Show when={track()}>
                        {(t) => (
                          <>
                            {"Music by "}
                            <a href={"https://incompetech.com/music/royalty-free/index.html?isrc=" + t().isrc} target="_blank" rel="noreferrer">Kevin MacLeod</a>
                            {" · "}
                            <a href="https://creativecommons.org/licenses/by/4.0/" target="_blank" rel="noreferrer">CC BY 4.0</a>
                          </>
                        )}
                      </Show>
                  </small>
                </p>
              </section>
              <section class="eq" inert={task() === "calibration"} aria-labelledby="eq-title">
                <div class="eqHead">
                  <div>
                    <h2 id="eq-title">
                      Your EQ settings
                    </h2>
                    <p class="hint">
                      {bands().length
                        ? "Choose the EQ your player has. Largest cut: " + gain(deepest().gain) + " at " + deepest().frequency + " Hz."
                        : "With these settings your room is already close to the target."}
                    </p>
                  </div>
                  <div class="eqActions">
                    <Show when={notice()}>
                      <small role="status">{notice()}</small>
                    </Show>
                    <Show when={filters().length}>
                      <button class="secondary" onClick={copyCuts}>
                        <Copy size={16} /> Copy EQ values
                      </button>
                    </Show>
                    <button class="primary" data-main aria-keyshortcuts="G Control+Enter Meta+Enter" onClick={exportFile}>
                      <Download size={16} /> Export Roomform JSON <kbd class="onAccent" aria-hidden="true">G</kbd>
                    </button>
                  </div>
                </div>
                <div class="setup">
                  <h3 class="setupTitle">Graphic EQ <small>Stereo, car or phone</small></h3>
                    <GraphicEq
                      trims={trims()}
                      rec={recFaders()}
                      applied={applied()}
                      onTrim={(i, db) => setTrims(trims().map((t, j) => (j === i ? db : t)))}
                      onReset={() => setTrims(eqBands.map(() => 0))}
                    />
                </div>
                <div class="setup">
                  <h3 class="setupTitle">Parametric EQ <small>App or plugin</small></h3>
                  <p class="hint">Enter the frequency, gain and Q for each filter in your player. The Roomform JSON file contains your measurement and correction settings.</p>
                <Show when={bands().length}>
                  <div class="filterRack">
                  <CutCurve bands={bands()} trims={trimBands()} activeBand={activeBand()} onBandHover={setActiveBand} />
                  <table class="cutTable" aria-label="Parametric EQ filter settings">
                    <thead>
                      <tr>
                        <th scope="col">Band</th>
                        <th scope="col">Freq <span>Hz</span></th>
                        <th scope="col">Gain <span>dB</span></th>
                        <th scope="col">Q</th>
                      </tr>
                    </thead>
                    <tbody>
                      <For each={bands()}>
                        {(b, i) => (
                          <tr
                            classList={{ active: activeBand() === i() }}
                            onPointerEnter={() => setActiveBand(i())}
                            onPointerLeave={() => setActiveBand(null)}
                            onFocusIn={() => setActiveBand(i())}
                            onFocusOut={() => setActiveBand(null)}
                          >
                            <th scope="row"><span class="bandBadge num">{i() + 1}</span></th>
                            <td>{b.frequency}</td>
                            <td class="cutGain">{gain(b.gain).replace(" dB", "")}</td>
                            <td>{b.q.toFixed(2)}</td>
                          </tr>
                        )}
                      </For>
                    </tbody>
                  </table>
                  </div>
                </Show>
                <Show when={trimBands().length}>
                  <p class="toneLine">
                    <strong>Trims</strong>{" "}
                    {trimBands().map((b) => gain(b.gain) + " at " + (b.frequency >= 1000 ? b.frequency / 1000 + "k" : b.frequency) + " Hz").join(" · ")}
                    <span class="hint"> · your slider changes, included in Copy and Export</span>
                  </p>
                </Show>
                </div>
                <Show when={!isDemo() && bands().length}>
                  <div class="seat">
                    <div class="seatCopy">
                      <div class="seatTitle">
                        <strong>Seat check</strong>
                        <span class="seatTag">With cuts on · Plays immediately</span>
                      </div>
                      <p>
                        {staleCheck()
                          ? "Settings changed since your last seat check. Run it again to verify the updated cuts right away."
                          : checkedLevels()
                            ? "Measured with these cuts active. The green line confirms your room without replacing your baseline."
                            : "Plays the 4-second test right now through these cuts to confirm them at your seat. Keeps your baseline and overlays the green measured line."}
                      </p>
                    </div>
                    <button class="secondary" disabled={!!busy()} onClick={() => void run("verify")}>
                      <Radio size={16} />
                      {checkedLevels() || staleCheck() ? "Check again" : "Run seat check"}
                    </button>
                    <Status kind="verify" />
                  </div>
                </Show>
              </section>
          </div>
          <Show when={isDemo()}>
            <div class="remeasure end" inert={!!busy()}>
              <p class="remeasureDesc">
                This was an example room. To correct yours, start at Setup to check your mic and speakers.
              </p>
              <button class="measureAction" onClick={measureRoom}>
                <Radio size={16} /> Measure my room
              </button>
            </div>
          </Show>
        </Show>
        <Show when={error() && !errorAt()}>
          <div role="alert" class="error">{error()}</div>
        </Show>
        <footer>
          <LockKeyhole size={14} /> Audio stays on this device.
          <button class="tertiary small keysHint" onClick={() => help.showModal()}>
            Keyboard shortcuts <kbd>?</kbd>
          </button>
        </footer>
      </main>
      <dialog id="calibration-preview" ref={calibrationPreview} aria-labelledby="calibration-title">
        <h2 id="calibration-title">Auto calibrate your room</h2>
        <p>Place the microphone at your listening seat. Set a low speaker volume and keep it steady through up to five sweeps.</p>
        <ol class="calibrationSteps">
          <li><strong>Measure Original.</strong> A rising tone records the room with correction off.</li>
          <li><strong>Compare corrections.</strong> Roomform tests up to three settings against your chosen target, {targetName()}.</li>
          <li><strong>Verify the result.</strong> A repeat sweep checks the best improvement. If it doesn’t hold up, Roomform selects Original.</li>
        </ol>
        <p class="hint">Finishing saves a new baseline and clears your stored comparison setups and slider adjustments.</p>
        <div class="calibrationChoices">
          <button class="secondary" autofocus onClick={() => calibrationPreview.close()}>Cancel</button>
          <button class="primary calibrateKey" onClick={() => { calibrationPreview.close(); void autoCalibrate(); }}>Start calibration</button>
        </div>
      </dialog>
      <dialog ref={help} aria-labelledby="guide-title">
        <h2 id="guide-title">Guide</h2>
        <p>
          Place the microphone where you listen and start at low volume. The test measures your speakers, room and
          microphone together. Demo mode shows the same steps with an example room.
        </p>
        <h3>Keyboard</h3>
        <p class="hint">Play a track and press S to hear the correction. Use 1–6 to try different correction styles during the same passage. Store two setups to compare their targets, styles, limits and slider adjustments.</p>
        <dl class="shortcuts">
          <div><dt><kbd>G</kbd></dt><dd>Main action: continue, measure or export</dd></div>
          <div><dt><kbd>⇧</kbd> <kbd>Q</kbd> <kbd>E</kbd></dt><dd>Previous or next step</dd></div>
          <div><dt><kbd>Esc</kbd></dt><dd>Stop a running check</dd></div>
          <div><dt><kbd>Space</kbd></dt><dd>Play or pause</dd></div>
          <div><dt><kbd>A</kbd> <kbd>S</kbd> <kbd>D</kbd></dt><dd>Original, corrected, flip between them</dd></div>
          <div><dt><kbd>V</kbd> <kbd>B</kbd></dt><dd>Recall setup 1 or 2 with correction on</dd></div>
          <div><dt><kbd>⇧ V</kbd> <kbd>⇧ B</kbd></dt><dd>Store current settings in setup 1 or 2</dd></div>
          <div><dt><kbd>L</kbd></dt><dd>Focus the play button. From a closed dropdown, press Esc.</dd></div>
          <div><dt><kbd>Z</kbd> <kbd>X</kbd></dt><dd>Back or forward 5 seconds</dd></div>
          <div><dt><kbd>F</kbd> <kbd>⇧</kbd> <kbd>F</kbd></dt><dd>Next or previous track</dd></div>
          <div><dt><kbd>1</kbd>–<kbd>6</kbd></dt><dd>Choose a correction style</dd></div>
          <div><dt><kbd>Shift</kbd> + <kbd>1</kbd>–<kbd>4</kbd></dt><dd>Choose a target</dd></div>
          <div><dt><kbd>Q</kbd> <kbd>E</kbd></dt><dd>Previous or next sound range on the chart</dd></div>
          <div><dt><kbd>←</kbd> <kbd>→</kbd></dt><dd>Read values when the chart has focus</dd></div>
        </dl>
        <button class="primary" onClick={() => help.close()}>Close</button>
      </dialog>
    </>
  );
}
render(() => <App />, document.getElementById("root")!);
