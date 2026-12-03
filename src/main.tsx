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
import { capture, testTone, player } from "./audio";
import {
  demo,
  freq,
  optimize,
  Profile,
  defaults,
  targets,
  targetLevels,
  predicted,
} from "./profile";
import { Curve } from "./Visual";
import "./style.css";

const tracks = [
  {
    file: "local-forecast",
    title: "Local Forecast",
    cue: "Follow the bass line under the piano. Does each note have a distinct attack?",
    isrc: "USUAN1300010",
  },
  {
    file: "carefree",
    title: "Carefree",
    cue: "Listen for the body of the ukulele and the short, bright marimba notes.",
    isrc: "USUAN1400037",
  },
];
const trackUrl = (file: string) =>
  import.meta.env.BASE_URL + "music/" + file + ".mp3";
const steps = ["Connect", "Measure", "Optimize", "Listen", "Results"];
const titles = [
  "Check your setup",
  "Measure your room",
  "Review your EQ",
  "Compare playback",
  "Export your profile",
];
const descriptions = [
  "Check your microphone and speakers, or skip if you already checked this setup.",
  "Place the microphone at ear height. Keep the room quiet while the sweep plays.",
  "Choose the balance you want, then compare it with your room response.",
  "Play a track and switch between original and corrected sound during the same passage.",
  "Take your response curve and filter settings with you.",
];
const savedKey = "roomform-last-measurement-v1";
const Measurement = Schema.Struct({
  levels: Schema.Array(Schema.Finite).pipe(Schema.itemsCount(81)),
  correlation: Schema.Finite.pipe(Schema.between(0, 1)),
  date: Schema.String,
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
  function skipStep() {
    if (step() === 0) {
      setSkippedSetup(completedChecks() !== 2);
      next();
      return;
    }
    const previous = saved();
    if (previous && !isDemo()) {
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
  const [url, setUrl] = createSignal(""),
    [fileName, setFileName] = createSignal(""),
    [applied, setApplied] = createSignal(false);
  let controller: AbortController | undefined,
    help!: HTMLDialogElement,
    audio!: HTMLAudioElement,
    playback: ReturnType<typeof player> | undefined;
  const refresh = async () =>
    setDevices(
      ((await navigator.mediaDevices?.enumerateDevices()) ?? []).filter(
        (d) => d.kind === "audioinput",
      ),
    );
  onMount(() => {
    void refresh().catch(() => {});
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
    window.removeEventListener("pagehide", stop);
  });
  function navigate(i: number) {
    if (i === 3 && step() === 3) return;
    stop();
    clearPlayer();
    setError("");
    if (i === 3) setUrl(trackUrl(tracks[0].file));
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
    setLevels([]);
    setCorrelation(null);
    setDecay(null);
    setSettings({ ...defaults });
    setReused(false);
    setSkippedSetup(false);
  }
  async function run(kind: "mic" | "tone" | "sweep") {
    stop();
    setError("");
    const active = new AbortController();
    controller = active;
    if (kind === "mic") {
      setName("");
      unlock(0);
    }
    setBusy(kind === "tone" ? "Playing a soft tone…" : "Opening microphone…");
    try {
      if (kind === "tone") {
        await testTone(active.signal);
        if (!active.signal.aborted) setTone(true);
      } else {
        const result = await capture(
          device(),
          kind === "sweep",
          active.signal,
          setLevel,
          setBusy,
        );
        if (active.signal.aborted) return;
        if (kind === "mic") {
          setName(result.device || "Default microphone");
          await refresh().catch(() => {});
        } else {
          setLevels(result.levels);
          setCorrelation(result.correlation);
          setDecay(result.decaySeconds);
          setReused(false);
          if (result.correlation !== null) {
            const entry = {
              levels: result.levels,
              correlation: result.correlation,
              decaySeconds: result.decaySeconds,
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
    setLevels([]);
    setCorrelation(null);
    setDecay(null);
    unlock(1);
  }
  function advance() {
    if(step()===1){
      openMeasurement();
      void run("sweep");
    } else {
      if(step()===0)setSkippedSetup(false);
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
                    (d) => d.deviceId && d.deviceId !== "default",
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
                  : "During a check or sweep, more bars mean a stronger microphone signal. If the bars reach 0, lower the microphone input level to avoid distortion."}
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
          <Show when={step() === 1}>
            <div class="sweepSpec">
              <Radio />
              <div>
                <strong>
                  Room sound test
                </strong>
                <small>
                  Turn your speakers down. A tone slides from low to high for four seconds. Stay quiet for a moment afterward so the microphone can hear the sound fade.
                </small>
              </div>
            </div>
          </Show>
          <Show when={step() === 2 || step() === 4}>
            <Show when={step() === 2}>
              <fieldset class="targetChoices">
                <legend>Target curve</legend>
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
                        <small>{t.use}</small>
                      </span>
                    </label>
                  )}
                </For>
              </fieldset>
              <fieldset class="limits">
                <legend>Correction settings</legend>
                <label>
                  Max. cut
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
                  <small>Limits how much each peak can be turned down.</small>
                </label>
                <label>
                  Filter width (Q)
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
                    Lower Q spreads the cut. Higher Q focuses it around one
                    peak.
                  </small>
                </label>
                <label>
                  Max. frequency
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
                    Only peaks centered at or below this frequency can get a
                    filter.
                  </small>
                </label>
              </fieldset>
              <p class="hint">
                The prediction updates as you adjust up to three cuts. Dips are
                left alone.
              </p>
            </Show>
            <Curve
              levels={levels()}
              target={target()}
              q={settings().q}
              estimated={estimated()}
              demo={isDemo()}
            />
            <Show when={correlation() !== null}>
              <p class="hint">
                Peak sweep correlation: {correlation()?.toFixed(2)} / 1.00. A
                higher value means the microphone picked up a closer match to
                the original sweep. This describes the recording quality and
                stays fixed when you adjust EQ.
              </p>
            </Show>
            <section class="rangeNote">
              <h3>How long sound lingers</h3>
              <Show
                when={decay() !== null && !isDemo()}
                fallback={
                  <p>
                    {isDemo()
                      ? "Run a room sweep to estimate reverberation at your seat."
                      : "No reliable decay estimate is available. If you repeat the sweep, keep the room quiet until it finishes."}
                  </p>
                }
              >
                <strong>
                  {decay()?.toFixed(2)} seconds · estimated midrange decay
                </strong>
                <p>
                  This estimates how long reflected sound takes to fade by 60 dB
                  at your seat. Longer tails can let one syllable or drum hit
                  overlap the next. A distinct repeated sound is a separate
                  echo.
                </p>
              </Show>
            </section>
            <h2 class="filterTitle">EQ filters</h2>
            <For
              each={bands()}
              fallback={<p>No bass peaks met the correction threshold.</p>}
            >
              {(b) => (
                <div class="band">
                  <strong>{b.frequency} Hz</strong>
                  <span>Q {b.q}</span>
                  <b>{b.gain} dB</b>
                </div>
              )}
            </For>
          </Show>
          <Show when={step() === 3}>
            <label class="controlLabel" for="music">
              Listening track
            </label>
            <select
              id="music"
              value={track()?.file ?? ""}
              onChange={(e) => selectTrack(e.currentTarget.value)}
            >
              <Show when={fileName()}>
                <option value="">{fileName()}</option>
              </Show>
              <For each={tracks}>
                {(t) => (
                  <option value={t.file}>{t.title} · Kevin MacLeod</option>
                )}
              </For>
            </select>
            <Show when={track()}>
              {(t) => <p class="listenCue">{t().cue}</p>}
            </Show>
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
                  playback ??= player(audio, bands());
                  await playback.resume();
                  playback.apply(applied());
                } catch {
                  audio.pause();
                  setError("Audio playback could not start. Try another file.");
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
            <Show when={step()>=2 && (isDemo() || reused())}>
              <button class="secondary" onClick={openMeasurement}>Measure my room</button>
            </Show>
            <Show when={step()===1 && isDemo() && !busy()}>
              <button class="skipAction" onClick={skipStep}>Load example response</button>
            </Show>
            <Show when={step() === 1 && !busy() && !isDemo()}>
              <button class="skipAction" onClick={skipStep}>
                {saved() ? "Skip sweep · Use saved measurement" : "Skip sweep · Use example data"}
              </button>
              <Show when={saved()}>
                <p class="savedHint">
                  Last measured {saved()?.date}. Reuse it for the same room and speaker setup.
                </p>
              </Show>
            </Show>
          </div>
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
          The sweep measures your speakers, room, and microphone together. Demo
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
