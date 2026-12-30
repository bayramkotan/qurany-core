//! References, text tools, audio links, export, and what the program says about itself.
use crate::cli;
use crate::data::{self, quran, AYAHS};
use crate::engine::{closest, Result, Q};
use crate::registry::{turkish, COMMANDS, GROUPS, OPTIONS};
use crate::{refs, sha256, text};
use serde_json::{json, Value};

pub fn ref_parse(q: &Q) -> Result {
    let k = quran();
    let rows: Vec<Value> = q.spans()?.into_iter().map(|(a, b)| json!({ "ref": refs::write(a, b), "from": k.reference(a), "to": k.reference(b), "ayahs": b - a + 1, "ids": if a == b { (a + 1).to_string() } else { format!("{}-{}", a + 1, b + 1) } })).collect();
    Ok(json!({ "rows": rows }))
}
pub fn ref_expand(q: &Q) -> Result {
    let v: Vec<String> = q.ayahs()?.into_iter().map(|i| quran().reference(i)).collect();
    Ok(json!({ "count": v.len(), "refs": v }))
}
pub fn ref_id(q: &Q) -> Result {
    let i = q.first()?;
    Ok(json!({ "ref": quran().reference(i), "id": i + 1 }))
}
pub fn ref_from_id(q: &Q) -> Result {
    let i = q.within("id", None, 1, AYAHS)? - 1;
    Ok(json!({ "id": i + 1, "ref": quran().reference(i), "surah": q.surah_name(quran().ayahs[i].surah) }))
}
pub fn ref_distance(q: &Q) -> Result {
    let s = q.spans()?;
    if s.len() != 2 {
        return q.err("ref", "Give two references with a comma: 2:255, 3:18", "Virgülle iki yer ver: 2:255, 3:18");
    }
    let (a, b) = (s[0].0.min(s[1].0), s[0].0.max(s[1].0));
    let k = quran();
    Ok(json!({ "from": k.reference(a), "to": k.reference(b), "ayahs": b - a, "words": k.ayahs[a..b].iter().map(|a| a.words.len()).sum::<usize>(), "pages": k.part("page", b) - k.part("page", a) }))
}
pub fn ref_link(q: &Q) -> Result {
    let i = q.first()?;
    let (s, a) = (quran().ayahs[i].surah, quran().ayahs[i].number);
    Ok(json!({ "ref": format!("{s}:{a}"), "tanzil": format!("https://tanzil.net/#{s}:{a}"), "quran_com": format!("https://quran.com/{s}/{a}"), "quranenc": format!("https://quranenc.com/{}/browse/{}/{s}/{a}", if q.tr { "tr" } else { "en" }, if q.tr { "turkish_shahin" } else { "english_rwwad" }) }))
}
pub fn ref_random(q: &Q) -> Result {
    let (mut rng, scope) = (q.rng()?, q.scope()?);
    let i = scope[rng.below(scope.len())];
    Ok(json!({ "ref": quran().reference(i), "surah": q.surah_name(quran().ayahs[i].surah), "seed": rng.seed }))
}

pub fn text_strip(q: &Q) -> Result {
    Ok(json!({ "content": text::strip(&q.need("text")?) }))
}
pub fn text_fold(q: &Q) -> Result {
    Ok(json!({ "content": text::fold(&q.need("text")?) }))
}
pub fn text_digits(q: &Q) -> Result {
    let s = q.need("text")?;
    let out: String = s.chars().map(|c| match c {
        '0'..='9' => char::from_u32(c as u32 - 0x30 + 0x660).unwrap(),
        '٠'..='٩' => char::from_u32(c as u32 - 0x660 + 0x30).unwrap(),
        '۰'..='۹' => char::from_u32(c as u32 - 0x6f0 + 0x30).unwrap(),
        c => c,
    }).collect();
    Ok(json!({ "content": out }))
}
pub fn text_marks(q: &Q) -> Result {
    let s = q.need("text")?;
    let mut rows: Vec<(char, usize)> = vec![];
    for c in s.chars().filter(|c| !c.is_whitespace()) {
        match rows.iter_mut().find(|r| r.0 == c) {
            Some(r) => r.1 += 1,
            None => rows.push((c, 1)),
        }
    }
    Ok(json!({ "count": rows.len(), "rows": rows.iter().map(|(c, n)| json!({ "sign": if text::is_harakat(*c) { format!("ـ{c}") } else { c.to_string() }, "code": format!("U+{:04X}", *c as u32), "times": n })).collect::<Vec<_>>() }))
}
/// The bytes of the Tanzil file, so that anybody can see the text is the original.
pub const TEXT_SHA256: &str = "fe8fd2e0ae4fd4c2d53975e7fce4da96480c7347d872adeaf71d2aac37d5e5a2";
pub fn text_checksum(_: &Q) -> Result {
    let now = sha256::hex(data::raw().join("\n").as_bytes());
    Ok(json!({ "text": "Tanzil Uthmani", "ayahs": AYAHS, "sha256": now, "expected": TEXT_SHA256, "intact": now == TEXT_SHA256 }))
}

