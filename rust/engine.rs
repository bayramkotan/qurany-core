//! What every command shares: its description, its arguments, its errors.
use crate::data::{self, quran, Meal, MealInfo, Missing};
use crate::refs::{self, Spans};
use crate::text;
use serde_json::{json, Map, Value};
use std::cell::RefCell;
use std::sync::Arc;

pub type Result<T = Value> = std::result::Result<T, Error>;

#[derive(Debug, Clone)]
pub struct Error {
    pub code: &'static str,
    pub message: String,
    /// The translation to hand over, for `meal_not_loaded`.
    pub meal: Option<String>,
}

pub struct Command {
    pub group: &'static str,
    pub name: &'static str,
    /// `ref...` takes all remaining words, `n?` may be left out.
    pub args: &'static str,
    pub options: &'static str,
    pub en: &'static str,
    pub tr: &'static str,
    pub example: &'static str,
    pub run: fn(&Q) -> Result,
}

/// What the program around the engine brings along, and what it has to do afterwards.
/// The engine itself touches no file, no network and no screen.
#[derive(Default, Debug, Clone)]
pub struct Host {
    /// `linux`, `macos`, `windows` or empty.
    pub os: String,
    /// Columns of the terminal; 0 when there is none.
    pub width: usize,
    /// The folder with the reader's records, only to be able to name it.
    pub home: String,
    /// The reader's records: bookmarks, notes, plans, settings. `None` when nothing can be kept.
    pub state: Option<Value>,
    /// Text that came in through a pipe; stands wherever `-` is written.
    pub stdin: Option<String>,
    /// How the program came here: `pip`, `npm`, `cargo` or empty.
    pub via: String,
    /// The command that brings a newer version, where the host knows one.
    pub upgrade: Vec<String>,
    /// What `fetch` brought.
    pub fetched: Option<String>,

    /// The records have changed and must be kept.
    pub changed: bool,
    /// Files to write: path and content. Paths beginning with `~qurany/` lie in the reader's folder.
    pub write: Vec<(String, String)>,
    /// Programs to try, the first that exists is run.
    pub run: Vec<Vec<String>>,
    /// Text for that program.
    pub feed: Option<String>,
    /// An address to download; the same question is asked again with the text in `fetched`.
    pub fetch: Option<String>,
    /// Ask the reader for a line and answer with it: `prompt` and `session`.
    pub ask: Option<Value>,
    /// Stay and answer: `{"http": port}` or `{"mcp": true}`.
    pub serve: Option<Value>,
}

impl Host {
    pub fn config(&self, key: &str) -> Option<String> {
        self.state.as_ref()?["config"][key].as_str().map(String::from)
    }
}

/// One question to the engine.
pub struct Q<'a> {
    pub cmd: &'static Command,
    pub params: &'a Map<String, Value>,
    pub tr: bool,
    pub host: &'a RefCell<Host>,
}

