/* tslint:disable */
/* eslint-disable */

export class Sweep {
    private constructor();
    free(): void;
    [Symbol.dispose](): void;
    detail(): Float32Array;
    levels(): Float32Array;
    correlation: number;
    get decay_seconds(): number | undefined;
    set decay_seconds(value: number | null | undefined);
}

export function analyze(mic: Float32Array | number[], reference: Float32Array | number[], rate: number): Sweep;

export type InitInput = RequestInfo | URL | Response | BufferSource | WebAssembly.Module;

export interface InitOutput {
    readonly memory: WebAssembly.Memory;
    readonly __wbg_get_sweep_correlation: (a: number) => number;
    readonly __wbg_get_sweep_decay_seconds: (a: number) => number;
    readonly __wbg_set_sweep_correlation: (a: number, b: number) => void;
    readonly __wbg_set_sweep_decay_seconds: (a: number, b: number) => void;
    readonly __wbg_sweep_free: (a: number, b: number) => void;
    readonly analyze: (a: number, b: number, c: number, d: number, e: number) => [number, number, number];
    readonly sweep_detail: (a: number) => [number, number];
    readonly sweep_levels: (a: number) => [number, number];
    readonly __wbindgen_externrefs: WebAssembly.Table;
    readonly __wbindgen_malloc: (a: number, b: number) => number;
    readonly __wbindgen_free: (a: number, b: number, c: number) => void;
    readonly __externref_table_dealloc: (a: number) => void;
    readonly __wbindgen_start: () => void;
}

export type SyncInitInput = BufferSource | WebAssembly.Module;

/**
 * Instantiates the given `module`, which can either be bytes or
 * a precompiled `WebAssembly.Module`.
 *
 * @param {{ module: SyncInitInput }} module - Passing `SyncInitInput` directly is deprecated.
 *
 * @returns {InitOutput}
 */
export function initSync(module: { module: SyncInitInput } | SyncInitInput): InitOutput;

/**
 * If `module_or_path` is {RequestInfo} or {URL}, makes a request and
 * for everything else, calls `WebAssembly.instantiate` directly.
 *
 * @param {{ module_or_path: InitInput | Promise<InitInput> }} module_or_path - Passing `InitInput` directly is deprecated.
 *
 * @returns {Promise<InitOutput>}
 */
export default function __wbg_init (module_or_path?: { module_or_path: InitInput | Promise<InitInput> } | InitInput | Promise<InitInput>): Promise<InitOutput>;