pub(super) fn reciter(q: &Q) -> Result<String> {
    let s = q.get("reciter").or_else(|| q.host.borrow().config("reciter")).unwrap_or_else(|| "Alafasy_128kbps".into());
    let all = data::reciters();
    let id = |r: &Value| r[0].as_str().unwrap_or("").to_string();
    let key = s.to_lowercase();
    // the best quality of the reciter whose name was given
    let mut found: Vec<&Value> = all.iter().filter(|r| id(r).to_lowercase() == key).collect();
    if found.is_empty() {
        found = all.iter().filter(|r| id(r).to_lowercase().contains(&key) || r[1].as_str().unwrap_or("").to_lowercase().contains(&key)).collect();
        found.sort_by_key(|r| std::cmp::Reverse(r[2].as_u64()));
    }
    match found.first() {
        Some(r) => Ok(id(r)),
        None => q.err("reciter", format!("No reciter \"{s}\". `qn audio reciters` shows them all."), format!("\"{s}\" diye bir okuyucu yok. Hepsi: `qn audio reciters`")),
    }
}
pub(super) fn urls(q: &Q) -> Result<Vec<(usize, String)>> {
    let r = reciter(q)?;
    Ok(q.ayahs()?.into_iter().map(|i| (i, format!("https://everyayah.com/data/{r}/{:03}{:03}.mp3", quran().ayahs[i].surah, quran().ayahs[i].number))).collect())
}
pub fn audio_reciters(q: &Q) -> Result {
    let key = q.get("query").unwrap_or_default().to_lowercase();
    let rows: Vec<Value> = data::reciters().iter().filter(|r| r[1].as_str().unwrap().to_lowercase().contains(&key)).map(|r| json!({ "id": r[0], "name": r[1], "kbps": r[2] })).collect();
    Ok(json!({ "count": rows.len(), "reciters": rows }))
}
pub fn audio_url(q: &Q) -> Result {
    Ok(json!({ "rows": urls(q)?.into_iter().map(|(i, u)| json!({ "ref": quran().reference(i), "url": u })).collect::<Vec<_>>() }))
}
pub fn audio_playlist(q: &Q) -> Result {
    let mut out = "#EXTM3U".to_string();
    for (i, u) in urls(q)? {
        out += &format!("\n#EXTINF:-1,{} {}\n{u}", q.surah_name(quran().ayahs[i].surah), quran().reference(i));
    }
    Ok(json!({ "content": out }))
}

// ---- export

