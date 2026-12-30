//! The reader's own records: bookmarks, notes, collections, the reading log, khatm, hifz, settings, shortcuts.
//! They live in one JSON object that the program around the engine keeps.
use super::find::percent;
use super::plan::{self, parse_date, write_date, PAGES};
use crate::data::{self, quran, AYAHS};
use crate::engine::{closest, Result, Q};
use crate::{refs, text};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};

fn list<'a>(s: &'a Value, key: &str) -> &'a [Value] {
    s[key].as_array().map_or(&[], Vec::as_slice)
}
fn list_mut<'a>(s: &'a mut Value, key: &str) -> &'a mut Vec<Value> {
    if !s[key].is_array() {
        s[key] = json!([]);
    }
    s[key].as_array_mut().unwrap()
}
fn map_mut<'a>(s: &'a mut Value, key: &str) -> &'a mut Map<String, Value> {
    if !s[key].is_object() {
        s[key] = json!({});
    }
    s[key].as_object_mut().unwrap()
}
fn done(q: &Q, en: impl AsRef<str>, tr: impl AsRef<str>) -> Result {
    Ok(json!({ "note": q.say(en.as_ref(), tr.as_ref()) }))
}
fn date_of(v: &Value) -> String {
    v.as_i64().map_or(String::new(), write_date)
}
/// The n-th of a list, counted from 1.
fn nth(q: &Q, len: usize) -> Result<usize> {
    if len == 0 {
        return q.err("empty", "The list is empty.", "Liste boş.");
    }
    q.within("n", None, 1, len).map(|n| n - 1)
}
fn written(q: &Q, s: &str) -> Result<String> {
    Ok(q.parse(s)?.iter().map(|&(a, b)| refs::write(a, b)).collect::<Vec<_>>().join(", "))
}
fn ids(q: &Q, s: &str) -> Result<Vec<usize>> {
    Ok(q.parse(s)?.into_iter().flat_map(|(a, b)| a..=b).collect())
}
fn name_of(q: &Q, r: &str) -> String {
    refs::parse(r).ok().map_or(String::new(), |v| q.surah_name(quran().ayahs[v[0].0].surah).to_string())
}

// ---- bookmarks

pub fn bookmark_add(q: &Q) -> Result {
    let r = written(q, &q.need("ref")?)?;
    let mut s = q.state()?;
    let today = q.today();
    let b = list_mut(&mut s, "bookmarks");
    b.retain(|x| x["ref"] != json!(r));
    b.push(json!({ "ref": r, "label": q.get("label").unwrap_or_default(), "day": today }));
    let n = b.len();
    q.keep(s);
    done(q, format!("Bookmark {n}: {r}"), format!("{n}. yer imi: {r}"))
}
fn bookmark_rows(q: &Q, s: &Value, keep: impl Fn(&Value) -> bool) -> Vec<Value> {
    list(s, "bookmarks").iter().enumerate().filter(|(_, b)| keep(b)).map(|(i, b)| json!({ "n": i + 1, "ref": b["ref"], "surah": name_of(q, b["ref"].as_str().unwrap_or("")), "label": b["label"], "date": date_of(&b["day"]) })).collect()
}
pub fn bookmark_list(q: &Q) -> Result {
    let rows = bookmark_rows(q, &q.state()?, |_| true);
    if rows.is_empty() {
        return done(q, "No bookmarks yet. Add one: qn bookmark add 2:255", "Henüz yer imi yok. Eklemek için: qn bookmark add 2:255");
    }
    Ok(json!({ "count": rows.len(), "bookmarks": rows }))
}
pub fn bookmark_find(q: &Q) -> Result {
    let f = text::fold(&q.need("query")?);
    let rows = bookmark_rows(q, &q.state()?, |b| text::fold(b["label"].as_str().unwrap_or("")).contains(&f) || text::fold(&name_of(q, b["ref"].as_str().unwrap_or(""))).contains(&f));
    Ok(json!({ "count": rows.len(), "bookmarks": rows }))
}
pub fn bookmark_show(q: &Q) -> Result {
    let s = q.state()?;
    let b = list(&s, "bookmarks");
    let i = nth(q, b.len())?;
    q.list(ids(q, b[i]["ref"].as_str().unwrap_or(""))?)
}
pub fn bookmark_label(q: &Q) -> Result {
    let mut s = q.state()?;
    let b = list_mut(&mut s, "bookmarks");
    let i = nth(q, b.len())?;
    b[i]["label"] = json!(q.need("text")?);
    q.keep(s);
    bookmark_list(q)
}
pub fn bookmark_remove(q: &Q) -> Result {
    let mut s = q.state()?;
    let b = list_mut(&mut s, "bookmarks");
    let i = nth(q, b.len())?;
    let r = b.remove(i)["ref"].as_str().unwrap_or("").to_string();
    q.keep(s);
    done(q, format!("Removed: {r}"), format!("Silindi: {r}"))
}
pub fn bookmark_random(q: &Q) -> Result {
    let s = q.state()?;
    let b = list(&s, "bookmarks");
    if b.is_empty() {
        return bookmark_list(q);
    }
    q.list(ids(q, b[q.rng()?.below(b.len())]["ref"].as_str().unwrap_or(""))?)
}
fn clear(q: &Q, key: &str) -> Result {
    let mut s = q.state()?;
    let n = list(&s, key).len();
    if !q.flag("yes") && n > 0 {
        return q.err("sure", format!("This deletes {n} records. To go on add --yes"), format!("Bu, {n} kaydı siler. Eminsen --yes ekle"));
    }
    s[key] = json!([]);
    q.keep(s);
    done(q, format!("{n} deleted."), format!("{n} kayıt silindi."))
}
pub fn bookmark_clear(q: &Q) -> Result {
    clear(q, "bookmarks")
}

