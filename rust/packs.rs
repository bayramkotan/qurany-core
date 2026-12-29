//! What is fetched once and kept by the host: the roots of the words, and other readings.
//! Both arrive as their publishers wrote them, are compared with a checksum, and are turned into
//! the shorter file the host keeps.
use crate::data::{quran, AYAHS};
use crate::text;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, RwLock};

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
}

/// The commit of the Open Islamic Repo the checksums belong to; see DATA_SOURCES.md.
macro_rules! shelf {
    ($path:literal) => {
        concat!("https://raw.githubusercontent.com/openislamicrepo/openislamicrepo/fb4fc65ec3111a11ba7cb92520c1b7f891e7f9f7/", $path)
    };
}
pub const SHELF: &str = shelf!("");

const fn reading(id: &'static str, en: &'static str, tr: &'static str, version: &'static str, url: &'static str, sha256: &'static str, kb: usize) -> Published {
    Published { id, en, tr, source: "Quranpedia.net", version, url, sha256, kb }
}

pub const READINGS: &[Published] = &[
    reading("warsh", "Nafi, as Warsh passed it on", "Nâfi' kıraati, Verş rivayeti", "2026-09-29", shelf!("text/quranpedia/warsh-2026-09-29.json"), "f9d98e5089add2626479936ca48b8904508f208a5350855aa00ee8aa7b2b61aa", 2052),
    reading("qalun", "Nafi, as Qalun passed it on", "Nâfi' kıraati, Kâlûn rivayeti", "2026-09-30", shelf!("text/quranpedia/qalun-2026-09-30.json"), "ece0a2b0efe44d496211c595d0a34f495413bc93f78fba8095a666e2048d1303", 2047),
    reading("duri", "Abu Amr, as ad-Duri passed it on", "Ebû Amr kıraati, Dûrî rivayeti", "2026-12-27", shelf!("text/quranpedia/duri-2026-12-27.json"), "0c802aac7ac446495d5a2765a011d8d1c2f0c1ddcc7fc417bfb68e601022b440", 2049),
    reading("susi", "Abu Amr, as as-Susi passed it on", "Ebû Amr kıraati, Sûsî rivayeti", "2026-10-01", shelf!("text/quranpedia/susi-2026-10-01.json"), "f7fbfb6f78732ae5408e47a79ad762baff4e5a232034bf46f25ee324737b6c93", 2041),
    reading("shubah", "Asim, as Shubah passed it on", "Âsım kıraati, Şu'be rivayeti", "2026-12-27", shelf!("text/quranpedia/shubah-2026-12-27.json"), "c42944cb064846c51bc218e2de6b2124655723462aa591796d43278e51ffa2f4", 2009),
    Published { id: "indopak", en: "Hafs, in the Indo-Pak script", tr: "Hafs rivayeti, Hint-Pakistan yazımı", source: "DigitalKhatt", version: "", url: shelf!("text/quran-json/digitalkhatt.json"), sha256: "cd4901ed2b9d47038379a3b0e81e767988663ee6d4516a9832eb98335927b85d", kb: 1754 },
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
};

static OPEN_ROOTS: RwLock<Option<Arc<Roots>>> = RwLock::new(None);
static OPEN_READINGS: RwLock<BTreeMap<String, Arc<Vec<Verse>>>> = RwLock::new(BTreeMap::new());

