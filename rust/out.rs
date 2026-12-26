//! One answer in many forms, and the options that narrow and order it.
use crate::engine::{Result, Q};
use crate::render::Look;
use crate::text;
use serde_json::{json, Map, Value};
use std::cmp::Ordering;

pub const FORMATS: [&str; 11] = ["text", "json", "jsonl", "csv", "tsv", "md", "yaml", "html", "refs", "count", "plain"];
/// Options every command that answers with a list takes.
pub const SHAPE: [&str; 4] = ["where", "sort", "desc", "fields"];

/// The list inside an answer.
fn list_key(v: &Value) -> Option<String> {
    v.as_object()?.iter().find(|(k, v)| *k != "legend" && v.as_array().is_some_and(|a| a.first().is_some_and(Value::is_object))).map(|(k, _)| k.clone())
}
/// `surah` or, in Turkish, `sure`: the key the reader means.
fn field(q: &Q, row: &Map<String, Value>, name: &str) -> Result<String> {
    let look = Look { tr: q.tr, color: false, answer: false };
    let f = text::fold(name);
    match row.keys().find(|k| **k == name || text::fold(k) == f).or_else(|| row.keys().find(|k| text::fold(&look.label(k)) == f)) {
        Some(k) => Ok(k.clone()),
        None => {
            let all = row.keys().map(|k| look.label(k)).collect::<Vec<_>>().join(", ");
            q.err("field", format!("There is no \"{name}\" in these results. There are: {all}"), format!("Bu sonuçlarda \"{name}\" yok. Olanlar: {all}"))
        }
    }
}
fn written(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        Value::Array(a) => a.iter().map(written).collect::<Vec<_>>().join(", "),
        v => v.to_string(),
    }
}
fn order(a: &Value, b: &Value) -> Ordering {
    match (written(a).parse::<f64>(), written(b).parse::<f64>()) {
        (Ok(x), Ok(y)) => x.total_cmp(&y),
        _ => match (crate::refs::parse(&written(a)), crate::refs::parse(&written(b))) {
            // 2:9 comes before 2:10
            (Ok(x), Ok(y)) if written(a).contains(':') => x.cmp(&y),
            _ => text::fold(&written(a)).cmp(&text::fold(&written(b))),
        },
    }
}
fn holds(v: &Value, op: &str, want: &str) -> bool {
    let w = json!(want);
    let yes = matches!(text::fold(want).as_str(), "yes" | "evet" | "true");
    match (op, v) {
        ("=", Value::Bool(b)) => *b == yes,
        ("!=", Value::Bool(b)) => *b != yes,
        ("=", _) => order(v, &w) == Ordering::Equal,
        ("!=", _) => order(v, &w) != Ordering::Equal,
        ("~", _) => text::fold(&written(v)).contains(&text::fold(want)),
        (">", _) => order(v, &w) == Ordering::Greater,
        ("<", _) => order(v, &w) == Ordering::Less,
        (">=", _) => order(v, &w) != Ordering::Less,
        _ => order(v, &w) != Ordering::Greater,
    }
}

