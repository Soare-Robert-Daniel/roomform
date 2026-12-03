import { For } from "solid-js";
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
              stroke="var(--line)"
              stroke-dasharray={db === 0 ? "5 3" : undefined}
            />
            <text x="4" y={y(db) + 4}>
              {db}
            </text>
          </>
        )}
      </For>
      <path d={path()} fill="none" stroke="var(--accent)" stroke-width="2.5" />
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
