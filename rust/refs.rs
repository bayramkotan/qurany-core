//! References: `2:255`, `2:255-257`, `2:285-3:5`, `18`, `yasin 1-12`, `juz 30`, `page:50-52`, `all`,
//! and any of these joined with commas.
use crate::data::{quran, AYAHS};
use crate::text;

pub const UNITS: [&str; 7] = ["surah", "juz", "hizb", "quarter", "manzil", "ruku", "page"];

/// Ayah indices from 0, both ends included, in the order they were asked for.
pub type Spans = Vec<(usize, usize)>;

pub struct RefError {
    pub part: String,
    /// The closest surah name, when the text looks like one.
    pub near: Option<String>,
    /// What the number may be, when it is out of range: (first, last).
    pub range: Option<(usize, usize)>,
}

fn unit_name(s: &str) -> Option<&'static str> {
    Some(match s {
        "surah" | "sura" | "sure" | "s" => "surah",
        "juz" | "cuz" | "j" => "juz",
        "hizb" | "hizip" | "h" => "hizb",
        "quarter" | "rub" | "ceyrek" | "q" => "quarter",
        "manzil" | "menzil" | "m" => "manzil",
        "ruku" | "r" => "ruku",
        "page" | "sayfa" | "p" => "page",
        _ => return None,
    })
}

/// Surah by number or by Turkish, English or Arabic name.
pub fn surah(s: &str) -> Option<usize> {
    if let Ok(n) = s.trim().parse::<usize>() {
        return (1..=114).contains(&n).then_some(n);
    }
    let key = text::name_key(s);
    const OTHER: [(&str, usize); 16] = [("gafir", 40), ("dehr", 76), ("dahr", 76), ("leheb", 111), ("lahab", 111), ("mesed", 111), ("masad", 111), ("berae", 9), ("bara'a", 9),
        ("bani israil", 17), ("beni israil", 17), ("sherh", 94), ("sharh", 94), ("yaseen", 36), ("kiyamet", 75), ("kadr", 97)];
    let q = quran();
    q.surahs.iter().find(|s| [&s.turkish, &s.latin, &s.arabic].iter().any(|n| text::name_key(n) == key)).map(|s| s.number)
        .or_else(|| OTHER.iter().find(|(n, _)| text::name_key(n) == key).map(|(_, n)| *n))
}

pub fn nearest(s: &str) -> Option<usize> {
    let key = text::name_key(s);
    if key.chars().count() < 3 {
        return None;
    }
    quran().surahs.iter().flat_map(|s| [&s.turkish, &s.latin].map(|n| (text::distance(&text::name_key(n), &key), s.number)))
        .min().filter(|(d, _)| *d <= 2 && d * 4 <= key.chars().count()).map(|(_, n)| n)
}

pub fn parse(s: &str) -> Result<Spans, RefError> {
    let mut out = vec![];
    let clean = s.replace(['–', '—'], "-").replace(['،', ';', '\n'], ",");
    for part in clean.split(',').map(str::trim).filter(|p| !p.is_empty()) {
        out.push(one(part)?);
    }
    if out.is_empty() {
        return Err(RefError { part: s.trim().to_string(), near: None, range: None });
    }
    Ok(out)
}

fn one(p: &str) -> Result<(usize, usize), RefError> {
    let q = quran();
    let fail = |range| RefError { part: p.to_string(), near: None, range };
    match text::fold(p).replace(' ', "").as_str() {
        "all" | "quran" | "kuran" | "hepsi" | "tumu" => return Ok((0, AYAHS - 1)),
        "ayetelkursi" | "ayatalkursi" | "ayatulkursi" => return Ok((261, 261)),
        "amenerrasulu" | "amanarrasul" => return Ok((291, 292)),
        _ => {}
    }
    // a name or unit word, then numbers
    let split = p.char_indices().rfind(|(_, c)| !(c.is_numeric() || matches!(c, ':' | '-' | '.' | ' '))).map_or(0, |(i, c)| i + c.len_utf8());
    let (word, rest) = (p[..split].trim(), p[split..].trim_matches([':', ' ', '.']));
    let digits: String = rest.chars().map(|c| c.to_digit(10).or(arabic_digit(c)).map_or(c, |d| char::from(b'0' + d as u8))).collect();
    let num = |s: &str| s.trim().parse::<usize>().map_err(|_| fail(None));
    if word.is_empty() {
        return Ok(match digits.split_once('-') {
            None => match digits.split_once([':', '.']) {
                None => whole(num(&digits)?, &fail)?,
                Some((s, a)) => {
                    let i = ayah(num(s)?, num(a)?, &fail)?;
                    (i, i)
                }
            },
            Some((from, to)) => {
                let (s, a) = match from.split_once([':', '.']) {
                    Some((s, a)) => (num(s)?, Some(num(a)?)),
                    None => (num(from)?, None),
                };
                let start = match a {
                    Some(a) => ayah(s, a, &fail)?,
                    None => whole(s, &fail)?.0,
                };
                let end = match (to.split_once([':', '.']), a) {
                    (Some((s, a)), _) => ayah(num(s)?, num(a)?, &fail)?,
                    (None, Some(_)) => ayah(s, num(to)?, &fail)?,
                    (None, None) => whole(num(to)?, &fail)?.1,
                };
                if end < start {
                    return Err(fail(None));
                }
                (start, end)
            }
        });
    }
    if let Some(unit) = unit_name(&text::fold(word)).filter(|_| !digits.is_empty()) {
        if unit == "surah" && digits.contains(':') {
            return one(&digits);
        }
        let (a, b) = digits.split_once('-').unwrap_or((&digits, &digits));
        let (a, b, max) = (num(a)?, num(b)?, q.units[unit].len());
        if a < 1 || b > max || b < a {
            return Err(fail(Some((1, max))));
        }
        return Ok((q.span(unit, a).0, q.span(unit, b).1));
    }
    let Some(n) = surah(word) else {
        return Err(RefError { part: p.to_string(), near: nearest(word).map(|n| q.surahs[n - 1].turkish.clone()), range: None });
    };
    if digits.is_empty() {
        return whole(n, &fail);
    }
    one(&format!("{n}:{digits}"))
}

fn arabic_digit(c: char) -> Option<u32> {
    matches!(c, '٠'..='٩').then(|| c as u32 - 0x660)
}

fn whole(n: usize, fail: &impl Fn(Option<(usize, usize)>) -> RefError) -> Result<(usize, usize), RefError> {
    if (1..=114).contains(&n) { Ok(quran().span("surah", n)) } else { Err(fail(Some((1, 114)))) }
}

fn ayah(s: usize, a: usize, fail: &impl Fn(Option<(usize, usize)>) -> RefError) -> Result<usize, RefError> {
    let (first, last) = whole(s, fail)?;
    let len = last - first + 1;
    if (1..=len).contains(&a) { Ok(first + a - 1) } else { Err(fail(Some((1, len)))) }
}

/// The shortest way to write a span: `18`, `2:255`, `2:255-257`, `2:285-3:5`.
pub fn write(a: usize, b: usize) -> String {
    let q = quran();
    let (x, y) = (&q.ayahs[a], &q.ayahs[b]);
    if a == b {
        q.reference(a)
    } else if x.surah == y.surah && x.number == 1 && y.number == q.surahs[x.surah - 1].ayahs {
        x.surah.to_string()
    } else if x.surah == y.surah {
        format!("{}:{}-{}", x.surah, x.number, y.number)
    } else {
        format!("{}-{}", q.reference(a), q.reference(b))
    }
}
