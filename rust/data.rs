//! The text, its structure and the translations, unpacked on first use.
use crate::text::{self, Token};
use serde_json::Value;
use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, OnceLock, RwLock};

pub const AYAHS: usize = 6236;

pub struct Word {
    /// Characters of `Ayah::text`.
    pub start: usize,
    pub end: usize,
    /// Everyday spelling without marks: `يا أيها`.
    pub clean: String,
    /// `clean` folded, one entry per plain word.
    pub folded: Vec<String>,
}

pub struct Ayah {
    pub surah: usize,
    pub number: usize,
    /// Tanzil Uthmani text, without the basmala that opens a surah.
    pub text: &'static str,
    /// The basmala written before the first ayah, except in al-Fatiha (where it is 1:1) and at-Tawba.
    pub basmala: Option<&'static str>,
    pub clean: String,
    pub words: Vec<Word>,
}

pub struct Surah {
    pub number: usize,
    pub arabic: String,
    pub latin: String,
    pub meaning: String,
    pub turkish: String,
    /// What the name means, in Turkish.
    pub anlam: &'static str,
    pub order: usize,
    pub meccan: bool,
    /// Index of the first ayah, from 0.
    pub first: usize,
    pub ayahs: usize,
}

pub struct Quran {
    pub ayahs: Vec<Ayah>,
    pub surahs: Vec<Surah>,
    /// First ayah index of every part, by unit name.
    pub units: HashMap<&'static str, Vec<usize>>,
    pub sajdas: Vec<usize>,
}

const MEANINGS: [&str; 114] = ["Açılış", "İnek", "İmrân ailesi", "Kadınlar", "Sofra", "Hayvanlar", "Yüksek yerler", "Ganimetler", "Tövbe", "Yûnus peygamber", "Hûd peygamber", "Yûsuf peygamber", "Gök gürültüsü", "İbrâhim peygamber", "Hicr bölgesi", "Bal arısı",
    "Gece yürüyüşü", "Mağara", "Meryem", "Tâ Hâ", "Peygamberler", "Hac", "Müminler", "Işık", "Hakkı bâtıldan ayıran", "Şairler", "Karınca", "Kıssalar", "Örümcek", "Rumlar", "Lokmân", "Secde", "Birleşen topluluklar", "Sebe halkı", "Yaratan", "Yâ Sîn",
    "Saf tutanlar", "Sâd", "Topluluklar", "Mümin", "Ayrıntılı açıklanmış", "Danışma", "Altın süsler", "Duman", "Diz çökenler", "Kum tepeleri", "Muhammed peygamber", "Fetih", "Odalar", "Kâf", "Savuran rüzgârlar", "Tûr dağı", "Yıldız", "Ay", "Rahmân", "Gerçekleşecek olay", "Demir",
    "Tartışan kadın", "Toplanma", "Sınanan kadın", "Saf", "Cuma", "Münafıklar", "Karşılıklı aldanma", "Boşanma", "Haram kılma", "Hükümranlık", "Kalem", "Gerçekleşen", "Yükselme yolları", "Nûh peygamber", "Cinler", "Örtünüp bürünen", "Örtüsüne bürünen", "Diriliş", "İnsan", "Gönderilenler",
    "Haber", "Söküp çıkaranlar", "Yüzünü ekşitti", "Dürülme", "Yarılma", "Ölçüde hile yapanlar", "Parçalanma", "Burçlar", "Gece gelen", "En yüce", "Kaplayan", "Tan vakti", "Şehir", "Güneş", "Gece", "Kuşluk vakti", "Ferahlama", "İncir", "Asılıp tutunan", "Kadir gecesi", "Apaçık delil",
    "Sarsıntı", "Koşan atlar", "Çarpan felaket", "Çoklukla övünme", "Zaman", "Arkadan çekiştiren", "Fil", "Kureyş kabilesi", "Küçük yardımlar", "Bol nimet", "İnkârcılar", "Yardım", "Kurusun", "Samimiyet", "Sabah aydınlığı", "İnsanlar"];

