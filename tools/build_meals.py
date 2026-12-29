#!/usr/bin/env python3
"""Brings the translations to the versions in the Open Islamic Repo, record oir-007593.

  pip install --upgrade isrepo
  python3 tools/build_meals.py CACHE [COMMIT]

CACHE keeps the files that were fetched. COMMIT is a commit of openislamicrepo/openislamicrepo;
the addresses in data/catalog.json and rust/packs.rs belong to it. Every file is compared with
the SHA-256 of the record, and nothing in a translation is changed.
"""
import hashlib, json, os, re, sys, urllib.request, zlib
from concurrent.futures import ThreadPoolExecutor

import isrepo

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
PACKS = os.path.join(ROOT, "rust", "packs.rs")
MEALS, TEXT = "oir-007593", "oir-000137"
FREE = {"ur-kanzuliman": "urdu_kanzuliman", "en-pickthall": "english_pickthall"}


def read(path):
    with open(path, encoding="utf-8") as f:
        return f.read()


def write(path, text):
    with open(path, "w", encoding="utf-8", newline="\n") as f:
        f.write(text)


def main():
    cache = os.path.abspath(sys.argv[1])
    os.makedirs(cache, exist_ok=True)
    packs = read(PACKS)
    old = re.search(r"openislamicrepo/openislamicrepo/([0-9a-f]{40})/", packs)
    commit = sys.argv[2] if len(sys.argv) > 2 else old[1]
    at = f"https://raw.githubusercontent.com/openislamicrepo/openislamicrepo/{commit}/"

    def bring(s):
        path = os.path.join(cache, s["checksum_sha256"])
        if not os.path.exists(path):
            with urllib.request.urlopen(at + s["path"], timeout=120) as r:
                raw = r.read()
            assert hashlib.sha256(raw).hexdigest() == s["checksum_sha256"], s["path"]
            with open(path, "wb") as f:
                f.write(raw)
        with open(path, encoding="utf-8") as f:
            q = json.load(f)
        return [v for c in sorted(q, key=int) for v in sorted(q[c], key=lambda v: v["verse"])]

    editions = {s["upstream_id"]: s for s in isrepo.work(MEALS)["sources"]}
    inside = json.loads(read(os.path.join(ROOT, "data", "meals.json")))
    shelf = json.loads(read(os.path.join(ROOT, "data", "catalog.json")))

    def edition(m):
        name = m.get("upstream") or FREE.get(m["id"]) or m["url"].rstrip("/").split("/")[-1]
        return name, editions[name]

    def whole(m):
        verses = bring(edition(m)[1])
        assert len(verses) == 6236 and all(v["text"].strip() for v in verses), m["id"]
        return verses

    with ThreadPoolExecutor(8) as pool:
        texts = list(pool.map(whole, inside + shelf))
    for m, verses in zip(inside + shelf, texts):
        name, s = edition(m)
        was = m["version"]
        if s["source_id"] == "quranenc":
            m["version"] = s["upstream_version"]
        m["oir"] = MEALS
        if was != m["version"]:
            print(m["id"], was, "->", m["version"])
        if "file" in m:
            m.update(upstream=name, file=s["path"], sha256=s["checksum_sha256"], kb=round(s["size_bytes"] / 1024))
        else:
            raw = json.dumps({"text": [v["text"] for v in verses], "notes": {i: v["footnotes"] for i, v in enumerate(verses) if v.get("footnotes")}},
                             ensure_ascii=False, separators=(",", ":")).encode()
            z = zlib.compressobj(9, zlib.DEFLATED, -15)
            with open(os.path.join(ROOT, "data", "meals", m["id"] + ".bin"), "wb") as f:
                f.write(z.compress(raw) + z.flush())
    write(os.path.join(ROOT, "data", "meals.json"), json.dumps(inside, ensure_ascii=False, indent=1) + "\n")
    write(os.path.join(ROOT, "data", "catalog.json"), json.dumps(shelf, ensure_ascii=False, separators=(",", ":")))

    readings = {s["upstream_id"]: s for s in isrepo.work(TEXT)["sources"]}
    packs = packs.replace(old[1], commit)
    for key, name in [("warsh",) * 2, ("qalun",) * 2, ("duri",) * 2, ("susi",) * 2, ("shubah",) * 2, ("indopak", "digitalkhatt")]:
        s = readings[name]
        bring(s)
        row = next(l for l in packs.split("\n") if f'reading("{key}"' in l or f'id: "{key}"' in l)
        new = re.sub(r'shelf!\("[^"]+"\)', f'shelf!("{s["path"]}")', row)
        new = re.sub(r'"[0-9a-f]{64}"', f'"{s["checksum_sha256"]}"', new)
        new = re.sub(r"\d+( }?\)?,)$", rf"{round(s['size_bytes'] / 1024)}\1", new) if key == "indopak" else re.sub(r"\d+\),$", f"{round(s['size_bytes'] / 1024)}),", new)
        if key != "indopak":
            new = re.sub(r'"\d{4}-\d\d-\d\d"', f'"{s["upstream_version"]}"', new)
        packs = packs.replace(row, new)
    write(PACKS, packs)
    print(len(inside), "inside,", len(shelf), "to fetch")


main()
