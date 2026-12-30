//! What is fetched once and kept by the host: the roots of the words, and other readings.
//! Both arrive as their publishers wrote them, are compared with a checksum, and are turned into
//! the shorter file the host keeps.
use crate::data::{quran, AYAHS};
use crate::text;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock, RwLock};

/// A word with a root: numbers into `Roots::roots` and `Roots::lemmas`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Origin {
    pub root: usize,
    pub lemma: usize,
    /// 0 for a noun; 1 past, 2 present, 3 command for a verb.
    pub verb: u8,
    /// The verb form, 1 to 11; 0 where the source names none.
    pub form: u8,
}

pub struct Roots {
    pub roots: Vec<String>,
    pub lemmas: Vec<String>,
    /// For every ayah one entry a word; `None` for words without a root.
    pub words: Vec<Vec<Option<Origin>>>,
}

pub struct Verse {
    pub surah: usize,
    /// The number in that mushaf; it may differ from the one here.
    pub number: usize,
    pub text: String,
    /// The same passage in the numbering of Hafs, as ayah indices.
    pub hafs: Vec<usize>,
}

pub struct Published {
    pub id: &'static str,
    pub en: &'static str,
    pub tr: &'static str,
    pub source: &'static str,
    pub version: &'static str,
    pub url: &'static str,
    pub sha256: &'static str,
    pub kb: usize,
    /// Its record in the Open Islamic Repo; empty where there is none.
    pub oir: &'static str,
}

/// The commit of the Open Islamic Repo the checksums belong to; see DATA_SOURCES.md.
macro_rules! shelf {
    ($path:literal) => {
        concat!("https://raw.githubusercontent.com/openislamicrepo/openislamicrepo/a9a92eed0b8d292e09d00aaa3928901b66eb506b/", $path)
    };
}
pub const SHELF: &str = shelf!("");

#[allow(clippy::too_many_arguments)]
const fn reading(id: &'static str, en: &'static str, tr: &'static str, version: &'static str, url: &'static str, sha256: &'static str, oir: &'static str, kb: usize) -> Published {
    Published { id, en, tr, source: "Quranpedia.net", version, url, sha256, oir, kb }
}

pub const READINGS: &[Published] = &[
    reading("warsh", "Nafi, as Warsh passed it on", "Nâfi' kıraati, Verş rivayeti", "2026-09-29", shelf!("text/quranpedia/warsh-2026-09-29.json"), "f9d98e5089add2626479936ca48b8904508f208a5350855aa00ee8aa7b2b61aa", "oir-000137.ar.13", 2052),
    reading("qalun", "Nafi, as Qalun passed it on", "Nâfi' kıraati, Kâlûn rivayeti", "2026-09-30", shelf!("text/quranpedia/qalun-2026-09-30.json"), "ece0a2b0efe44d496211c595d0a34f495413bc93f78fba8095a666e2048d1303", "oir-000137.ar.14", 2047),
    reading("duri", "Abu Amr, as ad-Duri passed it on", "Ebû Amr kıraati, Dûrî rivayeti", "2026-12-27", shelf!("text/quranpedia/duri-2026-12-27.json"), "0c802aac7ac446495d5a2765a011d8d1c2f0c1ddcc7fc417bfb68e601022b440", "oir-000137.ar.15", 2049),
    reading("susi", "Abu Amr, as as-Susi passed it on", "Ebû Amr kıraati, Sûsî rivayeti", "2026-10-01", shelf!("text/quranpedia/susi-2026-10-01.json"), "f7fbfb6f78732ae5408e47a79ad762baff4e5a232034bf46f25ee324737b6c93", "oir-000137.ar.16", 2041),
    reading("shubah", "Asim, as Shubah passed it on", "Âsım kıraati, Şu'be rivayeti", "2026-12-27", shelf!("text/quranpedia/shubah-2026-12-27.json"), "c42944cb064846c51bc218e2de6b2124655723462aa591796d43278e51ffa2f4", "oir-000137.ar.17", 2009),
    Published { id: "indopak", en: "Hafs, in the Indo-Pak script", tr: "Hafs rivayeti, Hint-Pakistan yazımı", source: "DigitalKhatt", version: "", url: shelf!("text/quran-json/digitalkhatt.json"), sha256: "cd4901ed2b9d47038379a3b0e81e767988663ee6d4516a9832eb98335927b85d", oir: "oir-000137.ar.10", kb: 1754 },
];

