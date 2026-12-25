//! Turns an answer into text for the terminal.
use crate::ops::plan::RULES;
use crate::text::{cut, is_harakat};
use serde_json::{Map, Value};

pub struct Look {
    pub tr: bool,
    pub color: bool,
    pub answer: bool,
}

const LABELS: &[(&str, &str)] = &[
    ("about", "açıklama"), ("after", "ardında"), ("again", "cevap için"), ("answer", "cevap"), ("arabic", "Arapça"), ("at", "yer"), ("ayah", "ayet"), ("ayahs", "ayet"), ("ayahs_left", "kalan ayet"),
    ("ayahs_read", "okunan ayet"), ("ayahs_with_notes", "dipnotlu ayet"), ("before", "önünde"), ("code", "kod"), ("command", "komut"), ("commands", "komut"), ("compared", "karşılaştırılan"), ("correct", "doğru"), ("count", "adet"),
    ("date", "tarih"), ("day", "gün"), ("days", "gün"), ("different_words", "farklı kelime"), ("ends", "biter"), ("examples", "örnekler"), ("expected", "beklenen"), ("first", "ilk"), ("form", "biçim"), ("found", "bulundu"),
    ("from", "baş"), ("groups", "grup"), ("hits", "geçiş"), ("hizb", "hizb"), ("home", "adres"), ("id", "no"), ("ids", "no"), ("intact", "değişmemiş"), ("juz", "cüz"), ("lang", "dil"), ("last", "son"), ("latin", "Latin"),
    ("letter", "harf"), ("letters", "harf"), ("letters_per_word", "kelime başına harf"), ("licence", "lisans"), ("likeness", "benzerlik"), ("manzil", "menzil"), ("matched", "eşleşen"), ("meal", "meal"), ("meals", "mealler"),
    ("meaning", "anlam"), ("name", "ad"), ("new", "yeni"), ("note", "not"), ("order", "iniş sırası"), ("page", "sayfa"), ("pages", "sayfa"), ("pages_a_day", "günlük sayfa"), ("pages_left", "kalan sayfa"), ("percent", "yüzde"),
    ("person", "kişi"), ("place", "yer"), ("plain", "harekesiz"), ("problem", "sorun"), ("publisher", "yayıncı"), ("quarter", "çeyrek"), ("query", "aranan"), ("question", "soru"), ("quran_com", "quran.com"), ("rank", "sıra"),
    ("recite", "oku"), ("ref", "yer"), ("refs", "yerler"), ("repeat", "tekrar"), ("revealed", "indiği yer"), ("rukus", "rükû"), ("ruku", "rükû"), ("rule", "kural"), ("sajda", "secde"), ("searched", "bakılan"), ("share_percent", "Kur'an'daki payı %"),
    ("shown", "gösterilen"), ("sign", "işaret"), ("source", "kaynak"), ("starts_with", "başı"), ("step", "adım"), ("surah", "sure"), ("surahs", "sure"), ("terms", "koşul"), ("text", "metin"), ("times", "kez"), ("to", "son"),
    ("total", "toplam"), ("translations", "meal"), ("turkish", "Türkçe"), ("version", "sürüm"), ("what", "ne"), ("word", "kelime"), ("words", "kelime"), ("words_containing_it", "içinde geçen kelime"), ("words_per_ayah", "ayet başına kelime"),
];

impl Look {
    fn paint(&self, code: &str, s: &str) -> String {
        if self.color && !s.is_empty() { format!("\x1b[{code}m{s}\x1b[0m") } else { s.to_string() }
    }
    pub fn head(&self, s: &str) -> String {
        self.paint("1;36", s)
    }
    pub fn dim(&self, s: &str) -> String {
        self.paint("2", s)
    }
    pub fn label(&self, k: &str) -> String {
        let known = self.tr.then(|| LABELS.iter().find(|l| l.0 == k)).flatten();
        known.map_or_else(|| k.replace('_', " "), |l| l.1.to_string())
    }
    fn plain(&self, v: &Value) -> String {
        match v {
            Value::Null => "-".into(),
            Value::Bool(b) => match (b, self.tr) {
                (true, true) => "evet",
                (true, false) => "yes",
                (false, true) => "hayır",
                (false, false) => "no",
            }.into(),
            Value::String(s) => s.clone(),
            Value::Array(a) => a.iter().map(|v| self.plain(v)).collect::<Vec<_>>().join(", "),
            v => v.to_string(),
        }
    }

