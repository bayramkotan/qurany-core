use qurany::{call, cli, data, quran, run};
use serde_json::{json, Value};

fn ok(name: &str, with: Value) -> Value {
    run(name, &with).unwrap_or_else(|e| panic!("{name}: {}", e.message))
}
fn refs(v: &Value) -> Vec<String> {
    v["ayahs"].as_array().unwrap().iter().map(|a| a["ref"].as_str().unwrap().to_string()).collect()
}
fn qn(line: &str, lang: &str) -> qurany::Output {
    // splits like a shell: '...' and "..." keep words together
    let (mut args, mut now, mut quote) = (vec![], String::new(), None);
    for c in line.chars().chain([' ']) {
        match (quote, c) {
            (None, '\'' | '"') => quote = Some(c),
            (Some(q), c) if q == c => quote = None,
            (None, ' ') => {
                if !now.is_empty() {
                    args.push(std::mem::take(&mut now));
                }
            }
            (_, c) => now.push(c),
        }
    }
    cli(&args, lang, false)
}

#[test]
fn the_text_is_tanzils_letter_for_letter() {
    assert_eq!(ok("text.checksum", json!({}))["intact"], true);
    // nothing is lost when the basmala is set apart
    for (a, raw) in quran().ayahs.iter().zip(data::raw()) {
        let whole = a.basmala.map_or(a.text.to_string(), |b| format!("{b} {}", a.text));
        assert_eq!(&whole, raw);
    }
    assert_eq!(quran().ayahs.iter().filter(|a| a.basmala.is_some()).count(), 112);
}

#[test]
fn every_word_finds_its_plain_spelling() {
    for a in &quran().ayahs {
        assert_eq!(a.words.iter().map(|w| w.clean.as_str()).collect::<Vec<_>>().join(" "), a.clean, "{}:{}", a.surah, a.number);
        assert_eq!(a.words.last().unwrap().end, a.text.chars().count());
        assert!(a.words.iter().all(|w| !w.clean.is_empty()));
    }
}

#[test]
fn known_numbers() {
    let s = ok("stats.quran", json!({}));
    assert_eq!((&s["ayahs"], &s["page"], &s["ruku"], &s["sajda"]), (&json!(6236), &json!(604), &json!(556), &json!(15)));
    assert_eq!(ok("surah.letters", json!({}))["count"], 29);
    assert_eq!(ok("letter.missing", json!({ "ref": "1" }))["count"], 7);
    assert_eq!(refs(&ok("letter.all", json!({ "meal": "none" }))), ["3:154", "48:29"]);
    assert_eq!(ok("ayah.info", json!({ "ref": "2:255" }))["words"], 50);
    assert_eq!(ok("ayah.info", json!({ "ref": "2:255" }))["page"], 42);
    assert_eq!(ok("ayah.same", json!({ "ref": "55:13" }))["count"], 31);
    assert_eq!(ok("word.info", json!({ "word": "محمد" }))["times"], 4);
    assert_eq!(ok("surah.info", json!({ "ref": "96" }))["order"], 1);
    assert_eq!(ok("ayah.longest", json!({ "limit": 1 }))["rows"][0]["ref"], "2:282");
}

#[test]
fn references() {
    for (s, want) in [("2:255", "2:255"), ("yasin 1-12", "36:1-12"), ("Âl-i İmrân 7", "3:7"), ("al-baqarah:2", "2:2"), ("2:285-3:5", "2:285-3:5"), ("cüz 30", "78:1-114:6"), ("sayfa 1", "1"),
        ("الكهف", "18"), ("٢:٢٥٥", "2:255"), ("112-114", "112:1-114:6"), ("ayetel kürsi", "2:255"), ("juz:1-2", "1:1-2:252"), ("Mü'min 1", "40:1"), ("2.255", "2:255")] {
        assert_eq!(ok("ref.parse", json!({ "ref": s }))["rows"][0]["ref"], want, "{s}");
    }
    for s in ["2:287", "115", "0", "2:0", "juz 31", "2:5-3", "page", "-", "2:255:3:4", ",", "x 5"] {
        assert_eq!(run("ref.parse", &json!({ "ref": s })).unwrap_err().code, "ref", "{s}");
    }
    assert!(run("ayah.show", &json!({ "ref": "bakra 5", "lang": "tr" })).unwrap_err().message.contains("Bakara"));
}

