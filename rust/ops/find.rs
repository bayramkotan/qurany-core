//! Searching, words and letters.
use super::read::letters;
use crate::data::{quran, AYAHS};
use crate::engine::{Result, Q};
use crate::text::{self, Token};
use serde_json::{json, Value};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq)]
pub(super) enum How {
    /// Each term starts a word; in Arabic it may stand anywhere in the word, as و، ال، ب attach in front.
    Start,
    Whole,
    End,
    Inside,
    /// All terms one after the other.
    Phrase,
    Any,
    Near(usize),
}

fn fits(word: &str, term: &str, how: How, arabic: bool) -> bool {
    match how {
        How::Whole | How::Phrase => word == term,
        How::End => word.ends_with(term),
        How::Inside => word.contains(term),
        _ if arabic => word.contains(term),
        _ => word.starts_with(term),
    }
}

/// Which words of an ayah answer the question; empty when it does not match.
pub(super) fn hits(words: &[&str], terms: &[String], how: How, arabic: bool) -> Vec<usize> {
    if how == How::Phrase {
        return words.windows(terms.len()).enumerate().filter(|(_, w)| w.iter().zip(terms).all(|(a, b)| a == b)).flat_map(|(i, w)| i..i + w.len()).collect();
    }
    let of: Vec<Vec<usize>> = terms.iter().map(|t| (0..words.len()).filter(|&i| fits(words[i], t, how, arabic)).collect()).collect();
    if how != How::Any && of.iter().any(|v| v.is_empty()) {
        return vec![];
    }
    let mut out: Vec<usize> = match how {
        How::Near(n) => {
            let mut keep = vec![];
            for &a in &of[0] {
                let mates: Vec<usize> = of[1..].iter().filter_map(|v| v.iter().copied().filter(|&b| b != a && a.abs_diff(b) <= n).min_by_key(|&b| a.abs_diff(b))).collect();
                if mates.len() == of.len() - 1 {
                    keep.push(a);
                    keep.extend(mates);
                }
            }
            keep
        }
        _ => of.concat(),
    };
    out.sort_unstable();
    out.dedup();
    out
}

pub(super) struct Found {
    pub ayah: usize,
    /// Position in the list of translations; `None` is the Arabic text.
    pub meal: Option<usize>,
    pub spans: Vec<(usize, usize)>,
}

pub(super) struct Answer {
    pub found: Vec<Found>,
    pub meals: Vec<(crate::data::MealInfo, std::sync::Arc<crate::data::Meal>)>,
    pub terms: Vec<String>,
    pub arabic: bool,
}

/// Arabic words of an ayah folded, with the mushaf word each belongs to.
pub(super) fn arabic_words(i: usize) -> (Vec<&'static str>, Vec<usize>) {
    quran().ayahs[i].words.iter().enumerate().flat_map(|(n, w)| w.folded.iter().map(move |f| (f.as_str(), n))).unzip()
}

pub(super) fn look(q: &Q, how: How) -> Result<Answer> {
    look_for(q, &q.need("query")?, how)
}
pub(super) fn look_for(q: &Q, query: &str, how: How) -> Result<Answer> {
    let terms: Vec<String> = text::tokens(query).into_iter().map(|t| t.word).collect();
    if terms.is_empty() {
        return q.err("missing", "Nothing to search for: write at least one letter.", "Aranacak bir şey yok: en az bir harf yaz.");
    }
    // Arabic script without --meal means the Qur'an itself, not an Urdu or Persian translation
    let arabic = text::is_arabic(query) && q.get("meal").is_none();
    let meals = if arabic { vec![] } else { q.meals()? };
    if !arabic && meals.is_empty() {
        return q.err("meal", "Choose a translation to search in.", "İçinde aranacak bir meal seç.");
    }
    look_in(q, terms, how, meals, arabic)
}
type Meals = Vec<(crate::data::MealInfo, std::sync::Arc<crate::data::Meal>)>;
fn look_in(q: &Q, terms: Vec<String>, how: How, meals: Meals, arabic: bool) -> Result<Answer> {
    let mut found = vec![];
    for i in q.scope()? {
        let a = &quran().ayahs[i];
        if arabic {
            let (words, home) = arabic_words(i);
            let at = hits(&words, &terms, how, true);
            if !at.is_empty() {
                let mut home: Vec<usize> = at.iter().map(|&w| home[w]).collect();
                home.dedup();
                found.push(Found { ayah: i, meal: None, spans: home.iter().map(|&w| (a.words[w].start, a.words[w].end)).collect() });
            }
        }
        for (n, (_, m)) in meals.iter().enumerate() {
            let t: &[Token] = m.tokens(i);
            let at = hits(&t.iter().map(|t| t.word.as_str()).collect::<Vec<_>>(), &terms, how, text::is_arabic(&terms[0]));
            if !at.is_empty() {
                found.push(Found { ayah: i, meal: Some(n), spans: at.iter().map(|&w| (t[w].start, t[w].end)).collect() });
            }
        }
    }
    Ok(Answer { found, meals, terms, arabic })
}

