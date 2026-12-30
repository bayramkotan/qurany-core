//! Questions written by hand, each with its answer and the ayahs that show it.
use super::plan::write_date;
use crate::data::quran;
use crate::engine::{closest, Result, Rng, Q};
use crate::text;
use serde_json::{json, Value};
use std::sync::OnceLock;

struct Two {
    tr: String,
    en: String,
}
impl Two {
    fn new(v: &Value) -> Two {
        Two { tr: v["tr"].as_str().unwrap_or("").into(), en: v["en"].as_str().unwrap_or("").into() }
    }
    fn of(&self, q: &Q) -> &str {
        if q.tr { &self.tr } else { &self.en }
    }
}

struct Written {
    id: String,
    topic: String,
    level: usize,
    q: Two,
    /// The choices, the right one first: surahs, numbers, or words.
    surahs: Vec<usize>,
    numbers: Vec<usize>,
    options: Vec<Two>,
    /// The ayahs that answer it, counted from 0.
    at: Vec<usize>,
    note: Option<Two>,
    /// Other spellings it is searched by.
    find: String,
}

const TOPICS: [(&str, &str, &str); 10] = [
    ("surahs", "surahs", "sureler"), ("ayahs", "well-known ayahs", "bilinen ayetler"), ("stories", "prophets and stories", "peygamberler ve kıssalar"), ("sayings", "who said it", "kim söyledi"), ("duas", "prayers", "dualar"),
    ("nature", "nature and likenesses", "tabiat ve benzetmeler"), ("hereafter", "the hereafter", "âhiret"), ("facts", "numbers and notions", "sayılar ve kavramlar"), ("terms", "terms and tajweed", "terimler ve tecvid"), ("meanings", "names of surahs", "sure adları"),
];
/// Days until a question comes back, by how often it was known in a row.
const GAPS: [i64; 6] = [1, 3, 7, 16, 35, 90];

fn all() -> &'static [Written] {
    static ALL: OnceLock<Vec<Written>> = OnceLock::new();
    ALL.get_or_init(|| {
        let v: Vec<Value> = serde_json::from_str(include_str!("../../data/ask.json")).unwrap();
        v.iter().map(|w| {
            let text = |k: &str| w[k].as_str().unwrap_or("").to_string();
            let numbers = |k: &str| w[k].as_array().into_iter().flatten().filter_map(|n| n.as_u64()).map(|n| n as usize).collect::<Vec<_>>();
            Written { id: text("id"), topic: text("topic"), level: w["level"].as_u64().unwrap_or(1) as usize, q: Two::new(&w["q"]), surahs: numbers("surahs"), numbers: numbers("numbers"),
                options: w["options"].as_array().into_iter().flatten().map(Two::new).collect(), at: numbers("at"), note: w.get("note").map(Two::new), find: text("find") }
        }).collect()
    })
}
fn topic_name(q: &Q, id: &str) -> &'static str {
    TOPICS.iter().find(|t| t.0 == id).map_or("", |t| if q.tr { t.2 } else { t.1 })
}
/// `{s49}` in a question stands for the name of surah 49.
fn question(q: &Q, w: &Written) -> String {
    let s = w.q.of(q);
    match s.split_once("{s").and_then(|(a, r)| r.split_once('}').map(|(n, b)| (a, n, b))) {
        Some((a, n, b)) => format!("{a}{}{b}", q.surah_name(n.parse().unwrap_or(1))),
        None => s.to_string(),
    }
}
fn choices(q: &Q, w: &Written) -> Vec<String> {
    let surahs = w.surahs.iter().map(|n| q.surah_name(*n).to_string());
    surahs.chain(w.numbers.iter().map(|n| n.to_string())).chain(w.options.iter().map(|o| o.of(q).to_string())).collect()
}
fn refs(w: &Written) -> Vec<String> {
    w.at.iter().map(|&i| quran().reference(i)).collect()
}
/// Those of `--topic` and `--level`.
fn chosen(q: &Q) -> Result<Vec<&'static Written>> {
    let topic = match q.get("topic") {
        None => None,
        Some(s) => {
            let f = text::fold(&s);
            let known = |t: &&(&str, &str, &str)| [t.0, t.1, t.2].iter().any(|x| text::fold(x) == f || (f.chars().count() > 2 && text::fold(x).starts_with(&f)));
            match TOPICS.iter().find(known) {
                Some(t) => Some(t.0),
                None => {
                    let all = TOPICS.map(|t| t.0).join(", ");
                    let near = closest(&f, TOPICS.iter().map(|t| t.0)).map(|n| (format!(" Did you mean {n}?"), format!(" {n} mi demek istedin?"))).unwrap_or_default();
                    return q.err("topic", format!("No topic \"{s}\".{} There are: {all}", near.0), format!("\"{s}\" diye bir konu yok.{} Olanlar: {all}", near.1));
                }
            }
        }
    };
    let level = match q.get("level") {
        None => None,
        Some(s) => match text::fold(&s).as_str() {
            "1" | "easy" | "kolay" => Some(1),
            "2" | "medium" | "orta" => Some(2),
            "3" | "hard" | "zor" => Some(3),
            _ => return q.err("level", "level is easy, medium or hard (1, 2, 3).", "level kolay, orta ya da zor olmalı (1, 2, 3)."),
        },
    };
    Ok(all().iter().filter(|w| topic.is_none_or(|t| t == w.topic) && level.is_none_or(|l| l == w.level)).collect())
}
fn level(q: &Q, n: usize) -> &'static str {
    [("easy", "kolay"), ("medium", "orta"), ("hard", "zor")].map(|l| if q.tr { l.1 } else { l.0 })[n.clamp(1, 3) - 1]
}
/// The question with its choices, as `quiz` gives them.
fn posed(q: &Q, w: &Written, rng: &mut Rng) -> Value {
    let mut options = choices(q, w);
    let right = options[0].clone();
    if w.numbers.is_empty() {
        rng.shuffle(&mut options);
    } else {
        options.sort_by_key(|o| o.parse::<usize>().unwrap_or(0));
    }
    let mut v = json!({ "id": w.id, "question": question(q, w), "text": "", "answer": options.iter().position(|o| *o == right).unwrap() + 1, "options": options });
    if let Some(n) = &w.note {
        v["why"] = json!(n.of(q));
    }
    if !w.at.is_empty() {
        v["refs"] = json!(refs(w));
    }
    v
}

