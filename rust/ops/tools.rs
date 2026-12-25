//! References, text tools, audio links, export, and what the program says about itself.
use crate::cli;
use crate::data::{self, quran, AYAHS};
use crate::engine::{closest, Result, Q};
use crate::registry::{COMMANDS, GROUPS, OPTIONS};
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

fn reciter(q: &Q) -> Result<String> {
    let s = q.get("reciter").unwrap_or_else(|| "Alafasy_128kbps".into());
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
fn urls(q: &Q) -> Result<Vec<(usize, String)>> {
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

fn sources(q: &Q) -> Result<String> {
    let mut s = "Tanzil Uthmani, tanzil.net (CC BY 3.0)".to_string();
    for (m, _) in q.meals()? {
        s += &format!("; {} ({}{}{})", m.name, m.source, if m.version.is_empty() { "" } else { " v" }, m.version);
    }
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
    let mut rows = vec![
        json!({ "what": q.say("Arabic text", "Arapça metin"), "source": "Tanzil Project, tanzil.net", "terms": "CC BY 3.0" }),
        json!({ "what": q.say("Tajweed marks", "Tecvid işaretleri"), "source": "github.com/cpfair/quran-tajweed", "terms": "CC BY 4.0" }),
        json!({ "what": q.say("Rukus, manzils", "Rükû ve menziller"), "source": "github.com/quran-center/quran-meta", "terms": "MIT" }),
        json!({ "what": q.say("Recitation links", "Tilavet bağlantıları"), "source": "everyayah.com", "terms": q.say("linked only", "yalnız bağlantı") }),
    ];
    rows.extend(data::meals().iter().map(|m| json!({ "what": m.id, "source": format!("{}{}{}", m.source, if m.publisher.is_empty() { "" } else { ", " }, m.publisher), "terms": if m.version.is_empty() { q.say("public domain", "kamu malı") } else { format!("v{}, {}", m.version, q.say("unchanged, with credit", "değiştirilmeden, kaynak gösterilerek")) } })));
    Ok(json!({ "rows": rows }))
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

fn names(group: &str) -> String {
    COMMANDS.iter().filter(|c| c.group == group).map(|c| c.name).collect::<Vec<_>>().join(" ")
}
/// Shell completion for `qn` and `qurany`; the group is the shell's name.
pub fn completion(q: &Q) -> Result {
    let groups = GROUPS.iter().map(|g| g.name).collect::<Vec<_>>().join(" ");
    let options = OPTIONS.iter().map(|o| format!("--{}", o.name)).collect::<Vec<_>>().join(" ");
    let s = match q.cmd.name {
        "bash" => {
            let cases: String = GROUPS.iter().map(|g| format!("    {}) w=\"{}\" ;;\n", g.name, names(g.name))).collect();
            format!("_qurany() {{\n  local cur=\"${{COMP_WORDS[COMP_CWORD]}}\" w=\"\"\n  if [[ $cur == -* ]]; then w=\"{options}\"\n  elif [[ $COMP_CWORD -eq 1 ]]; then w=\"{groups}\"\n  elif [[ $COMP_CWORD -eq 2 ]]; then case \"${{COMP_WORDS[1]}}\" in\n{cases}  esac; fi\n  COMPREPLY=($(compgen -W \"$w\" -- \"$cur\"))\n}}\ncomplete -F _qurany qn qurany")
        }
        "zsh" => {
            let cases: String = GROUPS.iter().map(|g| format!("    {}) compadd {} ;;\n", g.name, names(g.name))).collect();
            format!("#compdef qn qurany\n_qurany() {{\n  if [[ $PREFIX == -* ]]; then compadd -- {options}\n  elif (( CURRENT == 2 )); then compadd {groups}\n  elif (( CURRENT == 3 )); then case $words[2] in\n{cases}  esac; fi\n}}\ncompdef _qurany qn qurany")
        }
        "fish" => {
            let mut s = String::new();
            for cmd in ["qn", "qurany"] {
                for g in GROUPS {
                    s += &format!("complete -c {cmd} -f -n __fish_use_subcommand -a {} -d \"{}\"\n", g.name, if q.tr { g.tr } else { g.en });
                    s += &format!("complete -c {cmd} -f -n \"test (count (commandline -opc)) -eq 2; and contains -- {} (commandline -opc)\" -a \"{}\"\n", g.name, names(g.name));
                }
                for o in OPTIONS {
                    s += &format!("complete -c {cmd} -l {}\n", o.name);
                }
            }
            s.trim_end().to_string()
        }
        _ => {
            let cases: String = GROUPS.iter().map(|g| format!("    '{}' = '{}'\n", g.name, names(g.name))).collect();
            format!("Register-ArgumentCompleter -Native -CommandName qn, qurany -ScriptBlock {{\n  param($word, $ast, $at)\n  $sub = @{{\n{cases}  }}\n  $n = $ast.CommandElements.Count; if ($word) {{ $n-- }}\n  $w = if ($word -like '-*') {{ '{options}' }} elseif ($n -eq 1) {{ '{groups}' }} elseif ($n -eq 2) {{ $sub[\"$($ast.CommandElements[1])\"] }}\n  \"$w\" -split ' ' | Where-Object {{ $_ -and $_ -like \"$word*\" }} | ForEach-Object {{ [System.Management.Automation.CompletionResult]::new($_) }}\n}}")
        }
    };
    Ok(json!({ "content": s }))
}
