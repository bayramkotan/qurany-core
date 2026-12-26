import { readFileSync } from "node:fs";
import { connect, QuranyError } from "./engine.js";
import * as host from "./host.js";

const here = (path) => new URL(path, import.meta.url);
const module = new WebAssembly.Module(readFileSync(here("./qurany.wasm")));
const read = (id) => {
  try {
    return readFileSync(here(`../data/meals/${id}.bin`));
  } catch {
    return undefined;
  }
};
const qurany = connect(new WebAssembly.Instance(module, {}).exports, read, host);
export default qurany;
export const run = qurany.run;
export const cli = qurany.cli;
export const addMeal = qurany.addMeal;
export { QuranyError };
