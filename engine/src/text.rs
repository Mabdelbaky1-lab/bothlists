//! Letters: one common form for every way the same letter reaches us.
//! The result is only used to compare. What the person typed is never changed.

/// Splits a text into words and remembers the few marks that carry meaning.
#[derive(Clone, Debug, PartialEq)]
pub struct Tok {
    /// Lower-case Latin without accents, or Arabic in the common form.
    pub text: String,
    /// What the person typed.
    pub show: String,
    pub arabic: bool,
    /// A full stop follows ("M." or "د.").
    pub dot: bool,
    /// Joined to the next word by a hyphen or by a capital letter in the middle.
    pub joined: bool,
    /// The first comma of the text comes after this word.
    pub comma: bool,
    /// Inside round brackets.
    pub bracket: bool,
}

/// Arabic letters that are equal for comparing: أإآ = ا, ة = ه, ى = ي, ؤ = و, ئ = ي, Persian ی ک گ پ چ.
pub fn arabic_letter(c: char) -> Option<char> {
    Some(match c {
        'أ' | 'إ' | 'آ' | 'ٱ' | 'ا' => 'ا',
        'ة' | 'ه' | 'ۀ' | 'ە' | 'ہ' | 'ھ' => 'ه',
        'ى' | 'ي' | 'ئ' | 'ی' | 'ې' => 'ي',
        'ؤ' | 'و' | 'ۆ' => 'و',
        'ک' | 'ك' => 'ك',
        'گ' => 'ك',
        'پ' => 'ب',
        'چ' => 'ج',
        'ڤ' => 'ف',
        'ژ' => 'ز',
        'ء'..='غ' | 'ف'..='و' => c,
        _ => return None,
    })
}

/// Letters that PDF files leave behind (ﻣ ﺤ ﻤ ﺪ), back to the plain letter.
fn presentation(c: char) -> Option<&'static str> {
    const T: [(u32, &str); 38] = [
        (0xFE80, "ء"), (0xFE81, "ا"), (0xFE83, "ا"), (0xFE85, "و"), (0xFE87, "ا"), (0xFE89, "ي"), (0xFE8D, "ا"),
        (0xFE8F, "ب"), (0xFE93, "ه"), (0xFE95, "ت"), (0xFE99, "ث"), (0xFE9D, "ج"), (0xFEA1, "ح"), (0xFEA5, "خ"),
        (0xFEA9, "د"), (0xFEAB, "ذ"), (0xFEAD, "ر"), (0xFEAF, "ز"), (0xFEB1, "س"), (0xFEB5, "ش"), (0xFEB9, "ص"),
        (0xFEBD, "ض"), (0xFEC1, "ط"), (0xFEC5, "ظ"), (0xFEC9, "ع"), (0xFECD, "غ"), (0xFED1, "ف"), (0xFED5, "ق"),
        (0xFED9, "ك"), (0xFEDD, "ل"), (0xFEE1, "م"), (0xFEE5, "ن"), (0xFEE9, "ه"), (0xFEED, "و"), (0xFEEF, "ي"),
        (0xFEF1, "ي"), (0xFEF5, "لا"), (0xFEFD, ""),
    ];
    let u = c as u32;
    if !(0xFE80..0xFEFD).contains(&u) {
        return None;
    }
    let i = T.partition_point(|x| x.0 <= u) - 1;
    Some(T[i].1)
}

/// A Latin letter with an accent, as plain letters. Case is kept.
fn latin(c: char) -> Option<&'static str> {
    Some(match c {
        'À'..='Å' | 'Ā' | 'Ă' | 'Ą' => "A",
        'à'..='å' | 'ā' | 'ă' | 'ą' | 'ạ' | 'ả' => "a",
        'Æ' => "Ae",
        'æ' => "ae",
        'Œ' => "Oe",
        'œ' => "oe",
        'Ç' | 'Ć' | 'Č' => "C",
        'ç' | 'ć' | 'č' => "c",
        'Ď' | 'Đ' | 'Ð' | 'Ḍ' => "D",
        'ď' | 'đ' | 'ð' | 'ḍ' => "d",
        'È'..='Ë' | 'Ē' | 'Ė' | 'Ę' | 'Ě' => "E",
        'è'..='ë' | 'ē' | 'ė' | 'ę' | 'ě' => "e",
        'Ğ' | 'Ġ' | 'Ģ' => "G",
        'ğ' | 'ġ' | 'ģ' => "g",
        'Ħ' | 'Ḥ' => "H",
        'ħ' | 'ḥ' => "h",
        'Ì'..='Ï' | 'İ' | 'Ī' | 'Į' => "I",
        'ì'..='ï' | 'ı' | 'ī' | 'į' => "i",
        'Ł' | 'Ľ' => "L",
        'ł' | 'ľ' => "l",
        'Ñ' | 'Ń' | 'Ň' => "N",
        'ñ' | 'ń' | 'ň' => "n",
        'Ò'..='Ö' | 'Ø' | 'Ō' | 'Ő' => "O",
        'ò'..='ö' | 'ø' | 'ō' | 'ő' => "o",
        'Ř' => "R",
        'ř' => "r",
        'Ś' | 'Ş' | 'Š' | 'Ș' | 'Ṣ' => "S",
        'ś' | 'ş' | 'š' | 'ș' | 'ṣ' => "s",
        'ß' => "ss",
        'Ţ' | 'Ť' | 'Ț' | 'Ṭ' => "T",
        'ţ' | 'ť' | 'ț' | 'ṭ' => "t",
        'Ù'..='Ü' | 'Ū' | 'Ů' | 'Ű' => "U",
        'ù'..='ü' | 'ū' | 'ů' | 'ű' => "u",
        'Ý' | 'Ÿ' => "Y",
        'ý' | 'ÿ' => "y",
        'Ź' | 'Ż' | 'Ž' | 'Ẓ' => "Z",
        'ź' | 'ż' | 'ž' | 'ẓ' => "z",
        _ => return None,
    })
}