pub const ROOTS: Published = Published {
    id: "roots",
    en: "Roots and dictionary forms",
    tr: "Kökler ve sözlük biçimleri",
    source: "Quranic Arabic Corpus",
    version: "0.4",
    url: "https://raw.githubusercontent.com/mustafa0x/quran-morphology/8f38b39016824284f9ed16ae15069ff9102c4acf/quran-morphology.txt",
    sha256: "742bfac59941b2cb09736d5b7aae694af50792261fb8450cbf6afafcc340645f",
    kb: 6175,
    oir: "",
};

static OPEN_ROOTS: RwLock<Option<Arc<Roots>>> = RwLock::new(None);
static OPEN_GRAMMAR: RwLock<Option<Arc<Grammar>>> = RwLock::new(None);
static OPEN_TAFSIRS: RwLock<BTreeMap<String, Arc<Vec<Remark>>>> = RwLock::new(BTreeMap::new());
static OPEN_READINGS: RwLock<BTreeMap<String, Arc<Vec<Verse>>>> = RwLock::new(BTreeMap::new());

pub fn roots() -> Option<Arc<Roots>> {
    OPEN_ROOTS.read().unwrap().clone()
}
pub fn grammar() -> Option<Arc<Grammar>> {
    OPEN_GRAMMAR.read().unwrap().clone()
}
/// By the name of `Tafsir::shelf_name`.
pub fn open_tafsir(name: &str) -> Option<Arc<Vec<Remark>>> {
    OPEN_TAFSIRS.read().unwrap().get(name).cloned()
}
/// Is it in memory, whatever it is?
pub fn is_open(name: &str) -> bool {
    match name.split_once('.') {
        None if name == ROOTS.id => roots().is_some(),
        None => name == "grammar" && grammar().is_some(),
        Some(("reading", id)) => open_reading(id).is_some(),
        Some(_) => open_tafsir(name).is_some(),
    }
}
pub fn open_reading(id: &str) -> Option<Arc<Vec<Verse>>> {
    OPEN_READINGS.read().unwrap().get(id).cloned()
}
/// The name under which the host keeps a reading; no translation may take it.
pub fn shelf_name(id: &str) -> String {
    format!("reading.{id}")
}
pub fn is_reserved(id: &str) -> bool {
    id == ROOTS.id || id == "grammar" || id.starts_with("reading.") || id.starts_with("tafsir.")
}
pub fn close(name: &str) {
    if name == ROOTS.id {
        *OPEN_ROOTS.write().unwrap() = None;
    } else if name == "grammar" {
        *OPEN_GRAMMAR.write().unwrap() = None;
    } else if name.starts_with("tafsir.") {
        OPEN_TAFSIRS.write().unwrap().remove(name);
    } else if let Some(id) = name.strip_prefix("reading.") {
        OPEN_READINGS.write().unwrap().remove(id);
    }
}

