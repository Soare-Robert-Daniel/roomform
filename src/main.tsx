import { render } from "solid-js/web";
import {
  createMemo,
  createSignal,
  For,
  Show,
  onMount,
  onCleanup,
} from "solid-js";
import { Schema } from "effect";
import {
  AudioLines,
  ArrowRight,
  Check,
  Sun,
  Moon,
  CircleHelp,
  FlaskConical,
  LockKeyhole,
  Mic,
  Play,
  Radio,
  Square,
  Download,
  FileAudio,
} from "lucide-solid";
import { canChooseOutput, capture, testTone, player } from "./audio";
import {
  demo,
  freq,
  optimize,
  Profile,
  defaults,
  targets,
  algorithms,
  targetLevels,
  predicted,
} from "./profile";
import { Curve } from "./Visual";
import "./style.css";

import { probes, type Probe } from "./probe";
import { tracks, listeningPicks } from "./tracks";
import { registerStudioTools } from "./webmcp";
const genres = [...new Set(tracks.map((track) => track.genre))];
const trackUrl = (file: string) => import.meta.env.BASE_URL + "music/" + file;
const steps = ["Connect", "Measure", "Optimize", "Listen", "Results"];
const titles = [
  "Check your setup",
  "Measure your room",
  "Adjust your sound",
  "Compare playback",
  "Export your profile",
];
const descriptions = [
  "Check your microphone and speakers, or skip if you already checked this setup.",
  "Place the microphone at ear height. Keep the room quiet while the test sound plays.",
  "Compare the original sound with the changes suggested for your listening position.",
  "Play a track and switch between original and corrected sound during the same passage.",
  "Take your response curve and filter settings with you.",
];
const savedKey = "roomform-last-measurement-v1";
const Measurement = Schema.Struct({
  levels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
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
function App() {
  const systemTheme = matchMedia("(prefers-color-scheme: dark)");
  const [dark, setDark] = createSignal(systemTheme.matches);
  let customTheme = false;
  function showTheme(value: boolean) {
    setDark(value);
    document.documentElement.dataset.theme = value ? "dark" : "light";
    document
      .querySelector('meta[name="theme-color"]')
      ?.setAttribute("content", value ? "#191b1d" : "#f9f8f4");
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
    [level, setLevel] = createSignal(-100);
  const [levels, setLevels] = createSignal<number[]>([]),
    [settings, setSettings] = createSignal({ ...defaults }),
    [correlation, setCorrelation] = createSignal<number | null>(null);
  const [decay, setDecay] = createSignal<number | null>(null);
  const [saved, setSaved] = createSignal(lastMeasurement());
  const [skippedSetup, setSkippedSetup] = createSignal(false);
  const [reused, setReused] = createSignal(false);
  const [method, setMethod] = createSignal<Probe>("sweep");
  const [baselineMethod, setBaselineMethod] = createSignal<Probe>("sweep");
  const [followup, setFollowup] = createSignal<{ key: string; levels: number[] }>();
  function skipStep() {
    if (step() === 0) {
      setSkippedSetup(completedChecks() !== 2);
      next();
      return;
    }
    setFollowup(undefined);
    const previous = saved();
    if (previous && !isDemo()) {
      setBaselineMethod(previous.method ?? "sweep");
      setLevels([...previous.levels]);
      setCorrelation(previous.correlation);
      setDecay(previous.decaySeconds ?? null);
      setReused(true);
    } else {
      setLevels([...demo]);
      setCorrelation(null);
      setDecay(null);
      setDemo(true);
      setReused(false);
    }
    next();
  }
  const target = createMemo(() => targetLevels(settings().target));
  const bands = createMemo(() => optimize(levels(), target(), settings()));
  const estimated = createMemo(() => predicted(levels(), bands()));
  const picks = createMemo(() => listeningPicks(estimated().map((v, i) => v - levels()[i])));
  const checkKey = () => JSON.stringify([settings(), device(), output()]);
  const checkedLevels = () => followup()?.key === checkKey() ? followup()?.levels : undefined;
  const [url, setUrl] = createSignal(""),
    [fileName, setFileName] = createSignal(""),
    [applied, setApplied] = createSignal(false);
  let controller: AbortController | undefined,
    help!: HTMLDialogElement,
    audio!: HTMLAudioElement,
    playback: ReturnType<typeof player> | undefined;
  const refresh = async () => {
    const list = (await navigator.mediaDevices?.enumerateDevices()) ?? [];
    setDevices(list);
    if (output() && !list.some((item) => item.deviceId === output())) {
      stop();
      setTone(false);
      setHeard(false);
      setError("Your selected speaker is unavailable. Reconnect it or choose another output in Connect.");
    }
  };
  const refreshDevices = () => void refresh().catch(() => {});
  onMount(() => {
    refreshDevices();
    navigator.mediaDevices?.addEventListener("devicechange", refreshDevices);
    window.addEventListener("pagehide", stop);
  });
  function stop() {
    controller?.abort();
    controller = undefined;
    setBusy("");
    setLevel(-100);
    audio?.pause();
  }
  function clearPlayer() {
    audio?.pause();
    void playback?.close();
    playback = undefined;
    if (url().startsWith("blob:")) URL.revokeObjectURL(url());
    setUrl("");
    setFileName("");
    setApplied(false);
  }
  onCleanup(() => {
    stop();
    clearPlayer();
    navigator.mediaDevices?.removeEventListener("devicechange", refreshDevices);
    window.removeEventListener("pagehide", stop);
  });
  function navigate(i: number) {
    if (i === 3 && step() === 3) return;
    stop();
    clearPlayer();
    setError("");
    if (i === 3) setUrl(trackUrl((picks()[0]?.track ?? tracks[0]).file));
    setStep(i);
    window.scrollTo(0, 0);
  }
  function next() {
    const i = step() + 1;
    unlock(Math.max(i, unlocked()));
    navigate(i);
  }
  function mode() {
    navigate(0);
    setDemo(!isDemo());
    unlock(0);
    setTone(false);
    setHeard(false);
    setName("");
    setFollowup(undefined);
    setLevels([]);
    setCorrelation(null);
    setDecay(null);
    setSettings({ ...defaults });
    setReused(false);
    setSkippedSetup(false);
  }
  async function run(kind: "mic" | "tone" | "sweep" | "verify") {
    stop();
    setError("");
    const key = checkKey();
    const active = new AbortController();
    controller = active;
    if (kind === "mic") {
      setName("");
      unlock(0);
    }
    setBusy(kind === "tone" ? "Playing a soft tone…" : "Opening microphone…");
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
          kind === "verify" ? bands() : [],
        );
        if (active.signal.aborted) return;
        if (kind === "mic") {
          setName(result.device || "Default microphone");
          await refresh().catch(() => {});
        } else if (kind === "verify") {
          setFollowup({ key, levels: result.levels });
        } else {
          setBaselineMethod(method());
          setFollowup(undefined);
          setLevels(result.levels);
          setCorrelation(result.correlation);
          setDecay(result.decaySeconds);
          setReused(false);
          if (result.correlation !== null) {
            const entry = {
              levels: result.levels,
              correlation: result.correlation,
              decaySeconds: result.decaySeconds,
              method: method(),
              date: new Date().toLocaleString(),
            };
            setSaved(entry);
            try {
              localStorage.setItem(savedKey, JSON.stringify(entry));
            } catch {}
          }
          next();
        }
      }
    } catch (e) {
      if (!active.signal.aborted)
        setError(String(e instanceof Error ? e.message : e).split("\n")[0]);
    } finally {
      if (controller === active) {
        controller = undefined;
        setBusy("");
        setLevel(-100);
      }
    }
  }
  function openMeasurement() {
    navigate(1);
    setDemo(false);
    setReused(false);
    setFollowup(undefined);
    setLevels([]);
    setCorrelation(null);
    setDecay(null);
    unlock(1);
  }
  function advance() {
    if (step() === 1) {
      openMeasurement();
      void run("sweep");
    } else {
      if (step() === 0) setSkippedSetup(false);
      next();
    }
  }
  function loadFile(file?: File) {
    if (!file) return;
    audio?.pause();
    if (url().startsWith("blob:")) URL.revokeObjectURL(url());
    setFileName(file.name);
    setUrl(URL.createObjectURL(file));
    setError("");
  }
  const track = () => tracks.find((t) => url() === trackUrl(t.file));
  function selectTrack(file: string) {
    audio?.pause();
    if (url().startsWith("blob:")) URL.revokeObjectURL(url());
    setFileName("");
    setError("");
    setUrl(trackUrl(file));
  }
  function apply(on: boolean) {
    setApplied(on);
    playback?.apply(on);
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
      filters: bands(),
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
        filters: bands(),
        peakSweepCorrelation: correlation(),
        decaySeconds: decay(),
        track: step() === 3 ? (track()?.file ?? "local file") : null,
        playback: step() === 3 ? (applied() ? "corrected" : "original") : null,
      }),
      openDemo: () => {
        requireStep(0);
        if (levels().length) throw Error("A response is already loaded.");
        if (!isDemo()) mode();
        next();
        skipStep();
      },
      chooseTarget: (target) => {
        requireStep(2);
        setSettings({ ...settings(), target });
      },
      openListen: () => {
        requireStep(2);
        next();
      },
      chooseTrack: (file) => {
        requireStep(3);
        if (track()?.file !== file) selectTrack(file);
      },
      compare: (corrected) => {
        requireStep(3);
        apply(corrected);
      },
    });
    onCleanup(dispose);
  });
  const StepActions = () => (
<div class="actions">
            <Show
              when={busy()}
              fallback={
                <button
                  class="primary"
                  disabled={!ready()}
                  onClick={() => (step() === 4 ? exportFile() : advance())}
                >
                  {
                    [
                      "Continue to measure",
                      "Measure my room",
                      "Listen to correction",
                      "View results",
                      "Export room profile",
                    ][step()]
                  }
                  {step() === 4 ? (
                    <Download size={16} />
                  ) : (
                    <ArrowRight size={16} />
                  )}
                </button>
              }
            >
              <button class="primary" onClick={stop}>
                <Square size={14} /> Stop
              </button>
              <small role="status">{busy()}</small>
            </Show>
            <Show when={step() === 0 && !ready() && !busy()}>
              <button class="skipAction" onClick={skipStep}>
                Skip setup checks
              </button>
            </Show>
            <Show when={step() >= 2 && (isDemo() || reused())}>
              <button class="secondary" onClick={openMeasurement}>
                Measure my room
              </button>
            </Show>
            <Show when={step() === 1 && isDemo() && !busy()}>
              <button class="skipAction" onClick={skipStep}>
                Load example response
              </button>
            </Show>
            <Show when={step() === 1 && !busy() && !isDemo()}>
              <button class="skipAction" onClick={skipStep}>
                {saved()
                  ? "Skip test · Use saved measurement"
                  : "Skip test · Use example data"}
              </button>
              <Show when={saved()}>
                <p class="savedHint">
                  Last measured {saved()?.date}. Reuse it for the same room and
                  speaker setup.
                </p>
              </Show>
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
          <span class="product">Room correction</span>
          <div class="tools">
            <button class="demo" onClick={mode}>
              <FlaskConical size={16} />
              {isDemo() ? "Exit demo" : "Explore demo"}
            </button>
            <button
              class="icon"
              aria-label={dark() ? "Use light theme" : "Use dark theme"}
              title={dark() ? "Use light theme" : "Use dark theme"}
              onClick={toggleTheme}
            >
              {dark() ? <Sun /> : <Moon />}
            </button>
            <button
              class="icon"
              aria-label="Open studio guide"
              title="Studio guide"
              onClick={() => help.showModal()}
            >
              <CircleHelp />
            </button>
          </div>
        </div>
      </header>
      <main>
        <div class="rail">
          <h2>Calibration</h2>
          <nav aria-label="Calibration steps">
            <For each={steps}>
              {(s, i) => (
                <button
                  classList={{ active: step() === i(), done: unlocked() > i() }}
                  disabled={i() > unlocked() || !!busy()}
                  aria-current={step() === i() ? "step" : undefined}
                  onClick={() => navigate(i())}
                >
                  <span class="stepNum">{i() + 1}</span>
                  <span class="stepLabel">{s}</span>
                  <Show
                    when={
                      unlocked() > i() &&
                      step() !== i() &&
                      !(i() === 0 && skippedSetup()) &&
                      !(i() === 1 && (reused() || isDemo()))
                    }
                  >
                    <Check class="stepCheck" size={14} aria-label="Completed" />
                  </Show>
                </button>
              )}
            </For>
          </nav>
        </div>
        <article>
          <Show when={isDemo()}>
            <div class="demoNote">
              <FlaskConical size={16} />
              Demo · Example data
            </div>
          </Show>
          <h1>{titles[step()]}</h1>
          <p class="intro">
            {isDemo() && step() === 0
              ? "Explore the calibration steps with an example room. No microphone is needed."
              : descriptions[step()]}
          </p>
          <Show when={step() >= 2 && reused()}>
            <p class="savedHint">
              Using your saved measurement from {saved()?.date}.
            </p>
          </Show>
          <Show when={step() === 0}>
            <Show when={!isDemo()}>
              <p class="setupProgress" role="status">
                {completedChecks()} of 2 checks complete
              </p>
            </Show>
            <div class="sectionTitle">
              <span class="checkNumber" classList={{ complete: !!name() }}>
                1
              </span>
              <label for="mic">Check microphone input</label>
            </div>
            <div class="inputRow">
              <select
                id="mic"
                disabled={isDemo() || !!busy()}
                value={device()}
                onChange={(e) => {
                  setDevice(e.currentTarget.value);
                  setName("");
                  unlock(0);
                }}
              >
                <option value="">
                  {isDemo()
                    ? "Example microphone"
                    : "System default microphone"}
                </option>
                <For
                  each={devices().filter(
                    (d) => d.kind === "audioinput" && d.deviceId && d.deviceId !== "default",
                  )}
                >
                  {(d, i) => (
                    <option value={d.deviceId}>
                      {d.label || "Microphone " + (i() + 1)}
                    </option>
                  )}
                </For>
              </select>
              <button
                class={name() ? "secondary" : "primary"}
                disabled={isDemo() || !!busy()}
                onClick={() => void run("mic")}
              >
                {name() ? <Check /> : <Mic />}
                {name() ? "Input checked" : "Check microphone"}
              </button>
            </div>
            <p class="hint">
              Place the microphone at ear height where you listen. Speak briefly
              during the check.
            </p>
          </Show>
          <Show when={step() === 1}>
            <fieldset class="targetChoices" disabled={!!busy()}>
              <legend>Choose a test sound</legend>
              <For each={Object.entries(probes)}>{([id, probe]) => (
                <label class="targetOption">
                  <input type="radio" name="test-sound" value={id} checked={method() === id}
                    onChange={() => setMethod(id as Probe)} />
                  <span><strong>{probe.name}</strong><small>{probe.cue}</small></span>
                </label>
              )}</For>
            </fieldset>
            <p class="hint">Start at low volume. Stay quiet for the four-second test and a moment afterward.</p>
          </Show>
          <Show when={step() === 0 || step() === 1}>
            <section class="instrument" aria-label="Input level meter">
              <div class="readout">
                <span>Microphone level</span>
                <strong>
                  {level() > -100 ? Math.round(level()) : "—"}{" "}
                  <small>dBFS</small>
                </strong>
              </div>
              <div class="meter" aria-hidden="true">
                <For each={Array.from({ length: 48 })}>
                  {(_, i) => (
                    <i classList={{ lit: level() > -60 + (i() * 60) / 48 }} />
                  )}
                </For>
              </div>
              <div class="ruler">
                <span>−60</span>
                <span>−48</span>
                <span>−36</span>
                <span>−24</span>
                <span>−12</span>
                <span>0</span>
              </div>
              <p class="meterNote">
                {isDemo()
                  ? "The meter stays idle in demo mode."
                  : "More bars mean a louder input. If they reach 0, lower the microphone level."}
              </p>
            </section>
          </Show>
          <Show when={step() === 0}>
            <div class="speakerRow">
              <div>
                <div class="sectionTitle">
                  <span class="checkNumber" classList={{ complete: heard() }}>
                    2
                  </span>
                  <h2>Check speaker output</h2>
                </div>
                <Show when={canChooseOutput} fallback={
                  <p class="hint">Choose your speakers in your device’s sound settings.</p>
                }>
                  <select aria-label="Speaker output" disabled={!!busy()}
                    onChange={(e) => {
                      setOutput(e.currentTarget.value);
                      setTone(false);
                      setHeard(false);
                      setError("");
                      unlock(0);
                    }}>
                    <option value="" selected={!output()}>System default speakers</option>
                    <Show when={output() && !devices().some(d => d.deviceId === output())}>
                      <option value={output()} selected disabled>Selected speaker unavailable</option>
                    </Show>
                    <For each={devices().filter(d => d.kind === "audiooutput" && d.deviceId && d.deviceId !== "default")}>
                      {(d, i) => <option value={d.deviceId} selected={output() === d.deviceId}>{d.label || "Speaker " + (i() + 1)}</option>}
                    </For>
                  </select>
                  <p class="hint">Missing a speaker? Run the microphone check to reveal more devices, or choose it in your system sound settings.</p>
                </Show>
                <p class="hint">
                  {heard()
                    ? "You confirmed you heard the tone."
                    : "Start at low volume. Play the tone, then confirm you heard it."}
                </p>
              </div>
              <div class="toneActions">
                <button
                  class={name() && !tone() ? "primary" : "secondary"}
                  disabled={isDemo() || !!busy()}
                  onClick={() => void run("tone")}
                >
                  <Play />
                  {tone() ? "Replay test tone" : "Play test tone"}
                </button>
                <Show when={tone() && !heard()}>
                  <button
                    class="primary"
                    disabled={!!busy()}
                    onClick={() => setHeard(true)}
                  >
                    <Check />I heard the tone
                  </button>
                </Show>
              </div>
            </div>
          </Show>
          <Show when={step() === 2 || step() === 4}>
            <section class="advice" aria-label="Correction summary">
              <h2>{bands().length ? "Suggested correction" : "No cuts suggested"}</h2>
              <p>{bands().length ? ("Turn down " + bands().length + (bands().length === 1 ? " group of notes" : " groups of notes") + " by up to " + Math.max(...bands().map(b => -b.gain)) + " dB.") : "Your current settings leave the sound unchanged."}</p>
              <StepActions />
            </section>
            <Show when={step() === 2}>
              <details class="settingsGroup">
                <summary>Listening target <span>{targets.find(t => t.id === settings().target)?.name}</span></summary>
              <fieldset class="targetChoices" disabled={!!busy()}>
                <legend>How do you like your music?</legend>
                <For each={targets}>
                  {(t) => (
                    <label class="targetOption">
                      <input
                        type="radio"
                        name="target"
                        value={t.id}
                        checked={settings().target === t.id}
                        onChange={() =>
                          setSettings({ ...settings(), target: t.id })
                        }
                      />
                      <span>
                        <strong>{t.name}</strong>
                        <small>{t.technical}</small><small>{t.use}</small>
                      </span>
                    </label>
                  )}
                </For>
              </fieldset>
              <Show when={targets.find(t => t.id === settings().target && "source" in t)} keyed>{preset => {
                return "source" in preset && <a class="hint" href={preset.source} target="_blank" rel="noreferrer">Published curve data</a>;
              }}</Show>
              </details>
            </Show>
            <Curve
              levels={levels()}
              target={target()}
              q={settings().q}
              checked={checkedLevels()}
              estimated={estimated()}
              demo={isDemo()}
            />
            <Show when={step() === 2}>
              <details class="settingsGroup">
                <summary>Correction settings <span>{algorithms.find(a => a.id === settings().algorithm)?.technical} · {settings().maxCut} dB max</span></summary>
              <fieldset class="targetChoices" disabled={!!busy()}>
                <legend>How should Roomform choose the cuts?</legend>
                <For each={algorithms}>{a => (
                  <label class="targetOption">
                    <input type="radio" name="algorithm" value={a.id} checked={settings().algorithm === a.id}
                      onChange={() => setSettings({ ...settings(), algorithm: a.id })} />
                    <span><strong>{a.name}</strong><small>{a.technical}</small><small>{a.use}</small></span>
                  </label>
                )}</For>
              </fieldset>
              <fieldset class="limits" disabled={!!busy()}>
                <legend>Correction settings</legend>
                <label>
                  How much quieter?
                  <select
                    value={settings().maxCut}
                    onChange={(e) =>
                      setSettings({
                        ...settings(),
                        maxCut: Number(e.currentTarget.value),
                      })
                    }
                  >
                    <For each={[1, 2, 3, 4, 5, 6]}>
                      {(n) => <option value={n}>{n} dB</option>}
                    </For>
                  </select>
                  <small>
                    Sets the most one loud spot can be turned down. Start small.
                  </small>
                </label>
                <label>
                  How wide a change? (Q)
                  <select
                    value={settings().q}
                    onChange={(e) =>
                      setSettings({
                        ...settings(),
                        q: Number(e.currentTarget.value),
                      })
                    }
                  >
                    <For each={[0.7, 1, 1.4, 2, 3]}>
                      {(n) => <option value={n}>{n}</option>}
                    </For>
                  </select>
                  <small>
                    A small number turns down nearby notes too. A large number
                    focuses on a smaller group of notes.
                  </small>
                </label>
                <label>
                  How high to adjust?
                  <select
                    value={settings().maxHz}
                    onChange={(e) =>
                      setSettings({
                        ...settings(),
                        maxHz: Number(e.currentTarget.value),
                      })
                    }
                  >
                    <For each={[160, 250, 500, 800]}>
                      {(n) => <option value={n}>{n} Hz</option>}
                    </For>
                  </select>
                  <small>
                    A low number keeps the focus on deep sounds. Raise it to
                    include higher notes.
                  </small>
                </label>
              </fieldset>
              <p class="hint">
                The app can turn down up to three loud spots. Watch the
                estimated line change as you try different settings.
              </p>
              </details>
            </Show>
            <Show when={step() === 2}>
              <section class="rangeNote">
                <h3>Check the correction in your room</h3>
                <Show when={!isDemo() && bands().length} fallback={<p>{isDemo()
                  ? "Measure your own room first to check a correction at your seat."
                  : "These settings leave the sound unchanged. There are no filters to test."}</p>}>
                  <p>Keep the microphone in the same spot and leave the speaker volume where it was. We’ll play the same test with your current settings and add what the microphone hears to the chart.</p>
                  <button class="secondary" disabled={!!busy()} onClick={() => void run("verify")}>
                    <Radio />{checkedLevels() ? "Check again" : "Measure with correction"}
                  </button>
                  <Show when={busy()}><button class="secondary" onClick={stop}><Square size={14} /> Stop test</button><small role="status">{busy()}</small></Show>
                  <Show when={checkedLevels()}><p role="status">The chart now shows both recordings. Short dashes mark the sound with correction.</p></Show>
                </Show>
              </section>
            </Show>
            <details class="settingsGroup">
              <summary>Measurement details <span>Room decay and filter values</span></summary>
            <Show when={correlation() !== null}>
              <p class="hint">
                Test sound match: {correlation()?.toFixed(2)} out of 1. A higher
                number means the microphone heard something closer to the tone
                the speakers played.
              </p>
            </Show>
            <section class="rangeNote">
              <h3>How long sound lingers</h3>
              <Show
                when={decay() !== null && !isDemo()}
                fallback={
                  <p>
                    {isDemo()
                      ? "Measure your room to hear how long sound hangs in the air at your seat."
                      : "The recording could not tell us how quickly the sound faded. Try the test again and keep the room quiet until it finishes."}
                  </p>
                }
              >
                <strong>
                  {decay()?.toFixed(2)} seconds · estimated fade time
                </strong>
                <p>
                  Imagine a clap in an empty hallway. This estimates how long
                  the lingering sound takes to grow much quieter at your seat (a
                  60 dB drop). If it lasts a long time, one word can run into
                  the next.
                </p>
              </Show>
            </section>
            <h2 class="filterTitle">Notes the app turns down</h2>
            <For
              each={bands()}
              fallback={<p>No low notes stood out enough to turn down.</p>}
            >
              {(b) => (
                <div class="band">
                  <strong>{b.frequency} Hz</strong>
                  <span>Q {b.q}</span>
                  <b>{b.gain} dB</b>
                </div>
              )}
            </For>
            </details>
          </Show>
          <Show when={step() === 3}>
            <section class="playbackDock" aria-label="Playback controls">
              <strong class="playingTitle">
                {track()?.title || fileName()}
              </strong>
              <audio
                ref={audio}
                hidden={!url()}
                src={url() || undefined}
                controls
                preload="metadata"
                onError={() => {
                  if (url())
                    setError(
                      "This file could not be played. Try a WAV or MP3 file.",
                    );
                }}
                onPlay={async () => {
                  try {
                    playback ??= player(audio, bands(), output());
                    await playback.resume();
                    playback.apply(applied());
                  } catch (e) {
                    audio.pause();
                    setError(
                      e instanceof Error ? e.message : "Audio playback could not start.",
                    );
                  }
                }}
              />
              <div class="ab">
                <For each={["A · Original", "B · Corrected"]}>
                  {(s, i) => (
                    <button
                      disabled={!url()}
                      aria-pressed={applied() === !!i()}
                      onClick={() => apply(!!i())}
                    >
                      {s}
                    </button>
                  )}
                </For>
              </div>
            </section>
            <Show when={track()}>
              {(t) => <p class="listenCue">{t().cue}</p>}
            </Show>
            <section class="advice">
              <h2>Recommended for this correction</h2>
              <Show when={picks().length} fallback={<p>Your current settings make no cuts. Choose any track below.</p>}>
                <p>These tracks emphasize the notes your correction turns down.</p>
                <div class="trackOptions">
                  <For each={picks()}>{({ track: pick, hz }, i) => (
                    <button class="secondary pick" aria-pressed={track()?.file === pick.file}
                      onClick={() => { if (track()?.file !== pick.file) selectTrack(pick.file); }}>
                      <strong>{i() + 1}. {pick.title}</strong>
                      <small>{hz < 160 ? "Deep beats" : hz < 500 ? "Low notes" : "Middle notes"} around {hz} Hz</small>
                    </button>
                  )}</For>
                </div>
              </Show>
            </section>
            <details class="settingsGroup libraryGroup">
              <summary>Browse all tracks <span>{tracks.length} tracks by genre</span></summary>
            <fieldset class="trackLibrary">
              <legend>Choose a track</legend>
              <For each={genres}>
                {(genre) => (
                  <div class="trackGroup" role="group" aria-label={genre}>
                    <h3>{genre}</h3>
                    <div class="trackOptions">
                      <For each={tracks.filter((t) => t.genre === genre)}>
                        {(t) => (
                          <label class="targetOption">
                            <input
                              type="radio"
                              name="music"
                              value={t.file}
                              checked={track()?.file === t.file}
                              onChange={() => selectTrack(t.file)}
                            />
                            <span>{t.title}</span>
                          </label>
                        )}
                      </For>
                    </div>
                  </div>
                )}
              </For>
            </fieldset>
            </details>
            <Show when={track()}>
              {(t) => (
                <p class="musicCredit">
                  <a
                    href={
                      "https://incompetech.com/music/royalty-free/index.html?isrc=" +
                      t().isrc
                    }
                    target="_blank"
                    rel="noreferrer"
                  >
                    {t().title}
                  </a>{" "}
                  by Kevin MacLeod ·{" "}
                  {t().file.endsWith(".m4a")
                    ? "45-second excerpt with short fades · "
                    : ""}
                  <a
                    href="https://creativecommons.org/licenses/by/4.0/"
                    target="_blank"
                    rel="noreferrer"
                  >
                    CC BY 4.0
                  </a>
                </p>
              )}
            </Show>
            <label class="localTrack">
              <FileAudio />
              <strong>{fileName() || "Choose a music file"}</strong>

              <input
                type="file"
                accept="audio/*"
                aria-label="Choose a music file"
                onChange={(e) => loadFile(e.currentTarget.files?.[0])}
              />
            </label>
          </Show>
          <Show when={error()}>
            <div role="alert" class="error">
              {error()}
            </div>
          </Show>
          <Show when={step() !== 2 && step() !== 4}><StepActions /></Show>
          <footer>
            <LockKeyhole size={14} /> Audio stays on this device.
          </footer>
        </article>
      </main>
      <dialog ref={help} aria-labelledby="guide-title">
        <h2 id="guide-title">Studio guide</h2>
        <p>
          Use your speakers and place your microphone where you listen. Speak
          briefly during the input check. Start at low volume and confirm you
          can hear the test tone before continuing.
        </p>
        <p>
          The test measures your speakers, room, and microphone together. Demo
          mode lets you explore the same steps with example data.
        </p>
        <button class="primary" onClick={() => help.close()}>
          Close guide
        </button>
      </dialog>
    </>
  );
}
render(() => <App />, document.getElementById("root")!);
