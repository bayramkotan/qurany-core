//! Commentaries (tafsir), divided by ayahs, from the Open Islamic Repo. A surah is fetched when it is first read.
use super::act::{bring_checked, done, keep};
use crate::data::{oir_link, quran};
use crate::engine::{closest, Error, Result, Q};
use crate::packs::{self, tafsirs, Remark, Tafsir};
use crate::text;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

fn title(q: &Q, t: &Tafsir) -> String {
    let (a, b) = if q.tr { (&t.tr, &t.author_tr) } else { (&t.en, &t.author_en) };
    format!("{a}, {b}")
}
fn key(s: &str) -> String {
    text::name_key(s)
}
pub(super) fn known(q: &Q, s: &str) -> Result<&'static Tafsir> {
    let k = key(s);
    let names = |t: &Tafsir| [&t.id, &t.tr, &t.en, &t.author_tr, &t.author_en].map(|n| key(n));
    let all = tafsirs();
    if let Some(t) = all.iter().find(|t| names(t).contains(&k)).or_else(|| all.iter().find(|t| k.chars().count() > 3 && names(t).iter().any(|n| n.contains(&k)))) {
        return Ok(t);
    }
    let near = closest(&s.to_lowercase(), all.iter().map(|t| t.id.as_str())).map_or(String::new(), |n| format!(" {n}?"));
    q.err("tafsir", format!("No commentary \"{s}\".{near} All: qn tafsir list"), format!("\"{s}\" diye bir tefsir yok.{near} Hepsi: qn tafsir list"))
}
/// `--tafsir`, else the reader's setting, else al-Jalalayn, the shortest whole one.
fn chosen(q: &Q) -> Result<Vec<&'static Tafsir>> {
    let asked = q.get("tafsir").or_else(|| q.host.borrow().config("tafsir")).unwrap_or_else(|| "jalalayn".into());
    asked.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| known(q, s)).collect()
}
fn recorded(q: &Q, name: &str) -> bool {
    q.host.borrow().state.as_ref().is_some_and(|s| s["packs"].as_array().into_iter().flatten().any(|p| p["id"] == json!(name)))
}

enum Page {
    Here(Arc<Vec<Remark>>),
    /// The host was asked for it and will ask the same question again.
    Coming,
}
fn fetch(q: &Q, t: &Tafsir, surah: usize) -> Result<Page> {
    let name = t.shelf_name(surah);
    let sent = |raw: &str| t.shape(surah, raw).or_else(|_| q.err("changed", "The file did not arrive as expected; nothing was kept.", "Dosya beklendiği gibi gelmedi, hiçbir şey kaydedilmedi."));
    match bring_checked(q, &t.url(surah), sent)? {
        None => Ok(Page::Coming),
        Some(v) => {
            keep(q, &v, json!({ "id": name }))?;
            Ok(Page::Here(packs::open_tafsir(&name).unwrap()))
        }
    }
}
/// A surah of a commentary: from memory, from the reader's folder, or from the repo.
fn open(q: &Q, t: &Tafsir, surah: usize) -> Result<Page> {
    let name = t.shelf_name(surah);
    if !t.has(surah) {
        return Ok(Page::Here(Arc::new(vec![])));
    }
    if let Some(p) = packs::open_tafsir(&name) {
        return Ok(Page::Here(p));
    }
    // without records nothing can be fetched; the program around the engine may still have the file
    if q.host.borrow().state.is_none() || recorded(q, &name) {
        let get = format!("qn tafsir get {} {surah}", t.id);
        return Err(Error { code: "meal_not_loaded", message: q.say(&format!("{}, surah {surah}, is not here yet: {get}", t.id), &format!("{} tefsirinin {surah}. suresi henüz burada yok: {get}", t.id)), meal: Some(name) });
    }
    fetch(q, t, surah)
}
fn coming(q: &Q, t: &Tafsir, surah: usize) -> Result {
    let s = q.surah_name(surah);
    done(q, &format!("Fetching {}, {s} …", t.id), &format!("İndiriliyor: {}, {s} …", t.id))
}
macro_rules! page {
    ($q:expr, $t:expr, $surah:expr) => {
        match open($q, $t, $surah)? {
            Page::Here(p) => p,
            Page::Coming => return coming($q, $t, $surah),
        }
    };
}

