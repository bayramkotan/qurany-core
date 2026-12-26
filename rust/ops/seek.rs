//! More ways to search, and more questions about words.
use super::find::{answer, arabic_words, each, look, look_for, matching, percent, spot, tally, Answer, Found, How};
use super::read::letters;
use crate::data::quran;
use crate::engine::{Result, Q};
use crate::text;
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

// ---- search

pub fn search_regex(q: &Q) -> Result {
    let pattern = q.need("query")?;
    let re = regex_lite::Regex::new(&format!("(?i){pattern}")).or_else(|e| q.err("pattern", format!("Not a pattern: {e}"), format!("Geçerli bir kalıp değil: {e}")))?;
    let arabic = text::is_arabic(&pattern) && q.get("meal").is_none();
    let meals = if arabic { vec![] } else { q.meals()? };
    // the pattern sees the plain Arabic spelling; the hits are the words it touches
    let chars = |s: &str, byte: usize| s[..byte].chars().count();
    let mut found = vec![];
    for i in q.scope()? {
        let a = &quran().ayahs[i];
        if arabic {
            let mut spans = vec![];
            let ends: Vec<usize> = a.words.iter().scan(0, |at, w| {
                *at += w.clean.len() + 1;
                Some(*at)
            }).collect();
            for m in re.find_iter(&a.clean).filter(|m| !m.is_empty()) {
                let (x, y) = (ends.partition_point(|&e| e <= m.start()), ends.partition_point(|&e| e < m.end()));
                spans.push((a.words[x].start, a.words[y.min(a.words.len() - 1)].end));
            }
            if !spans.is_empty() {
                found.push(Found { ayah: i, meal: None, spans });
            }
        }
        for (n, (_, t)) in meals.iter().enumerate() {
            let s = &t.text[i];
            let spans: Vec<(usize, usize)> = re.find_iter(s).filter(|m| !m.is_empty()).map(|m| (chars(s, m.start()), chars(s, m.end()))).collect();
            if !spans.is_empty() {
                found.push(Found { ayah: i, meal: Some(n), spans });
            }
        }
    }
    answer(q, Answer { found, meals, terms: vec![pattern], arabic })
}

/// Forgives a slip or two in every word.
pub fn search_fuzzy(q: &Q) -> Result {
    let query = q.need("query")?;
    let terms: Vec<String> = text::tokens(&query).into_iter().map(|t| t.word).collect();
    if terms.is_empty() {
        return q.err("missing", "Nothing to search for: write at least one letter.", "Aranacak bir şey yok: en az bir harf yaz.");
    }
    let arabic = text::is_arabic(&query) && q.get("meal").is_none();
    let meals = if arabic { vec![] } else { q.meals()? };
    // the distance is measured once for every different word
    let mut known: HashMap<String, Vec<bool>> = HashMap::new();
    let mut near = |w: &str| -> Vec<bool> {
        known.entry(w.to_string()).or_insert_with(|| terms.iter().map(|t| {
            let n = t.chars().count();
            let slips = match n { 0..=3 => 0, 4..=7 => 1, _ => 2 };
            let head: String = w.chars().take(n).collect();
            text::distance(w, t) <= slips || (!arabic && n > 4 && text::distance(&head, t) <= slips)
        }).collect()).clone()
    };
    let mut found = vec![];
    for i in q.scope()? {
        let a = &quran().ayahs[i];
        let mut check = |words: Vec<(&str, (usize, usize))>, meal: Option<usize>, found: &mut Vec<Found>| {
            let fits: Vec<Vec<bool>> = words.iter().map(|w| near(w.0)).collect();
            if (0..terms.len()).all(|t| fits.iter().any(|f| f[t])) {
                let spans = words.iter().zip(&fits).filter(|(_, f)| f.contains(&true)).map(|(w, _)| w.1).collect();
                found.push(Found { ayah: i, meal, spans });
            }
        };
        if arabic {
            check(a.words.iter().flat_map(|w| w.folded.iter().map(move |f| (f.as_str(), (w.start, w.end)))).collect(), None, &mut found);
        }
        for (n, (_, t)) in meals.iter().enumerate() {
            check(t.tokens(i).iter().map(|t| (t.word.as_str(), (t.start, t.end))).collect(), Some(n), &mut found);
        }
    }
    answer(q, Answer { found, meals, terms, arabic })
}