fn unpack(bytes: &[u8]) -> Value {
    let raw = miniz_oxide::inflate::decompress_to_vec(bytes).expect("packed data");
    serde_json::from_slice(&raw).expect("packed JSON")
}

fn strings(v: &mut Value) -> Vec<String> {
    let Value::Array(a) = v.take() else { return vec![] };
    a.into_iter().map(|v| if let Value::String(s) = v { s } else { String::new() }).collect()
}

fn numbers(v: &Value) -> Vec<usize> {
    v.as_array().into_iter().flatten().filter_map(|n| n.as_u64()).map(|n| n as usize).collect()
}

/// The untouched Tanzil lines, basmala included.
pub fn raw() -> &'static [String] {
    &source().0
}

fn source() -> &'static (Vec<String>, Vec<String>, Value) {
    static S: OnceLock<(Vec<String>, Vec<String>, Value)> = OnceLock::new();
    S.get_or_init(|| {
        let mut v = unpack(include_bytes!("../data/quran.bin"));
        (strings(&mut v["text"]), strings(&mut v["clean"]), v)
    })
}

/// Cuts the first four words off.
fn after_basmala(s: &str) -> (&str, &str) {
    let at = s.match_indices(' ').nth(3).expect("basmala").0;
    (&s[..at], &s[at + 1..])
}

pub fn quran() -> &'static Quran {
    static Q: OnceLock<Quran> = OnceLock::new();
    Q.get_or_init(|| {
        let (text, clean, v) = source();
        let mut first = 0;
        let surahs: Vec<Surah> = v["surahs"].as_array().unwrap().iter().enumerate().map(|(i, s)| {
            let t = |k: usize| s[k].as_str().unwrap().to_string();
            let ayahs = s[6].as_u64().unwrap() as usize;
            first += ayahs;
            Surah { number: i + 1, arabic: t(0), latin: t(1), meaning: t(2), turkish: t(3), anlam: MEANINGS[i], order: s[4].as_u64().unwrap() as usize, meccan: s[5] == "meccan", first: first - ayahs, ayahs }
        }).collect();
        let mut ayahs = Vec::with_capacity(AYAHS);
        for s in &surahs {
            for n in 1..=s.ayahs {
                let i = s.first + n - 1;
                let opens = n == 1 && !matches!(s.number, 1 | 9);
                let (basmala, body, plain) = if opens {
                    let (b, t) = after_basmala(&text[i]);
                    (Some(b), t, after_basmala(&clean[i]).1)
                } else {
                    (None, text[i].as_str(), clean[i].as_str())
                };
                let joins: Vec<usize> = numbers(&v["joins"][i.to_string()]).iter().map(|j| j - 4 * usize::from(opens)).collect();
                let mut parts = plain.split(' ').enumerate();
                let mut at = 0;
                let words = body.split(' ').map(|w| {
                    let start = at;
                    let end = start + w.chars().count();
                    at = end + 1;
                    let mut mine = vec![];
                    for (k, p) in parts.by_ref() {
                        mine.push(p);
                        if !joins.contains(&k) {
                            break;
                        }
                    }
                    Word { start, end, clean: mine.join(" "), folded: mine.iter().map(|p| text::fold(p)).collect() }
                }).collect();
                ayahs.push(Ayah { surah: s.number, number: n, text: body, basmala, clean: plain.to_string(), words });
            }
        }
        let units = ["juz", "quarter", "manzil", "page", "ruku"].into_iter()
            .map(|k| (k, numbers(&v["units"][k]).iter().map(|n| n - 1).collect::<Vec<_>>()))
            .chain([("hizb", numbers(&v["units"]["quarter"]).iter().step_by(4).map(|n| n - 1).collect())])
            .chain([("surah", surahs.iter().map(|s| s.first).collect())]).collect();
        Quran { ayahs, surahs, units, sajdas: numbers(&v["sajda"]).iter().map(|n| n - 1).collect() }
    })
}

