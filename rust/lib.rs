//! The Qur'an as a library.
//!
//! Everything the `qn` command does is here too, by the same names:
//!
//! ```
//! use serde_json::json;
//! let v = qurany::run("ayah.show", &json!({ "ref": "112", "meal": "en-rwwad" })).unwrap();
//! assert_eq!(v["ayahs"].as_array().unwrap().len(), 4);
//! ```
//!
//! or directly on the text:
//!
//! ```
//! let q = qurany::quran();
//! let (first, last) = qurany::refs::parse("yasin").ok().unwrap()[0];
//! assert_eq!(q.ayahs[first..=last].len(), 83);
//! ```
mod cli;
pub mod data;
mod engine;
mod ops;
mod out;
pub mod packs;
mod registry;
pub mod refs;
mod render;
mod serve;
mod session;
mod sha1;
mod sha256;
pub mod text;

pub use cli::Output;
pub use data::quran;
pub use engine::{Error, Host};
use serde_json::{json, Map, Value};
use std::cell::RefCell;

/// What the host knows and the engine cannot: the time, and a random number.
pub(crate) const HOST: [&str; 2] = ["now", "entropy"];

fn execute(cmd: &'static engine::Command, params: &Map<String, Value>, tr: bool, host: &RefCell<Host>) -> engine::Result {
    let q = engine::Q { cmd, params, tr, host };
    let mut known = cmd.args.split(' ').map(|a| a.trim_end_matches("...").trim_end_matches('?')).chain(cmd.options.split(' '));
    for k in params.keys() {
        if !HOST.contains(&k.as_str()) && !out::SHAPE.contains(&k.as_str()) && k != "limit" && !known.clone().any(|n| n == k) {
            let list = known.by_ref().filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
            if list.is_empty() {
                return q.err("option", format!("{} {} takes no options, \"{k}\" does not fit.", cmd.group, cmd.name), format!("{} {} seçenek almaz, \"{k}\" buraya uymuyor.", cmd.group, cmd.name));
            }
            return q.err("option", format!("{} {} does not take \"{k}\". It takes: {list}", cmd.group, cmd.name), format!("{} {} \"{k}\" almaz. Aldıkları: {list}", cmd.group, cmd.name));
        }
    }
    let own_limit = cmd.options.split(' ').any(|o| o == "limit");
    if !own_limit && params.contains_key("limit") {
        // every list can be cut, also where the command itself has no limit
        let limit = q.num("limit")?;
        return out::shape(&q, (cmd.run)(&q)?, limit);
    }
    let narrowed = ["where", "sort"].iter().any(|k| q.get(k).is_some());
    if narrowed && own_limit {
        // the limit must not cut before the rows are chosen
        let limit = q.num("limit")?;
        let mut all = params.clone();
        all.insert("limit".into(), json!(0));
        let v = (cmd.run)(&engine::Q { cmd, params: &all, tr, host })?;
        return out::shape(&q, v, limit);
    }
    out::shape(&q, (cmd.run)(&q)?, None)
}

/// Runs a command by name, `"search.text"`, with its arguments and options as a JSON object.
/// `lang` (`"tr"` or `"en"`) chooses the language of names and messages. The key `""` stands for
/// the first argument, whatever its name.
pub fn run(name: &str, params: &Value) -> Result<Value, Error> {
    run_with(name, params, &mut Host::default())
}

/// `run` for commands that keep records or ask something of the program around them, see [`Host`].
pub fn run_with(name: &str, params: &Value, host: &mut Host) -> Result<Value, Error> {
    let cell = RefCell::new(std::mem::take(host));
    let answer = named(name, params, &cell);
    *host = cell.into_inner();
    answer
}

fn named(name: &str, params: &Value, host: &RefCell<Host>) -> Result<Value, Error> {
    let mut p = params.as_object().cloned().unwrap_or_default();
    let tr = p.remove("lang").is_some_and(|l| l == "tr");
    let (g, n) = name.split_once('.').unwrap_or((name, ""));
    let cmd = cli::group(g).and_then(|g| cli::find(g.name, if n.is_empty() { g.default } else { n }));
    match cmd {
        Some(c) => {
            if let Some(v) = p.remove("").filter(|v| !v.is_null()) {
                let first = c.args.split(' ').next().unwrap_or("").trim_end_matches("...").trim_end_matches('?');
                p.insert(first.to_string(), v);
            }
            execute(c, &p, tr, host)
        }
        None => Err(Error { code: "command", message: format!("No command \"{name}\"."), meal: None }),
    }
}

