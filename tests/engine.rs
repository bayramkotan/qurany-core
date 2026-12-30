use qurany::{call, cli, cli_with, data, quran, reply, run, run_with, Host};
use serde_json::{json, Value};

fn ok(name: &str, with: Value) -> Value {
    run(name, &with).unwrap_or_else(|e| panic!("{name}: {}", e.message))
}
fn refs(v: &Value) -> Vec<String> {
    v["ayahs"].as_array().unwrap().iter().map(|a| a["ref"].as_str().unwrap().to_string()).collect()
}
/// Splits like a shell: '...' and "..." keep words together.
fn words(line: &str) -> Vec<String> {
    let (mut args, mut now, mut quote, mut open) = (vec![], String::new(), None, false);
    for c in line.chars().chain([' ']) {
        match (quote, c) {
            (None, '\'' | '"') if !open || c == '"' => (quote, open) = (Some(c), true),
            (Some(q), c) if q == c => quote = None,
            (None, ' ') => {
                if open {
                    args.push(std::mem::take(&mut now));
                }
                open = false;
            }
            (_, '\\') => {}
            (_, c) => {
                open = true;
                now.push(c);
            }
        }
    }
    args
}
fn qn(line: &str, lang: &str) -> qurany::Output {
    cli(&words(line), lang, false)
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
fn written_questions() {
    let all = ok("ask.list", json!({ "limit": 0 }));
    let rows = all["rows"].as_array().unwrap();
    assert!(rows.len() > 300);
    let mut ids: Vec<&str> = rows.iter().map(|r| r["id"].as_str().unwrap()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), rows.len());
    let topics = ok("ask.topics", json!({}));
    assert_eq!(topics["rows"].as_array().unwrap().iter().map(|t| t["questions"].as_u64().unwrap()).sum::<u64>() as usize, rows.len());
    let raw: Vec<Value> = serde_json::from_str(include_str!("../data/ask.json")).unwrap();
    for w in &raw {
        let id = w["id"].as_str().unwrap();
        let count = ["surahs", "numbers", "options"].iter().filter_map(|k| w[*k].as_array()).map(Vec::len).collect::<Vec<_>>();
        assert_eq!(count, [4], "{id}");
        // an answer that is a surah is the surah of the ayah that shows it
        if let (Some(s), Some(i)) = (w["surahs"][0].as_u64(), w["at"][0].as_u64()) {
            assert_eq!(quran().ayahs[i as usize].surah as u64, s, "{id}");
        }
        for lang in ["en", "tr"] {
            let v = ok("ask.show", json!({ "id": id, "lang": lang, "meal": "none" }));
            assert!(!v["question"].as_str().unwrap().contains('{') && !v["answer"].as_str().unwrap().is_empty(), "{id}");
            assert!(w.get("note").is_none() || !v["why"].as_str().unwrap().is_empty(), "{id}");
        }
    }
    for (lang, query, id) in [("tr", "besmelesiz sure", "no-basmala"), ("tr", "Hangi surede besmele yoktur?", "no-basmala"), ("tr", "en kısa sure hangisi", "shortest"), ("tr", "en uzun sure", "longest"), ("tr", "Emenerasulu hangi surede vardır", "amanar-rasul"),
        ("tr", "ayetel kürsi", "kursi"), ("en", "which surah has no basmala", "no-basmala"), ("en", "Who was swallowed by a fish?", "fish"), ("en", "besmelesiz sure", "no-basmala"), ("tr", "which surah has no basmala", "no-basmala")] {
        assert_eq!(ok("ask.find", json!({ "query": query, "lang": lang }))["id"], id, "{query}");
    }
    assert_eq!(run("ask.find", &json!({ "query": "hangi sure" })).unwrap_err().code, "found");
    assert_eq!(run("ask.list", &json!({ "topic": "x" })).unwrap_err().code, "topic");
    // the same question all day, another one tomorrow
    let day = |d: &str| ok("ask.day", json!({ "date": d }));
    assert_eq!(day("2026-12-31"), day("2026-12-31"));
    assert_ne!(day("2026-12-31")["id"], day("2027-01-01")["id"]);
    assert!(!qn("ask day --date 2026-12-31", "tr").text.contains('✓'));
}

