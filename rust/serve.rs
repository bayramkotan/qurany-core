//! The same commands for other programs: over HTTP, and for assistants over MCP.
use crate::engine::{Host, Result, Q};
use crate::registry::{COMMANDS, GROUPS};
use crate::{cli, run_with, text};
use serde_json::{json, Map, Value};

pub fn http(q: &Q) -> Result {
    let port = q.within("port", Some(8114), 1, 65535)?;
    q.host.borrow_mut().serve = Some(json!({ "http": port }));
    Ok(json!({ "address": format!("http://127.0.0.1:{port}/"), "example": format!("http://127.0.0.1:{port}/search/text?query=mercy&limit=3"), "note": q.say("Only this computer can reach it. Ctrl+C stops it.", "Yalnız bu bilgisayardan erişilir. Ctrl+C durdurur.") }))
}
pub fn mcp(q: &Q) -> Result {
    q.host.borrow_mut().serve = Some(json!({ "mcp": true }));
    Ok(json!({}))
}
pub fn setup(q: &Q) -> Result {
    let _ = q;
    Ok(json!({ "content": serde_json::to_string_pretty(&json!({ "mcpServers": { "qurany": { "command": "qn", "args": ["serve", "mcp"] } } })).unwrap() }))
}

fn decode(s: &str) -> String {
    let b = s.as_bytes();
    let (mut out, mut i) = (vec![], 0);
    while i < b.len() {
        match (b[i], b.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok()).and_then(|h| u8::from_str_radix(h, 16).ok())) {
            (b'%', Some(x)) => {
                out.push(x);
                i += 2;
            }
            (b'+', _) => out.push(b' '),
            (c, _) => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `GET /search/text?query=mercy` and so on; the answer is JSON. The reader's records are not reachable here.
pub fn request(target: &str, base: &Map<String, Value>) -> Value {
    let (path, query) = target.split_once('?').unwrap_or((target, ""));
    let parts: Vec<String> = path.split('/').filter(|p| !p.is_empty()).map(decode).collect();
    let reply = |status: usize, v: Value| json!({ "status": status, "type": "application/json; charset=utf-8", "body": serde_json::to_string_pretty(&v).unwrap() });
    if parts.is_empty() {
        let list: Vec<Value> = COMMANDS.iter().filter(|c| !personal(c.group)).map(|c| json!({ "path": format!("/{}/{}", c.group, c.name), "takes": takes(c), "about": c.en })).collect();
        return reply(200, json!({ "name": "qurany", "version": env!("CARGO_PKG_VERSION"), "commands": list }));
    }
    let mut with = base.clone();
    for p in query.split('&').filter(|p| !p.is_empty()) {
        let (k, v) = p.split_once('=').unwrap_or((p, "true"));
        with.insert(decode(k), json!(decode(v)));
    }
    let (g, mut n) = (parts[0].as_str(), parts.get(1).map_or("", String::as_str));
    // /ayah/2:255 is /ayah/show/2:255
    let known = cli::group(g).is_some_and(|g| cli::find(g.name, n).is_some());
    let first = if known || n.is_empty() { parts.get(2) } else { parts.get(1) };
    if !known {
        n = "";
    }
    // /2:255 alone reads it
    let (name, first) = match cli::group(g) {
        None if crate::refs::parse(g).is_ok() => ("ayah.show".to_string(), parts.first()),
        _ => (format!("{g}.{n}"), first),
    };
    if let Some(f) = first {
        with.insert(String::new(), json!(f));
    }
    match run_with(name.trim_end_matches('.'), &Value::Object(with), &mut Host::default()) {
        Ok(v) => reply(200, v),
        Err(e) if e.code == "meal_not_loaded" => {
            // the host loads it and asks again; the answer stands when it cannot
            let mut v = reply(400, json!({ "error": e.code, "message": e.message }));
            v["meal"] = json!(e.meal);
            v
        }
        Err(e) => reply(if e.code == "command" { 404 } else { 400 }, json!({ "error": e.code, "message": e.message })),
    }
}
/// Groups that keep records or start programs.
fn personal(g: &str) -> bool {
    matches!(g, "bookmark" | "note" | "collection" | "log" | "config" | "alias" | "shell" | "serve")
}
fn takes(c: &crate::engine::Command) -> Vec<&'static str> {
    c.args.split(' ').chain(c.options.split(' ')).map(|a| a.trim_end_matches("...").trim_end_matches('?')).filter(|a| !a.is_empty()).collect()
}

/// One line from the assistant's side, one line back; nothing for a notification.
pub fn mcp_line(line: &str, base: &Map<String, Value>) -> Value {
    let r: Value = match serde_json::from_str(line) {
        Ok(v) => v,
        Err(e) => return json!({ "line": json!({ "jsonrpc": "2.0", "id": null, "error": { "code": -32700, "message": e.to_string() } }).to_string() }),
    };
    let Some(id) = r.get("id").cloned() else { return json!({ "line": null }) };
    let result = match r["method"].as_str().unwrap_or("") {
        "initialize" => json!({ "protocolVersion": r["params"]["protocolVersion"].as_str().unwrap_or("2025-06-18"), "capabilities": { "tools": {} }, "serverInfo": { "name": "qurany", "version": env!("CARGO_PKG_VERSION") },
            "instructions": "The Qur'an: text (Tanzil), translations (QuranEnc.com), search, tajweed, statistics. Quote ayahs only from these tools, never from memory, and name the translation. Check an Arabic quotation with verify before calling it an ayah." }),
        "ping" => json!({}),
        "tools/list" => json!({ "tools": tools() }),
        "tools/call" => {
            let a = r["params"]["arguments"].as_object().cloned().unwrap_or_default();
            match tool(r["params"]["name"].as_str().unwrap_or(""), a, base) {
                Ok(v) => json!({ "content": [{ "type": "text", "text": v.to_string() }], "isError": false }),
                Err((m, Some(meal))) => {
                    let result = json!({ "content": [{ "type": "text", "text": m }], "isError": true });
                    return json!({ "meal": meal, "line": json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string() });
                }
                Err((m, None)) => json!({ "content": [{ "type": "text", "text": m }], "isError": true }),
            }
        }
        m => return json!({ "line": json!({ "jsonrpc": "2.0", "id": id, "error": { "code": -32601, "message": format!("no method {m}") } }).to_string() }),
    };
    json!({ "line": json!({ "jsonrpc": "2.0", "id": id, "result": result }).to_string() })
}
fn tools() -> Value {
    let text = |d: &str| json!({ "type": "string", "description": d });
    let meal = text("translation ids or languages, as tr-ozek,en; none for Arabic only");
    let tool = |name: &str, about: &str, props: Value, need: &[&str]| json!({ "name": name, "description": about, "inputSchema": { "type": "object", "properties": props, "required": need }, "annotations": { "readOnlyHint": true } });
    json!([
        tool("read", "Read ayahs with translations. A reference is 2:255, 2:255-257, yasin 1-12, juz 30 or page 50.", json!({ "ref": text("reference"), "meal": meal }), &["ref"]),
        tool("search", "Search a translation, or the Arabic text when the query is in Arabic letters. All words must occur.", json!({ "query": text("words"), "meal": meal, "in": text("only within a passage, as juz 30"), "limit": { "type": "integer", "description": "how many ayahs, 20 if left out" } }), &["query"]),
        tool("find", "Which ayah an Arabic quotation is from, in any spelling.", json!({ "quote": text("Arabic text") }), &["quote"]),
        tool("verify", "Compare an Arabic quotation with an ayah, word by word.", json!({ "ref": text("reference"), "quote": text("Arabic text") }), &["ref", "quote"]),
        tool("commands", "List the other commands with what they take. Give a group for its commands, nothing for all groups.", json!({ "group": text("ayah, surah, word, tajweed, stats, name, khatm …") }), &[]),
        tool("run", "Run any command from the list, as word.info with {\"word\": \"صلاة\"}.", json!({ "command": text("group.command"), "with": { "type": "object", "description": "arguments and options by name" } }), &["command"]),
    ])
}
fn tool(name: &str, mut a: Map<String, Value>, base: &Map<String, Value>) -> std::result::Result<Value, (String, Option<String>)> {
    let command = match name {
        "read" => "ayah.show".to_string(),
        "search" => "search.text".into(),
        "find" => "text.find".into(),
        "verify" => "text.verify".into(),
        "commands" => {
            let g = a.get("group").and_then(Value::as_str).and_then(cli::group);
            return Ok(match g {
                Some(g) => json!(COMMANDS.iter().filter(|c| c.group == g.name).map(|c| json!({ "command": format!("{}.{}", c.group, c.name), "takes": takes(c), "about": c.en })).collect::<Vec<_>>()),
                None => json!(GROUPS.iter().filter(|g| !personal(g.name)).map(|g| json!({ "group": g.name, "about": g.en })).collect::<Vec<_>>()),
            });
        }
        "run" => {
            let c = a.get("command").and_then(Value::as_str).unwrap_or("").replace(' ', ".");
            a = a.get("with").and_then(Value::as_object).cloned().unwrap_or_default();
            c
        }
        _ => return Err((format!("no tool {name}"), None)),
    };
    a.extend(base.clone());
    run_with(&command, &Value::Object(a), &mut Host::default()).map_err(|e| (e.message, if e.code == "meal_not_loaded" { e.meal } else { None }))
}

// ---- completion

/// What may come next on a command line, one to a line, with a tab before the explanation.
pub fn suggest(q: &Q) -> Result {
    let line = q.get("line").unwrap_or_default();
    // the line arrives trimmed; an ending space is passed on as a mark
    let (line, fresh) = line.strip_suffix('\u{1}').map_or((line.as_str(), false), |l| (l, true));
    let mut w = cli::words(line);
    let part = if fresh || w.is_empty() { String::new() } else { w.pop().unwrap() };
    let mut out: Vec<(String, String)> = vec![];
    let say = |en: &str, tr: &str| q.say(en, tr);
    let plain: Vec<&String> = w.iter().skip(1).filter(|x| !x.starts_with('-')).collect();
    let g = plain.first().and_then(|x| cli::group(x));
    let c = g.and_then(|g| plain.get(1).and_then(|n| cli::find(g.name, n)).or_else(|| cli::find(g.name, g.default)));
    let surahs = |out: &mut Vec<(String, String)>| out.extend(crate::data::quran().surahs.iter().map(|s| (text::fold(if q.tr { &s.turkish } else { &s.latin }).replace(' ', "-"), format!("{} {}", s.number, if q.tr { s.anlam } else { &s.meaning }))));
    let last = w.last().and_then(|x| crate::registry::OPTIONS.iter().find(|o| o.value && (x.strip_prefix("--") == Some(o.name) || (!o.short.is_empty() && x.strip_prefix('-') == Some(o.short)))));
    if let Some(o) = last {
        match o.name {
            "meal" => out.extend(crate::data::meals().into_iter().map(|m| (m.id, m.name))),
            "reciter" => out.extend(crate::data::reciters().iter().map(|r| (r[0].as_str().unwrap_or("").to_string(), r[1].as_str().unwrap_or("").to_string()))),
            "format" => out.extend(crate::out::FORMATS.iter().map(|f| (f.to_string(), String::new()))),
            "lang" => out.extend(["tr", "en"].map(|x| (x.to_string(), String::new()))),
            "color" => out.extend(["always", "never", "auto"].map(|x| (x.to_string(), String::new()))),
            "grade" => out.extend(["again", "hard", "good", "easy"].map(|x| (x.to_string(), String::new()))),
            "in" => surahs(&mut out),
            _ => {}
        }
    } else if part.starts_with('-') {
        let mine = c.map_or("", |c| c.options);
        out.extend(crate::registry::OPTIONS.iter().filter(|o| mine.split(' ').any(|x| x == o.name) || crate::registry::common(o.name)).map(|o| (format!("--{}", o.name), if q.tr { o.tr } else { o.en }.to_string())));
    } else if plain.is_empty() {
        out.extend(GROUPS.iter().map(|g| (g.name.to_string(), if q.tr { g.tr } else { g.en }.to_string())));
        out.extend([("help".to_string(), say("help", "yardım")), ("today".into(), say("the ayah of the day", "günün ayeti")), ("find".into(), say("which ayah is this?", "bu hangi ayet?"))]);
        if let Some(a) = q.host.borrow().state.as_ref().and_then(|s| s["alias"].as_object()) {
            out.extend(a.iter().map(|(k, v)| (k.clone(), v.as_str().unwrap_or("").to_string())));
        }
        if !part.is_empty() {
            surahs(&mut out);
        }
    } else {
        if let (Some(g), 1) = (g, plain.len()) {
            out.extend(COMMANDS.iter().filter(|c| c.group == g.name).map(|c| (c.name.to_string(), if q.tr { c.tr } else { c.en }.to_string())));
        }
        match c.map_or("", |c| c.args) {
            a if a.starts_with("ref") => surahs(&mut out),
            a if a.starts_with("rule") => out.extend(crate::ops::plan::RULES.iter().map(|r| (r.0.to_string(), if q.tr { r.2 } else { r.1 }.to_string()))),
            "id" => out.extend(crate::data::meals().into_iter().map(|m| (m.id, m.name))),
            _ => {}
        }
    }
    let key = text::fold(&part);
    let mut seen = vec![];
    out.retain(|x| (x.0.starts_with(&part) || (!key.is_empty() && text::fold(&x.0).starts_with(&key))) && !seen.contains(&x.0) && {
        seen.push(x.0.clone());
        true
    });
    Ok(json!({ "content": out.iter().map(|(a, b)| if b.is_empty() { a.clone() } else { format!("{a}\t{b}") }).collect::<Vec<_>>().join("\n") }))
}
