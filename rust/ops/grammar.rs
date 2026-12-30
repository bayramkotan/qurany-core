//! Grammar: what every part of every word is, from the Quranic Arabic Corpus.
use super::act::{bring, done, forget, keep};
use super::find::percent;
use super::plan::four;
use crate::data::quran;
use crate::engine::{Error, Result, Q};
use crate::packs::{self, Grammar, Piece, ROOTS};
use crate::text;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Tag, English, Turkish, Arabic. Other names stand behind a `|`; a name may belong to several tags.
/// The part before the colon tells noun, verb and particle apart where the corpus uses one tag for two things.
pub const TERMS: &[(&str, &str, &str, &str)] = &[
    ("N", "noun", "isim", "اسم"), ("V", "verb", "fiil", "فعل"), ("P", "particle", "harf", "حرف"),
    ("N:PN", "proper noun|name", "özel isim|özel ad", "علم"), ("N:PRON", "pronoun", "zamir", "ضمير"), ("N:DEM", "demonstrative", "işaret ismi", "اسم إشارة"), ("N:REL", "relative pronoun|relative", "ism-i mevsûl|mevsul", "اسم موصول"),
    ("N:T", "adverb of time", "zaman zarfı", "ظرف زمان"), ("N:LOC", "adverb of place", "mekân zarfı", "ظرف مكان"), ("N:COND", "conditional noun|conditional", "şart ismi|şart", "اسم شرط"), ("N:INTG", "interrogative noun|interrogative|question", "soru ismi|soru", "اسم استفهام"),
    ("N:NV", "verb-like noun", "isim fiil", "اسم فعل"), ("N:ACT_PCPL", "active participle", "ism-i fâil", "اسم فاعل"), ("N:PASS_PCPL", "passive participle", "ism-i mef'ûl", "اسم مفعول"), ("N:VN", "verbal noun", "masdar|mastar", "مصدر"),
    ("N:ADJ", "adjective", "sıfat", "نعت"), ("V:PERF", "past|perfect", "mâzî|geçmiş", "ماض"), ("V:IMPF", "present|imperfect", "muzâri|şimdiki", "مضارع"), ("V:IMPV", "command|imperative", "emir", "أمر"), ("V:PASS", "passive", "meçhul|edilgen", "مجهول"),
    ("f1", "form I", "I. bab|sülâsî", "فعل"), ("f2", "form II", "II. bab|tef'îl", "فعّل"), ("f3", "form III", "III. bab|müfâale", "فاعل"), ("f4", "form IV", "IV. bab|if'âl", "أفعل"), ("f5", "form V", "V. bab|tefa'ul", "تفعّل"), ("f6", "form VI", "VI. bab|tefâul", "تفاعل"),
    ("f7", "form VII", "VII. bab|infiâl", "انفعل"), ("f8", "form VIII", "VIII. bab|iftiâl", "افتعل"), ("f9", "form IX", "IX. bab|if'ilâl", "افعلّ"), ("f10", "form X", "X. bab|istif'âl", "استفعل"), ("f11", "form XI", "XI. bab", "افعالّ"),
    ("p1", "first person", "mütekellim|birinci şahıs", "متكلم"), ("p2", "second person", "muhatap|ikinci şahıs", "مخاطب"), ("p3", "third person", "gâib|üçüncü şahıs", "غائب"),
    ("gM", "masculine", "müzekker|eril", "مذكر"), ("gF", "feminine", "müennes|dişil", "مؤنث"), ("nS", "singular", "müfret|tekil", "مفرد"), ("nD", "dual", "tesniye|ikil", "مثنى"), ("nP", "plural", "cemi|çoğul", "جمع"),
    ("N:NOM", "nominative", "merfû", "مرفوع"), ("N:ACC", "accusative", "mansûb", "منصوب"), ("N:GEN", "genitive", "mecrûr", "مجرور"), ("V:IND", "indicative", "merfû", "مرفوع"), ("V:SUBJ", "subjunctive", "mansûb", "منصوب"), ("V:JUS", "jussive", "meczûm", "مجزوم"),
    ("N:INDEF", "indefinite", "nekre|belirsiz", "نكرة"),
    ("P:DET", "definite article|article", "belirlilik takısı|elif lam", "ال التعريف"), ("P:P", "preposition", "harf-i cer|cer harfi", "حرف جر"), ("P:CONJ", "conjunction", "atıf harfi", "حرف عطف"), ("P:REM", "resumption particle", "istînaf harfi", "حرف استئناف"),
    ("P:NEG", "negative particle|negation", "nefy harfi|olumsuzluk", "حرف نفي"), ("P:ACC", "accusative particle", "nasb harfi", "حرف نصب"), ("P:EMPH", "emphatic lam", "te'kid lâmı", "لام التوكيد"), ("P:COND", "conditional particle|conditional", "şart harfi|şart", "حرف شرط"),
    ("P:SUB", "subordinating particle", "masdar harfi", "حرف مصدري"), ("P:RES", "restriction particle", "hasr edatı", "أداة حصر"), ("P:CERT", "particle of certainty", "tahkik harfi", "حرف تحقيق"), ("P:VOC", "vocative particle|vocative", "nidâ harfi|nida", "حرف نداء"),
    ("P:RSLT", "result particle", "şart cevabı harfi", "حرف واقع في جواب الشرط"), ("P:PRO", "prohibition particle|prohibition", "nehiy harfi|nehiy", "حرف نهي"), ("P:PRP", "lam of purpose", "ta'lil lâmı", "لام التعليل"), ("P:CIRC", "circumstantial particle", "hâl harfi", "حرف حال"),
    ("P:SUP", "extra particle", "zâid harf", "حرف زائد"), ("P:PREV", "preventive particle", "mâ-i kâffe", "حرف كاف"), ("P:FUT", "future particle|future", "istikbal harfi|gelecek", "حرف استقبال"), ("P:RET", "retraction particle", "idrab harfi", "حرف إضراب"),
    ("P:EXP", "exception particle|exception", "istisna edatı|istisna", "أداة استثناء"), ("P:CAUS", "particle of cause", "sebep harfi", "حرف سببية"), ("P:AMD", "amendment particle", "istidrak harfi", "حرف استدراك"), ("P:ANS", "answer particle", "cevap harfi", "حرف جواب"),
    ("P:INC", "inceptive particle", "ibtidâ harfi", "حرف ابتداء"), ("P:INT", "particle of interpretation", "tefsir harfi", "حرف تفسير"), ("P:SUR", "surprise particle", "müfâcee harfi", "حرف فجاءة"), ("P:AVR", "aversion particle", "red' harfi", "حرف ردع"),
    ("P:INL", "disconnected letters", "hurûf-ı mukattaa", "حروف مقطعة"), ("P:EXH", "exhortation particle", "tahdid harfi", "حرف تحضيض"), ("P:EXL", "explanation particle", "tafsil harfi", "حرف تفصيل"), ("P:COM", "waw of accompaniment", "maiyyet vâvı", "واو المعية"),
    ("P:EQ", "equalization particle", "tesviye harfi", "حرف تسوية"), ("P:INTG", "interrogative particle|interrogative|question", "soru harfi|soru", "حرف استفهام"), ("P:IMPV", "imperative lam", "emir lâmı", "لام الأمر"), ("P:ATT", "attention particle", "tenbih harfi", "حرف تنبيه"),
    ("P:DIST", "lam of distance", "uzaklık lâmı", "لام البعد"), ("P:ADDR", "particle of address", "hitap harfi", "حرف خطاب"),
    ("kin", "inna and her sisters", "inne ve kardeşleri", "إنّ وأخواتها"), ("kan", "kana and her sisters", "kâne ve kardeşleri", "كان وأخواتها"), ("kad", "kada and her sisters", "kâde ve kardeşleri", "كاد وأخواتها"),
];

