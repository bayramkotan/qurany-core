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
mod registry;
pub mod refs;
mod render;
mod sha256;
pub mod text;

pub use cli::Output;
pub use data::{add_meal, quran};
pub use engine::Error;
use serde_json::{json, Map, Value};

/// What the host knows and the engine cannot: the time, and a random number.
const HOST: [&str; 2] = ["now", "entropy"];

fn execute(cmd: &'static engine::Command, params: &Map<String, Value>, tr: bool) -> engine::Result {
    let q = engine::Q { cmd, params, tr };
    let mut known = cmd.args.split(' ').map(|a| a.trim_end_matches("...").trim_end_matches('?')).chain(cmd.options.split(' '));
    for k in params.keys() {
        if !HOST.contains(&k.as_str()) && !known.clone().any(|n| n == k) {
            let list = known.by_ref().filter(|n| !n.is_empty()).collect::<Vec<_>>().join(", ");
            if list.is_empty() {
                return q.err("option", format!("{} {} takes no options, \"{k}\" does not fit.", cmd.group, cmd.name), format!("{} {} seçenek almaz, \"{k}\" buraya uymuyor.", cmd.group, cmd.name));
            }
            return q.err("option", format!("{} {} does not take \"{k}\". It takes: {list}", cmd.group, cmd.name), format!("{} {} \"{k}\" almaz. Aldıkları: {list}", cmd.group, cmd.name));
        }
    }
    (cmd.run)(&q)
}

/// Runs a command by name, `"search.text"`, with its arguments and options as a JSON object.
/// `lang` (`"tr"` or `"en"`) chooses the language of names and messages. The key `""` stands for
/// the first argument, whatever its name.
pub fn run(name: &str, params: &Value) -> Result<Value, Error> {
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
            execute(c, &p, tr)
        }
        None => Err(Error { code: "command", message: format!("No command \"{name}\"."), meal: None }),
    }
}

/// The command line as a function: the text to print and the exit code.
pub fn cli(args: &[String], lang: &str, color: bool) -> Output {
    cli::run(args, lang, color, &Map::new())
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
        let o = cli::run(&args, r["lang"].as_str().unwrap_or("en"), r["color"] == true, &host);
        if let Some(m) = o.meal {
            return json!({ "error": { "code": "meal_not_loaded", "message": o.text, "meal": m } }).to_string();
        }
        return json!({ "ok": { "code": o.code, "text": o.text } }).to_string();
    }
    if let Some(m) = r.get("add_meal") {
        return match add_meal(m) {
            Ok(()) => json!({ "ok": true }),
            Err(e) => json!({ "error": { "code": "meal", "message": e } }),
        }.to_string();
    }
    let mut with = r["with"].as_object().cloned().unwrap_or_default();
    with.extend(host);
    match run(r["run"].as_str().unwrap_or(""), &Value::Object(with)) {
        Ok(v) => json!({ "ok": v }).to_string(),
        Err(e) => json!({ "error": { "code": e.code, "message": e.message, "meal": e.meal } }).to_string(),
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