/// Applies `--where`, `--sort`, `--desc` and `--fields`, then the limit.
pub fn shape(q: &Q, mut v: Value, limit: Option<usize>) -> Result {
    if limit.is_none() && !SHAPE.iter().any(|k| q.get(k).is_some()) {
        return Ok(v);
    }
    let Some(key) = list_key(&v) else { return Ok(v) };
    let mut rows = v[&key].as_array().cloned().unwrap_or_default();
    let first = rows[0].as_object().unwrap().clone();
    if let Some(w) = q.get("where") {
        for c in w.split(',').map(str::trim).filter(|c| !c.is_empty()) {
            let Some(op) = [">=", "<=", "!=", "=", ">", "<", "~"].into_iter().filter(|o| c.contains(o)).min_by_key(|o| (c.find(o), std::cmp::Reverse(o.len()))) else {
                return q.err("where", format!("\"{c}\" is not a condition. Write: ayahs>100, name~nur"), format!("\"{c}\" bir koşul değil. Şöyle yaz: ayet>100, ad~nur"));
            };
            let (name, want) = c.split_once(op).unwrap();
            let k = field(q, &first, name.trim())?;
            rows.retain(|r| holds(&r[&k], op, want.trim()));
        }
    }
    if let Some(s) = q.get("sort") {
        for name in s.split(',').rev().map(str::trim) {
            let k = field(q, &first, name)?;
            rows.sort_by(|a, b| order(&a[&k], &b[&k]));
        }
    }
    if q.flag("desc") {
        rows.reverse();
    }
    let total = rows.len();
    rows.truncate(limit.filter(|n| *n > 0).unwrap_or(usize::MAX));
    if let Some(f) = q.get("fields") {
        let keys: Vec<String> = f.split(',').map(|n| field(q, &first, n.trim())).collect::<Result<_>>()?;
        rows = rows.into_iter().map(|mut r| Value::Object(keys.iter().map(|k| (k.clone(), r[k].take())).collect())).collect();
    }
    if v.get("count").is_some() {
        v["count"] = json!(rows.len());
    }
    if q.get("where").is_some() {
        v["found"] = json!(total);
    }
    v[&key] = json!(rows);
    Ok(v)
}

/// Rows with plain cells: the translations of an ayah become columns of their own.
fn flat(v: &Value) -> Vec<Map<String, Value>> {
    let rows = match list_key(v) {
        Some(k) => v[&k].as_array().cloned().unwrap_or_default(),
        None if v.as_object().is_some_and(|o| o.values().any(|x| x.as_array().is_some_and(Vec::is_empty))) => vec![],
        None => vec![v.clone()],
    };
    rows.into_iter().filter_map(|r| {
        let mut out = Map::new();
        for (k, x) in r.as_object()? {
            match (k.as_str(), x) {
                ("hits" | "tajweed", _) => {}
                ("meals", Value::Array(a)) if a.iter().all(|m| m["text"].is_string()) => a.iter().for_each(|m| {
                    out.insert(written(&m["id"]), m["text"].clone());
                    if m["notes"].is_string() {
                        out.insert(format!("{}_notes", written(&m["id"])), m["notes"].clone());
                    }
                }),
                (_, Value::Object(_)) => {
                    out.insert(k.clone(), json!(x.to_string()));
                }
                _ => {
                    out.insert(k.clone(), x.clone());
                }
            }
        }
        Some(out)
    }).collect()
}
fn heads(rows: &[Map<String, Value>]) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    for k in rows.iter().flat_map(Map::keys) {
        if !v.contains(k) {
            v.push(k.clone());
        }
    }
    v
}

pub fn yaml(v: &Value, deep: usize) -> String {
    let pad = "  ".repeat(deep);
    let leaf = |v: &Value| match v {
        // JSON strings are valid YAML
        Value::String(_) => v.to_string(),
        Value::Array(a) if a.is_empty() => "[]".into(),
        Value::Object(o) if o.is_empty() => "{}".into(),
        v => v.to_string(),
    };
    let nested = |v: &Value| matches!(v, Value::Array(a) if !a.is_empty()) || matches!(v, Value::Object(o) if !o.is_empty());
    match v {
        Value::Object(o) => o.iter().map(|(k, x)| if nested(x) { format!("{pad}{k}:\n{}", yaml(x, deep + 1)) } else { format!("{pad}{k}: {}\n", leaf(x)) }).collect(),
        Value::Array(a) => a.iter().map(|x| if nested(x) { format!("{pad}-{}", &yaml(x, deep + 1)[pad.len() + 1..]) } else { format!("{pad}- {}\n", leaf(x)) }).collect(),
        v => format!("{pad}{}\n", leaf(v)),
    }
}

