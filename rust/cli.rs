//! `qn <group> <command> ...`, the same in cargo, pip and npm.
use crate::engine::{closest, Command, Error, Host, Result};
use crate::registry::{common, turkish, Group, Opt, COMMANDS, GROUPS, OPTIONS};
use crate::render::{pad, Look};
use crate::{execute, out, refs, text};
use serde_json::{json, Map, Value};
use std::cell::RefCell;

pub struct Output {
    pub code: i32,
    pub text: String,
    /// A translation the host has to load before asking again.
    pub meal: Option<String>,
}

pub fn group(s: &str) -> Option<&'static Group> {
    let s = text::fold(s);
    GROUPS.iter().find(|g| g.name == s || text::fold(g.also) == s)
}
pub fn find(group: &str, name: &str) -> Option<&'static Command> {
    let name = if name == "prev" { "previous" } else { name };
    let mine = || COMMANDS.iter().filter(|c| c.group == group);
    mine().find(|c| c.name == name).or_else(|| {
        let f = text::fold(name).replace(' ', "");
        mine().find(|c| c.name == f || turkish(c.name).is_some_and(|t| text::fold(t) == f))
    })
}
/// Splits a line as a shell does: '...' and "..." keep words together.
pub fn words(line: &str) -> Vec<String> {
    let (mut out, mut now, mut quote, mut open) = (vec![], String::new(), None, false);
    for c in line.chars() {
        match (quote, c) {
            (None, '\'' | '"') if !open || c == '"' => (quote, open) = (Some(c), true),
            (Some(q), c) if q == c => quote = None,
            (None, c) if c.is_whitespace() => {
                if open || !now.is_empty() {
                    out.push(std::mem::take(&mut now));
                }
                open = false;
            }
            (_, c) => {
                // an apostrophe inside a word belongs to it: Kur'an
                open = true;
                now.push(c);
            }
        }
    }
    if open || !now.is_empty() {
        out.push(now);
    }
    out
}

struct Args {
    words: Vec<String>,
    options: Map<String, Value>,
}

fn split(args: &[String], tr: bool) -> Result<Args> {
    let fail = |en: String, t: String| Err(Error { code: "option", message: if tr { t } else { en }, meal: None });
    let mut out = Args { words: vec![], options: Map::new() };
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a == "--" {
            out.words.extend(it.cloned());
            break;
        }
        let dash = a.starts_with('-') && a.len() > 1 && !a[1..].starts_with(|c: char| c.is_ascii_digit());
        if !dash {
            out.words.push(a.clone());
            continue;
        }
        let (name, value) = a.split_once('=').map_or((a.as_str(), None), |(n, v)| (n, Some(v.to_string())));
        let found: Option<&Opt> = OPTIONS.iter().find(|o| name.strip_prefix("--") == Some(o.name) || (!o.short.is_empty() && name.strip_prefix('-') == Some(o.short)));
        let Some(o) = found else {
            let near = closest(name.trim_start_matches('-'), OPTIONS.iter().map(|o| o.name)).map(|n| format!(" --{n}?")).unwrap_or_default();
            return fail(format!("Unknown option {name}.{near}"), format!("{name} diye bir seçenek yok.{near}"));
        };
        let v = match (o.value, value) {
            (true, Some(v)) => Value::String(v),
            (true, None) => match it.next() {
                Some(v) => Value::String(v.clone()),
                None => return fail(format!("--{} needs a value.", o.name), format!("--{} bir değer ister.", o.name)),
            },
            (false, None) => Value::Bool(true),
            (false, Some(_)) => return fail(format!("--{} takes no value.", o.name), format!("--{} değer almaz.", o.name)),
        };
        out.options.insert(o.name.into(), v);
    }
    Ok(out)
}

