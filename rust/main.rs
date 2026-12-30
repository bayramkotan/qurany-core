// The `qurany` and `qn` programs: they keep the reader's records, start players and answer over HTTP or MCP.
// Everything else happens in the library.
use qurany::{cli_with, reply, Host, Output};
use serde_json::{json, Value};
use std::io::{BufRead, IsTerminal, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// Where the records live; `QURANY_HOME` chooses another folder.
fn home() -> Option<PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(PathBuf::from);
    var("QURANY_HOME").or_else(|| match std::env::consts::OS {
        "windows" => var("APPDATA").map(|p| p.join("qurany")),
        "macos" => var("HOME").map(|p| p.join("Library/Application Support/qurany")),
        _ => var("XDG_DATA_HOME").or_else(|| var("HOME").map(|p| p.join(".local/share"))).map(|p| p.join("qurany")),
    })
}
/// Writes beside the file first, so that a full disk never leaves half a file.
fn save(path: &Path, text: &str) -> std::io::Result<()> {
    if let Some(d) = path.parent() {
        std::fs::create_dir_all(d)?;
    }
    let near = path.with_extension("new");
    std::fs::write(&near, text)?;
    std::fs::rename(&near, path)
}
fn fail(text: impl std::fmt::Display) -> ! {
    let _ = writeln!(std::io::stderr(), "{text}");
    std::process::exit(1);
}

struct Desk {
    lang: &'static str,
    color: bool,
    home: Option<PathBuf>,
    stdin: Option<String>,
}

impl Desk {
    fn host(&self) -> Host {
        let state = self.home.as_ref().map(|h| match std::fs::read_to_string(h.join("state.json")) {
            Ok(t) => match serde_json::from_str::<Value>(&t) {
                Ok(v) if v.is_object() => v,
                _ => fail(format!("{}: not readable as JSON. Repair or move it; nothing was changed.", h.join("state.json").display())),
            },
            Err(_) => json!({ "v": 1 }),
        });
        if let Some(s) = &state {
            s["meals"].as_array().into_iter().flatten().for_each(qurany::data::register);
        }
        let cargo = std::env::current_exe().is_ok_and(|p| p.components().any(|c| c.as_os_str() == ".cargo"));
        Host { os: std::env::consts::OS.into(), home: self.home.as_ref().map(|h| h.display().to_string()).unwrap_or_default(), via: if cargo { "cargo".into() } else { String::new() }, upgrade: if cargo { ["cargo", "install", "qurany"].map(String::from).to_vec() } else { vec![] }, width: std::env::var("COLUMNS").ok().and_then(|c| c.parse().ok()).unwrap_or(0), state, stdin: self.stdin.clone(), ..Host::default() }
    }
    /// The text of a translation the reader has fetched or added.
    fn load(&self, id: &str) -> bool {
        let text = self.home.as_ref().and_then(|h| std::fs::read_to_string(h.join("meals").join(format!("{id}.json"))).ok());
        text.and_then(|t| serde_json::from_str(&t).ok()).is_some_and(|m| qurany::add_meal(&m).is_ok())
    }
    /// Asks the engine, and once more when it needs a translation or a download.
    fn ask(&self, f: &dyn Fn(&mut Host) -> Output) -> (Output, Host) {
        let mut fetched = None;
        loop {
            let mut h = self.host();
            h.fetched = fetched.take();
            let o = f(&mut h);
            if let Some(id) = &o.meal {
                if self.load(id) {
                    continue;
                }
            }
            if let Some(url) = &h.fetch {
                // several files may follow each other; what has arrived is kept first
                self.act(&h);
                let _ = writeln!(std::io::stderr(), "{}", o.text);
                match Command::new("curl").args(["-fsSL", "--retry", "2", url]).output() {
                    Ok(r) if r.status.success() => fetched = Some(String::from_utf8_lossy(&r.stdout).into_owned()),
                    Ok(r) => fail(String::from_utf8_lossy(&r.stderr).trim()),
                    Err(e) => fail(format!("curl: {e}")),
                }
                continue;
            }
            return (o, h);
        }
    }
    /// Prints and acts; "Copied." is only said once it is.
    fn finish(&self, o: &Output, h: &Host) {
        if o.code == 0 && h.feed.is_some() {
            self.act(h);
        }
        print(o);
        if o.code == 0 && h.feed.is_none() {
            self.act(h);
        }
    }
    /// Does what the answer asks for: records, files, programs.
    fn act(&self, h: &Host) {
        for (path, text) in &h.write {
            let p = match (path.strip_prefix("~qurany/"), &self.home) {
                (Some(p), Some(h)) => h.join(p),
                _ => PathBuf::from(path),
            };
            let done = if text.is_empty() { std::fs::remove_file(&p).or(Ok(())) } else { save(&p, text) };
            if let Err(e) = done {
                fail(format!("{}: {e}", p.display()));
            }
        }
        if let (true, Some(home), Some(s)) = (h.changed, &self.home, &h.state) {
            let p = home.join("state.json");
            if let Err(e) = save(&p, &serde_json::to_string(s).unwrap()) {
                fail(format!("{}: {e}", p.display()));
            }
        }
        if h.run.is_empty() {
            return;
        }
        for a in &h.run {
            let mut c = Command::new(&a[0]);
            c.args(&a[1..]);
            if h.feed.is_some() {
                c.stdin(Stdio::piped());
            }
            let Ok(mut p) = c.spawn() else { continue };
            if let (Some(t), Some(mut i)) = (&h.feed, p.stdin.take()) {
                let _ = i.write_all(t.as_bytes());
            }
            let _ = p.wait();
            return;
        }
        fail(format!("None of these programs is installed: {}", h.run.iter().map(|a| a[0].as_str()).collect::<Vec<_>>().join(", ")));
    }
}

