//! Folding: how two spellings of the same word become equal.
use unicode_normalization::char::{decompose_canonical, is_combining_mark};

/// A folded word and where it stands in the original text, counted in characters.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub word: String,
    pub start: usize,
    pub end: usize,
}

pub fn is_harakat(c: char) -> bool {
    matches!(c, '\u{610}'..='\u{61a}' | '\u{64b}'..='\u{65f}' | '\u{670}' | '\u{6d6}'..='\u{6dc}' | '\u{6df}'..='\u{6e4}' | '\u{6e7}' | '\u{6e8}' | '\u{6ea}'..='\u{6ed}' | '\u{8d3}'..='\u{8ff}')
}

pub fn is_arabic(s: &str) -> bool {
    s.chars().any(|c| matches!(c, '\u{620}'..='\u{64a}' | '\u{671}'..='\u{6d3}' | '\u{fb50}'..='\u{fdff}' | '\u{fe70}'..='\u{fefc}'))
}

fn push(c: char, out: &mut String) {
    decompose_canonical(c, |c| match c {
        c if is_combining_mark(c) || is_harakat(c) => {}
        'ı' => out.push('i'),
        'ø' => out.push('o'),
        'ł' => out.push('l'),
        'đ' => out.push('d'),
        'ə' => out.push('e'),
        'ß' => out.push_str("ss"),
        'æ' => out.push_str("ae"),
        'œ' => out.push_str("oe"),
        'ٱ' => out.push('ا'),
        'ى' | 'ی' | 'ې' => out.push('ي'),
        'ک' => out.push('ك'),
        'ة' | 'ہ' | 'ھ' | 'ە' => out.push('ه'),
        c => out.push(c),
    });
}

/// Letters that vanish instead of ending a word: Kur'an, Allāhʼs, ـ
fn is_silent(c: char) -> bool {
    matches!(c, '\'' | '’' | '‘' | 'ʼ' | 'ʾ' | 'ʿ' | 'ʻ' | '`' | '´' | '\u{640}' | '\u{200c}' | '\u{200d}' | '\u{ad}' | '\u{6e5}' | '\u{6e6}')
        || is_combining_mark(c)
        || is_harakat(c)
}

pub fn tokens(s: &str) -> Vec<Token> {
    let mut out: Vec<Token> = vec![];
    let (mut word, mut start, mut end) = (String::new(), 0, 0);
    for (i, c) in s.chars().enumerate() {
        if c.is_alphanumeric() && !is_silent(c) {
            if word.is_empty() {
                start = i;
            }
            end = i + 1;
            c.to_lowercase().for_each(|c| push(c, &mut word));
        } else if is_silent(c) {
            // a vowel mark belongs to the letter before it, an apostrophe only if letters follow
            if !word.is_empty() && !matches!(c, '\'' | '’' | '‘') {
                end = i + 1;
            }
        } else if !word.is_empty() {
            out.push(Token { word: std::mem::take(&mut word), start, end });
        }
    }
    if !word.is_empty() {
        out.push(Token { word, start, end });
    }
    out
}

/// All words folded, one space between them.
pub fn fold(s: &str) -> String {
    tokens(s).into_iter().map(|t| t.word).collect::<Vec<_>>().join(" ")
}

/// Arabic without vowel and recitation marks, letters untouched.
pub fn strip(s: &str) -> String {
    s.chars().filter(|&c| !is_harakat(c) && !matches!(c, '\u{640}' | '\u{6e5}' | '\u{6e6}')).map(|c| if c == 'ٱ' { 'ا' } else { c }).collect()
}

/// Consonants only: also equal when one spelling writes a long vowel and the other does not.
pub fn skeleton(folded: &str) -> String {
    folded.chars().filter(|c| !matches!(c, 'ا' | 'ء' | 'و' | 'ي' | ' ')).collect()
}

/// Surah names: Âl-i İmrân, Aal-i-Imraan and "al imran" all meet here.
pub fn name_key(s: &str) -> String {
    let words: Vec<String> = tokens(s).into_iter().map(|t| t.word).collect();
    let skip = usize::from(words.len() > 1 && matches!(words[0].as_str(), "al" | "aal" | "an" | "ar" | "as" | "ash" | "at" | "ath" | "az" | "ad" | "adh" | "surat" | "surah" | "sure"));
    let joined = words[skip..].concat();
    if is_arabic(&joined) {
        return joined.strip_prefix("ال").filter(|r| r.chars().count() > 1).unwrap_or(&joined).to_string();
    }
    let mut out = String::new();
    let s = joined.replace("ee", "i").replace("oo", "u").replace("ou", "u").replace("dh", "z").replace("th", "s").replace("kh", "h").replace("gh", "g").replace("sh", "s");
    for c in s.chars() {
        let c = match c {
            'q' => 'k',
            'w' => 'v',
            'j' | 'c' => 'c',
            'd' | 't' => 't',
            c => c,
        };
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    // Bakara / Baqarah, Fatiha / Faatiha
    if out.len() > 3 && out.ends_with("ah") {
        out.pop();
    }
    out
}

/// Letters to insert, delete, replace or swap with their neighbour.
pub fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut d = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for i in 0..=a.len() {
        for j in 0..=b.len() {
            d[i][j] = if i == 0 || j == 0 {
                i + j
            } else {
                let step = d[i - 1][j - 1] + usize::from(a[i - 1] != b[j - 1]);
                let best = step.min(d[i - 1][j] + 1).min(d[i][j - 1] + 1);
                if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] { best.min(d[i - 2][j - 2] + 1) } else { best }
            };
        }
    }
    d[a.len()][b.len()]
}

pub fn cut(s: &str, start: usize, end: usize) -> String {
    s.chars().skip(start).take(end - start).collect()
}

/// 255 -> ٢٥٥
pub fn arabic_digits(n: usize) -> String {
    n.to_string().chars().map(|c| char::from_u32(c as u32 - 48 + 0x660).unwrap()).collect()
}