/// Takes the file the host kept. `None` when it is a translation instead.
pub fn open(v: &Value) -> Option<Result<(), String>> {
    match v["kind"].as_str()? {
        "roots" => Some(parse_roots(v).map(|r| *OPEN_ROOTS.write().unwrap() = Some(Arc::new(r)))),
        "reading" => Some(parse_reading(v).map(|(id, r)| {
            OPEN_READINGS.write().unwrap().insert(id, Arc::new(r));
        })),
        "grammar" => Some(parse_grammar(v).map(|g| *OPEN_GRAMMAR.write().unwrap() = Some(Arc::new(g)))),
        "tafsir" => Some(parse_tafsir(v).map(|(id, t)| {
            OPEN_TAFSIRS.write().unwrap().insert(id, Arc::new(t));
        })),
        k => Some(Err(format!("unknown kind \"{k}\""))),
    }
}
fn parse_roots(v: &Value) -> Result<Roots, String> {
    let (roots, lemmas) = (table_of(v, "roots"), table_of(v, "lemmas"));
    let words: Vec<Vec<Option<Origin>>> = v["words"].as_array().into_iter().flatten().map(|a| {
        a.as_array().into_iter().flatten().map(|w| {
            let n = |i: usize| w[i].as_u64().map(|n| n as usize);
            Some(Origin { root: n(0)?, lemma: n(1)?, verb: n(2)? as u8, form: n(3)? as u8 }).filter(|o| o.root < roots.len() && o.lemma < lemmas.len())
        }).collect()
    }).collect();
    if fits(&words) { Ok(Roots { roots, lemmas, words }) } else { Err("the roots do not fit the words of the text".into()) }
}
fn parse_reading(v: &Value) -> Result<(String, Vec<Verse>), String> {
    let verses: Vec<Verse> = v["ayahs"].as_array().into_iter().flatten().filter_map(|a| {
        let hafs: Vec<usize> = a[3].as_array()?.iter().filter_map(|h| h.as_u64().map(|h| h as usize)).collect();
        Some(Verse { surah: a[0].as_u64()? as usize, number: a[1].as_u64()? as usize, text: a[2].as_str()?.to_string(), hafs })
    }).collect();
    let id = v["id"].as_str().and_then(|i| i.strip_prefix("reading.")).unwrap_or("").to_string();
    let whole = verses.len() > 6000 && verses.iter().all(|a| (1..=114).contains(&a.surah) && !a.hafs.is_empty() && a.hafs.iter().all(|&h| h < AYAHS));
    if whole && !id.is_empty() { Ok((id, verses)) } else { Err("not a whole reading".into()) }
}

/// Turns a published reading into the file to keep.
pub fn shape_reading(id: &str, raw: &str) -> Result<Value, String> {
    let v: Value = serde_json::from_str(raw).map_err(|e| e.to_string())?;
    let mut out = vec![];
    for s in &quran().surahs {
        let mut verses: Vec<&Value> = v[s.number.to_string()].as_array().into_iter().flatten().collect();
        verses.sort_by_key(|x| x["verse"].as_u64());
        for x in verses {
            let n = x["verse"].as_u64().unwrap_or(0) as usize;
            let hafs: Vec<usize> = match x["number_in_hafs"].as_array() {
                Some(h) => h.iter().filter_map(|h| h.as_u64().map(|h| h as usize)).collect(),
                // Indo-Pak mushafs do not number the basmala and divide the last ayah instead
                None if s.number == 1 => vec![(n + 1).min(7)],
                None => vec![n],
            };
            if hafs.iter().any(|h| !(1..=s.ayahs).contains(h)) {
                return Err(format!("{}:{n} points outside the surah", s.number));
            }
            out.push(json!([s.number, n, x["text"], hafs.iter().map(|h| s.first + h - 1).collect::<Vec<_>>()]));
        }
    }
    Ok(json!({ "kind": "reading", "id": shelf_name(id), "ayahs": out }))
}

