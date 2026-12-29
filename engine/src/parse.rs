//! From the letters of a cell to the words of a name: titles, articles, bin, Abd..., ...al-Din, order.

use crate::text::{self, Tok};
use crate::words::{Part, Words, COMPOUND, FAMILY, FOREIGN, FOREIGN_FAMILY, MAN, WOMAN};

#[derive(Clone, Copy, Debug)]
pub struct PWord {
    pub id: u32,
    /// Benomar was read as bin Omar: the "bin" hangs on the name.
    pub hung: bool,
    /// Al-, El-, ال or آل stood before it.
    pub article: bool,
    /// bin or bint stood before it.
    pub bin: bool,
    /// The word was written in two or more parts (Abd al Rahman).
    pub apart: bool,
    /// Place of its first part in the text.
    pub tok: u16,
    pub to: u16,
}

#[derive(Clone, Debug, Default)]
pub struct Person {
    pub w: Vec<PWord>,
    /// The last word is surely a family name.
    pub family: bool,
    /// The text began with the family name and was turned.
    pub turned: bool,
    /// It was turned without a comma, only because the first word looks like a family name.
    pub guess: bool,
    /// "Jr.", "III"
    pub suffix: Option<u8>,
    /// Not an Arab name: only own name, middle and family.
    pub foreign: bool,
    /// السيد was taken away as "Mr", but it is an own name too.
    pub sayed: bool,
    pub title: bool,
    /// The word of rank that was taken away.
    pub rank: Option<u32>,
    pub bin: bool,
    /// Letters in the whole text, to see names that were cut off.
    pub length: u16,
    pub last_tok: u16,
    /// Was the end cut off by another program? 0 no, 1 perhaps, 2 most likely.
    pub cut: u8,
    /// The text ended with a bare "Al" or "bin", so the last name is gone.
    pub stump: bool,
}

const TITLES: &[&str] = &["mr", "mrs", "ms", "miss", "dr", "eng", "engr", "prof", "sir", "sheikh", "shaikh", "shaykh", "cheikh", "shaik", "sh", "capt", "haji", "hajji", "mme", "mlle", "madam", "ustadh", "mister",
    "السيد", "السيده", "سيد", "الانسه", "انسه", "الدكتور", "الدكتوره", "دكتور", "دكتوره", "د", "م", "ا", "المهندس", "المهندسه", "مهندس", "مهندسه", "الاستاذ", "الاستاذه", "استاذ", "استاذه",
    "الشيخ", "الشيخه", "الحاج", "الحاجه", "البروفيسور", "بروفيسور"];
/// Titles of rank and faith. Some people have such a word as own name, so the other list can give it back.
const RANKS: &[&str] = &["prince", "princess", "king", "queen", "pope", "patriarch", "maulana", "mawlana", "molana", "moulana", "maulvi", "sardar", "sahibzada", "makhdoom", "moulay",
    "الامير", "الاميره", "الملك", "الملكه", "البابا", "الانبا", "القمص", "القس", "مولانا", "مولاي"];
const BIN: &[&str] = &["bin", "ibn", "ben", "bint", "bn", "binti", "بن", "ابن", "بنت"];
const ARTICLE: &[&str] = &["al", "el", "ul", "il", "aal", "ال"];
const ARTICLE_SAME: &[&str] = &["ad", "ar", "as", "ash", "at", "az", "an", "adh", "ath", "ed", "er", "es", "esh", "et", "ez", "en", "ur", "us", "ud", "uz", "un"];
const ABD: &[&str] = &["abd", "abdl", "abdul", "abdel", "abdal", "abdu", "abdur", "abdus", "abdoul", "abdol", "abdool", "abdil", "abdun", "abder", "abdes", "abdou", "عبد", "عبدال", "عبدول", "عبدل"];
const DIN: &[&str] = &["din", "deen", "dine", "dheen", "dhin", "eddine", "eddin", "uddin", "eldin", "eldeen", "aldin", "aldeen", "uddeen", "udeen", "udin", "udheen", "addin", "edeen", "الدين"];
const ALLAH: &[&str] = &["allah", "ullah", "alla", "ulla", "ellah", "الله"];
const ABU: &[&str] = &["abu", "abou", "abo", "aboo", "ابو", "ابي", "ابا"];