// ---- notes

pub fn note_add(q: &Q) -> Result {
    let r = written(q, &q.need("ref")?)?;
    let t = q.need("text")?;
    let mut s = q.state()?;
    let day = q.today();
    let v = list_mut(&mut s, "notes");
    v.push(json!({ "ref": r, "text": t, "day": day }));
    let n = v.len();
    q.keep(s);
    done(q, format!("Note {n} on {r}"), format!("{n}. not: {r}"))
}
fn note_rows(q: &Q, s: &Value, keep: impl Fn(&Value) -> bool) -> Result {
    let rows: Vec<Value> = list(s, "notes").iter().enumerate().filter(|(_, n)| keep(n)).map(|(i, n)| json!({ "n": i + 1, "ref": n["ref"], "surah": name_of(q, n["ref"].as_str().unwrap_or("")), "date": date_of(&n["day"]), "words": n["text"] })).collect();
    if rows.is_empty() {
        return done(q, "No notes here. Write one: qn note add 94:5 'with hardship, ease'", "Burada not yok. Yazmak için: qn note add 94:5 'zorlukla beraber kolaylık'");
    }
    Ok(json!({ "count": rows.len(), "notes": rows }))
}
pub fn note_list(q: &Q) -> Result {
    note_rows(q, &q.state()?, |_| true)
}
pub fn note_find(q: &Q) -> Result {
    let f = text::fold(&q.need("query")?);
    note_rows(q, &q.state()?, |n| text::fold(n["text"].as_str().unwrap_or("")).contains(&f))
}
/// The notes that touch a passage.
pub fn note_on(q: &Q) -> Result {
    let want: BTreeSet<usize> = q.ayahs()?.into_iter().collect();
    note_rows(q, &q.state()?, |n| refs::parse(n["ref"].as_str().unwrap_or("")).is_ok_and(|v| v.iter().any(|&(a, b)| want.range(a..=b).next().is_some())))
}
pub fn note_show(q: &Q) -> Result {
    let s = q.state()?;
    let v = list(&s, "notes");
    let n = &v[nth(q, v.len())?];
    let mut out = q.list(ids(q, n["ref"].as_str().unwrap_or(""))?)?;
    out["note"] = n["text"].clone();
    Ok(out)
}
pub fn note_edit(q: &Q) -> Result {
    let mut s = q.state()?;
    let t = q.need("text")?;
    let v = list_mut(&mut s, "notes");
    let i = nth(q, v.len())?;
    v[i]["text"] = json!(t);
    q.keep(s);
    done(q, format!("Note {} changed.", i + 1), format!("{}. not değişti.", i + 1))
}
pub fn note_remove(q: &Q) -> Result {
    let mut s = q.state()?;
    let v = list_mut(&mut s, "notes");
    let i = nth(q, v.len())?;
    v.remove(i);
    q.keep(s);
    done(q, format!("Note {} deleted.", i + 1), format!("{}. not silindi.", i + 1))
}
pub fn note_export(q: &Q) -> Result {
    let s = q.state()?;
    let mut out = format!("# {}\n", q.say("Notes", "Notlar"));
    for n in list(&s, "notes") {
        let r = n["ref"].as_str().unwrap_or("");
        out += &format!("\n## {} {r}\n\n", name_of(q, r));
        for i in ids(q, r)? {
            out += &format!("> {}\n", quran().ayahs[i].text);
        }
        out += &format!("\n{}\n\n*{}*\n", n["text"].as_str().unwrap_or(""), date_of(&n["day"]));
    }
    Ok(json!({ "content": out.trim_end() }))
}
pub fn note_clear(q: &Q) -> Result {
    clear(q, "notes")
}

// ---- collections: named lists of ayahs, usable everywhere as @name

