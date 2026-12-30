//! Plans, exercises, questions, sound and files beyond the first set.
use super::explore::split;
use super::plan::{self, four, parse_date, write_date, PAGES};
use super::tools::{sources, urls};
use super::{date, read};
use crate::data::{self, quran, tajweed, AYAHS};
use crate::engine::{Result, Q};
use crate::{packs, refs, text};
use serde_json::{json, Value};

// ---- khatm

/// How long a passage takes to read aloud.
pub fn read_time(q: &Q) -> Result {
    let pace = q.within("pace", Some(75), 20, 400)?;
    let words: usize = q.ayahs()?.iter().map(|&i| quran().ayahs[i].words.len()).sum();
    let minutes = words.div_ceil(pace);
    let shown = if minutes < 60 { q.say(&format!("{minutes} min"), &format!("{minutes} dk")) } else { q.say(&format!("{} h {} min", minutes / 60, minutes % 60), &format!("{} sa {} dk", minutes / 60, minutes % 60)) };
    Ok(json!({ "words": words, "words_a_minute": pace, "minutes": minutes, "time": shown, "note": q.say("An estimate. A calm reading is about 75 words a minute; set your own with --pace.", "Yaklaşık değerdir. Sakin okuma dakikada 75 kelime kadardır; kendi hızını --pace ile ver.") }))
}
pub fn khatm_week(q: &Q) -> Result {
    let d = plan::start(q)?;
    let k = quran();
    let rows: Vec<Value> = (1..=7).map(|n| {
        let (a, b) = k.span("manzil", n);
        json!({ "day": n, "date": write_date(d + n as i64 - 1), "from": k.reference(a), "to": k.reference(b), "pages": k.part("page", b) - k.part("page", a) + 1, "surah": q.surah_name(k.ayahs[a].surah) })
    }).collect();
    Ok(json!({ "days": 7, "rows": rows }))
}
/// Every day in five portions, one after each prayer.
pub fn khatm_prayers(q: &Q) -> Result {
    let days = q.within("days", Some(30), 1, 365)?;
    let d = plan::start(q)?;
    let all: Vec<usize> = (0..AYAHS).collect();
    let names = if q.tr { ["sabah", "öğle", "ikindi", "akşam", "yatsı"] } else { ["fajr", "dhuhr", "asr", "maghrib", "isha"] };
    let parts = split(&all, days * 5);
    let rows: Vec<Value> = parts.chunks(5).enumerate().map(|(i, p)| {
        let mut v = json!({ "day": i + 1, "date": write_date(d + i as i64) });
        p.iter().zip(names).for_each(|(x, n)| v[n] = json!(refs::write(x.0, x.1)));
        v
    }).collect();
    Ok(json!({ "days": days, "rows": rows }))
}
fn portions(q: &Q, from: usize, days: usize, day0: i64) -> Vec<Value> {
    let (left, k) = (PAGES + 1 - from, quran());
    (0..days).map(|d| {
        let (a, b) = (from + d * left / days, from + (d + 1) * left / days - 1);
        let (x, y) = (k.span("page", a).0, k.span("page", b).1);
        json!({ "day": d + 1, "date": write_date(day0 + d as i64), "pages": if a == b { a.to_string() } else { format!("{a}-{b}") }, "from": k.reference(x), "to": k.reference(y), "surah": q.surah_name(k.ayahs[x].surah) })
    }).collect()
}
pub fn khatm_ramadan(q: &Q) -> Result {
    let (y, a, n) = date::next_ramadan(q)?;
    Ok(json!({ "hijri_year": y, "days": n, "rows": portions(q, 1, n as usize, a), "note": q.say("The first day is calculated and may differ by a day.", "İlk gün hesapla bulunur, bir gün oynayabilir.") }))
}
/// The plan as a calendar file.
pub fn khatm_calendar(q: &Q) -> Result {
    let from = plan::from_page(q)?;
    let days = q.within("days", Some(30), 1, PAGES + 1 - from)?;
    let day0 = plan::start(q)?;
    let mut out = "BEGIN:VCALENDAR\r\nVERSION:2.0\r\nPRODID:-//qurany//khatm//EN\r\n".to_string();
    for r in portions(q, from, days, day0) {
        let s = |k: &str| r[k].as_str().unwrap_or("").to_string();
        let day = parse_date(q, &s("date"))?;
        out += &format!("BEGIN:VEVENT\r\nUID:qurany-{}-{}@qurany\r\nDTSTAMP:{}T000000Z\r\nDTSTART;VALUE=DATE:{}\r\nDTEND;VALUE=DATE:{}\r\nSUMMARY:{} {} ({} {})\r\nDESCRIPTION:{} - {}\\, {}\r\nEND:VEVENT\r\n", day0, r["day"], write_date(day0).replace('-', ""), s("date").replace('-', ""), write_date(day + 1).replace('-', ""),
            q.say("Khatm, day", "Hatim, gün"), r["day"], q.say("pages", "sayfa"), s("pages"), s("from"), s("to"), s("surah"));
    }
    Ok(json!({ "content": out + "END:VCALENDAR" }))
}