/// Finds the command and names its arguments.
fn route(mut w: Vec<String>, tr: bool) -> Result<(&'static Command, Map<String, Value>)> {
    let fail = |en: String, t: String| Err(Error { code: "command", message: if tr { t } else { en }, meal: None });
    let quick: &[&str] = match text::fold(&w[0]).as_str() {
        "random" | "rastgele" => &["ayah", "random"],
        "today" | "bugun" => &["ayah", "daily"],
        "find" | "bul" => &["text", "find"],
        "commands" | "komutlar" => &["info", "commands"],
        "sources" | "kaynaklar" => &["info", "sources"],
        "update" | "upgrade" | "guncelle" => &["info", "update"],
        _ => &[],
    };
    if !quick.is_empty() {
        w.splice(0..1, quick.iter().map(|s| s.to_string()));
    }
    let Some(g) = group(&w[0]) else {
        // qn 2:255, qn yasin 1-12, qn @dua
        let whole = w.join(" ");
        if whole.starts_with('@') {
            return Ok((find("ayah", "show").unwrap(), json!({ "ref": whole }).as_object().unwrap().clone()));
        }
        return match refs::parse(&whole) {
            Ok(_) => Ok((find("ayah", "show").unwrap(), json!({ "ref": whole }).as_object().unwrap().clone())),
            Err(e) if e.range.is_some() || whole.starts_with(|c: char| c.is_ascii_digit()) => Ok((find("ayah", "show").unwrap(), json!({ "ref": whole }).as_object().unwrap().clone())),
            Err(e) => {
                let word = text::fold(&w[0]);
                let command = closest(&word, GROUPS.iter().flat_map(|g| [g.name, g.also])).map(String::from);
                // one letter off is a slip of the finger; beyond that a surah name is the better guess
                let near = command.clone().filter(|c| text::distance(c, &word) == 1).or(e.near).or(command);
                let (a, b) = near.map_or((String::new(), String::new()), |n| (format!(" Did you mean {n}?"), format!(" {n} mi demek istedin?")));
                fail(format!("No command \"{}\".{a} To search: qn search {whole}", w[0]), format!("\"{}\" diye bir komut yok.{b} Aramak için: qn search {whole}", w[0]))
            }
        };
    };
    let mut rest = &w[1..];
    let default = find(g.name, g.default).unwrap();
    let mut cmd = default;
    if let Some(c) = rest.first().and_then(|n| find(g.name, n)) {
        // `qn search word` alone looks for "word"
        let needs = !c.args.is_empty() && !c.args.contains('?');
        if !(needs && rest.len() == 1 && g.name == "search") {
            (cmd, rest) = (c, &rest[1..]);
        }
    }
    // qn surah yasin, qn juz 30
    if cmd.args.is_empty() && cmd.name == g.default && !rest.is_empty() {
        cmd = ["show", "info", "add", "get"].iter().find_map(|n| COMMANDS.iter().find(|c| c.group == g.name && c.name == *n)).filter(|_| g.name != "alias").unwrap_or(cmd);
        if g.name == "sajda" || cmd.args.is_empty() || (cmd.args == "n" && rest[0].parse::<usize>().is_err()) {
            let near = closest(&rest[0], COMMANDS.iter().filter(|c| c.group == g.name).map(|c| c.name)).map(|n| format!(" {n}?")).unwrap_or_default();
            return fail(format!("{} has no command \"{}\".{near} See: qn {} --help", g.name, rest[0], g.name), format!("{} grubunda \"{}\" diye bir komut yok.{near} Hepsi: qn {} --help", g.name, rest[0], g.name));
        }
    }
    // qn surah lsit
    if matches!(cmd.args, "ref..." | "ref?...") && !rest.is_empty() && !rest.iter().any(|w| w.contains(['@', '/'])) {
        if let Err(e) = refs::parse(&rest.join(" ")) {
            let near = closest(&rest[0], COMMANDS.iter().filter(|c| c.group == g.name).map(|c| c.name));
            if let (Some(n), None, None) = (near, e.near, e.range) {
                return fail(format!("{} has no command \"{}\". Did you mean {n}?", g.name, rest[0]), format!("{} grubunda \"{}\" diye bir komut yok. {n} mi demek istedin?", g.name, rest[0]));
            }
        }
    }
    let mut out = Map::new();
    let names = cmd.args.split(' ').filter(|a| !a.is_empty()).peekable();
    for n in names {
        let key = n.trim_end_matches("...").trim_end_matches('?');
        if n.ends_with("...") {
            if !rest.is_empty() {
                out.insert(key.into(), rest.join(" ").into());
            }
            rest = &[];
        } else if let Some((first, more)) = rest.split_first() {
            out.insert(key.into(), first.clone().into());
            rest = more;
        }
    }
    if !rest.is_empty() {
        return fail(format!("\"{}\" is one word too many. Example: qn {}", rest[0], cmd.example), format!("\"{}\" fazla geldi. Örnek: qn {}", rest[0], cmd.example));
    }
    Ok((cmd, out))
}

