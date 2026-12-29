//! Reading: ayahs, surahs and the parts of the mushaf.
use crate::data::{self, quran, AYAHS};
use crate::engine::{Result, Q};
use crate::{refs, text};
use serde_json::{json, Value};
use std::collections::{HashMap, HashSet};

pub fn ayah_show(q: &Q) -> Result {
    q.list(q.ayahs()?)
}

pub fn ayah_text(q: &Q) -> Result {
    lines(q, |i| quran().ayahs[i].text.to_string())
}

pub fn ayah_plain(q: &Q) -> Result {
    lines(q, |i| quran().ayahs[i].clean.clone())
}

fn lines(q: &Q, f: impl Fn(usize) -> String) -> Result {
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| json!({ "ref": quran().reference(i), "text": f(i) })).collect();
    Ok(json!({ "ayahs": rows }))
}

pub fn ayah_words(q: &Q) -> Result {
    let rows: Vec<Value> = q.ayahs()?.into_iter().flat_map(|i| {
        let a = &quran().ayahs[i];
        a.words.iter().enumerate().map(move |(n, w)| json!({ "ref": format!("{}:{}", quran().reference(i), n + 1), "word": text::cut(a.text, w.start, w.end), "plain": w.clean }))
    }).collect();
    Ok(json!({ "count": rows.len(), "words": rows }))
}

/// Where an ayah stands, and its size.
pub fn ayah_info(q: &Q) -> Result {
    let i = q.first()?;
    let (k, a) = (quran(), &quran().ayahs[i]);
    let s = k.surah_of(i);
    Ok(json!({
        "ref": k.reference(i), "id": i + 1, "surah": q.surah_name(s.number), "revealed": place(q, s.meccan),
        "juz": k.part("juz", i), "hizb": k.part("hizb", i), "quarter": k.part("quarter", i), "manzil": k.part("manzil", i),
        "ruku": k.part("ruku", i), "page": k.part("page", i), "sajda": k.sajdas.contains(&i),
        "words": a.words.len(), "letters": letters(&a.clean),
    }))
}

pub fn place(q: &Q, meccan: bool) -> String {
    if meccan { q.say("Mecca", "Mekke") } else { q.say("Medina", "Medine") }
}

pub fn letters(clean: &str) -> usize {
    clean.chars().filter(|c| *c != ' ').count()
}

pub fn ayah_notes(q: &Q) -> Result {
    let mut rows = vec![];
    for (m, t) in q.meals()? {
        for i in q.ayahs()? {
            if let Some(n) = t.notes.get(&i) {
                rows.push(json!({ "ref": quran().reference(i), "meal": m.id, "note": n }));
            }
        }
    }
    Ok(json!({ "count": rows.len(), "notes": rows }))
}

pub fn ayah_next(q: &Q) -> Result {
    let i = q.spans()?.last().unwrap().1;
    let n = q.within("n", Some(1), 1, 300)?;
    q.list(i + 1..=(i + n).min(AYAHS - 1))
}

pub fn ayah_prev(q: &Q) -> Result {
    let i = q.first()?;
    let n = q.within("n", Some(1), 1, 300)?;
    q.list(i.saturating_sub(n)..i)
}

pub fn ayah_context(q: &Q) -> Result {
    let (a, b) = q.spans()?[0];
    let n = q.within("around", Some(2), 1, 50)?;
    let s = quran().surah_of(a);
    q.list(a.saturating_sub(n).max(s.first)..=(b + n).min(s.first + s.ayahs - 1).max(b))
}

pub fn ayah_random(q: &Q) -> Result {
    let scope = q.scope()?;
    let mut rng = q.rng()?;
    let n = q.within("n", Some(1), 1, 100)?;
    let mut out = q.list((0..n).map(|_| scope[rng.below(scope.len())]).collect::<Vec<_>>())?;
    out["seed"] = json!(rng.seed);
    Ok(out)
}

/// One ayah a day, the same everywhere; every ayah has had its turn after 6236 days.
pub fn ayah_daily(q: &Q) -> Result {
    let day = match q.get("date") {
        Some(d) => super::plan::parse_date(q, &d)?,
        None => (q.now() / 86400) as i64,
    };
    // 2477 shares no factor with 6236, so the steps visit all of them
    let mut out = q.list([(day.rem_euclid(AYAHS as i64) as usize * 2477) % AYAHS])?;
    out["date"] = json!(super::plan::write_date(day));
    Ok(out)
}