/// The command line as a function: the text to print and the exit code.
pub fn cli(args: &[String], lang: &str, color: bool) -> Output {
    cli::run(args, lang, color, &Map::new(), &mut Host::default())
}

/// `cli` for a program that keeps the reader's records and carries out what is asked of it.
pub fn cli_with(args: &[String], lang: &str, color: bool, host: &mut Host) -> Output {
    cli::run(args, lang, color, &Map::new(), host)
}

/// Goes on with a conversation: `session` from [`Host::ask`] and the line the reader typed.
pub fn reply(session: &Value, line: Option<&str>, lang: &str, color: bool, host: &mut Host) -> Output {
    cli::reply(session, line, lang, color, &Map::new(), host)
}

/// One request to the server started by `serve http`: `{"status", "type", "body"}`, or `{"meal"}` when a translation must be loaded first.
pub fn http(target: &str) -> Value {
    serve::request(target, &Map::new())
}

/// One line to the server started by `serve mcp`: `{"line"}`, or `{"meal"}`.
pub fn mcp(line: &str) -> Value {
    serve::mcp_line(line, &Map::new())
}

fn host_of(r: &Value) -> Host {
    let s = |k: &str| r[k].as_str().map(String::from);
    let state = r["state"].is_object().then(|| r["state"].clone());
    if let Some(s) = &state {
        s["meals"].as_array().into_iter().flatten().for_each(data::register);
    }
    Host { os: s("os").unwrap_or_default(), home: s("home").unwrap_or_default(), via: s("via").unwrap_or_default(), upgrade: r["upgrade"].as_array().into_iter().flatten().filter_map(|a| a.as_str().map(String::from)).collect(), width: r["width"].as_u64().unwrap_or(0) as usize, state, stdin: s("stdin"), fetched: s("fetched"), ..Host::default() }
}
/// What the host has to do, beside the answer.
fn tasks(mut v: Value, h: Host) -> String {
    let o = v.as_object_mut().unwrap();
    if h.changed {
        o.insert("save".into(), h.state.unwrap_or_default());
    }
    for (k, x) in [("write", json!(h.write)), ("run", json!(h.run)), ("feed", json!(h.feed)), ("fetch", json!(h.fetch)), ("ask", json!(h.ask)), ("serve", json!(h.serve))] {
        if !x.is_null() && x != json!([]) {
            o.insert(k.into(), x);
        }
    }
    v.to_string()
}

/// Adds a translation of one's own: `id`, `lang`, `name` and `text`, 6236 strings in mushaf order.
/// The files the host keeps for roots and other readings go in by the same door.
pub fn add_meal(m: &Value) -> Result<(), String> {
    packs::open(m).unwrap_or_else(|| data::add_meal(m))
}

/// One JSON request, one JSON answer; the door for other languages.
/// `{"run": "ayah.show", "with": {"ref": "1"}}`, `{"cli": ["2:255"], "lang": "tr", "color": false}` or `{"add_meal": {...}}`.
/// The answer is `{"ok": ...}` or `{"error": {"code", "message"}}`.
pub fn call(request: &str) -> String {
    let r: Value = match serde_json::from_str(request) {
        Ok(v) => v,
        Err(e) => return json!({ "error": { "code": "json", "message": e.to_string() } }).to_string(),
    };
    let host: Map<String, Value> = HOST.iter().filter_map(|k| Some((k.to_string(), r.get(*k)?.clone()))).collect();
    if let Some(args) = r["cli"].as_array() {
        let args: Vec<String> = args.iter().filter_map(|a| a.as_str().map(String::from)).collect();
        let (lang, color, mut h) = (r["lang"].as_str().unwrap_or("en"), r["color"] == true, host_of(&r));
        let o = match r["session"].is_object() {
            true => cli::reply(&r["session"], r["reply"].as_str(), lang, color, &host, &mut h),
            false => cli::run(&args, lang, color, &host, &mut h),
        };
        if let Some(m) = o.meal {
            return json!({ "error": { "code": "meal_not_loaded", "message": o.text, "meal": m } }).to_string();
        }
        return tasks(json!({ "ok": { "code": o.code, "text": o.text } }), h);
    }
    if let Some(t) = r["http"].as_str() {
        return json!({ "ok": serve::request(t, &host) }).to_string();
    }
    if let Some(l) = r["mcp"].as_str() {
        return json!({ "ok": serve::mcp_line(l, &host) }).to_string();
    }
    if let Some(m) = r.get("add_meal") {
        return match add_meal(m) {
            Ok(()) => json!({ "ok": true }),
            Err(e) => json!({ "error": { "code": "meal", "message": e } }),
        }.to_string();
    }
    let mut with = r["with"].as_object().cloned().unwrap_or_default();
    with.extend(host);
    let mut h = host_of(&r);
    match run_with(r["run"].as_str().unwrap_or(""), &Value::Object(with), &mut h) {
        Ok(v) => tasks(json!({ "ok": v }), h),
        Err(e) => json!({ "error": { "code": e.code, "message": e.message, "meal": e.meal } }).to_string(),
    }
}