fn table(q: &Q) -> Result<Arc<Grammar>> {
    packs::grammar().ok_or_else(|| Error {
        code: "meal_not_loaded",
        message: q.say("The grammar is fetched once, under its own licence: qn grammar get", "Dilbilgisi verisi kendi lisansıyla ayrıca bir kez indirilir: qn grammar get"),
        meal: Some("grammar".into()),
    })
}
fn term(key: &str) -> Option<usize> {
    TERMS.iter().position(|t| t.0 == key)
}
/// `V|IMPF|VF:1|1P|MOOD:IND` -> the terms it stands for.
fn terms_of(tags: &str) -> Vec<usize> {
    let mut it = tags.split('|');
    let class = it.next().unwrap_or("");
    let mut out: Vec<usize> = term(class).into_iter().collect();
    let mut first = true;
    for t in it {
        let plain = t.strip_prefix("MOOD:").unwrap_or(t);
        // the first tag of a particle says which one it is; the letter P is also a number
        let named = (class != "P" || first).then(|| term(&format!("{class}:{plain}"))).flatten();
        first = false;
        match (named, t.strip_prefix("VF:"), t.strip_prefix("FAM:")) {
            (Some(x), ..) => out.push(x),
            (_, Some(f), _) => out.extend(term(&format!("f{f}"))),
            (.., Some(f)) => out.extend(term(match text::fold(f).as_str() { "كان" => "kan", "كاد" => "kad", _ => "kin" })),
            _ if class != "P" && t.len() <= 3 && t.chars().all(|c| "123MFSDP".contains(c)) => {
                out.extend(t.chars().filter_map(|c| term(&format!("{}{c}", match c { '1'..='3' => "p", 'M' | 'F' => "g", _ => "n" }))));
            }
            _ => {}
        }
    }
    out
}
fn name(q: &Q, t: usize) -> &'static str {
    let t = &TERMS[t];
    (if q.tr { t.2 } else { t.1 }).split('|').next().unwrap()
}
/// (noun, verb or particle; all the rest)
fn say(q: &Q, terms: &[usize]) -> (&'static str, String) {
    (terms.first().map_or("", |t| name(q, *t)), terms.iter().skip(1).map(|t| name(q, *t)).collect::<Vec<_>>().join(", "))
}