impl Quran {
    pub fn surah_of(&self, i: usize) -> &Surah {
        &self.surahs[self.ayahs[i].surah - 1]
    }
    pub fn reference(&self, i: usize) -> String {
        format!("{}:{}", self.ayahs[i].surah, self.ayahs[i].number)
    }
    /// Which part of `unit` ayah `i` is in, from 1.
    pub fn part(&self, unit: &str, i: usize) -> usize {
        self.units[unit].partition_point(|&s| s <= i)
    }
    /// First and last ayah index of part `n`.
    pub fn span(&self, unit: &str, n: usize) -> (usize, usize) {
        let u = &self.units[unit];
        (u[n - 1], u.get(n).map_or(AYAHS, |&e| e) - 1)
    }
}

pub struct Mark {
    pub rule: usize,
    pub start: usize,
    pub end: usize,
}

/// Tajweed rule names and the marks of every ayah, as characters of `Ayah::text`.
pub fn tajweed() -> &'static (Vec<String>, Vec<Vec<Mark>>) {
    static T: OnceLock<(Vec<String>, Vec<Vec<Mark>>)> = OnceLock::new();
    T.get_or_init(|| {
        let mut v = unpack(include_bytes!("../data/tajweed.bin"));
        let rules = strings(&mut v["rules"]);
        let marks = v["marks"].as_array().unwrap().iter().zip(&quran().ayahs).map(|(m, a)| {
            let skip = a.basmala.map_or(0, |b| b.chars().count() + 1);
            m.as_array().unwrap().iter().map(numbers).filter(|m| m[1] >= skip)
                .map(|m| Mark { rule: m[0], start: m[1] - skip, end: m[2] - skip }).collect()
        }).collect();
        (rules, marks)
    })
}

pub fn reciters() -> &'static Vec<Value> {
    static R: OnceLock<Vec<Value>> = OnceLock::new();
    R.get_or_init(|| serde_json::from_str(include_str!("../data/reciters.json")).unwrap())
}

#[derive(Clone, Default)]
pub struct MealInfo {
    pub id: String,
    pub lang: String,
    pub name: String,
    pub publisher: String,
    pub source: String,
    pub version: String,
    pub url: String,
    /// Its record in the Open Islamic Repo, as `oir-007593`; empty where there is none.
    pub oir: String,
}
/// Records of the Open Islamic Repo: the text of the Qur'an with its readings, and the translations.
pub const OIR_TEXT: &str = "oir-000137.ar.4";
pub const OIR_MEALS: &str = "oir-007593";
/// The page of a record, or nothing for an empty id.
pub fn oir_link(id: &str) -> String {
    if id.is_empty() { String::new() } else { format!("https://openislamicrepo.com/{id}") }
}

pub struct Meal {
    pub text: Vec<String>,
    pub notes: BTreeMap<usize, String>,
    folded: OnceLock<Vec<Vec<Token>>>,
}

impl Meal {
    pub fn tokens(&self, i: usize) -> &[Token] {
        &self.folded.get_or_init(|| self.text.iter().map(|t| text::tokens(t)).collect())[i]
    }
}

type Shelf = RwLock<(Vec<MealInfo>, HashMap<String, Arc<Meal>>)>;

fn shelf() -> &'static Shelf {
    static M: OnceLock<Shelf> = OnceLock::new();
    M.get_or_init(|| {
        let v: Vec<Value> = serde_json::from_str(include_str!("../data/meals.json")).unwrap();
        RwLock::new((v.iter().map(info).collect(), HashMap::new()))
    })
}

fn info(m: &Value) -> MealInfo {
    let s = |k: &str| m[k].as_str().unwrap_or("").to_string();
    MealInfo { id: s("id"), lang: s("lang"), name: s("name"), publisher: s("publisher"), source: s("source"), version: s("version"), url: s("url"), oir: s("oir") }
}

