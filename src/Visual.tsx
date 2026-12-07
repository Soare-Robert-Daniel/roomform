import {
  createMemo,
  createSignal,
  For,
  Show,
  onMount,
  onCleanup,
} from "solid-js";
import { bandResponse, freq, type Band } from "./profile";

const ranges = [
  {
    name: "Bass",
    short: "Bass",
    lo: 40,
    hi: 160,
    high: "The low thump of a drum may cover up the next beat.",
    low: "You may hear the click of a drumstick more clearly than the low thump that follows.",
    cue: "Tap your foot along with the low drumbeat in a song.",
  },
  {
    name: "Low mids",
    short: "Low mid",
    lo: 160,
    hi: 500,
    high: "The low hum in a deep voice may stand out more than the words.",
    low: "A deep voice may sound smaller, as if you were hearing it through a phone.",
    cue: "Hum a low note with your mouth closed. Listen for that same sound underneath a singer’s words.",
  },
  {
    name: "Mids",
    short: "Mid",
    lo: 500,
    hi: 2000,
    high: "The tune a singer carries may stand out over the rest of the song.",
    low: "A singer’s tune may be harder to pick out behind the instruments.",
    cue: "Pick a familiar chorus. Listen for the part of the singer’s voice you would sing along with.",
  },
  {
    name: "Upper mids",
    short: "High mid",
    lo: 2000,
    hi: 5000,
    high: "The first crack of a handclap may jump out over the music.",
    low: "A handclap may sound more like a soft pat.",
    cue: "Listen for the sharp start of a handclap or the tap of a stick on a drum.",
  },
  {
    name: "Treble",
    short: "Treble",
    lo: 5000,
    hi: 10241,
    high: "The “s” in a word like “sun” may hiss loudly, or a shaken tambourine may sound piercing.",
    low: "A shaker may sound muffled, as if someone had wrapped it in cloth.",
    cue: "Say “sun” slowly. Listen for that airy “sss” sound in a voice or a shaking tambourine.",
  },
];
const hz = (f: number) =>
  f >= 1000 ? Number((f / 1000).toFixed(1)) + "k" : String(f);
const signed = (v: number) =>
  Math.abs(v) < 0.05 ? "0.0" : (v > 0 ? "+" : "−") + Math.abs(v).toFixed(1);
function sampleAt(values: readonly number[], f: number) {
  const idx = Math.max(0, Math.min(80, 10 * Math.log2(f / 40)));
  const lo = Math.floor(idx),
    hi = Math.min(80, Math.ceil(idx));
  return values[lo] + (values[hi] - values[lo]) * (idx - lo);
}