/// What was asked for: each entry is a choice of terms, one of which must hold; `lemma` a dictionary form.
struct Wish {
    terms: Vec<Vec<usize>>,
    lemma: Vec<String>,
}
impl Wish {
    fn fits(&self, g: &Grammar, terms: &[usize], p: &Piece) -> bool {
        self.terms.iter().all(|c| c.iter().any(|t| terms.contains(t))) && self.lemma.iter().all(|l| text::fold(&g.lemmas[p.lemma]) == *l)
    }
}
fn wish(q: &Q) -> Result<Wish> {
    let query = q.need("kinds")?;
    let words: Vec<String> = text::tokens(&query).into_iter().map(|t| t.word).collect();
    let names: Vec<(Vec<String>, usize)> = TERMS.iter().enumerate().flat_map(|(i, t)| {
        [t.1, t.2, t.3].into_iter().flat_map(|n| n.split('|')).chain([t.0.rsplit(':').next().unwrap()]).map(move |n| (text::tokens(n).into_iter().map(|t| t.word).collect::<Vec<_>>(), i)).collect::<Vec<_>>()
    }).filter(|n| !n.0.is_empty()).collect();
    let (mut at, mut out) = (0, Wish { terms: vec![], lemma: vec![] });
    while at < words.len() {
        let fit = |n: &&(Vec<String>, usize)| words[at..].starts_with(&n.0);
        let long = names.iter().filter(fit).map(|n| n.0.len()).max().unwrap_or(0);
        if long > 0 {
            out.terms.push(names.iter().filter(fit).filter(|n| n.0.len() == long).map(|n| n.1).collect());
            at += long;
        } else if text::is_arabic(&words[at]) {
            out.lemma.push(words[at].clone());
            at += 1;
        } else {
            let w = &words[at];
            let near = crate::engine::closest(w, names.iter().filter(|n| n.0.len() == 1).map(|n| n.0[0].as_str())).map_or(String::new(), |n| format!(" {n}?"));
            return q.err("kind", format!("\"{w}\" is not a term of grammar here.{near} All: qn grammar kinds"), format!("\"{w}\" burada bir dilbilgisi terimi değil.{near} Hepsi: qn grammar kinds"));
        }
    }
    Ok(out)
}