/// "آر." is the letter R, written as it is spoken. An Arabic letter on the right side stands for two: B and P, G and J.
const SPOKEN: &[(&str, &str)] = &[("ايه", "a"), ("بي", "ب"), ("سي", "c"), ("دي", "d"), ("اي", "e"), ("اف", "f"), ("جي", "ج"), ("جيه", "ج"), ("اتش", "h"), ("كي", "k"), ("كيه", "k"), ("كاي", "k"), ("ال", "l"), ("ام", "m"),
    ("ان", "n"), ("او", "o"), ("كيو", "q"), ("ار", "r"), ("اس", "s"), ("تي", "t"), ("يو", "u"), ("في", "v"), ("دبليو", "w"), ("اكس", "x"), ("واي", "y"), ("زد", "z")];
/// These are never a name, also without a full stop.
const SPOKEN_ONLY: &[&str] = &["اتش", "كيه", "ار", "دبليو", "واي", "اف", "جيه"];

const ABUL: &[&str] = &["abul", "aboul", "abol", "abool", "abual", "aboel", "abouel", "abuel"];
/// The second half of ...-al-Din in one word. It is never a name of its own, so the word before may be any.
const UDDIN: &[&str] = &["eddine", "eddin", "uddin", "eldin", "eldeen", "aldin", "aldeen", "uddeen", "udeen", "udin", "addin"];

fn is(l: &[&str], w: &str) -> bool { l.contains(&w) }

/// عبد رب النبي, Abdrabelnabi, Abd Rabbo Al-Nabi: "Lord" and the word after it are one name together with Abd.
/// Gives the word behind "rab" with its article taken away.
fn after_rab(w: &str, arabic: bool) -> Option<String> {
    const LAST: &[&str] = &["nabi", "nabbi", "naby", "rasul", "rasoul", "rasool", "amir", "ameer", "hussein", "hussain", "husain", "ridha", "rida"];
    if arabic {
        let r = w.strip_prefix("رب")?.strip_prefix("ال")?;
        return if r.chars().count() >= 3 { Some(format!("رب{r}")) } else { None };
    }
    let r = w.strip_prefix("rabb").or_else(|| w.strip_prefix("rab"))?;
    ["al", "el", "ul", "an", "en", "ar", "er", "un", "o", "a", "e", ""].iter().filter_map(|x| r.strip_prefix(x)).find(|x| LAST.contains(x)).map(|x| format!("rab{x}"))
}

/// "S/O", "D/O", "W/O": son, daughter, wife of. Between two names they say no more than "bin".
fn son_of(t: &mut Vec<Tok>, s: &str) {
    let small = s.to_lowercase();
    if !["s/o", "d/o", "w/o", "s\\o", "d\\o"].iter().any(|x| small.contains(x)) { return; }
    let mut i = 1;
    while i + 2 < t.len() {
        if matches!(t[i].text.as_str(), "s" | "d" | "w") && t[i + 1].text == "o" { t.drain(i..i + 2); } else { i += 1; }
    }
}

/// كيه. فيجاي = K. Vijay: a letter that is written as it is spoken becomes a letter again.
fn spoken(t: &mut [Tok]) {
    let n = t.len();
    if n < 2 { return; }
    let hit: Vec<Option<&str>> = t.iter().map(|x| if x.arabic { SPOKEN.iter().find(|l| l.0 == x.text).map(|l| l.1) } else { None }).collect();
    for i in 0..n {
        let Some(l) = hit[i] else { continue };
        // two of them side by side need no full stop: كي سي
        let free = |j: usize| hit[j].is_some() && t[j].text != "ال";
        let beside = i + 1 < n && free(i) && (free(i + 1) || i > 0 && free(i - 1));
        if t[i].dot || is(SPOKEN_ONLY, &t[i].text) || beside { (t[i].text, t[i].arabic) = (l.into(), !l.is_ascii()); }
    }
}