/// A part of a word as the corpus divides it: its letters, noun, verb or particle, and what is said of it.
struct Part<'a> {
    form: &'a str,
    class: &'a str,
    tags: Vec<&'a str>,
}
impl Part<'_> {
    fn tag(&self, k: &str) -> Option<&str> {
        self.tags.iter().find_map(|t| t.strip_prefix(k))
    }
}
/// The corpus, laid on the words of the Tanzil text: ayahs, words, parts.
fn corpus(raw: &str) -> Result<Vec<Vec<Vec<Part<'_>>>>, String> {
    let mut found: HashMap<(usize, usize), Vec<Vec<Part>>> = HashMap::new();
    for line in raw.lines().filter(|l| !l.is_empty()) {
        let cells: Vec<&str> = line.split('\t').collect();
        let at: Vec<usize> = cells[0].split(':').filter_map(|n| n.parse().ok()).collect();
        let ([s, a, w, _], [_, form, class, tags]) = (&at[..], &cells[..]) else { return Err(format!("unexpected line: {line}")) };
        let words = found.entry((*s, *a)).or_default();
        if words.len() < *w {
            words.push(vec![]);
        }
        words.last_mut().unwrap().push(Part { form, class, tags: tags.split('|').collect() });
    }
    let bones = |s: &str| text::skeleton(&text::fold(s)).chars().count();
    quran().ayahs.iter().map(|a| {
        let theirs = found.remove(&(a.surah, a.number)).unwrap_or_default();
        let wrong = |n: usize| Err(format!("{}:{} has other words in the source, near word {n}", a.surah, a.number));
        let whole = |s: &str| text::skeleton(&text::fold(s));
        let mut theirs = theirs.into_iter();
        let mut out: Vec<Vec<Part>> = vec![];
        let divided = theirs.len() != a.words.len();
        while out.len() < a.words.len() {
            let Some(parts) = theirs.next() else { return wrong(out.len()) };
            let form: String = parts.iter().map(|p| p.form).collect();
            let mut mine = 1;
            let written = |n: usize| a.words[out.len()..(out.len() + n).min(a.words.len())].iter().map(|w| text::cut(a.text, w.start, w.end)).collect::<String>();
            // in four places the text here has two words where the source has one
            while divided && bones(&written(mine)) < bones(&form) && out.len() + mine < a.words.len() {
                mine += 1;
            }
            let (here, there) = (whole(&written(mine)), whole(&form));
            if !(here.contains(&there) || there.contains(&here)) {
                return wrong(out.len() + 1);
            }
            let first = out.len();
            out.resize_with(first + mine, Vec::new);
            let (mut w, mut used) = (first, 0);
            for p in parts {
                let room = bones(&text::cut(a.text, a.words[w].start, a.words[w].end));
                if w + 1 < first + mine && used >= room {
                    (w, used) = (w + 1, 0);
                }
                used += bones(p.form);
                out[w].push(p);
            }
        }
        if theirs.next().is_some() { wrong(out.len()) } else { Ok(out) }
    }).collect()
}
fn table_of(v: &Value, k: &str) -> Vec<String> {
    v[k].as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect()
}

/// Turns the corpus into the file of roots: one entry for every word.
pub fn shape_roots(raw: &str) -> Result<Value, String> {
    let (mut roots, mut lemmas) = (Table::default(), Table::default());
    let words: Vec<Value> = corpus(raw)?.iter().map(|a| a.iter().map(|w| {
        w.iter().find_map(|p| Some((p, p.tag("ROOT:")?))).map_or(json!(0), |(p, r)| {
            let verb = if p.class != "V" { 0 } else { p.tags.iter().find_map(|t| ["PERF", "IMPF", "IMPV"].iter().position(|x| x == t)).map_or(0, |i| i + 1) };
            json!([roots.number(r), lemmas.number(p.tag("LEM:").unwrap_or("")), verb, p.tag("VF:").and_then(|n| n.parse::<u8>().ok()).unwrap_or(0)])
        })
    }).collect()).collect();
    Ok(json!({ "kind": "roots", "id": ROOTS.id, "roots": roots.list, "lemmas": lemmas.list, "words": words }))
}

/// A part of a word: numbers into the tables of `Grammar`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub form: usize,
    pub tags: usize,
    pub lemma: usize,
}
pub struct Grammar {
    pub forms: Vec<String>,
    /// As in the corpus, without root and lemma: `V|IMPF|VF:1|1P|MOOD:IND`.
    pub tags: Vec<String>,
    pub lemmas: Vec<String>,
    pub words: Vec<Vec<Vec<Piece>>>,
}
/// Turns the corpus into the file of grammar: every part of every word.
pub fn shape_grammar(raw: &str) -> Result<Value, String> {
    let (mut forms, mut kinds, mut lemmas) = (Table::default(), Table::default(), Table::default());
    let words: Vec<Value> = corpus(raw)?.iter().map(|a| a.iter().map(|w| w.iter().map(|p| {
        let tags = std::iter::once(p.class).chain(p.tags.iter().copied().filter(|t| !t.starts_with("ROOT:") && !t.starts_with("LEM:"))).collect::<Vec<_>>().join("|");
        json!([forms.number(p.form), kinds.number(&tags), lemmas.number(p.tag("LEM:").unwrap_or(""))])
    }).collect::<Value>()).collect()).collect();
    Ok(json!({ "kind": "grammar", "id": "grammar", "forms": forms.list, "tags": kinds.list, "lemmas": lemmas.list, "words": words }))
}
fn parse_grammar(v: &Value) -> Result<Grammar, String> {
    let (forms, tags, lemmas) = (table_of(v, "forms"), table_of(v, "tags"), table_of(v, "lemmas"));
    let words: Vec<Vec<Vec<Piece>>> = v["words"].as_array().into_iter().flatten().map(|a| a.as_array().into_iter().flatten().map(|w| w.as_array().into_iter().flatten().filter_map(|p| {
        let n = |i: usize| p[i].as_u64().map(|n| n as usize);
        Some(Piece { form: n(0)?, tags: n(1)?, lemma: n(2)? }).filter(|p| p.form < forms.len() && p.tags < tags.len() && p.lemma < lemmas.len())
    }).collect()).collect()).collect();
    if fits(&words) { Ok(Grammar { forms, tags, lemmas, words }) } else { Err("the grammar does not fit the words of the text".into()) }
}
fn fits<T>(words: &[Vec<T>]) -> bool {
    words.len() == AYAHS && words.iter().zip(&quran().ayahs).all(|(w, a)| w.len() == a.words.len())
}