pub(super) fn answer(q: &Q, a: Answer) -> Result {
    let total: HashSet<usize> = a.found.iter().map(|f| f.ayah).collect();
    let count: usize = a.found.iter().map(|f| f.spans.len()).sum();
    let limit = q.limit(20)?;
    let shown = if a.arabic { q.meals()? } else { vec![] };
    let mut rows: Vec<Value> = vec![];
    for f in &a.found {
        if rows.last().is_none_or(|r| r["ref"] != json!(quran().reference(f.ayah))) {
            if rows.len() == limit {
                break;
            }
            let mut v = q.ayah(f.ayah, &shown);
            if !a.arabic {
                v["meals"] = json!([]);
            }
            rows.push(v);
        }
        let row = rows.last_mut().unwrap();
        match f.meal {
            None => row["hits"] = json!(f.spans),
            Some(n) => {
                let (m, t) = &a.meals[n];
                row["meals"].as_array_mut().unwrap().push(json!({ "id": m.id, "name": m.name, "text": t.text[f.ayah], "hits": f.spans }));
            }
        }
    }
    let place = if a.arabic { q.say("Arabic text", "Arapça metin") } else { a.meals.iter().map(|(m, _)| m.id.as_str()).collect::<Vec<_>>().join(", ") };
    Ok(json!({ "query": q.get("query"), "searched": place, "total": total.len(), "hits": count, "shown": rows.len(), "ayahs": rows }))
}

/// Nothing here: which of the other translations inside have it, and does the list of names?
/// Without `--meal` the first of them is shown, and the answer says so.
fn elsewhere(q: &Q, a: Answer, how: How) -> Result {
    // a program without a host has no other translations at hand
    if !a.found.is_empty() || a.arabic || (cfg!(not(feature = "meals")) && q.host.borrow().os.is_empty()) {
        return answer(q, a);
    }
    let here: Vec<String> = a.meals.iter().map(|m| m.0.id.clone()).collect();
    let mut others: Vec<(Answer, usize)> = vec![];
    for m in crate::data::meals().into_iter().filter(|m| crate::data::is_inside(&m.id) && !here.contains(&m.id)) {
        let text = q.open(&m.id)?;
        let b = look_in(q, a.terms.clone(), how, vec![(m, text)], false)?;
        let n = b.found.len();
        if n > 0 {
            others.push((b, n));
        }
    }
    let mut lines = vec![];
    if !others.is_empty() {
        let list = others.iter().take(6).map(|(b, n)| format!("{} {n}", b.meals[0].0.id)).collect::<Vec<_>>().join(", ");
        let (none, first) = (here.join(", "), others[0].0.meals[0].0.id.clone());
        lines.push(q.say(&format!("Not in {none}. Ayahs in other translations: {list}."), &format!("{none} mealinde yok. Başka meallerdeki ayet sayısı: {list}.")));
        lines.push(if q.get("meal").is_some() {
            q.say(&format!("To see them: --meal {first}"), &format!("Görmek için: --meal {first}"))
        } else {
            q.say(&format!("Shown from {first}. To always search there: qn config set meal {first}"), &format!("{first} mealinden gösteriliyor. Hep orada aramak için: qn config set meal {first}"))
        });
    }
    let query = q.get("query").unwrap_or_default();
    if let Some((name, n)) = super::names::known(q, &query) {
        lines.push(q.say(&format!("The Arabic text names {name} in {n} ayahs: qn name {query}"), &format!("Arapça metinde {name} adı {n} ayette geçiyor: qn name {query}")));
    }
    let swap = q.get("meal").is_none() && !others.is_empty();
    let counts: Vec<Value> = others.iter().map(|(b, n)| json!({ "id": b.meals[0].0.id, "ayahs": n })).collect();
    let mut v = answer(q, if swap { others.swap_remove(0).0 } else { a })?;
    if !lines.is_empty() {
        v["note"] = json!(lines.join("\n"));
    }
    if !counts.is_empty() {
        v["elsewhere"] = json!({ "missing_in": here, "found_in": counts });
    }
    Ok(v)
}

