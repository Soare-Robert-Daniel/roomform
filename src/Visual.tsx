import {
  createMemo,
  createSignal,
  For,
  Show,
  onMount,
  onCleanup,
} from "solid-js";
import { freq } from "./profile";

const ranges = [
  {
    name: "Deep thumps",
    short: "Thump",
    lo: 40,
    hi: 160,
    high: "The low thump of a drum may cover up the next beat.",
    low: "You may hear the click of a drumstick more clearly than the low thump that follows.",
    cue: "Tap your foot along with the low drumbeat in a song.",
  },
  {
    name: "Low hums",
    short: "Hum",
    lo: 160,
    hi: 500,
    high: "The low hum in a deep voice may stand out more than the words.",
    low: "A deep voice may sound smaller, as if you were hearing it through a phone.",
    cue: "Hum a low note with your mouth closed. Listen for that same sound underneath a singer’s words.",
  },
  {
    name: "Sing-along notes",
    short: "Tune",
    lo: 500,
    hi: 2000,
    high: "The tune a singer carries may stand out over the rest of the song.",
    low: "A singer’s tune may be harder to pick out behind the instruments.",
    cue: "Pick a familiar chorus. Listen for the part of the singer’s voice you would sing along with.",
  },
  {
    name: "Claps and taps",
    short: "Clap",
    lo: 2000,
    hi: 5000,
    high: "The first crack of a handclap may jump out over the music.",
    low: "A handclap may sound more like a soft pat.",
    cue: "Listen for the sharp start of a handclap or the tap of a stick on a drum.",
  },
  {
    name: "Hiss and sparkle",
    short: "Hiss",
    lo: 5000,
    hi: 10241,
    high: "The “s” in a word like “sun” may hiss loudly, or a shaken tambourine may sound piercing.",
    low: "A shaker may sound muffled, as if someone had wrapped it in cloth.",
    cue: "Say “sun” slowly. Listen for that airy “sss” sound in a voice or a shaking tambourine.",
  },
];
const hz = (f: number) =>
  f >= 1000 ? Number((f / 1000).toFixed(1)) + "k" : String(f);
