//! More ways through the ayahs, the surahs, the parts of the mushaf, and references.
use super::find::{arabic_words, base, percent, tally};
use super::read::{letters, number, surah_rows, unit_row};
use crate::data::{quran, Ayah, AYAHS};
use crate::engine::{Result, Q};
use crate::{refs, text};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashSet};

// ---- ayahs

fn two(q: &Q) -> Result<(usize, usize)> {
    match q.spans()?[..] {
        [a, b] => Ok((a.0, b.0)),
        _ => q.err("ref", "Give two ayahs with a comma: 2:62, 5:69", "Virgülle iki ayet ver: 2:62, 5:69"),
    }
}
fn word(a: &Ayah, n: usize) -> String {
    text::cut(a.text, a.words[n].start, a.words[n].end)
}
/// Two ayahs next to each other: what they share and where they part.
pub fn ayah_compare(q: &Q) -> Result {
    let (i, j) = two(q)?;
    let k = quran();
    let set = |i: usize| -> Vec<&str> { k.ayahs[i].words.iter().map(|w| w.clean.as_str()).collect() };
    let (a, b) = (set(i), set(j));
    // the words that are not in the other one stand out
    let marks = |i: usize, other: &[&str]| -> Vec<[usize; 2]> { k.ayahs[i].words.iter().filter(|w| !other.contains(&w.clean.as_str())).map(|w| [w.start, w.end]).collect() };
    let shared: Vec<&str> = a.iter().copied().filter(|w| b.contains(w)).collect();
    let only = |x: &[&str], y: &[&str]| x.iter().copied().filter(|w| !y.contains(w)).collect::<Vec<_>>().join(" ");
    let meals = q.meals()?;
    let show = |i: usize, other: &[&str]| {
        let mut v = q.ayah(i, &meals);
        v["hits"] = json!(marks(i, other));
        v
    };
    Ok(json!({ "likeness": like(i, j), "shared": shared.join(" "), "only_first": only(&a, &b), "only_second": only(&b, &a), "ayahs": [show(i, &b), show(j, &a)] }))
}
fn bag(i: usize) -> HashSet<String> {
    quran().ayahs[i].words.iter().flat_map(|w| w.folded.iter().map(|f| text::skeleton(f))).collect()
}
fn like(i: usize, j: usize) -> usize {
    let (a, b) = (bag(i), bag(j));
    percent(a.intersection(&b).count(), a.union(&b).count()).round() as usize
}
fn alike(i: usize, least: usize) -> Vec<(usize, usize)> {
    let mine = bag(i);
    let mut v: Vec<(usize, usize)> = (0..AYAHS).filter(|&j| j != i).map(|j| {
        let b = bag(j);
        (percent(mine.intersection(&b).count(), mine.union(&b).count()).round() as usize, j)
    }).filter(|x| x.0 >= least).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    v
}
/// Ayahs that share most of their words; the ones easily confused when memorising.
pub fn ayah_similar(q: &Q) -> Result {
    let v = alike(q.first()?, 30);
    let meals = q.meals()?;
    let rows: Vec<Value> = v.iter().take(q.limit(5)?).map(|&(p, j)| {
        let mut v = q.ayah(j, &meals);
        v["likeness"] = json!(p);
        v
    }).collect();
    Ok(json!({ "total": v.len(), "ayahs": rows }))
}
fn edge(q: &Q, begin: bool) -> Result {
    let s = q.need("quote")?;
    let terms: Vec<String> = text::tokens(&s).into_iter().map(|t| t.word).collect();
    if terms.is_empty() {
        return q.err("missing", "Write at least one word.", "En az bir kelime yaz.");
    }
    let fits = |w: &[&str]| w.len() >= terms.len() && (if begin { &w[..terms.len()] } else { &w[w.len() - terms.len()..] }).iter().zip(&terms).all(|(a, b)| *a == b);
    let arabic = text::is_arabic(&s) && q.get("meal").is_none();
    let meals = q.meals()?;
    let mut ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| if arabic { fits(&arabic_words(i).0) } else { meals.iter().any(|(_, m)| fits(&m.tokens(i).iter().map(|t| t.word.as_str()).collect::<Vec<_>>())) }).collect();
    let total = ids.len();
    ids.truncate(q.limit(20)?);
    let mut v = q.list(ids)?;
    v["total"] = json!(total);
    Ok(v)
}
pub fn ayah_starts(q: &Q) -> Result {
    edge(q, true)
}
pub fn ayah_ends(q: &Q) -> Result {
    edge(q, false)
}
pub fn ayah_length(q: &Q) -> Result {
    let n = q.within("n", None, 1, 200)?;
    let mut ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| quran().ayahs[i].words.len() == n).collect();
    let total = ids.len();
    ids.truncate(q.limit(20)?);
    let mut v = q.list(ids)?;
    v["total"] = json!(total);
    Ok(v)
}
pub fn ayah_spell(q: &Q) -> Result {
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| json!({ "ref": quran().reference(i), "text": quran().ayahs[i].clean.split(' ').map(|w| w.chars().map(String::from).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("  |  ") })).collect();
    Ok(json!({ "ayahs": rows }))
}
pub fn ayah_endings(q: &Q) -> Result {
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| {
        let a = &quran().ayahs[i];
        let last = a.words.len() - 1;
        json!({ "ref": quran().reference(i), "letter": a.clean.chars().last().map(base).unwrap().to_string(), "word": word(a, last) })
    }).collect();
    Ok(json!({ "rows": rows }))
}
/// Lines broken between words, at most `wide` columns.
pub fn wrap(s: &str, wide: usize) -> Vec<String> {
    let mut out = vec![String::new()];
    for w in s.split_whitespace() {
        let now = out.last_mut().unwrap();
        if !now.is_empty() && crate::render::width(now) + 1 + crate::render::width(w) > wide {
            out.push(w.to_string());
        } else {
            if !now.is_empty() {
                now.push(' ');
            }
            now.push_str(w);
        }
    }
    out
}
/// One ayah set apart, for a screenshot or the start of a terminal.
pub fn ayah_card(q: &Q) -> Result {
    let seen = q.host.borrow().width;
    let wide = q.within("width", Some(if seen == 0 { 72 } else { seen.clamp(30, 76) }), 30, 200)?;
    let center = |s: &str| " ".repeat((wide - crate::render::width(s).min(wide)) / 2) + s;
    let rule = "─".repeat(wide);
    let meals = q.meals()?;
    let mut out = vec![];
    for (a, b) in q.spans()? {
        let k = quran();
        out.push(rule.clone());
        out.extend(wrap(&(a..=b).map(|i| format!("{} ﴿{}﴾", k.ayahs[i].text, text::arabic_digits(k.ayahs[i].number))).collect::<Vec<_>>().join(" "), wide - 4).iter().map(|l| center(l)));
        for (_, t) in &meals {
            out.push(String::new());
            out.extend(wrap(&(a..=b).map(|i| t.text[i].trim()).collect::<Vec<_>>().join(" "), wide - 8).iter().map(|l| center(l)));
        }
        out.push(String::new());
        out.push(center(&format!("{}, {}", q.surah_name(k.ayahs[a].surah), refs::write(a, b))));
        out.push(rule.clone());
    }
    Ok(json!({ "content": out.join("\n") }))
}
pub fn ayah_basmala(q: &Q) -> Result {
    let k = quran();
    let key = text::fold("بسم الله الرحمن الرحيم");
    let inside: Vec<String> = (0..AYAHS).filter(|&i| arabic_words(i).0.join(" ").contains(&key)).map(|i| k.reference(i)).collect();
    let without: Vec<&str> = k.surahs.iter().filter(|s| k.ayahs[s.first].basmala.is_none() && s.number != 1).map(|s| q.surah_name(s.number)).collect();
    let before = k.ayahs.iter().filter(|a| a.basmala.is_some()).count();
    Ok(json!({ "text": k.ayahs[0].text, "times": before + inside.len(), "before_surahs": before, "within_ayahs": inside.join(", "), "surah_without_it": without.join(", ") }))
}
pub fn ayah_middle(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let all: usize = ids.iter().map(|&i| quran().ayahs[i].words.len()).sum();
    let mut seen = 0;
    let i = ids.into_iter().find(|&i| {
        seen += quran().ayahs[i].words.len();
        seen * 2 >= all
    }).unwrap();
    q.list([i])
}