/// Abdulrahman, Abdurrahman, Abderrahmane, عبدالرحمن: what comes after "Abd"?
fn after_abd(w: &str, arabic: bool, words: &Words) -> Option<String> {
    if arabic {
        let r = w.strip_prefix("عبد")?;
        if let Some(x) = after_rab(r, true) { return Some(x); }
        if r == "الله" || r == "اللاه" || r == "لله" { return Some("الله".into()); }
        if let Some(r) = r.strip_prefix("ال") { if r.chars().count() >= 2 { return Some(r.into()); } }
        if r == "ربه" || words.lex.known(&format!("عبد{r}"), true) && !words.lex.known(w, true) && r.chars().count() >= 3 { return Some(r.into()); }
        return None;
    }
    let r = w.strip_prefix("abd")?;
    if r.len() < 3 { return None; }
    if matches!(r, "ullah" | "ulla" | "allah" | "alla" | "ellah" | "ella" | "oullah" | "oulla" | "ulah" | "alah" | "llah" | "lah" | "ollah" | "olla") { return Some("allah".into()); }
    let known = |x: &str| x.len() >= 3 && { let k = format!("abd{}", text::sound(x)); words.lex.known_key(&k) };
    let v = r.trim_start_matches(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u'));
    if let Some(x) = after_rab(v.strip_prefix('l').unwrap_or(v), false) { return Some(x); }
    let mut tries: Vec<String> = vec![];
    if v.len() < r.len() {
        if let Some(x) = v.strip_prefix('l') { tries.push(x.into()); }
        tries.push(v.into());
        let c: Vec<char> = v.chars().collect();
        if c.len() > 2 && c[0] == c[1] { tries.push(v[1..].into()); }
    }
    tries.push(r.into());
    if let Some(x) = tries.iter().find(|x| known(x)) { return Some(x.clone()); }
    // a slip inside: Abdulazee. Without l after the vowel it may be another name (Abidin).
    tries.into_iter().find(|x| x.len() >= 3)
}

/// Salahuddin, Shamseddine, صلاحالدين: the part before "al-Din".
fn before_din(w: &str, arabic: bool, words: &Words) -> Option<String> {
    if arabic {
        let b = w.strip_suffix("الدين")?;
        return if b.chars().count() >= 2 { Some(b.into()) } else { None };
    }
    let b = ["dheen", "dhin", "deen", "dine", "dyn", "din"].iter().find_map(|s| w.strip_suffix(s))?;
    for cut in ["ud", "ed", "ad", "id", "el", "al", "ul", "il", "d", "u", "e", "a", "i", ""] {
        if let Some(x) = b.strip_suffix(cut) { if x.len() >= 2 && words.lex.din.contains_key(&text::sound(x)) { return Some(x.into()); } }
    }
    // an ending that no other name has: Mufizuddin
    ["ud", "ed", "ad", "el", "al"].iter().find_map(|s| b.strip_suffix(s)).filter(|x| x.len() >= 3).map(String::from)
}
fn before_allah(w: &str, arabic: bool, words: &Words) -> Option<String> {
    if arabic {
        let b = w.strip_suffix("الله")?;
        return if b.chars().count() >= 2 { Some(b.into()) } else { None };
    }
    let b = ["llah", "lla", "lah"].iter().find_map(|s| w.strip_suffix(s))?;
    for cut in ["a", "u", "e", "i", ""] {
        if let Some(x) = b.strip_suffix(cut) { if x.len() >= 2 && words.lex.allah.contains_key(&text::sound(x)) { return Some(x.into()); } }
    }
    if words.lex.known(w, false) { return None; }
    ["ullah", "ollah", "oullah", "ullaah", "allah", "ulla"].iter().find_map(|s| w.strip_suffix(s).filter(|x| x.len() >= if s.ends_with('h') { 3 } else { 4 })).map(String::from)
}

/// Aboulkheir, Abourida in one word.
fn after_abu(w: &str, arabic: bool, words: &Words) -> Option<String> {
    if arabic || words.lex.known(w, false) { return None; }
    ["aboul", "abul", "aboel", "abou", "abo"].iter().find_map(|x| w.strip_prefix(x)).filter(|x| x.len() >= 4).map(String::from)
}

/// Joined words that lost their space: محمدزايد, Luayahmed. Both halves must be known own names.
fn two_names(w: &str, arabic: bool, words: &Words) -> Option<(String, String)> {
    let c: Vec<char> = w.chars().collect();
    let min = if arabic { 2 } else { 3 };
    if !(min + 3..=40).contains(&c.len()) { return None; }
    (min..=c.len() - min).map(|i| (c[..i].iter().collect::<String>(), c[i..].iter().collect::<String>()))
        .filter(|(a, b)| a.chars().count() + b.chars().count() >= 6 && a.chars().count().max(b.chars().count()) >= 4)
        .find(|(a, b)| words.lex.given(a, arabic) && (words.lex.given(b, arabic) || b.starts_with("عبد")))
}

/// Binsaeed, Bensaid, بنسعيد: "bin" hangs on the name behind it. Only if that name is known and the whole word is not (Bandar, Benjamin).
fn after_bin<'a>(w: &'a str, arabic: bool, words: &Words) -> Option<&'a str> {
    let r = if arabic { w.strip_prefix("بن")? } else { w.strip_prefix("bin").or_else(|| w.strip_prefix("ben"))? };
    (r.chars().count() >= if arabic { 3 } else { 4 } && !words.lex.known(w, arabic) && words.lex.known(r, arabic)).then_some(r)
}