/// Marks that are dropped: Arabic vowel signs, tatweel, direction marks, accents typed as a second character.
pub fn dropped(c: char) -> bool {
    matches!(c, '\u{064B}'..='\u{065F}' | '\u{0670}' | '\u{0640}' | '\u{0610}'..='\u{061A}' | '\u{06D6}'..='\u{06ED}'
        | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}' | '\u{0300}'..='\u{036F}'
        | '\'' | '’' | '‘' | '`' | '´' | 'ʹ'..='ʿ' | 'ˈ' | '"' | '“' | '”' | '«' | '»' | '\u{00AD}')
}

pub fn digit(c: char) -> Option<char> {
    match c {
        '0'..='9' => Some(c),
        '٠'..='٩' => char::from_digit(c as u32 - '٠' as u32, 10),
        '۰'..='۹' => char::from_digit(c as u32 - '۰' as u32, 10),
        '０'..='９' => char::from_digit(c as u32 - '０' as u32, 10),
        _ => None,
    }
}

/// Letters of the scholars: š = sh, ḏ = dh, ḫ = kh, ġ = gh, ǧ = j. In other languages š and ġ are other sounds,
/// so they only count beside a letter that nobody else uses.
fn scholar(c: char) -> Option<&'static str> {
    Some(match c {
        'š' => "sh", 'Š' => "Sh", 'ḏ' | 'ẕ' => "dh", 'Ḏ' => "Dh", 'ṯ' => "th", 'Ṯ' => "Th", 'ḫ' | 'ẖ' => "kh", 'Ḫ' => "Kh",
        'ġ' => "gh", 'Ġ' => "Gh", 'ǧ' => "j", 'Ǧ' => "J", 'ẗ' => "t",
        _ => return None,
    })
}
fn scholarly(s: &str) -> bool {
    s.contains(['ḥ', 'Ḥ', 'ṣ', 'Ṣ', 'ṭ', 'Ṭ', 'ẓ', 'ḍ', 'Ḍ', 'ʿ', 'ʾ', 'ʻ', 'ḏ', 'Ḏ', 'ṯ', 'Ṯ', 'ḫ', 'Ḫ', 'ǧ', 'Ǧ', 'ẗ']) || s.contains(['ā', 'ī', 'ū']) && s.contains("al-")
}

