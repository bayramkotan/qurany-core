//! Letters, vowel signs, abjad, charts, and more counts of tajweed and structure.
use super::find::{base, each, letter, letter_counts, look, percent, tally, How, ALPHABET};
use super::read::letters;
use super::{names, plan};
use crate::data::{quran, tajweed, AYAHS};
use crate::engine::{closest, Result, Q};
use crate::{refs, text};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};

// ---- letters

fn edges(q: &Q, first: bool) -> Result {
    let ids = q.scope()?;
    let at: Vec<String> = ids.iter().map(|&i| {
        let c = &quran().ayahs[i].clean;
        (if first { c.chars().next() } else { c.chars().last() }).map(base).unwrap().to_string()
    }).collect();
    let v = tally(at.iter().map(String::as_str));
    Ok(json!({ "ayahs": ids.len(), "rows": v.iter().map(|(l, n)| json!({ "letter": l, "ayahs": n, "percent": percent(*n, ids.len()) })).collect::<Vec<_>>() }))
}
pub fn letter_starts(q: &Q) -> Result {
    edges(q, true)
}
pub fn letter_ends(q: &Q) -> Result {
    edges(q, false)
}
pub fn letter_without(q: &Q) -> Result {
    let c = letter(q)?;
    let mut ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| !quran().ayahs[i].clean.chars().any(|x| base(x) == c)).collect();
    let total = ids.len();
    // the longest are the surprising ones
    ids.sort_by_key(|&i| std::cmp::Reverse(quran().ayahs[i].words.len()));
    ids.truncate(q.limit(10)?);
    let mut v = q.list(ids)?;
    v["total"] = json!(total);
    Ok(v)
}
pub fn letter_pairs(q: &Q) -> Result {
    let pairs: Vec<String> = each(q)?.iter().flat_map(|x| {
        let c: Vec<char> = x.2.clean.chars().filter(|c| *c != ' ').map(base).collect();
        c.windows(2).map(|p| p.iter().collect::<String>()).collect::<Vec<_>>()
    }).collect();
    let v = tally(pairs.iter().map(String::as_str));
    Ok(json!({ "total": v.len(), "rows": v.iter().take(q.limit(20)?).map(|(l, n)| json!({ "letters": l, "times": n, "percent": percent(*n, pairs.len()) })).collect::<Vec<_>>() }))
}
pub fn letter_juz(q: &Q) -> Result {
    let c = letter(q)?;
    let rows: Vec<Value> = (1..=30).map(|j| {
        let (a, b) = quran().span("juz", j);
        let by = letter_counts(&(a..=b).collect::<Vec<_>>());
        let n = by.get(&c).copied().unwrap_or(0);
        json!({ "juz": j, "times": n, "percent": percent(n, by.values().sum()) })
    }).collect();
    Ok(json!({ "letter": c.to_string(), "rows": rows }))
}
pub fn letter_words(q: &Q) -> Result {
    let c = letter(q)?;
    let w = each(q)?;
    let v = tally(w.iter().map(|x| x.2.clean.as_str()).filter(|w| w.chars().any(|x| base(x) == c)));
    Ok(json!({ "letter": c.to_string(), "total": v.len(), "rows": v.iter().take(q.limit(20)?).map(|(w, n)| json!({ "times": n, "word": w })).collect::<Vec<_>>() }))
}
pub fn letter_compare(q: &Q) -> Result {
    let by = letter_counts(&q.scope()?);
    let all: usize = by.values().sum();
    let s: Vec<char> = text::strip(&q.need("letters")?).chars().map(base).filter(|c| by.contains_key(c)).collect();
    if s.is_empty() {
        return q.err("letter", "Write Arabic letters, for example: qn letter compare صضطظ", "Arap harfleri yaz, örneğin: qn letter compare صضطظ");
    }
    Ok(json!({ "rows": s.iter().map(|c| json!({ "letter": c.to_string(), "times": by[c], "percent": percent(by[c], all) })).collect::<Vec<_>>() }))
}
const LETTERS: [(&str, &str, bool); 28] = [("alif", "elif", false), ("ba", "be", false), ("ta", "te", true), ("tha", "se", true), ("jim", "cim", false), ("ha", "ha", false), ("kha", "hı", false), ("dal", "dal", true), ("dhal", "zel", true), ("ra", "ra", true), ("zay", "ze", true),
    ("sin", "sin", true), ("shin", "şin", true), ("sad", "sad", true), ("dad", "dad", true), ("ta (heavy)", "tı", true), ("za (heavy)", "zı", true), ("ayn", "ayn", false), ("ghayn", "gayn", false), ("fa", "fe", false), ("qaf", "kaf", false), ("kaf", "kef", false), ("lam", "lam", true),
    ("mim", "mim", false), ("nun", "nun", true), ("ha (light)", "he", false), ("waw", "vav", false), ("ya", "ye", false)];