export function Curve(props: {
  levels: readonly number[];
  target: readonly number[];
  checked?: readonly number[];
  estimated: readonly number[];
  demo: boolean;
  q: number;
}) {
  let figure!: HTMLElement;
  const [width, setWidth] = createSignal(600);
  onMount(() => {
    const observer = new ResizeObserver(([entry]) =>
      setWidth(Math.max(220, entry.contentRect.width)),
    );
    observer.observe(figure);
    onCleanup(() => observer.disconnect());
  });
  const summary = createMemo(() =>
    ranges.map((range) => {
      const differences = props.levels.flatMap((v, i) =>
        freq(i) >= range.lo && freq(i) < range.hi ? [v - props.target[i]] : [],
      );
      return differences.reduce((a, b) => a + b, 0) / differences.length;
    }),
  );
  const [choice, choose] = createSignal<number | null>(null);
  const selected = () =>
    choice() ??
    summary().reduce(
      (best, v, i, all) => (Math.abs(v) > Math.abs(all[best]) ? i : best),
      0,
    );
  const [lines, setLines] = createSignal({
    measured: true,
    target: true,
    prediction: true,
    checked: true,
  });
  const traces = ["measured", "target", "prediction", "checked"] as const;
  const predictedChange = createMemo(() => {
    const r = ranges[selected()];
    const shifts = props.estimated.flatMap((v, i) =>
      freq(i) >= r.lo && freq(i) < r.hi ? [v - props.levels[i]] : [],
    );
    return shifts.reduce((sum, v) => sum + v, 0) / shifts.length;
  });
  const range = () => ranges[selected()],
    diff = () => summary()[selected()];
  const limit = () =>
    Math.max(
      6,
      Math.ceil(
        Math.max(
          ...[...props.levels, ...props.target, ...props.estimated, ...(props.checked ?? [])].map(
            Math.abs,
          ),
        ) / 6,
      ) * 6,
    );
  const x = (f: number) => 34 + (Math.log2(f / 40) / 8) * (width() - 52);
  const y = (db: number) => 91 - (db / limit()) * 76;
  const path = (values: readonly number[]) =>
    values.map((v, i) => (i ? "L" : "M") + x(freq(i)) + " " + y(v)).join(" ");
  return (
    <figure class="responsePlot" ref={figure}>
      <figcaption>
        <h2>How your room sounds</h2>
        <span>Low sounds on the left · High sounds on the right</span>
      </figcaption>
      <div class="legend" aria-label="Visible curves">
        <For each={traces.filter(key => key !== "checked" || props.checked)}>
          {(key) => (
            <button
              type="button"
              class={"trace " + key}
              aria-pressed={lines()[key]}
              onClick={() => setLines({ ...lines(), [key]: !lines()[key] })}
            >
              <i aria-hidden="true" />
              {key === "checked" ? "After changes (measured)" : key === "prediction"
                ? "After changes (estimate)"
                : key === "target"
                  ? "Your goal"
                  : props.demo
                    ? "Example"
                    : "Before changes"}
            </button>
          )}
        </For>
      </div>
      <svg
        role="img"
        aria-label="Room response by frequency range. Use the range buttons below to explore the chart."
        width="100%"
        height="210"
        viewBox={"0 0 " + width() + " 210"}
      >
        <For each={ranges}>
          {(r, i) => (
            <g class="plotRegion" onClick={() => choose(i())}>
              <rect
                x={x(r.lo)}
                width={x(Math.min(r.hi, 10240)) - x(r.lo)}
                y="12"
                height="156"
                fill={"var(--region-" + i() + ")"}
              />
              <text
                class="bandLabel"
                x={(x(r.lo) + x(Math.min(r.hi, 10240))) / 2}
                y="9"
                text-anchor="middle"
              >
                {r.short}
              </text>
              <rect
                x={x(r.lo) + 1}
                width={x(Math.min(r.hi, 10240)) - x(r.lo) - 2}
                y="165"
                height={selected() === i() ? 4 : 1}
                fill={selected() === i() ? "var(--ink)" : "var(--muted)"}
              />
            </g>
          )}
        </For>
        <For each={[-1, -0.5, 0, 0.5, 1]}>
          {(part) => (
            <>
              <line
                x1="34"
                x2={width() - 18}
                y1={y(part * limit())}
                y2={y(part * limit())}
                stroke="var(--line)"
              />
              <text x="27" y={y(part * limit()) + 4} text-anchor="end">
                {part * limit()}
              </text>
            </>
          )}
        </For>
        <For each={[40, 160, 640, 2560, 10240]}>
          {(f) => (
            <text x={x(f)} y="188" text-anchor="middle">
              {hz(f)}
            </text>
          )}
        </For>
        <Show when={lines().measured}>
          <path class="measured" d={path(props.levels)} />
        </Show>
        <Show when={lines().target}>
          <path class="target" d={path(props.target)} />
        </Show>
        <Show when={lines().prediction}>
          <path class="prediction" d={path(props.estimated)} />
        </Show>
        <Show when={lines().checked && props.checked}>{values =>
          <path class="checked" d={path(values())} />
        }</Show>
      </svg>
      <p class="rangePrompt">
        Choose a sound you recognize. Each one is an example of sounds in that
        part of the chart.
      </p>
      <div class="rangePick" aria-label="Inspect frequency range">
        <For each={ranges}>
          {(r, i) => (
            <button
              aria-pressed={selected() === i()}
              onClick={() => choose(i())}
            >
              {r.name}
            </button>
          )}
        </For>
      </div>
      <div class="rangeNote">
        <h3>{range().name}</h3>
        <p>
          {diff() >= 2
            ? range().high
            : diff() <= -2
              ? range().low
              : range().cue}
        </p>
        <p class="deltaNote">
          {Math.abs(diff()) < 2
            ? "These sounds are close to the balance you chose."
            : diff() > 0
              ? "These sounds are stronger than the balance you chose."
              : "These sounds are softer than the balance you chose."}{" "}
          {Math.abs(predictedChange()) < 0.05
            ? "Your settings leave them at about the same level."
            : "Your settings should make them quieter."}
        </p>
        <details class="bandDetails">
          <summary>See the numbers</summary>
          <p>
            {hz(range().lo)}–{hz(range().hi)} Hz · {Math.abs(diff()).toFixed(1)}{" "}
            dB {diff() >= 0 ? "above" : "below"} your goal on average. Estimated
            change: {predictedChange().toFixed(1)} dB at Q {props.q}.
          </p>
        </details>
      </div>
    </figure>
  );
}