pub fn search_without(q: &Q) -> Result {
    let mut a = look(q, How::Start)?;
    let Some(not) = q.get("not") else { return q.err("missing", "Say what must not occur: --not word", "Neyin geçmemesi gerektiğini yaz: --not kelime") };
    let out: HashSet<(usize, Option<usize>)> = look_for(q, &not, How::Any)?.found.iter().map(|f| (f.ayah, f.meal)).collect();
    a.found.retain(|f| !out.contains(&(f.ayah, f.meal)));
    answer(q, a)
}
fn ids(a: &Answer) -> Vec<usize> {
    let mut v: Vec<usize> = a.found.iter().map(|f| f.ayah).collect();
    v.dedup();
    v
}
pub fn search_refs(q: &Q) -> Result {
    let v = ids(&look(q, How::Start)?);
    Ok(json!({ "count": v.len(), "refs": v.iter().map(|&i| quran().reference(i)).collect::<Vec<_>>() }))
}
fn pick(q: &Q, f: impl Fn(&[usize]) -> usize) -> Result {
    let mut a = look(q, How::Start)?;
    let v = ids(&a);
    if !v.is_empty() {
        let i = f(&v);
        a.found.retain(|x| x.ayah == i);
    }
    let mut r = answer(q, a)?;
    r["total"] = json!(v.len());
    Ok(r)
}
pub fn search_first(q: &Q) -> Result {
    pick(q, |v| v[0])
}
pub fn search_last(q: &Q) -> Result {
    pick(q, |v| v[v.len() - 1])
}
pub fn search_random(q: &Q) -> Result {
    let n = q.rng()?.below(1 << 20);
    pick(q, |v| v[n % v.len()])
}
fn spread(q: &Q, unit: &str) -> Result {
    let a = look(q, How::Start)?;
    let mut by: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    let mut last = None;
    for f in &a.found {
        let e = by.entry(quran().part(unit, f.ayah)).or_default();
        e.0 += usize::from(last != Some(f.ayah));
        e.1 += f.spans.len();
        last = Some(f.ayah);
    }
    Ok(json!({ "query": q.need("query")?, "count": by.len(), "rows": by.iter().map(|(n, (x, h))| json!({ unit: n, "ayahs": x, "hits": h })).collect::<Vec<_>>() }))
}
pub fn search_juz(q: &Q) -> Result {
    spread(q, "juz")
}
pub fn search_pages(q: &Q) -> Result {
    spread(q, "page")
}
pub fn search_places(q: &Q) -> Result {
    let a = look(q, How::Start)?;
    let v = ids(&a);
    let rows: Vec<Value> = [true, false].iter().map(|&m| {
        let mine = |i: &usize| quran().surah_of(*i).meccan == m;
        let hits: usize = a.found.iter().filter(|f| mine(&f.ayah)).map(|f| f.spans.len()).sum();
        let words: usize = quran().ayahs.iter().enumerate().filter(|(i, _)| mine(i)).map(|(_, a)| a.words.len()).sum();
        json!({ "revealed": super::read::place(q, m), "ayahs": v.iter().filter(|i| mine(i)).count(), "hits": hits, "per_1000_words": (hits as f64 * 100_000.0 / words as f64).round() / 100.0 })
    }).collect();
    Ok(json!({ "query": q.need("query")?, "rows": rows }))
}
/// Surah by surah in the order of revelation.
pub fn search_timeline(q: &Q) -> Result {
    let a = look(q, How::Start)?;
    let mut by: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for f in &a.found {
        let s = quran().surah_of(f.ayah);
        let e = by.entry(s.order).or_insert((s.number, 0));
        e.1 += f.spans.len();
    }
    Ok(json!({ "query": q.need("query")?, "count": by.len(), "rows": by.iter().map(|(o, (s, n))| json!({ "order": o, "surah": s, "name": q.surah_name(*s), "revealed": super::read::place(q, quran().surahs[*s - 1].meccan), "hits": n })).collect::<Vec<_>>() }))
}
fn listed(q: &Q, key: &str) -> Result<Vec<String>> {
    let v: Vec<String> = q.need(key)?.split([',', '،']).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect();
    if v.len() < 2 { q.err("missing", "Give at least two, with commas between them.", "En az iki tane ver, aralarına virgül koy.") } else { Ok(v) }
}
pub fn search_compare(q: &Q) -> Result {
    let rows: Vec<Value> = listed(q, "query")?.iter().map(|w| {
        let a = look_for(q, w, How::Start)?;
        let v = ids(&a);
        let mut surahs: Vec<usize> = v.iter().map(|&i| quran().ayahs[i].surah).collect();
        surahs.dedup();
        Ok(json!({ "query": w, "ayahs": v.len(), "hits": a.found.iter().map(|f| f.spans.len()).sum::<usize>(), "surahs": surahs.len(), "first": v.first().map(|&i| quran().reference(i)), "last": v.last().map(|&i| quran().reference(i)) }))
    }).collect::<Result<_>>()?;
    Ok(json!({ "rows": rows }))
}
/// What else the ayahs with this word speak of.
pub fn search_together(q: &Q) -> Result {
    let a = look(q, How::Start)?;
    let min = q.within("min", Some(4), 1, 30)?;
    let v = ids(&a);
    let skip = |w: &str| a.terms.iter().any(|t| w.contains(t.as_str()));
    let meal = a.meals.first().filter(|_| !a.arabic).map(|x| x.1.clone());
    // each word once for an ayah, so that long ayahs do not outweigh the others
    let of = |i: usize| -> HashSet<&str> {
        match &meal {
            Some(m) => m.tokens(i).iter().map(|t| t.word.as_str()).collect(),
            None => arabic_words(i).0.into_iter().collect(),
        }
    };
    let mut everywhere: HashMap<&str, usize> = HashMap::new();
    (0..crate::data::AYAHS).for_each(|i| of(i).into_iter().for_each(|w| *everywhere.entry(w).or_default() += 1));
    let mut here: HashMap<&str, usize> = HashMap::new();
    v.iter().for_each(|&i| of(i).into_iter().filter(|w| w.chars().count() >= min && !skip(w)).for_each(|w| *here.entry(w).or_default() += 1));
    // what is frequent everywhere says little about this word
    let weight = |w: &str, n: usize| n as f64 * (crate::data::AYAHS as f64 / everywhere[w] as f64).ln();
    let mut t: Vec<(&str, usize)> = here.into_iter().filter(|x| x.1 > 1 || v.len() < 3).collect();
    t.sort_by(|a, b| weight(b.0, b.1).total_cmp(&weight(a.0, a.1)).then(a.0.cmp(b.0)));
    t.truncate(q.limit(20)?);
    let names = meal.as_ref().map(|m| spelled(m, &v, t.iter().map(|x| x.0)));
    Ok(json!({ "query": q.need("query")?, "ayahs": v.len(), "rows": t.iter().map(|(w, n)| json!({ "word": names.as_ref().map_or(w.to_string(), |s| s[*w].clone()), "ayahs": n, "in_all": everywhere[w] })).collect::<Vec<_>>() }))
}
/// Folded words back in the spelling the translation uses most.
pub(super) fn spelled<'a>(m: &crate::data::Meal, ids: &[usize], words: impl Iterator<Item = &'a str>) -> HashMap<&'a str, String> {
    let mut by: HashMap<&str, HashMap<String, usize>> = words.map(|w| (w, HashMap::new())).collect();
    for &i in ids {
        for t in m.tokens(i) {
            if let Some(f) = by.get_mut(t.word.as_str()) {
                *f.entry(text::cut(&m.text[i], t.start, t.end)).or_default() += 1;
            }
        }
    }
    by.into_iter().map(|(w, f)| (w, f.into_iter().max_by(|a, b| a.1.cmp(&b.1).then(b.0.cmp(&a.0))).map_or(w.to_string(), |x| x.0))).collect()
}