#[test]
fn every_surah_is_found_by_each_of_its_names() {
    for s in &quran().surahs {
        for name in [&s.turkish, &s.latin, &s.arabic] {
            assert_eq!(qurany::refs::surah(name), Some(s.number), "{name}");
        }
        assert_eq!(qurany::refs::surah(&qurany::text::fold(&s.turkish)), Some(s.number), "{}", s.turkish);
    }
}

#[test]
fn search() {
    let v = ok("search", json!({ "query": "NİYET", "lang": "tr" }));
    assert_eq!(refs(&v), ["2:197", "17:34", "68:25"]);
    // the hit positions point at the word itself
    let hit = &v["ayahs"][0]["meals"][0];
    let (s, e) = (hit["hits"][0][0].as_u64().unwrap() as usize, hit["hits"][0][1].as_u64().unwrap() as usize);
    assert_eq!(hit["text"].as_str().unwrap().chars().skip(s).take(e - s).collect::<String>(), "niyet");
    let v = ok("search", json!({ "query": "الصبر" }));
    assert_eq!(v["searched"], "Arabic text");
    let a = &v["ayahs"][0];
    let (s, e) = (a["hits"][0][0].as_u64().unwrap() as usize, a["hits"][0][1].as_u64().unwrap() as usize);
    assert_eq!(a["text"].as_str().unwrap().chars().skip(s).take(e - s).collect::<String>().replace(qurany::text::is_harakat, ""), "بٱلصبر");
    assert_eq!(refs(&ok("search.exact", json!({ "query": "الحمد لله رب العالمين", "in": "1" }))), ["1:2"]);
    assert_eq!(ok("search", json!({ "query": "zzzz" }))["total"], 0);
    assert_eq!(ok("search", json!({ "query": "mercy", "limit": 0 }))["total"], ok("search", json!({ "query": "mercy", "limit": 0 }))["shown"]);
    assert_eq!(run("search", &json!({ "query": "..." })).unwrap_err().code, "missing");
}

#[test]
fn quotations() {
    // whichever spelling, and across the end of an ayah
    for quote in ["ان مع العسر يسرا", "إِنَّ مَعَ ٱلْعُسْرِ يُسْرًا"] {
        assert_eq!(refs(&ok("text.find", json!({ "quote": quote }))), ["94:6"]);
    }
    assert_eq!(refs(&ok("text.find", json!({ "quote": "قل هو الله أحد الله الصمد" }))), ["112:1-2"]);
    assert_eq!(refs(&ok("text.find", json!({ "quote": "يا أيها المدثر" }))), ["74:1"]);
    let v = ok("text.find", json!({ "quote": "ان مع العسر فرجا" }));
    assert_eq!(v["found"], false);
    for i in (0..6236).step_by(41) {
        let a = &quran().ayahs[i];
        let r = quran().reference(i);
        for quote in [a.text, a.clean.as_str()] {
            assert_eq!(ok("text.verify", json!({ "ref": r, "quote": quote }))["correct"], true, "{r}");
            assert!(refs(&ok("text.find", json!({ "quote": quote, "limit": 0 }))).iter().any(|x| x.starts_with(&r)), "{r}");
        }
    }
    let v = ok("text.verify", json!({ "ref": "112:1", "quote": "قل الله أحد" }));
    assert_eq!((v["correct"].clone(), v["differences"][0]["text"].clone()), (json!(false), json!("هو")));
}