pub fn list(q: &Q) -> Result {
    let rows: Vec<Value> = tafsirs().iter().map(|t| json!({ "id": t.id, "died": t.died, "surahs": (1..=114).filter(|s| t.has(*s)).count(), "kb": t.kb, "oir": oir_link(&t.oir), "name": title(q, t) })).collect();
    Ok(json!({ "count": rows.len(), "tafsirs": rows, "note": q.say("All in Arabic. A surah is fetched when you first read it: qn tafsir 112 --tafsir ibn-kathir", "Hepsi Arapça. Bir sure ilk okunduğunda indirilir: qn tafsir 112 --tafsir ibn-kathir") }))
}
fn here(q: &Q) -> Result<BTreeMap<&'static str, Vec<usize>>> {
    let s = q.state()?;
    let mut by: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for p in s["packs"].as_array().into_iter().flatten() {
        let Some((id, n)) = p["id"].as_str().and_then(|i| i.strip_prefix("tafsir.")).and_then(|i| i.rsplit_once('.')) else { continue };
        if let (Some(t), Ok(n)) = (tafsirs().iter().find(|t| t.id == id), n.parse()) {
            by.entry(&t.id).or_default().push(n);
        }
    }
    by.values_mut().for_each(|v| v.sort_unstable());
    Ok(by)
}
pub fn own(q: &Q) -> Result {
    let by = here(q)?;
    if by.is_empty() {
        return done(q, "Nothing yet. A surah is fetched when you first read it: qn tafsir 112", "Henüz yok. Bir sure ilk okunduğunda indirilir: qn tafsir 112");
    }
    Ok(json!({ "rows": by.iter().map(|(id, v)| json!({ "id": id, "surahs": v.len(), "which": numbers(v) })).collect::<Vec<_>>() }))
}
/// 1, 2, 3, 7 -> 1-3, 7
fn numbers(v: &[usize]) -> String {
    let mut runs: Vec<(usize, usize)> = vec![];
    for &n in v {
        match runs.last_mut().filter(|r| r.1 + 1 == n) {
            Some(r) => r.1 = n,
            None => runs.push((n, n)),
        }
    }
    runs.iter().map(|(a, b)| if a == b { a.to_string() } else { format!("{a}-{b}") }).collect::<Vec<_>>().join(", ")
}
pub fn info(q: &Q) -> Result {
    let t = known(q, &q.need("id")?)?;
    let there: Vec<usize> = (1..=114).filter(|s| t.has(*s)).collect();
    Ok(json!({ "id": t.id, "name": if q.tr { &t.tr } else { &t.en }, "arabic": t.ar, "author": if q.tr { &t.author_tr } else { &t.author_en }, "died": t.died, "died_ce": t.died_ce, "surahs": numbers(&there), "kb": t.kb, "source": "github.com/spa5k/tafsir_api", "oir": t.oir, "oir_url": oir_link(&t.oir) }))
}
pub fn get(q: &Q) -> Result {
    let t = known(q, &q.need("id")?)?;
    let mut want: Vec<usize> = match q.get("ref") {
        Some(r) => q.parse(&r)?.into_iter().flat_map(|(a, b)| quran().ayahs[a].surah..=quran().ayahs[b].surah).collect(),
        None => (1..=114).collect(),
    };
    want.retain(|s| t.has(*s));
    want.dedup();
    let count = want.len();
    if count == 0 {
        return done(q, "This commentary has nothing on that surah.", "Bu tefsirde o sure yok.");
    }
    for s in want {
        // what is written down but no longer on disk is fetched again
        if recorded(q, &t.shelf_name(s)) && (count > 1 || packs::is_open(&t.shelf_name(s))) {
            continue;
        }
        if let Page::Coming = fetch(q, t, s)? {
            return coming(q, t, s);
        }
    }
    done(q, &format!("Here: {}, {count} surahs.", title(q, t)), &format!("Burada: {}, {count} sure.", title(q, t)))
}
pub fn remove(q: &Q) -> Result {
    let t = known(q, &q.need("id")?)?;
    let mut s = q.state()?;
    let mine = format!("tafsir.{}.", t.id);
    let (gone, left): (Vec<Value>, Vec<Value>) = s["packs"].as_array().cloned().unwrap_or_default().into_iter().partition(|p| p["id"].as_str().is_some_and(|i| i.starts_with(&mine)));
    if gone.is_empty() {
        return q.err("tafsir", "It is not here, so there is nothing to remove.", "Zaten burada yok, kaldırılacak bir şey de yok.");
    }
    for id in gone.iter().filter_map(|p| p["id"].as_str()) {
        packs::close(id);
        q.host.borrow_mut().write.push((format!("~qurany/meals/{id}.json"), String::new()));
    }
    s["packs"] = json!(left);
    q.keep(s);
    done(q, &format!("Removed: {}, {} surahs.", t.id, gone.len()), &format!("Kaldırıldı: {}, {} sure.", t.id, gone.len()))
}