/// Ayahs with exactly the same text.
pub fn ayah_same(q: &Q) -> Result {
    let k = quran();
    if q.get("ref").is_some() {
        let i = q.first()?;
        let mut out = q.list((0..AYAHS).filter(|&j| k.ayahs[j].clean == k.ayahs[i].clean))?;
        out["count"] = json!(out["ayahs"].as_array().unwrap().len());
        return Ok(out);
    }
    let mut seen: HashMap<&str, Vec<usize>> = HashMap::new();
    k.ayahs.iter().enumerate().for_each(|(i, a)| seen.entry(&a.clean).or_default().push(i));
    let mut groups: Vec<_> = seen.into_values().filter(|v| v.len() > 1).collect();
    groups.sort_by_key(|v| (std::cmp::Reverse(v.len()), v[0]));
    let rows: Vec<Value> = groups.iter().take(q.limit(20)?).map(|v| json!({
        "times": v.len(), "text": k.ayahs[v[0]].text, "refs": v.iter().map(|&i| k.reference(i)).collect::<Vec<_>>().join(", ") })).collect();
    Ok(json!({ "total": groups.len(), "groups": rows }))
}

fn by_length(q: &Q, longest: bool) -> Result {
    let mut ids = q.scope()?;
    let len = |i: &usize| quran().ayahs[*i].words.len() * 1000 + letters(&quran().ayahs[*i].clean);
    ids.sort_by_key(len);
    if longest {
        ids.reverse();
    }
    let rows: Vec<Value> = ids.into_iter().take(q.limit(10)?).map(|i| {
        let a = &quran().ayahs[i];
        json!({ "ref": quran().reference(i), "surah": q.surah_name(a.surah), "words": a.words.len(), "letters": letters(&a.clean) })
    }).collect();
    Ok(json!({ "rows": rows }))
}

pub fn ayah_longest(q: &Q) -> Result {
    by_length(q, true)
}
pub fn ayah_shortest(q: &Q) -> Result {
    by_length(q, false)
}

/// A line ready to paste under a quotation.
pub fn ayah_cite(q: &Q) -> Result {
    let meals = q.meals()?;
    let mut out = String::new();
    for (a, b) in q.spans()? {
        let k = quran();
        if !out.is_empty() {
            out += "\n\n";
        }
        out += &(a..=b).map(|i| format!("{} ({})", k.ayahs[i].text, text::arabic_digits(k.ayahs[i].number))).collect::<Vec<_>>().join(" ");
        for (_, t) in &meals {
            out += &format!("\n\"{}\"", (a..=b).map(|i| t.text[i].trim()).collect::<Vec<_>>().join(" "));
        }
        let names = meals.iter().map(|(m, _)| m.name.as_str()).collect::<Vec<_>>().join(", ");
        out += &format!("\n({}, {}{}{})", q.surah_name(k.ayahs[a].surah), refs::write(a, b), if names.is_empty() { "" } else { "; " }, names);
    }
    Ok(json!({ "content": out }))
}

// ---- surahs

pub fn surah_row(q: &Q, n: usize) -> Value {
    let s = &quran().surahs[n - 1];
    json!({ "surah": n, "name": q.surah_name(n), "arabic": s.arabic, "ayahs": s.ayahs, "revealed": place(q, s.meccan), "order": s.order, "page": quran().part("page", s.first) })
}

pub fn surah_rows(q: &Q, ids: impl IntoIterator<Item = usize>) -> Result {
    let rows: Vec<Value> = ids.into_iter().map(|n| surah_row(q, n)).collect();
    Ok(json!({ "count": rows.len(), "surahs": rows }))
}