/// A commentary of the Open Islamic Repo that is divided by ayahs, fetched surah by surah.
pub struct Tafsir {
    pub id: String,
    pub tr: String,
    pub en: String,
    pub ar: String,
    pub author_tr: String,
    pub author_en: String,
    pub died: u64,
    pub died_ce: u64,
    pub oir: String,
    pub kb: usize,
    folder: String,
    /// The git ids of its 114 files; zeros where it has nothing on a surah.
    files: &'static [u8],
}
pub fn tafsirs() -> &'static [Tafsir] {
    static T: OnceLock<Vec<Tafsir>> = OnceLock::new();
    T.get_or_init(|| {
        let rows: Vec<Value> = serde_json::from_str(include_str!("../data/tafsirs.json")).unwrap();
        rows.iter().zip(include_bytes!("../data/tafsirs.bin").chunks_exact(114 * 20)).map(|(r, files)| {
            let (s, n) = (|k: &str| r[k].as_str().unwrap().to_string(), |k: &str| r[k].as_u64().unwrap());
            Tafsir { id: s("id"), tr: s("tr"), en: s("en"), ar: s("ar"), author_tr: s("author_tr"), author_en: s("author_en"), died: n("died"), died_ce: n("died_ce"), oir: s("oir"), kb: n("kb") as usize, folder: s("folder"), files }
        }).collect()
    })
}
impl Tafsir {
    fn file(&self, surah: usize) -> &[u8] {
        &self.files[(surah - 1) * 20..surah * 20]
    }
    pub fn has(&self, surah: usize) -> bool {
        self.file(surah).iter().any(|b| *b != 0)
    }
    /// The name under which the host keeps a surah of it.
    pub fn shelf_name(&self, surah: usize) -> String {
        format!("tafsir.{}.{surah}", self.id)
    }
    pub fn url(&self, surah: usize) -> String {
        format!("{SHELF}text/tafsir-api/{}/{surah}.json", self.folder)
    }
    /// Turns the published file into the one to keep. The source repeats an explanation under every
    /// ayah it belongs to; here it stands once, with its first and last ayah.
    pub fn shape(&self, surah: usize, raw: &str) -> Result<Value, String> {
        if crate::sha1::blob(raw.as_bytes()) != self.file(surah) {
            return Err("changed".into());
        }
        let v: Vec<Value> = serde_json::from_str(raw).map_err(|e| e.to_string())?;
        let mut parts: Vec<(u64, u64, &str)> = vec![];
        for a in &v {
            let (n, t) = (a["ayah"].as_u64().unwrap_or(0), a["text"].as_str().unwrap_or("").trim());
            match parts.last_mut().filter(|p| p.1 + 1 == n && p.2 == t) {
                Some(p) => p.1 = n,
                None => parts.push((n, n, t)),
            }
        }
        Ok(json!({ "kind": "tafsir", "id": self.shelf_name(surah), "parts": parts }))
    }
}
/// An explanation and the ayahs it belongs to, first and last, by their numbers in the surah.
#[derive(Clone)]
pub struct Remark {
    pub first: usize,
    pub last: usize,
    pub text: String,
}
fn parse_tafsir(v: &Value) -> Result<(String, Vec<Remark>), String> {
    let id = v["id"].as_str().unwrap_or("").to_string();
    let surah = id.rsplit('.').next().and_then(|s| s.parse::<usize>().ok()).filter(|s| (1..=114).contains(s)).ok_or("no surah")?;
    let parts: Vec<Remark> = v["parts"].as_array().into_iter().flatten().filter_map(|p| Some(Remark { first: p[0].as_u64()? as usize, last: p[1].as_u64()? as usize, text: p[2].as_str()?.to_string() })).collect();
    let most = quran().surahs[surah - 1].ayahs;
    if !parts.is_empty() && parts.iter().all(|p| p.first >= 1 && p.first <= p.last && p.last <= most) { Ok((id, parts)) } else { Err("not a commentary".into()) }
}
#[derive(Default)]
struct Table {
    ids: HashMap<String, usize>,
    list: Vec<String>,
}
impl Table {
    fn number(&mut self, s: &str) -> usize {
        *self.ids.entry(s.to_string()).or_insert_with(|| {
            self.list.push(s.to_string());
            self.list.len() - 1
        })
    }
}

