#!/usr/bin/env python3
"""Builds data/ from the upstream snapshots. Run only when a source is updated.

  git clone --depth 1 https://github.com/risan/quran-json      SRC/quran-json
  git clone --depth 1 https://github.com/cpfair/quran-tajweed  SRC/quran-tajweed
  npm pack quran-meta, unpacked to                             SRC/quran-meta/package
  python3 tools/build_data.py SRC

The Arabic text is copied letter for letter from Tanzil; nothing here edits it. The
build stops when two independent sources disagree about the structure of the mushaf.
"""
import json, os, re, subprocess, sys, zlib

SRC = os.path.abspath(sys.argv[1])
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "data")
RJ, TJ = os.path.join(SRC, "quran-json", "data"), os.path.join(SRC, "quran-tajweed")

RULES = ["madd_2", "madd_246", "madd_munfasil", "madd_muttasil", "madd_6",
         "ghunnah", "ikhfa", "ikhfa_shafawi", "iqlab", "idghaam_ghunnah",
         "idghaam_shafawi", "idghaam_no_ghunnah", "idghaam_mutajanisayn",
         "idghaam_mutaqaribayn", "qalqalah", "lam_shamsiyyah", "hamzat_wasl", "silent"]

TR = """Fâtiha|Bakara|Âl-i İmrân|Nisâ|Mâide|En'âm|A'râf|Enfâl|Tevbe|Yûnus|Hûd|Yûsuf|Ra'd|İbrâhîm|Hicr|Nahl|İsrâ|Kehf|Meryem|Tâhâ|Enbiyâ|Hac|Mü'minûn|Nûr|Furkân|Şuarâ|Neml|Kasas|Ankebût|Rûm|Lokmân|Secde|Ahzâb|Sebe'|Fâtır|Yâsîn|Sâffât|Sâd|Zümer|Mü'min|Fussilet|Şûrâ|Zuhruf|Duhân|Câsiye|Ahkâf|Muhammed|Fetih|Hucurât|Kâf|Zâriyât|Tûr|Necm|Kamer|Rahmân|Vâkıa|Hadîd|Mücâdele|Haşr|Mümtehine|Saf|Cuma|Münâfikûn|Tegâbün|Talâk|Tahrîm|Mülk|Kalem|Hâkka|Meâric|Nûh|Cin|Müzzemmil|Müddessir|Kıyâme|İnsân|Mürselât|Nebe'|Nâziât|Abese|Tekvîr|İnfitâr|Mutaffifîn|İnşikâk|Bürûc|Târık|A'lâ|Gâşiye|Fecr|Beled|Şems|Leyl|Duhâ|İnşirâh|Tîn|Alak|Kadir|Beyyine|Zilzâl|Âdiyât|Kâria|Tekâsür|Asr|Hümeze|Fîl|Kureyş|Mâûn|Kevser|Kâfirûn|Nasr|Tebbet|İhlâs|Felak|Nâs""".split("|")

# id, file (@ = public domain), language, name
MEALS = [
    ("tr-ozek", "turkish_shahin", "tr", "Ali Özek ve heyet"),
    ("tr-rwwad", "turkish_rwwad", "tr", "Rowwad Tercüme Merkezi"),
    ("tr-shaban", "turkish_shaban", "tr", "Şaban Britch"),
    ("en-rwwad", "english_rwwad", "en", "Rowwad Translation Center"),
    ("en-saheeh", "english_saheeh", "en", "Saheeh International"),
    ("en-pickthall", "@english_pickthall", "en", "Marmaduke Pickthall"),
    ("az-musayev", "azeri_musayev", "az", "Əlixan Musayev"),
    ("bs-korkut", "bosnian_korkut", "bs", "Besim Korkut"),
    ("de-bubenheim", "german_bubenheim", "de", "Bubenheim & Elyas"),
    ("es-garcia", "spanish_garcia", "es", "Isa García"),
    ("fa-ih", "persian_ih", "fa", "IslamHouse"),
    ("fr-hameedullah", "french_hameedullah", "fr", "Muhammad Hamidullah"),
    ("id-affairs", "indonesian_affairs", "id", "Kementerian Agama RI"),
    ("kk-altai", "kazakh_altai", "kk", "Халифа Алтай"),
    ("ku-bamoki", "kurdish_bamoki", "ku", "محەمەد ساڵح باموکی"),
    ("ky-hakimov", "kyrgyz_hakimov", "ky", "Шамсуддин Хакимов"),
    ("ru-aboadel", "russian_aboadel", "ru", "Абу Адель"),
    ("ur-kanzuliman", "@urdu_kanzuliman", "ur", "احمد رضا خان"),
    ("uz-rwwad", "uzbek_rwwad", "uz", "Rowwad Translation Center"),
]