// ---- surahs

fn beside(q: &Q, d: isize) -> Result {
    let s = q.surah()?;
    match s.number.checked_add_signed(d).filter(|n| (1..=114).contains(n)) {
        Some(n) => surah_rows(q, [n]),
        None => q.err("range", "There is no such surah.", "Böyle bir sure yok."),
    }
}
pub fn surah_next(q: &Q) -> Result {
    beside(q, 1)
}
pub fn surah_prev(q: &Q) -> Result {
    beside(q, -1)
}
pub fn surah_with(q: &Q) -> Result {
    let n = q.within("n", None, 3, 286)?;
    surah_rows(q, quran().surahs.iter().filter(|s| s.ayahs == n).map(|s| s.number))
}
pub fn surah_names(q: &Q) -> Result {
    let ids: Vec<usize> = match q.get("ref") {
        Some(_) => surahs_in(&q.spans()?),
        None => (1..=114).collect(),
    };
    let rows: Vec<Value> = ids.into_iter().map(|n| {
        let s = &quran().surahs[n - 1];
        json!({ "surah": n, "turkish": s.turkish, "latin": s.latin, "meaning": if q.tr { s.anlam } else { &s.meaning }, "arabic": s.arabic })
    }).collect();
    Ok(json!({ "count": rows.len(), "surahs": rows }))
}
fn surahs_in(spans: &[(usize, usize)]) -> Vec<usize> {
    let mut v: Vec<usize> = spans.iter().flat_map(|&(a, b)| quran().ayahs[a].surah..=quran().ayahs[b].surah).collect();
    v.dedup();
    v
}
/// The words a passage uses most.
fn top(q: &Q, a: usize, b: usize) -> Result {
    let min = q.within("min", Some(3), 1, 30)?;
    let v = tally(quran().ayahs[a..=b].iter().flat_map(|a| a.words.iter().map(|w| w.clean.as_str())).filter(|w| letters(w) >= min));
    Ok(json!({ "ref": refs::write(a, b), "total": v.len(), "rows": v.iter().take(q.limit(20)?).map(|(w, n)| json!({ "times": n, "word": w })).collect::<Vec<_>>() }))
}
fn whole(q: &Q) -> Result<(usize, usize)> {
    let s = q.surah()?;
    Ok((s.first, s.first + s.ayahs - 1))
}
pub fn surah_top(q: &Q) -> Result {
    let (a, b) = whole(q)?;
    top(q, a, b)
}
fn parts(q: &Q, unit: &str) -> Result {
    let (a, b) = whole(q)?;
    let k = quran();
    let rows: Vec<Value> = (k.part(unit, a)..=k.part(unit, b)).map(|n| {
        let (x, y) = k.span(unit, n);
        let (x, y) = (x.max(a), y.min(b));
        json!({ unit: n, "ref": refs::write(x, y), "ayahs": y - x + 1 })
    }).collect();
    Ok(json!({ "surah": q.surah_name(k.ayahs[a].surah), "count": rows.len(), "rows": rows }))
}
pub fn surah_rukus(q: &Q) -> Result {
    parts(q, "ruku")
}
pub fn surah_pages(q: &Q) -> Result {
    parts(q, "page")
}
pub fn surah_juz(q: &Q) -> Result {
    parts(q, "juz")
}
pub fn surah_similar(q: &Q) -> Result {
    let me = q.surah()?;
    let k = quran();
    let set = |n: usize| -> HashSet<&str> {
        let s = &k.surahs[n - 1];
        k.ayahs[s.first..s.first + s.ayahs].iter().flat_map(|a| a.words.iter().map(|w| w.clean.as_str())).collect()
    };
    let mine = set(me.number);
    let mut v: Vec<(usize, usize, usize)> = (1..=114).filter(|&n| n != me.number).map(|n| {
        let s = set(n);
        let both = mine.intersection(&s).count();
        ((percent(both, mine.union(&s).count()) * 100.0) as usize, both, n)
    }).collect();
    v.sort_by(|a, b| b.cmp(a));
    let rows: Vec<Value> = v.iter().take(q.limit(10)?).map(|&(p, both, n)| json!({ "surah": n, "name": q.surah_name(n), "shared_words": both, "likeness": p as f64 / 100.0 })).collect();
    Ok(json!({ "surah": q.surah_name(me.number), "rows": rows }))
}
pub fn surah_endings(q: &Q) -> Result {
    let (a, b) = whole(q)?;
    let ends: Vec<String> = quran().ayahs[a..=b].iter().map(|a| a.clean.chars().last().map(base).unwrap().to_string()).collect();
    let v = tally(ends.iter().map(String::as_str));
    Ok(json!({ "surah": q.surah_name(quran().ayahs[a].surah), "rows": v.iter().map(|(l, n)| json!({ "times": n, "percent": percent(*n, ends.len()), "letter": l })).collect::<Vec<_>>() }))
}
pub fn surah_repeated(q: &Q) -> Result {
    let (a, b) = match q.get("ref") {
        Some(_) => whole(q)?,
        None => (0, AYAHS - 1),
    };
    let k = quran();
    let mut by: BTreeMap<(usize, &str), Vec<usize>> = BTreeMap::new();
    (a..=b).for_each(|i| by.entry((k.ayahs[i].surah, &k.ayahs[i].clean)).or_default().push(k.ayahs[i].number));
    let mut v: Vec<_> = by.into_iter().filter(|(_, n)| n.len() > 1).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.1.len()));
    let rows: Vec<Value> = v.iter().take(q.limit(20)?).map(|((s, t), n)| json!({ "surah": s, "name": q.surah_name(*s), "times": n.len(), "numbers": n, "words": t })).collect();
    Ok(json!({ "total": v.len(), "rows": rows, "note": q.say("Ayahs that come back within the same surah.", "Aynı sure içinde tekrar gelen ayetler.") }))
}
pub fn surah_middle(q: &Q) -> Result {
    let s = q.surah()?;
    q.list([s.first + (s.ayahs - 1) / 2])
}
fn by_order(q: &Q, before: bool) -> Result {
    let me = q.surah()?.order;
    let mut v: Vec<_> = quran().surahs.iter().filter(|s| if before { s.order < me } else { s.order > me }).collect();
    v.sort_by_key(|s| s.order);
    surah_rows(q, v.iter().map(|s| s.number))
}
pub fn surah_earlier(q: &Q) -> Result {
    by_order(q, true)
}
pub fn surah_later(q: &Q) -> Result {
    by_order(q, false)
}
pub fn surah_openings(q: &Q) -> Result {
    let n = q.within("n", Some(3), 1, 10)?;
    let rows: Vec<Value> = quran().surahs.iter().map(|s| {
        let a = &quran().ayahs[s.first];
        json!({ "surah": s.number, "name": q.surah_name(s.number), "starts_with": text::cut(a.text, 0, a.words[n.min(a.words.len()) - 1].end) })
    }).collect();
    Ok(json!({ "count": 114, "surahs": rows }))
}
pub fn surah_sajdas(q: &Q) -> Result {
    let mut v: Vec<usize> = quran().sajdas.iter().map(|&i| quran().ayahs[i].surah).collect();
    v.dedup();
    surah_rows(q, v)
}
// ---- juz, hizb, quarter, page, manzil, ruku

