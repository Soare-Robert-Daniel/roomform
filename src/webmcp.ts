import { tracks } from "./tracks";
import { targets, type TargetId } from "./profile";

interface Tool {
  name: string;
  description: string;
  inputSchema: Record<string, unknown>;
  annotations: { readOnlyHint: boolean };
  execute(input: Record<string, unknown>): Promise<string>;
}

interface ModelContext {
  registerTool(
    tool: Tool,
    options?: { signal: AbortSignal },
  ): Promise<void> | void;
  unregisterTool?(name: string): void;
}

interface Studio {
  state(): object;
  openDemo(): void;
  openListen(): void;
  chooseTarget(id: TargetId): void;
  chooseTrack(file: string): void;
  compare(corrected: boolean): void;
}

export function registerStudioTools(studio: Studio) {
  const context =
    (document as Document & { modelContext?: ModelContext }).modelContext ??
    (navigator as Navigator & { modelContext?: ModelContext }).modelContext;
  if (!context?.registerTool) return () => {};
  const controller = new AbortController();
  const registered: string[] = [];

  function add(
    name: string,
    description: string,
    readOnly: boolean,
    run: (value: string) => unknown,
    choices?: { key: string; values: string[] },
  ) {
    const tool: Tool = {
      name: "roomform_" + name,
      description,
      annotations: { readOnlyHint: readOnly },
      inputSchema: {
        type: "object",
        properties: choices
          ? {
              [choices.key]: { type: "string", enum: choices.values },
            }
          : {},
        required: choices ? [choices.key] : [],
        additionalProperties: false,
      },
      async execute(input = {}) {
        if (
          !input ||
          typeof input !== "object" ||
          Array.isArray(input) ||
          Object.keys(input).some((k) => k !== choices?.key)
        )
          throw Error("Unexpected tool arguments.");
        const value = choices ? input[choices.key] : "";
        if (
          typeof value !== "string" ||
          (choices && !choices.values.includes(value))
        )
          throw Error("Choose one of the listed values.");
        return JSON.stringify(run(value) ?? studio.state());
      },
    };
    void (async () => {
      try {
        await context!.registerTool(tool, { signal: controller.signal });
        if (controller.signal.aborted) context!.unregisterTool?.(tool.name);
        else registered.push(tool.name);
      } catch (error) {
        if (!controller.signal.aborted)
          console.warn("WebMCP registration failed:", tool.name, error);
      }
    })();
  }
  add(
    "get_state",
    "Read the current calibration step, response source, EQ settings, filters and playback selection.",
    true,
    studio.state,
  );
  add(
    "list_tracks",
    "List bundled listening tracks with their genres and listening cues.",
    true,
    () =>
      tracks.map(({ file: id, title, genre, cue }) => ({
        id,
        title,
        genre,
        cue,
      })),
  );
  add(
    "open_demo",
    "From setup, open Optimize with labeled example data. Requires an idle session without an active response.",
    false,
    studio.openDemo,
  );
  add(
    "choose_target",
    "In Optimize, choose a listening target and recalculate the correction.",
    false,
    (value) => studio.chooseTarget(targets.find((t) => t.id === value)!.id),
    { key: "target", values: targets.map((t) => t.id) },
  );
  add(
    "open_listen",
    "From Optimize, open Compare playback with the current filters.",
    false,
    studio.openListen,
  );
  add(
    "select_track",
    "In Listen, select a bundled track. Selecting a different track pauses playback.",
    false,
    studio.chooseTrack,
    { key: "id", values: tracks.map((t) => t.file) },
  );
  add(
    "compare",
    "In Listen, switch original or corrected sound at the current playback position.",
    false,
    (value) => studio.compare(value === "corrected"),
    { key: "mode", values: ["original", "corrected"] },
  );
  return () => {
    controller.abort();
    for (const name of registered) context.unregisterTool?.(name);
  };
}
