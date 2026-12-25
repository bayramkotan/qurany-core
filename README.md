# qurany

**The Qur'an as a library and a command line.** One Rust core with the text, 19 translations in 15 languages, search, tajweed marks, the structure of the mushaf, statistics, memorising tools and khatm plans. The same 153 commands from pip, npm and cargo, and all of it works offline.

[![PyPI](https://img.shields.io/pypi/v/qurany)](https://pypi.org/project/qurany/) [![npm](https://img.shields.io/npm/v/qurany-js)](https://www.npmjs.com/package/qurany-js) [![crates.io](https://img.shields.io/crates/v/qurany)](https://crates.io/crates/qurany)

```
pip install qurany        # or: pipx install qurany
npm install -g qurany-js
cargo install qurany
```

Two commands are installed, `qurany` and the short `qn`. They are the same.

## On the command line

```
qn 2:255                               read an ayah
qn yasin 1-12 --meal tr,en             by name, with every Turkish and English translation
qn search patience prayer              search a translation
qn search الصبر                        search the Arabic; vowel marks do not matter
qn find 'ان مع العسر يسرا'             which ayah is this?
qn text verify 94:6 'ان مع العسر يسرا' is the quotation right?
qn tajweed 112                         recitation rules in colour
qn word info الصلاة                    how often a word occurs, and where
qn khatm plan --days 30                a khatm in 30 days
qn hifz blanks 67:1-5 --percent 40     hide words while you memorise
qn quiz next --in "juz 30"             which ayah comes next?
qn export html 18 --meal en > kahf.html
```

`qn` alone shows the groups, `qn search --help` the commands of a group, `qn commands` all of them.

| Group | What it does |
|---|---|
| `ayah` | show, words, info, context, random, daily, identical ayahs, quotations ready to paste |
| `surah` | list, info, find by name or meaning, order of revelation, words found in no other surah |
| `juz` `hizb` `quarter` `page` `manzil` `ruku` | borders, contents, which part an ayah is in |
| `sajda` | the places of prostration |
| `search` | word beginnings, whole words, phrases, endings, words near each other, counts, spread over the surahs, footnotes |
| `word` `letter` | frequency, places, context, neighbours, words that occur once |
| `meal` | translations: list, compare, versions and publishers |
| `tajweed` | 18 rules, marked letter by letter |
| `stats` | the whole Qur'an, a passage, Mecca and Medina, passages side by side |
| `text` | recognise, verify and clean Arabic text; checksum of the original |
| `ref` | turn any way of writing a place into ayahs and back |
| `khatm` `hifz` `quiz` | plans, repetition, questions |
| `audio` `export` | recitation links and playlists; Markdown, JSON, CSV, TSV, HTML, text |

**Places** can be written as `2:255`, `2:255-257`, `2:285-3:5`, `18`, `yasin 1-12`, `Âl-i İmrân 7`, `الكهف`, `juz 30`, `page 50-52`, `all`, or several with commas.

**Options** that go with most commands: `--meal tr-ozek,en` (ids or languages, `none` for Arabic only), `--in "juz 30"`, `--limit 0` for all results, `--json` for programs, `--lang tr|en`.

The interface is English and Turkish. Turkish group names work too: `qn ara niyet`, `qn sure kehf`, `qn cüz 30`, `qn hatim`.

`qn completion bash|zsh|fish|powershell` prints a completion script.

## In Python

```python
import qurany

qurany.ayah.show("2:255", meal="tr,en")["ayahs"][0]["text"]
qurany.search.text("mercy", limit=5, in_="juz 30")
qurany.run("khatm.plan", days=30, start="2027-02-08")
```

Python 3.10 or newer, no dependencies. `in` and `from` are Python keywords, so write `in_` and `from_`.

## In JavaScript

```js
import q from "qurany-js";

q.ayah.show("2:255", { meal: "tr" });
q.search.text("mercy", { limit: 5 });
```

In the browser only the translations you ask for are downloaded; the core is one WebAssembly file:

```js
import { load } from "qurany-js/browser";

const q = await load({ meals: ["en-rwwad"] });
q.tajweed.show("112");
```

## In Rust

```rust
use serde_json::json;

let found = qurany::run("search.text", &json!({ "query": "mercy", "limit": 5 }))?;
let ayat_al_kursi = &qurany::quran().ayahs[261];
```

`default-features = false` leaves the translations out (about 6 MB); hand over the ones you need with `add_meal`.

## In another language

`qurany::call` takes one JSON string and returns one, so a C, Dart or Swift wrapper needs a single function:

```json
{ "run": "ayah.show", "with": { "ref": "112", "meal": "tr-ozek" } }
```

Every answer is plain JSON. Search results carry `hits`, tajweed answers carry `tajweed`: positions in the text, counted in characters.

## Your own translation

`qurany.add_meal(id, lang, name, text)` in Python, `addMeal({ id, lang, name, text })` in JavaScript and `qurany::add_meal` in Rust take 6236 strings in mushaf order. Every command that knows `--meal` then works with it.

## The text

The Arabic is the Tanzil Uthmani text, letter for letter, in the numbering of Hafs. The tests put it back together and compare it with the original, and `qn text checksum` lets you do the same. Words are counted as Tanzil separates them, 77 433 in all; other editions divide a few words differently.

## Licence

The code is MIT. The Arabic text (Tanzil, CC BY 3.0), the tajweed marks (CC BY 4.0) and the translations (QuranEnc.com and public domain) keep their own terms: [DATA_SOURCES.md](DATA_SOURCES.md).
