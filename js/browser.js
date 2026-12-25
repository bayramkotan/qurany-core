import { connect, QuranyError } from "./engine.js";

/**
 * Loads the engine in a browser: `const q = await load({ meals: ["tr-ozek"] })`.
 * Only the translations named here are downloaded; `await q.fetchMeal("en-rwwad")` adds one later.
 */
export async function load({ meals = [], wasm = new URL("./qurany.wasm", import.meta.url), data = new URL("../data/meals/", import.meta.url) } = {}) {
  const get = async (url) => {
    const response = await fetch(url);
    if (!response.ok) throw new Error(`${url}: HTTP ${response.status}`);
    return new Uint8Array(await response.arrayBuffer());
  };
  const { instance } = await WebAssembly.instantiate(await get(wasm), {});
  const q = connect(instance.exports);
  const fetchMeal = async (id) => q.loadMeal(id, await get(new URL(`${id}.bin`, data)));
  await Promise.all(meals.map(fetchMeal));
  return new Proxy(q, { get: (t, k) => (k === "fetchMeal" ? fetchMeal : t[k]) });
}
export { QuranyError };