export function Curve(props: {
  levels: readonly number[];
  target: readonly number[];
  checked?: readonly number[];
  estimated: readonly number[];
  bands?: readonly Band[];
  applied?: boolean;
  activeBand?: number | null;
  onBandHover?: (index: number | null) => void;
  spectrum?: readonly number[] | null;
}) {
  let screen!: HTMLDivElement;
  const [width, setWidth] = createSignal(600);
  onMount(() => {
    const observer = new ResizeObserver(([entry]) =>
      setWidth(Math.max(220, entry.contentRect.width)),
    );
    observer.observe(screen);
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
  const [choice, setChoice] = createSignal<number | null>(null);
  // Q/E step through the sound ranges (left-hand map, see main.tsx).
  onMount(() => {
    const keys = (e: KeyboardEvent) => {
      if (e.metaKey || e.ctrlKey || e.altKey || e.shiftKey) return;
      if ((e.target as HTMLElement).closest("input:not([type=radio]):not([type=range]), select, textarea, dialog")) return;
      const key = e.key.toLowerCase();
      if (key === "q" || key === "e")
        setChoice((selected() + (key === "e" ? 1 : ranges.length - 1)) % ranges.length);
    };
    window.addEventListener("keydown", keys);
    onCleanup(() => window.removeEventListener("keydown", keys));
  });
  // Arrow keys move the readout when the chart has focus.
  const step = (e: KeyboardEvent) => {
    const moves: Record<string, number> = { ArrowLeft: -1, ArrowRight: 1, PageDown: -10, PageUp: 10 };
    if (e.key === "Home") setHover(0);
    else if (e.key === "End") setHover(80);
    else if (e.key in moves) setHover(Math.min(80, Math.max(0, (hover() ?? 0) + moves[e.key])));
    else if (e.key === "Escape") setHover(null);
    else return;
    e.preventDefault();
  };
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
  // A seat check replaces the estimate: once measured, the guess is no longer shown.
  const traces = () =>
    (["measured", "target", "prediction", "checked"] as const).filter((key) =>
      props.checked ? key !== "prediction" : key !== "checked",
    );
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
  const left = 34,
    right = 14,
    top = 12,
    height = 224;
  const x = (f: number) => left + (Math.log2(f / 40) / 8) * (width() - left - right);
  const y = (db: number) => top + ((limit() - db) / (2 * limit())) * (height - top - 28);
  // Hover readout: nearest of the 81 measured points, one value per visible line.
  const [hover, setHover] = createSignal<number | null>(null);
  const point = (e: PointerEvent) => {
    const box = (e.currentTarget as SVGSVGElement).getBoundingClientRect();
    const px = ((e.clientX - box.left) / box.width) * width();
    const i = Math.round(((px - left) / (width() - left - right)) * 80);
    setHover(i < 0 || i > 80 ? null : i);
  };
  // Use 80 Hz as a stable starting example, then follow the graph readout.
  const exampleIndex = () => hover() ?? 10;
  const distanceFromTarget = (values: readonly number[]) => {
    const i = exampleIndex();
    const delta = values[i] - props.target[i];
    return Math.abs(delta) < 0.05
      ? "on target"
      : Math.abs(delta).toFixed(1) + " dB " + (delta > 0 ? "above" : "below") + " target";
  };
  const names = {
    measured: "Before",
    target: "Target",
    prediction: "After (estimate)",
    checked: "After (measured)",
  } as const;
  const series = () => ({
    measured: props.levels,
    target: props.target,
    prediction: props.estimated,
    checked: props.checked,
  });
  const path = (values: readonly number[]) =>
    values.map((v, i) => (i ? "L" : "M") + x(freq(i)).toFixed(1) + " " + y(v).toFixed(1)).join(" ");
  const snap = (v: number) => Math.round(v) + 0.5;
  const bottom = () => y(-limit());
  const topY = () => y(limit());
  const zeroY = () => y(0);

  // Real-time playback FFT silhouette anchored to the bottom of the scope grid.
  const spectrumPath = () => {
    const bins = props.spectrum;
    if (!bins || bins.length !== 81) return "";
    const floor = bottom();
    const span = (floor - topY()) * 0.74;
    const pts = bins.map(
      (v, i) => x(freq(i)).toFixed(1) + " " + (floor - v * span).toFixed(1),
    );
    return `M${x(40).toFixed(1)} ${floor.toFixed(1)} L${pts.join(" L")} L${x(10240).toFixed(1)} ${floor.toFixed(1)} Z`;
  };
  const spectrumLine = () => {
    const bins = props.spectrum;
    if (!bins || bins.length !== 81) return "";
    const floor = bottom();
    const span = (floor - topY()) * 0.74;
    return bins
      .map((v, i) => (i ? "L" : "M") + x(freq(i)).toFixed(1) + " " + (floor - v * span).toFixed(1))
      .join(" ");
  };

  const inspectedBand = () => {
    const idx = props.activeBand;
    if (idx === null || idx === undefined || !props.bands?.[idx]) return null;
    return { index: idx, band: props.bands[idx] };
  };

  const selectRangeForFreq = (f: number) => {
    const idx = ranges.findIndex((r) => f >= r.lo && f < r.hi);
    if (idx >= 0) setChoice(idx);
  };

  return (
    <figure class="responsePlot" classList={{ corrected: !!props.applied }}>
      <div class="scopeHead">
        <h2 class="scopeTitle">Room response</h2>
        <div class="legend" aria-label="Visible curves">
          <For each={traces()}>
            {(key) => (
              <button
                type="button"
                class={"trace " + key}
                aria-pressed={lines()[key]}
                onClick={() => setLines({ ...lines(), [key]: !lines()[key] })}
              >
                <i aria-hidden="true" />
                {names[key]}
              </button>
            )}
          </For>
        </div>
        <p class="readout" aria-live="polite">
          <Show
            when={inspectedBand()}
            fallback={
              <Show
                when={hover() !== null}
                fallback={
                  <>
                    <b class="num">{hz(range().lo)}–{hz(range().hi)} Hz</b>
                    <span><b class="num">{signed(diff())} dB</b> vs target</span>
                    <span>Cuts <b class="num">{signed(predictedChange())} dB</b></span>
                  </>
                }
              >
                <b class="num">{Math.round(freq(hover()!))} Hz</b>
                <For each={traces().filter((k) => lines()[k] && series()[k])}>
                  {(k) => (
                    <span>
                      <i class={"swatch " + k} aria-hidden="true" />
                      <span class="num">{signed(series()[k]![hover()!])}</span>
                    </span>
                  )}
                </For>
              </Show>
            }
          >
            {(item) => (
              <>
                <span class="readoutBand">
                  <i class="bandDot" aria-hidden="true" />
                  Cut <b class="num">{item().index + 1}</b>
                </span>
                <b class="num">{item().band.frequency} Hz</b>
                <b class="num">{signed(item().band.gain)} dB</b>
                <span>Q <b class="num">{item().band.q}</b></span>
              </>
            )}
          </Show>
        </p>
      </div>
      <div class="crtBezel">
        <div class="crtGlass" ref={screen}>
          <div class="ranges" role="group" aria-label="Sound ranges">
            <span class="rangeUnit num" aria-hidden="true">dB</span>
            <For each={ranges}>
              {(r, i) => (
                <button
                  aria-pressed={selected() === i()}
                  aria-keyshortcuts="Q E"
                  title={r.name + " · " + hz(r.lo) + "–" + hz(r.hi) + " Hz"}
                  style={{ left: x(r.lo) + "px", width: x(Math.min(r.hi, 10240)) - x(r.lo) + "px", "--z": "var(--r" + (i() + 1) + ")" }}
                  onClick={() => setChoice(i())}
                >
                  {r.short}
                </button>
              )}
            </For>
          </div>
          <svg
            role="img"
            aria-label="Relative level in decibels by frequency, from 40 Hz to 10 kHz. Use the arrow keys to read values."
            width="100%"
            height={height}
            viewBox={"0 0 " + width() + " " + height}
            tabindex="0"
            onKeyDown={step}
            onFocus={() => setHover(Math.round(10 * Math.log2(range().lo / 40)))}
            onBlur={() => setHover(null)}
            onPointerMove={(e) => point(e)}
            onPointerLeave={() => {
              setHover(null);
              props.onBandHover?.(null);
            }}
          >
        <defs>
          <clipPath id="scope-grid-clip">
            <rect x={left} y={topY()} width={width() - left - right} height={bottom() - topY()} />
          </clipPath>
          <linearGradient id="spectrum-fill" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0%" stop-color="var(--scope-ink)" stop-opacity="0.13" />
            <stop offset="100%" stop-color="var(--scope-ink)" stop-opacity="0.015" />
          </linearGradient>
        </defs>
        <For each={ranges}>
          {(r, i) => (
            <rect
              class="zone"
              classList={{ selected: selected() === i() }}
              style={{ "--z": "var(--r" + (i() + 1) + ")" }}
              x={x(r.lo)}
              width={x(Math.min(r.hi, 10240)) - x(r.lo)}
              y={topY()}
              height={bottom() - topY()}
            />
          )}
        </For>
        <For each={ranges.slice(1)}>
          {(r) => <line class="divider" shape-rendering="crispEdges" x1={snap(x(r.lo))} x2={snap(x(r.lo))} y1={topY()} y2={bottom()} />}
        </For>
        <g class="graticule" aria-hidden="true">
          <For each={[-1, -0.5, 0, 0.5, 1]}>
            {(part) => {
              const py = () => snap(y(part * limit()));
              return (
                <>
                  <line
                    class={part === 0 ? "zero" : "grid"}
                    shape-rendering="crispEdges"
                    x1={left}
                    x2={width() - right}
                    y1={py()}
                    y2={py()}
                  />
                  <text x={left - 8} y={y(part * limit()) + 4} text-anchor="end">
                    {part * limit() < 0 ? "−" + -part * limit() : part === 0 ? "0" : "+" + part * limit()}
                  </text>
                </>
              );
            }}
          </For>
          <For each={[-0.75, -0.25, 0.25, 0.75]}>
            {(part) => (
              <line
                class="gridMinor"
                shape-rendering="crispEdges"
                x1={left}
                x2={width() - right}
                y1={snap(y(part * limit()))}
                y2={snap(y(part * limit()))}
              />
            )}
          </For>
          <For each={Array.from({ length: 33 }, (_, i) => i)}>
            {(i) => {
              const px = () => snap(left + (i / 32) * (width() - left - right));
              const half = i % 4 === 0 ? 3.5 : 2;
              return (
                <line
                  class="zeroTick"
                  shape-rendering="crispEdges"
                  x1={px()}
                  x2={px()}
                  y1={snap(zeroY()) - half}
                  y2={snap(zeroY()) + half}
                />
              );
            }}
          </For>
        </g>
        <For each={width() < 520 ? [40, 160, 640, 2560, 10240] : [40, 80, 160, 320, 640, 1280, 2560, 5120, 10240]}>
          {(f) => (
            <>
              <line class="tick" shape-rendering="crispEdges" x1={snap(x(f))} x2={snap(x(f))} y1={bottom()} y2={bottom() + 4} />
              <text x={x(f)} y={height - 6} text-anchor={f === 40 ? "start" : f === 10240 ? "end" : "middle"} class={[80, 320, 1280, 5120].includes(f) ? "minor" : ""}>
                {hz(f)}
              </text>
            </>
          )}
        </For>
        <g clip-path="url(#scope-grid-clip)">
          <Show when={props.spectrum}>
            <path class="spectrumArea" d={spectrumPath()} />
            <path class="spectrumLine" d={spectrumLine()} />
          </Show>
          <Show when={lines().target}>
            <path class="target" d={path(props.target)} />
          </Show>
          <Show when={lines().measured}>
            <path class="measured" d={path(props.levels)} />
          </Show>
          <Show when={lines().checked && props.checked}>
            {(values) => <path class="checked" d={path(values())} />}
          </Show>
          <Show when={lines().prediction && !props.checked}>
            <path class="prediction" d={path(props.estimated)} />
          </Show>
        </g>
        <Show when={hover() !== null && props.activeBand === null}>
          <line class="crosshair" x1={x(freq(hover()!))} x2={x(freq(hover()!))} y1={topY()} y2={bottom()} />
          <For each={traces().filter((k) => lines()[k] && series()[k])}>
            {(k) => <circle class={"dot " + k} cx={x(freq(hover()!))} cy={y(series()[k]![hover()!])} r="3.5" />}
          </For>
        </Show>
        <Show when={props.bands?.length && (lines().prediction || lines().checked)}>
          <For each={props.bands}>
            {(band, bi) => {
              const bx = () => x(band.frequency);
              const beforeY = () => y(sampleAt(props.levels, band.frequency));
              const afterY = () => y(sampleAt(props.checked ?? props.estimated, band.frequency));
              const isActive = () => props.activeBand === bi();
              const labelX = () => Math.max(left + 36, Math.min(width() - right - 36, bx()));
              return (
                <g
                  class="filterNode"
                  classList={{ active: isActive(), engaged: !!props.applied }}
                  onPointerEnter={(e) => {
                    e.stopPropagation();
                    props.onBandHover?.(bi());
                  }}
                  onPointerLeave={() => props.onBandHover?.(null)}
                  onClick={(e) => {
                    e.stopPropagation();
                    selectRangeForFreq(band.frequency);
                    props.onBandHover?.(bi());
                  }}
                >
                  <line class="nodeGuide" x1={bx()} x2={bx()} y1={afterY()} y2={bottom()} />
                  <line class="nodeStem" x1={bx()} x2={bx()} y1={beforeY()} y2={afterY()} />
                  <circle class="nodePeak" cx={bx()} cy={beforeY()} r="2.5" />
                  <circle class="nodeHalo" cx={bx()} cy={afterY()} r="12" />
                  <circle class="nodeCap" cx={bx()} cy={afterY()} r="7" />
                  <text class="nodeNum" x={bx()} y={afterY() + 3.5} text-anchor="middle">{bi() + 1}</text>
                  <Show when={isActive()}>
                    <g transform={`translate(${labelX()}, ${Math.max(topY() + 14, Math.min(beforeY(), afterY()) - 14)})`}>
                      <rect class="nodeTag" x="-34" y="-10" width="68" height="18" rx="4" />
                      <text class="nodeTagText" x="0" y="2.5" text-anchor="middle">
                        {band.frequency} Hz
                      </text>
                    </g>
                  </Show>
                </g>
              );
            }}
          </For>
        </Show>
      </svg>
        </div>
      </div>
      <p class="rangeNote" aria-live="polite" style={{ "--z": "var(--r" + (selected() + 1) + ")" }}>
        <i class="zoneDot" aria-hidden="true" />
        <strong>{range().name}</strong>{" "}
        <span class="rangeHz">{hz(range().lo)}–{hz(Math.min(range().hi, 10240))} Hz ·</span>{" "}
        {diff() >= 2 ? range().high : diff() <= -2 ? range().low : range().cue}
      </p>
      <details class="graphGuide">
        <summary>How to read this graph</summary>
        <div class="graphGuideBody">
          <p>Pitch runs from low bass on the left to high treble on the right. Height shows relative level in decibels (dB). At any pitch, a line above the dashed target means that sound stands out more than intended. A dip below it means it sounds quieter.</p>
          <dl>
            <dt><i class="swatch measured" aria-hidden="true" /> Before</dt>
            <dd>The response at the listening seat before correction.</dd>
            <dt><i class="swatch target" aria-hidden="true" /> Target</dt>
            <dd>The balance you chose. A bass-heavy target rises on the left.</dd>
            <dt><i class={"swatch " + (props.checked ? "checked" : "prediction")} aria-hidden="true" /> {props.checked ? names.checked : names.prediction}</dt>
            <dd>{props.checked ? "The seat check measured the response with correction on." : "Roomform’s prediction with your EQ settings applied."} A smaller gap to the target means a closer match.</dd>
          </dl>
          <p class="graphExample"><strong>At {Math.round(freq(exampleIndex()))} Hz</strong> · Before is {distanceFromTarget(props.levels)}. {props.checked ? "The seat check is" : "The estimate is"} {distanceFromTarget(props.checked ?? props.estimated)}.</p>
          <p>Point at the graph, or focus it and use the left and right arrow keys to inspect a pitch. Select a line’s name to hide or show it. Numbered circles mark the filters in your EQ settings.</p>
        </div>
      </details>
    </figure>
  );
}

// Parametric EQ picture: each cut as a soft bell, plus the total the EQ applies.
export function CutCurve(props: {
  bands: readonly Band[];
  trims?: readonly Band[];
  activeBand?: number | null;
  onBandHover?: (index: number | null) => void;
}) {
  let box!: HTMLDivElement;
  const [width, setWidth] = createSignal(600);
  onMount(() => {
    const observer = new ResizeObserver(([entry]) => setWidth(Math.max(220, entry.contentRect.width)));
    observer.observe(box);
    onCleanup(() => observer.disconnect());
  });
  const left = 34,
    right = 14,
    top = 10,
    height = 150,
    bottom = height - 22;
  const all = () => [...props.bands, ...(props.trims ?? [])];
  const floor = () => -Math.max(6, Math.ceil((Math.max(0, ...all().map((b) => -b.gain)) + 1.5) / 3) * 3);
  const ceil = () => (all().some((b) => b.gain > 0) ? 3 : 1.5);
  const x = (f: number) => left + (Math.log2(f / 40) / 8) * (width() - left - right);
  const y = (db: number) => top + ((ceil() - db) / (ceil() - floor())) * (bottom - top);
  const fs = Array.from({ length: 161 }, (_, i) => 40 * 2 ** (i / 20));
  const path = (gain: (f: number) => number) =>
    fs.map((f, i) => (i ? "L" : "M") + x(f).toFixed(1) + " " + y(gain(f)).toFixed(1)).join(" ");
  const area = (band: Band) => path((f) => bandResponse(f, band)) + ` L${x(10240).toFixed(1)} ${y(0).toFixed(1)} L${x(40).toFixed(1)} ${y(0).toFixed(1)} Z`;
  const total = () => path((f) => all().reduce((s, b) => s + bandResponse(f, b), 0));
  const grid = () => {
    const out: number[] = [];
    for (let db = Math.floor(ceil() / 3) * 3; db >= floor(); db -= 3) out.push(db);
    return out;
  };
  return (
    <div class="cutCurve" ref={box}>
      <svg
        width="100%"
        height={height}
        viewBox={"0 0 " + width() + " " + height}
        role="img"
        aria-label={"Shape of the parametric EQ: " + props.bands.map((b) => b.gain.toFixed(1) + " dB at " + b.frequency + " Hz").join(", ")}
        onPointerLeave={() => props.onBandHover?.(null)}
      >
        <For each={grid()}>
          {(db) => (
            <>
              <line class="ccGrid" classList={{ zero: db === 0 }} x1={left} x2={width() - right} y1={y(db)} y2={y(db)} />
              <text class="ccAxis" x={left - 6} y={y(db) + 3.5} text-anchor="end">
                {db > 0 ? "+" + db : db < 0 ? "−" + -db : "0"}
              </text>
            </>
          )}
        </For>
        <For each={width() < 520 ? [40, 160, 640, 2560, 10240] : [40, 80, 160, 320, 640, 1280, 2560, 5120, 10240]}>
          {(f) => (
            <text class="ccAxis" x={x(f)} y={height - 6} text-anchor={f === 40 ? "start" : f === 10240 ? "end" : "middle"}>
              {hz(f)}
            </text>
          )}
        </For>
        <For each={props.bands}>
          {(b, i) => (
            <g class="ccBell" classList={{ active: props.activeBand === i() }} onPointerEnter={() => props.onBandHover?.(i())}>
              <path class="ccBellFill" d={area(b)} />
              <path class="ccBellLine" d={path((f) => bandResponse(f, b))} />
            </g>
          )}
        </For>
        <path class="ccTotal" d={total()} />
        <For each={props.bands}>
          {(b, i) => (
            <g class="ccBadge" classList={{ active: props.activeBand === i() }} onPointerEnter={() => props.onBandHover?.(i())}>
              <circle cx={x(b.frequency)} cy={y(b.gain) + 13} r="8" />
              <text x={x(b.frequency)} y={y(b.gain) + 16.5} text-anchor="middle">
                {i() + 1}
              </text>
            </g>
          )}
        </For>
      </svg>
    </div>
  );
}
