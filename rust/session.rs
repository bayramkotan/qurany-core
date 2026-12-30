//! Conversations: the pager, the quiz, the review of what was memorised, and the shell.
//! A session is a JSON object; the host shows the text, reads a line and hands both back.
use crate::data::quran;
use crate::engine::{Command, Result, Q};
use crate::ops::{ask as written, own};
use crate::{cli, text};
use serde_json::{json, Map, Value};

fn ask(q: &Q, prompt: String, data: Value) {
    let with: Map<String, Value> = q.params.iter().filter(|(k, _)| !crate::HOST.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
    q.host.borrow_mut().ask = Some(json!({ "prompt": prompt, "session": { "run": format!("{}.{}", q.cmd.group, q.cmd.name), "with": with, "data": data } }));
}
fn bye(q: &Q) -> Result {
    Ok(json!({ "note": q.say("Goodbye.", "Hoşça kal.") }))
}
fn quits(s: &str) -> bool {
    matches!(text::fold(s).as_str(), "q" | "quit" | "exit" | "c" | "cik" | "cikis")
}

/// Goes on with a session; `line` is `None` when the reader closed the input.
pub fn step(q: &Q, data: &Value, line: Option<&str>) -> Result {
    let Some(line) = line.filter(|l| !quits(l)) else {
        return if matches!(q.cmd.group, "quiz" | "ask") { score(q, data) } else { bye(q) };
    };
    match (q.cmd.group, q.cmd.name) {
        ("read", _) => page(q, data, line),
        ("quiz", _) => answered(q, data, line),
        ("ask", _) => told(q, data, line),
        _ => reviewed(q, data, line),
    }
}

// ---- the pager: one page of the mushaf at a time

pub fn read_open(q: &Q) -> Result {
    let s = q.state()?;
    let i = match (q.get("ref"), s["place"]["ref"].as_str()) {
        (Some(_), _) => q.first()?,
        (None, Some(r)) => q.parse(r)?[0].0,
        _ => 0,
    };
    show(q, quran().part("page", i), true, None)
}
fn show(q: &Q, p: usize, meal: bool, note: Option<String>) -> Result {
    let k = quran();
    let (a, b) = k.span("page", p);
    let meals = if meal { q.meals()? } else { vec![] };
    let mut s = q.state()?;
    s["place"] = json!({ "ref": k.reference(a), "day": q.today() });
    q.keep(s);
    let prompt = q.say(&format!("Page {p}/604, juz {}  [Enter next, p back, d read, b bookmark, m translation, a place to go, q] ", k.part("juz", a)), &format!("Sayfa {p}/604, {}. cüz  [Enter ileri, g geri, o okudum, y yer imi, m meal, gidilecek yer, q] ", k.part("juz", a)));
    ask(q, prompt, json!({ "page": p, "meal": meal }));
    let mut v = json!({ "ayahs": (a..=b).map(|i| q.ayah(i, &meals)).collect::<Vec<_>>() });
    if let Some(n) = note {
        v["note"] = json!(n);
    }
    Ok(v)
}
fn page(q: &Q, d: &Value, line: &str) -> Result {
    let (p, meal) = (d["page"].as_u64().unwrap_or(1) as usize, d["meal"] == true);
    let (a, b) = quran().span("page", p);
    let next = (p + 1).min(604);
    match text::fold(line).as_str() {
        "" | "n" | "next" | "i" | "ileri" => show(q, next, meal, None),
        "p" | "g" | "back" | "geri" => show(q, p.saturating_sub(1).max(1), meal, None),
        "m" => show(q, p, !meal, None),
        "d" | "o" | "okudum" | "read" => {
            let mut s = q.state()?;
            own::log_span(&mut s, q.today(), a, b);
            q.keep(s);
            show(q, next, meal, Some(q.say(&format!("Page {p} is in the log."), &format!("{p}. sayfa kaydedildi."))))
        }
        "b" | "y" => {
            let mut s = q.state()?;
            let r = quran().reference(a);
            if !s["bookmarks"].is_array() {
                s["bookmarks"] = json!([]);
            }
            s["bookmarks"].as_array_mut().unwrap().push(json!({ "ref": r, "label": q.say(&format!("page {p}"), &format!("sayfa {p}")), "day": q.today() }));
            q.keep(s);
            show(q, p, meal, Some(q.say(&format!("Bookmarked: {r}"), &format!("Yer imi kondu: {r}"))))
        }
        n if n.parse().is_ok_and(|n: usize| (1..=604).contains(&n)) => show(q, n.parse().unwrap(), meal, None),
        _ => match q.parse(line) {
            Ok(v) => show(q, quran().part("page", v[0].0), meal, None),
            Err(e) => show(q, p, meal, Some(e.message)),
        },
    }
}

// ---- the quiz

/// Those after `mixed` need something fetched and are only asked by name.
const KINDS: [&str; 16] = ["next", "surah", "missing", "meal", "juz", "previous", "tajweed", "page", "place", "count", "first", "name", "order", "mixed", "root", "grammar"];
const MIXED: usize = 13;

pub fn quiz_play(q: &Q) -> Result {
    let kind = q.get("kind").unwrap_or_else(|| "mixed".into()).to_lowercase();
    let Some(&kind) = KINDS.iter().find(|k| **k == kind) else {
        return q.err("kind", format!("No such quiz. There are: {}", KINDS.join(", ")), format!("Böyle bir soru türü yok. Olanlar: {}", KINDS.join(", ")));
    };
    q.within("n", Some(10), 1, 100)?;
    question(q, json!({ "kind": kind, "seed": q.rng()?.seed, "i": 0, "right": 0 }), None)
}
fn question(q: &Q, mut d: Value, note: Option<String>) -> Result {
    let i = d["i"].as_u64().unwrap_or(0) as usize;
    let kind = match d["kind"].as_str() {
        Some("mixed") | None => KINDS[(d["seed"].as_u64().unwrap_or(0) as usize + i * 5) % MIXED],
        Some(k) => KINDS.iter().find(|x| **x == k).copied().unwrap_or("next"),
    };
    let cmd: &'static Command = cli::find("quiz", kind).unwrap();
    let mut p = q.params.clone();
    p.retain(|k, _| crate::HOST.contains(&k.as_str()) || cmd.options.split(' ').any(|o| o == k));
    p.insert("seed".into(), json!(d["seed"].as_u64().unwrap_or(0) + i as u64));
    let mut v = (cmd.run)(&Q { cmd, params: &p, tr: q.tr, host: q.host })?;
    let o = v.as_object_mut().unwrap();
    o.remove("again");
    d["answer"] = o.remove("answer").unwrap_or(json!(1));
    d["options"] = o["options"].clone();
    if let Some(n) = note {
        o.insert("note".into(), json!(n));
    }
    let n = q.within("n", Some(10), 1, 100)?;
    let count = o["options"].as_array().map_or(4, Vec::len);
    ask(q, format!("{}/{n}  [1-{count}, q] ", i + 1), d);
    Ok(v)
}
fn answered(q: &Q, d: &Value, line: &str) -> Result {
    let count = d["options"].as_array().map_or(4, Vec::len);
    let Some(x) = line.trim().parse::<u64>().ok().filter(|x| (1..=count as u64).contains(x)) else {
        return question(q, d.clone(), Some(q.say(&format!("Write a number from 1 to {count}."), &format!("1 ile {count} arasında bir sayı yaz."))));
    };
    let mut d = d.clone();
    let right = d["answer"].as_u64().unwrap_or(1);
    let note = if x == right {
        d["right"] = json!(d["right"].as_u64().unwrap_or(0) + 1);
        q.say("✓ Right.", "✓ Doğru.")
    } else {
        let o = d["options"][right as usize - 1].as_str().unwrap_or("").trim().to_string();
        q.say(&format!("✗ It was {right}) {o}"), &format!("✗ Doğrusu {right}) {o}"))
    };
    d["i"] = json!(d["i"].as_u64().unwrap_or(0) + 1);
    if d["i"].as_u64().unwrap() as usize >= q.within("n", Some(10), 1, 100)? {
        let v = score(q, &d)?;
        return Ok(json!({ "verdict": note, "right_answers": v["right_answers"], "percent": v["percent"] }));
    }
    question(q, d, Some(note))
}
fn score(q: &Q, d: &Value) -> Result {
    let (n, r) = (d["i"].as_u64().unwrap_or(0), d["right"].as_u64().unwrap_or(0));
    let shown = q.say(&format!("{r} of {n}"), &format!("{n} soruda {r}"));
    Ok(json!({ "right_answers": shown, "percent": (r * 100).checked_div(n).unwrap_or(0) }))
}

// ---- the written questions: each answer comes with its reason and its ayahs

pub fn ask_play(q: &Q) -> Result {
    let n = q.within("n", Some(10), 1, 100)?;
    begin(q, written::round(q, n, false)?)
}
pub fn ask_review(q: &Q) -> Result {
    q.state()?;
    let n = q.within("n", Some(20), 1, 100)?;
    let ids = written::round(q, n, true)?;
    if ids.is_empty() {
        return Ok(json!({ "note": q.say("Nothing waits today. New ones: qn ask play", "Bugün bekleyen soru yok. Yenileri için: qn ask play") }));
    }
    begin(q, ids)
}
fn begin(q: &Q, ids: Vec<String>) -> Result {
    if ids.is_empty() {
        return written::none(q);
    }
    next(q, json!({ "queue": ids, "seed": q.rng()?.seed, "i": 0, "right": 0 }), None)
}
fn next(q: &Q, mut d: Value, note: Option<String>) -> Result {
    let (i, n) = (d["i"].as_u64().unwrap_or(0), d["queue"].as_array().map_or(0, Vec::len));
    let mut v = written::pose(q, d["queue"][i as usize].as_str().unwrap_or(""), d["seed"].as_u64().unwrap_or(0) + i)?;
    let o = v.as_object_mut().unwrap();
    for k in ["answer", "why", "refs"] {
        d[k] = o.remove(k).unwrap_or(Value::Null);
    }
    d["options"] = o["options"].clone();
    if let Some(n) = note {
        o.insert("note".into(), json!(n));
    }
    let count = d["options"].as_array().map_or(4, Vec::len);
    ask(q, format!("{}/{n}  [1-{count}, q] ", i + 1), d);
    Ok(v)
}
fn told(q: &Q, d: &Value, line: &str) -> Result {
    let count = d["options"].as_array().map_or(4, Vec::len);
    let Some(x) = line.trim().parse::<u64>().ok().filter(|x| (1..=count as u64).contains(x)) else {
        return next(q, d.clone(), Some(q.say(&format!("Write a number from 1 to {count}."), &format!("1 ile {count} arasında bir sayı yaz."))));
    };
    let mut d = d.clone();
    let i = d["i"].as_u64().unwrap_or(0);
    let answer = d["answer"].as_u64().unwrap_or(1);
    written::mark(q, d["queue"][i as usize].as_str().unwrap_or(""), x == answer);
    let mut note = if x == answer {
        d["right"] = json!(d["right"].as_u64().unwrap_or(0) + 1);
        q.say("✓ Right.", "✓ Doğru.")
    } else {
        let o = d["options"][answer as usize - 1].as_str().unwrap_or("").to_string();
        q.say(&format!("✗ It was {answer}) {o}."), &format!("✗ Doğrusu {answer}) {o}."))
    };
    if let Some(w) = d["why"].as_str() {
        note += &format!(" {w}");
    }
    if let Some(r) = d["refs"].as_array() {
        note += &format!(" ({})", r.iter().filter_map(Value::as_str).collect::<Vec<_>>().join(", "));
    }
    d["i"] = json!(i + 1);
    if i + 1 >= d["queue"].as_array().map_or(0, |a| a.len() as u64) {
        let v = score(q, &d)?;
        return Ok(json!({ "verdict": note, "right_answers": v["right_answers"], "percent": v["percent"] }));
    }
    next(q, d, Some(note))
}

// ---- reviewing what was memorised

pub fn hifz_review(q: &Q) -> Result {
    let s = q.state()?;
    let v = own::hifz_queue(&s, q.today());
    if v.is_empty() {
        return own::hifz_due(q);
    }
    // the passages are remembered by name: the list may change meanwhile
    let refs: Vec<Value> = v.iter().map(|&i| s["hifz"][i]["ref"].clone()).collect();
    front(q, json!({ "queue": refs, "i": 0 }), None)
}
fn front(q: &Q, mut d: Value, note: Option<String>) -> Result {
    let (i, n) = (d["i"].as_u64().unwrap_or(0) as usize, d["queue"].as_array().map_or(0, Vec::len));
    let Some(r) = d["queue"][i].as_str().map(String::from) else {
        let mut v = json!({ "note": q.say(&format!("{n} passages reviewed. Well done."), &format!("{n} parça tekrar edildi. Eline sağlık.")) });
        if let Some(x) = note {
            v["last"] = json!(x);
        }
        return Ok(v);
    };
    let first = q.parse(&r)?[0].0;
    let a = &quran().ayahs[first];
    d["shown"] = json!(false);
    ask(q, format!("{}/{n}  {}", i + 1, q.say("[Enter shows it, q] ", "[Enter gösterir, q] ")), d);
    let mut v = json!({ "ayahs": [{ "ref": r, "name": q.surah_name(a.surah), "text": format!("{} …", text::cut(a.text, 0, a.words[2.min(a.words.len() - 1)].end)) }] });
    v["note"] = json!(note.unwrap_or_else(|| q.say("Recite from memory, then look.", "Ezberden oku, sonra bak.")));
    Ok(v)
}
fn reviewed(q: &Q, d: &Value, line: &str) -> Result {
    let i = d["i"].as_u64().unwrap_or(0) as usize;
    let r = d["queue"][i].as_str().unwrap_or("1:1").to_string();
    let grades = q.say("[1 forgot, 2 hard, 3 good, 4 easy, q] ", "[1 unuttum, 2 zor, 3 iyi, 4 kolay, q] ");
    let mut d = d.clone();
    let how = match (d["shown"] == true, line.trim()) {
        (true, "1") => "again",
        (true, "2") => "hard",
        (true, "3") => "good",
        (true, "4") => "easy",
        _ => {
            d["shown"] = json!(true);
            ask(q, grades, d);
            return Ok(json!({ "ayahs": q.parse(&r)?.into_iter().flat_map(|(a, b)| a..=b).map(|i| q.ayah(i, &[])).collect::<Vec<_>>() }));
        }
    };
    let mut s = q.state()?;
    let at = s["hifz"].as_array().and_then(|v| v.iter().position(|h| h["ref"] == json!(r)));
    if let Some(at) = at {
        own::grade(&mut s, at, how, q.today());
        let due = crate::ops::plan::write_date(s["hifz"][at]["due"].as_i64().unwrap_or(0));
        q.keep(s);
        d["i"] = json!(i + 1);
        return front(q, d, Some(q.say(&format!("{r} comes back on {due}."), &format!("{r} için sıradaki tekrar: {due}"))));
    }
    d["i"] = json!(i + 1);
    front(q, d, None)
}

// ---- the shell

pub fn shell_start(q: &Q) -> Result {
    q.host.borrow_mut().ask = Some(json!({ "prompt": "qn> ", "session": { "shell": true } }));
    Ok(json!({ "note": q.say("Type commands without qn: 2:255, search mercy, quiz play. help lists them, q leaves.", "Komutları qn olmadan yaz: 2:255, ara sabır, quiz play. help hepsini gösterir, q çıkar.") }))
}
