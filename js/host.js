// What the engine does not do itself: keep the reader's records, download, start programs.
import { spawnSync } from "node:child_process";
import { mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { homedir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { QuranyError } from "./engine.js";

export const system = { darwin: "macos", win32: "windows" }[process.platform] ?? "linux";
const fail = (message) => {
  throw new QuranyError({ code: "host", message });
};

/** The folder with the reader's records; `QURANY_HOME` chooses another. */
export function home() {
  const { QURANY_HOME, APPDATA, XDG_DATA_HOME } = process.env;
  if (QURANY_HOME) return QURANY_HOME;
  if (system === "windows") return join(APPDATA || homedir(), "qurany");
  if (system === "macos") return join(homedir(), "Library/Application Support/qurany");
  return join(XDG_DATA_HOME || join(homedir(), ".local/share"), "qurany");
}

export function state() {
  const path = join(home(), "state.json");
  let text;
  try {
    text = readFileSync(path, "utf8");
  } catch (e) {
    if (e.code === "ENOENT") return { v: 1 };
    fail(`${path}: ${e.message}`);
  }
  try {
    const found = JSON.parse(text);
    if (found && typeof found === "object" && !Array.isArray(found)) return found;
  } catch {}
  return fail(`${path}: not readable as JSON. Repair or move it; nothing was changed.`);
}

/** The command that brings a newer version; empty unless this copy is a global one. */
export function upgrade() {
  const path = fileURLToPath(import.meta.url).replaceAll("\\", "/");
  const global = /\/(lib|npm)\/node_modules\/qurany-js\//.test(path);
  return global ? ["npm", "install", "-g", "qurany-js@latest"] : [];
}

/** A translation the reader has fetched or added. */
export function meal(id) {
  try {
    return JSON.parse(readFileSync(join(home(), "meals", `${id}.json`), "utf8"));
  } catch {
    return undefined;
  }
}

export function download(url) {
  const options = { encoding: "utf8", maxBuffer: 1 << 28 };
  let got = spawnSync("curl", ["-fsSL", "--retry", "2", url], options);
  // no curl here: Node can do it, in a process of its own because this one waits
  if (got.error) got = spawnSync(process.execPath, ["-e", "fetch(process.argv[1]).then(async (r) => { if (!r.ok) throw r.status; process.stdout.write(await r.text()); }).catch((e) => { console.error(String(e)); process.exitCode = 1; })", url], options);
  return got.status === 0 ? got.stdout : fail(`${url}: ${got.stderr.trim()}`);
}

function save(path, text) {
  // beside the file first, so that a full disk never leaves half a file
  try {
    mkdirSync(dirname(path), { recursive: true });
    writeFileSync(`${path}.new`, text);
    renameSync(`${path}.new`, path);
  } catch (e) {
    fail(`${path}: ${e.message}`);
  }
}

/** Does what the answer asks for: records, files, programs. */
export function act({ write = [], save: records, run = [], feed }) {
  for (const [path, text] of write) {
    const own = path.startsWith("~qurany/");
    const p = own ? join(home(), path.slice(8)) : path;
    if (text || !own) save(p, text);
    else rmSync(p, { force: true });
  }
  if (records) save(join(home(), "state.json"), JSON.stringify(records));
  for (const [program, ...args] of run) {
    const { error } = spawnSync(program, args, { input: feed, stdio: [feed === undefined ? "inherit" : "pipe", "inherit", "inherit"] });
    if (error?.code !== "ENOENT") return;
  }
  if (run.length) fail(`None of these programs is installed: ${run.map((p) => p[0]).join(", ")}`);
}