pub fn letter_names(q: &Q) -> Result {
    let by = letter_counts(&(0..AYAHS).collect::<Vec<_>>());
    let rows: Vec<Value> = ALPHABET.chars().zip(LETTERS).enumerate().map(|(i, (c, l))| json!({ "n": i + 1, "letter": c.to_string(), "name": if q.tr { l.1 } else { l.0 }, "abjad": value(c), "sun_letter": l.2, "code": format!("U+{:04X}", c as u32), "times": by[&c] })).collect();
    Ok(json!({ "count": 28, "rows": rows }))
}

// ---- vowel and reading signs of the Uthmani text

const SIGNS: [(char, &str, &str, &str); 14] = [('\u{64e}', "fatha", "Fatha", "Üstün"), ('\u{650}', "kasra", "Kasra", "Esre"), ('\u{64f}', "damma", "Damma", "Ötre"), ('\u{652}', "sukun", "Sukun", "Cezm"), ('\u{651}', "shadda", "Shadda", "Şedde"), ('\u{64b}', "fathatan", "Tanwin with fatha", "İki üstün"),
    ('\u{64d}', "kasratan", "Tanwin with kasra", "İki esre"), ('\u{64c}', "dammatan", "Tanwin with damma", "İki ötre"), ('\u{653}', "madda", "Madda", "Med işareti"), ('\u{670}', "dagger-alif", "Dagger alif", "Küçük elif"), ('\u{6e5}', "small-waw", "Small waw", "Küçük vav"), ('\u{6e6}', "small-ya", "Small ya", "Küçük ye"),
    ('\u{6e2}', "small-mim", "Small mim", "Küçük mim"), ('\u{654}', "hamza", "Hamza above", "Üstte hemze")];