/// The door for C, Dart, Swift, Kotlin ...: see `include/qurany.h`.
#[cfg(not(target_arch = "wasm32"))]
mod c {
    use std::ffi::{c_char, CStr, CString};

    /// Takes one JSON request, returns the JSON answer. Give the answer back with `qurany_free`.
    ///
    /// # Safety
    /// `request` must be a text that ends with a zero byte, or null.
    #[no_mangle]
    pub unsafe extern "C" fn qurany_call(request: *const c_char) -> *mut c_char {
        let request = if request.is_null() { String::new() } else { CStr::from_ptr(request).to_string_lossy().into_owned() };
        // a panic must not cross into C
        let answer = std::panic::catch_unwind(|| crate::call(&request)).unwrap_or_else(|_| r#"{"error":{"code":"internal","message":"internal error"}}"#.into());
        CString::new(answer).map_or(std::ptr::null_mut(), CString::into_raw)
    }

    /// # Safety
    /// `answer` must come from `qurany_call` and be freed once.
    #[no_mangle]
    pub unsafe extern "C" fn qurany_free(answer: *mut c_char) {
        if !answer.is_null() {
            drop(CString::from_raw(answer));
        }
    }
}

#[cfg(feature = "python")]
mod python {
    use pyo3::prelude::*;

    /// Send one JSON request to the engine and get the JSON answer.
    #[pyfunction]
    fn call(py: Python<'_>, request: &str) -> String {
        py.detach(|| crate::call(request))
    }

    #[pymodule]
    fn _engine(m: &Bound<'_, PyModule>) -> PyResult<()> {
        m.add_function(wrap_pyfunction!(call, m)?)
    }
}

#[cfg(target_arch = "wasm32")]
mod wasm {
    fn layout(len: usize) -> std::alloc::Layout {
        std::alloc::Layout::from_size_align(len.max(1), 4).unwrap()
    }

    #[no_mangle]
    pub extern "C" fn qn_alloc(len: usize) -> *mut u8 {
        unsafe { std::alloc::alloc(layout(len)) }
    }

    /// # Safety
    /// `ptr` must come from `qn_alloc` or `qn_call` with the same length.
    #[no_mangle]
    pub unsafe extern "C" fn qn_free(ptr: *mut u8, len: usize) {
        std::alloc::dealloc(ptr, layout(len));
    }

    /// The answer begins with its length in four bytes.
    ///
    /// # Safety
    /// `ptr` must point to `len` readable bytes.
    #[no_mangle]
    pub unsafe extern "C" fn qn_call(ptr: *const u8, len: usize) -> *mut u8 {
        let request = String::from_utf8_lossy(std::slice::from_raw_parts(ptr, len)).into_owned();
        let answer = crate::call(&request);
        let out = qn_alloc(answer.len() + 4);
        std::ptr::copy_nonoverlapping((answer.len() as u32).to_le_bytes().as_ptr(), out, 4);
        std::ptr::copy_nonoverlapping(answer.as_ptr(), out.add(4), answer.len());
        out
    }

    /// Takes a packed translation: `id` bytes, then the file. Returns 1 when it was accepted.
    ///
    /// # Safety
    /// `ptr` must point to `id + len` readable bytes.
    #[no_mangle]
    pub unsafe extern "C" fn qn_meal(ptr: *const u8, id: usize, len: usize) -> u32 {
        let name = String::from_utf8_lossy(std::slice::from_raw_parts(ptr, id)).into_owned();
        u32::from(crate::data::load_packed(&name, std::slice::from_raw_parts(ptr.add(id), len)).is_ok())
    }
}