struct Entry {
    first: usize,
    last: usize,
    tafsir: &'static Tafsir,
    text: String,
}
/// What the chosen commentaries say on `ref`, each remark once. `Err(answer)` while something is on its way.
fn entries(q: &Q) -> Result<std::result::Result<Vec<Entry>, Value>> {
    let k = quran();
    let mut out: Vec<Entry> = vec![];
    for (a, b) in q.spans()? {
        for surah in k.ayahs[a].surah..=k.ayahs[b].surah {
            let base = k.surahs[surah - 1].first;
            for t in chosen(q)? {
                let p = match open(q, t, surah)? {
                    Page::Here(p) => p,
                    Page::Coming => return Ok(Err(coming(q, t, surah)?)),
                };
                out.extend(p.iter().map(|r| (base + r.first - 1, base + r.last - 1, r)).filter(|r| r.0 <= b && r.1 >= a).map(|(first, last, r)| Entry { first, last, tafsir: t, text: r.text.clone() }));
            }
        }
    }
    out.sort_by_key(|e| e.first);
    out.dedup_by(|a, b| a.first == b.first && a.tafsir.id == b.tafsir.id);
    Ok(Ok(out))
}
fn nothing(q: &Q) -> Result {
    let ids = chosen(q)?.iter().map(|t| t.id.as_str()).collect::<Vec<_>>().join(", ");
    done(q, &format!("{ids}: nothing on this ayah."), &format!("{ids}: bu ayetle ilgili bir şey yok."))
}
fn rows(q: &Q, e: Vec<Entry>, shorten: impl Fn(&str) -> String) -> Result {
    let k = quran();
    let mut by: BTreeMap<(usize, usize), Vec<Entry>> = BTreeMap::new();
    e.into_iter().for_each(|e| by.entry((e.first, e.last)).or_default().push(e));
    let rows: Vec<Value> = by.into_iter().map(|((a, b), e)| {
        let x = &k.ayahs[a];
        let place = if a == b { k.reference(a) } else { format!("{}-{}", k.reference(a), k.ayahs[b].number) };
        let mut v = json!({ "ref": place, "surah": x.surah, "ayah": x.number, "name": q.surah_name(x.surah), "text": k.ayahs[a..=b].iter().map(|x| x.text).collect::<Vec<_>>().join(" ۝ "),
            "meals": e.iter().map(|e| json!({ "id": e.tafsir.id, "name": title(q, e.tafsir), "oir": oir_link(&e.tafsir.oir), "text": shorten(&e.text) })).collect::<Vec<_>>() });
        if let [one] = &e[..] {
            v["reading"] = json!(one.tafsir.id);
        }
        v
    }).collect();
    Ok(json!({ "ayahs": rows }))
}
pub fn show(q: &Q) -> Result {
    match entries(q)? {
        Err(v) => Ok(v),
        Ok(e) if e.is_empty() => nothing(q),
        Ok(e) => rows(q, e, str::to_string),
    }
}
fn beginning(s: &str, n: usize) -> String {
    let w: Vec<&str> = s.split_whitespace().collect();
    if w.len() <= n { w.join(" ") } else { w[..n].join(" ") + " …" }
}
pub fn brief(q: &Q) -> Result {
    let n = q.within("n", Some(40), 5, 1000)?;
    match entries(q)? {
        Err(v) => Ok(v),
        Ok(e) if e.is_empty() => nothing(q),
        Ok(e) => rows(q, e, |s| beginning(s, n)),
    }
}
/// How much each says, longest first.
pub fn lengths(q: &Q) -> Result {
    let mut e = match entries(q)? {
        Err(v) => return Ok(v),
        Ok(e) => e,
    };
    if e.is_empty() {
        return nothing(q);
    }
    e.sort_by_key(|e| std::cmp::Reverse(e.text.chars().count()));
    let k = quran();
    Ok(json!({ "rows": e.iter().map(|e| json!({ "id": e.tafsir.id, "ref": k.reference(e.first), "to": k.reference(e.last), "words": e.text.split_whitespace().count() })).collect::<Vec<_>>() }))
}
/// The beginning of a remark with everything a reference needs.
pub fn cite(q: &Q) -> Result {
    let n = q.within("n", Some(40), 5, 1000)?;
    let e = match entries(q)? {
        Err(v) => return Ok(v),
        Ok(e) => e,
    };
    if e.is_empty() {
        return nothing(q);
    }
    let k = quran();
    let text = e.iter().map(|e| {
        let t = e.tafsir;
        let place = if e.first == e.last { k.reference(e.first) } else { format!("{}-{}", k.reference(e.first), k.ayahs[e.last].number) };
        format!("«{}»\n{} ({}), {place}. {} [{}]", beginning(&e.text, n), title(q, t), q.say(&format!("d. {}/{}", t.died, t.died_ce), &format!("ö. {}/{}", t.died, t.died_ce)), oir_link(&t.oir), t.oir)
    }).collect::<Vec<_>>().join("\n\n");
    Ok(json!({ "content": text }))
}
pub fn random(q: &Q) -> Result {
    let t = chosen(q)?[0];
    let (ids, mut rng) = (q.scope()?, q.rng()?);
    let k = quran();
    // where nothing is asked for, among the surahs that are here: a random ayah should not download
    let mine = here(q)?.remove(t.id.as_str()).unwrap_or_default();
    let ids: Vec<usize> = if q.get("in").is_none() && !mine.is_empty() { ids.into_iter().filter(|i| mine.contains(&k.ayahs[*i].surah)).collect() } else if q.get("in").is_none() { (k.surahs[111].first..crate::data::AYAHS).collect() } else { ids };
    let i = ids[rng.below(ids.len())];
    let a = &k.ayahs[i];
    let p = page!(q, t, a.surah);
    let Some(r) = p.iter().find(|r| r.first <= a.number && a.number <= r.last) else { return nothing(q) };
    let base = k.surahs[a.surah - 1].first;
    let mut v = rows(q, vec![Entry { first: base + r.first - 1, last: base + r.last - 1, tafsir: t, text: r.text.clone() }], str::to_string)?;
    v["seed"] = json!(rng.seed);
    Ok(v)
}
/// Does the word begin this way, also behind "and", "with", "for" and the article: والصبر, بالصبر, للصبر?
fn begins(word: &str, with: &str) -> bool {
    let and = word.strip_prefix(['و', 'ف']);
    [Some(word), and].into_iter().flatten().any(|w| {
        let to = w.strip_prefix(['ب', 'ل', 'ك']);
        [Some(w), to].into_iter().flatten().any(|w| w.starts_with(with) || w.strip_prefix("ال").is_some_and(|w| w.starts_with(with)))
            || w.strip_prefix("لل").is_some_and(|w| w.starts_with(with))
    })
}
/// Searches what is here; all words must stand in the same remark.
pub fn search(q: &Q) -> Result {
    let query = q.need("query")?;
    if !text::is_arabic(&query) {
        return q.err("arabic", "The commentaries are in Arabic; search with Arabic letters.", "Tefsirler Arapça; Arap harfleriyle ara.");
    }
    let want: Vec<String> = text::tokens(&query).into_iter().map(|t| t.word.strip_prefix("ال").filter(|w| w.chars().count() > 2).map_or(t.word.clone(), String::from)).collect();
    let mine = here(q)?;
    let asked = q.get("tafsir").is_some();
    let mut which: Vec<(&'static Tafsir, usize)> = vec![];
    for t in if asked { chosen(q)? } else { tafsirs().iter().filter(|t| mine.contains_key(t.id.as_str())).collect() } {
        which.extend(mine.get(t.id.as_str()).into_iter().flatten().map(|s| (t, *s)));
    }
    let inside = q.scope()?;
    let k = quran();
    which.retain(|w| inside.iter().any(|i| k.ayahs[*i].surah == w.1));
    if which.is_empty() {
        return q.err("tafsir", "Only what was fetched is searched, and nothing is here. Fetch some: qn tafsir get jalalayn", "Yalnız indirilenlerde aranır, burada da bir şey yok. İndirmek için: qn tafsir get jalalayn");
    }
    which.sort_by_key(|w| w.1);
    let limit = q.limit(10)?;
    // the host hands over one file at a time and asks again, so all come before the work begins
    for (t, surah) in &which {
        page!(q, t, *surah);
    }
    let (mut total, mut out) = (0, vec![]);
    for (t, surah) in &which {
        let p = page!(q, t, *surah);
        for r in p.iter() {
            let base = k.surahs[surah - 1].first;
            if !(r.first..=r.last).any(|n| inside.binary_search(&(base + n - 1)).is_ok()) {
                continue;
            }
            let words = text::tokens(&r.text);
            let Some(at) = words.iter().position(|w| begins(&w.word, &want[0])) else { continue };
            if !want.iter().all(|x| words.iter().any(|w| begins(&w.word, x))) {
                continue;
            }
            total += 1;
            if out.len() < limit {
                let (a, b) = (words[at.saturating_sub(8)].start, words[(at + 12).min(words.len() - 1)].end);
                let hits: Vec<[usize; 2]> = words.iter().filter(|w| w.start >= a && w.end <= b && want.iter().any(|x| begins(&w.word, x))).map(|w| [w.start - a, w.end - a]).collect();
                out.push(json!({ "ref": k.reference(base + r.first - 1), "surah": surah, "ayah": r.first, "name": q.surah_name(*surah), "reading": t.id, "text": text::cut(&r.text, a, b), "hits": hits }));
            }
        }
    }
    Ok(json!({ "searched": which.len(), "total": total, "shown": out.len(), "ayahs": out }))
}
