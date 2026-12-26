//! Roots: which words grow from the same letters.
use super::act::{bring, done, forget, keep};
use super::find::percent;
use super::plan::four;
use crate::data::quran;
use crate::engine::{Error, Result, Q};
use crate::packs::{self, Origin, Roots, ROOTS};
use crate::text;
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

const TENSES: [(&str, &str); 4] = [("noun", "isim"), ("past", "geçmiş"), ("present", "şimdiki"), ("command", "emir")];
const FORMS: [&str; 12] = ["", "I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI"];

fn table(q: &Q) -> Result<Arc<Roots>> {
    packs::roots().ok_or_else(|| Error {
        code: "meal_not_loaded",
        message: q.say("The roots are fetched once, under their own licence: qn root get", "Kökler kendi lisansıyla ayrıca bir kez indirilir: qn root get"),
        meal: Some(ROOTS.id.into()),
    })
}
fn spaced(root: &str) -> String {
    root.chars().map(String::from).collect::<Vec<_>>().join(" ")
}
fn key(s: &str) -> String {
    text::fold(s).replace(' ', "")
}

/// The root that was written, with or without spaces, or the root of the word that was written.
fn which(q: &Q, r: &Roots, s: &str) -> Result<usize> {
    if !text::is_arabic(s) {
        return q.err("arabic", "Write the root in Arabic letters, as in: qn root رحم", "Kökü Arap harfleriyle yaz: qn root رحم");
    }
    let exact: String = s.chars().filter(|c| !matches!(c, ' ' | '-' | '.') && !text::is_harakat(*c)).collect();
    if let Some(i) = r.roots.iter().position(|x| *x == exact).or_else(|| r.roots.iter().position(|x| key(x) == key(&exact))) {
        return Ok(i);
    }
    let word = text::fold(s);
    let mut seen: BTreeMap<usize, usize> = BTreeMap::new();
    for (a, o) in quran().ayahs.iter().zip(&r.words) {
        for (w, o) in a.words.iter().zip(o) {
            if let (true, Some(o)) = (w.folded.iter().any(|f| *f == word || f.strip_prefix("ال") == Some(&word)), o) {
                *seen.entry(o.root).or_default() += 1;
            }
        }
    }
    match seen.into_iter().max_by_key(|&(x, n)| (n, std::cmp::Reverse(x))) {
        Some((x, _)) => Ok(x),
        None => q.err("root", format!("\"{s}\" is neither a root nor a word of the Qur'an."), format!("\"{s}\" Kur'an'da geçen bir kök ya da kelime değil.")),
    }
}
fn asked(q: &Q) -> Result<(Arc<Roots>, usize)> {
    let r = table(q)?;
    let x = which(q, &r, &q.need("root")?)?;
    Ok((r, x))
}
/// Several roots, written with commas between them.
fn several(q: &Q, r: &Roots) -> Result<Vec<usize>> {
    let v: Vec<usize> = q.need("roots")?.split([',', '،']).map(str::trim).filter(|s| !s.is_empty()).map(|s| which(q, r, s)).collect::<Result<_>>()?;
    if v.len() < 2 {
        return q.err("root", "Give two roots with a comma: علم, عمل", "Virgülle iki kök ver: علم, عمل");
    }
    Ok(v)
}

struct Place {
    ayah: usize,
    word: usize,
    origin: Origin,
}
fn all<'a>(r: &'a Roots, ids: &'a [usize]) -> impl Iterator<Item = Place> + 'a {
    ids.iter().flat_map(|&i| r.words[i].iter().enumerate().filter_map(move |(n, o)| o.map(|origin| Place { ayah: i, word: n, origin })))
}
fn places(q: &Q, r: &Roots, root: usize) -> Result<Vec<Place>> {
    let ids = q.scope()?;
    let v = all(r, &ids).filter(|p| p.origin.root == root).collect();
    Ok(v)
}
fn written(p: &Place) -> String {
    let a = &quran().ayahs[p.ayah];
    text::cut(a.text, a.words[p.word].start, a.words[p.word].end)
}
fn at(p: &Place) -> String {
    format!("{}:{}", quran().reference(p.ayah), p.word + 1)
}
fn tense(q: &Q, o: &Origin) -> &'static str {
    let t = TENSES[usize::from(o.verb).min(3)];
    if q.tr { t.1 } else { t.0 }
}
/// Most frequent first, then in order of the alphabet.
fn ranked<K: Ord + Clone>(it: impl Iterator<Item = K>) -> Vec<(K, usize)> {
    let mut by: BTreeMap<K, usize> = BTreeMap::new();
    it.for_each(|k| *by.entry(k).or_default() += 1);
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1));
    v
}
fn different<T: Ord>(it: impl Iterator<Item = T>) -> usize {
    it.collect::<BTreeSet<_>>().len()
}
fn row(r: &Roots, x: usize, p: &[Place]) -> Value {
    json!({ "times": p.len(), "ayahs": different(p.iter().map(|p| p.ayah)), "surahs": different(p.iter().map(|p| quran().ayahs[p.ayah].surah)),
        "different_forms": different(p.iter().map(|p| p.origin.lemma)), "first": p.first().map(|p| quran().reference(p.ayah)), "root": spaced(&r.roots[x]) })
}

