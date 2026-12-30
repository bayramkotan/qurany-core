//! People, places, peoples, angels, books and idols the Qur'an calls by name.
use crate::data::quran;
use crate::engine::{closest, Result, Q};
use crate::text;
use serde_json::{json, Value};
use std::collections::BTreeMap;

struct Name {
    kind: &'static str,
    en: &'static str,
    tr: &'static str,
    /// Arabic forms, joined with `|`; a form may be several words.
    forms: &'static str,
    /// For words that also mean something else: `=` lists the ayahs that count, `!` those that do not.
    refs: &'static str,
}

const fn n(kind: &'static str, en: &'static str, tr: &'static str, forms: &'static str, refs: &'static str) -> Name {
    Name { kind, en, tr, forms, refs }
}

const NAMES: &[Name] = &[
    n("prophet", "Adam", "Âdem", "آدم", ""), n("prophet", "Idris", "İdrîs", "إدريس", ""), n("prophet", "Noah", "Nûh", "نوح|نوحا", ""),
    n("prophet", "Hud", "Hûd", "هود|هودا", "=7:65 11:50 11:53 11:58 11:60 11:89 26:124"),
    n("prophet", "Salih", "Sâlih", "صالح|صالحا", "=7:73 7:75 7:77 11:61 11:62 11:66 11:89 26:142 27:45"),
    n("prophet", "Abraham", "İbrâhim", "إبراهيم", ""), n("prophet", "Lot", "Lût", "لوط|لوطا", ""), n("prophet", "Ishmael", "İsmâil", "إسماعيل", ""), n("prophet", "Isaac", "İshâk", "إسحاق", ""),
    n("prophet", "Jacob", "Yâkub", "يعقوب", ""), n("prophet", "Joseph", "Yûsuf", "يوسف", ""), n("prophet", "Job", "Eyyûb", "أيوب", ""), n("prophet", "Shuayb", "Şuayb", "شعيب|شعيبا", ""),
    n("prophet", "Moses", "Mûsâ", "موسى", ""), n("prophet", "Aaron", "Hârûn", "هارون", ""), n("prophet", "Dhul-Kifl", "Zülkifl", "ذا الكفل|وذا الكفل", ""), n("prophet", "David", "Dâvûd", "داوود", ""),
    n("prophet", "Solomon", "Süleyman", "سليمان", ""), n("prophet", "Elijah", "İlyas", "إلياس|إل ياسين", ""), n("prophet", "Elisha", "Elyesa", "اليسع", ""), n("prophet", "Jonah", "Yûnus", "يونس|ذا النون|وذا النون", ""),
    n("prophet", "Zechariah", "Zekeriyyâ", "زكريا", ""), n("prophet", "John", "Yahyâ", "يحيى", "=3:39 6:85 19:7 19:12 21:90"), n("prophet", "Jesus", "Îsâ", "عيسى", ""), n("prophet", "Muhammad", "Muhammed", "محمد|أحمد", ""),
    n("person", "Mary", "Meryem", "مريم", ""), n("person", "Luqman", "Lokmân", "لقمان", ""), n("person", "Zayd", "Zeyd", "زيد", "=33:37"), n("person", "Imran", "İmrân", "عمران", ""),
    n("person", "Saul", "Tâlût", "طالوت", ""), n("person", "Goliath", "Câlût", "جالوت", ""), n("person", "Dhul-Qarnayn", "Zülkarneyn", "ذي القرنين|ذا القرنين", ""), n("person", "Pharaoh", "Firavun", "فرعون", ""),
    n("person", "Haman", "Hâmân", "هامان", ""), n("person", "Korah", "Kârûn", "قارون", ""), n("person", "the Samiri", "Sâmirî", "السامري|سامري", ""), n("person", "Azar", "Âzer", "آزر", ""),
    n("person", "Ezra", "Uzeyr", "عزير", ""), n("person", "Abu Lahab", "Ebû Leheb", "أبي لهب", ""),
    n("angel", "Gabriel", "Cebrâil", "جبريل", ""), n("angel", "Michael", "Mîkâil", "ميكال", ""), n("angel", "Harut", "Hârût", "هاروت", ""), n("angel", "Marut", "Mârût", "ماروت", ""),
    n("angel", "the angel of death", "Ölüm meleği", "ملك الموت", ""), n("angel", "Malik", "Mâlik", "مالك", "=43:77"), n("angel", "the Trustworthy Spirit", "Rûhulemîn", "الروح الأمين", ""), n("angel", "the Holy Spirit", "Rûhulkudüs", "روح القدس", ""),
    n("devil", "Iblis", "İblîs", "إبليس", ""),
    n("place", "Mecca", "Mekke", "مكة|ببكة", ""), n("place", "Medina", "Medine", "المدينة|يثرب", "=9:101 9:120 33:13 33:60 63:8"), n("place", "Egypt", "Mısır", "مصر", ""), n("place", "Badr", "Bedir", "بدر", ""),
    n("place", "Hunayn", "Huneyn", "حنين", ""), n("place", "Babylon", "Bâbil", "بابل", ""), n("place", "Judi", "Cûdî", "الجودي", ""), n("place", "Sinai", "Sînâ", "سيناء|سينين", ""), n("place", "the Mount", "Tûr", "الطور", ""),
    n("place", "Tuwa", "Tuvâ", "طوى", ""), n("place", "Safa", "Safâ", "الصفا", ""), n("place", "Marwa", "Merve", "المروة", ""), n("place", "Arafat", "Arafat", "عرفات", ""), n("place", "the Sacred Monument", "Meş'ar-i Harâm", "المشعر الحرام", ""),
    n("place", "the Kaaba", "Kâbe", "الكعبة", ""), n("place", "the Sacred Mosque", "Mescid-i Harâm", "المسجد الحرام", ""), n("place", "the Farthest Mosque", "Mescid-i Aksâ", "المسجد الأقصى", ""), n("place", "Midian", "Medyen", "مدين", ""),
    n("place", "Ahqaf", "Ahkâf", "الأحقاف", ""), n("place", "Iram", "İrem", "إرم", ""),
    n("people", "Ad", "Âd", "عاد|عادا", "!2:173 2:275 5:95 6:145 16:115 36:39"), n("people", "Thamud", "Semûd", "ثمود", ""), n("people", "the Children of Israel", "İsrâiloğulları", "بني إسرائيل|بنو إسرائيل", ""), n("people", "Quraysh", "Kureyş", "قريش", ""),
    n("people", "the Romans", "Rumlar", "الروم", ""), n("people", "Sheba", "Sebe", "سبإ", "=27:22 34:15"), n("people", "Gog and Magog", "Ye'cûc ve Me'cûc", "يأجوج", ""), n("people", "the people of Tubba", "Tübba' kavmi", "قوم تبع", ""),
    n("people", "the companions of the cave", "Ashâb-ı Kehf", "أصحاب الكهف", ""), n("people", "the people of the Sabbath", "Ashâb-ı Sebt", "أصحاب السبت", ""), n("people", "the people of the trench", "Ashâb-ı Uhdûd", "أصحاب الأخدود", ""),
    n("people", "the people of the elephant", "Ashâb-ı Fîl", "أصحاب الفيل", ""), n("people", "the people of Rass", "Ashâb-ı Ress", "أصحاب الرس", ""), n("people", "the people of the thicket", "Ashâb-ı Eyke", "أصحاب الأيكة", ""),
    n("people", "the people of Hijr", "Ashâb-ı Hicr", "أصحاب الحجر", ""), n("people", "the overturned cities", "Mü'tefike", "المؤتفكات|المؤتفكة", ""), n("people", "the Jews", "Yahudiler", "اليهود", ""), n("people", "the Christians", "Hıristiyanlar", "النصارى|نصارى", "!3:52 61:14"),
    n("people", "the Sabians", "Sâbiîler", "الصابئين|الصابئون", ""), n("people", "the Magians", "Mecûsîler", "المجوس", ""), n("people", "the Emigrants", "Muhacirler", "المهاجرين", ""), n("people", "the Helpers", "Ensar", "الأنصار", "=9:100 9:117"),
    n("people", "the Bedouins", "Bedevîler", "الأعراب", ""), n("people", "the disciples of Jesus", "Havârîler", "الحواريون|الحواريين|للحواريين", ""), n("people", "the Tribes", "Esbât", "الأسباط", ""),
    n("book", "the Qur'an", "Kur'an", "القرآن|قرآن|قرآنا", ""), n("book", "the Torah", "Tevrat", "التوراة", ""), n("book", "the Gospel", "İncil", "الإنجيل", ""), n("book", "the Psalms", "Zebur", "الزبور|زبورا", ""),
    n("idol", "al-Lat", "Lât", "اللات", ""), n("idol", "al-Uzza", "Uzzâ", "العزى", ""), n("idol", "Manat", "Menât", "مناة", ""), n("idol", "Wadd", "Ved", "ودا", "=71:23"), n("idol", "Suwa", "Süvâ", "سواعا", ""),
    n("idol", "Yaghuth", "Yegûs", "يغوث", ""), n("idol", "Yauq", "Yeûk", "يعوق", ""), n("idol", "Nasr", "Nesr", "نسرا", ""), n("idol", "Baal", "Ba'l", "بعلا", ""),
];