/// Words every question has, passed over in a search.
const COMMON: &[&str] = &[
    "hangi", "hangisi", "hangisidir", "hangileridir", "sure", "suresi", "surede", "surededir", "suredir", "surenin", "surenindir", "sureler", "kuran", "kuranda", "kuranin", "kac", "kactir", "kim", "kimdir", "kimindir", "kimlerdir", "nedir", "neden", "nasil", "bir", "icin", "vardir",
    "yoktur", "var", "yok", "gecer", "midir", "ile", "which", "what", "who", "whose", "how", "many", "the", "is", "are", "in", "of", "does", "do", "did", "surah", "surahs", "quran", "there", "has", "have", "was", "for", "and", "with",
];
/// What was asked in the reader's own words, the best fit first. Endings are forgiven.
fn search(q: &Q, query: &str) -> Vec<&'static Written> {
    // the first letters of a word carry it: besmelesiz, besmeleyle
    let stem = |w: &str| w.chars().take(5).collect::<String>();
    let wanted: Vec<String> = text::fold(query).split(' ').filter(|w| w.chars().count() > 2 && !COMMON.contains(w)).map(stem).collect();
    if wanted.is_empty() {
        return vec![];
    }
    let mut out: Vec<(usize, usize, usize, &Written)> = vec![];
    for (i, w) in all().iter().enumerate() {
        let note = w.note.as_ref().map_or("", |n| n.of(q));
        // the question and its answer count for more than the remark
        let head = text::fold(&format!("{} {} {}", question(q, w), w.find, choices(q, w)[0]));
        let rest = text::fold(&format!("{note} {}", topic_name(q, &w.topic)));
        let has = |t: &str, s: &str| t.split(' ').any(|x| x.starts_with(s));
        let hits = wanted.iter().filter(|s| has(&head, s) || has(&rest, s)).count();
        let strong = wanted.iter().filter(|s| has(&head, s)).count();
        if hits * 2 > wanted.len() {
            out.push((wanted.len() - hits, wanted.len() - strong, i, w));
        }
    }
    out.sort_by_key(|x| (x.0, x.1, x.2));
    // those with every word push out those with only some
    let best = out.first().map_or(0, |x| x.0);
    out.into_iter().filter(|x| x.0 == best).map(|x| x.3).collect()
}
fn answered(q: &Q, w: &Written) -> Result {
    let mut v = json!({ "question": question(q, w), "answer": choices(q, w)[0] });
    if let Some(n) = &w.note {
        v["why"] = json!(n.of(q));
    }
    v["id"] = json!(w.id);
    if !w.at.is_empty() {
        v["refs"] = json!(refs(w));
        let meals = q.meals()?;
        v["ayahs"] = w.at.iter().take(3).map(|&i| q.ayah(i, &meals)).collect();
    }
    Ok(v)
}
pub fn ask_find(q: &Q) -> Result {
    let query = q.need("query")?;
    // a question may be asked in the other language too
    let found = Some(search(q, &query)).filter(|v| !v.is_empty()).unwrap_or_else(|| search(&Q { cmd: q.cmd, params: q.params, tr: !q.tr, host: q.host }, &query));
    let Some(w) = found.first() else {
        return q.err("found", format!("No written question speaks of \"{query}\". Search the text: qn search {query}"), format!("\"{query}\" hakkında hazır bir soru yok. Metinde ara: qn search {query}"));
    };
    let mut v = answered(q, w)?;
    let more = q.limit(5)?;
    if found.len() > 1 {
        v["others"] = found[1..].iter().take(more).map(|w| json!({ "id": w.id, "question": question(q, w), "answer": choices(q, w)[0] })).collect();
    }
    Ok(v)
}
fn by_id(q: &Q, id: &str) -> Result<&'static Written> {
    let id = id.to_lowercase();
    match all().iter().find(|w| w.id == id) {
        Some(w) => Ok(w),
        None => {
            let near = closest(&id, all().iter().map(|w| w.id.as_str())).map(|n| (format!(" Did you mean {n}?"), format!(" {n} mi demek istedin?"))).unwrap_or_default();
            q.err("id", format!("No question \"{id}\".{} All: qn ask list --limit 0", near.0), format!("\"{id}\" diye bir soru yok.{} Hepsi: qn ask list --limit 0", near.1))
        }
    }
}
pub fn ask_show(q: &Q) -> Result {
    answered(q, by_id(q, &q.need("id")?)?)
}
pub fn ask_list(q: &Q) -> Result {
    let some = chosen(q)?;
    let rows: Vec<Value> = some.iter().take(q.limit(20)?).map(|w| json!({ "id": w.id, "topic": w.topic, "level": level(q, w.level), "question": question(q, w), "answer": choices(q, w)[0], "refs": refs(w) })).collect();
    Ok(json!({ "count": some.len(), "shown": rows.len(), "rows": rows }))
}
pub fn ask_topics(q: &Q) -> Result {
    let rows: Vec<Value> = TOPICS.iter().map(|t| {
        let n = |l: usize| all().iter().filter(|w| w.topic == t.0 && (l == 0 || w.level == l)).count();
        json!({ "topic": t.0, "about": topic_name(q, t.0), "questions": n(0), "easy": n(1), "medium": n(2), "hard": n(3) })
    }).collect();
    Ok(json!({ "count": all().len(), "rows": rows }))
}
fn once(q: &Q, w: &Written, rng: &mut Rng) -> Value {
    let mut v = posed(q, w, rng);
    v["again"] = json!(format!("qn ask show {}", w.id));
    v
}
/// The same question the whole day; every one has its turn before one comes back.
pub fn ask_day(q: &Q) -> Result {
    let day = match q.get("date") {
        Some(d) => super::plan::parse_date(q, &d)?,
        None => q.today(),
    };
    let mut order: Vec<&Written> = all().iter().filter(|w| w.level < 3).collect();
    let mut rng = q.rng_of(7);
    rng.shuffle(&mut order);
    let w = order[day.rem_euclid(order.len() as i64) as usize];
    let mut v = once(q, w, &mut q.rng_of(day as u64));
    v["date"] = json!(write_date(day));
    Ok(v)
}
pub fn ask_random(q: &Q) -> Result {
    let some = chosen(q)?;
    if some.is_empty() {
        return none(q);
    }
    let mut rng = q.rng()?;
    let mut v = once(q, some[rng.below(some.len())], &mut rng);
    v["seed"] = json!(rng.seed);
    Ok(v)
}
pub fn none<T>(q: &Q) -> Result<T> {
    q.err("empty", "No question of that level on this topic.", "Bu konuda o düzeyde soru yok.")
}