pub fn search_text(q: &Q) -> Result {
    let a = look(q, How::Start)?;
    if !a.found.is_empty() {
        return answer(q, a);
    }
    // nothing begins this way: look inside the words, and say so
    let inside = look(q, How::Inside)?;
    if inside.found.is_empty() {
        return elsewhere(q, a, How::Start);
    }
    let mut v = answer(q, inside)?;
    v["note"] = json!(q.say("No word begins this way; these contain it.", "Böyle başlayan kelime yok; içinde geçenler gösteriliyor."));
    Ok(v)
}
pub fn search_word(q: &Q) -> Result {
    elsewhere(q, look(q, How::Whole)?, How::Whole)
}
pub fn search_exact(q: &Q) -> Result {
    elsewhere(q, look(q, How::Phrase)?, How::Phrase)
}
pub fn search_suffix(q: &Q) -> Result {
    answer(q, look(q, How::End)?)
}
pub fn search_contains(q: &Q) -> Result {
    answer(q, look(q, How::Inside)?)
}
pub fn search_any(q: &Q) -> Result {
    elsewhere(q, look(q, How::Any)?, How::Any)
}
pub fn search_near(q: &Q) -> Result {
    answer(q, look(q, How::Near(q.within("within", Some(5), 1, 100)?))?)
}

pub fn search_count(q: &Q) -> Result {
    let a = look(q, How::Start)?;
    let mut rows: Vec<Value> = vec![];
    let sources = if a.arabic { vec![None] } else { (0..a.meals.len()).map(Some).collect() };
    for s in sources {
        let f: Vec<&Found> = a.found.iter().filter(|f| f.meal == s).collect();
        let name = s.map_or_else(|| q.say("Arabic text", "Arapça metin"), |n| a.meals[n].0.id.clone());
        rows.push(json!({ "searched": name, "ayahs": f.len(), "hits": f.iter().map(|f| f.spans.len()).sum::<usize>() }));
    }
    Ok(json!({ "query": q.get("query"), "rows": rows }))
}

pub fn search_surahs(q: &Q) -> Result {
    let a = look(q, How::Start)?;
    let mut by: BTreeMap<usize, (HashSet<usize>, usize)> = BTreeMap::new();
    for f in &a.found {
        let e = by.entry(quran().ayahs[f.ayah].surah).or_default();
        e.0.insert(f.ayah);
        e.1 += f.spans.len();
    }
    let rows: Vec<Value> = by.iter().map(|(&s, (ids, n))| json!({ "surah": s, "name": q.surah_name(s), "ayahs": ids.len(), "hits": n })).collect();
    Ok(json!({ "query": q.get("query"), "count": rows.len(), "rows": rows }))
}

pub fn search_forms(q: &Q) -> Result {
    let a = look(q, How::Start)?;
    let mut by: HashMap<String, usize> = HashMap::new();
    for f in &a.found {
        for &(s, e) in &f.spans {
            let src = f.meal.map_or(quran().ayahs[f.ayah].text, |n| a.meals[n].1.text[f.ayah].as_str());
            *by.entry(text::strip(&text::cut(src, s, e)).to_lowercase()).or_default() += 1;
        }
    }
    let mut rows: Vec<_> = by.into_iter().collect();
    rows.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let total = rows.len();
    Ok(json!({ "query": q.get("query"), "total": total, "rows": rows.iter().take(q.limit(30)?).map(|(w, n)| json!({ "form": w, "times": n })).collect::<Vec<_>>() }))
}

