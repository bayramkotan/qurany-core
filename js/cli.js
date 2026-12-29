#!/usr/bin/env node
import { readFileSync, readSync } from "node:fs";
import { createServer } from "node:http";
import { createInterface } from "node:readline";
import { act, upgrade } from "./host.js";
import qurany, { QuranyError } from "./index.js";

const { ask, loadMeal } = qurany._;
const { env, stdout, stderr } = process;
process.stdout.on("error", () => process.exit(0)); // qn ... | head

const print = ({ code, text }) => text && (code ? stderr : stdout).write(text + "\n");
function finish(answer) {
  const { ok } = answer;
  if (!ok.code && answer.feed !== undefined) act(answer); // "Copied." is only said once it is
  print(ok);
  if (!ok.code && answer.feed === undefined) act(answer);
}
/** HTTP and MCP answer from what is loaded; a translation of the reader's own is loaded on demand. */
function served(request) {
  for (;;) {
    const { ok } = ask(request);
    if (!(ok.meal && loadMeal(ok.meal))) return ok;
  }
}
/** One line from the keyboard or a pipe; undefined at its end. */
function line(prompt) {
  stdout.write("\n" + prompt);
  const bytes = [];
  const one = Buffer.alloc(1);
  for (;;) {
    let n = 0;
    try {
      n = readSync(0, one, 0, 1, null);
    } catch (e) {
      if (e.code === "EAGAIN") {
        Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, 30);
        continue;
      }
      if (e.code !== "EOF") throw e;
    }
    if (!n && !bytes.length) return void stdout.write("\n");
    if (!n || one[0] === 10) return Buffer.from(bytes).toString("utf8").replace(/\r$/, "");
    bytes.push(one[0]);
  }
}

function main(args) {
  const locale = env.LC_ALL || env.LC_MESSAGES || env.LANG || Intl.DateTimeFormat().resolvedOptions().locale;
  const request = { cli: args, lang: locale.toLowerCase().startsWith("tr") ? "tr" : "en", color: Boolean(stdout.isTTY) && !env.NO_COLOR, width: stdout.columns ?? 0, upgrade: upgrade() };
  const say = ({ text }) => stderr.write(text + "\n");
  let answer = ask(args.includes("-") ? { ...request, stdin: readFileSync(0, "utf8") } : request, true, say);
  if (answer.serve?.mcp) {
    createInterface({ input: process.stdin }).on("line", (l) => {
      const out = l.trim() && served({ mcp: l }).line;
      if (out) stdout.write(out + "\n");
    });
    return 0;
  }
  finish(answer);
  if (answer.serve?.http) {
    const server = createServer((r, res) => {
      const { status, type, body } = r.method === "GET" ? served({ http: r.url }) : { status: 405, type: "application/json", body: '{"error":"method"}' };
      res.writeHead(status ?? 500, { "Content-Type": type, "Access-Control-Allow-Origin": "*" }).end(body);
    });
    server.on("error", (e) => {
      stderr.write(e.message + "\n");
      process.exitCode = 1;
    });
    server.listen(answer.serve.http, "127.0.0.1");
  }
  while (answer.ask) {
    const reply = line(answer.ask.prompt);
    answer = ask({ ...request, cli: [], session: answer.ask.session, reply }, true, say);
    finish(answer);
  }
  return answer.ok.code;
}

try {
  process.exitCode = main(process.argv.slice(2));
} catch (e) {
  if (!(e instanceof QuranyError)) throw e;
  stderr.write(e.message + "\n");
  process.exitCode = 1;
}