pub fn surah_list(q: &Q) -> Result {
    surah_rows(q, 1..=114)
}
pub fn surah_order(q: &Q) -> Result {
    let mut v: Vec<_> = quran().surahs.iter().collect();
    v.sort_by_key(|s| s.order);
    surah_rows(q, v.iter().map(|s| s.number))
}
pub fn surah_meccan(q: &Q) -> Result {
    surah_rows(q, quran().surahs.iter().filter(|s| s.meccan).map(|s| s.number))
}
pub fn surah_medinan(q: &Q) -> Result {
    surah_rows(q, quran().surahs.iter().filter(|s| !s.meccan).map(|s| s.number))
}
fn surah_size(q: &Q, longest: bool) -> Result {
    let mut v: Vec<(usize, usize)> = quran().surahs.iter().map(|s| (quran().ayahs[s.first..s.first + s.ayahs].iter().map(|a| a.words.len()).sum(), s.number)).collect();
    v.sort();
    if longest {
        v.reverse();
    }
    let rows: Vec<Value> = v.iter().take(q.limit(10)?).map(|&(w, n)| {
        let mut r = surah_row(q, n);
        r["words"] = json!(w);
        r
    }).collect();
    Ok(json!({ "surahs": rows }))
}
pub fn surah_longest(q: &Q) -> Result {
    surah_size(q, true)
}
pub fn surah_shortest(q: &Q) -> Result {
    surah_size(q, false)
}

pub fn surah_info(q: &Q) -> Result {
    let k = quran();
    let s = q.surah()?;
    let last = s.first + s.ayahs - 1;
    let of = |u: &str| match (k.part(u, s.first), k.part(u, last)) {
        (a, b) if a == b => a.to_string(),
        (a, b) => format!("{a}-{b}"),
    };
    let ayahs = &k.ayahs[s.first..=last];
    Ok(json!({
        "surah": s.number, "name": q.surah_name(s.number), "arabic": s.arabic, "latin": s.latin, "turkish": s.turkish, "meaning": if q.tr { s.anlam } else { &s.meaning },
        "revealed": place(q, s.meccan), "order": s.order, "ayahs": s.ayahs,
        "rukus": k.part("ruku", last) - k.part("ruku", s.first) + 1,
        "words": ayahs.iter().map(|a| a.words.len()).sum::<usize>(), "letters": ayahs.iter().map(|a| letters(&a.clean)).sum::<usize>(),
        "juz": of("juz"), "page": of("page"),
        "sajda": k.sajdas.iter().filter(|&&i| (s.first..=last).contains(&i)).map(|&i| k.reference(i)).collect::<Vec<_>>().join(", "),
    }))
}

pub fn surah_find(q: &Q) -> Result {
    let query = q.need("query")?;
    let key = text::name_key(&query);
    let mut hits: Vec<(usize, usize)> = quran().surahs.iter().filter_map(|s| {
        [&s.turkish, &s.latin, &s.arabic].iter().map(|n| text::name_key(n)).filter_map(|n| {
            if n == key { Some(0) } else if n.starts_with(&key) { Some(1) } else if n.contains(&key) { Some(2) } else {
                let d = text::distance(&n, &key);
                (d <= 2 && d * 4 <= key.chars().count()).then_some(2 + d)
            }
        }).chain([s.meaning.as_str(), s.anlam].iter().any(|m| text::fold(m).contains(&text::fold(&query))).then_some(3)).min().map(|d| (d, s.number))
    }).collect();
    hits.sort();
    if hits.iter().any(|h| h.0 < 3) {
        hits.retain(|h| h.0 <= 3);
    }
    surah_rows(q, hits.into_iter().map(|h| h.1))
}

pub fn surah_first(q: &Q) -> Result {
    let s = q.surah()?;
    q.list(s.first..s.first + q.within("n", Some(1), 1, 300)?.min(s.ayahs))
}
pub fn surah_last(q: &Q) -> Result {
    let s = q.surah()?;
    let end = s.first + s.ayahs;
    q.list(end - q.within("n", Some(1), 1, 300)?.min(s.ayahs)..end)
}
pub fn surah_random(q: &Q) -> Result {
    let mut rng = q.rng()?;
    let mut r = surah_row(q, rng.below(114) + 1);
    r["seed"] = json!(rng.seed);
    Ok(r)
}

