//! `qn <group> <command> ...`, the same in cargo, pip and npm.
use crate::engine::{closest, Command, Error, Result};
use crate::registry::{Group, Opt, COMMANDS, GROUPS, OPTIONS};
use crate::render::{pad, Look};
use crate::{execute, refs, text};
use serde_json::{json, Map, Value};

pub struct Output {
    pub code: i32,
    pub text: String,
    /// A translation the host has to load before asking again.
    pub meal: Option<String>,
}

pub fn group(s: &str) -> Option<&'static Group> {
    let s = text::fold(s);
    GROUPS.iter().find(|g| g.name == s || g.also == s)
}
pub fn find(group: &str, name: &str) -> Option<&'static Command> {
    let name = if name == "prev" { "previous" } else { name };
    COMMANDS.iter().find(|c| c.group == group && c.name == name)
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
        "read" | "oku" => &["ayah", "show"],
        "random" | "rastgele" => &["ayah", "random"],
        "today" | "bugun" => &["ayah", "daily"],
        "find" | "bul" => &["text", "find"],
        "commands" | "komutlar" => &["info", "commands"],
        "sources" | "kaynaklar" => &["info", "sources"],
        _ => &[],
    };
    if !quick.is_empty() {
        w.splice(0..1, quick.iter().map(|s| s.to_string()));
    }
    let Some(g) = group(&w[0]) else {
        // qn 2:255, qn yasin 1-12
        let whole = w.join(" ");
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
        cmd = find(g.name, "show").unwrap_or(cmd);
        if g.name == "sajda" || cmd.args.is_empty() || (cmd.args == "n" && rest[0].parse::<usize>().is_err()) {
            let near = closest(&rest[0], COMMANDS.iter().filter(|c| c.group == g.name).map(|c| c.name)).map(|n| format!(" {n}?")).unwrap_or_default();
            return fail(format!("{} has no command \"{}\".{near} See: qn {} --help", g.name, rest[0], g.name), format!("{} grubunda \"{}\" diye bir komut yok.{near} Hepsi: qn {} --help", g.name, rest[0], g.name));
        }
    }
    // qn surah lsit
    if cmd.args.starts_with("ref") && !rest.is_empty() && !cmd.args.contains("quote") {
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

fn usage(c: &Command) -> String {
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
    let common = "json lang color help";
    if let Some(g) = words.first().and_then(|w| group(w)) {
        if let Some(c) = words.get(1).and_then(|n| find(g.name, n)) {
            let example = if c.example.contains(' ') || c.example == "today" { c.example.to_string() } else { format!("{} {}", c.group, c.name) };
            let mut s = format!("{}\n\n{}\n\n{}\n  qn {}", look.head(&usage(c)), if look.tr { c.tr } else { c.en }, t("Example", "Örnek"), example);
            s += &format!("\n\n{}\n{}", t("Options", "Seçenekler"), options(look, &format!("{} {common}", c.options)));
            return s;
        }
        let list = COMMANDS.iter().filter(|c| c.group == g.name);
        let v = list.map(|c| (usage(c)[3..].to_string(), if look.tr { c.tr } else { c.en })).collect();
        return format!("{}\n\n{}\n\n{}: qn {} {}\n{}: qn {} <{}> --help", look.head(if look.tr { g.tr } else { g.en }), rows(look, v), t("Without a command", "Komut yazılmazsa"), g.name, g.default, t("Details", "Ayrıntı"), g.name, t("command", "komut"));
    }
    let v = GROUPS.iter().map(|g| (if look.tr && g.also != g.name { format!("{} ({})", g.name, g.also) } else { g.name.to_string() }, if look.tr { g.tr } else { g.en })).collect();
    let tries = vec![
        ("qn 2:255".to_string(), t("read an ayah", "ayet oku")),
        ("qn yasin 1-12".to_string(), t("read by name", "adıyla oku")),
        (t("qn search patience", "qn search 'sabır namaz'").to_string(), t("search a translation", "mealde ara")),
        ("qn search الصبر".to_string(), t("search the Arabic", "Arapçada ara")),
        ("qn tajweed 112".to_string(), t("see the rules in colour", "tecvidi renkli gör")),
        ("qn khatm plan --days 30".to_string(), t("plan a khatm", "hatim planla")),
    ];
    format!("{} {}  {} {}\n\n{}\n\n{}\n{}\n\n{}\n{}\n\n{}", look.head("qurany"), env!("CARGO_PKG_VERSION"), COMMANDS.len(), t("commands. Usage: qn <group> <command>", "komut. Kullanım: qn <grup> <komut>"),
        rows(look, tries), t("Groups", "Gruplar"), rows(look, v), t("Options for every command", "Her komutun seçenekleri"), options(look, common), t("More: qn <group> --help, qn commands", "Devamı: qn <grup> --help, qn komutlar"))
}

pub fn run(args: &[String], lang: &str, color: bool, host: &Map<String, Value>) -> Output {
    let mut look = Look { tr: lang == "tr", color, answer: false };
    let bad = |e: Error| Output { code: 2, text: e.message, meal: e.meal };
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
    let mut a = match split(args, look.tr) {
        Ok(a) => a,
        Err(e) => return bad(e),
    };
    match a.options.remove("color").as_ref().and_then(Value::as_str) {
        Some("always") => look.color = true,
        Some("never") => look.color = false,
        _ => {}
    }
    a.options.remove("lang");
    let as_json = a.options.remove("json").is_some();
    let wants_help = a.options.remove("help").is_some() || a.words.first().is_some_and(|w| matches!(w.as_str(), "help" | "yardim" | "yardım"));
    if a.words.first().is_some_and(|w| matches!(w.as_str(), "help" | "yardim" | "yardım")) {
        a.words.remove(0);
    }
    if a.words.is_empty() || wants_help {
        return Output { code: 0, text: help(&a.words, &look), meal: None };
    }
    let (cmd, mut params) = match route(a.words, look.tr) {
        Ok(r) => r,
        Err(e) => return bad(e),
    };
    look.answer = a.options.contains_key("answer");
    params.extend(a.options);
    params.extend(host.clone());
    match execute(cmd, &params, look.tr) {
        Ok(v) if as_json => Output { code: 0, text: serde_json::to_string_pretty(&v).unwrap(), meal: None },
        Ok(v) => Output { code: 0, text: look.answer(&v), meal: None },
        Err(e) => Output { code: 1, ..bad(e) },
    }
}
