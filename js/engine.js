// Talks to the WebAssembly engine: JSON in, JSON out.
export class QuranyError extends Error {
  constructor({ code, message, meal }) {
    super(message);
    this.name = "QuranyError";
    this.code = code;
    if (meal) this.meal = meal;
  }
}

/**
 * `fetchMeal(id)` returns the packed file of a translation at once, or nothing when it cannot.
 * `host` keeps records and carries out what an answer asks for, see host.js; a browser has none.
 */
export function connect(exports, fetchMeal, host) {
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

  function send(body) {
    const bytes = new TextEncoder().encode(JSON.stringify({ now: Math.floor(Date.now() / 1000), entropy: Math.floor(Math.random() * 1e6), ...body }));
    const at = put(bytes);
    const out = qn_call(at, bytes.length);
    const length = new DataView(memory.buffer).getUint32(out, true);
    const answer = JSON.parse(new TextDecoder().decode(new Uint8Array(memory.buffer, out + 4, length)));
    qn_free(at, bytes.length);
    qn_free(out, length + 4);
    return answer;
  }

  /** The whole answer: `ok`, and beside it what the host has to do. */
  function ask(body, records = false, say) {
    for (;;) {
      const more = host && { os: host.system, via: "npm", ...(records && { state: host.state(), home: host.home() }) };
      const answer = send({ ...more, ...body });
      const { error } = answer;
      if (error?.code === "meal_not_loaded" && loadMeal(error.meal)) continue;
      if (error && host && !records && ["state", "meal", "meal_not_loaded"].includes(error.code)) {
        records = true; // the reader's records are only read for the commands that need them
        continue;
      }
      if (error) throw new QuranyError(error);
      if (!answer.fetch || !host) return answer;
      // several files may follow each other; what has arrived is kept first
      const { write, save } = answer;
      host.act({ write, save });
      say?.(answer.ok);
      body = { ...body, fetched: host.download(answer.fetch) };
    }
  }
  function loadMeal(id) {
    const file = fetchMeal?.(id);
    if (file) giveMeal(id, file);
    const own = file ? undefined : host?.meal(id);
    return Boolean(file || (own && send({ add_meal: own }).ok));
  }
  function request(body) {
    const answer = ask(body);
    host?.act(answer);
    return answer.ok;
  }

  const run = (name, options = {}) => request({ run: name, with: options });
  // q.ayah.show("2:255", { meal: "tr" }); the engine knows what a bare first argument is called
  const group = (g) => new Proxy({}, { get: (_, c) => (typeof c === "string" ? (first, options) => run(`${g}.${c.replace(/[A-Z]/g, (l) => "-" + l.toLowerCase())}`, typeof first === "object" ? first : { "": first, ...options }) : undefined) });
  const api = { run, cli: (words, options = {}) => request({ cli: words, ...options }), addMeal: (meal) => request({ add_meal: meal }), loadMeal: giveMeal, _: { ask, loadMeal } };
  return new Proxy(api, { get: (t, k) => (k in t || typeof k !== "string" || k === "then" ? t[k] : group(k)) });
}