/// Surahs that open with separate letters: الم، يس، ق ...
pub fn surah_letters(q: &Q) -> Result {
    let k = quran();
    let mut rows = vec![];
    for s in &k.surahs {
        // the letters carry no vowel sign, only madda, dagger alef or a shadda inside طسم / الم
        let w = &k.ayahs[s.first].words[0];
        let word = text::cut(k.ayahs[s.first].text, w.start, w.end);
        if !word.chars().any(|c| matches!(c, '\u{64b}'..='\u{650}' | '\u{652}')) {
            // 42 goes on with a second ayah: حم / عسق
            let second = &k.ayahs[s.first + 1];
            let extra = (second.words.len() == 1 && !second.text.chars().any(|c| matches!(c, '\u{64b}'..='\u{650}' | '\u{652}'))).then_some(second.text);
            rows.push(json!({ "surah": s.number, "name": q.surah_name(s.number), "letters": extra.map_or(word.clone(), |e| format!("{word} {e}")) }));
        }
    }
    Ok(json!({ "count": rows.len(), "surahs": rows }))
}

pub fn surah_unique(q: &Q) -> Result {
    let s = q.surah()?;
    let k = quran();
    let mine = s.first..s.first + s.ayahs;
    let others: HashSet<&str> = k.ayahs.iter().enumerate().filter(|(i, _)| !mine.contains(i)).flat_map(|(_, a)| a.words.iter().map(|w| w.clean.as_str())).collect();
    let (mut seen, mut rows) = (HashSet::new(), vec![]);
    for i in mine {
        let a = &k.ayahs[i];
        for w in &a.words {
            if !others.contains(w.clean.as_str()) && seen.insert(&w.clean) {
                rows.push(json!({ "ref": k.reference(i), "word": text::cut(a.text, w.start, w.end), "plain": w.clean }));
            }
        }
    }
    let total = rows.len();
    rows.truncate(q.limit(30)?);
    Ok(json!({ "surah": q.surah_name(s.number), "total": total, "words": rows }))
}

pub fn surah_compare(q: &Q) -> Result {
    let ids: Vec<usize> = q.spans()?.iter().flat_map(|&(a, b)| quran().ayahs[a].surah..=quran().ayahs[b].surah).collect();
    let rows: Vec<Value> = ids.iter().map(|&n| {
        let s = &quran().surahs[n - 1];
        let mut r = surah_row(q, n);
        let a = &quran().ayahs[s.first..s.first + s.ayahs];
        r["words"] = json!(a.iter().map(|a| a.words.len()).sum::<usize>());
        r["letters"] = json!(a.iter().map(|a| letters(&a.clean)).sum::<usize>());
        r
    }).collect();
    Ok(json!({ "surahs": rows }))
}

// ---- juz, hizb, quarter, page, manzil, ruku: the group name is the unit

pub fn number(q: &Q) -> Result<usize> {
    let (u, max) = (q.cmd.group, quran().units[q.cmd.group].len());
    q.within("n", None, 1, max).or_else(|e| if e.code == "range" {
        q.err("range", format!("The number of a {u} goes from 1 to {max}."), format!("Bu sayı 1 ile {max} arasında olmalı."))
    } else {
        Err(e)
    })
}

pub fn unit_row(q: &Q, n: usize) -> Value {
    let k = quran();
    let (a, b) = k.span(q.cmd.group, n);
    let surahs = (k.ayahs[a].surah, k.ayahs[b].surah);
    let names = if surahs.0 == surahs.1 { q.surah_name(surahs.0).to_string() } else { format!("{} - {}", q.surah_name(surahs.0), q.surah_name(surahs.1)) };
    json!({ q.cmd.group: n, "from": k.reference(a), "to": k.reference(b), "ayahs": b - a + 1, "page": k.part("page", a), "surahs": names })
}