fn sign(q: &Q) -> Result<usize> {
    let s = q.need("sign")?;
    let key = text::fold(&s).replace(' ', "");
    let found = SIGNS.iter().position(|x| [x.1, x.2, x.3].iter().any(|n| text::fold(n).replace(' ', "") == key) || s.contains(x.0));
    match found {
        Some(i) => Ok(i),
        None => {
            let near = closest(&s, SIGNS.iter().map(|x| x.1)).unwrap_or("fatha");
            q.err("sign", format!("No sign \"{s}\". Did you mean {near}? All: qn sign list"), format!("\"{s}\" diye bir işaret yok. {near} mi demek istedin? Hepsi: qn sign list"))
        }
    }
}
fn times(i: usize, c: char) -> usize {
    quran().ayahs[i].text.chars().filter(|x| *x == c).count()
}
pub fn sign_list(q: &Q) -> Result {
    let ids = q.scope()?;
    let n: Vec<usize> = SIGNS.iter().map(|s| ids.iter().map(|&i| times(i, s.0)).sum()).collect();
    let all = n.iter().sum();
    let mut v: Vec<usize> = (0..SIGNS.len()).collect();
    v.sort_by_key(|&i| std::cmp::Reverse(n[i]));
    Ok(json!({ "total": all, "rows": v.iter().map(|&i| json!({ "id": SIGNS[i].1, "name": if q.tr { SIGNS[i].3 } else { SIGNS[i].2 }, "times": n[i], "percent": percent(n[i], all), "sign": format!("ـ{}", SIGNS[i].0) })).collect::<Vec<_>>() }))
}
pub fn sign_info(q: &Q) -> Result {
    let s = &SIGNS[sign(q)?];
    let ids = q.scope()?;
    let n: Vec<usize> = ids.iter().map(|&i| times(i, s.0)).collect();
    let most = n.iter().max().copied().unwrap_or(0);
    let at = n.iter().position(|x| *x == most).unwrap_or(0);
    Ok(json!({ "sign": format!("ـ{}", s.0), "name": if q.tr { s.3 } else { s.2 }, "code": format!("U+{:04X}", s.0 as u32), "times": n.iter().sum::<usize>(), "ayahs": n.iter().filter(|x| **x > 0).count(), "most_in_one_ayah": most, "ref": quran().reference(ids[at]) }))
}
pub fn sign_find(q: &Q) -> Result {
    let s = &SIGNS[sign(q)?];
    let limit = q.limit(10)?;
    let (mut total, mut rows) = (0, vec![]);
    for i in q.scope()? {
        let at: Vec<usize> = quran().ayahs[i].text.chars().enumerate().filter(|x| x.1 == s.0).map(|x| x.0).collect();
        total += at.len();
        if !at.is_empty() && rows.len() < limit {
            // the letter below the sign belongs to the hit
            rows.push(json!({ "ref": quran().reference(i), "text": quran().ayahs[i].text, "hits": at.iter().map(|&p| [p.saturating_sub(1), p + 1]).collect::<Vec<_>>() }));
        }
    }
    Ok(json!({ "total": total, "ayahs": rows }))
}
pub fn sign_surahs(q: &Q) -> Result {
    let s = &SIGNS[sign(q)?];
    let rows: Vec<Value> = quran().surahs.iter().map(|x| {
        let ids = x.first..x.first + x.ayahs;
        let n: usize = ids.clone().map(|i| times(i, s.0)).sum();
        let words: usize = ids.map(|i| quran().ayahs[i].words.len()).sum();
        json!({ "surah": x.number, "name": q.surah_name(x.number), "times": n, "per_100_words": (n as f64 * 1000.0 / words as f64).round() / 10.0 })
    }).collect();
    Ok(json!({ "rows": rows }))
}

// ---- abjad: the number each letter stands for