// ---- what is remembered: how often a question was known in a row, and when it comes back

fn due(s: &Value, id: &str) -> Option<i64> {
    s["asks"][id]["due"].as_i64()
}
/// The questions of a round: first those that wait, then new ones, then those known longest ago.
pub fn round(q: &Q, n: usize, only_due: bool) -> Result<Vec<String>> {
    let (mut rng, today) = (q.rng()?, q.today());
    let s = q.host.borrow().state.clone().unwrap_or(Value::Null);
    let mut some = chosen(q)?;
    rng.shuffle(&mut some);
    some.retain(|w| !only_due || due(&s, &w.id).is_some_and(|d| d <= today));
    some.sort_by_key(|w| match due(&s, &w.id) {
        Some(d) if d <= today => (0, 0),
        None => (1, 0),
        Some(d) => (2, d),
    });
    Ok(some.into_iter().take(n).map(|w| w.id.clone()).collect())
}
/// Poses a question of a round.
pub fn pose(q: &Q, id: &str, seed: u64) -> Result {
    Ok(posed(q, by_id(q, id)?, &mut q.rng_of(seed)))
}
/// Keeps how it went, where records can be kept.
pub fn mark(q: &Q, id: &str, right: bool) {
    let Some(mut s) = q.host.borrow().state.clone() else { return };
    let steps = if right { s["asks"][id]["known"].as_u64().unwrap_or(0) as usize + 1 } else { 0 };
    if !s["asks"].is_object() {
        s["asks"] = json!({});
    }
    s["asks"][id] = json!({ "known": steps, "due": q.today() + GAPS[steps.min(GAPS.len() - 1)] });
    q.keep(s);
}
pub fn ask_stats(q: &Q) -> Result {
    let (s, today) = (q.state()?, q.today());
    let count = |t: &str, keep: &dyn Fn(&str) -> bool| all().iter().filter(|w| (t.is_empty() || w.topic == t) && keep(&w.id)).count();
    let (asked, known, waits) = (|id: &str| due(&s, id).is_some(), |id: &str| s["asks"][id]["known"].as_u64().unwrap_or(0) >= 2, |id: &str| due(&s, id).is_some_and(|d| d <= today));
    let rows: Vec<Value> = TOPICS.iter().map(|t| json!({ "topic": topic_name(q, t.0), "questions": count(t.0, &|_| true), "asked": count(t.0, &asked), "known": count(t.0, &known), "due_today": count(t.0, &waits) })).collect();
    Ok(json!({ "questions": all().len(), "asked": count("", &asked), "known": count("", &known), "due_today": count("", &waits), "rows": rows }))
}
pub fn ask_reset(q: &Q) -> Result {
    let mut s = q.state()?;
    let n = s["asks"].as_object().map_or(0, |a| a.len());
    if !q.flag("yes") && n > 0 {
        return q.err("sure", format!("This deletes {n} records. To go on add --yes"), format!("Bu, {n} kaydı siler. Eminsen --yes ekle"));
    }
    s["asks"] = json!({});
    q.keep(s);
    Ok(json!({ "note": q.say(&format!("Forgotten: {n}"), &format!("Silindi: {n}")) }))
}

/// Everything, for `info review`.
pub(super) fn overview(q: &Q) -> Vec<(String, String)> {
    all().iter().map(|w| {
        let note = w.note.as_ref().map_or(String::new(), |n| format!(" {}", n.of(q)));
        let at = if w.at.is_empty() { String::new() } else { format!(" ({})", refs(w).join(", ")) };
        (question(q, w), format!("{}{at}{note}", choices(q, w)[0]))
    }).collect()
}