pub(super) fn sources(q: &Q) -> Result<String> {
    let mut s = "Tanzil Uthmani, tanzil.net (CC BY 3.0)".to_string();
    let mut records = vec![data::OIR_TEXT.to_string()];
    for (m, _) in q.meals()? {
        s += &format!("; {} ({}{}{})", m.name, m.source, if m.version.is_empty() { "" } else { " v" }, m.version);
        if !m.oir.is_empty() && !records.contains(&m.oir) {
            records.push(m.oir);
        }
    }
    s += &format!("; {}", records.iter().map(|r| data::oir_link(r)).collect::<Vec<_>>().join(", "));
    Ok(s)
}
pub fn export_markdown(q: &Q) -> Result {
    let meals = q.meals()?;
    let (mut out, mut surah) = (String::new(), 0);
    for i in q.ayahs()? {
        let a = &quran().ayahs[i];
        if a.surah != surah {
            surah = a.surah;
            out += &format!("## {surah}. {}\n\n", q.surah_name(surah));
        }
        out += &format!("**{}** {}\n\n", quran().reference(i), a.text);
        for (m, t) in &meals {
            out += &format!("> {}{}\n\n", t.text[i].trim().replace('\n', "\n> "), if meals.len() > 1 { format!(" *({})*", m.name) } else { String::new() });
        }
    }
    Ok(json!({ "content": format!("{out}*{}*", sources(q)?) }))
}
pub fn export_text(q: &Q) -> Result {
    let meals = q.meals()?;
    let mut out = String::new();
    for i in q.ayahs()? {
        out += &format!("{}|{}\n", quran().reference(i), quran().ayahs[i].text);
        for (m, t) in &meals {
            out += &format!("{}|{}|{}\n", quran().reference(i), m.id, t.text[i].trim().replace('\n', " "));
        }
    }
    Ok(json!({ "content": format!("{out}# {}", sources(q)?) }))
}
pub fn export_json(q: &Q) -> Result {
    let v = q.list(q.ayahs()?)?;
    Ok(json!({ "content": serde_json::to_string_pretty(&json!({ "sources": sources(q)?, "ayahs": v["ayahs"] })).unwrap() }))
}
fn table(q: &Q, sep: char) -> Result {
    let meals = q.meals()?;
    let cell = |s: &str| if sep == '\t' { s.replace(['\t', '\n'], " ") } else { format!("\"{}\"", s.replace('"', "\"\"")) };
    let mut rows = vec![["surah", "ayah", "text"].into_iter().map(String::from).chain(meals.iter().map(|(m, _)| m.id.clone())).collect::<Vec<_>>().join(&sep.to_string())];
    for i in q.ayahs()? {
        let a = &quran().ayahs[i];
        rows.push([a.surah.to_string(), a.number.to_string(), cell(a.text)].into_iter().chain(meals.iter().map(|(_, t)| cell(&t.text[i]))).collect::<Vec<_>>().join(&sep.to_string()));
    }
    Ok(json!({ "content": rows.join("\n") }))
}
pub fn export_csv(q: &Q) -> Result {
    table(q, ',')
}
pub fn export_tsv(q: &Q) -> Result {
    table(q, '\t')
}
pub fn export_html(q: &Q) -> Result {
    let meals = q.meals()?;
    let esc = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    let mut out = String::from("<!doctype html>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width\">\n<style>\nbody{max-width:42rem;margin:3rem auto;padding:0 1rem;font:1.05rem/1.7 Georgia,serif;color:#1d2a26;background:#fbfaf5}\nh2{margin:3rem 0 1rem;font-weight:400}\n.ar{font:1.9rem/2.3 \"Amiri Quran\",\"KFGQPC HAFS Uthmanic Script\",\"Scheherazade New\",serif;text-align:right}\n.no{color:#1c6b5a;font-size:.9rem}\nfooter{margin-top:3rem;color:#5d6b66;font-size:.85rem}\n</style>\n");
    let mut surah = 0;
    for i in q.ayahs()? {
        let a = &quran().ayahs[i];
        if a.surah != surah {
            surah = a.surah;
            out += &format!("<h2>{surah}. {}</h2>\n", esc(q.surah_name(surah)));
        }
        out += &format!("<p class=\"ar\" lang=\"ar\" dir=\"rtl\">{}</p>\n", a.text);
        for (m, t) in &meals {
            out += &format!("<p lang=\"{}\" dir=\"auto\"><span class=\"no\">{}</span> {}</p>\n", m.lang, quran().reference(i), esc(t.text[i].trim()));
        }
    }
    Ok(json!({ "content": format!("{out}<footer>{}</footer>", esc(&sources(q)?)) }))
}

