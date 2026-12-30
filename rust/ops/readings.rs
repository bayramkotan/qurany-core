//! Other readings (qira'at) beside that of Hafs, and the Indo-Pak script.
use super::act::{bring, done, forget, has, keep};
use crate::data::quran;
use crate::engine::{closest, Error, Result, Q};
use crate::packs::{self, letters, shelf_name, Published, Verse, READINGS};
use crate::text;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::sync::Arc;

type Open = (&'static Published, Arc<Vec<Verse>>);

fn known(q: &Q, s: &str) -> Result<&'static Published> {
    let f = text::fold(s);
    if let Some(p) = READINGS.iter().find(|p| p.id == f || text::fold(p.tr).split(' ').any(|w| w == f)) {
        return Ok(p);
    }
    let all = READINGS.iter().map(|p| p.id).collect::<Vec<_>>().join(", ");
    let near = closest(&f, READINGS.iter().map(|p| p.id)).map_or(String::new(), |n| format!(" {n}?"));
    q.err("reading", format!("No reading \"{s}\".{near} There are: {all}"), format!("\"{s}\" diye bir kıraat yok.{near} Olanlar: {all}"))
}
fn title(q: &Q, p: &Published) -> &'static str {
    if q.tr { p.tr } else { p.en }
}
fn open(q: &Q, p: &'static Published) -> Result<Open> {
    match packs::open_reading(p.id) {
        Some(r) => Ok((p, r)),
        None => Err(Error {
            code: "meal_not_loaded",
            message: q.say(&format!("{} is not here yet: qn reading get {}", p.id, p.id), &format!("{} henüz burada yok: qn reading get {}", p.id, p.id)),
            meal: Some(shelf_name(p.id)),
        }),
    }
}
/// `--reading`, one or several, or all that were fetched.
fn chosen(q: &Q) -> Result<Vec<Open>> {
    if let Some(s) = q.get("reading") {
        return s.split(',').map(str::trim).filter(|s| !s.is_empty()).map(|s| open(q, known(q, s)?)).collect();
    }
    let mut mine: Vec<&Published> = vec![];
    for p in READINGS {
        if has(q, &shelf_name(p.id))? {
            mine.push(p);
        }
    }
    if mine.is_empty() {
        return q.err("reading", "No other reading is here yet. Fetch one: qn reading get warsh", "Henüz başka kıraat yok. İndirmek için: qn reading get warsh");
    }
    mine.into_iter().map(|p| open(q, p)).collect()
}
fn number(v: &Verse) -> String {
    format!("{}:{}", v.surah, v.number)
}
/// Where the numbering differs, the place in the numbering used here.
fn note(q: &Q, v: &Verse) -> Option<String> {
    let k = quran();
    let same = v.hafs.len() == 1 && k.reference(v.hafs[0]) == number(v);
    let here = v.hafs.iter().map(|&h| k.reference(h)).collect::<Vec<_>>().join(", ");
    (!same).then(|| q.say(&format!("In the numbering of Hafs: {here}"), &format!("Hafs numarasıyla: {here}")))
}
fn verse(q: &Q, p: &Published, v: &Verse) -> Value {
    let mut r = json!({ "ref": number(v), "surah": v.surah, "ayah": v.number, "name": q.surah_name(v.surah), "reading": p.id, "text": v.text });
    if let Some(n) = note(q, v) {
        r["note"] = json!(n);
    }
    r
}
fn covering<'a>(r: &'a [Verse], ids: &'a BTreeSet<usize>) -> impl Iterator<Item = &'a Verse> {
    r.iter().filter(|v| v.hafs.iter().any(|h| ids.contains(h)))
}