// ---- memorising

pub fn hifz_shuffle(q: &Q) -> Result {
    let (a, b) = q.spans()?[0];
    if b == a || b - a > 29 {
        return q.err("range", "Choose 2 to 30 ayahs.", "2 ile 30 arasında ayet seç.");
    }
    let mut rng = q.rng()?;
    let mut v: Vec<usize> = (a..=b).collect();
    rng.shuffle(&mut v);
    let order: Vec<String> = (a..=b).map(|i| (v.iter().position(|x| *x == i).unwrap() + 1).to_string()).collect();
    let rows: Vec<Value> = v.iter().enumerate().map(|(n, &i)| json!({ "n": n + 1, "words": quran().ayahs[i].text })).collect();
    let mut out = json!({ "rows": rows, "seed": rng.seed });
    if q.flag("answer") {
        out["answer"] = json!(order.join(" "));
    } else {
        out["note"] = json!(q.say(&format!("Put them in order. The answer: --seed {} --answer", rng.seed), &format!("Sıraya koy. Cevap için: --seed {} --answer", rng.seed)));
    }
    Ok(out)
}
pub fn hifz_endings(q: &Q) -> Result {
    let n = q.within("n", Some(2), 1, 20)?;
    let rows: Vec<Value> = q.ayahs()?.into_iter().map(|i| {
        let a = &quran().ayahs[i];
        let from = a.words[a.words.len().saturating_sub(n)].start;
        json!({ "ref": quran().reference(i), "text": format!("{}{}", if a.words.len() > n { "… " } else { "" }, text::cut(a.text, from, a.words[a.words.len() - 1].end)) })
    }).collect();
    Ok(json!({ "ayahs": rows }))
}
/// The end of one ayah with the beginning of the next: where memory breaks most often.
pub fn hifz_joins(q: &Q) -> Result {
    let n = q.within("n", Some(3), 1, 10)?;
    let ids = q.ayahs()?;
    let rows: Vec<Value> = ids.windows(2).filter(|w| w[1] == w[0] + 1).map(|w| {
        let (a, b) = (&quran().ayahs[w[0]], &quran().ayahs[w[1]]);
        let from = a.words[a.words.len().saturating_sub(n)].start;
        json!({ "ref": refs::write(w[0], w[1]), "text": format!("{} ۝ {}", text::cut(a.text, from, a.words[a.words.len() - 1].end), text::cut(b.text, 0, b.words[n.min(b.words.len()) - 1].end)) })
    }).collect();
    if rows.is_empty() {
        return q.err("range", "Choose at least two ayahs in a row.", "Art arda en az iki ayet seç.");
    }
    Ok(json!({ "ayahs": rows }))
}
pub fn hifz_cards(q: &Q) -> Result {
    let ids = q.ayahs()?;
    let rows: Vec<Value> = ids.iter().filter(|&&i| i + 1 < AYAHS && quran().ayahs[i + 1].surah == quran().ayahs[i].surah).map(|&i| json!({ "ref": quran().reference(i), "front": quran().ayahs[i].text, "back": quran().ayahs[i + 1].text })).collect();
    if rows.is_empty() {
        return q.err("range", "Choose an ayah that has another after it.", "Ardından ayet gelen bir yer seç.");
    }
    Ok(json!({ "content": rows.iter().map(|r| format!("{}\t{}\t{}", r["ref"].as_str().unwrap(), r["front"].as_str().unwrap(), r["back"].as_str().unwrap())).collect::<Vec<_>>().join("\n") }))
}

// ---- questions

