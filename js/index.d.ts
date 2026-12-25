export interface Ayah {
  ref: string;
  surah: number;
  ayah: number;
  name: string;
  text: string;
  basmala?: string;
  /** Matching parts of `text`, as [start, end] in characters. */
  hits?: [number, number][];
  meals?: { id: string; name: string; text: string; notes?: string; hits?: [number, number][] }[];
}
export interface Meal {
  id: string;
  lang: string;
  name: string;
  /** 6236 texts in mushaf order. */
  text: string[];
  /** Footnotes by ayah index, from 0. */
  notes?: Record<number, string>;
  source?: string;
  version?: string;
  url?: string;
}
export type Options = Record<string, string | number | boolean | string[] | undefined>;
export type Command = (first?: string | number | Options, options?: Options) => any;
export interface Qurany {
  /** Runs a command by name: `run("search.text", { query: "mercy", limit: 5 })`. */
  run(name: string, options?: Options): any;
  /** The command line as a function. */
  cli(words: string[], options?: { lang?: "tr" | "en"; color?: boolean }): { code: number; text: string };
  addMeal(meal: Meal): true;
  /** Hands over a packed file from `data/meals`. */
  loadMeal(id: string, bytes: Uint8Array): void;
  /** `q.ayah.show("2:255")`, `q.search.count({ query: "mercy" })` */
  [group: string]: any;
}
export class QuranyError extends Error {
  code: string;
}
declare const qurany: Qurany;
export default qurany;
export const run: Qurany["run"];
export const cli: Qurany["cli"];
export const addMeal: Qurany["addMeal"];