/// Names a translation whose text the host keeps; asking for it brings `meal_not_loaded`.
pub fn register(m: &Value) {
    let i = info(m);
    let known = shelf().read().unwrap().0.iter().any(|o| o.id == i.id);
    if !known && !i.id.is_empty() {
        shelf().write().unwrap().0.push(i);
    }
}
pub fn forget(id: &str) {
    let mut s = shelf().write().unwrap();
    s.0.retain(|m| m.id != id);
    s.1.remove(id);
}

/// Does a translation come with the program, and not from the reader?
pub fn is_inside(id: &str) -> bool {
    INSIDE.contains(&id)
}

pub fn meals() -> Vec<MealInfo> {
    shelf().read().unwrap().0.clone()
}

/// Adds a translation, or replaces the one with the same id. `m` holds `id`, `lang`, `name`,
/// `text` (6236 strings in mushaf order) and, if wanted, `notes`, `source`, `version`, `url`.
pub fn add_meal(m: &Value) -> Result<(), String> {
    let info = info(m);
    if info.id.is_empty() || info.lang.is_empty() || !info.id.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.')) {
        return Err("a translation needs an id (letters, digits, - _ .) and a lang".into());
    }
    let meal = shape(m.clone())?;
    let mut shelf = shelf().write().unwrap();
    match shelf.0.iter_mut().find(|i| i.id == info.id) {
        Some(old) => *old = info.clone(),
        None => shelf.0.push(info.clone()),
    }
    shelf.1.insert(info.id, Arc::new(meal));
    Ok(())
}

fn shape(mut m: Value) -> Result<Meal, String> {
    let text = strings(&mut m["text"]);
    if text.len() != AYAHS {
        return Err(format!("a translation needs {AYAHS} texts, this one has {}", text.len()));
    }
    let notes = m["notes"].as_object().into_iter().flatten().filter_map(|(k, v)| Some((k.parse().ok()?, v.as_str()?.to_string()))).collect();
    Ok(Meal { text, notes, folded: OnceLock::new() })
}

/// Hands over one packed file from `data/meals`; the browser build has none inside.
pub fn load_packed(id: &str, bytes: &[u8]) -> Result<(), String> {
    let raw = miniz_oxide::inflate::decompress_to_vec(bytes).map_err(|_| "not a packed translation".to_string())?;
    let v = serde_json::from_slice(&raw).map_err(|e| e.to_string())?;
    shelf().write().unwrap().1.insert(id.to_string(), Arc::new(shape(v)?));
    Ok(())
}

pub enum Missing {
    Unknown,
    NotLoaded,
}

pub fn meal(id: &str) -> Result<Arc<Meal>, Missing> {
    if let Some(m) = shelf().read().unwrap().1.get(id) {
        return Ok(m.clone());
    }
    if !shelf().read().unwrap().0.iter().any(|m| m.id == id) {
        return Err(Missing::Unknown);
    }
    let bytes = packed(id).ok_or(Missing::NotLoaded)?;
    load_packed(id, bytes).map_err(|_| Missing::NotLoaded)?;
    shelf().read().unwrap().1.get(id).cloned().ok_or(Missing::NotLoaded)
}

macro_rules! inside {
    ($($id:literal)*) => {
        const INSIDE: &[&str] = &[$($id),*];
        #[cfg(feature = "meals")]
        fn packed(id: &str) -> Option<&'static [u8]> {
            match id {
                $($id => Some(include_bytes!(concat!("../data/meals/", $id, ".bin"))),)*
                _ => None,
            }
        }
    };
}
inside!("tr-ozek" "tr-rwwad" "tr-shaban" "en-rwwad" "en-saheeh" "en-pickthall" "az-musayev" "bs-korkut" "de-bubenheim"
    "es-garcia" "fa-ih" "fr-hameedullah" "id-affairs" "kk-altai" "ku-bamoki" "ky-hakimov" "ru-aboadel" "ur-kanzuliman" "uz-rwwad");

#[cfg(not(feature = "meals"))]
fn packed(_: &str) -> Option<&'static [u8]> {
    None
}