fn pick(q: &Q, keep: impl Fn(usize) -> bool) -> Result<(crate::engine::Rng, usize)> {
    let ids: Vec<usize> = q.scope()?.into_iter().filter(|&i| keep(i)).collect();
    if ids.is_empty() {
        return q.err("range", "Choose a longer passage.", "Daha uzun bir bölüm seç.");
    }
    let mut rng = q.rng()?;
    let i = ids[rng.below(ids.len())];
    Ok((rng, i))
}
pub fn quiz_previous(q: &Q) -> Result {
    let k = quran();
    let (mut rng, i) = pick(q, |i| k.ayahs[i].number > 1)?;
    let s = k.surah_of(i);
    let v = json!({ "question": q.say("Which ayah comes before?", "Bundan önce hangi ayet gelir?"), "ref": k.reference(i), "text": k.ayahs[i].text });
    four(q, &mut rng, k.ayahs[i - 1].text.into(), |r| k.ayahs[if s.ayahs > 5 { s.first + r.below(s.ayahs) } else { r.below(AYAHS) }].text.into(), v)
}
pub fn quiz_tajweed(q: &Q) -> Result {
    let k = quran();
    // rules that are written on the page but not read are too easy to see
    let asked = |r: usize| !matches!(plan::RULES[r].0, "hamzat_wasl" | "lam_shamsiyyah" | "silent" | "madd_2");
    let (mut rng, i) = pick(q, |i| tajweed().1[i].iter().any(|m| asked(m.rule)))?;
    let marks: Vec<_> = tajweed().1[i].iter().filter(|m| asked(m.rule)).collect();
    let m = marks[rng.below(marks.len())];
    let a = &k.ayahs[i];
    let x = a.words.iter().position(|w| m.start < w.end).unwrap_or(0);
    let y = a.words.iter().position(|w| m.end <= w.end).unwrap_or(x);
    let v = json!({ "question": q.say("Which rule applies to these letters?", "Bu harflerde hangi kural var?"), "ref": k.reference(i), "text": format!("{}   ({})", text::cut(a.text, a.words[x].start, a.words[y].end), text::cut(a.text, m.start, m.end)) });
    four(q, &mut rng, plan::title(q, m.rule).into(), |r| {
        let x = r.below(18);
        plan::title(q, if asked(x) { x } else { 5 }).into()
    }, v)
}
pub fn quiz_page(q: &Q) -> Result {
    let k = quran();
    let (mut rng, i) = pick(q, |_| true)?;
    let p = k.part("page", i);
    let v = json!({ "question": q.say("On which page is this ayah?", "Bu ayet hangi sayfada?"), "text": k.ayahs[i].text });
    four(q, &mut rng, p.to_string(), |r| ((p + 600 + r.below(41) - 20) % 604 + 1).to_string(), v)
}
pub fn quiz_place(q: &Q) -> Result {
    let k = quran();
    let (mut rng, i) = pick(q, |_| true)?;
    let s = k.surah_of(i);
    let v = json!({ "question": q.say("Where was this surah revealed?", "Bu sure nerede indi?"), "text": format!("{} ({})", q.surah_name(s.number), s.arabic) });
    let mut n = 0;
    let mut a = four(q, &mut rng, read::place(q, s.meccan), |_| {
        n += 1;
        read::place(q, n % 2 == 0)
    }, v)?;
    a["ref"] = json!(s.number.to_string());
    Ok(a)
}
pub fn quiz_count(q: &Q) -> Result {
    let k = quran();
    let (mut rng, i) = pick(q, |_| true)?;
    let s = k.surah_of(i);
    let v = json!({ "question": q.say("How many ayahs does this surah have?", "Bu surenin kaç ayeti var?"), "text": q.surah_name(s.number) });
    four(q, &mut rng, s.ayahs.to_string(), |r| k.surahs[(s.number + 107 + r.below(14)) % 114].ayahs.to_string(), v)
}
pub fn quiz_first(q: &Q) -> Result {
    let k = quran();
    let (mut rng, i) = pick(q, |_| true)?;
    let s = k.surah_of(i);
    let v = json!({ "question": q.say("How does this surah begin?", "Bu sure nasıl başlar?"), "text": q.surah_name(s.number) });
    four(q, &mut rng, k.ayahs[s.first].text.into(), |r| k.ayahs[k.surahs[r.below(114)].first].text.into(), v)
}
pub fn quiz_name(q: &Q) -> Result {
    let k = quran();
    let (mut rng, i) = pick(q, |_| true)?;
    let s = k.surah_of(i);
    let mean = |n: usize| if q.tr { k.surahs[n].anlam.to_string() } else { k.surahs[n].meaning.clone() };
    let v = json!({ "question": q.say("What does the name of this surah mean?", "Bu surenin adı ne demek?"), "text": format!("{} ({})", q.surah_name(s.number), s.arabic) });
    four(q, &mut rng, mean(s.number - 1), |r| mean(r.below(114)), v)
}
pub fn quiz_order(q: &Q) -> Result {
    let k = quran();
    let (mut rng, i) = pick(q, |_| true)?;
    let mut four_ids = vec![k.ayahs[i].surah];
    while four_ids.len() < 4 {
        let n = rng.below(114) + 1;
        if !four_ids.contains(&n) {
            four_ids.push(n);
        }
    }
    let first = *four_ids.iter().min_by_key(|&&n| k.surahs[n - 1].order).unwrap();
    let mut rest = four_ids.into_iter().filter(|n| *n != first).cycle();
    let v = json!({ "question": q.say("Which of these surahs was revealed first?", "Bu surelerden hangisi önce indi?"), "text": "" });
    four(q, &mut rng, q.surah_name(first).into(), |_| q.surah_name(rest.next().unwrap()).into(), v)
}

// ---- sound