fn key(q: &Q) -> Result<String> {
    let k = text::fold(&q.need("name")?).replace(' ', "");
    if k.is_empty() || matches!(k.as_str(), "bookmarks" | "yerimleri" | "yerimi" | "last" | "son") {
        return q.err("name", "Choose another name, of letters and digits.", "Harf ve rakamdan oluşan başka bir ad seç.");
    }
    Ok(k)
}
fn known(q: &Q, s: &Value) -> Result<String> {
    let k = key(q)?;
    if s["collections"][&k].is_array() {
        return Ok(k);
    }
    q.err("name", format!("No collection \"{k}\". All: qn collection list"), format!("\"{k}\" diye bir liste yok. Hepsi: qn collection list"))
}
pub fn collection_add(q: &Q) -> Result {
    let (k, r) = (key(q)?, q.need("ref")?);
    let new: Vec<String> = q.parse(&r)?.iter().map(|&(a, b)| refs::write(a, b)).collect();
    let mut s = q.state()?;
    let v = map_mut(&mut s, "collections").entry(k.clone()).or_insert(json!([]));
    let v = v.as_array_mut().unwrap();
    for r in new {
        if !v.contains(&json!(r)) {
            v.push(json!(r));
        }
    }
    let n = v.len();
    q.keep(s);
    done(q, format!("@{k} now holds {n}. Read it: qn @{k}"), format!("@{k} içinde {n} yer var. Okumak için: qn @{k}"))
}
pub fn collection_list(q: &Q) -> Result {
    let s = q.state()?;
    let rows: Vec<Value> = s["collections"].as_object().into_iter().flatten().map(|(k, v)| json!({ "name": format!("@{k}"), "count": v.as_array().map_or(0, Vec::len), "refs": v })).collect();
    if rows.is_empty() {
        return done(q, "No collections yet. Begin one: qn collection add dua 2:201, 3:8", "Henüz liste yok. Başlatmak için: qn collection add dua 2:201, 3:8");
    }
    Ok(json!({ "count": rows.len(), "collections": rows }))
}
pub fn collection_show(q: &Q) -> Result {
    let s = q.state()?;
    let k = known(q, &s)?;
    q.list(ids(q, &format!("@{k}"))?)
}
pub fn collection_remove(q: &Q) -> Result {
    let mut s = q.state()?;
    let k = known(q, &s)?;
    let gone: Vec<Value> = q.parse(&q.need("ref")?)?.iter().map(|&(a, b)| json!(refs::write(a, b))).collect();
    let v = s["collections"][&k].as_array_mut().unwrap();
    let before = v.len();
    v.retain(|r| !gone.contains(r));
    let (n, left) = (before - v.len(), v.len());
    q.keep(s);
    done(q, format!("{n} taken out, {left} left in @{k}."), format!("{n} yer çıkarıldı, @{k} içinde {left} kaldı."))
}
pub fn collection_rename(q: &Q) -> Result {
    let mut s = q.state()?;
    let k = known(q, &s)?;
    let to = text::fold(&q.need("to")?).replace(' ', "");
    if to.is_empty() || s["collections"][&to].is_array() {
        return q.err("name", "Choose another name.", "Başka bir ad seç.");
    }
    let m = map_mut(&mut s, "collections");
    let v = m.shift_remove(&k).unwrap();
    m.insert(to.clone(), v);
    q.keep(s);
    done(q, format!("@{k} is now @{to}"), format!("@{k} artık @{to}"))
}
pub fn collection_delete(q: &Q) -> Result {
    let mut s = q.state()?;
    let k = known(q, &s)?;
    map_mut(&mut s, "collections").shift_remove(&k);
    q.keep(s);
    done(q, format!("@{k} deleted."), format!("@{k} silindi."))
}

// ---- the reading log

