# qurany

**The Qur'an as a library and a command line.** One Rust core with the text, 19 translations in 15 languages, search, tajweed marks, the structure of the mushaf, statistics, a reading log, memorising and khatm plans. The same 479 commands from pip, npm and cargo, and nearly all of it works offline.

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
qn read open 36                        turn the pages of the mushaf in the terminal
qn quiz play --in "juz 30"             ten questions, one after the other
qn name info musa                      a prophet, place or people, and where they are named
qn khatm start --days 30               keep a khatm; qn khatm today, qn khatm done
qn text scan - < article.txt           check every Arabic quotation in an article
qn export html 18 --meal en --out kahf.html
```

`qn` alone shows the groups, `qn search --help` the commands of a group, `qn commands` all of them.

| Group | What it does |
|---|---|
| `read` | the pager, and your place in the mushaf |
| `ayah` | show, words, context, random, daily, identical and similar ayahs, longest and shortest, quotations ready to paste |
| `surah` | info, meanings, order of revelation, words found in no other surah, comparing two |
| `juz` `hizb` `quarter` `page` `manzil` `ruku` | borders, contents, sizes, which part an ayah is in |
| `sajda` | the places of prostration, and where the schools differ |
| `search` | word beginnings, whole words, phrases, near each other, without a word, patterns, what occurs together, misspelt words |
| `word` `letter` `sign` | frequency, places, forms, neighbours, first and last, words that occur once |
| `name` | prophets, places, peoples, books and others, with every ayah that names them |
| `abjad` | the number value of letters |
| `meal` | translations: compare, statistics, differences; fetch 101 more, add your own |
| `tajweed` | 18 rules, marked letter by letter |
| `stats` `chart` | counts and comparisons, as tables and as charts |
| `text` | recognise, verify and clean Arabic text; find references in a text; checksum of the original |
| `ref` | turn any way of writing a place into ayahs and back; join, cut, split |
| `khatm` `hifz` `quiz` | plans, spaced repetition, questions |
| `log` `bookmark` `note` `collection` | your reading, your places, your notes, your lists |
| `date` | Hijri dates, Ramadan, special days (by calculation, a day more or less) |
| `audio` | play, repeat, links, playlists |
| `export` | Markdown, HTML, JSON, CSV, YAML, XML, SQL, LaTeX, Typst, Org, Anki, coloured tajweed and more |
| `config` `alias` `shell` `serve` | settings, your own commands, one session for many commands, HTTP and MCP |

**Places** can be written as `2:255`, `2:255-257`, `2:285-3:5`, `18`, `yasin 1-12`, `Âl-i İmrân 7`, `الكهف`, `juz 30`, `page 50-52`, `all`, or several with commas. `@last`, `@bookmarks` and `@name` for a list of your own work too.

**Options** that go with most commands: `--meal tr-ozek,en` (ids or languages, `none` for Arabic only), `--in "juz 30"`, `--limit 0` for all results, `--lang tr|en`.

**Every list** can be chosen, sorted and written the way you need it:

```
qn surah list --where 'ayahs>100,revealed=Mecca' --sort ayahs --desc --fields name,ayahs
qn search mercy --format csv --out mercy.csv
qn 112 --template '{ref}: {text}' --copy
```

`--format` knows text, plain, json, jsonl, csv, tsv, md, yaml, html, refs and count. A lone `-` reads from a pipe.

**Your records** (bookmarks, notes, log, plans, settings) are one JSON file on your computer, `qn config path` says where. `qn config export` and `qn config import` move them. Nothing is sent anywhere; the network is used only for `meal get` and `audio`.

The interface is English and Turkish. Turkish group names work too: `qn ara niyet`, `qn sure kehf`, `qn cüz 30`, `qn hatim`.

`qn completion bash|zsh|fish|powershell` prints a completion script.

## For assistants and other programs

`qn serve mcp` is an MCP server: it reads, searches, and above all finds and verifies quotations, so that an assistant does not quote ayahs from memory.

```json
{ "mcpServers": { "qurany": { "command": "qn", "args": ["serve", "mcp"] } } }
```

`qn serve http` answers on `http://127.0.0.1:8114/ayah/2:255`, `/search/text?query=mercy`, and `/` lists the rest. Only your own computer can reach it, and it never shows your records.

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

## More translations

`qn meal available` lists 101 more in 76 languages; `qn meal get de-aburida` fetches one from the published QuranEnc.com snapshot, compares its checksum and keeps it. A translation of your own comes from a file: `qn meal add my-own - --language tr < mine.txt`, with 6236 lines or lines like `2|255|text`.

In a program, `qurany.add_meal(id, lang, name, text)` in Python, `addMeal({ id, lang, name, text })` in JavaScript and `qurany::add_meal` in Rust take 6236 strings in mushaf order. Every command that knows `--meal` then works with it.

## The text

The Arabic is the Tanzil Uthmani text, letter for letter, in the numbering of Hafs. The tests put it back together and compare it with the original, and `qn text checksum` lets you do the same. Words are counted as Tanzil separates them, 77 433 in all; other editions divide a few words differently.

## Licence

The code is MIT. The Arabic text (Tanzil, CC BY 3.0), the tajweed marks (CC BY 4.0) and the translations (QuranEnc.com and public domain) keep their own terms: [DATA_SOURCES.md](DATA_SOURCES.md).