pub fn list(q: &Q) -> Result {
    let kept = |p: &Published| has(q, &shelf_name(p.id)).unwrap_or_else(|_| packs::open_reading(p.id).is_some());
    let mut rows = vec![json!({ "id": "hafs", "added": true, "kb": Value::Null, "version": "", "source": "Tanzil", "oir": crate::data::oir_link(crate::data::OIR_TEXT), "name": q.say("Asim, as Hafs passed it on; the text here", "Âsım kıraati, Hafs rivayeti; buradaki metin") })];
    rows.extend(READINGS.iter().map(|p| json!({ "id": p.id, "added": kept(p), "kb": p.kb, "version": p.version, "source": p.source, "oir": crate::data::oir_link(p.oir), "name": title(q, p) })));
    Ok(json!({ "count": rows.len(), "readings": rows, "note": q.say("Fetch one: qn reading get <id>", "İndirmek için: qn reading get <no>") }))
}
pub fn get(q: &Q) -> Result {
    let p = known(q, &q.need("id")?)?;
    let name = shelf_name(p.id);
    let Some(raw) = bring(q, p.url, p.sha256)? else { return done(q, "Fetching …", "İndiriliyor …") };
    let v = packs::shape_reading(p.id, &raw).or_else(|e| q.err("reading", &e, &e))?;
    keep(q, &v, json!({ "id": name, "version": p.version }))?;
    done(q, &format!("Added: {}. Read it: qn reading show 1 --reading {}", title(q, p), p.id), &format!("Eklendi: {}. Okumak için: qn reading show 1 --reading {}", title(q, p), p.id))
}
pub fn remove(q: &Q) -> Result {
    let p = known(q, &q.need("id")?)?;
    forget(q, &shelf_name(p.id), &format!("reading get {}", p.id))
}
pub fn info(q: &Q) -> Result {
    let (p, r) = open(q, known(q, &q.need("id")?)?)?;
    let joined = r.iter().filter(|v| v.hafs.len() > 1).count();
    let split: usize = packs::together(&r).iter().filter(|(v, h)| v.len() > h.len()).count();
    Ok(json!({ "id": p.id, "name": title(q, p), "source": p.source, "version": p.version, "oir": p.oir, "oir_url": crate::data::oir_link(p.oir), "ayahs": r.len(), "ayahs_of_hafs": crate::data::AYAHS, "joined": joined, "divided": split }))
}

pub fn show(q: &Q) -> Result {
    let ids: BTreeSet<usize> = q.ayahs()?.into_iter().collect();
    let rows: Vec<Value> = chosen(q)?.iter().flat_map(|(p, r)| covering(r, &ids).map(|v| verse(q, p, v)).collect::<Vec<_>>()).collect();
    Ok(json!({ "ayahs": rows }))
}
/// Every reading under the ayah of Hafs.
pub fn compare(q: &Q) -> Result {
    let (k, open) = (quran(), chosen(q)?);
    let mut rows = vec![];
    for i in q.ayahs()? {
        let a = &k.ayahs[i];
        rows.push(json!({ "ref": k.reference(i), "surah": a.surah, "ayah": a.number, "name": q.surah_name(a.surah), "reading": "hafs", "text": a.text }));
        let one = BTreeSet::from([i]);
        open.iter().for_each(|(p, r)| rows.extend(covering(r, &one).map(|v| verse(q, p, v))));
    }
    Ok(json!({ "ayahs": rows }))
}