struct Place {
    ayah: usize,
    word: usize,
    piece: Piece,
}
fn at(p: &Place) -> String {
    format!("{}:{}", quran().reference(p.ayah), p.word + 1)
}
fn written(ayah: usize, word: usize) -> String {
    let a = &quran().ayahs[ayah];
    text::cut(a.text, a.words[word].start, a.words[word].end)
}
fn meaning(g: &Grammar) -> Vec<Vec<usize>> {
    g.tags.iter().map(|t| terms_of(t)).collect()
}
fn found(q: &Q, g: &Grammar, m: &[Vec<usize>]) -> Result<Vec<Place>> {
    let w = wish(q)?;
    let mut out = vec![];
    for i in q.scope()? {
        for (n, parts) in g.words[i].iter().enumerate() {
            if let Some(p) = parts.iter().find(|p| w.fits(g, &m[p.tags], p)) {
                out.push(Place { ayah: i, word: n, piece: *p });
            }
        }
    }
    Ok(out)
}

pub fn get(q: &Q) -> Result {
    let Some(raw) = bring(q, ROOTS.url, ROOTS.sha256)? else { return done(q, "Fetching the grammar (6 MB) …", "Dilbilgisi verisi indiriliyor (6 MB) …") };
    let v = packs::shape_grammar(&raw).or_else(|e| q.err("grammar", &e, &e))?;
    keep(q, &v, json!({ "id": "grammar", "version": ROOTS.version }))?;
    // the roots lie in the same file
    let v = packs::shape_roots(&raw).or_else(|e| q.err("roots", &e, &e))?;
    keep(q, &v, json!({ "id": ROOTS.id, "version": ROOTS.version }))?;
    let g = table(q)?;
    Ok(json!({ "words": g.words.iter().map(Vec::len).sum::<usize>(), "pieces": g.words.iter().flatten().map(Vec::len).sum::<usize>(), "source": "Quranic Arabic Corpus 0.4, corpus.quran.com", "licence": "GNU GPL",
        "note": q.say("Copyright Kais Dukes, in the corrected edition of github.com/mustafa0x/quran-morphology. The roots came along. Try: qn grammar of 1:5", "Telif hakkı Kais Dukes'indir; github.com/mustafa0x/quran-morphology'deki düzeltilmiş hâli. Kökler de geldi. Dene: qn grammar of 1:5") }))
}
pub fn remove(q: &Q) -> Result {
    forget(q, "grammar", "grammar get")
}