pub fn usage(c: &Command) -> String {
    let args: Vec<String> = c.args.split(' ').filter(|a| !a.is_empty()).map(|a| {
        let k = a.trim_end_matches("...").trim_end_matches('?');
        if a.contains('?') { format!("[{k}]") } else { format!("<{k}>") }
    }).collect();
    format!("qn {} {} {}", c.group, c.name, args.join(" ")).trim_end().to_string()
}
fn rows(look: &Look, v: Vec<(String, &str)>) -> String {
    let wide = v.iter().map(|r| r.0.chars().count()).max().unwrap_or(0);
    v.iter().map(|(a, b)| format!("  {}  {}", look.head(&pad(a, wide)), b)).collect::<Vec<_>>().join("\n")
}
fn options(look: &Look, names: &str) -> String {
    let list: Vec<&str> = names.split(' ').collect();
    rows(look, OPTIONS.iter().filter(|o| list.contains(&o.name)).map(|o| {
        let short = if o.short.is_empty() { "    ".into() } else { format!("-{}, ", o.short) };
        (format!("{short}--{}{}", o.name, if o.value { " …" } else { "" }), if look.tr { o.tr } else { o.en })
    }).collect())
}

fn help(words: &[String], look: &Look) -> String {
    let t = |en: &'static str, tr: &'static str| if look.tr { tr } else { en };
    let every = || OPTIONS.iter().filter(|o| common(o.name)).map(|o| o.name).collect::<Vec<_>>().join(" ");
    if let Some(g) = words.first().and_then(|w| group(w)) {
        if let Some(c) = words.get(1).and_then(|n| find(g.name, n)) {
            let mut s = format!("{}\n\n{}\n\n{}\n  qn {}", look.head(&usage(c)), if look.tr { c.tr } else { c.en }, t("Example", "Örnek"), crate::ops::tools::example(c));
            if let Some(n) = turkish(c.name).filter(|_| look.tr) {
                s += &format!("\n\nTürkçe adı\n  qn {} {n}", g.also);
            }
            if !c.options.is_empty() {
                s += &format!("\n\n{}\n{}", t("Options", "Seçenekler"), options(look, c.options));
            }
            s += &format!("\n\n{}\n{}", t("For every command", "Her komutta"), options(look, &every()));
            return s;
        }
        let list = COMMANDS.iter().filter(|c| c.group == g.name);
        let v = list.map(|c| {
            let u = usage(c)[3..].to_string();
            (match turkish(c.name).filter(|_| look.tr) {
                Some(n) => u.replacen(&format!(" {}", c.name), &format!(" {}|{n}", c.name), 1),
                None => u,
            }, if look.tr { c.tr } else { c.en })
        }).collect();
        return format!("{}\n\n{}\n\n{}: qn {} {}\n{}: qn {} <{}> --help", look.head(if look.tr { g.tr } else { g.en }), rows(look, v), t("Without a command", "Komut yazılmazsa"), g.name, g.default, t("Details", "Ayrıntı"), g.name, t("command", "komut"));
    }
    let part = |names: &[&str]| rows(look, GROUPS.iter().filter(|g| names.contains(&g.name)).map(|g| (if look.tr && g.also != g.name { format!("{} ({})", g.name, g.also) } else { g.name.to_string() }, if look.tr { g.tr } else { g.en })).collect());
    let tries = vec![
        ("qn 2:255".to_string(), t("read an ayah", "ayet oku")),
        ("qn read open".to_string(), t("turn the pages", "sayfaları çevir")),
        (t("qn search patience", "qn ara 'sabır namaz'").to_string(), t("search a translation", "mealde ara")),
        ("qn search الصبر".to_string(), t("search the Arabic", "Arapçada ara")),
        (t("qn name moses", "qn isim musa").to_string(), t("where a name occurs", "bir ad nerelerde geçer")),
        ("qn quiz play".to_string(), t("test yourself", "kendini sına")),
        (t("qn info find memorise", "qn info find ezber").to_string(), t("find a command by what it does", "ne yaptığına göre komut bul")),
    ];
    let sections = [
        (t("Reading", "Okuma"), &["read", "ayah", "surah", "meal", "tafsir", "reading", "juz", "hizb", "quarter", "page", "manzil", "ruku", "sajda"][..]),
        (t("Searching and counting", "Arama ve sayma"), &["search", "word", "root", "grammar", "letter", "sign", "abjad", "name", "tajweed", "stats", "chart"][..]),
        (t("Learning and keeping", "Öğrenme ve takip"), &["khatm", "hifz", "ask", "quiz", "log", "bookmark", "note", "collection"][..]),
        (t("Tools", "Araçlar"), &["text", "ref", "audio", "export", "date"][..]),
        (t("qurany itself", "qurany'nin kendisi"), &["info", "config", "alias", "shell", "serve", "completion"][..]),
    ];
    let list: Vec<String> = sections.iter().map(|(n, g)| format!("{n}\n{}", part(g))).collect();
    format!("{} {}  {} {}\n\n{}\n\n{}\n\n{}\n{}\n\n{}", look.head("qurany"), env!("CARGO_PKG_VERSION"), COMMANDS.len(), t("commands. Usage: qn <group> <command>", "komut. Kullanım: qn <grup> <komut>"),
        rows(look, tries), list.join("\n\n"), t("Options for every command", "Her komutun seçenekleri"), options(look, &every()), t("More: qn <group> --help, qn commands", "Devamı: qn <grup> --help, qn komutlar"))
}