const KINDS: [(&str, &str, &str); 9] = [("prophet", "prophets", "peygamber"), ("person", "people", "kişi"), ("angel", "angels", "melek"), ("devil", "devil", "şeytan"), ("place", "places", "yer"), ("people", "nations and groups", "topluluk"), ("book", "books", "kitap"), ("idol", "idols", "put"), ("all", "all", "hepsi")];

/// و ف أ may stand in front, then ل ب ك.
fn same(word: &str, name: &str) -> bool {
    let Some(p) = word.strip_suffix(name) else { return false };
    let p = p.strip_prefix(['و', 'ف', 'ا']).unwrap_or(p);
    matches!(p, "" | "ل" | "ب" | "ك")
}

/// Every place, as ayah index and word number from 0.
fn places(n: &Name) -> Vec<(usize, usize)> {
    let forms: Vec<Vec<String>> = n.forms.split('|').map(|f| f.split(' ').map(text::fold).collect()).collect();
    let mut out = vec![];
    for (i, a) in quran().ayahs.iter().enumerate() {
        let r = quran().reference(i);
        let named = |list: &str| list[1..].split(' ').any(|x| x == r);
        if (n.refs.starts_with('=') && !named(n.refs)) || (n.refs.starts_with('!') && named(n.refs)) {
            continue;
        }
        let words: Vec<(&str, usize)> = a.words.iter().enumerate().flat_map(|(k, w)| w.folded.iter().map(move |f| (f.as_str(), k))).collect();
        for k in 0..words.len() {
            if forms.iter().any(|f| k + f.len() <= words.len() && same(words[k].0, &f[0]) && f[1..].iter().zip(&words[k + 1..]).all(|(a, b)| a == b.0)) {
                out.push((i, words[k].1));
            }
        }
    }
    out
}

