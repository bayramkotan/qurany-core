use std::io::{IsTerminal, Write};

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let turkish = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().filter_map(|k| std::env::var(k).ok()).find(|v| !v.is_empty());
    let lang = if turkish.is_some_and(|v| v.to_lowercase().starts_with("tr")) { "tr" } else { "en" };
    let color = std::io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none();
    let out = qurany::cli(&args, lang, color);
    // a closed pipe (qn ... | head) is not an error
    if out.code == 0 {
        let _ = writeln!(std::io::stdout(), "{}", out.text);
    } else {
        let _ = writeln!(std::io::stderr(), "{}", out.text);
    }
    std::process::exit(out.code);
}