/// Writes a passage into the log and remembers the place.
pub fn log_span(s: &mut Value, day: i64, a: usize, b: usize) {
    let v = list_mut(s, "log");
    // reading on from where one stopped today is one entry
    match v.last_mut().filter(|l| l["day"] == json!(day) && l["to"] == json!(a.wrapping_sub(1))) {
        Some(l) => l["to"] = json!(b),
        None => v.push(json!({ "day": day, "from": a, "to": b })),
    }
    s["place"] = json!({ "ref": quran().reference(b), "day": day });
}
fn days(s: &Value) -> BTreeMap<i64, usize> {
    let mut by = BTreeMap::new();
    for e in list(s, "log") {
        if let (Some(d), Some(a), Some(b)) = (e["day"].as_i64(), e["from"].as_u64(), e["to"].as_u64()) {
            *by.entry(d).or_default() += (b + 1).saturating_sub(a) as usize;
        }
    }
    by
}
fn goal(s: &Value) -> usize {
    s["goal"].as_u64().unwrap_or(10) as usize
}
/// Days in a row up to today, or up to yesterday while today is still open; and the longest run.
fn streak(by: &BTreeMap<i64, usize>, today: i64) -> (usize, usize) {
    let (mut best, mut run, mut last) = (0, 0, i64::MIN);
    for &d in by.keys() {
        run = if d == last + 1 { run + 1 } else { 1 };
        last = d;
        best = best.max(run);
    }
    let now = if last >= today - 1 { run } else { 0 };
    (now, best)
}
pub fn log_add(q: &Q) -> Result {
    let spans = q.spans()?;
    let day = match q.get("date") {
        Some(d) => parse_date(q, &d)?,
        None => q.today(),
    };
    let mut s = q.state()?;
    spans.iter().for_each(|&(a, b)| log_span(&mut s, day, a, b));
    q.keep(s);
    log_today(q)
}
pub fn log_today(q: &Q) -> Result {
    let s = q.state()?;
    let by = days(&s);
    let today = q.today();
    let n = by.get(&today).copied().unwrap_or(0);
    let (now, best) = streak(&by, today);
    let mut v = json!({ "date": write_date(today), "hijri": super::date::written(q, today), "ayahs": n, "goal": goal(&s), "goal_met": n >= goal(&s), "streak_days": now, "best_streak": best });
    if let Some(r) = s["place"]["ref"].as_str() {
        v["place"] = json!(format!("{} {r}", name_of(q, r)));
    }
    Ok(v)
}
pub fn log_list(q: &Q) -> Result {
    let s = q.state()?;
    let v = list(&s, "log");
    if v.is_empty() {
        return done(q, "Nothing logged yet. After reading: qn log add 2:1-20", "Henüz kayıt yok. Okuduktan sonra: qn log add 2:1-20");
    }
    let rows: Vec<Value> = v.iter().rev().take(q.limit(20)?).map(|e| {
        let (a, b) = (e["from"].as_u64().unwrap_or(0) as usize, (e["to"].as_u64().unwrap_or(0) as usize).min(AYAHS - 1));
        json!({ "date": date_of(&e["day"]), "ref": refs::write(a.min(b), b), "surah": q.surah_name(quran().ayahs[a.min(b)].surah), "ayahs": b + 1 - a.min(b) })
    }).collect();
    Ok(json!({ "total": v.len(), "rows": rows }))
}
pub fn log_streak(q: &Q) -> Result {
    let by = days(&q.state()?);
    let (now, best) = streak(&by, q.today());
    Ok(json!({ "streak_days": now, "best_streak": best, "days_read": by.len(), "first_day": by.keys().next().map(|d| write_date(*d)) }))
}
pub fn log_goal(q: &Q) -> Result {
    let mut s = q.state()?;
    if q.get("ayahs").is_some() {
        s["goal"] = json!(q.within("ayahs", None, 1, AYAHS)?);
        q.keep(s.clone());
    }
    Ok(json!({ "goal": goal(&s), "note": q.say("Ayahs a day. To change it: qn log goal 20", "Günlük ayet sayısı. Değiştirmek için: qn log goal 20") }))
}
fn span_of_days(q: &Q, n: i64) -> Result {
    let s = q.state()?;
    let (by, today, g) = (days(&s), q.today(), goal(&s));
    let rows: Vec<Value> = (today - n + 1..=today).map(|d| {
        let a = by.get(&d).copied().unwrap_or(0);
        json!({ "date": write_date(d), "ayahs": a, "goal_met": a >= g })
    }).collect();
    Ok(json!({ "ayahs": rows.iter().filter_map(|r| r["ayahs"].as_u64()).sum::<u64>(), "days_read": rows.iter().filter(|r| r["ayahs"] != 0).count(), "rows": rows }))
}
pub fn log_week(q: &Q) -> Result {
    span_of_days(q, 7)
}
pub fn log_month(q: &Q) -> Result {
    span_of_days(q, 30)
}
/// A year of squares, one for each day, a row for each weekday.
pub fn log_year(q: &Q) -> Result {
    let s = q.state()?;
    let (by, today, g) = (days(&s), q.today(), goal(&s));
    // weeks begin on Monday: 1970-01-05 was one
    let monday = today - (today - 4).rem_euclid(7);
    let names = if q.tr { ["Pt", "Sa", "Ça", "Pe", "Cu", "Ct", "Pz"] } else { ["Mo", "Tu", "We", "Th", "Fr", "Sa", "Su"] };
    let lines: Vec<String> = (0..7).map(|w| {
        let row: String = (0..53).rev().map(|k| {
            let d = monday - 7 * k + w;
            match by.get(&d) {
                _ if d > today => ' ',
                None => '·',
                Some(n) if n * 2 < g => '░',
                Some(n) if *n < g => '▒',
                Some(n) if *n < 2 * g => '▓',
                _ => '█',
            }
        }).collect();
        format!("{} {row}", names[w as usize])
    }).collect();
    let year: Vec<usize> = by.range(today - 370..=today).map(|x| *x.1).collect();
    Ok(json!({ "content": format!("{}\n\n{}", lines.join("\n"), q.say(&format!("{} ayahs on {} days", year.iter().sum::<usize>(), year.len()), &format!("{} günde {} ayet", year.len(), year.iter().sum::<usize>()))) }))
}
pub fn log_undo(q: &Q) -> Result {
    let mut s = q.state()?;
    if list_mut(&mut s, "log").pop().is_none() {
        return log_list(q);
    }
    let place = list(&s, "log").last().and_then(|e| e["to"].as_u64()).map(|b| json!({ "ref": quran().reference(b as usize) }));
    s["place"] = place.unwrap_or(Value::Null);
    q.keep(s);
    done(q, "The last entry is gone.", "Son kayıt silindi.")
}
pub fn log_stats(q: &Q) -> Result {
    let s = q.state()?;
    let by = days(&s);
    let mut read = BTreeSet::new();
    for e in list(&s, "log") {
        if let (Some(a), Some(b)) = (e["from"].as_u64(), e["to"].as_u64()) {
            read.extend(a..=b);
        }
    }
    let all: usize = by.values().sum();
    let best = by.iter().max_by_key(|x| x.1);
    Ok(json!({ "ayahs": all, "different_ayahs": read.len(), "percent": percent(read.len(), AYAHS), "days_read": by.len(), "ayahs_a_day": (all as f64 * 10.0 / by.len().max(1) as f64).round() / 10.0, "best_day": best.map(|x| format!("{} ({})", write_date(*x.0), x.1)) }))
}
pub fn log_left(q: &Q) -> Result {
    let s = q.state()?;
    let mut open = vec![true; AYAHS];
    for e in list(&s, "log") {
        if let (Some(a), Some(b)) = (e["from"].as_u64(), e["to"].as_u64()) {
            (a..=b).for_each(|i| if let Some(x) = open.get_mut(i as usize) { *x = false });
        }
    }
    let rows: Vec<Value> = quran().surahs.iter().filter_map(|x| {
        let n = open[x.first..x.first + x.ayahs].iter().filter(|o| **o).count();
        (n > 0).then(|| json!({ "surah": x.number, "name": q.surah_name(x.number), "ayahs_left": n, "ayahs": x.ayahs }))
    }).collect();
    Ok(json!({ "ayahs_left": open.iter().filter(|o| **o).count(), "rows": rows }))
}
pub fn log_clear(q: &Q) -> Result {
    clear(q, "log")
}