/// How a word is written, without vowels and without hamza: the ground on which two readings are compared.
pub fn letters(word: &str) -> String {
    let (mut out, mut before) = (String::new(), ' ');
    for c in word.chars() {
        match c {
            // a small alif right on its yeh or waw, as in مُوسَىٰ and ٱلصَّلَوٰةَ, is read instead of it
            '\u{670}' if matches!(before, 'ى' | 'ي' | 'و') => {
                out.pop();
                out.push('ا');
            }
            '\u{670}' | 'ٱ' | 'آ' | 'أ' | 'إ' => out.push('ا'),
            'ى' | 'ی' | 'ې' | 'ئ' | 'ے' => out.push('ي'),
            'ؤ' => out.push('و'),
            'ک' => out.push('ك'),
            'ڧ' => out.push('ق'),
            'ڢ' => out.push('ف'),
            'ہ' | 'ھ' | 'ە' => out.push('ه'),
            'ء' | '\u{640}' | '\u{6e5}' | '\u{6e6}' => {}
            c if text::is_harakat(c) => {}
            c if text::is_arabic(&c.to_string()) => out.push(c),
            _ => {}
        }
        before = c;
    }
    while out.contains("اا") {
        out = out.replace("اا", "ا");
    }
    // Hafs writes Abraham without its yeh in al-Baqara only
    if out.ends_with("ابراهم") { out.replace("ابراهم", "ابراهيم") } else { out }
}

/// Neighbouring verses that together cover the same ayahs of Hafs: (verses, ayahs).
pub fn together(r: &[Verse]) -> Vec<(std::ops::Range<usize>, Vec<usize>)> {
    let mut out: Vec<(std::ops::Range<usize>, Vec<usize>)> = vec![];
    for (i, v) in r.iter().enumerate() {
        match out.last_mut().filter(|l| v.hafs.iter().any(|h| l.1.contains(h))) {
            Some(l) => {
                l.0.end = i + 1;
                v.hafs.iter().for_each(|h| if !l.1.contains(h) { l.1.push(*h) });
            }
            None => out.push((i..i + 1, v.hafs.clone())),
        }
    }
    out
}

/// Runs of words that differ: (words here, words there), as index ranges.
pub fn differences(x: &[String], y: &[String]) -> Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    let (n, m) = (x.len(), y.len());
    let mut l = vec![vec![0u16; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            l[i][j] = if x[i] == y[j] { l[i + 1][j + 1] + 1 } else { l[i + 1][j].max(l[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut out) = (0, 0, vec![]);
    while i < n || j < m {
        if i < n && j < m && x[i] == y[j] {
            (i, j) = (i + 1, j + 1);
            continue;
        }
        let (a, b) = (i, j);
        while (i < n || j < m) && !(i < n && j < m && x[i] == y[j]) {
            if j == m || (i < n && l[i + 1][j] >= l[i][j + 1]) { i += 1 } else { j += 1 }
        }
        out.push((a..i, b..j));
    }
    out
}
