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
    ("latest", "en yeni"), ("newer", "yenisi"), ("total", "toplam"), ("translations", "meal"), ("turkish", "Türkçe"), ("version", "sürüm"), ("what", "ne"), ("word", "kelime"), ("words", "kelime"), ("words_containing_it", "içinde geçen kelime"), ("words_per_ayah", "ayet başına kelime"),
    ("abjad", "ebced"), ("in_all", "tümünde"), ("verdict", "son cevap"), ("reciters", "okuyucular"), ("added", "eklendi"), ("again_after_days", "kaç gün sonra"), ("arabic_letters", "Arap harfi"), ("arabic_words", "Arapça kelime"), ("asr", "ikindi"),
    ("ayahs_a_day", "günlük ayet"), ("ayahs_inside", "içindeki ayet"), ("basmala", "besmele"), ("before_surahs", "sure başında"), ("best_day", "en çok okunan gün"),
    ("best_streak", "en uzun seri"), ("bytes", "bayt"), ("characters", "karakter"), ("containing", "içeren"), ("contains", "içeriyor mu"), ("days_read", "okunan gün"),
    ("days_until", "kalan gün"), ("detail", "ayrıntı"), ("dhuhr", "öğle"), ("different_ayahs", "farklı ayet"), ("different_rules", "farklı kural"), ("due", "sıradaki"),
    ("due_today", "bugün bekleyen"), ("exact", "birebir"), ("example", "örnek"), ("fajr", "sabah"), ("feast", "bayram"), ("first_day", "ilk gün"), ("first_words", "ilk kelimeler"),
    ("folder", "klasör"), ("for_every_command", "her komutta"), ("forms", "biçimler"), ("goal", "hedef"), ("goal_met", "hedef tamam"), ("group", "grup"), ("hanafi", "Hanefî"),
    ("hanbali", "Hanbelî"), ("hijri", "hicrî"), ("hijri_year", "hicrî yıl"), ("isha", "yatsı"), ("kb", "KB"), ("kbps", "kbps"), ("key", "ayar"), ("kind", "tür"),
    ("known_words", "tanınan kelime"), ("label", "etiket"), ("last_day", "son gün"), ("level", "düzey"), ("lines", "satır"), ("maghrib", "akşam"), ("maliki", "Mâlikî"), ("marks", "işaret"),
    ("means", "anlamı"), ("minutes", "dakika"), ("month", "ay"), ("most_in_one_ayah", "bir ayette en çok"), ("names", "ad"), ("new_words", "yeni kelime"), ("notes", "dipnot"),
    ("numbers", "numaralar"), ("ok", "tamam"), ("only_first", "yalnız ilkinde"), ("only_in", "yalnız"), ("only_second", "yalnız ikincisinde"), ("option", "seçenek"), ("pace", "gidiş"),
    ("part", "pay"), ("passages", "parça"), ("per_1000_words", "1000 kelimede"), ("per_100_words", "100 kelimede"), ("places", "yerler"), ("quotations", "alıntı"), ("quote", "alıntı"),
    ("quranenc", "QuranEnc"), ("read_up_to", "okunan son yer"), ("records", "kayıt dosyası"), ("result", "sonuç"), ("right_answers", "doğru cevap"), ("same", "aynı mı"), ("seed", "tohum"),
    ("shafii", "Şâfiî"), ("shared", "ortak"), ("shared_words", "ortak kelime"), ("short", "kısa"), ("slips", "yanılma"), ("streak_days", "üst üste gün"), ("style", "biçim"),
    ("sun_letter", "şemsî"), ("surah_without_it", "besmelesiz sure"), ("system", "sistem"), ("tanzil", "Tanzil"), ("time", "süre"), ("today", "bugün"), ("try", "dene"), ("value", "değer"),
    ("value_of_name", "adın değeri"), ("value_of_text", "metnin değeri"), ("vowel_marks", "hareke"), ("weekday", "gün adı"), ("weeks", "hafta"), ("where", "nerede"), ("whole", "tamamı"),
    ("within_ayahs", "ayet içinde"), ("words_a_minute", "dakikada kelime"), ("words_first", "ilkinde kelime"), ("words_second", "ikincisinde kelime"), ("write", "yaz"),
    ("written", "yazılışı"), ("root", "kök"), ("roots", "kökler"), ("lemma", "sözlük biçimi"), ("nouns", "isim"), ("verbs", "fiil"), ("different_forms", "farklı kelime biçimi"), ("past", "geçmiş zaman"),
    ("present", "şimdiki zaman"), ("in_first", "ilkinde"), ("in_second", "ikincisinde"), ("reading", "kıraat"), ("readings", "kıraatler"), ("hafs", "Hafs"), ("text_there", "o kıraatte"),
    ("ayahs_of_hafs", "Hafs'ta ayet"), ("joined", "birleşen ayet"), ("divided", "bölünen ayet"), ("port", "port"), ("piece", "parça"), ("pieces", "parçalar"), ("author", "müellif"), ("died", "vefat (hicrî)"), ("died_ce", "vefat (milâdî)"), ("which", "hangileri"), ("oir", "OIR"), ("oir_url", "OIR bağlantısı"),
    ("tafsirs", "tefsirler"), ("address", "adres"), ("file", "dosya"), ("why", "açıklama"), ("others", "ötekiler"), ("topic", "konu"), ("questions", "soru"), ("easy", "kolay"), ("medium", "orta"), ("hard", "zor"), ("asked", "sorulan"), ("known", "bilinen"),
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
        if let Some(a) = o.get("chart").and_then(Value::as_array) {
            return self.chart(o.get("title").and_then(Value::as_str).unwrap_or(""), a);
        }
        let mut blocks = vec![];
        let is_list = |v: &Value| v.as_array().is_some_and(|a| a.first().is_none_or(Value::is_object));
        let facts: Vec<(String, String)> = o.iter().filter(|(k, v)| !is_list(v) && *k != "note" && *k != "elsewhere" && !(*k == "count" && o.len() > 1) && **v != Value::String(String::new())).map(|(k, v)| (self.label(k), self.plain(v))).collect();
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
        if let Some(m) = r["meal"].as_str().or(r["reading"].as_str()) {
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

    /// A bar for every row, the longest forty columns wide.
    fn chart(&self, title: &str, rows: &[Value]) -> String {
        let n = |r: &Value| r["value"].as_u64().unwrap_or(0);
        let most = rows.iter().map(n).max().unwrap_or(0).max(1);
        let label = |r: &Value| r["label"].as_str().unwrap_or("").to_string();
        let wide = rows.iter().map(|r| width(&label(r))).max().unwrap_or(0);
        let mut out = vec![self.head(title)];
        if rows.is_empty() {
            out.push(if self.tr { "Sonuç yok." } else { "Nothing found." }.into());
        }
        out.extend(rows.iter().map(|r| {
            let eighths = (n(r) * 320).div_ceil(most) as usize;
            let bar = "█".repeat(eighths / 8) + ["", "▏", "▎", "▍", "▌", "▋", "▊", "▉"][eighths % 8];
            format!("{}  {} {}", pad(&label(r), wide), self.paint("36", &bar), n(r))
        }));
        out.join("\n")
    }

    fn quiz(&self, o: &Map<String, Value>) -> String {
        let s = |k: &str| o.get(k).and_then(Value::as_str).unwrap_or("");
        let mut out = vec![];
        if !s("note").is_empty() {
            out.push(s("note").to_string() + "\n");
        }
        out.push(self.head(s("question")));
        let text = format!("{} {}", self.dim(s("ref")), s("text")).trim().to_string();
        if !s("text").is_empty() || !s("ref").is_empty() {
            out.push(text);
        }
        out.push(String::new());
        for (i, x) in o["options"].as_array().into_iter().flatten().enumerate() {
            let line = format!("{}) {}", i + 1, x.as_str().unwrap_or("").trim());
            let right = self.answer && o["answer"].as_u64() == Some(i as u64 + 1);
            out.push(if right { self.paint("1;32", &format!("{line}  ✓")) } else { line });
        }
        if self.answer {
            out.extend(self.reason(o).map(|r| format!("\n{r}")));
        }
        if !self.answer && !s("again").is_empty() {
            out.push(String::new());
            out.push(self.dim(&format!("{}: {}", self.label("answer"), s("again"))));
        }
        out.join("\n")
    }

    /// Why an answer is right, and where it stands.
    fn reason(&self, o: &Map<String, Value>) -> Option<String> {
        let at = o.get("refs").map(|r| self.dim(&self.plain(r)));
        let v: Vec<String> = o.get("why").map(|w| self.plain(w)).into_iter().chain(at).collect();
        (!v.is_empty()).then(|| v.join("  "))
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

pub fn width(s: &str) -> usize {
    s.chars().filter(|c| !is_harakat(*c) && !unicode_normalization::char::is_combining_mark(*c)).count()
}
pub fn pad(s: &str, n: usize) -> String {
    s.to_string() + &" ".repeat(n.saturating_sub(width(s)))
}