pub fn format(v: &Value, how: &str, look: &Look) -> String {
    if let (Some(s), false) = (v["content"].as_str(), matches!(how, "json" | "jsonl" | "yaml")) {
        return s.to_string();
    }
    let rows = flat(v);
    let keys = heads(&rows);
    let cell = |r: &Map<String, Value>, k: &str| r.get(k).map_or(String::new(), written);
    let table = |sep: &str, esc: &dyn Fn(String) -> String| -> String {
        std::iter::once(keys.join(sep)).chain(rows.iter().map(|r| keys.iter().map(|k| esc(cell(r, k))).collect::<Vec<_>>().join(sep))).collect::<Vec<_>>().join("\n")
    };
    match how {
        "json" => serde_json::to_string_pretty(v).unwrap(),
        "jsonl" => rows.iter().map(|r| Value::Object(r.clone()).to_string()).collect::<Vec<_>>().join("\n"),
        "yaml" => yaml(v, 0).trim_end().to_string(),
        "csv" => table(",", &|s| if s.contains([',', '"', '\n']) { format!("\"{}\"", s.replace('"', "\"\"")) } else { s }),
        "tsv" => table("\t", &|s| s.replace(['\t', '\n'], " ")),
        "md" => {
            let esc = |s: String| s.trim().replace('|', "\\|").replace('\n', " ");
            let line = |c: Vec<String>| format!("| {} |", c.join(" | "));
            [line(keys.iter().map(|k| look.label(k)).collect()), line(vec!["---".into(); keys.len()])].into_iter().chain(rows.iter().map(|r| line(keys.iter().map(|k| esc(cell(r, k))).collect()))).collect::<Vec<_>>().join("\n")
        }
        "html" => {
            let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
            let head: String = keys.iter().map(|k| format!("<th>{}</th>", esc(&look.label(k)))).collect();
            let body: String = rows.iter().map(|r| format!("<tr>{}</tr>\n", keys.iter().map(|k| format!("<td dir=\"auto\">{}</td>", esc(&cell(r, k)))).collect::<String>())).collect();
            format!("<table>\n<tr>{head}</tr>\n{body}</table>")
        }
        "refs" => {
            if let Some(a) = v["refs"].as_array() {
                return a.iter().map(written).collect::<Vec<_>>().join(", ");
            }
            rows.iter().map(|r| if r.contains_key("ref") { cell(r, "ref") } else if r.contains_key("from") && r.contains_key("to") { let (a, b) = (cell(r, "from"), cell(r, "to")); if a == b { a } else { format!("{a}-{b}") } } else if r.contains_key("at") { cell(r, "at").rsplit_once(':').map_or(String::new(), |x| x.0.to_string()) } else { cell(r, "surah") }).filter(|s| !s.is_empty()).collect::<Vec<_>>().join(", ")
        }
        "count" => v["refs"].as_array().map_or(rows.len(), Vec::len).to_string(),
        // the cells alone, one row to a line
        "plain" => rows.iter().map(|r| keys.iter().map(|k| cell(r, k)).filter(|s| !s.is_empty()).collect::<Vec<_>>().join("  ").replace('\n', " ")).collect::<Vec<_>>().join("\n"),
        _ => look.answer(v),
    }
}

/// `{ref} {text}` filled in for every row; `{meal}` is the first translation, `{n}` the number of the row.
pub fn fill(v: &Value, template: &str) -> String {
    let template = template.replace("\\n", "\n").replace("\\t", "\t");
    flat(v).iter().enumerate().map(|(i, r)| {
        let mut out = template.clone();
        let known = ["ref", "surah", "ayah", "name", "text", "basmala"];
        if let Some((_, m)) = r.iter().find(|(k, _)| !known.contains(&k.as_str()) && k.contains('-')) {
            out = out.replace("{meal}", written(m).trim());
        }
        out = out.replace("{n}", &(i + 1).to_string());
        for (k, x) in r {
            out = out.replace(&format!("{{{k}}}"), written(x).trim());
        }
        out
    }).collect::<Vec<_>>().join("\n")
}
