import { For, onCleanup, onMount } from "solid-js";

export function WaveField() {
  let canvas!: HTMLCanvasElement;
  onMount(() => {
    const draw = () => {
      const { width: w, height: h } = canvas.getBoundingClientRect();
      const d = Math.min(devicePixelRatio, 2);
      canvas.width = w * d;
      canvas.height = h * d;
      const c = canvas.getContext("2d");
      if (!c) return;
      c.scale(d, d);
      for (let row = 0; row < 80; row++) {
        const z = row / 79;
        c.beginPath();
        for (let i = 0; i <= 260; i++) {
          const x = (i / 260) * 1.35 - 0.17 + 0.16 * (1 - z);
          const ridge = (center: number, spread: number) =>
            Math.exp(-((x - center) ** 2) / spread);
          const wave =
            (0.38 * ridge(0.31 + 0.14 * z, 0.004) +
              0.71 * ridge(0.68 + 0.1 * z, 0.011) +
              0.3 * ridge(0.95 - 0.03 * z, 0.003)) *
            (0.82 + 0.18 * Math.cos(8 * z + 9 * x));
          const y = 0.53 + 0.43 * z - wave + 0.035 * Math.sin(16 * x + z * 4);
          if (i) c.lineTo(x * w, y * h);
          else c.moveTo(x * w, y * h);
        }
        c.strokeStyle = `rgba(${130 + Math.round(z * 60)},${206 + Math.round(z * 30)},${148 + Math.round(z * 25)},${0.23 + 0.46 * z})`;
        c.lineWidth = 0.85;
        c.stroke();
      }
    };
    const observer = new ResizeObserver(draw);
    observer.observe(canvas);
    draw();
    onCleanup(() => observer.disconnect());
  });
  return <canvas class="wave" ref={canvas} aria-hidden="true" />;
}

export function Curve(props: { levels: readonly number[] }) {
  const y = (db: number) => 92 - Math.max(-12, Math.min(12, db)) * 6;
  const path = () =>
    props.levels
      .map((db, i) => (i ? "L" : "M") + (40 + i * 6.7) + " " + y(db))
      .join(" ");
  return (
    <svg
      class="curve"
      role="img"
      aria-label="Relative frequency response in decibels, 40 hertz to 10 kilohertz"
      viewBox="0 0 600 205"
    >
      <For each={[-12, -6, 0, 6, 12]}>
        {(db) => (
          <>
            <line
              x1="40"
              x2="576"
              y1={y(db)}
              y2={y(db)}
              stroke="#313b34"
              stroke-dasharray={db === 0 ? "5 3" : undefined}
            />
            <text x="4" y={y(db) + 4}>
              {db}
            </text>
          </>
        )}
      </For>
      <path d={path()} fill="none" stroke="#bcf39a" stroke-width="2.5" />
      <For each={["40 Hz", "160", "640", "2.56k", "10k"]}>
        {(label, i) => (
          <text x={40 + 134 * i()} y="193" text-anchor="middle">
            {label}
          </text>
        )}
      </For>
    </svg>
  );
}