fn print(o: &Output) {
    // a closed pipe (qn ... | head) is not an error
    if o.code != 0 {
        let _ = writeln!(std::io::stderr(), "{}", o.text);
    } else if !o.text.is_empty() {
        let _ = writeln!(std::io::stdout(), "{}", o.text);
    }
}

fn answer_http(desk: &Desk, port: u16) -> ! {
    let l = std::net::TcpListener::bind(("127.0.0.1", port)).unwrap_or_else(|e| fail(format!("127.0.0.1:{port}: {e}")));
    for s in l.incoming().flatten() {
        let mut r = std::io::BufReader::new(&s);
        let mut line = String::new();
        let _ = s.set_read_timeout(Some(std::time::Duration::from_secs(5)));
        if r.read_line(&mut line).is_err() {
            continue;
        }
        let mut h = String::new();
        while r.read_line(&mut h).is_ok_and(|n| n > 2) {
            h.clear();
        }
        let mut w = line.split(' ');
        let (method, target) = (w.next().unwrap_or(""), w.next().unwrap_or("/"));
        let mut a = qurany::http(target);
        while a["meal"].as_str().is_some_and(|m| desk.load(m)) {
            a = qurany::http(target);
        }
        let body = if method == "GET" { a["body"].as_str().unwrap_or("{}") } else { "{\"error\":\"method\"}" };
        let status = if method == "GET" { a["status"].as_u64().unwrap_or(500) } else { 405 };
        let _ = write!(&s, "HTTP/1.1 {status} {}\r\nContent-Type: application/json; charset=utf-8\r\nAccess-Control-Allow-Origin: *\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", if status == 200 { "OK" } else { "Error" }, body.len());
    }
    std::process::exit(0);
}
fn answer_mcp(desk: &Desk) -> ! {
    desk.host();
    for line in std::io::stdin().lines().map_while(Result::ok).filter(|l| !l.trim().is_empty()) {
        let mut a = qurany::mcp(&line);
        while a["meal"].as_str().is_some_and(|m| desk.load(m)) {
            a = qurany::mcp(&line);
        }
        if let Some(t) = a["line"].as_str() {
            let mut out = std::io::stdout();
            if writeln!(out, "{t}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
    std::process::exit(0);
}

/// The language of the Windows interface; there LANG is seldom set.
#[cfg(windows)]
fn turkish_windows() -> bool {
    #[link(name = "kernel32")]
    extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
    }
    unsafe { GetUserDefaultUILanguage() & 0x3ff == 0x1f }
}
#[cfg(not(windows))]
fn turkish_windows() -> bool {
    false
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let named = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty());
    let lang = if named.map_or_else(turkish_windows, |v| v.to_lowercase().starts_with("tr")) { "tr" } else { "en" };
    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let stdin = args.iter().any(|a| a == "-").then(|| {
        let mut b = vec![];
        let _ = std::io::stdin().read_to_end(&mut b);
        String::from_utf8_lossy(&b).into_owned()
    });
    let desk = Desk { lang, color, home: home(), stdin };
    let (mut o, mut h) = desk.ask(&|h| cli_with(&args, desk.lang, desk.color, h));
    if h.serve.as_ref().is_some_and(|s| s["mcp"] == true) {
        answer_mcp(&desk);
    }
    desk.finish(&o, &h);
    if let Some(p) = h.serve.as_ref().and_then(|s| s["http"].as_u64()) {
        answer_http(&desk, p as u16);
    }
    while let Some(a) = h.ask.take() {
        let _ = write!(std::io::stdout(), "\n{}", a["prompt"].as_str().unwrap_or(""));
        let _ = std::io::stdout().flush();
        let mut line = String::new();
        let read = std::io::stdin().read_line(&mut line).unwrap_or(0);
        if read == 0 {
            let _ = writeln!(std::io::stdout());
        }
        let line = (read > 0).then(|| line.trim_end_matches(['\n', '\r']).to_string());
        (o, h) = desk.ask(&|h| reply(&a["session"], line.as_deref(), desk.lang, desk.color, h));
        desk.finish(&o, &h);
    }
    std::process::exit(o.code);
}