    pub fn answer(&self, v: &Value) -> String {
        let Some(o) = v.as_object() else { return self.plain(v) };
        if let Some(s) = o.get("content").and_then(Value::as_str) {
            return s.to_string();
        }
        if o.contains_key("options") {
            return self.quiz(o);
        }
        let mut blocks = vec![];
        let is_list = |v: &Value| v.as_array().is_some_and(|a| a.first().is_none_or(Value::is_object));
        let facts: Vec<(String, String)> = o.iter().filter(|(k, v)| !is_list(v) && *k != "note" && !(*k == "count" && o.len() > 1) && **v != Value::String(String::new())).map(|(k, v)| (self.label(k), self.plain(v))).collect();
        let wide = facts.iter().map(|f| width(&f.0)).max().unwrap_or(0);
        if !facts.is_empty() {
            blocks.push(facts.iter().map(|(k, v)| format!("{}  {v}", self.dim(&pad(k, wide)))).collect::<Vec<_>>().join("\n"));
        }
        if let Some(n) = o.get("note").and_then(Value::as_str) {
            blocks.push(n.to_string());
        }
        for (k, v) in o {
            let Some(a) = v.as_array().filter(|_| is_list(v)) else { continue };
            if a.is_empty() {
                // "correct: yes" already says there are no differences
                if k != "differences" && k != "legend" {
                    blocks.push(if self.tr { "Sonuç yok." } else { "Nothing found." }.into());
                }
            } else if k == "legend" {
                blocks.push(a.iter().map(|r| {
                    let id = r["rule"].as_str().unwrap_or("");
                    self.tint(id, "■") + " " + r["name"].as_str().unwrap_or("")
                }).collect::<Vec<_>>().join("   "));
            } else if a[0].get("ref").is_some() && ["text", "meals", "note"].iter().any(|k| a[0].get(*k).is_some_and(|v| *k != "note" || v.is_string())) {
                blocks.push(a.iter().map(|r| self.ayah(r)).collect::<Vec<_>>().join("\n\n"));
            } else {
                blocks.push(self.table(a));
            }
        }
        blocks.join("\n\n")
    }

    fn tint(&self, rule: &str, s: &str) -> String {
        match RULES.iter().find(|r| r.0 == rule) {
            Some(r) => self.paint(&format!("38;5;{}", r.5), s),
            None => s.to_string(),
        }
    }

    /// Text with the hits standing out.
    fn marked(&self, text: &str, hits: Option<&Value>) -> String {
        let Some(hits) = hits.and_then(Value::as_array).filter(|_| self.color) else { return text.to_string() };
        self.pieces(text, hits.iter().map(|h| (h[0].as_u64(), h[1].as_u64(), "1;33".to_string())))
    }
    fn pieces(&self, text: &str, spans: impl Iterator<Item = (Option<u64>, Option<u64>, String)>) -> String {
        let (mut out, mut at) = (String::new(), 0);
        for (s, e, code) in spans {
            let (s, e) = (s.unwrap_or(0) as usize, e.unwrap_or(0) as usize);
            if s < at {
                continue;
            }
            out += &cut(text, at, s);
            out += &self.paint(&code, &cut(text, s, e));
            at = e;
        }
        out + &text.chars().skip(at).collect::<String>()
    }