pub fn value(c: char) -> usize {
    const V: [usize; 28] = [1, 2, 400, 500, 3, 8, 600, 4, 700, 200, 7, 60, 300, 90, 800, 9, 900, 70, 1000, 80, 100, 20, 30, 40, 50, 5, 6, 10];
    match c {
        'ة' => 5,
        'ء' => 1,
        c => ALPHABET.chars().position(|x| x == base(c)).map_or(0, |i| V[i]),
    }
}
fn abjad(s: &str) -> usize {
    s.chars().map(value).sum()
}
fn note(q: &Q) -> Value {
    json!(q.say("Eastern order, plain spelling: hamza and alif 1, ta marbuta 5.", "Doğu sıralaması, harekesiz yazım: hemze ve elif 1, yuvarlak te 5."))
}
pub fn abjad_of(q: &Q) -> Result {
    let s = q.need("text")?;
    if !text::is_arabic(&s) {
        return q.err("arabic", "Write it in Arabic letters. For an ayah: qn abjad ayah 1:1", "Arap harfleriyle yaz. Bir ayet için: qn abjad ayah 1:1");
    }
    let plain = text::strip(&s);
    let rows: Vec<Value> = plain.split_whitespace().map(|w| json!({ "value": abjad(w), "letters": w.chars().filter(|c| value(*c) > 0).map(|c| format!("{c}{}", value(c))).collect::<Vec<_>>().join(" "), "word": w })).collect();
    Ok(json!({ "total": abjad(&plain), "rows": rows, "note": note(q) }))
}
pub fn abjad_ayah(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let rows: Vec<Value> = ids.iter().map(|&i| json!({ "ref": quran().reference(i), "value": abjad(&quran().ayahs[i].clean) })).collect();
    Ok(json!({ "total": ids.iter().map(|&i| abjad(&quran().ayahs[i].clean)).sum::<usize>(), "rows": rows, "note": note(q) }))
}
pub fn abjad_surahs(q: &Q) -> Result {
    let rows: Vec<Value> = quran().surahs.iter().map(|s| json!({ "surah": s.number, "name": q.surah_name(s.number), "value_of_name": abjad(&text::strip(&s.arabic)), "value_of_text": (s.first..s.first + s.ayahs).map(|i| abjad(&quran().ayahs[i].clean)).sum::<usize>(), "arabic": s.arabic })).collect();
    Ok(json!({ "surahs": rows, "note": note(q) }))
}
pub fn abjad_find(q: &Q) -> Result {
    let n = q.within("n", None, 1, 1_000_000)?;
    let w = each(q)?;
    let v = tally(w.iter().map(|x| x.2.clean.as_str()).filter(|w| abjad(w) == n));
    Ok(json!({ "total": v.len(), "rows": v.iter().take(q.limit(30)?).map(|(w, t)| json!({ "times": t, "word": w })).collect::<Vec<_>>() }))
}
pub fn abjad_ayahs(q: &Q) -> Result {
    let n = q.within("n", None, 1, 1_000_000)?;
    let mut ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| abjad(&quran().ayahs[i].clean) == n).collect();
    let total = ids.len();
    ids.truncate(q.limit(10)?);
    let mut v = q.list(ids)?;
    v["total"] = json!(total);
    Ok(v)
}
pub fn abjad_table(q: &Q) -> Result {
    let mut v: Vec<(usize, char)> = ALPHABET.chars().map(|c| (value(c), c)).collect();
    v.sort_unstable();
    Ok(json!({ "rows": v.iter().map(|(n, c)| json!({ "value": n, "letter": c.to_string() })).collect::<Vec<_>>(), "note": note(q) }))
}

// ---- charts