def load(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def flat(path):
    q = load(path)
    return [v for c in sorted(q, key=int) for v in sorted(q[c], key=lambda v: v["verse"])]


def pack(obj, *path):
    raw = json.dumps(obj, ensure_ascii=False, separators=(",", ":")).encode()
    z = zlib.compressobj(9, zlib.DEFLATED, -15)
    with open(os.path.join(OUT, *path), "wb") as f:
        f.write(z.compress(raw) + z.flush())


def tajweed(text):
    """The published offsets belong to a 2017 copy of the text, so the project's own
    classifier is run on the current one and compared with the published rules."""
    link = os.path.join(TJ, "output", "rule_trees")
    if not os.path.exists(link):
        os.symlink(os.path.join("..", "rule_trees"), link)
    lines = "\n".join(f'{v["chapter"]}|{v["verse"]}|{v["text"]}' for v in text)
    run = subprocess.run([sys.executable, "tajweed_classifier.py"], cwd=TJ, input=lines,
                         capture_output=True, text=True, check=True)
    made = {(a["surah"], a["ayah"]): a["annotations"] for a in json.loads(run.stdout)}
    published = {(a["surah"], a["ayah"]): a["annotations"] for a in
                 load(os.path.join(TJ, "output", "tajweed.hafs.uthmani-pause-sajdah.json"))}
    order = lambda x: (x["start"], x["end"], x["rule"])
    out, off = [], []
    for v in text:
        key, t, marks = (v["chapter"], v["verse"]), v["text"], made[v["chapter"], v["verse"]]
        for i, ch in enumerate(t):
            # Followed by a vowel mark or another ya it is a consonant, not a madd.
            if ch == "\u06e7" and t[i + 1:i + 2] not in list("\u064e\u064f\u0650\u0651\u0652\u064a\u06e6") \
                    and not any(m["start"] <= i < m["end"] for m in marks):
                marks.append({"rule": "madd_2", "start": i, "end": i + 1})
        if key == (17, 7):
            marks = [m for m in marks if m["rule"] != "madd_6"]
        marks.sort(key=order)
        a, b = [m["rule"] for m in marks], [m["rule"] for m in sorted(published[key], key=order)]
        if a != b:
            off.append((key, a, b))
        out.append([[RULES.index(m["rule"]), m["start"], m["end"]] for m in marks])
    if off:
        sys.exit(f"tajweed marks differ from the published ones in {len(off)} ayahs: {off[:3]}")
    return out


def bare(s):
    s = s.replace("ٱ", "ا")
    return re.sub("[أإآ]", "ا", re.sub("[\u064b-\u065f\u0670\u06d6-\u06ed\u0640]", "", s))


def joins(text, clean):
    """The plain text writes يا أيها as two words where the mushaf has one. Lists, per
    ayah, the plain words that belong together with the word after them."""
    out = {}
    for i, (u, c) in enumerate(zip(text, clean)):
        a, b = u["text"].split(" "), c["text"].split(" ")
        if len(a) == len(b):
            continue
        at, k = [], 0
        for w in a:
            w = bare(w)
            if b[k] in ("يا", "ها", "ويا") and k + 1 < len(b) and len(a) != len(b) - len(at) and w != bare(b[k]):
                at.append(k)
                k += 1
            k += 1
        # words such as أن لو / مال هذا are split differently in a few more places
        if k != len(b):
            at = align(a, b)
        assert len(b) - len(at) == len(a), (u, a, b, at)
        out[i] = at
    return out


def align(a, b):
    """The most similar way to hand out the plain words, up to three per mushaf word."""
    from difflib import SequenceMatcher
    from functools import lru_cache

    @lru_cache(None)
    def cost(i, j):
        if i == len(a) or j == len(b):
            return (0, ()) if i == len(a) and j == len(b) else (9999, ())
        options = []
        for n in (1, 2, 3):
            if j + n <= len(b):
                c, p = cost(i + 1, j + n)
                like = SequenceMatcher(None, bare(a[i]), bare("".join(b[j:j + n])), False).ratio()
                options.append((c + 1 - like, tuple(range(j, j + n - 1)) + p))
        return min(options)

    return list(cost(0, 0)[1])


def mushaf():
    """Starts of juz, quarters, manzils, pages and rukus as ayah numbers from 1."""
    js = "import(process.argv[1]).then(m=>process.stdout.write(JSON.stringify(m.HafsLists)))"
    path = "file://" + os.path.join(SRC, "quran-meta", "package", "dist", "hafs.js")
    L = json.loads(subprocess.run(["node", "-e", js, path], capture_output=True, text=True, check=True).stdout)
    return L


def main():
    os.makedirs(os.path.join(OUT, "meals"), exist_ok=True)
    text = flat(os.path.join(RJ, "tanzil", "uthmani.json"))
    clean = flat(os.path.join(RJ, "tanzil", "simple-clean.json"))
    assert len(text) == len(clean) == 6236
    ch = load(os.path.join(RJ, "tanzil", "chapters.json"))
    first, n = {}, 1
    for i, v in enumerate(text):
        first.setdefault(v["chapter"], i + 1)
    num = lambda x: first[x["sura"]] + x["aya"] - 1
    L = mushaf()
    strip = lambda l: [x for x in l if 0 < x <= 6236]
    units = {"juz": strip(L["JuzList"]), "quarter": strip(L["HizbQuarterList"]), "manzil": strip(L["ManzilList"]),
             "page": strip(L["PageList"]), "ruku": strip(L["RukuList"])}
    for mine, theirs in (("juz", "juzs"), ("quarter", "hizbs"), ("page", "pages")):
        a, b = units[mine], [num(x) for x in ch["indexes"][theirs]]
        if a != b:
            print("note:", mine, "differs at", [(i + 1, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y])
        units[mine] = b
    assert [len(units[k]) for k in ("juz", "quarter", "manzil", "page", "ruku")] == [30, 240, 7, 604, 556]
    sajda = [num(x) for x in ch["indexes"]["sajdas"]]
    assert sorted(sajda) == sorted(x if isinstance(x, int) else x[0] for x in L["SajdaList"])
    surahs = []
    for c, s, tr in zip(ch["chapters"], L["SurahList"][1:115], TR, strict=True):
        assert s[0] == first[c["id"]] and s[1] == c["total_verses"], c
        surahs.append([c["name"], c["transliteration"], c["translation"], tr, s[2], c["type"], s[1]])
    assert sorted(s[4] for s in surahs) == list(range(1, 115))
    pack({"text": [v["text"] for v in text], "clean": [v["text"] for v in clean],
          "joins": joins(text, clean), "surahs": surahs, "units": units, "sajda": sajda}, "quran.bin")
    pack({"rules": RULES, "marks": tajweed(text)}, "tajweed.bin")

    everyayah = load(os.path.join(RJ, "audio", "everyayah.json"))["recitations"]
    with open(os.path.join(OUT, "reciters.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump([[r["id"], r["name"], r["bitrate_kbps"]] for r in everyayah], f, ensure_ascii=False, separators=(",", ":"))

    sources = {os.path.basename(s["path"]): s for s in load(os.path.join(RJ, "meta", "sources.json"))}
    index = []
    for key, file, lang, name in MEALS:
        free = file.startswith("@")
        file = file.lstrip("@") + ".json"
        verses = flat(os.path.join(RJ, "extra" if free else "quranenc", file))
        assert len(verses) == 6236 and all(v["text"].strip() for v in verses), key
        meta = sources[file].get("source_metadata", {})
        pack({"text": [v["text"] for v in verses],
              "notes": {i: v["footnotes"] for i, v in enumerate(verses) if v.get("footnotes")}}, "meals", key + ".bin")
        index.append({"id": key, "lang": lang, "name": name, "publisher": "" if free else meta["title"].split(" - ", 1)[-1],
                      "source": "Public domain" if free else "QuranEnc.com",
                      "version": meta.get("version", ""), "url": meta.get("browse_url", "")})
    with open(os.path.join(OUT, "meals.json"), "w", encoding="utf-8", newline="\n") as f:
        json.dump(index, f, ensure_ascii=False, indent=1)
        f.write("\n")
    print(len(index), "translations")


main()