pub fn unit_list(q: &Q) -> Result {
    let all = quran().units[q.cmd.group].len();
    let rows: Vec<Value> = (1..=all).take(q.limit(0)?).map(|n| unit_row(q, n)).collect();
    Ok(json!({ "total": all, "rows": rows }))
}
pub fn unit_show(q: &Q) -> Result {
    let (a, b) = quran().span(q.cmd.group, number(q)?);
    q.list(a..=b)
}
pub fn unit_info(q: &Q) -> Result {
    let n = number(q)?;
    let (a, b) = quran().span(q.cmd.group, n);
    let mut r = unit_row(q, n);
    let ayahs = &quran().ayahs[a..=b];
    r["words"] = json!(ayahs.iter().map(|a| a.words.len()).sum::<usize>());
    r["letters"] = json!(ayahs.iter().map(|a| letters(&a.clean)).sum::<usize>());
    r["starts_with"] = json!(ayahs[0].text);
    Ok(r)
}
/// Which part a reference falls in.
pub fn unit_of(q: &Q) -> Result {
    let (a, b) = q.spans()?[0];
    let u = q.cmd.group;
    let rows: Vec<Value> = (quran().part(u, a)..=quran().part(u, b)).map(|n| unit_row(q, n)).collect();
    Ok(json!({ "ref": refs::write(a, b), "rows": rows }))
}
pub fn unit_random(q: &Q) -> Result {
    let mut rng = q.rng()?;
    let mut r = unit_row(q, rng.below(quran().units[q.cmd.group].len()) + 1);
    r["seed"] = json!(rng.seed);
    Ok(r)
}

pub fn sajda_list(q: &Q) -> Result {
    let k = quran();
    let rows: Vec<Value> = k.sajdas.iter().enumerate().map(|(n, &i)| json!({ "sajda": n + 1, "ref": k.reference(i), "surah": q.surah_name(k.ayahs[i].surah), "juz": k.part("juz", i), "page": k.part("page", i) })).collect();
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
pub fn sajda_show(q: &Q) -> Result {
    match q.num("n")? {
        Some(_) => q.list([quran().sajdas[q.within("n", None, 1, 15)? - 1]]),
        None => q.list(quran().sajdas.iter().copied()),
    }
}
pub fn sajda_next(q: &Q) -> Result {
    let i = q.first()?;
    q.list([*quran().sajdas.iter().find(|&&s| s >= i).unwrap_or(&quran().sajdas[0])])
}
pub fn sajda_in(q: &Q) -> Result {
    let ids: HashSet<usize> = q.ayahs()?.into_iter().collect();
    q.list(quran().sajdas.iter().copied().filter(|i| ids.contains(i)).collect::<Vec<_>>())
}

// ---- translations

fn meal_row(m: &data::MealInfo) -> Value {
    json!({ "id": m.id, "lang": m.lang, "name": m.name, "source": m.source, "version": m.version, "oir": m.oir })
}
pub fn meal_list(q: &Q) -> Result {
    let lang = q.get("language").map(|l| l.to_lowercase());
    let rows: Vec<Value> = data::meals().iter().filter(|m| lang.as_ref().is_none_or(|l| *l == m.lang)).map(meal_row).collect();
    Ok(json!({ "count": rows.len(), "meals": rows }))
}
pub fn meal_languages(_: &Q) -> Result {
    let mut rows: Vec<(String, Vec<String>)> = vec![];
    for m in data::meals() {
        match rows.iter_mut().find(|r| r.0 == m.lang) {
            Some(r) => r.1.push(m.id),
            None => rows.push((m.lang, vec![m.id])),
        }
    }
    rows.sort();
    Ok(json!({ "count": rows.len(), "languages": rows.iter().map(|(l, ids)| json!({ "lang": l, "meals": ids.join(", ") })).collect::<Vec<_>>() }))
}
pub fn meal_info(q: &Q) -> Result {
    let id = q.need("id")?;
    let Some(m) = data::meals().into_iter().find(|m| m.id == id) else {
        return q.err("meal", format!("No translation \"{id}\". `qn meal list` shows them all."), format!("\"{id}\" diye bir meal yok. Hepsi: `qn meal list`"));
    };
    let t = q.open(&id)?;
    Ok(json!({ "id": m.id, "lang": m.lang, "name": m.name, "publisher": m.publisher, "source": m.source, "version": m.version, "url": m.url, "oir": m.oir, "oir_url": data::oir_link(&m.oir), "ayahs_with_notes": t.notes.len() }))
}
pub fn meal_show(q: &Q) -> Result {
    let meals = q.meals()?;
    let mut rows = vec![];
    for i in q.ayahs()? {
        let mut a = q.ayah(i, &meals);
        a.as_object_mut().unwrap().retain(|k, _| k != "text" && k != "basmala");
        rows.push(a);
    }
    Ok(json!({ "ayahs": rows }))
}