// ---- about the program

pub fn info_about(q: &Q) -> Result {
    Ok(json!({ "name": "qurany", "version": env!("CARGO_PKG_VERSION"), "commands": COMMANDS.len(), "groups": GROUPS.len(), "translations": data::meals().len(), "ayahs": AYAHS,
        "home": "https://github.com/bayramkotan/qurany-core", "licence": q.say("code MIT; texts keep their own terms, see qn info sources", "kod MIT; metinlerin kendi koşulları var: qn info sources") }))
}
pub fn info_sources(q: &Q) -> Result {
    let text = data::oir_link(data::OIR_TEXT);
    let mut rows = vec![
        json!({ "what": q.say("Arabic text", "Arapça metin"), "source": "Tanzil Project, tanzil.net", "terms": "CC BY 3.0", "oir": text }),
        json!({ "what": q.say("Tajweed marks", "Tecvid işaretleri"), "source": "github.com/cpfair/quran-tajweed", "terms": "CC BY 4.0" }),
        json!({ "what": q.say("Rukus, manzils", "Rükû ve menziller"), "source": "github.com/quran-center/quran-meta", "terms": "MIT" }),
        json!({ "what": q.say("Roots (fetched on request)", "Kökler (istenince indirilir)"), "source": "Quranic Arabic Corpus 0.4, Kais Dukes, corpus.quran.com", "terms": "GNU GPL" }),
        json!({ "what": q.say("Grammar (fetched on request)", "Dilbilgisi (istenince indirilir)"), "source": "Quranic Arabic Corpus 0.4, Kais Dukes, corpus.quran.com", "terms": "GNU GPL" }),
        json!({ "what": q.say("34 commentaries (fetched when read)", "34 tefsir (okununca indirilir)"), "source": "openislamicrepo.com, github.com/spa5k/tafsir_api", "terms": q.say("MIT, as stated there; authors died before 1375 AH", "orada yazıldığı üzere MIT; müellifler h. 1375'ten önce vefat etti"), "oir": q.say("see qn tafsir list", "bkz. qn tafsir list") }),
        json!({ "what": q.say("Other readings (fetched on request)", "Diğer kıraatler (istenince indirilir)"), "source": "quranpedia.net", "terms": q.say("free to use, text unchanged", "serbest kullanım, metin değiştirilmeden"), "oir": text }),
        json!({ "what": q.say("Indo-Pak script (fetched on request)", "Hint-Pakistan yazımı (istenince indirilir)"), "source": "github.com/DigitalKhatt", "terms": "MIT", "oir": text }),
        json!({ "what": q.say("Recitation links", "Tilavet bağlantıları"), "source": "everyayah.com", "terms": q.say("linked only", "yalnız bağlantı") }),
    ];
    rows.extend(data::meals().iter().map(|m| json!({ "what": m.id, "source": format!("{}{}{}", m.source, if m.publisher.is_empty() { "" } else { ", " }, m.publisher), "terms": if m.version.is_empty() { q.say("public domain", "kamu malı") } else { format!("v{}, {}", m.version, q.say("unchanged, with credit", "değiştirilmeden, kaynak gösterilerek")) }, "oir": data::oir_link(&m.oir) })));
    rows.iter_mut().filter(|r| r["oir"].is_null()).for_each(|r| r["oir"] = json!(""));
    Ok(json!({ "rows": rows }))
}
/// Is there a newer version? The host may name the program that brings it.
pub fn info_update(q: &Q) -> Result {
    q.state()?;
    let mine = env!("CARGO_PKG_VERSION");
    let mut h = q.host.borrow_mut();
    let Some(got) = h.fetched.take() else {
        h.fetch = Some(match h.via.as_str() {
            "npm" => "https://registry.npmjs.org/qurany-js/latest",
            // all packages are published together
            _ => "https://pypi.org/pypi/qurany/json",
        }.into());
        return Ok(json!({ "note": q.say("Looking for a newer version …", "Yeni sürüme bakılıyor …") }));
    };
    let v: Value = serde_json::from_str(&got).unwrap_or_default();
    let latest = [&v["info"]["version"], &v["version"]].iter().find_map(|v| v.as_str()).unwrap_or("").to_string();
    let parts = |s: &str| -> Option<Vec<u64>> { s.split('.').map(|n| n.parse().ok()).collect() };
    let Some(there) = parts(&latest) else {
        return q.err("changed", "The answer about the newest version could not be read. Try again later.", "En yeni sürümle ilgili cevap okunamadı. Sonra yeniden dene.");
    };
    let newer = parts(mine).is_some_and(|m| there > m);
    let line = h.upgrade.join(" ");
    let note = if !newer {
        q.say("This is the newest version.", "En yeni sürüm bu.")
    } else if line.is_empty() {
        let (page, how) = ("https://github.com/bayramkotan/qurany-core/releases/latest", "pip install --upgrade qurany | npm install -g qurany-js@latest | cargo install qurany");
        q.say(&format!("Version {latest} is there. The way you installed it brings it: {how}\nThe program alone: {page}"), &format!("{latest} sürümü çıktı. Nasıl kurduysan öyle güncelle: {how}\nYalnız program: {page}"))
    } else if q.flag("check") {
        q.say(&format!("Version {latest} is there. To install it: qn update"), &format!("{latest} sürümü çıktı. Kurmak için: qn update"))
    } else if h.os == "windows" {
        // a running program cannot be replaced there
        q.say(&format!("Version {latest} is there. Install it with: {line}"), &format!("{latest} sürümü çıktı. Kurmak için: {line}"))
    } else {
        let run = h.upgrade.clone();
        h.run.push(run);
        q.say(&format!("{mine} → {latest}: {line}"), &format!("{mine} → {latest}: {line}"))
    };
    Ok(json!({ "version": mine, "latest": latest, "newer": newer, "note": note }))
}
/// What was written by hand for this program and comes from no published source.
pub fn info_review(q: &Q) -> Result {
    let k = data::quran();
    let (t, tr) = (|a: &'static str, b: &'static str| if q.tr { b } else { a }, q.tr);
    let mut rows: Vec<(&str, &str, String, String)> = vec![];
    rows.extend(super::plan::RULES.iter().map(|r| ("tajweed", t("Tajweed rule", "Tecvid kuralı"), t(r.1, r.2).to_string(), t(r.3, r.4).to_string())));
    if tr {
        rows.extend(k.surahs.iter().map(|s| ("surah", "Sure adının anlamı", format!("{}. {} ({})", s.number, s.turkish, s.arabic), s.anlam.to_string())));
    }
    rows.extend(super::names::overview(tr).into_iter().map(|(name, text)| ("name", t("Name", "Ad"), name, text)));
    let schools = super::explore::sajda_schools(q)?;
    rows.extend(schools["rows"].as_array().into_iter().flatten().map(|r| {
        let who = [("hanafi", t("Hanafi", "Hanefî")), ("shafii", t("Shafi'i", "Şâfiî")), ("maliki", t("Maliki", "Mâlikî")), ("hanbali", t("Hanbali", "Hanbelî"))];
        ("sajda", t("Prostration", "Secde ayeti"), format!("{} {}", r["surah"].as_str().unwrap_or(""), r["ref"].as_str().unwrap_or("")), who.iter().filter(|w| r[w.0] == true).map(|w| w.1).collect::<Vec<_>>().join(", "))
    }));
    rows.push(("sajda", t("Prostration", "Secde ayeti"), t("Remark", "Not").into(), schools["note"].as_str().unwrap_or("").into()));
    rows.extend(COMMANDS.iter().filter(|c| c.group == "hifz").map(|c| ("hifz", t("Memorising", "Ezber"), format!("qn hifz {}", c.name), t(c.en, c.tr).to_string())));
    rows.extend(super::grammar::TERMS.iter().map(|g| ("grammar", t("Grammar term", "Dilbilgisi terimi"), g.3.to_string(), t(g.1, g.2).replace('|', ", "))));
    rows.extend(crate::packs::tafsirs().iter().map(|x| ("tafsir", t("Commentary", "Tefsir"), x.ar.clone(), if tr { format!("{}, {}, {} {}", x.tr, x.author_tr, "ö.", x.died) } else { format!("{}, {}, d. {}", x.en, x.author_en, x.died) })));
    rows.extend(super::ask::overview(q).into_iter().map(|(name, text)| ("ask", t("Question", "Soru"), name, text)));
    if let Some(kind) = q.get("kind") {
        rows.retain(|r| r.0 == kind);
        if rows.is_empty() {
            return q.err("kind", "There are: tajweed, surah, name, sajda, hifz, grammar, tafsir, ask.", "Olanlar: tajweed, surah, name, sajda, hifz, grammar, tafsir, ask.");
        }
    }
    Ok(json!({ "count": rows.len(), "rows": rows.iter().map(|r| json!({ "kind": r.1, "about": r.2, "written": r.3 })).collect::<Vec<_>>(),
        "note": q.say("To hand it on: qn info review --format html --out review.html", "Hocaya vermek için: qn info review --format html --out hoca.html") }))
}
pub fn info_commands(q: &Q) -> Result {
    let rows: Vec<Value> = COMMANDS.iter().filter(|c| q.get("group").is_none_or(|g| cli::group(&g).is_some_and(|g| g.name == c.group))).map(|c| json!({ "command": format!("{} {}", c.group, c.name), "about": if q.tr { c.tr } else { c.en } })).collect();
    if rows.is_empty() {
        let g = q.need("group")?;
        let near = closest(&g, GROUPS.iter().map(|g| g.name)).unwrap_or("ayah");
        return q.err("command", format!("No group \"{g}\". Did you mean {near}?"), format!("\"{g}\" diye bir grup yok. {near} mi demek istedin?"));
    }
    Ok(json!({ "count": rows.len(), "commands": rows }))
}