struct Difference {
    ayah: usize,
    here: String,
    there: String,
}
/// Words written with other letters, in the ayahs that `keep` lets through.
fn differing(r: &[Verse], keep: impl Fn(usize) -> bool) -> Vec<Difference> {
    let k = quran();
    let mut out = vec![];
    for (verses, ids) in packs::together(r) {
        if !ids.iter().any(|&i| keep(i)) {
            continue;
        }
        // the basmala of al-Fatiha is an ayah in one mushaf and a heading in the other
        let basmala = |i: usize| i == 0 && r[verses.start].hafs.len() > 1;
        let here: Vec<(usize, String)> = ids.iter().filter(|&&i| !basmala(i)).flat_map(|&i| k.ayahs[i].words.iter().map(move |w| (i, text::cut(k.ayahs[i].text, w.start, w.end)))).collect();
        let there: Vec<&str> = r[verses].iter().flat_map(|v| v.text.split_whitespace()).filter(|w| !letters(w).is_empty()).collect();
        let (x, y): (Vec<String>, Vec<String>) = (here.iter().map(|w| letters(&w.1)).collect(), there.iter().map(|w| letters(w)).collect());
        for (a, b) in packs::differences(&x, &y) {
            // the same letters, only divided differently
            if x[a.clone()].concat() == y[b.clone()].concat() {
                continue;
            }
            let ayah = here.get(a.start).or(here.last()).map_or(ids[0], |w| w.0);
            if keep(ayah) {
                out.push(Difference { ayah, here: here[a].iter().map(|w| w.1.as_str()).collect::<Vec<_>>().join(" "), there: there[b].join(" ") });
            }
        }
    }
    out
}
/// The Indo-Pak script is Hafs in another spelling: nothing to compare letter by letter.
fn comparable(q: &Q) -> Result<Vec<Open>> {
    let mut v = chosen(q)?;
    v.retain(|(p, _)| p.id != "indopak");
    if v.is_empty() {
        return q.err("reading", "The Indo-Pak script is the reading of Hafs in another spelling; there is nothing to compare. Try warsh.", "Hint-Pakistan yazımı da Hafs rivayetidir, yalnız imlâsı başkadır; karşılaştırılacak bir şey yok. warsh dene.");
    }
    Ok(v)
}
fn caution(q: &Q) -> String {
    q.say("Found by comparing the letters as they are written. Differences of vowels, hamza or pronunciation alone are not listed, and some rows are only spelling. Read both texts with: qn reading compare",
        "Yazılı harfler karşılaştırılarak bulunur. Yalnız harekede, hemzede ya da okunuşta olan farklar burada yoktur; bazı satırlar da yalnız yazım farkıdır. İki metni birlikte görmek için: qn reading compare")
}
pub fn diff(q: &Q) -> Result {
    let ids: BTreeSet<usize> = q.ayahs()?.into_iter().collect();
    let mut rows: Vec<(usize, Value)> = vec![];
    for (p, r) in comparable(q)? {
        rows.extend(differing(&r, |i| ids.contains(&i)).iter().map(|d| (d.ayah, json!({ "ref": quran().reference(d.ayah), "reading": p.id, "hafs": d.here, "text_there": d.there }))));
    }
    rows.sort_by_key(|r| r.0);
    let total = rows.len();
    let rows: Vec<Value> = rows.into_iter().take(q.limit(0)?).map(|r| r.1).collect();
    if rows.is_empty() {
        return done(q, "No word is written with other letters here.", "Burada başka harflerle yazılan kelime yok.");
    }
    Ok(json!({ "total": total, "rows": rows, "note": caution(q) }))
}
pub fn stats(q: &Q) -> Result {
    let mut rows = vec![];
    for (p, r) in comparable(q)? {
        let d = differing(&r, |_| true);
        let ayahs: BTreeSet<usize> = d.iter().map(|d| d.ayah).collect();
        let surahs: BTreeSet<usize> = ayahs.iter().map(|&i| quran().ayahs[i].surah).collect();
        rows.push(json!({ "reading": p.id, "ayahs": r.len(), "places": d.len(), "different_ayahs": ayahs.len(), "surahs": surahs.len(), "name": title(q, p) }));
    }
    Ok(json!({ "rows": rows, "note": caution(q) }))
}
/// Surahs whose ayahs are counted differently.
pub fn numbers(q: &Q) -> Result {
    let open = chosen(q)?;
    let rows: Vec<Value> = quran().surahs.iter().filter_map(|s| {
        let n: Vec<usize> = open.iter().map(|(_, r)| r.iter().filter(|v| v.surah == s.number).count()).collect();
        let mut v = json!({ "surah": s.number, "name": q.surah_name(s.number), "hafs": s.ayahs });
        open.iter().zip(&n).for_each(|((p, _), n)| v[p.id] = json!(n));
        n.iter().any(|&n| n != s.ayahs).then_some(v)
    }).collect();
    if rows.is_empty() {
        return done(q, "Every surah is counted alike.", "Bütün sureler aynı sayılıyor.");
    }
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
/// The number an ayah has in the other mushafs.
pub fn place(q: &Q) -> Result {
    let open = chosen(q)?;
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| {
        let mut v = json!({ "hafs": quran().reference(i) });
        for (p, r) in &open {
            v[p.id] = json!(r.iter().filter(|x| x.hafs.contains(&i)).map(number).collect::<Vec<_>>().join(", "));
        }
        v
    }).collect();
    Ok(json!({ "rows": rows }))
}
pub fn search(q: &Q) -> Result {
    let query = q.need("query")?;
    if !text::is_arabic(&query) {
        return q.err("arabic", "Search a reading with Arabic letters.", "Kıraat metninde Arap harfleriyle ara.");
    }
    let want: Vec<String> = query.split_whitespace().map(letters).filter(|w| !w.is_empty()).collect();
    let inside: BTreeSet<usize> = q.scope()?.into_iter().collect();
    let mut rows = vec![];
    for (p, r) in chosen(q)? {
        for v in covering(&r, &inside) {
            let words = positions(&v.text);
            let hits: Vec<[usize; 2]> = words.iter().filter(|w| want.iter().any(|x| w.0.contains(x))).map(|w| [w.1, w.2]).collect();
            if want.iter().all(|x| words.iter().any(|w| w.0.contains(x))) {
                let mut row = verse(q, p, v);
                row["hits"] = json!(hits);
                rows.push(row);
            }
        }
    }
    let total = rows.len();
    rows.truncate(q.limit(10)?);
    Ok(json!({ "total": total, "shown": rows.len(), "ayahs": rows }))
}
/// Words with their first and last position, in characters.
fn positions(s: &str) -> Vec<(String, usize, usize)> {
    let (mut out, mut now, mut start) = (vec![], String::new(), 0);
    for (i, c) in s.chars().chain([' ']).enumerate() {
        if !c.is_whitespace() {
            if now.is_empty() {
                start = i;
            }
            now.push(c);
        } else if !now.is_empty() {
            out.push((letters(&now), start, i));
            now.clear();
        }
    }
    out.retain(|w| !w.0.is_empty());
    out
}
