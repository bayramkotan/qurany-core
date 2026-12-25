import type { Qurany } from "./index.js";
export function load(options?: { meals?: string[]; wasm?: string | URL; data?: string | URL }): Promise<Qurany & { fetchMeal(id: string): Promise<void> }>;
export { QuranyError } from "./index.js";
export type { Ayah, Command, Meal, Options, Qurany } from "./index.js";