// ---- words

fn part(q: &Q) -> Result<String> {
    let s = q.need("letters")?;
    if !text::is_arabic(&s) {
        return q.err("arabic", "Write it in Arabic letters, for example: qn word starts است", "Arap harfleriyle yaz, örneğin: qn word starts است");
    }
    Ok(text::fold(&s).replace(' ', ""))
}
fn distinct(q: &Q, keep: impl Fn(&str) -> bool) -> Result {
    let w = each(q)?;
    let v = tally(w.iter().map(|x| x.2.clean.as_str()).filter(|w| keep(w)));
    let times: usize = v.iter().map(|x| x.1).sum();
    Ok(json!({ "different_words": v.len(), "times": times, "rows": v.iter().take(q.limit(30)?).map(|(w, n)| json!({ "times": n, "word": w })).collect::<Vec<_>>() }))
}
pub fn word_starts(q: &Q) -> Result {
    let p = part(q)?;
    distinct(q, |w| text::fold(w).starts_with(&p))
}
pub fn word_ends(q: &Q) -> Result {
    let p = part(q)?;
    distinct(q, |w| text::fold(w).ends_with(&p))
}
pub fn word_contains(q: &Q) -> Result {
    let p = part(q)?;
    distinct(q, |w| text::fold(w).contains(&p))
}
pub fn word_length(q: &Q) -> Result {
    let n = q.within("n", None, 1, 15)?;
    distinct(q, |w| letters(w) == n)
}
/// Runs of `n` words that come back.
fn runs(q: &Q, n: usize, least: usize) -> Result {
    let mut by: HashMap<String, Vec<usize>> = HashMap::new();
    for i in q.scope()? {
        for w in quran().ayahs[i].words.windows(n) {
            by.entry(w.iter().map(|w| w.clean.as_str()).collect::<Vec<_>>().join(" ")).or_default().push(i);
        }
    }
    let mut v: Vec<_> = by.into_iter().filter(|x| x.1.len() >= least).collect();
    v.sort_by(|a, b| b.1.len().cmp(&a.1.len()).then(a.1[0].cmp(&b.1[0])).then(a.0.cmp(&b.0)));
    Ok(json!({ "total": v.len(), "rows": v.iter().take(q.limit(20)?).map(|(w, at)| json!({ "times": at.len(), "first": quran().reference(at[0]), "words": w })).collect::<Vec<_>>() }))
}
pub fn word_pairs(q: &Q) -> Result {
    runs(q, 2, 2)
}
pub fn word_phrases(q: &Q) -> Result {
    runs(q, q.within("n", Some(4), 2, 20)?, 2)
}
fn by_unit(q: &Q, unit: &str) -> Result {
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    matching(q)?.iter().for_each(|x| *by.entry(quran().part(unit, x.0)).or_default() += 1);
    Ok(json!({ "count": by.len(), "rows": by.iter().map(|(n, t)| json!({ unit: n, "times": t })).collect::<Vec<_>>() }))
}
pub fn word_juz(q: &Q) -> Result {
    by_unit(q, "juz")
}
pub fn word_pages(q: &Q) -> Result {
    by_unit(q, "page")
}
pub fn word_timeline(q: &Q) -> Result {
    let mut by: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    for x in matching(q)? {
        let s = quran().surah_of(x.0);
        by.entry(s.order).or_insert((s.number, 0)).1 += 1;
    }
    Ok(json!({ "count": by.len(), "rows": by.iter().map(|(o, (s, n))| json!({ "order": o, "surah": s, "name": q.surah_name(*s), "times": n })).collect::<Vec<_>>() }))
}
fn at_edge(q: &Q, first: bool) -> Result {
    let m = matching(q)?;
    let Some(&(i, n, _)) = (if first { m.first() } else { m.last() }) else { return Ok(json!({ "total": 0, "ayahs": [] })) };
    let mut v = q.ayah(i, &q.meals()?);
    let w = &quran().ayahs[i].words[n];
    v["hits"] = json!([[w.start, w.end]]);
    Ok(json!({ "at": spot(i, n), "total": m.len(), "ayahs": [v] }))
}
pub fn word_first(q: &Q) -> Result {
    at_edge(q, true)
}
pub fn word_last(q: &Q) -> Result {
    at_edge(q, false)
}
/// Words with the same consonants in the same order.
pub fn word_family(q: &Q) -> Result {
    let w = q.need("word")?;
    if !text::is_arabic(&w) {
        return q.err("arabic", "Write the word in Arabic letters: qn word family رحمة", "Kelimeyi Arap harfleriyle yaz: qn word family رحمة");
    }
    let key = text::skeleton(&text::fold(&w));
    let key: Vec<char> = key.chars().collect();
    // the consonants of the asked word must all stand in the other one, in this order
    let holds = |s: &str| {
        let mut at = key.iter().peekable();
        s.chars().for_each(|c| {
            at.next_if(|k| **k == c);
        });
        at.peek().is_none()
    };
    let mut v = distinct(q, |w| {
        let s = text::skeleton(&text::fold(w));
        s.chars().count() <= key.len() + 3 && holds(&s)
    })?;
    v["note"] = json!(q.say("Compared by consonants alone; not every one of them is of the same root.", "Yalnız sessiz harflere bakılır; hepsi aynı kökten olmayabilir."));
    Ok(v)
}
pub fn word_anagrams(q: &Q) -> Result {
    let key = |s: &str| {
        let mut c: Vec<char> = text::fold(s).chars().filter(|c| *c != ' ').collect();
        c.sort_unstable();
        c
    };
    let words = tally(each(q)?.iter().map(|x| x.2.clean.as_str()).filter(|w| !w.contains(' ')));
    if let Some(w) = q.get("word") {
        let k = key(&w);
        return distinct(q, |x| key(x) == k);
    }
    let mut by: HashMap<Vec<char>, Vec<&str>> = HashMap::new();
    words.iter().filter(|(w, _)| letters(w) >= 4).for_each(|(w, _)| by.entry(key(w)).or_default().push(w));
    let mut v: Vec<Vec<&str>> = by.into_values().filter(|v| v.iter().map(|w| text::fold(w)).collect::<HashSet<_>>().len() > 1).collect();
    v.sort_by(|a, b| b.len().cmp(&a.len()).then(a.cmp(b)));
    Ok(json!({ "total": v.len(), "rows": v.iter().take(q.limit(20)?).map(|w| json!({ "count": w.len(), "words": w })).collect::<Vec<_>>() }))
}
/// The ways the mushaf writes and voices a word.
pub fn word_spellings(q: &Q) -> Result {
    let forms: Vec<String> = matching(q)?.iter().map(|&(i, _, w)| text::cut(quran().ayahs[i].text, w.start, w.end)).collect();
    let v = tally(forms.iter().map(String::as_str));
    Ok(json!({ "total": v.len(), "rows": v.iter().take(q.limit(30)?).map(|(w, n)| json!({ "times": n, "form": w })).collect::<Vec<_>>() }))
}
pub fn word_random(q: &Q) -> Result {
    let w = each(q)?;
    let mut rng = q.rng()?;
    let (i, n, x) = w[rng.below(w.len())];
    let times = quran().ayahs.iter().flat_map(|a| &a.words).filter(|y| y.clean == x.clean).count();
    Ok(json!({ "at": spot(i, n), "word": text::cut(quran().ayahs[i].text, x.start, x.end), "plain": x.clean, "times": times, "seed": rng.seed }))
}
/// Every different word of a passage with the places it stands.
pub fn word_index(q: &Q) -> Result {
    let mut by: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for i in q.ayahs()? {
        for (n, w) in quran().ayahs[i].words.iter().enumerate() {
            by.entry(&w.clean).or_default().push(spot(i, n));
        }
    }
    Ok(json!({ "total": by.len(), "rows": by.iter().take(q.limit(0)?).map(|(w, at)| json!({ "times": at.len(), "places": at, "word": w })).collect::<Vec<_>>() }))
}
/// Where a word is most at home, for the length of the surah.
pub fn word_density(q: &Q) -> Result {
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    matching(q)?.iter().for_each(|x| *by.entry(quran().ayahs[x.0].surah).or_default() += 1);
    let mut v: Vec<(f64, usize, usize)> = by.into_iter().map(|(s, n)| {
        let x = &quran().surahs[s - 1];
        (percent(n, quran().ayahs[x.first..x.first + x.ayahs].iter().map(|a| a.words.len()).sum()), n, s)
    }).collect();
    v.sort_by(|a, b| b.0.total_cmp(&a.0));
    Ok(json!({ "rows": v.iter().take(q.limit(10)?).map(|(p, n, s)| json!({ "surah": s, "name": q.surah_name(*s), "times": n, "percent": p })).collect::<Vec<_>>() }))
}
pub fn word_compare(q: &Q) -> Result {
    let list = listed(q, "words")?;
    let all = each(q)?;
    let rows: Vec<Value> = list.iter().map(|s| {
        let f = text::fold(s);
        let m: Vec<_> = all.iter().filter(|x| x.2.folded.contains(&f) || x.2.folded.join(" ") == f).collect();
        let surahs: HashSet<usize> = m.iter().map(|x| quran().ayahs[x.0].surah).collect();
        json!({ "times": m.len(), "ayahs": m.iter().map(|x| x.0).collect::<HashSet<_>>().len(), "surahs": surahs.len(), "containing": all.iter().filter(|x| x.2.folded.iter().any(|w| w.contains(&f))).count(), "word": s })
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn word_unique(q: &Q) -> Result {
    let ids: HashSet<usize> = q.ayahs()?.into_iter().collect();
    let others: HashSet<&str> = quran().ayahs.iter().enumerate().filter(|(i, _)| !ids.contains(i)).flat_map(|(_, a)| a.words.iter().map(|w| w.clean.as_str())).collect();
    let mut order: Vec<usize> = ids.into_iter().collect();
    order.sort_unstable();
    let mut seen = HashSet::new();
    let rows: Vec<Value> = order.into_iter().flat_map(|i| quran().ayahs[i].words.iter().enumerate().map(move |(n, w)| (i, n, w))).filter(|x| !others.contains(x.2.clean.as_str()) && seen.insert(&x.2.clean)).map(|(i, n, w)| json!({ "at": spot(i, n), "word": w.clean })).collect();
    Ok(json!({ "total": rows.len(), "rows": rows.into_iter().take(q.limit(30)?).collect::<Vec<_>>() }))
}