impl Q<'_> {
    /// The reader's records.
    pub fn state(&self) -> Result {
        match &self.host.borrow().state {
            Some(s) => Ok(s.clone()),
            None => self.err("state", "This command keeps records, and there is no place to keep them here.", "Bu komut kayıt tutar, burada kayıt tutacak yer yok."),
        }
    }
    pub fn keep(&self, s: Value) {
        let mut h = self.host.borrow_mut();
        h.state = Some(s);
        h.changed = true;
    }
    /// Today, as days since 1970.
    pub fn today(&self) -> i64 {
        (self.now() / 86400) as i64
    }
    pub fn say(&self, en: &str, tr: &str) -> String {
        if self.tr { tr } else { en }.to_string()
    }
    pub fn err<T>(&self, code: &'static str, en: impl AsRef<str>, tr: impl AsRef<str>) -> Result<T> {
        Err(Error { code, message: self.say(en.as_ref(), tr.as_ref()), meal: None })
    }
    pub fn get(&self, k: &str) -> Option<String> {
        match self.params.get(k)? {
            Value::Null | Value::Bool(false) => None,
            Value::String(s) if s.trim().is_empty() => None,
            Value::String(s) => Some(s.trim().to_string()),
            Value::Array(a) => Some(a.iter().map(|v| v.as_str().map_or(v.to_string(), str::to_string)).collect::<Vec<_>>().join(",")),
            v => Some(v.to_string()),
        }
    }
    pub fn need(&self, k: &str) -> Result<String> {
        match self.get(k) {
            Some(s) => Ok(s),
            None => self.err("missing", format!("{k} is missing. Example: qn {}", self.cmd.example), format!("{k} eksik. Örnek: qn {}", self.cmd.example)),
        }
    }
    pub fn flag(&self, k: &str) -> bool {
        self.get(k).is_some_and(|v| v != "false" && v != "0")
    }
    pub fn num(&self, k: &str) -> Result<Option<usize>> {
        let Some(s) = self.get(k) else { return Ok(None) };
        match s.parse() {
            Ok(n) => Ok(Some(n)),
            Err(_) => self.err("number", format!("{k} must be a whole number, not \"{s}\"."), format!("{k} tam sayı olmalı, \"{s}\" değil.")),
        }
    }
    /// A number between `lo` and `hi`.
    pub fn within(&self, k: &str, default: Option<usize>, lo: usize, hi: usize) -> Result<usize> {
        let n = match (self.num(k)?, default) {
            (Some(n), _) => n,
            (None, Some(d)) => d,
            (None, None) => return self.need(k).map(|_| 0),
        };
        if n < lo || n > hi {
            return self.err("range", format!("{k} must be between {lo} and {hi}."), format!("{k} {lo} ile {hi} arasında olmalı."));
        }
        Ok(n)
    }
    /// How many results to show; 0 means all.
    pub fn limit(&self, default: usize) -> Result<usize> {
        let mine = self.host.borrow().config("limit").and_then(|n| n.parse().ok());
        Ok(match self.num("limit")?.or(mine).unwrap_or(default) {
            0 => usize::MAX,
            n => n,
        })
    }
    pub fn parse(&self, s: &str) -> Result<Spans> {
        let s = &if s.contains('@') { self.unfold(s)? } else { s.to_string() };
        refs::parse(s).or_else(|e| {
            let p = &e.part;
            match (e.range, e.near) {
                (Some((a, b)), _) => self.err("ref", format!("\"{p}\" does not exist: the number goes from {a} to {b}."), format!("\"{p}\" yok: sayı {a} ile {b} arasında olmalı.")),
                (_, Some(n)) => self.err("ref", format!("No surah is called \"{p}\". Did you mean {n}?"), format!("\"{p}\" adında sure yok. {n} mi demek istedin?")),
                _ => self.err("ref", format!("\"{p}\" is not a reference. Write 2:255, yasin 1-12, juz 30 or page 50."), format!("\"{p}\" bir ayet yeri değil. 2:255, yasin 1-12, cüz 30 ya da sayfa 50 gibi yaz.")),
            }
        })
    }
    /// `@bookmarks`, `@last` and the reader's own collections stand for the ayahs in them.
    fn unfold(&self, s: &str) -> Result<String> {
        let state = self.state()?;
        let mut out = vec![];
        for p in s.split(',').map(str::trim) {
            let Some(name) = p.strip_prefix('@') else {
                out.push(p.to_string());
                continue;
            };
            let refs: Vec<String> = match text::fold(name).as_str() {
                "bookmarks" | "yerimleri" | "yerimi" => state["bookmarks"].as_array().into_iter().flatten().filter_map(|b| b["ref"].as_str().map(String::from)).collect(),
                "last" | "son" => state["place"]["ref"].as_str().map(String::from).into_iter().collect(),
                n => state["collections"][n].as_array().into_iter().flatten().filter_map(|r| r.as_str().map(String::from)).collect(),
            };
            if refs.is_empty() {
                return self.err("ref", format!("There is nothing in @{name}. See: qn collection list"), format!("@{name} içinde bir şey yok. Hepsi: qn collection list"));
            }
            out.extend(refs);
        }
        Ok(out.join(","))
    }
    pub fn spans(&self) -> Result<Spans> {
        self.parse(&self.need("ref")?)
    }
    /// All ayahs of `ref`.
    pub fn ayahs(&self) -> Result<Vec<usize>> {
        Ok(self.spans()?.into_iter().flat_map(|(a, b)| a..=b).collect())
    }
    pub fn first(&self) -> Result<usize> {
        Ok(self.spans()?[0].0)
    }
    pub fn surah(&self) -> Result<&'static data::Surah> {
        Ok(quran().surah_of(self.first()?))
    }
    /// `--in`, or the whole Qur'an; each ayah once, in order.
    pub fn scope(&self) -> Result<Vec<usize>> {
        let mut v: Vec<usize> = match self.get("in") {
            Some(s) => self.parse(&s)?.into_iter().flat_map(|(a, b)| a..=b).collect(),
            None => (0..data::AYAHS).collect(),
        };
        v.sort_unstable();
        v.dedup();
        Ok(v)
    }
    /// `--meal`: ids or languages joined with commas, `none`, `all`, or what suits the interface language.
    pub fn meals(&self) -> Result<Vec<(MealInfo, Arc<Meal>)>> {
        let asked = self.get("meal").or_else(|| self.host.borrow().config("meal")).unwrap_or_else(|| if self.tr { "tr-ozek" } else { "en-rwwad" }.into());
        let shelf = data::meals();
        let mut out: Vec<(MealInfo, Arc<Meal>)> = vec![];
        for a in asked.split(',').map(|a| a.trim().to_lowercase()).filter(|a| !a.is_empty() && a != "none" && a != "yok") {
            let found: Vec<&MealInfo> = match shelf.iter().find(|m| m.id.eq_ignore_ascii_case(&a)) {
                Some(m) => vec![m],
                None if a == "all" || a == "hepsi" => shelf.iter().collect(),
                None => shelf.iter().filter(|m| m.lang == a).collect(),
            };
            if found.is_empty() {
                return self.err("meal", format!("No translation \"{a}\". `qn meal list` shows them all."), format!("\"{a}\" diye bir meal yok. Hepsi: `qn meal list`"));
            }
            for m in found {
                if !out.iter().any(|(o, _)| o.id == m.id) {
                    out.push((m.clone(), self.open(&m.id)?));
                }
            }
        }
        Ok(out)
    }
    pub fn open(&self, id: &str) -> Result<Arc<Meal>> {
        data::meal(id).or_else(|e| match e {
            Missing::Unknown => self.err("meal", format!("No translation \"{id}\"."), format!("\"{id}\" diye bir meal yok.")),
            Missing::NotLoaded => Err(Error { code: "meal_not_loaded", message: format!("{id}: not loaded"), meal: Some(id.into()) }),
        })
    }
    pub fn surah_name(&self, n: usize) -> &'static str {
        let s = &quran().surahs[n - 1];
        if self.tr { &s.turkish } else { &s.latin }
    }
    /// Seconds since 1970, handed over by the host where there is no clock.
    pub fn now(&self) -> u64 {
        if let Some(n) = self.params.get("now").and_then(Value::as_u64) {
            return n;
        }
        #[cfg(not(target_arch = "wasm32"))]
        return std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        #[cfg(target_arch = "wasm32")]
        0
    }
    pub fn rng(&self) -> Result<Rng> {
        let seed = self.num("seed")?.map(|n| n as u64);
        #[cfg(not(target_arch = "wasm32"))]
        let fresh = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_micros() as u64);
        #[cfg(target_arch = "wasm32")]
        let fresh = self.params.get("entropy").and_then(Value::as_u64).unwrap_or_else(|| self.now());
        Ok(self.rng_of(seed.unwrap_or(fresh % 1_000_000)))
    }
    pub fn rng_of(&self, seed: u64) -> Rng {
        Rng { seed, state: seed }
    }
    /// An ayah with its translations, as every command returns it.
    pub fn ayah(&self, i: usize, meals: &[(MealInfo, Arc<Meal>)]) -> Value {
        let a = &quran().ayahs[i];
        let mut v = json!({ "ref": quran().reference(i), "surah": a.surah, "ayah": a.number, "name": self.surah_name(a.surah), "text": a.text });
        if let Some(b) = a.basmala {
            v["basmala"] = json!(b);
        }
        if !meals.is_empty() {
            v["meals"] = meals.iter().map(|(m, t)| {
                let mut e = json!({ "id": m.id, "name": m.name, "text": t.text[i] });
                if let Some(n) = t.notes.get(&i).filter(|_| self.flag("notes")) {
                    e["notes"] = json!(n);
                }
                e
            }).collect();
        }
        v
    }
    pub fn list(&self, ids: impl IntoIterator<Item = usize>) -> Result {
        let meals = self.meals()?;
        Ok(json!({ "ayahs": ids.into_iter().map(|i| self.ayah(i, &meals)).collect::<Vec<_>>() }))
    }
}

pub struct Rng {
    pub seed: u64,
    state: u64,
}

impl Rng {
    pub fn below(&mut self, n: usize) -> usize {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        ((z ^ (z >> 31)) % n.max(1) as u64) as usize
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            v.swap(i, self.below(i + 1));
        }
    }
}

/// The value itself, or an error that names the closest one.
pub fn closest<'a>(s: &str, all: impl Iterator<Item = &'a str>) -> Option<&'a str> {
    all.map(|a| (crate::text::distance(a, s), a)).min().filter(|(d, a)| *d <= 2 && *d < a.len().min(s.len())).map(|(_, a)| a)
}