/// All names with the number of places and the first ones, for `info review`.
pub(super) fn overview(tr: bool) -> Vec<(String, String)> {
    NAMES.iter().map(|n| {
        let p = places(n);
        let mut first: Vec<String> = p.iter().map(|x| quran().reference(x.0)).collect();
        first.dedup();
        let more = if first.len() > 12 { " …" } else { "" };
        (format!("{} ({})", if tr { n.tr } else { n.en }, n.forms.split('|').next().unwrap()), format!("{} {}: {}{more}", p.len(), if tr { "yerde" } else { "places" }, first.iter().take(12).cloned().collect::<Vec<_>>().join(", ")))
    }).collect()
}

fn title(q: &Q, n: &Name) -> &'static str {
    if q.tr { n.tr } else { n.en }
}
fn one(q: &Q, s: &str) -> Result<&'static Name> {
    let key = text::name_key(s);
    let plain = |x: &str| text::name_key(x.trim_start_matches("the "));
    let found = NAMES.iter().find(|n| plain(n.en) == key || plain(n.tr) == key || (text::is_arabic(s) && n.forms.split('|').any(|f| text::fold(f) == text::fold(s))));
    if let Some(n) = found {
        return Ok(n);
    }
    let near = closest(s, NAMES.iter().flat_map(|n| [n.en, n.tr])).map(|n| (format!(" Did you mean {n}?"), format!(" {n} mi demek istedin?"))).unwrap_or_default();
    q.err("name", format!("\"{s}\" is not in the list of names.{} All: qn name list", near.0), format!("\"{s}\" ad listesinde yok.{} Hepsi: qn name list", near.1))
}
/// A name written the way the list has it, and in how many ayahs it stands.
pub(super) fn known(q: &Q, s: &str) -> Option<(&'static str, usize)> {
    let key = text::name_key(s);
    let n = NAMES.iter().find(|n| text::name_key(n.en.trim_start_matches("the ")) == key || text::name_key(n.tr) == key)?;
    let mut ayahs: Vec<usize> = places(n).iter().map(|x| x.0).collect();
    ayahs.dedup();
    Some((title(q, n), ayahs.len()))
}
fn kind(q: &Q) -> Result<Vec<&'static Name>> {
    let k = match q.get("kind") {
        None => "all",
        Some(s) => {
            let f = text::fold(&s);
            match KINDS.iter().find(|k| [k.0, k.1, k.2].iter().any(|x| text::fold(x) == f || text::fold(x).strip_suffix('s') == Some(&f))) {
                Some(k) => k.0,
                None => {
                    let all = KINDS.iter().map(|k| if q.tr { k.2 } else { k.0 }).collect::<Vec<_>>().join(", ");
                    return q.err("name", format!("No kind \"{s}\". There are: {all}"), format!("\"{s}\" diye bir tür yok. Olanlar: {all}"));
                }
            }
        }
    };
    Ok(NAMES.iter().filter(|n| k == "all" || n.kind == k).collect())
}
fn kind_name(q: &Q, k: &str) -> &'static str {
    let k = KINDS.iter().find(|x| x.0 == k).unwrap();
    if q.tr { k.2 } else { k.0 }
}
fn row(q: &Q, n: &Name) -> Value {
    let p = places(n);
    let mut ayahs: Vec<usize> = p.iter().map(|x| x.0).collect();
    ayahs.dedup();
    json!({ "name": title(q, n), "kind": kind_name(q, n.kind), "times": p.len(), "ayahs": ayahs.len(), "first": p.first().map(|x| quran().reference(x.0)), "arabic": n.forms.split('|').next() })
}

