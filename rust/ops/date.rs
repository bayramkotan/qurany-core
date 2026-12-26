//! The Hijri calendar, by calculation. A country that watches the moon may be a day off.
use super::plan::{parse_date, write_date};
use crate::engine::{Result, Q};
use crate::text;
use serde_json::{json, Value};

const MONTHS: [(&str, &str); 12] = [("Muharram", "Muharrem"), ("Safar", "Safer"), ("Rabi al-Awwal", "Rebîülevvel"), ("Rabi al-Thani", "Rebîülâhir"), ("Jumada al-Ula", "Cemâziyelevvel"), ("Jumada al-Akhira", "Cemâziyelâhir"),
    ("Rajab", "Receb"), ("Shaban", "Şâban"), ("Ramadan", "Ramazan"), ("Shawwal", "Şevval"), ("Dhu al-Qadah", "Zilkade"), ("Dhu al-Hijjah", "Zilhicce")];
const DAYS: [(&str, &str); 7] = [("Thursday", "Perşembe"), ("Friday", "Cuma"), ("Saturday", "Cumartesi"), ("Sunday", "Pazar"), ("Monday", "Pazartesi"), ("Tuesday", "Salı"), ("Wednesday", "Çarşamba")];

/// Year, month, day of a day counted since 1970.
pub fn hijri(day: i64) -> (i64, i64, i64) {
    let l = day + 2_440_588 - 1_948_440 + 10632;
    let n = (l - 1).div_euclid(10631);
    let l = l - 10631 * n + 354;
    let j = ((10985 - l) / 5316) * ((50 * l) / 17719) + (l / 5670) * ((43 * l) / 15238);
    let l = l - ((30 - j) / 15) * ((17719 * j) / 50) - (j / 16) * ((15238 * j) / 43) + 29;
    let m = (24 * l) / 709;
    (30 * n + j - 30, m, l - (709 * m) / 24)
}
pub fn from_hijri(y: i64, m: i64, d: i64) -> i64 {
    (11 * y + 3).div_euclid(30) + 354 * y + 30 * m - (m - 1) / 2 + d + 1_948_440 - 385 - 2_440_588
}
fn length(y: i64, m: i64) -> i64 {
    let next = if m == 12 { from_hijri(y + 1, 1, 1) } else { from_hijri(y, m + 1, 1) };
    next - from_hijri(y, m, 1)
}
fn month(q: &Q, m: i64) -> &'static str {
    let m = &MONTHS[m as usize - 1];
    if q.tr { m.1 } else { m.0 }
}
fn weekday(q: &Q, day: i64) -> &'static str {
    let d = &DAYS[day.rem_euclid(7) as usize];
    if q.tr { d.1 } else { d.0 }
}
pub fn written(q: &Q, day: i64) -> String {
    let (y, m, d) = hijri(day);
    format!("{d} {} {y}", month(q, m))
}
fn note(q: &Q) -> Value {
    json!(q.say("Calculated. Where the new moon is watched for, the date may differ by a day.", "Hesapla bulunur. Hilale bakılan yerlerde bir gün oynayabilir."))
}
fn day(q: &Q) -> Result<i64> {
    match q.get("date") {
        Some(s) => parse_date(q, &s),
        None => Ok(q.today()),
    }
}
pub fn today(q: &Q) -> Result {
    let d = day(q)?;
    Ok(json!({ "date": write_date(d), "weekday": weekday(q, d), "hijri": written(q, d), "note": note(q) }))
}
pub fn to_gregorian(q: &Q) -> Result {
    let s = q.need("hijri")?;
    // 1448-09-01, or 1 Ramadan 1448
    let p: Vec<String> = text::fold(&s).split(' ').map(String::from).collect();
    let numbers: Vec<i64> = p.iter().filter_map(|x| x.parse().ok()).collect();
    let named = MONTHS.iter().position(|m| [m.0, m.1].iter().any(|n| text::fold(&s).contains(&text::fold(n))));
    let (y, m, d) = match (numbers[..].to_vec().as_slice(), named) {
        ([y, m, d], None) if *y > 31 => (*y, *m, *d),
        ([d, y], Some(m)) if *y > 31 => (*y, m as i64 + 1, *d),
        _ => return q.err("date", format!("\"{s}\" is not a Hijri date. Write 1448-09-01."), format!("\"{s}\" hicrî bir tarih değil. 1448-09-01 gibi yaz.")),
    };
    if !(1..=9999).contains(&y) || !(1..=12).contains(&m) || d < 1 || d > length(y, m) {
        return q.err("date", format!("There is no such day: {s}"), format!("Böyle bir gün yok: {s}"));
    }
    let g = from_hijri(y, m, d);
    Ok(json!({ "hijri": written(q, g), "date": write_date(g), "weekday": weekday(q, g), "note": note(q) }))
}
fn year(q: &Q) -> Result<i64> {
    Ok(q.within("year", Some(hijri(q.today()).0 as usize), 1, 9999)? as i64)
}
/// First day and length of Ramadan: in the asked Hijri year, or the next one to come.
pub fn next_ramadan(q: &Q) -> Result<(i64, i64, i64)> {
    let mut y = year(q)?;
    if q.get("year").is_none() && from_hijri(y, 10, 1) <= q.today() {
        y += 1;
    }
    Ok((y, from_hijri(y, 9, 1), length(y, 9)))
}
pub fn ramadan(q: &Q) -> Result {
    let (y, a, n) = next_ramadan(q)?;
    let left = a - q.today();
    let mut v = json!({ "hijri_year": y, "first_day": write_date(a), "last_day": write_date(a + n - 1), "days": n, "feast": write_date(a + n) });
    if left > 0 {
        v["days_until"] = json!(left);
    }
    v["note"] = note(q);
    Ok(v)
}
pub fn month_days(q: &Q) -> Result {
    let d = day(q)?;
    let (y, m, _) = hijri(d);
    let a = from_hijri(y, m, 1);
    let rows: Vec<Value> = (0..length(y, m)).map(|i| json!({ "hijri": i + 1, "date": write_date(a + i), "weekday": weekday(q, a + i) })).collect();
    Ok(json!({ "month": format!("{} {y}", month(q, m)), "days": rows.len(), "rows": rows, "note": note(q) }))
}
pub fn months(q: &Q) -> Result {
    let y = year(q)?;
    let rows: Vec<Value> = (1..=12).map(|m| json!({ "month": m, "name": month(q, m), "first_day": write_date(from_hijri(y, m, 1)), "days": length(y, m) })).collect();
    Ok(json!({ "hijri_year": y, "rows": rows, "note": note(q) }))
}
pub fn special(q: &Q) -> Result {
    let y = year(q)?;
    let days = [(1, 1, "New Year", "Hicrî yılbaşı"), (1, 10, "Ashura", "Aşure günü"), (3, 12, "Birth of the Prophet", "Mevlid"), (7, 27, "Miraj", "Miraç"), (8, 15, "Mid-Shaban", "Berat"), (9, 1, "First day of Ramadan", "Ramazan başı"), (9, 27, "Night of Qadr", "Kadir Gecesi"),
        (10, 1, "Feast of Ramadan", "Ramazan Bayramı"), (12, 9, "Arafa", "Arefe"), (12, 10, "Feast of Sacrifice", "Kurban Bayramı")];
    let rows: Vec<Value> = days.iter().map(|&(m, d, en, tr)| {
        let g = from_hijri(y, m, d);
        json!({ "day": if q.tr { tr } else { en }, "hijri": format!("{d} {}", month(q, m)), "date": write_date(g), "weekday": weekday(q, g) })
    }).collect();
    Ok(json!({ "hijri_year": y, "rows": rows, "note": q.say("By calculation, a day may differ. Holy nights begin with the evening before.", "Hesapla bulunur, bir gün oynayabilir. Kandil geceleri bir önceki akşam başlar.") }))
}
pub fn friday(q: &Q) -> Result {
    let d = day(q)?;
    // day 1 since 1970 was a Friday
    let f = d + (1 - d).rem_euclid(7);
    Ok(json!({ "date": write_date(f), "hijri": written(q, f), "days_until": f - d, "surah": q.surah_name(18) }))
}
pub fn between(q: &Q) -> Result {
    let s = q.need("dates")?;
    let v: Vec<i64> = s.split([',', ' ']).filter(|x| !x.is_empty()).map(|x| parse_date(q, x)).collect::<Result<_>>()?;
    match v[..] {
        [a, b] => Ok(json!({ "from": write_date(a), "to": write_date(b), "days": (b - a).abs(), "weeks": (b - a).abs() / 7 })),
        _ => q.err("date", "Give two dates: 2027-02-08, 2027-03-09", "İki tarih ver: 2027-02-08, 2027-03-09"),
    }
}