fn run(q: &Q, tries: Vec<Vec<String>>) {
    q.host.borrow_mut().run.extend(tries);
}
fn words(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}
/// The ways to open an address, for every system.
pub fn openers(os: &str, url: &str) -> Vec<Vec<String>> {
    match os {
        "macos" => vec![words(&["open", url])],
        "windows" => vec![words(&["cmd", "/c", "start", "", url])],
        _ => vec![words(&["xdg-open", url]), words(&["gio", "open", url])],
    }
}
fn play(q: &Q, urls: Vec<String>) -> Result {
    let mut tries = vec![];
    if let Some(p) = q.host.borrow().config("player") {
        tries.push(p.split(' ').map(String::from).chain(urls.clone()).collect());
    }
    tries.push(words(&["mpv", "--no-video", "--really-quiet"]).into_iter().chain(urls.clone()).collect::<Vec<_>>());
    tries.push(words(&["cvlc", "--play-and-exit", "--quiet"]).into_iter().chain(urls.clone()).collect());
    tries.push(words(&["vlc", "--play-and-exit"]).into_iter().chain(urls.clone()).collect());
    tries.push(words(&["mplayer", "-really-quiet"]).into_iter().chain(urls.clone()).collect());
    if let [one] = &urls[..] {
        tries.push(words(&["ffplay", "-nodisp", "-autoexit", "-loglevel", "error", one]));
        tries.extend(openers(&q.host.borrow().os, one));
    } else {
        // no player installed: what the system brings along, one file after the other
        match q.host.borrow().os.as_str() {
            "windows" => {
                let list = urls.iter().map(|u| format!("'{}'", u.replace('\'', "''"))).collect::<Vec<_>>().join(",");
                let script = format!("$ProgressPreference='SilentlyContinue'; Add-Type -AssemblyName PresentationCore; $f=Join-Path $env:TEMP 'qurany-play.mp3'; foreach($u in @({list})) {{ Invoke-WebRequest -UseBasicParsing $u -OutFile $f; $p=New-Object System.Windows.Media.MediaPlayer; $p.Open([uri]$f); $n=0; while(-not $p.NaturalDuration.HasTimeSpan -and $n -lt 50) {{ Start-Sleep -Milliseconds 100; $n++ }}; if($p.NaturalDuration.HasTimeSpan) {{ $p.Play(); Start-Sleep -Milliseconds ($p.NaturalDuration.TimeSpan.TotalMilliseconds + 200) }}; $p.Close() }}; Remove-Item $f");
                tries.push(words(&["powershell", "-NoProfile", "-STA", "-Command", &script]));
            }
            "macos" => tries.push(words(&["sh", "-c", "d=$(mktemp -d); for u; do curl -fsSL -o \"$d/a.mp3\" \"$u\" && afplay \"$d/a.mp3\"; done; rm -r \"$d\"", "qn"]).into_iter().chain(urls.clone()).collect()),
            _ => {}
        }
    }
    run(q, tries);
    done(q, &format!("Playing {} ayahs. If nothing is heard, install mpv.", urls.len()), &format!("{} ayet çalınıyor. Ses gelmezse mpv kur.", urls.len()))
}
pub(super) fn done(q: &Q, en: &str, tr: &str) -> Result {
    Ok(json!({ "note": q.say(en, tr) }))
}
pub fn audio_play(q: &Q) -> Result {
    let times = q.within("times", Some(1), 1, 100)?;
    let u: Vec<String> = urls(q)?.into_iter().map(|x| x.1).collect();
    play(q, (0..times).flat_map(|_| u.clone()).collect())
}
/// Each ayah several times, for memorising.
pub fn audio_repeat(q: &Q) -> Result {
    let times = q.within("times", Some(3), 1, 100)?;
    play(q, urls(q)?.into_iter().flat_map(|x| vec![x.1; times]).collect())
}
pub fn audio_open(q: &Q) -> Result {
    let u = urls(q)?.swap_remove(0).1;
    let os = q.host.borrow().os.clone();
    run(q, openers(&os, &u));
    Ok(json!({ "url": u }))
}
pub fn audio_download(q: &Q) -> Result {
    let list = urls(q)?;
    if list.len() > 300 {
        return q.err("range", "At most 300 files at a time.", "Bir seferde en çok 300 dosya.");
    }
    let dir = q.get("dir").unwrap_or_else(|| "qurany-audio".into());
    let dir = dir.trim_end_matches(['/', '\\']);
    let mut a = words(&["curl", "-fL", "--retry", "2", "--create-dirs", "--progress-bar"]);
    let rows: Vec<Value> = list.iter().map(|(i, u)| {
        let f = format!("{dir}/{}", u.rsplit('/').next().unwrap());
        a.extend(["-o".to_string(), f.clone(), u.clone()]);
        json!({ "ref": quran().reference(*i), "file": f })
    }).collect();
    run(q, vec![a]);
    Ok(json!({ "count": rows.len(), "rows": rows, "note": q.say("The recordings belong to their reciters; keep them for your own listening.", "Kayıtların hakkı okuyucularınındır; kendi dinlemen için sakla.") }))
}
pub fn ref_open(q: &Q) -> Result {
    let a = &quran().ayahs[q.first()?];
    let u = match q.get("site").as_deref() {
        None | Some("quran.com") => format!("https://quran.com/{}/{}", a.surah, a.number),
        Some("tanzil") => format!("https://tanzil.net/#{}:{}", a.surah, a.number),
        Some("quranenc") => format!("https://quranenc.com/{}/browse/{}/{}/{}", if q.tr { "tr" } else { "en" }, if q.tr { "turkish_shahin" } else { "english_rwwad" }, a.surah, a.number),
        Some(x) => return q.err("site", format!("No site \"{x}\": quran.com, tanzil or quranenc."), format!("\"{x}\" diye bir site yok: quran.com, tanzil ya da quranenc.")),
    };
    let os = q.host.borrow().os.clone();
    run(q, openers(&os, &u));
    Ok(json!({ "url": u }))
}

