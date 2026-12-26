//! Tajweed, statistics, khatm plans, memorising, quizzes.
use super::find::percent;
use super::read::{letters, place};
use crate::data::{quran, tajweed, AYAHS};
use crate::engine::{closest, Result, Q};
use crate::{refs, text};
use serde_json::{json, Value};
use std::collections::HashSet;

// ---- tajweed

/// id, English name, Turkish name, English and Turkish explanation, terminal colour.
pub const RULES: [(&str, &str, &str, &str, &str, u8); 18] = [
    ("madd_2", "Natural prolongation", "Medd-i tabiî", "Hold the long vowel for 2 beats.", "Uzun sesli bir elif miktarı uzatılır.", 180),
    ("madd_246", "Prolongation before a stop", "Medd-i ârız", "When you stop on the word, hold for 2, 4 or 6 beats.", "Kelimede durulunca 2, 4 ya da 6 vuruş uzatılır.", 215),
    ("madd_munfasil", "Separated prolongation", "Medd-i munfasıl", "Long vowel at the end of a word, hamza at the start of the next.", "Uzun sesli kelimenin sonunda, hemze sonraki kelimenin başındadır.", 208),
    ("madd_muttasil", "Connected prolongation", "Medd-i muttasıl", "Long vowel and hamza in the same word.", "Uzun sesli ve hemze aynı kelimededir.", 203),
    ("madd_6", "Necessary prolongation", "Medd-i lâzım", "Hold for 6 beats: a fixed sukun follows the long vowel.", "Uzun sesliden sonra kalıcı sükûn gelir, 6 vuruş uzatılır.", 196),
    ("ghunnah", "Nasal sound", "Gunne", "Doubled nun or mim, held in the nose for 2 beats.", "Şeddeli nun ya da mim, genizden 2 vuruş tutulur.", 78),
    ("ikhfa", "Hiding", "İhfâ", "Nun sakin or tanwin is hidden before one of 15 letters.", "Sâkin nun ya da tenvin, 15 harften biri gelince gizlenerek okunur.", 114),
    ("ikhfa_shafawi", "Hiding at the lips", "Dudak ihfâsı", "Mim sakin before ba.", "Sâkin mimden sonra be gelir.", 150),
    ("iqlab", "Turning into mim", "İklâb", "Nun sakin or tanwin before ba is read as mim.", "Sâkin nun ya da tenvin, be gelince mim gibi okunur.", 80),
    ("idghaam_ghunnah", "Merging with nasal sound", "İdgâm mea'l-gunne", "Nun sakin or tanwin merges into ya, nun, mim or waw, with ghunnah.", "Sâkin nun ya da tenvin; ye, nun, mim, vav harflerine gunneyle katılır.", 71),
    ("idghaam_shafawi", "Merging of two mims", "İdgâm misleyn (mim)", "Mim sakin merges into the mim after it, with ghunnah.", "Sâkin mim, sonraki mime gunneyle katılır.", 35),
    ("idghaam_no_ghunnah", "Merging without nasal sound", "İdgâm bilâ gunne", "Nun sakin or tanwin merges into lam or ra, without ghunnah.", "Sâkin nun ya da tenvin, lam ve ra harflerine gunnesiz katılır.", 245),
    ("idghaam_mutajanisayn", "Merging of letters from one place", "İdgâm mütecâniseyn", "Two letters formed at the same place merge.", "Çıkış yeri aynı olan iki harf birbirine katılır.", 246),
    ("idghaam_mutaqaribayn", "Merging of close letters", "İdgâm mütekâribeyn", "Two letters formed close to each other merge.", "Çıkış yeri birbirine yakın iki harf birbirine katılır.", 247),
    ("qalqalah", "Echo", "Kalkale", "Qaf, ta, ba, jim or dal with sukun is read with a slight bounce.", "Kaf, tı, be, cim ya da dal sâkinken hafifçe sektirilir.", 75),
    ("lam_shamsiyyah", "Silent lam of the article", "Şemsî lam", "The lam of al- is not read; the next letter is doubled.", "El takısının lamı okunmaz, sonraki harf şeddelenir.", 244),
    ("hamzat_wasl", "Connecting hamza", "Vasıl hemzesi", "Read only when you start with the word.", "Yalnız kelimeyle başlanınca okunur.", 243),
    ("silent", "Silent letter", "Okunmayan harf", "Written but not read.", "Yazılır, okunmaz.", 242),
];