fn unit_beside(q: &Q, d: isize) -> Result {
    let u = q.cmd.group;
    let n = quran().part(u, q.first()?);
    match n.checked_add_signed(d).filter(|n| (1..=quran().units[u].len()).contains(n)) {
        Some(n) => Ok(unit_row(q, n)),
        None if d < 0 => q.err("range", "The mushaf begins here.", "Mushaf burada başlıyor."),
        None => q.err("range", "The mushaf ends here.", "Mushaf burada bitiyor."),
    }
}
pub fn unit_next(q: &Q) -> Result {
    unit_beside(q, 1)
}
pub fn unit_prev(q: &Q) -> Result {
    unit_beside(q, -1)
}
pub fn unit_surahs(q: &Q) -> Result {
    let (a, b) = quran().span(q.cmd.group, number(q)?);
    let rows: Vec<Value> = surahs_in(&[(a, b)]).into_iter().map(|n| {
        let s = &quran().surahs[n - 1];
        let (x, y) = (a.max(s.first), b.min(s.first + s.ayahs - 1));
        json!({ "surah": n, "name": q.surah_name(n), "ref": refs::write(x, y), "ayahs": y - x + 1, "whole": y - x + 1 == s.ayahs })
    }).collect();
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
pub fn unit_first(q: &Q) -> Result {
    q.list([quran().span(q.cmd.group, number(q)?).0])
}
pub fn unit_last(q: &Q) -> Result {
    q.list([quran().span(q.cmd.group, number(q)?).1])
}
pub fn unit_top(q: &Q) -> Result {
    let (a, b) = quran().span(q.cmd.group, number(q)?);
    top(q, a, b)
}
fn unit_size(q: &Q, longest: bool) -> Result {
    let (u, k) = (q.cmd.group, quran());
    let words = |n: usize| {
        let (a, b) = k.span(u, n);
        k.ayahs[a..=b].iter().map(|a| a.words.len()).sum::<usize>()
    };
    let mut v: Vec<(usize, usize)> = (1..=k.units[u].len()).map(|n| (words(n), n)).collect();
    v.sort();
    if longest {
        v.reverse();
    }
    let rows: Vec<Value> = v.iter().take(q.limit(10)?).map(|&(w, n)| {
        let mut r = unit_row(q, n);
        r["words"] = json!(w);
        r
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn unit_longest(q: &Q) -> Result {
    unit_size(q, true)
}
pub fn unit_shortest(q: &Q) -> Result {
    unit_size(q, false)
}
pub fn unit_compare(q: &Q) -> Result {
    let max = quran().units[q.cmd.group].len();
    let asked = q.need("numbers")?;
    let ids: Vec<usize> = asked.split([',', ' ']).filter(|s| !s.is_empty()).filter_map(|s| s.parse().ok()).filter(|n| (1..=max).contains(n)).collect();
    if ids.len() < 2 {
        return q.err("range", format!("Give at least two numbers from 1 to {max}: 1, 2"), format!("1 ile {max} arasında en az iki sayı ver: 1, 2"));
    }
    let rows: Vec<Value> = ids.into_iter().map(|n| {
        let (a, b) = quran().span(q.cmd.group, n);
        let mut r = unit_row(q, n);
        let ayahs = &quran().ayahs[a..=b];
        r["words"] = json!(ayahs.iter().map(|a| a.words.len()).sum::<usize>());
        r["letters"] = json!(ayahs.iter().map(|a| letters(&a.clean)).sum::<usize>());
        r
    }).collect();
    Ok(json!({ "rows": rows }))
}

// ---- prostration

/// Two of the fifteen are counted differently by the schools, and Maliki law leaves out the three late ones.
pub fn sajda_schools(q: &Q) -> Result {
    let rows: Vec<Value> = quran().sajdas.iter().map(|&i| {
        let r = quran().reference(i);
        let hanafi = r != "22:77";
        let shafii = r != "38:24";
        let maliki = hanafi && !matches!(quran().ayahs[i].surah, 53 | 84 | 96);
        json!({ "ref": r, "surah": q.surah_name(quran().ayahs[i].surah), "hanafi": hanafi, "shafii": shafii, "hanbali": shafii, "maliki": maliki })
    }).collect();
    Ok(json!({ "rows": rows, "note": q.say("The best-known view of each school. 38:24 is a prostration of thanks for the Shafi'is and Hanbalis.", "Her mezhepte meşhur olan görüş. 38:24, Şâfiî ve Hanbelîlere göre şükür secdesidir.") }))
}
pub fn sajda_prev(q: &Q) -> Result {
    let i = q.first()?;
    let s = &quran().sajdas;
    q.list([*s.iter().rev().find(|&&x| x < i).unwrap_or(s.last().unwrap())])
}
pub fn sajda_random(q: &Q) -> Result {
    let mut rng = q.rng()?;
    q.list([quran().sajdas[rng.below(15)]])
}

// ---- references

/// The shortest list of spans for ayahs in order.
fn pack(ids: &[usize]) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = vec![];
    for &i in ids {
        match out.last_mut() {
            Some(l) if l.1 + 1 == i => l.1 = i,
            _ => out.push((i, i)),
        }
    }
    out
}
fn spans_answer(ids: &[usize]) -> Value {
    let v = pack(ids);
    json!({ "ayahs": ids.len(), "ref": v.iter().map(|&(a, b)| refs::write(a, b)).collect::<Vec<_>>().join(", ") })
}
fn set(q: &Q) -> Result<Vec<usize>> {
    let mut v = q.ayahs()?;
    v.sort_unstable();
    v.dedup();
    Ok(v)
}
pub fn ref_next(q: &Q) -> Result {
    let i = q.spans()?.last().unwrap().1 + q.within("n", Some(1), 1, AYAHS)?;
    if i >= AYAHS { q.err("range", "The mushaf ends there.", "Mushaf orada bitiyor.") } else { Ok(json!({ "ref": quran().reference(i) })) }
}
pub fn ref_prev(q: &Q) -> Result {
    match q.first()?.checked_sub(q.within("n", Some(1), 1, AYAHS)?) {
        Some(i) => Ok(json!({ "ref": quran().reference(i) })),
        None => q.err("range", "The mushaf begins there.", "Mushaf orada başlıyor."),
    }
}
/// In mushaf order, overlaps joined, nothing twice.
pub fn ref_merge(q: &Q) -> Result {
    Ok(spans_answer(&set(q)?))
}
pub fn ref_invert(q: &Q) -> Result {
    let have: HashSet<usize> = q.ayahs()?.into_iter().collect();
    Ok(spans_answer(&(0..AYAHS).filter(|i| !have.contains(i)).collect::<Vec<_>>()))
}
fn both(q: &Q) -> Result<(HashSet<usize>, HashSet<usize>)> {
    let of = |s: &str| -> Result<HashSet<usize>> { Ok(q.parse(s)?.into_iter().flat_map(|(a, b)| a..=b).collect()) };
    match q.need("ref")?.split_once('/') {
        Some((a, b)) => Ok((of(a)?, of(b)?)),
        None => q.err("ref", "Put a slash between the two passages: \"juz 1 / surah 2\"", "İki bölümün arasına eğik çizgi koy: \"cüz 1 / sure 2\""),
    }
}
fn sorted(s: impl Iterator<Item = usize>) -> Vec<usize> {
    let mut v: Vec<usize> = s.collect();
    v.sort_unstable();
    v
}
pub fn ref_common(q: &Q) -> Result {
    let (a, b) = both(q)?;
    Ok(spans_answer(&sorted(a.intersection(&b).copied())))
}
pub fn ref_minus(q: &Q) -> Result {
    let (a, b) = both(q)?;
    Ok(spans_answer(&sorted(a.difference(&b).copied())))
}
pub fn ref_contains(q: &Q) -> Result {
    let (a, b) = both(q)?;
    Ok(json!({ "contains": b.is_subset(&a), "ayahs_inside": a.intersection(&b).count(), "ayahs": b.len() }))
}
pub fn ref_count(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let k = quran();
    let mut different = ids.clone();
    different.sort_unstable();
    different.dedup();
    let mut pages: Vec<usize> = different.iter().map(|&i| k.part("page", i)).collect();
    pages.dedup();
    Ok(json!({ "ayahs": ids.len(), "different_ayahs": different.len(), "words": different.iter().map(|&i| k.ayahs[i].words.len()).sum::<usize>(), "letters": different.iter().map(|&i| letters(&k.ayahs[i].clean)).sum::<usize>(), "pages": pages.len() }))
}
/// Portions of about the same number of words, never cutting an ayah.
pub fn split(ids: &[usize], n: usize) -> Vec<(usize, usize)> {
    let len = |i: usize| quran().ayahs[i].words.len();
    let all: usize = ids.iter().map(|&i| len(i)).sum();
    let (mut out, mut from, mut seen) = (vec![], 0, 0);
    for (k, &i) in ids.iter().enumerate() {
        seen += len(i);
        let left = ids.len() - k - 1;
        let need = n - out.len() - 1;
        if out.len() + 1 < n && (seen * n >= all * (out.len() + 1) || left == need) {
            out.push((ids[from], i));
            from = k + 1;
        }
    }
    out.push((ids[from], ids[ids.len() - 1]));
    out
}
pub fn ref_split(q: &Q) -> Result {
    let n = q.within("parts", None, 2, 604)?;
    let (a, b) = q.spans()?[0];
    let ids: Vec<usize> = (a..=b).collect();
    if n > ids.len() {
        return q.err("range", format!("There are only {} ayahs.", ids.len()), format!("Yalnız {} ayet var.", ids.len()));
    }
    let rows: Vec<Value> = split(&ids, n).iter().enumerate().map(|(k, &(x, y))| json!({ "part": k + 1, "ref": refs::write(x, y), "ayahs": y - x + 1, "words": (x..=y).map(|i| quran().ayahs[i].words.len()).sum::<usize>() })).collect();
    Ok(json!({ "rows": rows }))
}
pub fn ref_format(q: &Q) -> Result {
    let (a, b) = q.spans()?[0];
    let k = quran();
    let (x, y) = (&k.ayahs[a], &k.ayahs[b]);
    let s = &k.surahs[x.surah - 1];
    let same = x.surah == y.surah;
    let span = |p: &str| if a == b { x.number.to_string() } else if same { format!("{}{p}{}", x.number, y.number) } else { format!("{}{p}{}:{}", x.number, y.surah, y.number) };
    let digits = |s: String| s.chars().map(|c| c.to_digit(10).map_or(c, |d| char::from_u32(0x660 + d).unwrap())).collect::<String>();
    let rows = [("short", refs::write(a, b)), ("english", format!("Surah {} {}:{}", s.latin, x.surah, span("-"))), ("turkish", format!("{} Suresi, {}. ayet", s.turkish, span("-"))), ("turkish_academic", format!("{}, {}/{}", s.turkish, x.surah, span("-"))),
        ("arabic", format!("[{}: {}]", s.arabic, digits(span("-")))), ("code", format!("{:03}{:03}", x.surah, x.number)), ("id", if a == b { (a + 1).to_string() } else { format!("{}-{}", a + 1, b + 1) }), ("url", format!("{}/{}", x.surah, span("-")))];
    Ok(json!({ "rows": rows.iter().map(|(k, v)| json!({ "style": k, "written": v })).collect::<Vec<_>>() }))
}
pub fn ref_sample(q: &Q) -> Result {
    let mut ids = q.scope()?;
    let n = q.within("n", Some(5), 1, AYAHS)?;
    let mut rng = q.rng()?;
    rng.shuffle(&mut ids);
    ids.truncate(n);
    ids.sort_unstable();
    Ok(json!({ "ref": ids.iter().map(|&i| quran().reference(i)).collect::<Vec<_>>().join(", "), "seed": rng.seed }))
}
pub fn ref_surahs(q: &Q) -> Result {
    surah_rows(q, surahs_in(&q.spans()?))
}
/// Which pages, juz and so on a passage touches.
pub fn ref_where(q: &Q) -> Result {
    let ids = set(q)?;
    let rows: Vec<Value> = ["surah", "juz", "hizb", "quarter", "manzil", "ruku", "page"].iter().map(|u| {
        let mut v: Vec<usize> = ids.iter().map(|&i| quran().part(u, i)).collect();
        v.dedup();
        let mut out: Vec<(usize, usize)> = vec![];
        for n in &v {
            match out.last_mut() {
                Some(l) if l.1 + 1 == *n => l.1 = *n,
                _ => out.push((*n, *n)),
            }
        }
        let label = crate::render::Look { tr: q.tr, color: false, answer: false }.label(u);
        json!({ "what": label, "count": v.len(), "numbers": out.iter().map(|(a, b)| if a == b { a.to_string() } else { format!("{a}-{b}") }).collect::<Vec<_>>().join(", ") })
    }).collect();
    Ok(json!({ "rows": rows }))
}

// ---- translations

pub fn meal_stats(q: &Q) -> Result {
    let ids = q.scope()?;
    let rows: Vec<Value> = q.meals()?.iter().map(|(m, t)| {
        let words: usize = ids.iter().map(|&i| t.tokens(i).len()).sum();
        let chars: usize = ids.iter().map(|&i| t.text[i].chars().count()).sum();
        let different: HashSet<&str> = ids.iter().flat_map(|&i| t.tokens(i).iter().map(|t| t.word.as_str())).collect();
        json!({ "id": m.id, "words": words, "different_words": different.len(), "characters": chars, "words_per_ayah": (words as f64 * 10.0 / ids.len() as f64).round() / 10.0, "notes": t.notes.range(..).filter(|(i, _)| ids.binary_search(i).is_ok()).count() })
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn meal_top(q: &Q) -> Result {
    let min = q.within("min", Some(5), 1, 40)?;
    let ids = q.scope()?;
    let meals = q.meals()?;
    let Some((m, t)) = meals.first() else { return q.err("meal", "Choose a translation.", "Bir meal seç.") };
    let v = tally(ids.iter().flat_map(|&i| t.tokens(i).iter().map(|t| t.word.as_str())).filter(|w| w.chars().count() >= min));
    let v: Vec<_> = v.iter().take(q.limit(20)?).collect();
    let spelled = super::seek::spelled(t, &ids, v.iter().map(|x| x.0));
    Ok(json!({ "meal": m.id, "rows": v.iter().map(|(w, n)| json!({ "word": spelled[*w], "times": n })).collect::<Vec<_>>() }))
}
fn meal_size(q: &Q, longest: bool) -> Result {
    let meals = q.meals()?;
    let Some((m, t)) = meals.first() else { return q.err("meal", "Choose a translation.", "Bir meal seç.") };
    let mut ids = q.scope()?;
    ids.sort_by_key(|&i| t.tokens(i).len());
    if longest {
        ids.reverse();
    }
    let rows: Vec<Value> = ids.iter().take(q.limit(10)?).map(|&i| json!({ "ref": quran().reference(i), "surah": q.surah_name(quran().ayahs[i].surah), "words": t.tokens(i).len(), "arabic_words": quran().ayahs[i].words.len() })).collect();
    Ok(json!({ "meal": m.id, "rows": rows }))
}
pub fn meal_longest(q: &Q) -> Result {
    meal_size(q, true)
}
pub fn meal_shortest(q: &Q) -> Result {
    meal_size(q, false)
}
/// How much of the wording two translations share.
pub fn meal_diff(q: &Q) -> Result {
    let meals = q.meals()?;
    let [(a, x), (b, y), ..] = &meals[..] else { return q.err("meal", "Name two translations: --meal en-rwwad,en-saheeh", "İki meal ver: --meal tr-ozek,tr-shaban") };
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| {
        let set = |t: &crate::data::Meal| -> HashSet<String> { t.tokens(i).iter().map(|t| t.word.clone()).collect() };
        let (p, r) = (set(x), set(y));
        let marks = |t: &crate::data::Meal, other: &HashSet<String>| -> Vec<[usize; 2]> { t.tokens(i).iter().filter(|t| !other.contains(&t.word)).map(|t| [t.start, t.end]).collect() };
        json!({ "ref": quran().reference(i), "name": q.surah_name(quran().ayahs[i].surah), "likeness": percent(p.intersection(&r).count(), p.union(&r).count()).round() as usize,
            "meals": [{ "id": a.id, "name": a.name, "text": x.text[i], "hits": marks(x, &r) }, { "id": b.id, "name": b.name, "text": y.text[i], "hits": marks(y, &p) }] })
    }).collect();
    Ok(json!({ "ayahs": rows }))
}
pub fn meal_random(q: &Q) -> Result {
    let mut rng = q.rng()?;
    let scope = q.scope()?;
    let i = scope[rng.below(scope.len())];
    let mut a = q.ayah(i, &q.meals()?);
    a.as_object_mut().unwrap().retain(|k, _| k != "text" && k != "basmala");
    Ok(json!({ "ayahs": [a], "seed": rng.seed }))
}