fn chart(title: String, rows: Vec<(String, usize)>) -> Result {
    Ok(json!({ "title": title, "chart": rows.into_iter().map(|(l, n)| json!({ "label": l, "value": n })).collect::<Vec<_>>() }))
}
fn numbered(q: &Q, s: usize) -> String {
    format!("{s:>3} {}", q.surah_name(s))
}
/// How many words one block of a surah chart may leave out.
fn in_surahs(q: &Q, title: String, v: Vec<(usize, usize)>) -> Result {
    chart(title, v.into_iter().map(|(s, n)| (numbered(q, s), n)).collect())
}
pub fn chart_surahs(q: &Q) -> Result {
    in_surahs(q, q.say("Words in every surah", "Her surenin kelime sayısı"), quran().surahs.iter().map(|s| (s.number, quran().ayahs[s.first..s.first + s.ayahs].iter().map(|a| a.words.len()).sum())).collect())
}
pub fn chart_order(q: &Q) -> Result {
    let mut v: Vec<_> = quran().surahs.iter().collect();
    v.sort_by_key(|s| s.order);
    in_surahs(q, q.say("Ayahs, in the order of revelation", "İniş sırasına göre ayet sayısı"), v.iter().map(|s| (s.number, s.ayahs)).collect())
}
pub fn chart_juz(q: &Q) -> Result {
    chart(q.say("Ayahs in every juz", "Her cüzün ayet sayısı"), (1..=30).map(|j| (j.to_string(), quran().span("juz", j).1 - quran().span("juz", j).0 + 1)).collect())
}
pub fn chart_lengths(q: &Q) -> Result {
    let ids = q.scope()?;
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    ids.iter().for_each(|&i| *by.entry(quran().ayahs[i].words.len().min(60)).or_default() += 1);
    chart(q.say("Ayahs by number of words", "Kelime sayısına göre ayetler"), by.into_iter().map(|(n, c)| (if n == 60 { "60+".into() } else { n.to_string() }, c)).collect())
}
pub fn chart_letters(q: &Q) -> Result {
    let mut v: Vec<(char, usize)> = letter_counts(&q.scope()?).into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    chart(q.say("Letters", "Harfler"), v.into_iter().map(|(c, n)| (c.to_string(), n)).collect())
}
pub fn chart_signs(q: &Q) -> Result {
    let ids = q.scope()?;
    chart(q.say("Vowel and reading signs", "Hareke ve okuma işaretleri"), SIGNS.iter().map(|s| (if q.tr { s.3 } else { s.2 }.to_string(), ids.iter().map(|&i| times(i, s.0)).sum())).collect())
}
pub fn chart_tajweed(q: &Q) -> Result {
    let v = plan::tajweed_stats(q)?;
    chart(q.say("Tajweed rules", "Tecvid kuralları"), v["rows"].as_array().unwrap().iter().map(|r| (r["name"].as_str().unwrap().to_string(), r["times"].as_u64().unwrap() as usize)).collect())
}
pub fn chart_word(q: &Q) -> Result {
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    super::find::matching(q)?.iter().for_each(|x| *by.entry(quran().ayahs[x.0].surah).or_default() += 1);
    in_surahs(q, q.need("word")?, by.into_iter().collect())
}
pub fn chart_search(q: &Q) -> Result {
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    look(q, How::Start)?.found.iter().for_each(|f| *by.entry(quran().ayahs[f.ayah].surah).or_default() += f.spans.len());
    in_surahs(q, q.need("query")?, by.into_iter().collect())
}
pub fn chart_name(q: &Q) -> Result {
    let (t, v) = names::spread(q, &q.need("name")?)?;
    in_surahs(q, t, v)
}
pub fn chart_root(q: &Q) -> Result {
    let (t, v) = super::roots::spread(q)?;
    in_surahs(q, t, v)
}
pub fn chart_places(q: &Q) -> Result {
    let k = quran();
    chart(q.say("Words revealed in Mecca and Medina", "Mekke ve Medine'de inen kelimeler"), [true, false].iter().map(|&m| (super::read::place(q, m), (0..AYAHS).filter(|&i| k.surah_of(i).meccan == m).map(|i| k.ayahs[i].words.len()).sum())).collect())
}

// ---- tajweed