pub fn tokens(s: &str) -> Vec<Tok> {
    let learned = !s.is_ascii() && scholarly(s);
    let mut out: Vec<Tok> = Vec::new();
    let (mut cur, mut show) = (String::new(), String::new());
    let (mut arabic, mut bracket, mut had_comma) = (false, false, false);
    let mut prev_lower = false;
    fn flush(out: &mut Vec<Tok>, cur: &mut String, show: &mut String, arabic: bool, bracket: bool) {
        if !cur.is_empty() {
            out.push(Tok { text: cur.to_lowercase(), show: std::mem::take(show), arabic, dot: false, joined: false, comma: false, bracket });
            cur.clear();
        }
        show.clear();
    }
    for c in s.chars() {
        if dropped(c) {
            if !cur.is_empty() && !matches!(c, '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2069}' | '\u{FEFF}') { show.push(c); }
            continue;
        }
        let mut one = [0u8; 4];
        let (piece, is_ar): (String, bool) = if let Some(p) = presentation(c) {
            (p.to_string(), true)
        } else if let Some(a) = arabic_letter(c) {
            (a.to_string(), true)
        } else if let Some(d) = digit(c) {
            (d.to_string(), arabic && !cur.is_empty())
        } else if let Some(l) = scholar(c).filter(|_| learned).or_else(|| latin(c)) {
            (l.to_string(), false)
        } else if c.is_ascii_alphabetic() {
            (c.encode_utf8(&mut one).to_string(), false)
        } else if ('Ａ'..='ｚ').contains(&c) {
            (char::from_u32(c as u32 - 0xFEE0).unwrap_or(' ').to_string(), false)
        } else if c.is_alphabetic() {
            (c.to_string(), false)
        } else {
            // everything else separates
            flush(&mut out, &mut cur, &mut show, arabic, bracket);
            prev_lower = false;
            match c {
                '.' => { if let Some(t) = out.last_mut() { t.dot = true; } }
                '-' | '‐' | '‑' => { if let Some(t) = out.last_mut() { t.joined = true; } }
                ',' | '،' | ';' | '؛' if !had_comma => { if let Some(t) = out.last_mut() { t.comma = true; had_comma = true; } }
                '(' | '[' | '（' => bracket = true,
                ')' | ']' | '）' => bracket = false,
                '&' | '+' => out.push(Tok { text: "&".into(), show: "&".into(), arabic: false, dot: false, joined: false, comma: false, bracket }),
                // "Al- Harbi": a space after a hyphen changes nothing
                _ => {}
            }
            if c == '-' || c == '‐' || c == '‑' { continue; }
            continue;
        };
        if piece.is_empty() { continue; }
        let first = piece.chars().next().unwrap();
        // AlMutairi, LuayAhmed: a capital after a small letter begins a new word. Mc and Mac stay together.
        let camel = !is_ar && !arabic && prev_lower && first.is_uppercase() && !cur.is_empty()
            && !matches!(cur.to_lowercase().as_str(), "mc" | "mac" | "de" | "di" | "la" | "le" | "o" | "fitz");
        if !cur.is_empty() && (is_ar != arabic && !first.is_ascii_digit() || camel) {
            flush(&mut out, &mut cur, &mut show, arabic, bracket);
            if camel { out.last_mut().unwrap().joined = true; }
        }
        if cur.is_empty() { arabic = is_ar; }
        prev_lower = first.is_lowercase();
        cur.push_str(&piece);
        show.push(c);
    }
    flush(&mut out, &mut cur, &mut show, arabic, bracket);
    out
}

/// The sound of a Latin word in short: one sign for each sound, so that the usual spellings of a sound meet.
/// kh = x, gh = G, sh = S, ch = C, th = T, dh = D, ee = I, aa = A, o/ou/oo = u, double letters = one.
pub fn sound(w: &str) -> String {
    let c: Vec<char> = w.chars().collect();
    let v = |x: Option<&char>| matches!(x, Some('a' | 'e' | 'i' | 'o' | 'u' | 'y'));
    let mut o = String::with_capacity(w.len());
    let mut i = 0;
    while i < c.len() {
        let (a, b, d) = (c[i], c.get(i + 1).copied().unwrap_or(' '), c.get(i + 2).copied().unwrap_or(' '));
        let (s, n) = match (a, b, d) {
            // Siddhu, Matthew
            ('d', 'd', 'h') => ('D', 3),
            ('t', 't', 'h') => ('T', 3),
            ('k', 'k', 'h') => ('x', 3),
            ('c', 'c', 'h') => ('C', 3),
            // Guessous, Guenidi
            ('g', 'u', 'e' | 'i') => ('g', 2),
            ('t', 'c', 'h') => ('C', 3),
            ('d', 'j', _) => ('j', 2),
            ('k', 'h', _) => ('x', 2),
            ('g', 'h', _) => ('G', 2),
            ('s', 'h', _) => ('S', 2),
            ('s', 'c', 'h') => ('S', 3),
            ('c', 'h', _) => ('C', 2),
            ('t', 'h', _) => ('T', 2),
            ('d', 'h', _) => ('D', 2),
            ('p', 'h', _) => ('f', 2),
            ('c', 'k', _) => ('k', 2),
            ('o', 'u', _) | ('o', 'o', _) => ('u', 2),
            ('e', 'e', _) => ('I', 2),
            ('a', 'a', _) => ('A', 2),
            ('o', _, _) => ('u', 1),
            ('c', 'e' | 'i' | 'y', _) => ('s', 1),
            ('c', _, _) => ('k', 1),
            ('x', _, _) => { o.push('k'); ('s', 1) }
            ('y', _, _) if !v(c.get(i + 1)) => ('i', 1),
            _ => (a, 1),
        };
        if !o.ends_with(s) { o.push(s); }
        i += n;
    }
    // Fatimah = Fatima, Abdallah = Abdalla
    if o.len() > 3 && (o.ends_with("ah") || o.ends_with("Ah")) { o.pop(); }
    o
}

/// The looser form: e, i and ee are one vowel (Khaled = Khalid), and so are a and aa.
pub fn loose(key: &str) -> String {
    let mut o = String::with_capacity(key.len());
    for c in key.chars() {
        let c = match c { 'e' | 'I' => 'i', 'A' => 'a', c => c };
        if !o.ends_with(c) { o.push(c); }
    }
    o
}