// ---- translations to fetch and to bring

pub fn catalog() -> Vec<Value> {
    serde_json::from_str(include_str!("../../data/catalog.json")).unwrap()
}
/// A published file. `None` the first time: the host fetches it and asks the same again.
pub(super) fn bring(q: &Q, url: &str, sha256: &str) -> Result<Option<String>> {
    bring_checked(q, url, |got| {
        if crate::sha256::hex(got.as_bytes()) != sha256 {
            return q.err("changed", "The file did not arrive as expected; nothing was kept.", "Dosya beklendiği gibi gelmedi, hiçbir şey kaydedilmedi.");
        }
        Ok(got.to_string())
    })
}
/// The same, where the check also gives the file its new shape.
pub(super) fn bring_checked<T>(q: &Q, url: &str, check: impl Fn(&str) -> Result<T>) -> Result<Option<T>> {
    q.state()?;
    let got = q.host.borrow_mut().fetched.take();
    match got {
        Some(got) => check(&got).map(Some),
        None => {
            q.host.borrow_mut().fetch = Some(url.to_string());
            Ok(None)
        }
    }
}
/// Is this pack among those the reader fetched, or handed over by the program around the engine?
pub(super) fn has(q: &Q, name: &str) -> Result<bool> {
    Ok(packs::is_open(name) || q.state()?["packs"].as_array().into_iter().flatten().any(|p| p["id"] == json!(name)))
}
/// Keeps a pack beside the translations, and notes in the records that it is there.
pub(super) fn keep(q: &Q, whole: &Value, info: Value) -> Result<()> {
    packs::open(whole).unwrap_or(Err("no kind".into())).or_else(|e| q.err("pack", &e, &e))?;
    let mut s = q.state()?;
    if !s["packs"].is_array() {
        s["packs"] = json!([]);
    }
    let v = s["packs"].as_array_mut().unwrap();
    v.retain(|p| p["id"] != info["id"]);
    let path = format!("~qurany/meals/{}.json", info["id"].as_str().unwrap_or(""));
    v.push(info);
    q.host.borrow_mut().write.push((path, whole.to_string()));
    q.keep(s);
    Ok(())
}
pub(super) fn forget(q: &Q, name: &str, again: &str) -> Result {
    let mut s = q.state()?;
    let v = s["packs"].as_array().cloned().unwrap_or_default();
    let left: Vec<Value> = v.iter().filter(|p| p["id"] != json!(name)).cloned().collect();
    if left.len() == v.len() {
        return q.err("pack", "It is not here, so there is nothing to remove.", "Zaten burada yok, kaldırılacak bir şey de yok.");
    }
    s["packs"] = json!(left);
    packs::close(name);
    q.host.borrow_mut().write.push((format!("~qurany/meals/{name}.json"), String::new()));
    q.keep(s);
    done(q, &format!("Removed. To have it again: qn {again}"), &format!("Kaldırıldı. Yeniden almak için: qn {again}"))
}