fn rule_counts(ids: impl IntoIterator<Item = usize>) -> [usize; 18] {
    let mut n = [0; 18];
    ids.into_iter().flat_map(|i| &tajweed().1[i]).for_each(|m| n[m.rule] += 1);
    n
}
pub fn tajweed_count(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let words: usize = ids.iter().map(|&i| quran().ayahs[i].words.len()).sum();
    let n = rule_counts(ids);
    let mut v: Vec<usize> = (0..18).filter(|&r| n[r] > 0).collect();
    v.sort_by_key(|&r| std::cmp::Reverse(n[r]));
    Ok(json!({ "total": n.iter().sum::<usize>(), "words": words, "rows": v.iter().map(|&r| json!({ "rule": plan::RULES[r].0, "name": plan::title(q, r), "times": n[r] })).collect::<Vec<_>>() }))
}
pub fn tajweed_compare(q: &Q) -> Result {
    let s = q.spans()?;
    if s.len() < 2 {
        return q.err("ref", "Give two passages with a comma: 36, 67", "Virgülle iki yer ver: 36, 67");
    }
    let n: Vec<[usize; 18]> = s.iter().map(|&(a, b)| rule_counts(a..=b)).collect();
    let rows: Vec<Value> = (0..18).filter(|&r| n.iter().any(|x| x[r] > 0)).map(|r| {
        let mut v = json!({ "name": plan::title(q, r) });
        s.iter().zip(&n).for_each(|(x, c)| v[refs::write(x.0, x.1)] = json!(c[r]));
        v
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn tajweed_densest(q: &Q) -> Result {
    let mut v: Vec<(usize, usize)> = q.scope()?.into_iter().map(|i| (tajweed().1[i].len(), i)).collect();
    v.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    let rows: Vec<Value> = v.iter().take(q.limit(10)?).map(|&(n, i)| json!({ "ref": quran().reference(i), "surah": q.surah_name(quran().ayahs[i].surah), "marks": n, "words": quran().ayahs[i].words.len(), "different_rules": tajweed().1[i].iter().map(|m| m.rule).collect::<HashSet<_>>().len() })).collect();
    Ok(json!({ "rows": rows }))
}
pub fn tajweed_surahs(q: &Q) -> Result {
    let r = plan::rule(q)?;
    let rows: Vec<Value> = quran().surahs.iter().map(|s| (s.number, rule_counts(s.first..s.first + s.ayahs)[r])).filter(|x| x.1 > 0).map(|(s, n)| json!({ "surah": s, "name": q.surah_name(s), "times": n })).collect();
    Ok(json!({ "rule": plan::title(q, r), "count": rows.len(), "rows": rows }))
}
pub fn tajweed_juz(q: &Q) -> Result {
    let r = plan::rule(q)?;
    let rows: Vec<Value> = (1..=30).map(|j| {
        let (a, b) = quran().span("juz", j);
        json!({ "juz": j, "times": rule_counts(a..=b)[r] })
    }).collect();
    Ok(json!({ "rule": plan::title(q, r), "rows": rows }))
}
pub fn tajweed_words(q: &Q) -> Result {
    let r = plan::rule(q)?;
    let w: Vec<String> = q.scope()?.into_iter().flat_map(|i| {
        let a = &quran().ayahs[i];
        tajweed().1[i].iter().filter(|m| m.rule == r).map(|m| {
            let x = a.words.iter().position(|w| m.start < w.end).unwrap_or(0);
            // a rule between two words belongs to both
            let y = a.words.iter().position(|w| m.end <= w.end).unwrap_or(x);
            text::cut(a.text, a.words[x].start, a.words[y].end)
        }).collect::<Vec<_>>()
    }).collect();
    let v = tally(w.iter().map(String::as_str));
    Ok(json!({ "rule": plan::title(q, r), "total": v.len(), "rows": v.iter().take(q.limit(20)?).map(|(w, n)| json!({ "times": n, "words": w })).collect::<Vec<_>>() }))
}
pub fn tajweed_at(q: &Q) -> Result {
    let s = q.need("at")?;
    let bad = || q.err("ref", "Write surah:ayah:word, for example 2:255:3.", "Sure:ayet:kelime yaz, örneğin 2:255:3.");
    let Some((r, n)) = s.rsplit_once(':').filter(|(r, _)| r.contains([':', ' '])) else { return bad() };
    let i = q.parse(r)?[0].0;
    let a = &quran().ayahs[i];
    let Some(w) = n.trim().parse::<usize>().ok().and_then(|n| a.words.get(n.checked_sub(1)?)) else { return bad() };
    let rows: Vec<Value> = tajweed().1[i].iter().filter(|m| m.start < w.end && m.end > w.start).map(|m| json!({ "rule": plan::RULES[m.rule].0, "name": plan::title(q, m.rule), "about": if q.tr { plan::RULES[m.rule].4 } else { plan::RULES[m.rule].3 }, "letters": text::cut(a.text, m.start, m.end) })).collect();
    Ok(json!({ "at": s, "word": text::cut(a.text, w.start, w.end), "count": rows.len(), "rows": rows }))
}
pub fn tajweed_without(q: &Q) -> Result {
    let r = plan::rule(q)?;
    let mut ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| !tajweed().1[i].iter().any(|m| m.rule == r)).collect();
    let total = ids.len();
    ids.sort_by_key(|&i| std::cmp::Reverse(quran().ayahs[i].words.len()));
    ids.truncate(q.limit(10)?);
    let mut v = q.list(ids)?;
    v["total"] = json!(total);
    Ok(v)
}

// ---- statistics

pub fn stats_unit(q: &Q) -> Result {
    plan::stats_unit(q, q.cmd.name)
}
pub fn stats_words(q: &Q) -> Result {
    let w = each(q)?;
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    w.iter().for_each(|x| *by.entry(letters(&x.2.clean)).or_default() += 1);
    Ok(json!({ "words": w.len(), "rows": by.iter().map(|(l, n)| json!({ "letters": l, "words": n, "percent": percent(*n, w.len()) })).collect::<Vec<_>>() }))
}
pub fn stats_records(q: &Q) -> Result {
    let k = quran();
    let (mut rows, mut add) = (vec![], vec![]);
    let words = |i: usize| k.ayahs[i].words.len();
    let size = |s: &crate::data::Surah| (s.first..s.first + s.ayahs).map(words).sum::<usize>();
    let longest = (0..AYAHS).max_by_key(|&i| words(i)).unwrap();
    let marks = (0..AYAHS).max_by_key(|&i| tajweed().1[i].len()).unwrap();
    let big = k.surahs.iter().max_by_key(|s| size(s)).unwrap();
    let small = k.surahs.iter().min_by_key(|s| size(s)).unwrap();
    let all = tally(k.ayahs.iter().flat_map(|a| a.words.iter().map(|w| w.clean.as_str())));
    let long = all.iter().filter(|w| !w.0.contains(' ')).max_by_key(|w| letters(w.0)).unwrap();
    add.push((q.say("longest ayah", "en uzun ayet"), k.reference(longest), words(longest)));
    add.push((q.say("most tajweed marks", "en çok tecvid işareti"), k.reference(marks), tajweed().1[marks].len()));
    add.push((q.say("longest surah", "en uzun sure"), q.surah_name(big.number).into(), size(big)));
    add.push((q.say("shortest surah", "en kısa sure"), q.surah_name(small.number).into(), size(small)));
    add.push((q.say("most frequent word", "en sık kelime"), all[0].0.into(), all[0].1));
    add.push((q.say("longest word", "en uzun kelime"), long.0.into(), letters(long.0)));
    add.push((q.say("words that occur once", "bir kez geçen kelime"), String::new(), all.iter().filter(|w| w.1 == 1).count()));
    rows.extend(add.into_iter().map(|(w, r, n)| json!({ "what": w, "count": n, "where": r })));
    Ok(json!({ "rows": rows }))
}
/// How many words are met for the first time in every juz.
pub fn stats_growth(q: &Q) -> Result {
    let mut seen: HashSet<&str> = HashSet::new();
    let rows: Vec<Value> = (1..=30).map(|j| {
        let (a, b) = quran().span("juz", j);
        let before = seen.len();
        quran().ayahs[a..=b].iter().for_each(|a| a.words.iter().for_each(|w| {
            seen.insert(&w.clean);
        }));
        json!({ "juz": j, "new_words": seen.len() - before, "known_words": seen.len() })
    }).collect();
    let _ = q;
    Ok(json!({ "rows": rows }))
}
/// How far the most frequent words carry a reader.
pub fn stats_coverage(q: &Q) -> Result {
    let w = each(q)?;
    let v = tally(w.iter().map(|x| x.2.clean.as_str()));
    let mut at: HashMap<usize, usize> = HashMap::new();
    let mut sum = 0;
    v.iter().enumerate().for_each(|(i, x)| {
        sum += x.1;
        at.insert(i + 1, sum);
    });
    let rows: Vec<Value> = [10, 50, 100, 250, 500, 1000, 2000, 5000, 10000].iter().filter_map(|n| at.get(n).map(|s| json!({ "first_words": n, "share_percent": percent(*s, w.len()) }))).collect();
    Ok(json!({ "words": w.len(), "different_words": v.len(), "rows": rows, "note": q.say("Knowing the most frequent words, this much of the text is familiar.", "En sık kelimeleri bilen, metnin bu kadarını tanır.") }))
}