#[test]
fn written_questions_come_back() {
    let day = 86400 * 20000;
    let mut h = Host { state: Some(json!({})), ..Host::default() };
    let first = json!({ "now": day, "n": 2, "seed": 3 });
    run_with("ask.play", &first, &mut h).unwrap();
    let mut a = h.ask.take().unwrap();
    // the first is missed, the second known
    let right = a["session"]["data"]["answer"].as_u64().unwrap();
    a["session"]["with"]["now"] = json!(day);
    let text = reply(&a["session"], Some(&(right % 4 + 1).to_string()), "en", false, &mut h).text;
    assert!(text.contains('✗'), "{text}");
    let mut a = h.ask.take().unwrap();
    a["session"]["with"]["now"] = json!(day);
    let right = a["session"]["data"]["answer"].to_string();
    let text = reply(&a["session"], Some(&right), "en", false, &mut h).text;
    assert!(text.contains("1 of 2"), "{text}");
    let s = h.state.clone().unwrap();
    assert_eq!(s["asks"].as_object().unwrap().len(), 2);
    assert_eq!(s["asks"].as_object().unwrap().values().filter(|x| x["known"] == 1).count(), 1);
    // the missed one waits the next day, the known one three days
    let mut review = |days: i64| {
        h.ask = None;
        let v = run_with("ask.review", &json!({ "now": day + 86400 * days, "seed": 3 }), &mut h).unwrap();
        (v.get("question").is_some(), h.ask.take().map_or(0, |a| a["session"]["data"]["queue"].as_array().unwrap().len()))
    };
    assert_eq!(review(0).1 + review(1).1 * 10 + review(9).1 * 100, 210);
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

/// Stand-ins for what is fetched: a few roots found by their letters, and Hafs with one word changed
/// and al-Fatiha numbered as in the mushafs of Warsh.
fn packs() {
    static MADE: std::sync::OnceLock<[Value; 4]> = std::sync::OnceLock::new();
    for made in MADE.get_or_init(|| {
        let known = ["رحم", "صبر", "علم", "غفر", "ربب", "صلو", "عمل", "رجم", "هزل"];
        let words: Vec<Vec<Value>> = quran().ayahs.iter().map(|a| a.words.iter().map(|w| {
            let f = qurany::text::fold(&w.clean);
            let found = known.iter().position(|r| f.contains(r) || (*r == "ربب" && f == "ربك") || (*r == "صلو" && f == "والصلاه"));
            found.map_or(json!(0), |r| json!([r, r, u8::from(f.starts_with('ي')) * 2, 1]))
        }).collect()).collect();
        let roots = json!({ "kind": "roots", "id": "roots", "roots": known, "lemmas": known, "words": words });
        let ayahs: Vec<Value> = quran().ayahs.iter().enumerate().skip(1).map(|(i, a)| match i {
            1..=6 => json!([1, i, a.text.replace("مَٰلِكِ", "مَلِكِ"), if i == 1 { vec![0, 1] } else { vec![i] }]),
            _ => json!([a.surah, a.number, a.text, [i]]),
        }).collect();
        let tags = ["N|M|GEN", "V|IMPF|VF:1|3MP|MOOD:IND", "V|IMPV|VF:1|2MP", "P|P|PREF", "V|PERF|VF:1|3MS|PASS"];
        let words: Vec<Vec<Value>> = quran().ayahs.iter().map(|a| (0..a.words.len()).map(|i| json!([[0, 3, 1], [1, ([0, 1, 2, 4][i % 4]), 0]])).collect()).collect();
        let grammar = json!({ "kind": "grammar", "id": "grammar", "forms": ["و", "علم"], "tags": tags, "lemmas": ["عَلِمَ", "و"], "words": words });
        let tafsir = json!({ "kind": "tafsir", "id": "tafsir.jalalayn.112", "parts": [[1, 1, "سئل النبي عن ربه فنزل"], [2, 4, "الله الصمد مبتدأ وخبر"]] });
        [roots, json!({ "kind": "reading", "id": "reading.warsh", "ayahs": ayahs }), grammar, tafsir]
    }) {
        qurany::add_meal(made).unwrap();
    }
}
/// One of the commands removes them again, so the tests that need them take turns.
static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// A reader who has used every group already.
fn reader() -> Host {
    let mut h = Host { os: "linux".into(), home: "/home/reader".into(), state: Some(json!({ "v": 1 })), ..Host::default() };
    for l in ["bookmark add 2:255 --label dua", "note add 94:5 'zorlukla beraber kolaylık'", "collection add dua 2:201, 3:8, 3:9", "log add 1", "log add 2:1-30", "hifz add 67 --ayahs 5", "khatm start --days 30", "alias add sabah 'read next --n 10'"] {
        let o = cli_with(&words(l), "tr", false, &mut h);
        assert_eq!(o.code, 0, "{l}: {}", o.text);
    }
    let text: Vec<String> = (0..6236).map(|i| format!("satır {i}")).collect();
    qurany::add_meal(&json!({ "id": "my-own", "lang": "x", "name": "Mine", "text": text })).unwrap();
    packs();
    h.state.as_mut().unwrap()["packs"] = json!([{ "id": "roots" }, { "id": "reading.warsh" }, { "id": "grammar" }, { "id": "tafsir.jalalayn.112" }]);
    h.state.as_mut().unwrap()["meals"] = json!([{ "id": "my-own", "lang": "x", "name": "Mine" }]);
    h
}

#[test]
fn every_command_answers_in_both_languages() {
    let _mine = TURN.lock();
    let list = ok("info.commands", json!({}));
    let commands = list["commands"].as_array().unwrap();
    assert!(commands.len() > 450);
    let lines = (0..6236).map(|i| format!("line {i}")).collect::<Vec<_>>().join("\n");
    let start = reader();
    let mut wrong = vec![];
    for c in commands {
        let name = c["command"].as_str().unwrap();
        for lang in ["tr", "en"] {
            let help = qn(&format!("{name} --help"), lang).text;
            let example = help.lines().find_map(|l| l.strip_prefix("  qn ")).unwrap_or_else(|| panic!("{name} has no example")).to_string();
            let ask = |line: &str| {
                let mut h = Host { stdin: Some(lines.clone()), ..start.clone() };
                let o = cli_with(&words(line), lang, false, &mut h);
                if name.ends_with("remove") {
                    packs();
                }
                (o, h)
            };
            let (v, h) = ask(&example);
            if v.code != 0 || (v.text.trim().is_empty() && h.serve.is_none()) || ["Sonuç yok", "Nothing found"].iter().any(|n| v.text.contains(n)) {
                wrong.push(format!("qn {example}: {} {}", v.code, v.text));
            }
            for f in ["json", "yaml", "csv", "md", "html", "refs", "jsonl", "plain", "count"].into_iter().filter(|_| lang == "tr") {
                let (v, _) = ask(&format!("{example} --format {f}"));
                if v.code != 0 || (f == "json" && !serde_json::from_str::<Value>(&v.text).is_ok_and(|v| v.is_object())) {
                    wrong.push(format!("qn {example} --format {f}: {}", v.text.chars().take(200).collect::<String>()));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn roots() {
    let _mine = TURN.lock();
    packs();
    let v = ok("root.info", json!({ "root": "ر ح م", "in": "1" }));
    assert_eq!((&v["times"], &v["ayahs"], &v["root"]), (&json!(2), &json!(2), &json!("ر ح م")));
    // a word leads to its root
    assert_eq!(ok("root.info", json!({ "root": "الرَّحْمَٰنِ" }))["root"], "ر ح م");
    let v = ok("root.show", json!({ "root": "رحم", "in": "1" }));
    assert_eq!((refs(&v), v["ayahs"][0]["hits"].as_array().unwrap().len()), (vec!["1:1".to_string(), "1:3".into()], 1));
    assert!(refs(&ok("root.together", json!({ "roots": "صبر, صلو" }))).contains(&"2:45".to_string()));
    assert_eq!(ok("root.with", json!({ "letters": "ر.م" }))["total"], 2);
    for (name, with, code) in [("root.info", json!({ "root": "rahma" }), "arabic"), ("root.info", json!({ "root": "ققققق" }), "root"), ("root.compare", json!({ "roots": "رحم" }), "root")] {
        assert_eq!(run(name, &with).unwrap_err().code, code, "{name}");
    }
}

#[test]
fn grammar() {
    let _mine = TURN.lock();
    packs();
    let v = ok("grammar.of", json!({ "ref": "112:1" }));
    assert_eq!((v["rows"].as_array().unwrap().len(), &v["rows"][0]["detail"], &v["rows"][3]["detail"]), (8, &json!("preposition"), &json!("present, form I, third person, masculine, plural, indicative")));
    // names in three languages, joined freely
    let n = |k: &str| ok("grammar.words", json!({ "kinds": k, "in": "112" }))["words"].clone();
    assert!(n("command plural") == n("emir çoğul") && n("emir çoğul") == n("أمر جمع") && n("command plural") == n("IMPV") && n("IMPV") != json!(0));
    // one name for two things: nominative nouns and indicative verbs
    assert_eq!(n("merfû"), n("indicative"));
    assert_eq!(n("command singular"), 0);
    assert_eq!(run("grammar.words", &json!({ "kinds": "genitiv" })).unwrap_err().message, "\"genitiv\" is not a term of grammar here. genitive? All: qn grammar kinds");
    assert_eq!(ok("grammar.conjugate", json!({ "verb": "علم", "in": "112" }))["total"], 3);
}

#[test]
fn commentaries() {
    let _mine = TURN.lock();
    packs();
    let v = ok("tafsir.show", json!({ "ref": "112:3" }));
    assert_eq!((refs(&v), &v["ayahs"][0]["meals"][0]["oir"]), (vec!["112:2-4".to_string()], &json!("https://openislamicrepo.com/oir-005603.ar.5")));
    assert_eq!(ok("tafsir.show", json!({ "ref": "112", "tafsir": "Celaleyn" }))["ayahs"].as_array().unwrap().len(), 2);
    assert_eq!(ok("tafsir.info", json!({ "id": "beyzavi" }))["surahs"], "1-37");
    let h = Host { state: Some(json!({ "v": 1, "packs": [{ "id": "tafsir.jalalayn.112" }] })), ..Host::default() };
    for (query, n) in [("الصمد", 1), ("مبتدا الله", 1), ("مبتدا نبي", 0)] {
        assert_eq!(run_with("tafsir.search", &json!({ "query": query }), &mut h.clone()).unwrap()["total"], n, "{query}");
    }
    // without records nothing is fetched, and the message says how
    let e = run("tafsir.show", &json!({ "ref": "1", "tafsir": "tabari" })).unwrap_err();
    assert!(e.code == "meal_not_loaded" && e.meal.as_deref() == Some("tafsir.tabari.1") && e.message.contains("qn tafsir get tabari 1"));
    // with records it is asked for, and a wrong file is refused
    let mut h = Host { state: Some(json!({ "v": 1 })), ..Host::default() };
    assert_eq!(cli_with(&words("tafsir 1 --tafsir tabari"), "en", false, &mut h).code, 0);
    assert!(h.fetch.as_ref().unwrap().ends_with("text/tafsir-api/ar-tafsir-al-tabari/1.json"));
    let mut h = Host { fetched: Some("[]".into()), fetch: None, ..h };
    assert!(cli_with(&words("tafsir 1 --tafsir tabari"), "en", false, &mut h).code == 1 && h.write.is_empty() && !h.changed);
    assert_eq!(qurany::packs::tafsirs().len(), 34);
}

#[test]
fn readings() {
    let _mine = TURN.lock();
    packs();
    let v = ok("reading.diff", json!({ "ref": "1-3", "reading": "warsh" }));
    assert_eq!((&v["total"], &v["rows"][0]["ref"], &v["rows"][0]["text_there"]), (&json!(1), &json!("1:4"), &json!("مَلِكِ")));
    let v = ok("reading.show", json!({ "ref": "1:1-2", "reading": "warsh" }));
    assert_eq!((refs(&v), &v["ayahs"][0]["note"]), (vec!["1:1".to_string()], &json!("In the numbering of Hafs: 1:1, 1:2")));
    assert_eq!(ok("reading.number", json!({ "ref": "1:4", "reading": "Verş" }))["rows"][0]["warsh"], "1:3");
    assert_eq!(ok("reading.numbers", json!({ "reading": "warsh" }))["rows"], json!([{ "surah": 1, "name": "Al-Faatiha", "hafs": 7, "warsh": 6 }]));
    // what is missing is named, so that the host can load it or say how to fetch it
    let e = run("reading.show", &json!({ "ref": "1", "reading": "susi" })).unwrap_err();
    assert!(e.code == "meal_not_loaded" && e.meal.as_deref() == Some("reading.susi") && e.message.contains("qn reading get susi"));
    assert!(qurany::add_meal(&json!({ "kind": "reading", "id": "reading.duri", "ayahs": [[1, 1, "x", [0]]] })).is_err());
    assert_eq!(qurany::http("/reading/show/1?reading=susi")["status"], 400);
}

#[test]
fn a_file_is_fetched_checked_and_kept() {
    let mut h = Host { state: Some(json!({ "v": 1 })), ..Host::default() };
    assert_eq!(cli_with(&words("reading get susi"), "en", false, &mut h).code, 0);
    assert!(h.fetch.as_ref().unwrap().contains("openislamicrepo") && h.fetch.as_ref().unwrap().contains("/susi-") && !h.changed);
    let mut h = Host { fetched: Some("something else".into()), fetch: None, ..h };
    let o = cli_with(&words("reading get susi"), "en", false, &mut h);
    assert!(o.code == 1 && !h.changed && h.write.is_empty(), "{}", o.text);
    // names of these files are not free for translations
    let line = format!("meal add roots '{}'", vec!["x"; 6236].join("\n"));
    assert!(cli_with(&words(&line), "en", false, &mut h).text.contains("taken"));
    let mut h = Host { state: Some(json!({ "v": 1, "packs": [{ "id": "reading.qalun" }] })), ..Host::default() };
    assert_eq!(cli_with(&words("reading remove qalun"), "en", false, &mut h).code, 0);
    assert_eq!((h.write, h.state.unwrap()["packs"].clone()), (vec![("~qurany/meals/reading.qalun.json".to_string(), String::new())], json!([])));
}

/// The published files themselves, when `QURANY_SOURCES` names a folder with them.
#[test]
fn published_files_fit_the_text() {
    let Some(dir) = std::env::var_os("QURANY_SOURCES").map(std::path::PathBuf::from) else { return };
    let read = |url: &str| std::fs::read_to_string(dir.join(url.rsplit('/').next().unwrap())).unwrap();
    let v = qurany::packs::shape_roots(&read(qurany::packs::ROOTS.url)).unwrap();
    let g = qurany::packs::shape_grammar(&read(qurany::packs::ROOTS.url)).unwrap();
    let pieces = |i: usize, w: usize| -> Vec<String> { g["words"][i][w].as_array().unwrap().iter().map(|p| g["tags"][p[1].as_u64().unwrap() as usize].as_str().unwrap().to_string()).collect() };
    assert_eq!(pieces(4, 1), ["V|IMPF|VF:1|1P|MOOD:IND"]);
    assert_eq!(g["words"].as_array().unwrap().iter().flat_map(|a| a.as_array().unwrap()).map(|w| w.as_array().unwrap().len()).sum::<usize>(), 130030);
    // 2:181 has two words where the source has one: each gets its own part
    assert_eq!((pieces(187, 2).len(), pieces(187, 3).len()), (1, 1));
    let id = |r: &str| v["roots"].as_array().unwrap().iter().position(|x| x == r).unwrap();
    let count = |r: &str| v["words"].as_array().unwrap().iter().flat_map(|a| a.as_array().unwrap()).filter(|w| w[0] == json!(id(r))).count();
    // the numbers corpus.quran.com gives
    assert_eq!((v["roots"].as_array().unwrap().len(), count("رحم"), count("علم"), count("صبر")), (1651, 339, 854, 103));
    for p in qurany::packs::READINGS {
        let v = qurany::packs::shape_reading(p.id, &read(p.url)).unwrap();
        let mut ayahs: Vec<u64> = v["ayahs"].as_array().unwrap().iter().flat_map(|a| a[3].as_array().unwrap()).map(|h| h.as_u64().unwrap()).collect();
        ayahs.sort_unstable();
        ayahs.dedup();
        // nothing of the text is left out; only the basmala of al-Fatiha may be a heading
        assert!(ayahs.len() >= 6235, "{}: {}", p.id, ayahs.len());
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

#[test]
fn records_are_kept_by_the_host_only() {
    let v = qn("bookmark add 2:255", "en");
    assert!(v.code != 0 && v.text.contains("no place to keep"));
    let mut h = reader();
    let mut say = |l: &str| {
        let mut one = Host { state: h.state.clone(), changed: false, ..Host::default() };
        let o = cli_with(&words(l), "en", false, &mut one);
        h.state = one.state.clone();
        (o, one)
    };
    assert!(say("bookmark list").0.text.contains("2:255"));
    assert!(!say("bookmark list").1.changed);
    assert!(say("@dua --meal none").0.text.contains("3:9"));
    assert!(say("sabah --meal none").0.text.contains(":"));
    let (o, h1) = say("hifz grade 1 --grade good");
    assert!(o.code == 0 && h1.changed, "{}", o.text);
    // nothing is thrown away without a word
    for l in ["config reset", "khatm cancel"] {
        assert!(say(l).0.code != 0 || !say(l).1.changed, "{l}");
    }
    assert!(say("bookmark list").0.text.contains("2:255"));
}

#[test]
fn conversations() {
    let mut h = Host { state: Some(json!({ "v": 1 })), ..Host::default() };
    assert_eq!(cli_with(&words("quiz play --n 2 --seed 3"), "en", false, &mut h).code, 0);
    let mut last = String::new();
    let mut turns = 0;
    while let Some(a) = h.ask.take() {
        let right = a["session"]["data"]["answer"].to_string();
        last = reply(&a["session"], Some(&right), "en", false, &mut h).text;
        turns += 1;
    }
    assert!(turns == 2 && last.contains("2 of 2") && last.contains('✓'), "{last}");

    cli_with(&words("read open page 3 --meal none"), "tr", false, &mut h);
    let a = h.ask.take().unwrap();
    assert!(a["prompt"].as_str().unwrap().starts_with("Sayfa 3/604"));
    reply(&a["session"], Some("o"), "tr", false, &mut h);
    assert_eq!(h.state.as_ref().unwrap()["place"]["ref"], "2:17");
    let a = h.ask.take().unwrap();
    assert!(reply(&a["session"], None, "tr", false, &mut h).text.contains("Hoşça kal"));

    // a quiz inside the shell comes back to the shell, and a slip does not end it
    cli_with(&words("shell"), "en", false, &mut h);
    for (line, prompt) in [("quiz play --n 1", "1/1"), ("1", "qn> "), ("nonsense!", "qn> "), ("", "qn> ")] {
        let a = h.ask.take().unwrap();
        reply(&a["session"], Some(line), "en", false, &mut h);
        assert!(h.ask.as_ref().unwrap()["prompt"].as_str().unwrap().starts_with(prompt), "{line}");
    }
    let a = h.ask.take().unwrap();
    reply(&a["session"], Some("q"), "en", false, &mut h);
    assert!(h.ask.is_none());
}

#[test]
fn lists_can_be_chosen_sorted_and_cut() {
    let v = ok("surah.list", json!({ "where": "ayahs>200", "sort": "ayahs", "desc": true, "fields": "surah,ayahs" }));
    assert_eq!(v["surahs"], json!([{ "surah": 2, "ayahs": 286 }, { "surah": 26, "ayahs": 227 }, { "surah": 7, "ayahs": 206 }]));
    assert_eq!(ok("surah.list", json!({ "limit": 5 }))["surahs"].as_array().unwrap().len(), 5);
    assert_eq!(run("surah.list", &json!({ "where": "nothere=1" })).unwrap_err().code, "field");
    assert_eq!(qn("112 --meal none --template {ref}", "en").text, "112:1\n112:2\n112:3\n112:4");
    let mut h = Host::default();
    cli_with(&words("112 --format csv --out x.csv"), "en", false, &mut h);
    assert!(h.write[0].0 == "x.csv" && h.write[0].1.starts_with("ref,"));
}

#[test]
fn names_dates_and_quotations() {
    for (name, times) in [("musa", 136), ("isa", 25), ("ibrahim", 69), ("yusuf", 27), ("adem", 25), ("nuh", 43), ("yahya", 5), ("zekeriyya", 7), ("harun", 20), ("süleyman", 17), ("davud", 16), ("meryem", 34), ("firavun", 74), ("sebe", 2), ("hıristiyanlar", 14)] {
        assert_eq!(ok("name.info", json!({ "name": name, "lang": "tr" }))["times"], times, "{name}");
    }
    // vowels count when they are written
    assert_eq!(ok("word.info", json!({ "word": "الجِنّة" }))["last"], "114:6:2");
    let v = ok("text.scan", json!({ "text": "Onlara وان مع العسر يسرى denir, قال إن الله مع الصابرين" }));
    assert_eq!((&v["exact"], &v["rows"][0]["ref"], &v["rows"][1]["ref"], &v["rows"][1]["likeness"]), (&json!(1), &json!("94:6"), &json!("2:153"), &json!(80)));
    assert!(ok("khatm.ramadan", json!({ "now": 1798243200u64 }))["rows"][0]["date"] == "2027-02-08");
}

#[test]
fn servers() {
    let get = |t: &str| qurany::http(t);
    assert!(get("/2:255?meal=none")["body"].as_str().unwrap().contains("2:255"));
    assert_eq!(get("/nope")["status"], 404);
    assert_eq!(get("/page/700")["status"], 400);
    // the reader's records are not for the browser
    assert!(get("/bookmark/list")["status"] != 200 && get("/config/export")["status"] != 200);
    let ask = |v: Value| qurany::mcp(&v.to_string())["line"].as_str().map(|l| serde_json::from_str::<Value>(l).unwrap());
    assert!(ask(json!({ "jsonrpc": "2.0", "method": "notifications/initialized" })).is_none());
    let v = ask(json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": "read", "arguments": { "ref": "112", "meal": "tr-ozek" } } })).unwrap();
    assert!(v["result"]["isError"] == false && v["result"]["content"][0]["text"].as_str().unwrap().contains("112:4"));
    let v = ask(json!({ "jsonrpc": "2.0", "id": 2, "method": "tools/call", "params": { "name": "run", "arguments": { "command": "bookmark.list" } } })).unwrap();
    assert_eq!(v["result"]["isError"], true);
}

#[test]
fn a_word_of_another_language_is_found_there() {
    let v = ok("search.text", json!({ "query": "ibrahim" }));
    assert_eq!((&v["searched"], &v["elsewhere"]["missing_in"]), (&json!("tr-ozek"), &json!(["en-rwwad"])));
    assert!(v["total"].as_u64().unwrap() > 60 && v["note"].as_str().unwrap().contains("qn name ibrahim"));
    // a translation that was named is not exchanged for another
    let v = ok("search.text", json!({ "query": "ibrahim", "meal": "en-saheeh" }));
    assert!(v["searched"] == "en-saheeh" && v["total"] == 0 && v["note"].as_str().unwrap().contains("--meal tr-ozek"));
    let v = ok("search.text", json!({ "query": "zzzz" }));
    assert!(v["total"] == 0 && v.get("elsewhere").is_none() && v.get("note").is_none());
    assert!(qn("search Abraham", "tr").text.contains("tr-ozek mealinde yok"));
}

#[test]
fn update_looks_first_and_names_the_way() {
    let ask = |line: &str, os: &str, got: Option<&str>| {
        let mut h = Host { os: os.into(), via: "pip".into(), upgrade: words("pip install --upgrade qurany"), state: Some(json!({ "v": 1 })), fetched: got.map(String::from), ..Host::default() };
        let o = cli_with(&words(line), "en", false, &mut h);
        (o, h)
    };
    assert_eq!(ask("update", "linux", None).1.fetch.unwrap(), "https://pypi.org/pypi/qurany/json");
    let newer = Some(r#"{"info":{"version":"99.0.0"}}"#);
    assert_eq!(ask("update", "linux", newer).1.run, [words("pip install --upgrade qurany")]);
    for (line, os) in [("update --check", "linux"), ("update", "windows")] {
        let (o, h) = ask(line, os, newer);
        assert!(h.run.is_empty() && o.text.contains("99.0.0"), "{}", o.text);
    }
    let (o, h) = ask("update", "linux", Some(r#"{"info":{"version":"0.0.1"}}"#));
    assert!(h.run.is_empty() && o.text.contains("newest"));
    assert_eq!(ask("update", "linux", Some("<html>")).0.code, 1);
}

#[test]
fn every_translation_names_its_record() {
    assert!(data::meals().iter().filter(|m| data::is_inside(&m.id)).all(|m| m.oir.starts_with(&format!("{}.", data::OIR_MEALS))));
    assert_eq!(ok("meal.info", json!({ "id": "tr-ozek" }))["oir_url"], "https://openislamicrepo.com/oir-007593.tr.3");
    assert!(ok("export.markdown", json!({ "ref": "112", "meal": "tr-ozek" }))["content"].as_str().unwrap().contains("https://openislamicrepo.com/oir-000137.ar.4, https://openislamicrepo.com/oir-007593.tr.3"));
}