#[test]
fn plans() {
    let v = ok("khatm.plan", json!({ "days": 30, "start": "2027-02-08" }));
    let rows = v["rows"].as_array().unwrap();
    assert_eq!((rows.len(), &rows[0]["from"], &rows[29]["to"], &rows[29]["date"]), (30, &json!("1:1"), &json!("114:6"), &json!("2027-03-09")));
    // no ayah twice, none left out
    let id = |r: &Value| ok("ref.id", json!({ "ref": r }))["id"].as_u64().unwrap();
    assert!(rows.windows(2).all(|w| id(&w[0]["to"]) + 1 == id(&w[1]["from"])));
    assert_eq!(ok("khatm.pace", json!({ "pages": 20, "start": "2028-02-28" }))["ends"], "2028-03-29");
    assert_eq!(run("khatm.plan", &json!({ "start": "2027-02-30" })).unwrap_err().code, "date");
    let days: std::collections::HashSet<String> = (0..6236u64).map(|d| refs(&ok("ayah.daily", json!({ "now": d * 86400, "meal": "none" })))[0].clone()).collect();
    assert_eq!(days.len(), 6236);
}

#[test]
fn quizzes_hide_and_know_the_answer() {
    for (kind, seed) in ["next", "surah", "missing", "meal", "juz"].iter().flat_map(|k| (0..40).map(move |s| (k, s))) {
        let v = ok(&format!("quiz.{kind}"), json!({ "seed": seed, "in": "juz 30" }));
        assert_eq!(v["options"].as_array().unwrap().len(), 4, "{kind} {seed}");
        assert!((1..=4).contains(&v["answer"].as_u64().unwrap()));
        assert_eq!(v, ok(&format!("quiz.{kind}"), json!({ "seed": seed, "in": "juz 30" })));
    }
    assert!(!qn("quiz surah --seed 1", "en").text.contains('✓'));
    assert!(qn("quiz surah --seed 1 --answer", "en").text.contains('✓'));
}

#[test]
fn own_translation() {
    let text: Vec<String> = (0..6236).map(|i| format!("satır {i}")).collect();
    qurany::add_meal(&json!({ "id": "tr-mine", "lang": "tr", "name": "Mine", "text": text })).unwrap();
    assert_eq!(refs(&ok("search.exact", json!({ "query": "satır 261", "meal": "tr-mine" }))), ["2:255"]);
    assert!(qurany::add_meal(&json!({ "id": "x", "lang": "tr", "text": ["short"] })).is_err());
    assert_eq!(serde_json::from_str::<Value>(&call("{")).unwrap()["error"]["code"], "json");
}

#[test]
fn every_command_answers_in_both_languages() {
    let list = ok("info.commands", json!({}));
    let commands = list["commands"].as_array().unwrap();
    assert!(commands.len() > 150);
    for c in commands {
        let name = c["command"].as_str().unwrap();
        for lang in ["tr", "en"] {
            let help = qn(&format!("{name} --help"), lang).text;
            let example = help.lines().find_map(|l| l.strip_prefix("  qn ")).unwrap_or_else(|| panic!("{name} has no example")).to_string();
            let v = qn(&example, lang);
            assert_eq!(v.code, 0, "qn {example}: {}", v.text);
            assert!(!v.text.trim().is_empty() && !["Sonuç yok", "Nothing found"].iter().any(|n| v.text.contains(n)), "qn {example}: {}", v.text);
            let json = qn(&format!("{example} --json"), lang).text;
            assert!(serde_json::from_str::<Value>(&json).unwrap().is_object());
        }
    }
}

#[test]
fn command_line_manners() {
    assert_eq!(qn("-V", "en").text, format!("qurany {}", env!("CARGO_PKG_VERSION")));
    assert_eq!(qn("yasin 1", "tr").text, qn("ayet show 36:1", "tr").text);
    assert_eq!(qn("ara niyet", "tr").text, qn("search text niyet", "tr").text);
    assert_eq!(qn("juz 30 --json", "tr").text, qn("cüz show 30 --json", "tr").text);
    for (bad, hint) in [("2:255 --mael tr", "--meal"), ("serach x", "search"), ("page 700", "604"), ("bakra", "Bakara"), ("surah lsit", "list"), ("2:255 --meal xx", "meal list"), ("juz 30 40", "40"), ("sajda 3 4", "sajda"), ("search", "qn search"), ("khatm plan --days x", "days")] {
        let v = qn(bad, "en");
        assert!(v.code != 0 && v.text.contains(hint), "qn {bad}: {}", v.text);
    }
}