pub(super) fn rule(q: &Q) -> Result<usize> {
    let s = q.need("rule")?;
    let key = text::fold(&s).replace([' ', '_'], "");
    let ids = |r: &(&str, &str, &str, &str, &str, u8)| [r.0, r.1, r.2].map(|n| text::fold(&n.replace('_', " ")).replace(' ', ""));
    if let Some(i) = RULES.iter().position(|r| ids(r).contains(&key)) {
        return Ok(i);
    }
    let near = closest(&s, RULES.iter().map(|r| r.0)).unwrap_or("ikhfa");
    q.err("rule", format!("No tajweed rule \"{s}\". Did you mean {near}? All: qn tajweed rules"), format!("\"{s}\" diye bir tecvid kuralı yok. {near} mi demek istedin? Hepsi: qn tajweed rules"))
}
pub(super) fn title(q: &Q, r: usize) -> &'static str {
    if q.tr { RULES[r].2 } else { RULES[r].1 }
}

pub fn tajweed_rules(q: &Q) -> Result {
    Ok(json!({ "count": 18, "rules": RULES.iter().map(|r| json!({ "rule": r.0, "name": if q.tr { r.2 } else { r.1 }, "about": if q.tr { r.4 } else { r.3 } })).collect::<Vec<_>>() }))
}
pub fn tajweed_rule(q: &Q) -> Result {
    let r = rule(q)?;
    let all = &tajweed().1;
    let at: Vec<usize> = (0..AYAHS).filter(|&i| all[i].iter().any(|m| m.rule == r)).collect();
    Ok(json!({ "rule": RULES[r].0, "name": title(q, r), "about": if q.tr { RULES[r].4 } else { RULES[r].3 }, "times": all.iter().flatten().filter(|m| m.rule == r).count(),
        "ayahs": at.len(), "examples": at.iter().take(5).map(|&i| quran().reference(i)).collect::<Vec<_>>().join(", ") }))
}
pub fn tajweed_show(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let mut used = vec![];
    let rows: Vec<Value> = ids.iter().map(|&i| {
        let marks = &tajweed().1[i];
        for m in marks {
            if !used.contains(&m.rule) {
                used.push(m.rule);
            }
        }
        json!({ "ref": quran().reference(i), "text": quran().ayahs[i].text, "tajweed": marks.iter().map(|m| json!([RULES[m.rule].0, m.start, m.end])).collect::<Vec<_>>() })
    }).collect();
    used.sort_unstable();
    Ok(json!({ "ayahs": rows, "legend": used.iter().map(|&r| json!({ "rule": RULES[r].0, "name": title(q, r) })).collect::<Vec<_>>() }))
}
/// Every mark of a passage with the word it is in.
pub fn tajweed_list(q: &Q) -> Result {
    let mut rows = vec![];
    for i in q.ayahs()? {
        let a = &quran().ayahs[i];
        for m in &tajweed().1[i] {
            let w = a.words.iter().position(|w| m.start < w.end).unwrap_or(0);
            rows.push(json!({ "at": format!("{}:{}", quran().reference(i), w + 1), "word": text::cut(a.text, a.words[w].start, a.words[w].end), "letters": text::cut(a.text, m.start, m.end), "rule": RULES[m.rule].0, "name": title(q, m.rule) }));
        }
    }
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
pub fn tajweed_find(q: &Q) -> Result {
    let r = rule(q)?;
    let mut total = 0;
    let mut rows = vec![];
    let limit = q.limit(20)?;
    for i in q.scope()? {
        let at: Vec<[usize; 2]> = tajweed().1[i].iter().filter(|m| m.rule == r).map(|m| [m.start, m.end]).collect();
        total += at.len();
        if !at.is_empty() && rows.len() < limit {
            rows.push(json!({ "ref": quran().reference(i), "text": quran().ayahs[i].text, "hits": at }));
        }
    }
    Ok(json!({ "rule": RULES[r].0, "name": title(q, r), "total": total, "ayahs": rows }))
}
pub fn tajweed_stats(q: &Q) -> Result {
    let mut n = [0usize; 18];
    q.scope()?.iter().flat_map(|&i| &tajweed().1[i]).for_each(|m| n[m.rule] += 1);
    let all = n.iter().sum();
    let mut v: Vec<usize> = (0..18).collect();
    v.sort_by_key(|&r| std::cmp::Reverse(n[r]));
    Ok(json!({ "total": all, "rows": v.iter().map(|&r| json!({ "rule": RULES[r].0, "name": title(q, r), "times": n[r], "percent": percent(n[r], all) })).collect::<Vec<_>>() }))
}

// ---- statistics

fn measure(ids: &[usize]) -> Value {
    let k = quran();
    let words: usize = ids.iter().map(|&i| k.ayahs[i].words.len()).sum();
    let chars: usize = ids.iter().map(|&i| letters(&k.ayahs[i].clean)).sum();
    let different: HashSet<&str> = ids.iter().flat_map(|&i| k.ayahs[i].words.iter().map(|w| w.clean.as_str())).collect();
    let one = |n: usize, d: usize| (n as f64 * 10.0 / d.max(1) as f64).round() / 10.0;
    json!({ "ayahs": ids.len(), "words": words, "different_words": different.len(), "letters": chars, "words_per_ayah": one(words, ids.len()), "letters_per_word": one(chars, words) })
}
fn merge(mut a: Value, b: Value) -> Value {
    let Value::Object(b) = b else { return a };
    a.as_object_mut().unwrap().extend(b);
    a
}
pub fn stats_quran(_: &Q) -> Result {
    let k = quran();
    Ok(merge(json!({ "surahs": 114, "juz": 30, "hizb": 60, "quarter": 240, "manzil": 7, "ruku": k.units["ruku"].len(), "page": 604, "sajda": k.sajdas.len() }), measure(&(0..AYAHS).collect::<Vec<_>>())))
}
pub fn stats_of(q: &Q) -> Result {
    let ids = q.ayahs()?;
    Ok(merge(json!({ "ref": q.need("ref")? }), merge(measure(&ids), json!({ "share_percent": percent(measure(&ids)["words"].as_u64().unwrap() as usize, quran().ayahs.iter().map(|a| a.words.len()).sum()) }))))
}
pub fn stats_compare(q: &Q) -> Result {
    let rows: Vec<Value> = q.spans()?.into_iter().map(|(a, b)| merge(json!({ "ref": refs::write(a, b), "surah": q.surah_name(quran().ayahs[a].surah) }), measure(&(a..=b).collect::<Vec<_>>()))).collect();
    Ok(json!({ "rows": rows }))
}
pub(super) fn stats_unit(q: &Q, unit: &str) -> Result {
    let rows: Vec<Value> = (1..=quran().units[unit].len()).map(|n| {
        let (a, b) = quran().span(unit, n);
        let mut r = json!({ unit: n });
        if unit == "surah" {
            r["name"] = json!(q.surah_name(n));
        }
        merge(r, measure(&(a..=b).collect::<Vec<_>>()))
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn stats_surahs(q: &Q) -> Result {
    stats_unit(q, "surah")
}
pub fn stats_juz(q: &Q) -> Result {
    stats_unit(q, "juz")
}
pub fn stats_places(q: &Q) -> Result {
    let k = quran();
    let rows: Vec<Value> = [true, false].iter().map(|&m| {
        let ids: Vec<usize> = (0..AYAHS).filter(|&i| k.surah_of(i).meccan == m).collect();
        merge(json!({ "revealed": place(q, m), "surahs": k.surahs.iter().filter(|s| s.meccan == m).count() }), measure(&ids))
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn stats_lengths(q: &Q) -> Result {
    let ids = q.scope()?;
    let steps = [(1, 1), (2, 4), (5, 9), (10, 19), (20, 39), (40, 79), (80, 200)];
    let rows: Vec<Value> = steps.iter().map(|&(a, b)| {
        let n = ids.iter().filter(|&&i| (a..=b).contains(&quran().ayahs[i].words.len())).count();
        json!({ "words": if a == b { a.to_string() } else { format!("{a}-{b}") }, "ayahs": n, "percent": percent(n, ids.len()) })
    }).collect();
    Ok(json!({ "rows": rows }))
}

// ---- dates, without a calendar library (proleptic Gregorian)

pub fn write_date(days: i64) -> String {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let d = z.rem_euclid(146_097);
    let y = (d - d / 1460 + d / 36524 - d / 146_096) / 365;
    let n = d - (365 * y + y / 4 - y / 100);
    let m = (5 * n + 2) / 153;
    let month = if m < 10 { m + 3 } else { m - 9 };
    format!("{:04}-{:02}-{:02}", y + era * 400 + i64::from(month <= 2), month, n - (153 * m + 2) / 5 + 1)
}
pub fn parse_date(q: &Q, s: &str) -> Result<i64> {
    let p: Vec<i64> = s.split('-').filter_map(|x| x.parse().ok()).collect();
    if let [y, m, d] = p[..] {
        if (1..=9999).contains(&y) && (1..=12).contains(&m) && (1..=31).contains(&d) {
            let y2 = y - i64::from(m <= 2);
            let yoe = y2.rem_euclid(400);
            let doy = (153 * ((m + 9) % 12) + 2) / 5 + d - 1;
            let days = y2.div_euclid(400) * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 719_468;
            if write_date(days) == format!("{y:04}-{m:02}-{d:02}") {
                return Ok(days);
            }
        }
    }
    q.err("date", format!("\"{s}\" is not a date. Write 2027-02-08."), format!("\"{s}\" bir tarih değil. 2027-02-08 gibi yaz."))
}
pub(super) fn start(q: &Q) -> Result<i64> {
    match q.get("start") {
        Some(s) => parse_date(q, &s),
        None => Ok((q.now() / 86400) as i64),
    }
}

// ---- khatm

pub(super) const PAGES: usize = 604;

/// The page to go on from: `--from 2:255`, or the beginning.
pub(super) fn from_page(q: &Q) -> Result<usize> {
    Ok(match q.get("from") {
        Some(r) => quran().part("page", q.parse(&r)?[0].0),
        None => 1,
    })
}
pub fn khatm_plan(q: &Q) -> Result {
    let from = from_page(q)?;
    let left = PAGES + 1 - from;
    let days = q.within("days", Some(30), 1, left)?;
    let (day0, k) = (start(q)?, quran());
    let rows: Vec<Value> = (0..days).map(|d| {
        let (a, b) = (from + d * left / days, from + (d + 1) * left / days - 1);
        let (x, y) = (k.span("page", a).0, k.span("page", b).1);
        json!({ "day": d + 1, "date": write_date(day0 + d as i64), "pages": if a == b { a.to_string() } else { format!("{a}-{b}") }, "from": k.reference(x), "to": k.reference(y), "surah": q.surah_name(k.ayahs[x].surah) })
    }).collect();
    Ok(json!({ "days": days, "pages": left, "rows": rows }))
}
pub fn khatm_day(q: &Q) -> Result {
    let day = q.within("day", None, 1, PAGES)?;
    let plan = khatm_plan(q)?;
    match plan["rows"].get(day - 1) {
        Some(r) => q.list(q.parse(&format!("{}-{}", r["from"].as_str().unwrap(), r["to"].as_str().unwrap()))?.into_iter().flat_map(|(a, b)| a..=b).collect::<Vec<_>>()),
        None => q.err("range", format!("This plan has {} days.", plan["days"]), format!("Bu plan {} günlük.", plan["days"])),
    }
}
pub fn khatm_progress(q: &Q) -> Result {
    let i = q.spans()?.last().unwrap().1;
    let k = quran();
    let page = k.part("page", i);
    let words = |s: &[crate::data::Ayah]| s.iter().map(|a| a.words.len()).sum::<usize>();
    Ok(json!({ "ref": k.reference(i), "percent": percent(words(&k.ayahs[..=i]), words(&k.ayahs)), "ayahs_read": i + 1, "ayahs_left": AYAHS - 1 - i, "page": page, "pages_left": PAGES - page, "juz": k.part("juz", i) }))
}
pub fn khatm_pace(q: &Q) -> Result {
    let per = q.within("pages", None, 1, PAGES)?;
    let left = PAGES + 1 - from_page(q)?;
    let days = left.div_ceil(per);
    Ok(json!({ "pages_a_day": per, "pages": left, "days": days, "ends": write_date(start(q)? + days as i64 - 1) }))
}
/// Shares the 30 juz among people, by number or by name.
pub fn khatm_group(q: &Q) -> Result {
    let s = q.need("people")?;
    let names: Vec<String> = match s.parse::<usize>() {
        Ok(n) => (1..=n.min(31)).map(|i| i.to_string()).collect(),
        Err(_) => s.split(',').map(|n| n.trim().to_string()).filter(|n| !n.is_empty()).collect(),
    };
    let n = names.len();
    if n == 0 || n > 30 {
        return q.err("range", "Between 1 and 30 people can share the 30 juz.", "30 cüzü 1 ile 30 arasında kişi paylaşabilir.");
    }
    let k = quran();
    let rows: Vec<Value> = names.iter().enumerate().map(|(i, name)| {
        let (a, b) = (i * 30 / n + 1, (i + 1) * 30 / n);
        json!({ "person": name, "juz": if a == b { a.to_string() } else { format!("{a}-{b}") }, "from": k.reference(k.span("juz", a).0), "to": k.reference(k.span("juz", b).1), "pages": k.part("page", k.span("juz", b).1) - k.part("page", k.span("juz", a).0) + 1 })
    }).collect();
    Ok(json!({ "rows": rows }))
}

// ---- memorising

pub(super) fn blank(w: &str) -> String {
    "_".repeat(text::strip(w).chars().count().clamp(2, 6))
}
pub fn hifz_blanks(q: &Q) -> Result {
    let share = q.within("percent", Some(30), 1, 100)?;
    let ids = q.ayahs()?;
    let mut rng = q.rng()?;
    let rows: Vec<Value> = ids.into_iter().map(|i| {
        let a = &quran().ayahs[i];
        let mut order: Vec<usize> = (0..a.words.len()).collect();
        rng.shuffle(&mut order);
        order.truncate((a.words.len() * share).div_ceil(100));
        let words: Vec<String> = a.words.iter().enumerate().map(|(n, w)| {
            let s = text::cut(a.text, w.start, w.end);
            if order.contains(&n) { blank(&s) } else { s }
        }).collect();
        json!({ "ref": quran().reference(i), "text": words.join(" ") })
    }).collect();
    Ok(json!({ "ayahs": rows, "seed": rng.seed }))
}
pub fn hifz_initials(q: &Q) -> Result {
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| {
        let a = &quran().ayahs[i];
        json!({ "ref": quran().reference(i), "text": a.words.iter().map(|w| w.clean.chars().next().unwrap().to_string()).collect::<Vec<_>>().join(" ") })
    }).collect();
    Ok(json!({ "ayahs": rows }))
}
pub fn hifz_openings(q: &Q) -> Result {
    let n = q.within("n", Some(2), 1, 20)?;
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| {
        let a = &quran().ayahs[i];
        let end = a.words[n.min(a.words.len()) - 1].end;
        json!({ "ref": quran().reference(i), "text": format!("{}{}", text::cut(a.text, 0, end), if a.words.len() > n { " …" } else { "" }) })
    }).collect();
    Ok(json!({ "ayahs": rows }))
}
/// Learn one ayah, join it to those before it, go on.
pub fn hifz_steps(q: &Q) -> Result {
    let (a, b) = q.spans()?[0];
    if b - a > 49 {
        return q.err("range", "Take at most 50 ayahs at a time.", "Bir seferde en çok 50 ayet al.");
    }
    let times = q.within("times", Some(5), 1, 100)?;
    let mut rows = vec![];
    for i in a..=b {
        rows.push(json!({ "step": rows.len() + 1, "recite": refs::write(i, i), "times": times }));
        if i > a {
            rows.push(json!({ "step": rows.len() + 1, "recite": refs::write(a, i), "times": times.div_ceil(2) }));
        }
    }
    Ok(json!({ "rows": rows }))
}
/// New ayahs every day; each portion comes back after 1, 3, 7, 14 and 30 days.
pub fn hifz_plan(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let per = q.within("ayahs", Some(3), 1, 300)?;
    let day0 = start(q)?;
    let k = quran();
    let parts: Vec<String> = ids.chunks(per).map(|c| if c.windows(2).all(|w| w[1] == w[0] + 1) { refs::write(c[0], c[c.len() - 1]) } else { c.iter().map(|&i| k.reference(i)).collect::<Vec<_>>().join(",") }).collect();
    let days = parts.len() + 30;
    let rows: Vec<Value> = (0..days).filter_map(|d| {
        let new = parts.get(d).cloned().unwrap_or_default();
        let again: Vec<&str> = [1, 3, 7, 14, 30].iter().filter_map(|b| parts.get(d.checked_sub(*b)?).map(String::as_str)).collect();
        (!new.is_empty() || !again.is_empty()).then(|| json!({ "day": d + 1, "date": write_date(day0 + d as i64), "new": new, "repeat": again.join(", ") }))
    }).collect();
    Ok(json!({ "ayahs": ids.len(), "rows": rows }))
}

// ---- quizzes: `answer` is the number of the right option

pub(super) fn four(q: &Q, rng: &mut crate::engine::Rng, right: String, mut other: impl FnMut(&mut crate::engine::Rng) -> String, mut v: Value) -> Result {
    let mut options = vec![right.clone()];
    for _ in 0..400 {
        let o = other(rng);
        if !options.contains(&o) {
            options.push(o);
        }
        if options.len() == 4 {
            break;
        }
    }
    rng.shuffle(&mut options);
    v["answer"] = json!(options.iter().position(|o| *o == right).unwrap() + 1);
    v["options"] = json!(options);
    v["seed"] = json!(rng.seed);
    v["again"] = json!(format!("qn {} {}{} --seed {} --answer", q.cmd.group, q.cmd.name, q.get("in").map_or(String::new(), |s| format!(" --in \"{s}\"")), rng.seed));
    Ok(v)
}
pub fn quiz_next(q: &Q) -> Result {
    let k = quran();
    let ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| k.ayahs[i].number < k.surah_of(i).ayahs).collect();
    if ids.is_empty() {
        return q.err("range", "Choose a longer passage.", "Daha uzun bir bölüm seç.");
    }
    let mut rng = q.rng()?;
    let i = ids[rng.below(ids.len())];
    let s = k.surah_of(i);
    let v = json!({ "question": q.say("Which ayah comes next?", "Hangi ayet gelir?"), "ref": k.reference(i), "text": k.ayahs[i].text });
    // options from the same surah first, so length and style do not give it away
    four(q, &mut rng, k.ayahs[i + 1].text.into(), |r| k.ayahs[if s.ayahs > 5 { s.first + r.below(s.ayahs) } else { r.below(AYAHS) }].text.into(), v)
}
pub fn quiz_surah(q: &Q) -> Result {
    let (k, ids) = (quran(), q.scope()?);
    let mut rng = q.rng()?;
    let i = ids[rng.below(ids.len())];
    let v = json!({ "question": q.say("Which surah is this ayah from?", "Bu ayet hangi sureden?"), "text": k.ayahs[i].text });
    four(q, &mut rng, q.surah_name(k.ayahs[i].surah).into(), |r| q.surah_name(r.below(114) + 1).into(), v)
}
pub fn quiz_missing(q: &Q) -> Result {
    let k = quran();
    let ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| k.ayahs[i].words.len() > 3).collect();
    if ids.is_empty() {
        return q.err("range", "Choose a longer passage.", "Daha uzun bir bölüm seç.");
    }
    let mut rng = q.rng()?;
    let i = ids[rng.below(ids.len())];
    let a = &k.ayahs[i];
    let n = rng.below(a.words.len());
    let word = |a: &crate::data::Ayah, n: usize| text::cut(a.text, a.words[n].start, a.words[n].end);
    let shown: Vec<String> = (0..a.words.len()).map(|j| if j == n { "_____".into() } else { word(a, j) }).collect();
    let v = json!({ "question": q.say("Which word is missing?", "Hangi kelime eksik?"), "ref": k.reference(i), "text": shown.join(" ") });
    four(q, &mut rng, word(a, n), |r| {
        let b = &k.ayahs[r.below(AYAHS)];
        word(b, r.below(b.words.len()))
    }, v)
}
pub fn quiz_meal(q: &Q) -> Result {
    let (k, ids) = (quran(), q.scope()?);
    let meals = q.meals()?;
    let Some((m, t)) = meals.first() else { return q.err("meal", "Choose a translation.", "Bir meal seç.") };
    let mut rng = q.rng()?;
    let i = ids[rng.below(ids.len())];
    let v = json!({ "question": q.say("What does this ayah mean?", "Bu ayetin meali hangisi?"), "ref": k.reference(i), "text": k.ayahs[i].text, "meal": m.id });
    four(q, &mut rng, t.text[i].clone(), |r| t.text[r.below(AYAHS)].clone(), v)
}
pub fn quiz_juz(q: &Q) -> Result {
    let (k, ids) = (quran(), q.scope()?);
    let mut rng = q.rng()?;
    let i = ids[rng.below(ids.len())];
    let v = json!({ "question": q.say("Which juz is this ayah in?", "Bu ayet hangi cüzde?"), "text": k.ayahs[i].text });
    four(q, &mut rng, k.part("juz", i).to_string(), |r| (r.below(30) + 1).to_string(), v)
}
