// Talks to the WebAssembly engine: JSON in, JSON out.
export class QuranyError extends Error {
  constructor({ code, message, meal }) {
    super(message);
    this.name = "QuranyError";
    this.code = code;
    if (meal) this.meal = meal;
  }
}

/** `fetchMeal(id)` returns the packed file of a translation at once, or nothing when it cannot. */
export function connect(exports, fetchMeal) {
  const { memory, qn_alloc, qn_call, qn_free, qn_meal } = exports;
  const put = (bytes) => {
    const at = qn_alloc(bytes.length);
    new Uint8Array(memory.buffer, at, bytes.length).set(bytes);
    return at;
  };

  function giveMeal(id, bytes) {
    const name = new TextEncoder().encode(id);
    const whole = new Uint8Array(name.length + bytes.length);
    whole.set(name);
    whole.set(bytes, name.length);
    const at = put(whole);
    const taken = qn_meal(at, name.length, bytes.length);
    qn_free(at, whole.length);
    if (!taken) throw new QuranyError({ code: "meal", message: `${id}: not a packed translation` });
  }

  function request(body) {
    const bytes = new TextEncoder().encode(JSON.stringify({ now: Math.floor(Date.now() / 1000), entropy: Math.floor(Math.random() * 1e6), ...body }));
    const at = put(bytes);
    const out = qn_call(at, bytes.length);
    const length = new DataView(memory.buffer).getUint32(out, true);
    const answer = JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, out + 4, length)));
    qn_free(at, bytes.length);
    qn_free(out, length + 4);
    if (!answer.error) return answer.ok;
    if (answer.error.code === "meal_not_loaded") {
      const file = fetchMeal?.(answer.error.meal);
      if (file) {
        giveMeal(answer.error.meal, file);
        return request(body);
      }
    }
    throw new QuranyError(answer.error);
  }

  const run = (name, options = {}) => request({ run: name, with: options });
  // q.ayah.show("2:255", { meal: "tr" }); the engine knows what a bare first argument is called
  const group = (g) => new Proxy({}, { get: (_, c) => (typeof c === "string" ? (first, options) => run(`${g}.${c.replace(/[A-Z]/g, (l) => "-" + l.toLowerCase())}`, typeof first === "object" ? first : { "": first, ...options }) : undefined) });
  const api = { run, cli: (words, options = {}) => request({ cli: words, ...options }), addMeal: (meal) => request({ add_meal: meal }), loadMeal: giveMeal };
  return new Proxy(api, { get: (t, k) => (k in t || typeof k !== "string" || k === "then" ? t[k] : group(k)) });
}