fn parts(q: &Q, g: &Grammar, m: &[Vec<usize>], ayah: usize, word: usize) -> Vec<Value> {
    g.words[ayah][word].iter().enumerate().map(|(n, p)| {
        let (kind, detail) = say(q, &m[p.tags]);
        let here = Place { ayah, word, piece: *p };
        json!({ "at": if n == 0 { at(&here) } else { String::new() }, "kind": kind, "detail": detail, "word": if n == 0 { written(ayah, word) } else { String::new() }, "piece": g.forms[p.form], "lemma": g.lemmas[p.lemma] })
    }).collect()
}
pub fn of(q: &Q) -> Result {
    let g = table(q)?;
    let m = meaning(&g);
    let rows: Vec<Value> = q.ayahs()?.into_iter().flat_map(|i| (0..g.words[i].len()).flat_map(|w| parts(q, &g, &m, i, w)).collect::<Vec<_>>()).collect();
    Ok(json!({ "rows": rows }))
}
pub fn random(q: &Q) -> Result {
    let g = table(q)?;
    let (ids, mut rng) = (q.scope()?, q.rng()?);
    let i = ids[rng.below(ids.len())];
    let w = rng.below(g.words[i].len());
    Ok(json!({ "ref": quran().reference(i), "seed": rng.seed, "rows": parts(q, &g, &meaning(&g), i, w) }))
}
/// Every term with its Arabic name and how often it occurs.
pub fn kinds(q: &Q) -> Result {
    let g = table(q)?;
    let m = meaning(&g);
    let mut n = vec![0usize; TERMS.len()];
    for i in q.scope()? {
        g.words[i].iter().flatten().flat_map(|p| &m[p.tags]).for_each(|t| n[*t] += 1);
    }
    let rows: Vec<Value> = TERMS.iter().enumerate().filter(|(i, _)| n[*i] > 0).map(|(i, t)| {
        let class = match t.0.split_once(':') { Some((c, _)) => term(c).map_or("", |c| name(q, c)), None => "" };
        json!({ "times": n[i], "kind": class, "name": name(q, i), "arabic": t.3 })
    }).collect();
    Ok(json!({ "count": rows.len(), "kinds": rows, "note": q.say("Join them freely: qn grammar find 'command plural' --in 2", "İstediğin gibi birleştir: qn grammar find 'emir çoğul' --in 2") }))
}
pub fn find(q: &Q) -> Result {
    let g = table(q)?;
    let mut by: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    let p = found(q, &g, &meaning(&g))?;
    let words = p.len();
    p.into_iter().for_each(|p| by.entry(p.ayah).or_default().push(p.word));
    let meals = q.meals()?;
    let rows: Vec<Value> = by.iter().take(q.limit(10)?).map(|(&i, w)| {
        let mut v = q.ayah(i, &meals);
        v["hits"] = w.iter().map(|&n| { let w = &quran().ayahs[i].words[n]; json!([w.start, w.end]) }).collect();
        v
    }).collect();
    Ok(json!({ "words": words, "total": by.len(), "shown": rows.len(), "ayahs": rows }))
}
/// The words of a kind, by dictionary form.
pub fn words(q: &Q) -> Result {
    let g = table(q)?;
    let p = found(q, &g, &meaning(&g))?;
    let mut by: BTreeMap<usize, (usize, usize)> = BTreeMap::new();
    p.iter().for_each(|p| by.entry(p.piece.lemma).or_insert((0, p.ayah)).0 += 1);
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by_key(|x| (std::cmp::Reverse(x.1.0), x.1.1));
    let rows: Vec<Value> = v.iter().take(q.limit(30)?).map(|(l, (n, i))| json!({ "times": n, "percent": percent(*n, p.len()), "first": quran().reference(*i), "lemma": g.lemmas[*l] })).collect();
    Ok(json!({ "words": p.len(), "total": v.len(), "rows": rows }))
}
pub fn surahs(q: &Q) -> Result {
    let g = table(q)?;
    let mut by: BTreeMap<usize, usize> = BTreeMap::new();
    found(q, &g, &meaning(&g))?.iter().for_each(|p| *by.entry(quran().ayahs[p.ayah].surah).or_default() += 1);
    let rows: Vec<Value> = by.iter().map(|(&s, &n)| {
        let k = &quran().surahs[s - 1];
        let all: usize = (k.first..k.first + k.ayahs).map(|i| g.words[i].len()).sum();
        json!({ "surah": s, "name": q.surah_name(s), "times": n, "per_100_words": (n as f64 * 1000.0 / all as f64).round() / 10.0 })
    }).collect();
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
/// How a passage is built: its nouns, verbs and particles, tenses, persons.
pub fn stats(q: &Q) -> Result {
    let g = table(q)?;
    let m = meaning(&g);
    let ids: Vec<usize> = match q.get("ref") {
        Some(r) => q.parse(&r)?.into_iter().flat_map(|(a, b)| a..=b).collect(),
        None => (0..crate::data::AYAHS).collect(),
    };
    let mut n = vec![0usize; TERMS.len()];
    let (mut words, mut parts) = (0, 0);
    for i in ids {
        words += g.words[i].len();
        for p in g.words[i].iter().flatten() {
            parts += 1;
            m[p.tags].iter().for_each(|t| n[*t] += 1);
        }
    }
    let c = |k: &str| n[term(k).unwrap()];
    let groups: [&[&str]; 6] = [&["N", "V", "P"], &["V:PERF", "V:IMPF", "V:IMPV"], &["p1", "p2", "p3"], &["nS", "nD", "nP"], &["gM", "gF"], &["N:NOM", "N:ACC", "N:GEN"]];
    let rows: Vec<Value> = groups.iter().flat_map(|k| {
        let all: usize = k.iter().map(|k| c(k)).sum();
        k.iter().map(|k| json!({ "name": name(q, term(k).unwrap()), "times": c(k), "percent": percent(c(k), all), "arabic": TERMS[term(k).unwrap()].3 })).collect::<Vec<_>>()
    }).collect();
    Ok(json!({ "words": words, "pieces": parts, "rows": rows }))
}
/// The forms of a verb that occur, in the order of a conjugation table.
pub fn conjugate(q: &Q) -> Result {
    let g = table(q)?;
    let m = meaning(&g);
    let want = text::fold(&q.need("verb")?);
    if !text::is_arabic(&want) {
        return q.err("arabic", "Write the verb in Arabic letters, as in: qn grammar conjugate قال", "Fiili Arap harfleriyle yaz: qn grammar conjugate قال");
    }
    let verb = term("V").unwrap();
    /// How often, first at which ayah and word, and the dictionary form.
    type Seen = (usize, usize, usize, usize);
    let mut by: BTreeMap<(Vec<usize>, usize), Seen> = BTreeMap::new();
    for i in q.scope()? {
        for (w, parts) in g.words[i].iter().enumerate() {
            for p in parts.iter().filter(|p| m[p.tags][0] == verb && text::fold(&g.lemmas[p.lemma]) == want) {
                by.entry((m[p.tags][1..].to_vec(), p.form)).or_insert((0, i, w, p.lemma)).0 += 1;
            }
        }
    }
    if by.is_empty() {
        return q.err("verb", format!("\"{want}\" does not occur as a verb. Its dictionary form is asked for: the past, he."), format!("\"{want}\" fiil olarak geçmiyor. Sözlük biçimini yaz: geçmiş zaman, o."));
    }
    // by dictionary form first, so that علم and علّم stay apart
    let mut v: Vec<_> = by.into_iter().collect();
    v.sort_by(|a, b| (a.1.3, &a.0.0).cmp(&(b.1.3, &b.0.0)));
    let rows: Vec<Value> = v.iter().map(|((t, f), (n, i, w, l))| json!({ "times": n, "first": at(&Place { ayah: *i, word: *w, piece: Piece { form: 0, tags: 0, lemma: 0 } }), "detail": t.iter().map(|t| name(q, *t)).collect::<Vec<_>>().join(", "), "written": g.forms[*f], "lemma": g.lemmas[*l] })).collect();
    Ok(json!({ "times": v.iter().map(|x| x.1.0).sum::<usize>(), "total": rows.len(), "rows": rows }))
}
pub fn quiz(q: &Q) -> Result {
    let g = table(q)?;
    let m = meaning(&g);
    let (ids, mut rng) = (q.scope()?, q.rng()?);
    // the last noun or verb of a word is its core; pronouns hang on it
    let pron = term("N:PRON").unwrap();
    let particle = term("P").unwrap();
    let core = |i: usize, w: usize| g.words[i][w].iter().find(|p| !m[p.tags].contains(&pron) && m[p.tags].len() > 2 && m[p.tags][0] != particle);
    let all: Vec<(usize, usize)> = ids.iter().flat_map(|&i| (0..g.words[i].len()).map(move |w| (i, w))).filter(|&(i, w)| core(i, w).is_some()).collect();
    if all.is_empty() {
        return q.err("range", "Choose a longer passage.", "Daha uzun bir bölüm seç.");
    }
    let line = |t: usize| { let (k, d) = say(q, &m[t]); format!("{k}: {d}") };
    let (i, w) = all[rng.below(all.len())];
    let right = core(i, w).unwrap().tags;
    let same: Vec<usize> = (0..g.tags.len()).filter(|t| m[*t].len() > 2 && m[*t][0] == m[right][0] && !m[*t].contains(&pron)).collect();
    let v = json!({ "question": q.say("What is this word?", "Bu kelime nedir?"), "ref": quran().reference(i), "text": written(i, w) });
    four(q, &mut rng, line(right), |r| line(same[r.below(same.len())]), v)
}