pub fn search_notes(q: &Q) -> Result {
    let terms: Vec<String> = text::tokens(&q.need("query")?).into_iter().map(|t| t.word).collect();
    let mut rows = vec![];
    let scope = q.scope()?;
    for (m, t) in q.meals()? {
        for &i in &scope {
            if let Some(n) = t.notes.get(&i) {
                let words = text::tokens(n);
                if !terms.is_empty() && !hits(&words.iter().map(|t| t.word.as_str()).collect::<Vec<_>>(), &terms, How::Start, false).is_empty() {
                    rows.push(json!({ "ref": quran().reference(i), "meal": m.id, "note": n }));
                }
            }
        }
    }
    let total = rows.len();
    rows.truncate(q.limit(10)?);
    Ok(json!({ "total": total, "notes": rows }))
}

// ---- words of the Arabic text

/// Every mushaf word in scope: ayah, position, word.
pub(super) fn each(q: &Q) -> Result<Vec<(usize, usize, &'static crate::data::Word)>> {
    Ok(q.scope()?.into_iter().flat_map(|i| quran().ayahs[i].words.iter().enumerate().map(move |(n, w)| (i, n, w))).collect())
}

/// Words equal to the asked one. More than one word is looked up as written together.
pub(super) fn matching(q: &Q) -> Result<Vec<(usize, usize, &'static crate::data::Word)>> {
    let word = q.need("word")?;
    if !text::is_arabic(&word) {
        return q.err("arabic", "Write the word in Arabic letters, for example: qn word صلاة. To search a translation use qn search.", "Kelimeyi Arap harfleriyle yaz, örneğin: qn word صلاة. Mealde aramak için qn search kullan.");
    }
    let f = text::fold(&word);
    let asked = vowels(&word);
    // vowels count when they are written: الجَنّة is the garden, الجِنّة the jinn
    let sounds = |i: usize, w: &crate::data::Word| {
        let theirs = vowels(&text::cut(quran().ayahs[i].text, w.start, w.end));
        asked.iter().all(|a| a.1.is_none()) || theirs.len() < asked.len() || theirs.windows(asked.len()).any(|t| t.iter().zip(&asked).all(|(t, a)| t.0 == a.0 && (a.1.is_none() || a.1 == t.1)))
    };
    Ok(each(q)?.into_iter().filter(|(i, _, w)| (w.folded.contains(&f) || w.folded.join(" ") == f) && sounds(*i, w)).collect())
}
/// Consonants, each with the short vowel above or below it.
fn vowels(s: &str) -> Vec<(char, Option<char>)> {
    let mut out: Vec<(char, Option<char>)> = vec![];
    for c in s.chars() {
        match c {
            '\u{64e}' | '\u{650}' | '\u{64f}' | '\u{652}' => {
                if let Some(l) = out.last_mut().filter(|l| l.1.is_none()) {
                    l.1 = Some(c);
                }
            }
            '\u{64b}' | '\u{64c}' | '\u{64d}' | '\u{670}' | '\u{651}' | '\u{653}' => {}
            c => text::skeleton(&text::fold(&c.to_string())).chars().for_each(|c| out.push((c, None))),
        }
    }
    out
}

pub(super) fn spot(i: usize, n: usize) -> String {
    format!("{}:{}", quran().reference(i), n + 1)
}