fn output(e: Error, code: i32) -> Output {
    Output { code, text: e.message, meal: e.meal }
}

pub fn run(args: &[String], lang: &str, color: bool, base: &Map<String, Value>, host: &mut Host) -> Output {
    let lang = host.config("lang").unwrap_or_else(|| lang.to_string());
    let mut look = Look { tr: lang == "tr", color, answer: false };
    match host.config("color").as_deref() {
        Some("always") => look.color = true,
        Some("never") => look.color = false,
        _ => {}
    }
    // the language of the messages must be known before anything can go wrong
    if let Some(i) = args.iter().position(|a| a == "--lang" || a == "-l") {
        look.tr = args.get(i + 1).is_some_and(|l| l == "tr");
    } else if let Some(l) = args.iter().find_map(|a| a.strip_prefix("--lang=")) {
        look.tr = l == "tr";
    }
    if let [one] = args {
        if matches!(one.as_str(), "--version" | "-V" | "-v" | "version") {
            return Output { code: 0, text: format!("qurany {}", env!("CARGO_PKG_VERSION")), meal: None };
        }
    }
    // the reader's own short commands
    let mut args = args.to_vec();
    let own = args.first().and_then(|a| host.state.as_ref()?["alias"][a].as_str().map(words));
    if let Some(w) = own {
        args.splice(0..1, w);
    }
    let mut a = match split(&args, look.tr) {
        Ok(a) => a,
        Err(e) => return output(e, 2),
    };
    let mut take = |k: &str| a.options.remove(k).and_then(|v| v.as_str().map(String::from).or(Some(String::new())));
    match take("color").as_deref() {
        Some("always") => look.color = true,
        Some("never") => look.color = false,
        _ => {}
    }
    take("lang");
    let format = if take("json").is_some() { Some("json".to_string()) } else { take("format").or_else(|| host.config("format")) };
    let (template, file, copy) = (take("template"), take("out"), take("copy").is_some());
    let wants_help = take("help").is_some() || a.words.first().is_some_and(|w| matches!(w.as_str(), "help" | "yardim" | "yardım"));
    if let Some(f) = format.as_deref().filter(|f| !out::FORMATS.contains(f)) {
        let all = out::FORMATS.join(", ");
        return Output { code: 2, text: if look.tr { format!("\"{f}\" diye bir biçim yok. Olanlar: {all}") } else { format!("No format \"{f}\". There are: {all}") }, meal: None };
    }
    if a.words.first().is_some_and(|w| matches!(w.as_str(), "help" | "yardim" | "yardım")) {
        a.words.remove(0);
    }
    if a.words.is_empty() || wants_help {
        return Output { code: 0, text: help(&a.words, &look), meal: None };
    }
    if a.words.iter().any(|w| w == "-") {
        let Some(t) = host.stdin.as_ref().map(|t| t.trim().to_string()).filter(|t| !t.is_empty()) else {
            return Output { code: 2, text: if look.tr { "- borudan gelen metni bekler, bir şey gelmedi. Örnek: qn ref merge - < dosya" } else { "- stands for text from a pipe, and nothing came. Example: qn ref merge - < file" }.into(), meal: None };
        };
        a.words.iter_mut().filter(|w| *w == "-").for_each(|w| *w = t.clone());
    }
    let (cmd, mut params) = match route(a.words, look.tr) {
        Ok(r) => r,
        Err(e) => return output(e, 2),
    };
    look.answer = a.options.contains_key("answer");
    params.extend(a.options);
    params.extend(base.clone());
    if file.is_some() || copy {
        look.color = false;
    }
    let cell = RefCell::new(std::mem::take(host));
    let answer = execute(cmd, &params, look.tr, &cell);
    *host = cell.into_inner();
    if let Some(a) = &mut host.ask {
        a["session"]["lang"] = json!(if look.tr { "tr" } else { "en" });
    }
    let v = match answer {
        Ok(v) => v,
        Err(e) => return output(e, 1),
    };
    let text = match template {
        Some(t) => out::fill(&v, &t),
        None => out::format(&v, format.as_deref().unwrap_or("text"), &look),
    };
    let say = |en: String, tr: String| Output { code: 0, text: if look.tr { tr } else { en }, meal: None };
    if let Some(f) = file {
        let n = text.lines().count();
        host.write.push((f.clone(), text + "\n"));
        return say(format!("Written: {f} ({n} lines)"), format!("Yazıldı: {f} ({n} satır)"));
    }
    if copy {
        host.run = match host.os.as_str() {
            "macos" => vec![vec!["pbcopy".into()]],
            // clip.exe does not read UTF-8
            "windows" => vec![["powershell", "-NoProfile", "-Command", "[Console]::InputEncoding=[Text.UTF8Encoding]::new($false); Set-Clipboard -Value ([Console]::In.ReadToEnd())"].map(String::from).to_vec()],
            _ => [&["wl-copy"][..], &["xclip", "-selection", "clipboard"], &["xsel", "-ib"]].iter().map(|c| c.iter().map(|s| s.to_string()).collect()).collect(),
        };
        host.feed = Some(text);
        return say("Copied.".into(), "Kopyalandı.".into());
    }
    Output { code: 0, text, meal: None }
}