/// Commands whose description, name or example speaks of what is asked.
pub fn info_find(q: &Q) -> Result {
    let query = q.need("query")?;
    let terms: Vec<String> = text::tokens(&query).into_iter().map(|t| t.word).collect();
    let mut v: Vec<(usize, &crate::engine::Command)> = COMMANDS.iter().filter_map(|c| {
        let g = GROUPS.iter().find(|g| g.name == c.group).unwrap();
        let all = text::fold(&format!("{} {} {} {} {} {} {} {}", c.group, g.also, c.name, turkish(c.name).unwrap_or(""), c.en, c.tr, g.en, g.tr));
        // a longer word in the question may stand for a shorter one in the text: memorising, memorise
        let n = terms.iter().filter(|t| all.split(' ').any(|w| w.starts_with(t.as_str()) || (w.chars().count() > 3 && t.starts_with(w)) || (t.chars().count() > 5 && (text::distance(w, t) <= 1 || (w.chars().count() > 6 && w.chars().take(6).eq(t.chars().take(6))))))).count();
        (n > 0).then_some((n, c))
    }).collect();
    v.sort_by_key(|x| std::cmp::Reverse(x.0));
    let best = v.first().map_or(0, |x| x.0);
    v.retain(|x| x.0 == best);
    let rows: Vec<Value> = v.iter().map(|(_, c)| command_row(q, c)).collect();
    Ok(json!({ "count": rows.len(), "commands": rows }))
}
fn command_row(q: &Q, c: &crate::engine::Command) -> Value {
    json!({ "command": format!("{} {}", c.group, c.name), "about": if q.tr { c.tr } else { c.en }, "example": format!("qn {}", example(c)) })
}
pub fn example(c: &crate::engine::Command) -> String {
    if c.example.contains(' ') || c.example == "today" { c.example.to_string() } else { format!("{} {}", c.group, c.name) }
}
pub fn info_groups(q: &Q) -> Result {
    let rows: Vec<Value> = GROUPS.iter().map(|g| json!({ "group": g.name, "turkish": g.also, "commands": COMMANDS.iter().filter(|c| c.group == g.name).count(), "about": if q.tr { g.tr } else { g.en } })).collect();
    Ok(json!({ "total": COMMANDS.len(), "rows": rows }))
}
pub fn info_options(q: &Q) -> Result {
    let rows: Vec<Value> = OPTIONS.iter().map(|o| json!({ "option": format!("--{}", o.name), "short": if o.short.is_empty() { String::new() } else { format!("-{}", o.short) }, "for_every_command": crate::registry::common(o.name), "about": if q.tr { o.tr } else { o.en } })).collect();
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
pub fn info_examples(q: &Q) -> Result {
    let g = q.get("group").and_then(|g| cli::group(&g)).map(|g| g.name);
    if q.get("group").is_some() && g.is_none() {
        return info_commands(q);
    }
    let rows: Vec<Value> = COMMANDS.iter().filter(|c| g.is_none_or(|g| g == c.group)).map(|c| json!({ "example": format!("qn {}", example(c)), "about": if q.tr { c.tr } else { c.en } })).collect();
    Ok(json!({ "count": rows.len(), "rows": rows }))
}
pub fn info_refs(q: &Q) -> Result {
    let rows = [("2:255", "one ayah", "bir ayet"), ("2:255-257", "several", "birkaç ayet"), ("2:285-3:5", "across surahs", "sureler arası"), ("18", "a whole surah", "bütün sure"), ("yasin 1-12", "by name", "adıyla"), ("112-114", "several surahs", "birkaç sure"), ("juz 30", "juz, hizb, quarter, page, manzil, ruku", "cüz, hizb, çeyrek, sayfa, menzil, rükû"),
        ("page 50-52", "several pages", "birkaç sayfa"), ("1, 36:1-5, juz 30", "a list", "bir liste"), ("ayetel kursi", "ayat al-kursi", "âyetelkürsî"), ("all", "the whole Qur'an", "Kur'an'ın tamamı"), ("@bookmarks", "your bookmarks", "yer imlerin"), ("@dua", "your collection called dua", "dua adlı listen"), ("@last", "where you stopped", "kaldığın yer"), ("-", "what comes through a pipe", "borudan gelen")];
    Ok(json!({ "rows": rows.iter().map(|r| json!({ "write": r.0, "means": if q.tr { r.2 } else { r.1 } })).collect::<Vec<_>>() }))
}
pub fn info_tip(q: &Q) -> Result {
    let mut rng = q.rng()?;
    let c = &COMMANDS[rng.below(COMMANDS.len())];
    Ok(json!({ "try": format!("qn {}", example(c)), "about": if q.tr { c.tr } else { c.en }, "seed": rng.seed }))
}
pub fn info_doctor(q: &Q) -> Result {
    let whole = text_checksum(q)?["intact"] == true;
    let h = q.host.borrow();
    let s = h.state.as_ref();
    let n = |k: &str| s.and_then(|s| s[k].as_array()).map_or(0, Vec::len);
    let rows = [
        (q.say("Arabic text unaltered", "Arapça metin değişmemiş"), whole, "Tanzil, SHA-256".to_string()),
        (q.say("commands", "komutlar"), true, format!("{} / {}", COMMANDS.len(), GROUPS.len())),
        (q.say("translations", "mealler"), !data::meals().is_empty(), data::meals().len().to_string()),
        (q.say("records can be kept", "kayıt tutulabiliyor"), s.is_some(), h.home.clone()),
        (q.say("bookmarks, notes, log", "yer imi, not, günlük"), true, format!("{}, {}, {}", n("bookmarks"), n("notes"), n("log"))),
    ];
    Ok(json!({ "version": env!("CARGO_PKG_VERSION"), "system": if h.os.is_empty() { "-" } else { &h.os }, "rows": rows.iter().map(|r| json!({ "what": r.0, "ok": r.1, "detail": r.2 })).collect::<Vec<_>>() }))
}
/// `qn info man > qn.1`
pub fn info_man(q: &Q) -> Result {
    let esc = |s: &str| s.replace('\\', "\\e").replace('-', "\\-").replace('\'', "\\(aq");
    let mut s = format!(".TH QN 1 \"\" \"qurany {}\"\n.SH NAME\nqn, qurany \\- {}\n.SH SYNOPSIS\n.B qn\n[group] [command] [arguments] [options]\n.SH COMMANDS\n", env!("CARGO_PKG_VERSION"), q.say("the Qur\\(aqan on the command line", "komut satırında Kur\\(aqan"));
    for g in GROUPS {
        s += &format!(".SS {}\n{}\n", g.name, esc(if q.tr { g.tr } else { g.en }));
        for c in COMMANDS.iter().filter(|c| c.group == g.name) {
            s += &format!(".TP\n.B {}\n{}\n", esc(&cli::usage(c)), esc(if q.tr { c.tr } else { c.en }));
        }
    }
    s += ".SH OPTIONS\n";
    for o in OPTIONS {
        s += &format!(".TP\n.B \\-\\-{}\n{}\n", esc(o.name), esc(if q.tr { o.tr } else { o.en }));
    }
    Ok(json!({ "content": s.trim_end() }))
}
/// A file of commands, one to a line; `#` begins a remark.
pub fn shell_run(q: &Q) -> Result {
    let t = q.need("text")?;
    let mut out = vec![];
    for l in t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let mut h = q.host.borrow().clone();
        let base = q.params.iter().filter(|(k, _)| crate::HOST.contains(&k.as_str())).map(|(k, v)| (k.clone(), v.clone())).collect();
        let o = cli::run(&cli::words(l.strip_prefix("qn ").unwrap_or(l)), if q.tr { "tr" } else { "en" }, false, &base, &mut h);
        if let Some(m) = o.meal {
            return Err(crate::engine::Error { code: "meal_not_loaded", message: o.text, meal: Some(m) });
        }
        if o.code != 0 {
            return q.err("line", format!("{l}\n{}", o.text), format!("{l}\n{}", o.text));
        }
        h.ask = None;
        h.serve = None;
        *q.host.borrow_mut() = h;
        out.push(o.text);
    }
    Ok(json!({ "content": out.join("\n\n") }))
}