pub fn word_info(q: &Q) -> Result {
    let m = matching(q)?;
    let ayahs: HashSet<usize> = m.iter().map(|x| x.0).collect();
    let surahs: HashSet<usize> = ayahs.iter().map(|&i| quran().ayahs[i].surah).collect();
    let f = text::fold(&q.need("word")?);
    let containing = each(q)?.iter().filter(|(_, _, w)| w.folded.iter().any(|x| x.contains(&f))).count();
    Ok(json!({
        "word": q.need("word")?, "times": m.len(), "ayahs": ayahs.len(), "surahs": surahs.len(), "words_containing_it": containing,
        "first": m.first().map(|x| spot(x.0, x.1)), "last": m.last().map(|x| spot(x.0, x.1)),
    }))
}
pub fn word_where(q: &Q) -> Result {
    let m = matching(q)?;
    let mut rows: Vec<Value> = m.iter().map(|&(i, n, w)| json!({ "at": spot(i, n), "surah": q.surah_name(quran().ayahs[i].surah), "word": text::cut(quran().ayahs[i].text, w.start, w.end) })).collect();
    rows.truncate(q.limit(50)?);
    Ok(json!({ "total": m.len(), "rows": rows }))
}
pub(super) fn tally<'a>(words: impl Iterator<Item = &'a str>) -> Vec<(&'a str, usize)> {
    let mut by: HashMap<&str, usize> = HashMap::new();
    words.for_each(|w| *by.entry(w).or_default() += 1);
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
    v
}
fn table(q: &Q, v: Vec<(&str, usize)>, limit: usize) -> Result {
    Ok(json!({ "total": v.len(), "rows": v.iter().take(q.limit(limit)?).map(|(w, n)| json!({ "word": w, "times": n })).collect::<Vec<_>>() }))
}
pub fn word_top(q: &Q) -> Result {
    let min = q.within("min", Some(1), 1, 30)?;
    let w = each(q)?;
    table(q, tally(w.iter().map(|x| x.2.clean.as_str()).filter(|w| letters(w) >= min)), 30)
}
pub fn word_once(q: &Q) -> Result {
    let w = each(q)?;
    let once: HashSet<&str> = tally(w.iter().map(|x| x.2.clean.as_str())).into_iter().filter(|x| x.1 == 1).map(|x| x.0).collect();
    let rows: Vec<Value> = w.iter().filter(|x| once.contains(x.2.clean.as_str())).take(q.limit(30)?).map(|x| json!({ "at": spot(x.0, x.1), "word": x.2.clean })).collect();
    Ok(json!({ "total": once.len(), "rows": rows }))
}
pub fn word_longest(q: &Q) -> Result {
    let w = each(q)?;
    let mut v = tally(w.iter().map(|x| x.2.clean.as_str()).filter(|w| !w.contains(' ')));
    v.sort_by(|a, b| letters(b.0).cmp(&letters(a.0)).then(a.0.cmp(b.0)));
    Ok(json!({ "rows": v.iter().take(q.limit(20)?).map(|(w, n)| json!({ "word": w, "letters": letters(w), "times": n })).collect::<Vec<_>>() }))
}
pub fn word_at(q: &Q) -> Result {
    let s = q.need("at")?;
    let bad = || q.err("ref", "Write surah:ayah:word, for example 2:255:3.", "Sure:ayet:kelime yaz, örneğin 2:255:3.");
    let Some((r, n)) = s.rsplit_once(':').filter(|(r, _)| r.contains(':') || r.contains(' ')) else { return bad() };
    let Ok(n) = n.trim().parse::<usize>() else { return bad() };
    let i = q.parse(r)?[0].0;
    let a = &quran().ayahs[i];
    let Some(w) = n.checked_sub(1).and_then(|n| a.words.get(n)) else {
        return q.err("range", format!("{} has {} words.", quran().reference(i), a.words.len()), format!("{} ayetinde {} kelime var.", quran().reference(i), a.words.len()));
    };
    let times = quran().ayahs.iter().flat_map(|a| &a.words).filter(|x| x.clean == w.clean).count();
    Ok(json!({ "at": spot(i, n - 1), "word": text::cut(a.text, w.start, w.end), "plain": w.clean, "letters": letters(&w.clean), "times": times }))
}
/// The word in the middle, a few words on each side.
pub fn word_context(q: &Q) -> Result {
    let around = q.within("around", Some(4), 1, 20)?;
    let m = matching(q)?;
    let rows: Vec<Value> = m.iter().take(q.limit(20)?).map(|&(i, n, _)| {
        let a = &quran().ayahs[i];
        let (from, to) = (n.saturating_sub(around), (n + around).min(a.words.len() - 1));
        let base = a.words[from].start;
        json!({ "ref": spot(i, n), "text": text::cut(a.text, base, a.words[to].end), "hits": [[a.words[n].start - base, a.words[n].end - base]] })
    }).collect();
    Ok(json!({ "total": m.len(), "ayahs": rows }))
}
pub fn word_neighbors(q: &Q) -> Result {
    let m = matching(q)?;
    let side = |d: isize| tally(m.iter().filter_map(|&(i, n, _)| quran().ayahs[i].words.get(n.checked_add_signed(d)?).map(|w| w.clean.as_str())));
    let (a, b) = (side(-1), side(1));
    let rows: Vec<Value> = (0..q.limit(10)?.min(a.len().max(b.len()))).map(|i| {
        let c = |v: &[(&str, usize)]| v.get(i).map_or(String::new(), |(w, n)| format!("{w} ({n})"));
        json!({ "before": c(&a), "after": c(&b) })
    }).collect();
    Ok(json!({ "word": q.need("word")?, "times": m.len(), "rows": rows }))
}
pub fn word_surahs(q: &Q) -> Result {
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    matching(q)?.iter().for_each(|x| *by.entry(quran().ayahs[x.0].surah).or_default() += 1);
    Ok(json!({ "count": by.len(), "rows": by.iter().map(|(&s, n)| json!({ "surah": s, "name": q.surah_name(s), "times": n })).collect::<Vec<_>>() }))
}
/// Words that occur in both passages.
pub fn word_shared(q: &Q) -> Result {
    let s = q.spans()?;
    if s.len() < 2 {
        return q.err("ref", "Give two passages with a comma: 112, 114", "Virgülle iki yer ver: 112, 114");
    }
    let set = |(a, b): (usize, usize)| -> HashSet<&'static str> { quran().ayahs[a..=b].iter().flat_map(|a| a.words.iter().map(|w| w.clean.as_str())).collect() };
    let shared = s[1..].iter().fold(set(s[0]), |acc, &x| acc.intersection(&set(x)).copied().collect());
    let all = tally(quran().ayahs.iter().flat_map(|a| a.words.iter().map(|w| w.clean.as_str())));
    let v: Vec<(&str, usize)> = all.into_iter().filter(|(w, _)| shared.contains(w)).collect();
    table(q, v, 50)
}