/// Goes on with a conversation. In the shell a line is a command, unless one of them has asked something.
pub fn reply(session: &Value, line: Option<&str>, lang: &str, color: bool, base: &Map<String, Value>, host: &mut Host) -> Output {
    let lang = session["lang"].as_str().unwrap_or(lang).to_string();
    let tr = lang == "tr";
    if session["shell"] == true {
        let leaves = |l: &str| matches!(text::fold(l).as_str(), "q" | "quit" | "exit" | "cik" | "cikis");
        let inner = session["inner"].is_object();
        let Some(l) = line.filter(|l| inner || !leaves(l)) else {
            return Output { code: 0, text: String::new(), meal: None };
        };
        let mut o = if inner {
            reply(&session["inner"], line, &lang, color, base, host)
        } else if l.trim().is_empty() {
            Output { code: 0, text: String::new(), meal: None }
        } else {
            // a language set inside the session holds from the next line on
            let lang = host.config("lang").unwrap_or_else(|| lang.clone());
            run(&words(l.trim().strip_prefix("qn ").unwrap_or(l.trim())), &lang, color, base, host)
        };
        if o.meal.is_some() {
            return o;
        }
        // a slip in one line does not end the session
        o.code = 0;
        host.serve = None;
        let next = host.ask.take().filter(|a| a["session"]["shell"] != true);
        host.ask = Some(match next {
            Some(a) => json!({ "prompt": a["prompt"], "session": { "shell": true, "lang": lang, "inner": a["session"] } }),
            None => json!({ "prompt": "qn> ", "session": { "shell": true, "lang": lang } }),
        });
        return o;
    }
    let (g, n) = session["run"].as_str().and_then(|r| r.split_once('.')).unwrap_or(("", ""));
    let Some(cmd) = find(g, n) else { return Output { code: 2, text: "session?".into(), meal: None } };
    let mut params = session["with"].as_object().cloned().unwrap_or_default();
    params.extend(base.clone());
    let look = Look { tr, color, answer: false };
    let cell = RefCell::new(std::mem::take(host));
    let answer = crate::session::step(&crate::engine::Q { cmd, params: &params, tr, host: &cell }, &session["data"], line);
    *host = cell.into_inner();
    if let Some(a) = &mut host.ask {
        a["session"]["lang"] = json!(lang);
    }
    match answer {
        Ok(v) => Output { code: 0, text: look.answer(&v), meal: None },
        Err(e) => output(e, 1),
    }
}