pub fn list(q: &Q) -> Result {
    let rows: Vec<Value> = kind(q)?.into_iter().map(|n| row(q, n)).collect();
    Ok(json!({ "count": rows.len(), "names": rows, "note": q.say("Only where the name itself is written; pronouns and other titles are not counted.", "Yalnız adın kendisinin yazıldığı yerler; zamirler ve başka unvanlar sayılmaz.") }))
}
pub fn kinds(q: &Q) -> Result {
    let rows: Vec<Value> = KINDS.iter().filter(|k| k.0 != "all").map(|k| json!({ "kind": kind_name(q, k.0), "names": NAMES.iter().filter(|n| n.kind == k.0).count() })).collect();
    Ok(json!({ "rows": rows }))
}
pub fn show(q: &Q) -> Result {
    let n = one(q, &q.need("name")?)?;
    let mut at: BTreeMap<usize, Vec<[usize; 2]>> = BTreeMap::new();
    for (i, k) in places(n) {
        let w = &quran().ayahs[i].words[k];
        at.entry(i).or_default().push([w.start, w.end]);
    }
    let meals = q.meals()?;
    let rows: Vec<Value> = at.iter().take(q.limit(10)?).map(|(&i, h)| {
        let mut v = q.ayah(i, &meals);
        v["hits"] = json!(h);
        v
    }).collect();
    Ok(json!({ "name": title(q, n), "total": at.len(), "ayahs": rows }))
}
pub fn info(q: &Q) -> Result {
    let n = one(q, &q.need("name")?)?;
    let p = places(n);
    let mut surahs: Vec<usize> = p.iter().map(|x| quran().ayahs[x.0].surah).collect();
    surahs.dedup();
    let mut v = row(q, n);
    v["surahs"] = json!(surahs.len());
    v["last"] = json!(p.last().map(|x| quran().reference(x.0)));
    v["forms"] = json!(n.forms.replace('|', "، "));
    Ok(v)
}
pub fn places_of(q: &Q) -> Result {
    let n = one(q, &q.need("name")?)?;
    let p = places(n);
    let rows: Vec<Value> = p.iter().take(q.limit(0)?).map(|&(i, k)| {
        let a = &quran().ayahs[i];
        json!({ "ref": quran().reference(i), "at": format!("{}:{}", quran().reference(i), k + 1), "surah": q.surah_name(a.surah), "word": text::cut(a.text, a.words[k].start, a.words[k].end) })
    }).collect();
    Ok(json!({ "name": title(q, n), "total": p.len(), "rows": rows }))
}
fn by_surah(n: &Name) -> BTreeMap<usize, usize> {
    let mut by = BTreeMap::new();
    places(n).iter().for_each(|x| *by.entry(quran().ayahs[x.0].surah).or_default() += 1);
    by
}
pub fn surahs(q: &Q) -> Result {
    let n = one(q, &q.need("name")?)?;
    let rows: Vec<Value> = by_surah(n).iter().map(|(&s, t)| json!({ "surah": s, "name": q.surah_name(s), "times": t })).collect();
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
/// Which names a passage mentions.
pub fn within(q: &Q) -> Result {
    let ids: std::collections::HashSet<usize> = q.ayahs()?.into_iter().collect();
    let mut rows: Vec<(usize, &Name)> = NAMES.iter().map(|n| (places(n).iter().filter(|x| ids.contains(&x.0)).count(), n)).filter(|x| x.0 > 0).collect();
    rows.sort_by_key(|x| std::cmp::Reverse(x.0));
    Ok(json!({ "count": rows.len(), "rows": rows.iter().map(|(t, n)| json!({ "name": title(q, n), "kind": kind_name(q, n.kind), "times": t })).collect::<Vec<_>>() }))
}
pub fn together(q: &Q) -> Result {
    let asked = q.need("names")?;
    let list: Vec<&Name> = asked.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| one(q, s)).collect::<Result<_>>()?;
    if list.len() < 2 {
        return q.err("name", "Give two names with a comma: moses, aaron", "Virgülle iki ad ver: mûsâ, hârûn");
    }
    let sets: Vec<Vec<usize>> = list.iter().map(|n| places(n).iter().map(|x| x.0).collect()).collect();
    let mut both: Vec<usize> = sets[0].iter().copied().filter(|i| sets[1..].iter().all(|s| s.contains(i))).collect();
    both.dedup();
    let total = both.len();
    both.truncate(q.limit(10)?);
    let mut v = q.list(both)?;
    v["total"] = json!(total);
    Ok(v)
}
pub fn compare(q: &Q) -> Result {
    let asked = q.need("names")?;
    let rows: Vec<Value> = asked.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| one(q, s).map(|n| row(q, n))).collect::<Result<_>>()?;
    Ok(json!({ "rows": rows }))
}
pub fn random(q: &Q) -> Result {
    let all = kind(q)?;
    let mut rng = q.rng()?;
    let mut v = row(q, all[rng.below(all.len())]);
    v["seed"] = json!(rng.seed);
    Ok(v)
}
/// For the chart: surah and count.
pub fn spread(q: &Q, s: &str) -> Result<(String, Vec<(usize, usize)>)> {
    let n = one(q, s)?;
    Ok((title(q, n).to_string(), by_surah(n).into_iter().collect()))
}