// ---- letters

pub(super) const ALPHABET: &str = "ابتثجحخدذرزسشصضطظعغفقكلمنهوي";

/// ء stays itself; carriers count as the letter that is written: أ إ آ ا, ؤ و, ئ ى ي, ة ت.
pub(super) fn base(c: char) -> char {
    match c {
        'أ' | 'إ' | 'آ' | 'ٱ' => 'ا',
        'ؤ' => 'و',
        'ئ' | 'ى' => 'ي',
        'ة' => 'ت',
        c => c,
    }
}
pub(super) fn letter_counts(ids: &[usize]) -> HashMap<char, usize> {
    let mut by = HashMap::new();
    for &i in ids {
        quran().ayahs[i].clean.chars().filter(|c| *c != ' ').for_each(|c| *by.entry(base(c)).or_default() += 1);
    }
    by
}
pub(super) fn letter(q: &Q) -> Result<char> {
    let s = text::strip(&q.need("letter")?);
    let mut c = s.chars().map(base).filter(|c| ALPHABET.contains(*c) || *c == 'ء');
    match (c.next(), c.next()) {
        (Some(c), None) => Ok(c),
        _ => q.err("letter", "Write one Arabic letter, for example: qn letter ق", "Tek bir Arap harfi yaz, örneğin: qn letter ق"),
    }
}
pub fn letter_info(q: &Q) -> Result {
    let c = letter(q)?;
    let ids = q.scope()?;
    let by = letter_counts(&ids);
    let (n, all) = (by.get(&c).copied().unwrap_or(0), by.values().sum::<usize>());
    let ayahs = ids.iter().filter(|&&i| quran().ayahs[i].clean.chars().any(|x| base(x) == c)).count();
    Ok(json!({ "letter": c.to_string(), "times": n, "percent": percent(n, all), "rank": 1 + by.values().filter(|&&x| x > n).count(), "ayahs": ayahs }))
}
pub fn percent(n: usize, all: usize) -> f64 {
    (n as f64 * 10000.0 / all.max(1) as f64).round() / 100.0
}
pub fn letter_list(q: &Q) -> Result {
    let by = letter_counts(&q.scope()?);
    let all: usize = by.values().sum();
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    Ok(json!({ "total": all, "rows": v.iter().map(|(c, n)| json!({ "letter": c.to_string(), "times": n, "percent": percent(*n, all) })).collect::<Vec<_>>() }))
}
pub fn letter_surahs(q: &Q) -> Result {
    let c = letter(q)?;
    let rows: Vec<Value> = quran().surahs.iter().map(|s| {
        let by = letter_counts(&(s.first..s.first + s.ayahs).collect::<Vec<_>>());
        let n = by.get(&c).copied().unwrap_or(0);
        json!({ "surah": s.number, "name": q.surah_name(s.number), "times": n, "percent": percent(n, by.values().sum()) })
    }).collect();
    Ok(json!({ "letter": c.to_string(), "rows": rows }))
}
pub fn letter_missing(q: &Q) -> Result {
    let by = letter_counts(&q.ayahs()?);
    let gone: Vec<String> = ALPHABET.chars().filter(|c| !by.contains_key(c)).map(String::from).collect();
    Ok(json!({ "count": gone.len(), "letters": gone.join(" ") }))
}
/// Ayahs that hold all 28 letters.
pub fn letter_all(q: &Q) -> Result {
    let ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| {
        let by = letter_counts(&[i]);
        ALPHABET.chars().all(|c| by.contains_key(&c))
    }).collect();
    q.list(ids)
}