/// Builds words out of the pieces of the text. `company` keeps titles and does not look for joined own names.
pub fn build(words: &mut Words, t: &[Tok], company: bool) -> Vec<PWord> { pieces(words, t, company, company) }

/// `inside`: the first word is no own name, so "Al" in front of it is an article.
fn pieces(words: &mut Words, t: &[Tok], company: bool, inside: bool) -> Vec<PWord> {
    let mut out: Vec<PWord> = vec![];
    let (mut i, mut article, mut bin) = (0usize, false, false);
    let mut start: Option<usize> = None;
    while i < t.len() {
        let tok = &t[i];
        let (w, ar) = (tok.text.as_str(), tok.arabic);
        let next = t.get(i + 1);
        let from = start.unwrap_or(i);
        if next.is_some() && !tok.comma {
            let n = next.unwrap();
            if !out.is_empty() && is(BIN, w) && !tok.dot { bin = true; i += 1; continue; }
            // a letter after "Al" is an initial, not a name
            if is(ARTICLE, w) && n.text != "&" { article = true; start = Some(from); i += 1; continue; }
            if !ar && is(ARTICLE_SAME, w) && n.text.len() > 3 && n.text.starts_with(&w[1..2]) { article = true; start = Some(from); i += 1; continue; }
            // عبدرب النبي, عبد رب النبي, Abdrab Al Nabi, Abd Rab Alnabi
            if !tok.dot && w.starts_with(if ar { "عبد" } else { "abd" }) {
                let mut j = i;
                let mut whole = w.trim_start_matches(if ar { "عبد" } else { "abd" }).to_string();
                let mut hit = None;
                while j + 1 < t.len() && j < i + 3 && t[j + 1].arabic == ar && !t[j].comma {
                    j += 1;
                    whole.push_str(&t[j].text);
                    let x = if ar { whole.as_str() } else { whole.trim_start_matches(|c| matches!(c, 'a' | 'e' | 'i' | 'o' | 'u')) };
                    let x = if ar { x } else { x.strip_prefix('l').unwrap_or(x) };
                    if let Some(b) = after_rab(x, ar) { hit = Some((b, j)); break; }
                }
                if let Some((b, j)) = hit {
                    let show = t[i..=j].iter().map(|x| x.show.as_str()).collect::<Vec<_>>().join(" ");
                    let id = words.get(&b, Part::Abd, ar, &show);
                    out.push(PWord { id, article, bin, apart: true, tok: from as u16, to: j as u16, hung: false });
                    (article, bin, start) = (false, false, None);
                    i = j + 1;
                    continue;
                }
            }
            // Abdou is an own name too (عبده), so it needs a second half that exists
            let abdou = matches!(w, "abdou" | "abdu" | "abdo") && !is(ARTICLE, &n.text) && !is(ALLAH, &n.text) && !words.lex.known_key(&format!("abd{}", text::sound(&n.text)));
            if is(ABD, w) && !abdou && !tok.dot {
                let mut j = i + 1;
                if j + 1 < t.len() && (is(ARTICLE, &t[j].text) || is(ARTICLE_SAME, &t[j].text) && t[j + 1].text.starts_with(&t[j].text[1..2])) { j += 1; }
                let r = &t[j];
                if r.text.chars().count() > 1 && r.arabic == ar && !is(BIN, &r.text) {
                    let base = if ar { r.text.strip_prefix("ال").filter(|x| x.chars().count() >= 2 && *x != "له").unwrap_or(&r.text).to_string() } else if is(ALLAH, &r.text) || r.text == "lah" || r.text == "llah" { "allah".into() } else {
                        // Abd Alaziz, Abd ElRahman
                        let k = |x: &str| words.lex.known_key(&format!("abd{}", text::sound(x)));
                        match r.text.strip_prefix("al").or(r.text.strip_prefix("el")) { Some(x) if x.len() > 2 && !k(&r.text) => x.to_string(), _ => r.text.clone() }
                    };
                    let base = if ar && r.text == "الله" { "الله".to_string() } else { base };
                    let show = t[i..=j].iter().map(|x| x.show.as_str()).collect::<Vec<_>>().join(" ");
                    let id = words.get(&base, Part::Abd, ar, &show);
                    out.push(PWord { id, article, bin, apart: true, tok: from as u16, to: j as u16, hung: false });
                    (article, bin, start) = (false, false, None);
                    i = j + 1;
                    continue;
                }
            }
            // Abu Rida, Abul Khair, Abou El Ela, أبو العلا
            let mut j = i + 1;
            if is(ABU, w) && j + 1 < t.len() && (is(ARTICLE, &t[j].text) || is(ARTICLE_SAME, &t[j].text) && t[j + 1].text.starts_with(&t[j].text[1..2])) { j += 1; }
            let n = &t[j];
            if (is(ABU, w) || is(ABUL, w)) && n.arabic == ar && n.text.len() > 2 {
                let base = format!("{}{}", if ar { "ابو" } else { "abu" }, n.text.strip_prefix(if ar { "ال" } else { "\u{0}" }).unwrap_or(&n.text));
                let show = t[i..=j].iter().map(|x| x.show.as_str()).collect::<Vec<_>>().join(" ");
                let id = words.get(&base, Part::Plain, ar, &show);
                out.push(PWord { id, article, bin, apart: true, tok: from as u16, to: j as u16, hung: false });
                (article, bin, start) = (false, false, None);
                i = j + 1;
                continue;
            }
            // Salah al Din, صلاح الدين, Jar Allah
            let mut j = i + 1;
            if j + 1 < t.len() && (is(ARTICLE, &t[j].text) || is(ARTICLE_SAME, &t[j].text)) && is(DIN, &t[j + 1].text) { j += 1; }
            let e = t[j].text.as_str();
            let part = if t[j].arabic == ar && is(DIN, e) && (ar || w.len() >= 3 && (j > i + 1 || is(UDDIN, e)) || words.lex.din.contains_key(&text::sound(w))) { Some(Part::Din) }
                else if t[j].arabic == ar && is(ALLAH, e) && (ar || w.len() >= 3 && matches!(e, "ullah" | "ulla") || words.lex.allah.contains_key(&text::sound(w))) { Some(Part::Allah) } else { None };
            if let Some(p) = part {
                let show = t[i..=j].iter().map(|x| x.show.as_str()).collect::<Vec<_>>().join(" ");
                let id = words.get(w, p, ar, &show);
                out.push(PWord { id, article, bin, apart: true, tok: from as u16, to: j as u16, hung: false });
                (article, bin, start) = (false, false, None);
                i = j + 1;
                continue;
            }
        }
        // one word by itself
        let one = w.chars().count() == 1;
        let front = out.is_empty();
        let mut push = |words: &mut Words, base: &str, part: Part, art: bool, show: &str| {
            let id = words.get(base, part, ar, show);
            out.push(PWord { id, article: art, bin, apart: false, tok: from as u16, to: i as u16, hung: false });
        };
        // the article has no hamza: ألفارو is Alfaro and not Al-Faro. And it does not stand twice: Al-Alawi is no Al-Awi.
        let hamza = ar && tok.show.starts_with(['أ', 'إ', 'آ']) && (company || !w.strip_prefix("ال").is_some_and(|x| words.lex.known(x, true)));
        // two letters are enough behind the own name: التل
        let bare = if one || hamza || !ar && article { None } else if ar { w.strip_prefix("ال").filter(|x| x.chars().count() >= if front { 3 } else { 2 }) } else {
            w.strip_prefix("al").or(w.strip_prefix("el")).filter(|x| x.len() >= 3)
        };
        if one { push(words, w, Part::Plain, article, &tok.show); }
        else if let Some(r) = after_bin(w, ar, words).filter(|_| !front) {
            let id = words.get(r, Part::Plain, ar, &tok.show);
            out.push(PWord { id, article, bin: true, apart: false, tok: from as u16, to: i as u16, hung: true });
        }
        else if let Some(b) = after_abd(w, ar, words).filter(|x| x == "allah" || !words.lex.known(w, ar)) { push(words, &b, Part::Abd, article, &tok.show); }
        else if let Some(b) = after_abu(w, ar, words) { push(words, &format!("abu{b}"), Part::Plain, article, &tok.show); }
        else if let Some(b) = before_allah(w, ar, words) { push(words, &b, Part::Allah, article, &tok.show); }
        else if let Some(b) = before_din(w, ar, words).filter(|_| !words.lex.known(w, ar)) { push(words, &b, Part::Din, article, &tok.show); }
        else if words.lex.known(w, ar) || bare.is_none() {
            let mut done = false;
            if !words.lex.known(w, ar) && !company {
                if let Some((x, y)) = two_names(w, ar, words) {
                    push(words, &x, Part::Plain, article, &x);
                    let (b, p) = match after_abd(&y, ar, words) { Some(b) => (b, Part::Abd), None => (y.clone(), Part::Plain) };
                    let id = words.get(&b, p, ar, &y);
                    out.push(PWord { id, article: false, bin: false, apart: false, tok: from as u16, to: i as u16, hung: false });
                    done = true;
                }
            }
            if !done {
                // Shafiqur Rahman, Rafiqul Islam: in Bangladesh the article hangs on the word before
                let hangs = !ar && w.len() > 5 && (w.ends_with("ur") || w.ends_with("ul")) && w.is_ascii() && !words.lex.known(w, ar) && words.lex.known(&w[..w.len() - 2], ar);
                let base = if hangs { &w[..w.len() - 2] } else { w };
                let id = words.get(base, Part::Plain, ar, &tok.show);
                out.push(PWord { id, article, bin, apart: false, tok: from as u16, to: i as u16, hung: false });
            }
        } else {
            let b = bare.unwrap();
            // Alanson could be Al-Anson. In front only a known name loses its "al".
            let sure = ar || words.lex.known(b, ar) || !front || inside || { let id = words.get(b, Part::Plain, ar, b); words.w(id).flags & FAMILY != 0 };
            if sure { push(words, b, Part::Plain, true, &tok.show); } else { push(words, w, Part::Plain, article, &tok.show); }
        }
        (article, bin, start) = (false, false, None);
        i += 1;
    }
    out
}