pub fn meal_available(q: &Q) -> Result {
    let lang = q.get("language").map(|l| l.to_lowercase());
    let have = data::meals();
    let rows: Vec<Value> = catalog().iter().filter(|m| lang.as_ref().is_none_or(|l| m["lang"] == json!(l))).map(|m| json!({ "id": m["id"], "lang": m["lang"], "name": m["name"], "version": m["version"], "oir": m["oir"], "kb": m["kb"], "added": have.iter().any(|h| m["id"] == json!(h.id)) })).collect();
    Ok(json!({ "count": rows.len(), "meals": rows, "note": q.say("Fetch one: qn meal get <id>. Those already inside: qn meal list", "İndirmek için: qn meal get <id>. İçinde olanlar: qn meal list") }))
}
fn keep_meal(q: &Q, info: Value, text: Vec<String>, notes: Value) -> Result {
    let mut s = q.state()?;
    let id = info["id"].as_str().unwrap_or("").to_string();
    if packs::is_reserved(&id) {
        return q.err("meal", format!("The name \"{id}\" is taken. Choose another."), format!("\"{id}\" adı kullanılıyor. Başka bir ad seç."));
    }
    let mut whole = info.clone();
    whole["text"] = json!(text);
    whole["notes"] = notes;
    data::add_meal(&whole).or_else(|e| q.err("meal", &e, &e))?;
    if !s["meals"].is_array() {
        s["meals"] = json!([]);
    }
    let v = s["meals"].as_array_mut().unwrap();
    v.retain(|m| m["id"] != info["id"]);
    v.push(info);
    q.host.borrow_mut().write.push((format!("~qurany/meals/{id}.json"), whole.to_string()));
    q.keep(s);
    done(q, &format!("{id} is ready: qn 1 --meal {id}"), &format!("{id} hazır: qn 1 --meal {id}"))
}
pub fn meal_get(q: &Q) -> Result {
    q.state()?;
    let id = q.need("id")?.to_lowercase();
    let all = catalog();
    let Some(m) = all.iter().find(|m| m["id"] == json!(id)) else {
        if data::meals().iter().any(|m| m.id == id) {
            return done(q, &format!("{id} is already here."), &format!("{id} zaten burada."));
        }
        return q.err("meal", format!("No translation \"{id}\". All: qn meal available"), format!("\"{id}\" diye bir meal yok. Hepsi: qn meal available"));
    };
    let file = m["file"].as_str().unwrap();
    let url = format!("{}{file}", packs::SHELF);
    let Some(got) = bring(q, &url, m["sha256"].as_str().unwrap())? else { return done(q, "Fetching …", "İndiriliyor …") };
    let v: Value = serde_json::from_str(&got).unwrap_or_default();
    let (mut text, mut notes) = (vec![], json!({}));
    for s in 1..=114 {
        let mut verses: Vec<&Value> = v[s.to_string()].as_array().into_iter().flatten().collect();
        verses.sort_by_key(|x| x["verse"].as_u64());
        for x in verses {
            if let Some(n) = x["footnotes"].as_str().filter(|n| !n.is_empty()) {
                notes[text.len().to_string()] = json!(n);
            }
            text.push(x["text"].as_str().unwrap_or("").to_string());
        }
    }
    let mut info = m.clone();
    info.as_object_mut().unwrap().retain(|k, _| !matches!(k.as_str(), "file" | "sha256" | "kb" | "upstream"));
    keep_meal(q, info, text, notes)
}
/// A translation of one's own: 6236 lines in mushaf order, or lines of `surah|ayah|text`.
pub fn meal_add(q: &Q) -> Result {
    let id = q.need("id")?.to_lowercase();
    let t = q.need("text")?;
    let lines: Vec<&str> = t.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')).collect();
    let numbered = lines.first().is_some_and(|l| l.splitn(3, '|').count() == 3 && l.splitn(3, '|').take(2).all(|x| x.parse::<usize>().is_ok()));
    let mut text = vec![String::new(); AYAHS];
    if numbered {
        for l in &lines {
            let p: Vec<&str> = l.splitn(3, '|').collect();
            if let [s, a, body] = p[..] {
                text[q.parse(&format!("{s}:{a}"))?[0].0] = body.to_string();
            }
        }
    } else if lines.len() == AYAHS {
        text = lines.iter().map(|l| l.to_string()).collect();
    }
    let empty = text.iter().filter(|t| t.is_empty()).count();
    if empty > 0 {
        return q.err("meal", format!("{empty} ayahs have no text. Give {AYAHS} lines in mushaf order, or lines like 2|255|text."), format!("{empty} ayetin metni yok. Mushaf sırasıyla {AYAHS} satır ya da 2|255|metin gibi satırlar ver."));
    }
    keep_meal(q, json!({ "id": id, "lang": q.get("language").unwrap_or_else(|| if q.tr { "tr" } else { "en" }.into()), "name": q.get("label").unwrap_or_else(|| id.clone()), "source": q.say("added by you", "senin eklediğin") }), text, json!({}))
}
pub fn meal_own(q: &Q) -> Result {
    let (s, all) = (q.state()?, catalog());
    let rows: Vec<Value> = s["meals"].as_array().into_iter().flatten().map(|m| {
        let newer = all.iter().find(|c| c["id"] == m["id"] && c["source"] == m["source"] && c["version"] != m["version"]).map_or("", |c| c["version"].as_str().unwrap_or(""));
        json!({ "id": m["id"], "lang": m["lang"], "name": m["name"], "source": m["source"], "version": m["version"].as_str().unwrap_or(""), "newer": newer })
    }).collect();
    if rows.is_empty() {
        return done(q, "None yet. Fetch one: qn meal available", "Henüz yok. İndirmek için: qn meal available");
    }
    let mut v = json!({ "count": rows.len(), "meals": rows });
    if let Some(id) = rows.iter().find(|r| r["newer"] != "").and_then(|r| r["id"].as_str()) {
        v["note"] = json!(q.say(&format!("There is a newer version; fetch it again: qn meal get {id}"), &format!("Daha yeni sürüm var, yeniden indir: qn meal get {id}")));
    }
    Ok(v)
}
pub fn meal_remove(q: &Q) -> Result {
    let id = q.need("id")?.to_lowercase();
    let mut s = q.state()?;
    let v = s["meals"].as_array().cloned().unwrap_or_default();
    let left: Vec<Value> = v.iter().filter(|m| m["id"] != json!(id)).cloned().collect();
    if left.len() == v.len() {
        return q.err("meal", format!("\"{id}\" was not added by you. Yours: qn meal own"), format!("\"{id}\" senin eklediklerinden değil. Seninkiler: qn meal own"));
    }
    s["meals"] = json!(left);
    data::forget(&id);
    q.host.borrow_mut().write.push((format!("~qurany/meals/{id}.json"), String::new()));
    q.keep(s);
    done(q, &format!("Removed: {id}"), &format!("Silindi: {id}"))
}