// ---- recognising a quotation

struct Stream {
    text: String,
    /// Byte where each word begins, with its ayah.
    starts: Vec<(usize, usize)>,
}

/// The whole text without spaces, written as `form` says.
fn stream(form: impl Fn(&crate::data::Word, &str) -> String) -> Stream {
    let mut s = Stream { text: String::new(), starts: vec![] };
    for (i, a) in quran().ayahs.iter().enumerate() {
        let mut chars = a.text.chars();
        for w in &a.words {
            s.starts.push((s.text.len(), i));
            let u: String = chars.by_ref().take(w.end - w.start).collect();
            chars.next();
            s.text += &form(w, &u);
        }
    }
    s
}

impl Stream {
    /// Ayah spans where `needle` begins and ends at a word boundary.
    fn find(&self, needle: &str) -> Vec<(usize, usize)> {
        let mut out = vec![];
        if needle.is_empty() {
            return out;
        }
        for (at, _) in self.text.match_indices(needle) {
            let end = at + needle.len();
            let a = self.starts.binary_search_by_key(&at, |s| s.0);
            let b = self.starts.partition_point(|s| s.0 < end);
            if let (Ok(a), true) = (a, b == self.starts.len() || self.starts[b].0 == end) {
                out.push((self.starts[a].1, self.starts[b - 1].1));
            }
        }
        out.dedup();
        out
    }
}

/// Finds where an Arabic quotation comes from, whichever spelling it uses.
pub fn text_find(q: &Q) -> Result {
    let quote = q.need("quote")?;
    if !text::is_arabic(&quote) {
        return q.err("arabic", "Paste the quotation in Arabic. To search a translation use qn search.", "Alıntıyı Arapça yapıştır. Mealde aramak için qn search kullan.");
    }
    let found = locate(&quote);
    if !found.is_empty() {
        let rows: Vec<Value> = found.iter().take(q.limit(20)?).map(|&(a, b)| {
            json!({ "ref": crate::refs::write(a, b), "surah": q.surah_name(quran().ayahs[a].surah), "text": quran().ayahs[a..=b].iter().map(|a| a.text).collect::<Vec<_>>().join(" ۝ ") })
        }).collect();
        return Ok(json!({ "found": true, "total": found.len(), "ayahs": rows }));
    }
    let near = closest_ayahs(&quote);
    let rows: Vec<Value> = near.iter().take(5).map(|&(p, i)| json!({ "ref": quran().reference(i), "likeness": p, "text": quran().ayahs[i].text })).collect();
    Ok(json!({ "found": false, "note": q.say("This is not written in the Qur'an word for word. Closest ayahs:", "Bu ifade Kur'an'da kelimesi kelimesine geçmiyor. En yakın ayetler:"), "ayahs": rows }))
}