    fn ayah(&self, r: &Value) -> String {
        let s = |k: &str| r[k].as_str().unwrap_or("");
        let mut head = format!("{} {}", r["name"].as_str().or(r["surah"].as_str()).unwrap_or(""), s("ref"));
        if let Some(n) = r["likeness"].as_u64() {
            head += &format!("  %{n}");
        }
        if let Some(m) = r["meal"].as_str() {
            head += &format!("  {m}");
        }
        let mut out = vec![self.head(head.trim())];
        if let Some(b) = r["basmala"].as_str() {
            out.push(self.dim(b));
        }
        if let Some(t) = r["text"].as_str() {
            out.push(match r["tajweed"].as_array().filter(|_| self.color) {
                Some(m) => self.pieces(t, m.iter().map(|m| {
                    let c = RULES.iter().find(|r| m[0] == r.0).map_or(0, |r| r.5);
                    (m[1].as_u64(), m[2].as_u64(), format!("38;5;{c}"))
                })),
                None => self.marked(t, r.get("hits")),
            });
        }
        if let Some(n) = r["note"].as_str() {
            out.push(n.trim().to_string());
        }
        let meals = r["meals"].as_array().map_or(&[][..], Vec::as_slice);
        for m in meals {
            let t = self.marked(m["text"].as_str().unwrap_or(""), m.get("hits"));
            out.push(if meals.len() > 1 { format!("{} {}", self.dim(&format!("[{}]", m["id"].as_str().unwrap_or(""))), t.trim()) } else { t.trim().to_string() });
            if let Some(n) = m["notes"].as_str() {
                out.push(self.dim(n.trim()));
            }
        }
        out.join("\n")
    }

    fn quiz(&self, o: &Map<String, Value>) -> String {
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        let mut out = vec![self.head(s("question"))];
        out.push(format!("{} {}", self.dim(s("ref")), s("text")).trim().to_string());
        out.push(String::new());
        for (i, x) in o["options"].as_array().into_iter().flatten().enumerate() {
            let line = format!("{}) {}", i + 1, x.as_str().unwrap_or("").trim());
            let right = self.answer && o["answer"].as_u64() == Some(i as u64 + 1);
            out.push(if right { self.paint("1;32", &format!("{line}  ✓")) } else { line });
        }
        if !self.answer {
            out.push(String::new());
            out.push(self.dim(&format!("{}: {}", self.label("answer"), s("again"))));
        }
        out.join("\n")
    }

    fn table(&self, a: &[Value]) -> String {
        let mut keys: Vec<&String> = a[0].as_object().unwrap().keys().filter(|k| a.iter().any(|r| r[k.as_str()] != Value::String(String::new()))).collect();
        // right-to-left cells last: elsewhere they would push the other columns around
        keys.sort_by_key(|k| a.iter().any(|r| r[k.as_str()].as_str().is_some_and(crate::text::is_arabic)));
        let cells: Vec<Vec<String>> = a.iter().map(|r| keys.iter().enumerate().map(|(c, k)| {
            let s = self.plain(&r[k.as_str()]);
            // a long cell in the middle would push the rest off the screen; --json has it all
            if c + 1 < keys.len() && width(&s) > 48 { cut(&s, 0, 47) + "…" } else { s }
        }).collect()).collect();
        let heads: Vec<String> = keys.iter().map(|k| self.label(k)).collect();
        let wide: Vec<usize> = (0..keys.len()).map(|c| cells.iter().map(|r| width(&r[c])).chain([width(&heads[c])]).max().unwrap()).collect();
        let number: Vec<bool> = keys.iter().map(|k| a.iter().all(|r| r[k.as_str()].is_number())).collect();
        let line = |r: &[String]| r.iter().enumerate().map(|(c, s)| {
            if number[c] { " ".repeat(wide[c] - width(s)) + s } else if c + 1 == r.len() { s.clone() } else { pad(s, wide[c]) }
        }).collect::<Vec<_>>().join("  ").trim_end().to_string();
        let mut out = vec![self.dim(&line(&heads))];
        out.extend(cells.iter().map(|r| line(r)));
        out.join("\n")
    }
}

fn width(s: &str) -> usize {
    s.chars().filter(|c| !is_harakat(*c) && !unicode_normalization::char::is_combining_mark(*c)).count()
}
pub fn pad(s: &str, n: usize) -> String {
    s.to_string() + &" ".repeat(n.saturating_sub(width(s)))
}
