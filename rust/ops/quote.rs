//! Working on a text the reader brings: counting, comparing, finding quotations and references in it.
use super::find::{closest_ayahs, locate, tally};
use crate::data::quran;
use crate::engine::{Result, Q};
use crate::{refs, text};
use serde_json::{json, Value};
use unicode_normalization::UnicodeNormalization;

fn given(q: &Q) -> Result<String> {
    q.need("text")
}
pub fn count(q: &Q) -> Result {
    let s = given(q)?;
    let words = text::tokens(&s);
    let arabic: usize = s.chars().filter(|c| text::is_arabic(&c.to_string())).count();
    Ok(json!({ "words": words.len(), "different_words": tally(words.iter().map(|t| t.word.as_str())).len(), "letters": s.chars().filter(|c| c.is_alphabetic()).count(), "arabic_letters": arabic, "vowel_marks": s.chars().filter(|c| text::is_harakat(*c)).count(), "characters": s.chars().count(), "bytes": s.len(), "lines": s.lines().count() }))
}
pub fn words(q: &Q) -> Result {
    let s = given(q)?;
    let t = text::tokens(&s);
    let v = tally(t.iter().map(|t| t.word.as_str()));
    Ok(json!({ "total": v.len(), "rows": v.iter().take(q.limit(30)?).map(|(w, n)| json!({ "times": n, "word": w })).collect::<Vec<_>>() }))
}
pub fn nfc(q: &Q) -> Result {
    Ok(json!({ "content": given(q)?.nfc().collect::<String>() }))
}
pub fn nfd(q: &Q) -> Result {
    Ok(json!({ "content": given(q)?.nfd().collect::<String>() }))
}
/// NFC, one spelling for Persian and Arabic keyboards, no stretching, single spaces.
pub fn normalize(q: &Q) -> Result {
    let s: String = given(q)?.nfc().filter(|c| !matches!(c, '\u{640}' | '\u{200b}'..='\u{200f}' | '\u{feff}' | '\u{202a}'..='\u{202e}')).map(|c| match c {
        'ی' => 'ي',
        'ک' => 'ك',
        'ہ' | 'ھ' => 'ه',
        '\u{a0}' => ' ',
        c => c,
    }).collect();
    Ok(json!({ "content": s.lines().map(|l| l.split_whitespace().collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n") }))
}
/// Runs of Arabic words, as they stand in the text.
fn arabic_runs(s: &str) -> Vec<String> {
    let mut out = vec![String::new()];
    for c in s.chars() {
        if text::is_arabic(&c.to_string()) || text::is_harakat(c) || matches!(c, ' ' | '\u{640}' | '\u{6e5}' | '\u{6e6}' | '\u{200c}' | '\u{200d}') {
            out.last_mut().unwrap().push(c);
        } else {
            out.push(String::new());
        }
    }
    out.into_iter().map(|r| r.trim().to_string()).filter(|r| text::is_arabic(r)).collect()
}
pub fn arabic(q: &Q) -> Result {
    let v = arabic_runs(&given(q)?);
    if v.is_empty() {
        return q.err("arabic", "There is no Arabic in this text.", "Bu metinde Arapça yok.");
    }
    Ok(json!({ "content": v.join("\n") }))
}

const BW: &str = "'ء|آ>أ&ؤ<إ}ئAابbةpتtثvجjحHخxدdذ*رrزzسsشcصSضDطTظZعEغgـ_فfقqكkلlمmنnهhوwىYيy\u{64b}F\u{64c}N\u{64d}K\u{64e}a\u{64f}u\u{650}i\u{651}~\u{652}o\u{670}`ٱ{";
/// Pairs of Arabic sign and Buckwalter letter.
fn buckwalter() -> Vec<(char, char)> {
    let c: Vec<char> = BW.chars().collect();
    c.chunks(2).map(|p| if p[0].is_ascii() { (p[1], p[0]) } else { (p[0], p[1]) }).collect()
}
pub fn to_buckwalter(q: &Q) -> Result {
    let t = buckwalter();
    Ok(json!({ "content": given(q)?.chars().map(|c| t.iter().find(|p| p.0 == c).map_or(c, |p| p.1)).collect::<String>() }))
}
pub fn from_buckwalter(q: &Q) -> Result {
    let t = buckwalter();
    Ok(json!({ "content": given(q)?.chars().map(|c| t.iter().find(|p| p.1 == c).map_or(c, |p| p.0)).collect::<String>() }))
}

/// Word by word: what was taken out and what was put in.
pub fn diff(q: &Q) -> Result {
    let s = given(q)?;
    let Some((a, b)) = s.split_once(" / ") else { return q.err("missing", "Put \" / \" between the two texts.", "İki metnin arasına \" / \" koy.") };
    let (x, y) = (text::tokens(a), text::tokens(b));
    let (n, m) = (x.len(), y.len());
    let mut l = vec![vec![0usize; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            l[i][j] = if x[i].word == y[j].word { l[i + 1][j + 1] + 1 } else { l[i + 1][j].max(l[i][j + 1]) };
        }
    }
    let (mut i, mut j, mut rows) = (0, 0, vec![]);
    while i < n || j < m {
        if i < n && j < m && x[i].word == y[j].word {
            (i, j) = (i + 1, j + 1);
        } else if j == m || (i < n && l[i + 1][j] >= l[i][j + 1]) {
            rows.push(json!({ "word": i + 1, "only_in": q.say("first", "ilk"), "text": text::cut(a, x[i].start, x[i].end) }));
            i += 1;
        } else {
            rows.push(json!({ "word": j + 1, "only_in": q.say("second", "ikinci"), "text": text::cut(b, y[j].start, y[j].end) }));
            j += 1;
        }
    }
    Ok(json!({ "same": rows.is_empty(), "words_first": n, "words_second": m, "shared": l[0][0], "differences": rows }))
}

/// The longest run of words that stands in the Qur'an, when it is most of the text.
fn longest(s: &str, least: usize) -> Option<(usize, usize, usize)> {
    let w: Vec<&str> = s.split_whitespace().collect();
    (least.max(w.len() / 2 + 1)..w.len()).rev().find_map(|k| w.windows(k).find_map(|p| locate(&p.join(" ")).first().map(|&(a, b)| (a, b, k))))
}

/// Reads an article and checks every Arabic quotation in it against the Qur'an.
pub fn scan(q: &Q) -> Result {
    let s = given(q)?;
    let least = q.within("min", Some(3), 2, 50)?;
    let mut rows = vec![];
    for run in arabic_runs(&s) {
        let n = text::tokens(&run).len();
        if n < least {
            continue;
        }
        let at = locate(&run);
        let shown = if run.chars().count() > 60 { text::cut(&run, 0, 59) + "…" } else { run.clone() };
        rows.push(match at.first() {
            Some(&(a, b)) => json!({ "words": n, "result": q.say("in the Qur'an", "Kur'an'da var"), "ref": refs::write(a, b), "surah": q.surah_name(quran().ayahs[a].surah), "likeness": 100, "quote": shown }),
            // words of the writer around it, as in قال: the longest part that is an ayah
            None => match longest(&run, least) {
                Some((a, b, k)) => json!({ "words": n, "result": q.say("partly", "bir kısmı"), "ref": refs::write(a, b), "surah": q.surah_name(quran().ayahs[a].surah), "likeness": k * 100 / n, "quote": shown }),
                None => match closest_ayahs(&run).first() {
                Some(&(p, i)) => json!({ "words": n, "result": q.say("differs", "farklı"), "ref": quran().reference(i), "surah": q.surah_name(quran().ayahs[i].surah), "likeness": p, "quote": shown }),
                None => json!({ "words": n, "result": q.say("not found", "bulunamadı"), "ref": "", "surah": "", "likeness": 0, "quote": shown }),
                },
            },
        });
    }
    let good = rows.iter().filter(|r| r["likeness"] == 100).count();
    Ok(json!({ "quotations": rows.len(), "exact": good, "rows": rows, "note": q.say("Letters are compared, not vowel marks. A text that differs may be a hadith or a prayer.", "Harfler karşılaştırılır, harekeler değil. Farklı çıkan metin hadis ya da dua olabilir.") }))
}

/// References written in a text: 2:255, Bakara 2/255, Yasin 12.
pub fn references(q: &Q) -> Result {
    let s = given(q)?;
    let mut found: Vec<(usize, usize, usize, String)> = vec![];
    let mut add = |at: usize, end: usize, r: &str, raw: &str| {
        if let Ok(v) = refs::parse(r) {
            if !found.iter().any(|f| at < f.1.max(1) && end > f.0) {
                found.push((at, end, v[0].0, format!("{}\u{0}{}", refs::write(v[0].0, v[0].1), raw.trim())));
            }
        }
    };
    let re = regex_lite::Regex::new(r"(\d{1,3})\s?[:/]\s?(\d{1,3})(?:\s?[-–]\s?(\d{1,3}))?").unwrap();
    for c in re.captures_iter(&s) {
        let m = c.get(0).unwrap();
        let end = c.get(3).map_or(String::new(), |e| format!("-{}", e.as_str()));
        add(m.start(), m.end(), &format!("{}:{}{end}", &c[1], &c[2]), m.as_str());
    }
    // a surah name of one to three words, then a number
    let word = regex_lite::Regex::new(r"[^\s,;:()\[\]/.–]+").unwrap();
    let words: Vec<_> = word.find_iter(&s).collect();
    for k in 1..words.len() {
        let number = words[k].as_str();
        if !number.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        for n in (1..=3.min(k)).rev() {
            let name = &s[words[k - n].start()..words[k - 1].end()];
            if name.chars().any(|c| c.is_ascii_digit()) || refs::surah(name.trim_end_matches([',', ':'])).is_none() {
                continue;
            }
            add(words[k - n].start(), words[k].end(), &format!("{name} {number}"), &s[words[k - n].start()..words[k].end()]);
            break;
        }
    }
    found.sort();
    let rows: Vec<Value> = found.iter().map(|f| {
        let (r, raw) = f.3.split_once('\u{0}').unwrap();
        json!({ "ref": r, "surah": q.surah_name(quran().ayahs[f.2].surah), "written": raw })
    }).collect();
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