/// Every place where the quotation stands word for word.
pub(super) fn locate(quote: &str) -> Vec<(usize, usize)> {
    let folded = text::fold(quote).replace(' ', "");
    // everyday spelling, mushaf spelling, consonants only
    static STREAMS: OnceLock<[Stream; 3]> = OnceLock::new();
    let streams = STREAMS.get_or_init(|| [stream(|w, _| w.folded.concat()), stream(|_, u| text::fold(u)), stream(|w, _| text::skeleton(&w.folded.concat()))]);
    let bones = text::skeleton(&folded);
    let found = streams.iter().zip([&folded, &folded, &bones]).map(|(s, needle)| s.find(needle)).find(|f| !f.is_empty());
    found.unwrap_or_default()
}

/// The ayahs that share most of its words, with the likeness in percent.
pub(super) fn closest_ayahs(quote: &str) -> Vec<(usize, usize)> {
    let mine: HashSet<String> = text::tokens(quote).into_iter().map(|t| text::skeleton(&t.word)).filter(|w| !w.is_empty()).collect();
    let mut near: Vec<(usize, usize)> = (0..AYAHS).map(|i| {
        let theirs: HashSet<String> = quran().ayahs[i].words.iter().flat_map(|w| w.folded.iter().map(|f| text::skeleton(f))).collect();
        (percent(mine.intersection(&theirs).count(), mine.union(&theirs).count()).round() as usize, i)
    }).filter(|x| x.0 >= 30).collect();
    near.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    near
}

/// Compares a quotation with an ayah, word by word.
pub fn text_verify(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let quote = q.need("quote")?;
    let words: Vec<&crate::data::Word> = ids.iter().flat_map(|&i| &quran().ayahs[i].words).collect();
    let marks = |i: usize| -> Vec<String> { quran().ayahs[i].text.split(' ').map(text::fold).collect() };
    let uthmani: Vec<String> = ids.iter().flat_map(|&i| marks(i)).collect();
    let mine = text::tokens(&quote);
    // يا أيها typed as two words is one word of the mushaf
    let mut typed: Vec<(String, String)> = vec![];
    let mut k = 0;
    while k < mine.len() {
        let one = &mine[k];
        let take = |n: usize| mine[k..(k + n).min(mine.len())].iter().map(|t| t.word.as_str()).collect::<String>();
        let n = [3, 2].into_iter().find(|&n| k + n <= mine.len() && words.iter().any(|w| w.folded.len() == n && w.folded.concat() == take(n))).unwrap_or(1);
        typed.push((take(n), text::cut(&quote, one.start, mine[k + n - 1].end)));
        k += n;
    }
    let same = |t: &str, w: usize| words[w].folded.concat() == t || uthmani[w] == t;
    let (n, m) = (typed.len(), words.len());
    let mut lcs = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if same(&typed[i].0, j) { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut rows) = (0, 0, vec![]);
    while i < n || j < m {
        if i < n && j < m && same(&typed[i].0, j) {
            i += 1;
            j += 1;
        } else if j < m && (i == n || lcs[i][j + 1] >= lcs[i + 1][j]) {
            rows.push(json!({ "word": j + 1, "problem": q.say("missing", "eksik"), "text": words[j].clean }));
            j += 1;
        } else {
            rows.push(json!({ "word": j + 1, "problem": q.say("extra", "fazla"), "text": typed[i].1 }));
            i += 1;
        }
    }
    Ok(json!({ "correct": rows.is_empty(), "words": m, "matched": lcs[0][0], "differences": rows, "compared": q.say("letters, not vowel marks", "harfler; harekeler karşılaştırılmaz") }))
}