// ---- where the reader is

pub fn read_place(q: &Q) -> Result {
    let s = q.state()?;
    match s["place"]["ref"].as_str() {
        Some(r) => {
            let i = refs::parse(r).ok().map_or(0, |v| v[0].0);
            Ok(json!({ "ref": r, "surah": name_of(q, r), "page": quran().part("page", i), "juz": quran().part("juz", i), "date": date_of(&s["place"]["day"]) }))
        }
        None => done(q, "No place yet. Begin with: qn read open", "Henüz bir yer yok. Başlamak için: qn read open"),
    }
}
/// The next ayahs after the place, which moves on.
pub fn read_next(q: &Q) -> Result {
    let mut s = q.state()?;
    let from = match s["place"]["ref"].as_str().and_then(|r| refs::parse(r).ok()) {
        Some(v) if v[0].0 + 1 < AYAHS => v[0].0 + 1,
        _ => 0,
    };
    let to = (from + q.within("n", Some(5), 1, 300)? - 1).min(AYAHS - 1);
    let v = q.list(from..=to)?;
    log_span(&mut s, q.today(), from, to);
    q.keep(s);
    Ok(v)
}
pub fn read_mark(q: &Q) -> Result {
    let i = q.spans()?.last().unwrap().1;
    let mut s = q.state()?;
    s["place"] = json!({ "ref": quran().reference(i), "day": q.today() });
    q.keep(s);
    read_place(q)
}

// ---- a khatm in progress

fn khatm(q: &Q, s: &Value) -> Result {
    if s["khatm"].is_object() { Ok(s["khatm"].clone()) } else { q.err("khatm", "No khatm has been started. Begin: qn khatm start --days 30", "Başlatılmış bir hatim yok. Başlamak için: qn khatm start --days 30") }
}
fn n(v: &Value, k: &str) -> i64 {
    v[k].as_i64().unwrap_or(0)
}
/// Last ayah that should be read by the end of a day.
fn due(k: &Value, day: i64) -> usize {
    let (days, from) = (n(k, "days").max(1), n(k, "page").max(1));
    let left = PAGES as i64 + 1 - from;
    let gone = (day - n(k, "start") + 1).clamp(0, days);
    let page = from + gone * left / days - 1;
    if page < from { quran().span("page", from as usize).0.wrapping_sub(1) } else { quran().span("page", page as usize).1 }
}
pub fn khatm_start(q: &Q) -> Result {
    let mut s = q.state()?;
    if s["khatm"].is_object() && !q.flag("yes") {
        return q.err("sure", "A khatm is already in progress. To start over add --yes", "Süren bir hatim var. Baştan başlamak için --yes ekle");
    }
    let page = plan::from_page(q)?;
    let days = q.within("days", Some(30), 1, PAGES + 1 - page)?;
    s["khatm"] = json!({ "start": plan::start(q)?, "days": days, "page": page, "done": quran().span("page", page).0 as i64 - 1 });
    q.keep(s);
    khatm_status(q)
}
pub fn khatm_status(q: &Q) -> Result {
    let k = khatm(q, &q.state()?)?;
    let (today, read, days) = (q.today(), n(&k, "done"), n(&k, "days"));
    let want = due(&k, today) as i64;
    let page = |i: i64| if i < 0 { 0 } else { quran().part("page", i as usize) as i64 };
    let behind = page(want) - page(read);
    let mut v = json!({ "day": format!("{} / {days}", (today - n(&k, "start") + 1).clamp(0, days)), "ends": write_date(n(&k, "start") + days - 1), "percent": percent((read + 1).max(0) as usize, AYAHS), "read_up_to": if read < 0 { "-".into() } else { quran().reference(read as usize) }, "pages_left": PAGES as i64 - page(read) });
    v["today"] = json!(if want > read { refs::write((read + 1) as usize, want as usize) } else { q.say("done", "tamam") });
    v["pace"] = json!(match behind {
        0 => q.say("on time", "gününde"),
        b if b > 0 => q.say(&format!("{b} pages to read"), &format!("okunacak {b} sayfa")),
        b => q.say(&format!("{} pages ahead", -b), &format!("{} sayfa ileride", -b)),
    });
    Ok(v)
}
pub fn khatm_today(q: &Q) -> Result {
    let k = khatm(q, &q.state()?)?;
    let (read, want) = (n(&k, "done"), due(&k, q.today()) as i64);
    if want <= read {
        return done(q, "Today's portion is read.", "Bugünün payı okundu.");
    }
    q.list((read + 1) as usize..=want as usize)
}
/// Marks today's portion as read, or everything up to an ayah.
pub fn khatm_done(q: &Q) -> Result {
    let mut s = q.state()?;
    let k = khatm(q, &s)?;
    let read = n(&k, "done");
    let to = match q.get("ref") {
        Some(_) => q.spans()?.last().unwrap().1 as i64,
        None => due(&k, q.today()) as i64,
    };
    if to > read {
        log_span(&mut s, q.today(), (read + 1) as usize, to as usize);
    }
    s["khatm"]["done"] = json!(to);
    if to as usize == AYAHS - 1 {
        let today = q.today();
        list_mut(&mut s, "khatms").push(json!({ "start": k["start"], "end": today }));
        s["khatm"] = Value::Null;
        let count = list(&s, "khatms").len();
        q.keep(s);
        return done(q, format!("The khatm is complete. Khatms so far: {count}. A new one: qn khatm start"), format!("Hatim tamamlandı. Şimdiye kadar {count} hatim. Yenisi için: qn khatm start"));
    }
    q.keep(s);
    khatm_status(q)
}
pub fn khatm_history(q: &Q) -> Result {
    let s = q.state()?;
    let rows: Vec<Value> = list(&s, "khatms").iter().enumerate().map(|(i, k)| json!({ "n": i + 1, "from": date_of(&k["start"]), "to": date_of(&k["end"]), "days": n(k, "end") - n(k, "start") + 1 })).collect();
    if rows.is_empty() { done(q, "No finished khatm yet.", "Henüz biten hatim yok.") } else { Ok(json!({ "count": rows.len(), "rows": rows })) }
}
pub fn khatm_cancel(q: &Q) -> Result {
    let mut s = q.state()?;
    khatm(q, &s)?;
    if !q.flag("yes") {
        return q.err("sure", "This drops the khatm in progress. To go on add --yes", "Bu, süren hatmi bırakır. Eminsen --yes ekle");
    }
    s["khatm"] = Value::Null;
    q.keep(s);
    done(q, "The khatm is dropped; the reading log stays.", "Hatim bırakıldı, okuma kaydı duruyor.")
}

