import assert from "node:assert/strict";
import { execFileSync, spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { createServer } from "node:http";
import test from "node:test";
import q, { addMeal, cli, QuranyError, run } from "./index.js";
import { load } from "./browser.js";

const here = (p) => new URL(p, import.meta.url);
const { version } = JSON.parse(readFileSync(here("../package.json")));

test("commands", () => {
  assert.equal(run("info.about").version, version);
  assert.equal(run("ayah.show", { ref: "112", meal: "tr" }).ayahs[0].meals.length, 3);
  assert.equal(q.ayah.show("2:255").ayahs[0].ayah, 255);
  assert.equal(q.search.text("niyet", { meal: "tr-ozek" }).total, 3);
  assert.equal(q.ref.fromId(262).ref, "2:255");
  assert.equal(q.khatm.plan({ days: 30 }).rows.length, 30);
  assert.equal(q.quiz.next({ in: "juz 30" }).options.length, 4);
  assert.equal(q.meal.info("en-saheeh").version, "1.1.2");
});

test("hit positions fit JavaScript strings", () => {
  const a = q.search.text("الصبر").ayahs[0];
  assert.match(a.text.slice(...a.hits[0]).normalize("NFC").replace(/[\u064b-\u0652]/g, ""), /بٱلصبر/);
});

test("errors carry a code", () => {
  assert.throws(() => q.ayah.show("bakra 5", { lang: "tr" }), (e) => e instanceof QuranyError && e.code === "ref" && e.message.includes("Bakara"));
  assert.throws(() => run("nope"), { code: "command" });
  assert.throws(() => run("ayah.show", { ref: "1", mael: "tr" }), { code: "option" });
});

test("own translation, and all of them at once", () => {
  addMeal({ id: "x-mine", lang: "x", name: "Mine", text: Array.from({ length: 6236 }, (_, i) => `text ${i}`) });
  assert.equal(q.ayah.show("1:1", { meal: "x-mine" }).ayahs[0].meals[0].text, "text 0");
  assert.equal(q.ayah.show("1:1", { meal: "all" }).ayahs[0].meals.length, 20);
});

test("memory stays sound over many calls", () => {
  for (let i = 0; i < 1500; i++) q.surah.list();
  assert.equal(q.ayah.show("all", { meal: "none" }).ayahs.length, 6236);
});

test("browser entry downloads only what it is asked for", async () => {
  const asked = [];
  const server = createServer((r, res) => {
    asked.push(r.url);
    res.end(readFileSync(here(r.url.endsWith(".wasm") ? "./qurany.wasm" : `../data/meals${r.url}`)));
  }).listen(0);
  await new Promise((ok) => server.once("listening", ok));
  const base = `http://127.0.0.1:${server.address().port}/`;
  const b = await load({ meals: ["tr-ozek"], wasm: base + "q.wasm", data: base });
  assert.equal(b.search.text("niyet", { lang: "tr" }).total, 3);
  assert.throws(() => b.ayah.show("1:1", { meal: "en-rwwad" }), { code: "meal_not_loaded" });
  await b.fetchMeal("en-rwwad");
  assert.equal(b.ayah.show("1:1", { meal: "en-rwwad" }).ayahs.length, 1);
  assert.deepEqual(asked.sort(), ["/en-rwwad.bin", "/q.wasm", "/tr-ozek.bin"]);
  server.close();
});

test("command line", () => {
  const file = here("./cli.js").pathname;
  const env = { ...process.env, LC_ALL: "tr_TR.UTF-8" };
  assert.match(execFileSync("node", [file, "2:255"], { encoding: "utf8", env }), /Bakara 2:255/);
  assert.equal(spawnSync("node", [file, "page", "700"]).status, 1);
  assert.equal(cli(["-V"]).text, `qurany ${version}`);
});
