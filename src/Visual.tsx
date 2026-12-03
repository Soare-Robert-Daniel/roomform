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
    name: "Bass",
    lo: 40,
    hi: 160,
    high: "Kick drums and bass notes may sound heavy or boomy.",
    low: "Kick drums may lack weight and bass lines may sound thin.",
    cue: "Listen for the weight of kick drums and bass notes.",
  },
  {
    name: "Low mids",
    lo: 160,
    hi: 500,
    high: "Piano chords and voices may sound thick or boxy.",
    low: "Voices and acoustic guitars may lose some body.",
    cue: "Listen for the body of piano chords and voices.",
  },
  {
    name: "Mids",
    lo: 500,
    hi: 2000,
    high: "Vocals and guitars may stand farther forward in the mix.",
    low: "Vocals and guitars may feel farther away.",
    cue: "Listen for how clearly vocals and guitar melodies stand out.",
  },
  {
    name: "Presence",
    lo: 2000,
    hi: 5000,
    high: "Consonants and snare attacks may sound sharp.",
    low: "Consonants and snare attacks may sound soft.",
    cue: "Listen to the attack of a snare and the edges of words.",
  },
  {
    name: "Treble",
    lo: 5000,
    hi: 10241,
    high: "Cymbals and vocal sibilance may sound bright or splashy.",
    low: "Cymbals may lose shimmer and upper harmonics may sound dull.",
    cue: "Listen for shimmer in cymbals and the texture of high notes.",
  },
];
const hz = (f: number) =>
  f >= 1000 ? Number((f / 1000).toFixed(1)) + "k" : String(f);
export function Curve(props: {
  levels: readonly number[];
  target: readonly number[];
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
  });
  const traces = ["measured", "target", "prediction"] as const;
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
          ...[...props.levels, ...props.target, ...props.estimated].map(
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
        <h2>Room response</h2>
        <span>Level (dB) · Frequency (Hz)</span>
      </figcaption>
      <div class="legend" aria-label="Visible curves">
        <For each={traces}>
          {(key) => (
            <button
              type="button"
              class={"trace " + key}
              aria-pressed={lines()[key]}
              onClick={() => setLines({ ...lines(), [key]: !lines()[key] })}
            >
              <i aria-hidden="true" />
              {key === "prediction"
                ? "Predicted EQ"
                : key === "target"
                  ? "Target"
                  : props.demo
                    ? "Example"
                    : "Measured"}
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
                {width() < 440
                  ? ["Bass", "Low mid", "Mids", "Pres.", "Treble"][i()]
                  : r.name}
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
      </svg>
      <p class="rangePrompt">
        Select a frequency range to see what to listen for.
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
        <strong>
          {hz(range().lo)}–{hz(range().hi)} Hz · {Math.abs(diff()).toFixed(1)}{" "}
          dB {diff() >= 0 ? "above" : "below"} target on average
        </strong>
        <p>
          {diff() >= 2
            ? range().high
            : diff() <= -2
              ? range().low
              : "Close to target in this range. " + range().cue}
        </p>
        <p class="deltaNote">
          {Math.abs(predictedChange()) < 0.05
            ? "The current filters leave this range essentially unchanged."
            : "With Q " +
              props.q +
              ", EQ lowers this range by " +
              Math.abs(predictedChange()).toFixed(1) +
              " dB on average."}
        </p>
      </div>
    </figure>
  );
}