// ---- export

type Meals = Vec<(data::MealInfo, std::sync::Arc<data::Meal>)>;
/// One block of text for every ayah, a heading where a surah begins, and the sources at the end.
fn write(q: &Q, heading: impl Fn(usize, &str) -> String, each: impl Fn(usize, &data::Ayah, &Meals) -> String) -> Result<String> {
    let meals = q.meals()?;
    let (mut out, mut surah) = (String::new(), 0);
    for i in q.ayahs()? {
        let a = &quran().ayahs[i];
        if a.surah != surah {
            surah = a.surah;
            out += &heading(surah, q.surah_name(surah));
        }
        out += &each(i, a, &meals);
    }
    Ok(out)
}
fn no_heading(_: usize, _: &str) -> String {
    String::new()
}
pub fn export_jsonl(q: &Q) -> Result {
    let v = q.list(q.ayahs()?)?;
    Ok(json!({ "content": v["ayahs"].as_array().unwrap().iter().map(Value::to_string).collect::<Vec<_>>().join("\n") }))
}
pub fn export_yaml(q: &Q) -> Result {
    let v = json!({ "sources": sources(q)?, "ayahs": q.list(q.ayahs()?)?["ayahs"] });
    Ok(json!({ "content": crate::out::yaml(&v, 0).trim() }))
}
fn xml(s: &str) -> String {
    s.trim().replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}