pub fn get(q: &Q) -> Result {
    let Some(raw) = bring(q, ROOTS.url, ROOTS.sha256)? else { return done(q, "Fetching the roots (6 MB) …", "Kökler indiriliyor (6 MB) …") };
    let v = packs::shape_roots(&raw).or_else(|e| q.err("roots", &e, &e))?;
    keep(q, &v, json!({ "id": ROOTS.id, "version": ROOTS.version }))?;
    let r = table(q)?;
    Ok(json!({ "roots": r.roots.len(), "words": r.words.iter().flatten().flatten().count(), "source": "Quranic Arabic Corpus 0.4, corpus.quran.com", "licence": "GNU GPL",
        "note": q.say("Copyright Kais Dukes, in the corrected edition of github.com/mustafa0x/quran-morphology. Try: qn root رحم", "Telif hakkı Kais Dukes'indir; github.com/mustafa0x/quran-morphology'deki düzeltilmiş hâli. Dene: qn root رحم") }))
}
pub fn remove(q: &Q) -> Result {
    forget(q, ROOTS.id, "root get")
}

pub fn info(q: &Q) -> Result {
    let (r, x) = asked(q)?;
    let p = places(q, &r, x)?;
    let mut v = row(&r, x, &p);
    v["nouns"] = json!(p.iter().filter(|p| p.origin.verb == 0).count());
    v["verbs"] = json!(p.iter().filter(|p| p.origin.verb > 0).count());
    v["last"] = json!(p.last().map(|p| quran().reference(p.ayah)));
    v["rows"] = lemma_rows(q, &r, &p, usize::MAX);
    Ok(v)
}
fn lemma_rows(q: &Q, r: &Roots, p: &[Place], n: usize) -> Value {
    let mut first: HashMap<usize, &Place> = HashMap::new();
    p.iter().for_each(|p| { first.entry(p.origin.lemma).or_insert(p); });
    ranked(p.iter().map(|p| p.origin.lemma)).iter().take(n).map(|&(l, times)| {
        let o = &first[&l].origin;
        json!({ "times": times, "kind": if o.verb == 0 { q.say("noun", "isim") } else { q.say("verb", "fiil") }, "form": FORMS[usize::from(o.form).min(11)], "first": quran().reference(first[&l].ayah), "lemma": r.lemmas[l] })
    }).collect()
}
pub fn lemmas(q: &Q) -> Result {
    let (r, x) = asked(q)?;
    let p = places(q, &r, x)?;
    let rows = lemma_rows(q, &r, &p, q.limit(0)?);
    Ok(json!({ "root": spaced(&r.roots[x]), "total": different(p.iter().map(|p| p.origin.lemma)), "rows": rows }))
}
/// Ayahs with the words of the root marked.
fn marked(q: &Q, by: &BTreeMap<usize, Vec<usize>>, extra: Value) -> Result {
    let meals = q.meals()?;
    let rows: Vec<Value> = by.iter().take(q.limit(10)?).map(|(&i, w)| {
        let mut v = q.ayah(i, &meals);
        v["hits"] = w.iter().map(|&n| { let w = &quran().ayahs[i].words[n]; json!([w.start, w.end]) }).collect();
        v
    }).collect();
    let mut v = extra;
    v["total"] = json!(by.len());
    v["shown"] = json!(rows.len());
    v["ayahs"] = json!(rows);
    Ok(v)
}
pub fn show(q: &Q) -> Result {
    let (r, x) = asked(q)?;
    let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    places(q, &r, x)?.iter().for_each(|p| by.entry(p.ayah).or_default().push(p.word));
    marked(q, &by, json!({ "root": spaced(&r.roots[x]) }))
}
pub fn wherever(q: &Q) -> Result {
    let (r, x) = asked(q)?;
    let p = places(q, &r, x)?;
    let rows: Vec<Value> = p.iter().take(q.limit(0)?).map(|p| json!({ "at": at(p), "surah": q.surah_name(quran().ayahs[p.ayah].surah), "kind": tense(q, &p.origin), "word": written(p) })).collect();
    Ok(json!({ "root": spaced(&r.roots[x]), "total": p.len(), "rows": rows }))
}
pub fn forms(q: &Q) -> Result {
    let (r, x) = asked(q)?;
    let v = ranked(places(q, &r, x)?.iter().map(|p| quran().ayahs[p.ayah].words[p.word].clean.clone()));
    let rows: Vec<Value> = v.iter().take(q.limit(0)?).map(|(w, n)| json!({ "times": n, "written": w })).collect();
    Ok(json!({ "root": spaced(&r.roots[x]), "total": v.len(), "rows": rows }))
}
/// The verb forms (I to X) and the tenses.
pub fn verbs(q: &Q) -> Result {
    let (r, x) = asked(q)?;
    let mut by: BTreeMap<u8, [usize; 4]> = BTreeMap::new();
    let mut lemma: HashMap<u8, usize> = HashMap::new();
    for p in places(q, &r, x)?.iter().filter(|p| p.origin.verb > 0) {
        by.entry(p.origin.form).or_default()[usize::from(p.origin.verb).min(3)] += 1;
        lemma.entry(p.origin.form).or_insert(p.origin.lemma);
    }
    if by.is_empty() {
        return done(q, "This root occurs only in nouns.", "Bu kök yalnız isimlerde geçiyor.");
    }
    let rows: Vec<Value> = by.iter().map(|(f, n)| json!({ "form": FORMS[usize::from(*f).min(11)], "past": n[1], "present": n[2], "command": n[3], "times": n[1] + n[2] + n[3], "lemma": r.lemmas[lemma[f]] })).collect();
    Ok(json!({ "root": spaced(&r.roots[x]), "rows": rows }))
}
fn by_surah(p: &[Place]) -> BTreeMap<usize, usize> {
    let mut by = BTreeMap::new();
    p.iter().for_each(|p| *by.entry(quran().ayahs[p.ayah].surah).or_default() += 1);
    by
}
pub fn surahs(q: &Q) -> Result {
    let (r, x) = asked(q)?;
    let by = by_surah(&places(q, &r, x)?);
    Ok(json!({ "root": spaced(&r.roots[x]), "count": by.len(), "rows": by.iter().map(|(&s, n)| json!({ "surah": s, "name": q.surah_name(s), "times": n })).collect::<Vec<_>>() }))
}
pub fn spread(q: &Q) -> Result<(String, Vec<(usize, usize)>)> {
    let (r, x) = asked(q)?;
    Ok((spaced(&r.roots[x]), by_surah(&places(q, &r, x)?).into_iter().collect()))
}
pub fn of(q: &Q) -> Result {
    let r = table(q)?;
    let rows: Vec<Value> = q.ayahs()?.into_iter().flat_map(|i| (0..quran().ayahs[i].words.len()).map(move |n| (i, n))).map(|(i, n)| {
        let o = r.words[i][n];
        let p = Place { ayah: i, word: n, origin: o.unwrap_or(Origin { root: 0, lemma: 0, verb: 0, form: 0 }) };
        json!({ "at": at(&p), "kind": o.map_or("", |o| tense(q, &o)), "form": o.map_or("", |o| FORMS[usize::from(o.form).min(11)]), "word": written(&p), "root": o.map_or(String::new(), |o| spaced(&r.roots[o.root])), "lemma": o.map_or("", |o| r.lemmas[o.lemma].as_str()) })
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn list(q: &Q) -> Result {
    let r = table(q)?;
    let ids = q.scope()?;
    let v = ranked(all(&r, &ids).map(|p| p.origin.root));
    let words = v.iter().map(|x| x.1).sum();
    let rows: Vec<Value> = v.iter().take(q.limit(30)?).map(|&(x, n)| json!({ "times": n, "percent": percent(n, words), "root": spaced(&r.roots[x]) })).collect();
    Ok(json!({ "total": v.len(), "words": words, "rows": rows }))
}
pub fn once(q: &Q) -> Result {
    let r = table(q)?;
    let ids = q.scope()?;
    let mut by: HashMap<usize, Vec<Place>> = HashMap::new();
    let everywhere: Vec<usize> = (0..crate::data::AYAHS).collect();
    all(&r, &everywhere).for_each(|p| by.entry(p.origin.root).or_default().push(p));
    let mut one: Vec<Place> = by.into_values().filter(|v| v.len() == 1).flatten().filter(|p| ids.binary_search(&p.ayah).is_ok()).collect();
    one.sort_by_key(|p| (p.ayah, p.word));
    let rows: Vec<Value> = one.iter().take(q.limit(30)?).map(|p| json!({ "at": at(p), "surah": q.surah_name(quran().ayahs[p.ayah].surah), "root": spaced(&r.roots[p.origin.root]), "word": written(p) })).collect();
    Ok(json!({ "total": one.len(), "rows": rows }))
}
/// `ر.م`: a dot stands for any letter; fewer letters match the beginning.
pub fn with(q: &Q) -> Result {
    let r = table(q)?;
    let ids = q.scope()?;
    let want: Vec<char> = q.need("letters")?.chars().filter(|c| !matches!(c, ' ' | '-')).collect();
    let fits = |root: &str| {
        let c: Vec<char> = root.chars().collect();
        want.len() <= c.len() && want.iter().zip(&c).all(|(w, c)| *w == '.' || key(&w.to_string()) == key(&c.to_string()))
    };
    let v: Vec<_> = ranked(all(&r, &ids).map(|p| p.origin.root)).into_iter().filter(|x| fits(&r.roots[x.0])).collect();
    let rows: Vec<Value> = v.iter().take(q.limit(0)?).map(|&(x, n)| json!({ "times": n, "root": spaced(&r.roots[x]) })).collect();
    Ok(json!({ "total": v.len(), "rows": rows }))
}
pub fn together(q: &Q) -> Result {
    let r = table(q)?;
    let want = several(q, &r)?;
    let ids = q.scope()?;
    let mut by: BTreeMap<usize, Vec<Place>> = BTreeMap::new();
    all(&r, &ids).filter(|p| want.contains(&p.origin.root)).for_each(|p| by.entry(p.ayah).or_default().push(p));
    let by = by.into_iter().filter(|(_, v)| want.iter().all(|x| v.iter().any(|p| p.origin.root == *x))).map(|(i, v)| (i, v.iter().map(|p| p.word).collect())).collect();
    marked(q, &by, json!({}))
}
pub fn compare(q: &Q) -> Result {
    let r = table(q)?;
    let rows: Vec<Value> = several(q, &r)?.into_iter().map(|x| places(q, &r, x).map(|p| row(&r, x, &p))).collect::<Result<_>>()?;
    Ok(json!({ "rows": rows }))
}
/// Roots two passages share.
pub fn shared(q: &Q) -> Result {
    let r = table(q)?;
    let spans = q.spans()?;
    let [a, b] = spans[..] else { return q.err("ref", "Give two passages with a comma: 93, 94", "Virgülle iki bölüm ver: 93, 94") };
    let count = |(x, y): (usize, usize)| -> BTreeMap<usize, usize> {
        let ids: Vec<usize> = (x..=y).collect();
        ranked(all(&r, &ids).map(|p| p.origin.root)).into_iter().collect()
    };
    let (m, n) = (count(a), count(b));
    let mut v: Vec<(usize, usize, usize)> = m.iter().filter_map(|(x, k)| Some((*x, *k, *n.get(x)?))).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1.min(x.2)));
    let rows: Vec<Value> = v.iter().take(q.limit(0)?).map(|x| json!({ "in_first": x.1, "in_second": x.2, "root": spaced(&r.roots[x.0]) })).collect();
    Ok(json!({ "total": v.len(), "rows": rows }))
}
pub fn random(q: &Q) -> Result {
    let r = table(q)?;
    let ids = q.scope()?;
    let v = ranked(all(&r, &ids).map(|p| p.origin.root));
    let mut rng = q.rng()?;
    let x = v[rng.below(v.len())].0;
    let mut v = row(&r, x, &places(q, &r, x)?);
    v["seed"] = json!(rng.seed);
    Ok(v)
}
pub fn quiz(q: &Q) -> Result {
    let r = table(q)?;
    let ids = q.scope()?;
    let p: Vec<Place> = all(&r, &ids).collect();
    if p.is_empty() {
        return q.err("range", "Choose a longer passage.", "Daha uzun bir bölüm seç.");
    }
    let mut rng = q.rng()?;
    let x = &p[rng.below(p.len())];
    let v = json!({ "question": q.say("What is the root of this word?", "Bu kelimenin kökü ne?"), "ref": quran().reference(x.ayah), "text": written(x) });
    four(q, &mut rng, spaced(&r.roots[x.origin.root]), |g| spaced(&r.roots[g.below(r.roots.len())]), v)
}