/// Shell completion for `qn` and `qurany`. The scripts ask the program itself, so surah names,
/// translations, reciters and your own shortcuts are offered too.
pub fn completion(q: &Q) -> Result {
    let s = match q.cmd.name {
        "bash" => r#"_qurany() {
  local line="${COMP_LINE:0:COMP_POINT}" cur="${COMP_WORDS[COMP_CWORD]}" IFS=$'\n'
  [[ $line == *' ' ]] && line="${line% }"$'\x01'
  COMPREPLY=($(qn completion suggest -- "$line" 2>/dev/null | cut -f1))
  [[ $cur == *:* ]] && COMPREPLY=()
}
complete -o default -F _qurany qn qurany"#,
        "zsh" => r#"#compdef qn qurany
_qurany() {
  local line="${(j: :)words[1,CURRENT]}" ; local -a list
  [[ -z $words[CURRENT] ]] && line="${line% }"$'\x01'
  list=("${(@f)$(qn completion suggest -- "$line" 2>/dev/null | sed 's/:/\\:/g; s/\t/:/')}")
  [[ -n $list ]] && _describe 'qurany' list
}
compdef _qurany qn qurany"#,
        "fish" => r#"function __qurany
  set -l line (commandline -cp)
  string match -q -- '* ' $line; and set line (string trim -r -- $line)\x01
  qn completion suggest -- "$line" 2>/dev/null
end
complete -c qn -f -a '(__qurany)'
complete -c qurany -f -a '(__qurany)'"#,
        _ => r#"Register-ArgumentCompleter -Native -CommandName qn, qurany -ScriptBlock {
  param($word, $ast, $at)
  $line = "$ast"; if ($line.Length -gt $at) { $line = $line.Substring(0, $at) }
  if (-not $word) { $line = $line.TrimEnd() + [char]1 }
  qn completion suggest -- $line 2>$null | ForEach-Object { $a, $b = $_ -split "`t", 2; if (-not $b) { $b = $a }; [System.Management.Automation.CompletionResult]::new($a, $a, 'ParameterValue', $b) }
}"#,
    };
    Ok(json!({ "content": s }))
}