pub fn export_xml(q: &Q) -> Result {
    let body = write(q, no_heading, |i, a, m| {
        let t: String = m.iter().map(|(m, t)| format!("    <meal id=\"{}\" lang=\"{}\">{}</meal>\n", m.id, m.lang, xml(&t.text[i]))).collect();
        format!("  <ayah surah=\"{}\" number=\"{}\">\n    <text>{}</text>\n{t}  </ayah>\n", a.surah, a.number, a.text)
    })?;
    Ok(json!({ "content": format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<quran sources=\"{}\">\n{body}</quran>", xml(&sources(q)?)) }))
}
pub fn export_sql(q: &Q) -> Result {
    let esc = |s: &str| s.trim().replace('\'', "''");
    let body = write(q, no_heading, |i, a, m| {
        let t: String = m.iter().map(|(m, t)| format!("INSERT INTO meal VALUES ({},{},'{}','{}');\n", a.surah, a.number, m.id, esc(&t.text[i]))).collect();
        format!("INSERT INTO ayah VALUES ({},{},'{}');\n{t}", a.surah, a.number, esc(a.text))
    })?;
    Ok(json!({ "content": format!("-- {}\nCREATE TABLE IF NOT EXISTS ayah (surah INTEGER, number INTEGER, text TEXT, PRIMARY KEY (surah, number));\nCREATE TABLE IF NOT EXISTS meal (surah INTEGER, number INTEGER, id TEXT, text TEXT, PRIMARY KEY (surah, number, id));\nBEGIN;\n{body}COMMIT;", sources(q)?) }))
}
fn tex(s: &str) -> String {
    s.trim().chars().map(|c| match c {
        '\\' => "\\textbackslash{}".into(),
        '&' | '%' | '$' | '#' | '_' | '{' | '}' => format!("\\{c}"),
        '~' => "\\textasciitilde{}".into(),
        '^' => "\\textasciicircum{}".into(),
        c => c.to_string(),
    }).collect()
}
pub fn export_latex(q: &Q) -> Result {
    let body = write(q, |n, s| format!("\\section*{{{n}. {}}}\n\n", tex(s)), |i, a, m| {
        let t: String = m.iter().map(|(_, t)| format!("\\noindent\\textbf{{{}}} {}\n\n", quran().reference(i), tex(&t.text[i]))).collect();
        format!("\\begin{{Arabic}}\\large {}\\end{{Arabic}}\n\n{t}", a.text)
    })?;
    Ok(json!({ "content": format!("% xelatex\n\\documentclass{{article}}\n\\usepackage{{polyglossia}}\n\\setdefaultlanguage{{{}}}\n\\setotherlanguage{{arabic}}\n\\newfontfamily\\arabicfont[Script=Arabic]{{Amiri Quran}}\n\\begin{{document}}\n\n{body}\\footnotesize {}\n\\end{{document}}", if q.tr { "turkish" } else { "english" }, tex(&sources(q)?)) }))
}
pub fn export_typst(q: &Q) -> Result {
    let esc = |s: &str| s.trim().chars().map(|c| if matches!(c, '\\' | '*' | '_' | '#' | '$' | '`' | '<' | '>' | '@' | '[' | ']' | '~') { format!("\\{c}") } else { c.to_string() }).collect::<String>();
    let body = write(q, |n, s| format!("= {n}. {s}\n\n"), |i, a, m| {
        let t: String = m.iter().map(|(_, t)| format!("*{}* {}\n\n", quran().reference(i), esc(&t.text[i]))).collect();
        format!("#ar[{}]\n\n{t}", a.text)
    })?;
    Ok(json!({ "content": format!("#let ar(t) = align(right, text(font: \"Amiri Quran\", size: 18pt, lang: \"ar\", dir: rtl, t))\n\n{body}#text(size: 8pt)[{}]", esc(&sources(q)?)) }))
}
pub fn export_org(q: &Q) -> Result {
    let body = write(q, |n, s| format!("* {n}. {s}\n"), |i, a, m| {
        let t: String = m.iter().map(|(_, t)| format!("#+begin_quote\n{}\n#+end_quote\n", t.text[i].trim())).collect();
        format!("** {}\n{}\n{t}", quran().reference(i), a.text)
    })?;
    Ok(json!({ "content": format!("{body}\n{}", sources(q)?) }))
}
pub fn export_rst(q: &Q) -> Result {
    let body = write(q, |n, s| {
        let t = format!("{n}. {s}");
        format!("{t}\n{}\n\n", "=".repeat(t.chars().count()))
    }, |i, a, m| {
        let t: String = m.iter().map(|(_, t)| format!("    {}\n\n", t.text[i].trim().replace('\n', "\n    "))).collect();
        format!("**{}** {}\n\n{t}", quran().reference(i), a.text)
    })?;
    Ok(json!({ "content": format!("{body}{}", sources(q)?) }))
}
/// Notes to import into Anki: reference, Arabic, translations.
pub fn export_anki(q: &Q) -> Result {
    let body = write(q, no_heading, |i, a, m| {
        let t: Vec<String> = m.iter().map(|(_, t)| xml(&t.text[i]).replace('\n', "<br>").replace('\t', " ")).collect();
        format!("{} {}\t{}\t{}\n", q.surah_name(a.surah), quran().reference(i), a.text, t.join("<br><br>"))
    })?;
    Ok(json!({ "content": format!("#separator:tab\n#html:true\n#columns:Ref\tArabic\tMeaning\n#tags:qurany\n{}", body.trim_end()) }))
}
/// Colours of the tajweed page, one for each family of rules.
fn colour(rule: usize) -> &'static str {
    match plan::RULES[rule].0 {
        "madd_2" => "#b07c1e",
        "madd_246" => "#c96a12",
        "madd_munfasil" => "#c4501b",
        "madd_muttasil" => "#b8322a",
        "madd_6" => "#8f1230",
        "ghunnah" | "ikhfa" | "ikhfa_shafawi" => "#1d7f4e",
        "iqlab" => "#137f8c",
        "idghaam_ghunnah" | "idghaam_shafawi" => "#5a7d12",
        "qalqalah" => "#1f5fbf",
        _ => "#8a8f98",
    }
}
pub fn export_tajweed(q: &Q) -> Result {
    let mut used: Vec<usize> = vec![];
    for i in q.ayahs()? {
        tajweed().1[i].iter().for_each(|m| if !used.contains(&m.rule) { used.push(m.rule) });
    }
    used.sort_unstable();
    let body = write(q, |n, s| format!("<h2>{n}. {}</h2>\n", xml(s)), |i, a, m| {
        let (mut s, mut at) = (String::new(), 0);
        for m in tajweed().1[i].iter().filter(|m| m.end > m.start) {
            if m.start >= at {
                s += &format!("{}<span class=\"r{}\">{}</span>", text::cut(a.text, at, m.start), m.rule, text::cut(a.text, m.start, m.end));
                at = m.end;
            }
        }
        s += &a.text.chars().skip(at).collect::<String>();
        let t: String = m.iter().map(|(m, t)| format!("<p lang=\"{}\" dir=\"auto\">{} {}</p>\n", m.lang, quran().reference(i), xml(&t.text[i]))).collect();
        format!("<p class=\"ar\" lang=\"ar\" dir=\"rtl\">{s} <small>﴿{}﴾</small></p>\n{t}", text::arabic_digits(a.number))
    })?;
    let css: String = used.iter().map(|&r| format!(".r{r}{{color:{}}}", colour(r))).collect();
    let legend: String = used.iter().map(|&r| format!("<li class=\"r{r}\">{}</li>", xml(plan::title(q, r)))).collect();
    Ok(json!({ "content": format!("<!doctype html>\n<meta charset=\"utf-8\">\n<meta name=\"viewport\" content=\"width=device-width\">\n<style>\nbody{{max-width:44rem;margin:3rem auto;padding:0 1rem;font:1.05rem/1.7 Georgia,serif;color:#1c2430;background:#fff}}\nh2{{font-weight:400}}\n.ar{{font:2rem/2.5 \"Amiri Quran\",\"Scheherazade New\",serif}}\nul{{display:flex;flex-wrap:wrap;gap:.3rem 1.4rem;padding:0;list-style:none}}\nfooter{{margin-top:3rem;font-size:.85rem;color:#5c6470}}\n{css}\n</style>\n<ul>{legend}</ul>\n{body}<footer>{}; tajweed: cpfair/quran-tajweed (CC BY 4.0)</footer>", xml(&sources(q)?)) }))
}