pub fn roots() -> Option<Arc<Roots>> {
    OPEN_ROOTS.read().unwrap().clone()
}
pub fn open_reading(id: &str) -> Option<Arc<Vec<Verse>>> {
    OPEN_READINGS.read().unwrap().get(id).cloned()
}
/// The name under which the host keeps a reading; no translation may take it.
pub fn shelf_name(id: &str) -> String {
    format!("reading.{id}")
}
pub fn is_reserved(id: &str) -> bool {
    id == ROOTS.id || id.starts_with("reading.")
}
pub fn close(name: &str) {
    if name == ROOTS.id {
        *OPEN_ROOTS.write().unwrap() = None;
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
        k => Some(Err(format!("unknown kind \"{k}\""))),
    }
}
fn parse_roots(v: &Value) -> Result<Roots, String> {
    let list = |k: &str| -> Vec<String> { v[k].as_array().into_iter().flatten().filter_map(|s| s.as_str().map(String::from)).collect() };
    let (roots, lemmas) = (list("roots"), list("lemmas"));
    let words: Vec<Vec<Option<Origin>>> = v["words"].as_array().into_iter().flatten().map(|a| {
        a.as_array().into_iter().flatten().map(|w| {
            let n = |i: usize| w[i].as_u64().map(|n| n as usize);
            Some(Origin { root: n(0)?, lemma: n(1)?, verb: n(2)? as u8, form: n(3)? as u8 }).filter(|o| o.root < roots.len() && o.lemma < lemmas.len())
        }).collect()
    }).collect();
    let fits = words.len() == AYAHS && words.iter().zip(&quran().ayahs).all(|(w, a)| w.len() == a.words.len());
    if fits { Ok(Roots { roots, lemmas, words }) } else { Err("the roots do not fit the words of the text".into()) }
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

/// Turns the corpus into the file to keep: one entry for every word of the Tanzil text.
pub fn shape_roots(raw: &str) -> Result<Value, String> {
    struct Word {
        form: String,
        found: Option<[String; 2]>,
        verb: u8,
        vf: u8,
    }
    let mut corpus: HashMap<(usize, usize), Vec<Word>> = HashMap::new();
    for line in raw.lines() {
        let mut cells = line.split('\t');
        let (Some(at), Some(form), Some(class), Some(tags)) = (cells.next(), cells.next(), cells.next(), cells.next()) else { continue };
        let at: Vec<usize> = at.split(':').filter_map(|n| n.parse().ok()).collect();
        let [s, a, w, _] = at[..] else { return Err(format!("unexpected line: {line}")) };
        let words = corpus.entry((s, a)).or_default();
        if words.len() < w {
            words.push(Word { form: String::new(), found: None, verb: 0, vf: 0 });
        }
        let word = words.last_mut().unwrap();
        word.form += form;
        let tag = |k: &str| tags.split('|').find_map(|t| t.strip_prefix(k));
        if let (Some(root), None) = (tag("ROOT:"), &word.found) {
            word.found = Some([root.to_string(), tag("LEM:").unwrap_or("").to_string()]);
            word.vf = tag("VF:").and_then(|n| n.parse().ok()).unwrap_or(0);
            word.verb = if class != "V" { 0 } else { tags.split('|').find_map(|t| ["PERF", "IMPF", "IMPV"].iter().position(|x| *x == t)).map_or(0, |i| i as u8 + 1) };
        }
    }
    let bones = |s: &str| text::skeleton(&text::fold(s));
    let (mut roots, mut lemmas) = (Table::default(), Table::default());
    let mut out = vec![];
    for a in &quran().ayahs {
        let theirs = corpus.remove(&(a.surah, a.number)).unwrap_or_default();
        let mut row = vec![];
        let (mut t, mut used) = (0, String::new());
        for w in &a.words {
            let mine = bones(&text::cut(a.text, w.start, w.end));
            let Some(x) = theirs.get(t) else { return Err(format!("{}:{} has fewer words in the source", a.surah, a.number)) };
            // a word the text here divides is counted once, at its first part
            row.push(x.found.as_ref().filter(|_| used.is_empty()).map_or(json!(0), |[r, l]| json!([roots.number(r), lemmas.number(l), x.verb, x.vf])));
            used += &mine;
            // in four places the text here has two words where the source has one
            if theirs.len() == a.words.len() || used.chars().count() >= bones(&x.form).chars().count() {
                let whole = bones(&x.form);
                if !(whole.contains(&used) || used.contains(&whole)) {
                    return Err(format!("{}:{} has other words in the source: {whole} {used}", a.surah, a.number));
                }
                (t, used) = (t + 1, String::new());
            }
        }
        if t != theirs.len() {
            return Err(format!("{}:{} has more words in the source", a.surah, a.number));
        }
        out.push(row);
    }
    Ok(json!({ "kind": "roots", "id": ROOTS.id, "roots": roots.list, "lemmas": lemmas.list, "words": out }))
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