fn suffix(w: &str) -> Option<u8> {
    Some(match w { "jr" | "junior" | "الابن" => 1, "sr" | "senior" | "الاب" => 2, "ii" => 3, "iii" => 4, "iv" => 5, _ => return None })
}

pub fn person(words: &mut Words, s: &str) -> Person {
    let mut t = text::tokens(s);
    son_of(&mut t, s);
    let n = s.trim().chars().count();
    let mut p = Person { length: n as u16, cut: if matches!(n, 30 | 35) { 2 } else { (n >= 18) as u8 }, ..Default::default() };
    if t.iter().filter(|x| !x.bracket).count() >= 2 { t.retain(|x| !x.bracket); }
    t.retain(|x| x.text != "&");
    spoken(&mut t);
    // "NASSER OMAR FAHD AL": the name behind the article was cut off
    while t.len() >= 3 && (is(ARTICLE, &t[t.len() - 1].text) || is(BIN, &t[t.len() - 1].text)) && !t[t.len() - 1].dot && !t.iter().any(|x| x.comma) { t.pop(); p.stump = true; }
    p.last_tok = t.len().saturating_sub(1) as u16;
    // Jr. and III, also in "Lacson, Edwin Jr."
    let mut i = 1;
    while i < t.len() {
        if let Some(x) = suffix(&t[i].text) {
            if t.len() >= 3 && (i + 1 == t.len() || t[i].comma || t[i - 1].comma) {
                p.suffix = Some(x);
                let comma = t[i].comma;
                t.remove(i);
                if i == t.len() { t[i - 1].comma = false; } else if comma { t[i - 1].comma = true; }
                continue;
            }
        }
        i += 1;
    }
    // "Prince Nasser of ..."
    let rank = t.len() >= 3 && is(RANKS, &t[0].text) && !t[0].comma;
    if let Some(i) = t.iter().position(|x| x.text == "of").filter(|i| *i > rank as usize) { t.truncate(i); p.last_tok = i as u16 - 1; }
    if rank && t.len() >= 2 && !is(BIN, &t[1].text) {
        p.rank = Some(words.get(&t[0].text, Part::Plain, t[0].arabic, &t[0].show));
        p.title = true;
        t.remove(0);
    }
    // Titles stand in front, or right after the comma
    loop {
        let at = match t.iter().position(|x| x.comma) { Some(c) if c + 1 < t.len() && is(TITLES, &t[c + 1].text) => c + 1, _ => 0 };
        if t.len() < 3 || at >= t.len() || !is(TITLES, &t[at].text) || t[at].comma { break; }
        let w = &t[at];
        let one = w.text.chars().count() == 1;
        if one && !(w.arabic && (w.dot || at == 0)) { break; }
        // أ. ك. سالم: two letters are the beginning of two names
        if one && t.get(at + 1).is_some_and(|x| x.text.chars().count() == 1) { break; }
        if w.text == "السيد" || w.text == "سيد" { p.sayed = true; }
        p.title = true;
        t.remove(at);
    }
    // Latin short form of Maria: "Ma. Fe"
    if let Some(x) = t.first_mut() { if x.text == "ma" && x.dot { x.text = "maria".into(); } }
    let comma = t.iter().position(|x| x.comma).filter(|c| c + 1 < t.len());
    let mut w = if let Some(c) = comma {
        let (mut f, mut o) = (pieces(words, &t[..=c], false, true), build(words, &t[c + 1..], false));
        for x in &mut o { x.tok += c as u16 + 1; x.to += c as u16 + 1; }
        p.turned = true;
        p.family = true;
        o.append(&mut f);
        o
    } else { build(words, &t, false) };
    p.bin = w.iter().any(|x| x.bin);
    let fam = |x: &PWord, words: &Words| {
        let f = words.w(x.id).flags;
        x.article && f & COMPOUND == 0 || f & FAMILY != 0 && f & (MAN | WOMAN | FOREIGN) == 0
    };
    if comma.is_none() && w.len() >= 2 {
        let (first, last) = (fam(&w[0], words), fam(w.last().unwrap(), words));
        // a word that only resembles a family name says nothing (Othmane, Othmani)
        let first = first && (w[0].article || words.w(w[0].id).listed());
        if first && !last && !w[1].bin { w.rotate_left(1); p.turned = true; p.guess = true; p.family = true; }
        else if last { p.family = true; }
    }
    if w.len() >= 2 {
        let l = words.w(w.last().unwrap().id);
        let arab = w.iter().any(|x| x.article || x.bin || words.w(x.id).flags & COMPOUND != 0) || l.arab();
        p.foreign = !arab || l.flags & FOREIGN_FAMILY != 0;
        if p.foreign && l.initial.is_none() { p.family = true; }
    }
    p.w = w;
    p
}