// ---- memorising: every passage comes back after 1, 3, 7, 14, 30, 60 and 120 days

const STEPS: [i64; 7] = [1, 3, 7, 14, 30, 60, 120];

pub fn hifz_add(q: &Q) -> Result {
    let per = q.within("ayahs", Some(5), 1, 300)?;
    let mut s = q.state()?;
    let today = q.today();
    let mut added = 0;
    for (a, b) in q.spans()? {
        for a in (a..=b).step_by(per) {
            let r = refs::write(a, (a + per - 1).min(b));
            let v = list_mut(&mut s, "hifz");
            if !v.iter().any(|x| x["ref"] == json!(r)) {
                v.push(json!({ "ref": r, "box": 0, "due": today, "added": today, "slips": 0 }));
                added += 1;
            }
        }
    }
    q.keep(s);
    done(q, format!("{added} passages added. Begin: qn hifz review"), format!("{added} parça eklendi. Başlamak için: qn hifz review"))
}
fn hifz_rows(q: &Q, s: &Value, keep: impl Fn(&Value) -> bool) -> Vec<Value> {
    list(s, "hifz").iter().enumerate().filter(|(_, h)| keep(h)).map(|(i, h)| json!({ "n": i + 1, "ref": h["ref"], "surah": name_of(q, h["ref"].as_str().unwrap_or("")), "level": h["box"], "due": date_of(&h["due"]), "slips": h["slips"] })).collect()
}
pub fn hifz_list(q: &Q) -> Result {
    let rows = hifz_rows(q, &q.state()?, |_| true);
    if rows.is_empty() {
        return done(q, "Nothing to memorise yet. Add: qn hifz add 67 --ayahs 5", "Ezber listesi boş. Eklemek için: qn hifz add 67 --ayahs 5");
    }
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
/// Positions in the list of what is due, the oldest first.
pub fn hifz_queue(s: &Value, today: i64) -> Vec<usize> {
    let mut v: Vec<(i64, usize)> = list(s, "hifz").iter().enumerate().map(|(i, h)| (n(h, "due"), i)).filter(|x| x.0 <= today).collect();
    v.sort_unstable();
    v.into_iter().map(|x| x.1).collect()
}
pub fn hifz_due(q: &Q) -> Result {
    let today = q.today();
    let s = q.state()?;
    let rows = hifz_rows(q, &s, |h| n(h, "due") <= today);
    if rows.is_empty() {
        let next = list(&s, "hifz").iter().map(|h| n(h, "due")).min();
        return match next {
            Some(d) => done(q, format!("Nothing is due today. Next: {}", write_date(d)), format!("Bugün tekrar yok. Sıradaki: {}", write_date(d))),
            None => hifz_list(q),
        };
    }
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
/// again: back to tomorrow; hard: the same step; good: the next one; easy: two steps on.
pub fn grade(s: &mut Value, i: usize, how: &str, today: i64) {
    let h = &mut list_mut(s, "hifz")[i];
    let level = n(h, "box");
    let next = match how {
        "again" => 0,
        "hard" => level.max(1),
        "easy" => level + 2,
        _ => level + 1,
    }.min(STEPS.len() as i64);
    if how == "again" {
        h["slips"] = json!(n(h, "slips") + 1);
    }
    h["box"] = json!(next);
    h["due"] = json!(today + STEPS[(next.max(1) - 1) as usize]);
    h["last"] = json!(today);
}
pub fn hifz_grade(q: &Q) -> Result {
    let mut s = q.state()?;
    let i = nth(q, list(&s, "hifz").len())?;
    let how = match text::fold(&q.get("grade").unwrap_or_else(|| "good".into())).as_str() {
        "again" | "yeniden" | "unuttum" | "1" => "again",
        "hard" | "zor" | "2" => "hard",
        "good" | "iyi" | "3" => "good",
        "easy" | "kolay" | "4" => "easy",
        x => return q.err("grade", format!("\"{x}\" is not a grade: again, hard, good or easy."), format!("\"{x}\" bir not değil: yeniden, zor, iyi ya da kolay.")),
    };
    grade(&mut s, i, how, q.today());
    let h = s["hifz"][i].clone();
    q.keep(s);
    Ok(json!({ "ref": h["ref"], "level": h["box"], "due": date_of(&h["due"]) }))
}
pub fn hifz_remove(q: &Q) -> Result {
    let mut s = q.state()?;
    let v = list_mut(&mut s, "hifz");
    let i = nth(q, v.len())?;
    let r = v.remove(i)["ref"].as_str().unwrap_or("").to_string();
    q.keep(s);
    done(q, format!("Removed: {r}"), format!("Silindi: {r}"))
}
pub fn hifz_stats(q: &Q) -> Result {
    let s = q.state()?;
    let v = list(&s, "hifz");
    let ayahs: usize = v.iter().filter_map(|h| refs::parse(h["ref"].as_str()?).ok()).flatten().map(|(a, b)| b - a + 1).sum();
    let today = q.today();
    let rows: Vec<Value> = (0..=STEPS.len()).map(|l| json!({ "level": l, "again_after_days": if l == 0 { 0 } else { STEPS[l - 1] }, "passages": v.iter().filter(|h| n(h, "box") == l as i64).count() })).collect();
    Ok(json!({ "passages": v.len(), "ayahs": ayahs, "due_today": hifz_queue(&s, today).len(), "slips": v.iter().map(|h| n(h, "slips")).sum::<i64>(), "rows": rows }))
}
pub fn hifz_forecast(q: &Q) -> Result {
    let s = q.state()?;
    let today = q.today();
    let days = q.within("days", Some(14), 1, 365)? as i64;
    let rows: Vec<Value> = (0..days).map(|d| json!({ "date": write_date(today + d), "passages": list(&s, "hifz").iter().filter(|h| if d == 0 { n(h, "due") <= today } else { n(h, "due") == today + d }).count() })).collect();
    Ok(json!({ "rows": rows }))
}

// ---- settings

/// Name, what it is for, in English and Turkish.
const SETTINGS: [(&str, &str, &str); 8] = [("meal", "translations shown, as tr-ozek,en", "gösterilen mealler, tr-ozek,en gibi"), ("tafsir", "commentaries shown, as jalalayn,tabari", "gösterilen tefsirler, jalalayn,tabari gibi"), ("lang", "language of the interface: tr, en", "arayüz dili: tr, en"), ("reciter", "reciter for audio", "tilavet için okuyucu"), ("limit", "how many results", "kaç sonuç gösterilsin"),
    ("color", "always, never, auto", "always, never, auto"), ("format", "text, json, md, csv …", "text, json, md, csv …"), ("player", "program that plays audio, as mpv", "sesi çalan program, mpv gibi")];

pub fn config_list(q: &Q) -> Result {
    let s = q.state()?;
    Ok(json!({ "rows": SETTINGS.iter().map(|x| json!({ "key": x.0, "value": s["config"][x.0].as_str().unwrap_or("-"), "about": if q.tr { x.2 } else { x.1 } })).collect::<Vec<_>>() }))
}
fn setting(q: &Q) -> Result<&'static str> {
    let k = q.need("key")?;
    match SETTINGS.iter().find(|s| s.0 == k.to_lowercase()) {
        Some(s) => Ok(s.0),
        None => {
            let near = closest(&k, SETTINGS.iter().map(|s| s.0)).unwrap_or("meal");
            q.err("setting", format!("No setting \"{k}\". Did you mean {near}? All: qn config list"), format!("\"{k}\" diye bir ayar yok. {near} mi demek istedin? Hepsi: qn config list"))
        }
    }
}
pub fn config_get(q: &Q) -> Result {
    let k = setting(q)?;
    Ok(json!({ "key": k, "value": q.state()?["config"][k].as_str().unwrap_or("-") }))
}
pub fn config_set(q: &Q) -> Result {
    let (k, v) = (setting(q)?, q.need("value")?);
    let wrong = |en: &str, tr: &str| q.err("setting", en, tr);
    match k {
        "meal" => {
            for m in v.split(',').map(|m| m.trim().to_lowercase()) {
                if !matches!(m.as_str(), "none" | "yok" | "all" | "hepsi") && !data::meals().iter().any(|x| x.id == m || x.lang == m) {
                    return wrong(&format!("No translation \"{m}\". All: qn meal list"), &format!("\"{m}\" diye bir meal yok. Hepsi: qn meal list"));
                }
            }
        }
        "tafsir" => v.split(',').try_for_each(|t| super::tafsir::known(q, t.trim()).map(|_| ()))?,
        "lang" if !matches!(v.as_str(), "tr" | "en") => return wrong("Write tr or en.", "tr ya da en yaz."),
        "color" if !matches!(v.as_str(), "always" | "never" | "auto") => return wrong("Write always, never or auto.", "always, never ya da auto yaz."),
        "limit" if v.parse::<usize>().is_err() => return wrong("Write a number.", "Bir sayı yaz."),
        "format" if !crate::out::FORMATS.contains(&v.as_str()) => return wrong(&format!("Formats: {}", crate::out::FORMATS.join(", ")), &format!("Biçimler: {}", crate::out::FORMATS.join(", "))),
        _ => {}
    }
    let mut s = q.state()?;
    map_mut(&mut s, "config").insert(k.into(), json!(v));
    q.keep(s);
    Ok(json!({ "key": k, "value": v }))
}
pub fn config_unset(q: &Q) -> Result {
    let k = setting(q)?;
    let mut s = q.state()?;
    map_mut(&mut s, "config").shift_remove(k);
    q.keep(s);
    config_list(q)
}
pub fn config_path(q: &Q) -> Result {
    q.state()?;
    let h = q.host.borrow();
    Ok(json!({ "folder": h.home, "records": format!("{}/state.json", h.home.trim_end_matches(['/', '\\'])) }))
}
pub fn config_export(q: &Q) -> Result {
    Ok(json!({ "content": serde_json::to_string_pretty(&q.state()?).unwrap() }))
}
/// Takes the text of `config export` back.
pub fn config_import(q: &Q) -> Result {
    let t = q.need("text")?;
    let old = q.state()?;
    let Ok(Value::Object(new)) = serde_json::from_str::<Value>(&t) else { return q.err("json", "This is not a file written by: qn config export", "Bu, qn config export ile yazılmış bir dosya değil") };
    if !new.contains_key("v") {
        return q.err("json", "This is not a file written by: qn config export", "Bu, qn config export ile yazılmış bir dosya değil");
    }
    if old.as_object().is_some_and(|o| o.len() > 1) && !q.flag("yes") {
        return q.err("sure", "Your records will be replaced. To go on add --yes", "Şimdiki kayıtların yerine bunlar geçecek. Eminsen --yes ekle");
    }
    q.keep(Value::Object(new));
    done(q, "The records are in place.", "Kayıtlar yerine kondu.")
}
pub fn config_reset(q: &Q) -> Result {
    let mut s = q.state()?;
    if !q.flag("yes") {
        return q.err("sure", "The settings go back to the beginning; bookmarks, notes and plans stay. To go on add --yes", "Ayarlar başa döner; yer imleri, notlar ve planlar kalır. Eminsen --yes ekle");
    }
    s["config"] = json!({});
    q.keep(s);
    config_list(q)
}

// ---- shortcuts

pub fn alias_add(q: &Q) -> Result {
    let k = q.need("name")?;
    if k.starts_with(['-', '@']) || k.contains(' ') || k.starts_with(|c: char| c.is_ascii_digit()) || crate::cli::group(&k).is_some() || ["help", "yardim", "version", "random", "rastgele", "today", "bugun", "find", "bul", "commands", "komutlar", "sources", "kaynaklar", "update", "upgrade", "guncelle"].contains(&text::fold(&k).as_str()) {
        return q.err("name", format!("\"{k}\" already means something. Choose another name."), format!("\"{k}\" zaten bir anlam taşıyor. Başka bir ad seç."));
    }
    let line = q.need("line")?;
    let line = line.strip_prefix("qn ").unwrap_or(&line).to_string();
    let mut s = q.state()?;
    map_mut(&mut s, "alias").insert(k.clone(), json!(line));
    q.keep(s);
    done(q, format!("qn {k} now runs: qn {line}"), format!("qn {k} artık şunu çalıştırır: qn {line}"))
}
pub fn alias_list(q: &Q) -> Result {
    let s = q.state()?;
    let rows: Vec<Value> = s["alias"].as_object().into_iter().flatten().map(|(k, v)| json!({ "name": k, "command": v })).collect();
    if rows.is_empty() { done(q, "No shortcuts yet. Make one: qn alias add morning 'read next --n 10'", "Henüz kısayol yok. Eklemek için: qn alias add sabah 'read next --n 10'") } else { Ok(json!({ "count": rows.len(), "rows": rows })) }
}
pub fn alias_remove(q: &Q) -> Result {
    let k = q.need("name")?;
    let mut s = q.state()?;
    if map_mut(&mut s, "alias").shift_remove(&k).is_none() {
        return q.err("name", format!("No shortcut \"{k}\"."), format!("\"{k}\" diye bir kısayol yok."));
    }
    q.keep(s);
    done(q, format!("Removed: {k}"), format!("Silindi: {k}"))
}
