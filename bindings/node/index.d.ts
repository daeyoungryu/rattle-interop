export type Backend = 'rust' | 'rattle';
export type Json = number | string | boolean | null | Json[] | { [key: string]: Json };
export interface Options { method?: string; backend?: Backend; python?: string }
/** Starts a Python process. Pass only trusted deployment options. */
export function call(name: string, args: Json[], options?: Options): Json;
/** UTF-16 code units, max 8192 per string. Requires make node. Defaults to Rust. */
export function distance(a: string, b: string, backend?: Backend): number;
