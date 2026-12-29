//! Two names of companies. A company name has parts, and each part has its own rule:
//! legal form (LLC = Ltd = شركة, but not مؤسسة), business (Trading), branch or town, number, "and Sons", and the trade name.
//! A trade name may be translated (Blue Palm = النخلة الزرقاء), written by sound (Al Nakhla), or be the owner's name.

use crate::parse;
use crate::person::Answer;
use crate::reason::{Dec, Fact};
use crate::sound;
use crate::text::{self, Tok};
use crate::words::{Map, Part, Rel, Words};

pub struct Business {
    arabic: Map<String, Vec<u16>>,
    latin: Map<String, Vec<u16>>,
    kinds: Vec<char>,
    /// For slips: letters as bits, number of letters, the word, its meanings. Arabic and Latin.
    slips: [Vec<(u64, usize, String, Vec<u16>)>; 2],
    towns: [Map<String, u16>; 2],
}

const TOWN: u16 = 20_000;

fn bare(w: &str) -> &str { w.strip_prefix("ال").filter(|x| x.chars().count() >= 2).unwrap_or(w) }

impl Business {
    pub fn load() -> Business {
        let mut b = Business { arabic: Map::default(), latin: Map::default(), kinds: vec![], slips: [vec![], vec![]], towns: [Map::default(), Map::default()] };
        for line in include_str!("../data/business.txt").lines() {
            let Some((l, r)) = line.split_once('=') else { continue };
            let mut w = l.split_whitespace();
            let k = w.next().and_then(|x| x.chars().next()).unwrap_or('w');
            let id = b.kinds.len() as u16;
            b.kinds.push(k);
            for x in w { let e = b.arabic.entry(crate::words::plain_arabic(x)).or_default(); if !e.contains(&id) { e.push(id); } }
            for x in r.split_whitespace() { let e = b.latin.entry(x.to_string()).or_default(); if !e.contains(&id) { e.push(id); } }
        }
        for (i, m) in [&b.arabic, &b.latin].into_iter().enumerate() {
            b.slips[i] = m.iter().map(|(k, v)| (letter_bits(k), k.chars().count(), k.clone(), v.clone())).filter(|x| x.1 >= 4).collect();
        }
        for (i, line) in include_str!("../data/towns.txt").lines().enumerate() {
            let Some((l, r)) = line.split_once('=') else { continue };
            for x in l.split_whitespace() {
                let j: Vec<String> = x.split('_').map(|p| bare(&crate::words::plain_arabic(p)).to_string()).collect();
                b.towns[0].insert(j.join(" "), i as u16);
            }
            for x in r.split_whitespace() { b.towns[1].insert(x.replace('_', " "), i as u16); }
        }
        b
    }

    /// The town at the end of these words, and how many words it needs.
    fn town_at_end(&self, t: &[Tok]) -> Option<(u16, usize)> {
        let n = t.len();
        let w = |i: usize| { let x = &t[i]; if x.arabic { bare(&x.text).to_string() } else { x.text.clone() } };
        for k in [2usize, 1] {
            if n < k { continue; }
            let j = (n - k..n).map(w).collect::<Vec<_>>().join(" ");
            if let Some(x) = self.towns[!t[n - 1].arabic as usize].get(&j) { return Some((*x, k)); }
        }
        // Al Khobar, Ar Riyadh, Ad Dammam, Makkah Al Mukarramah
        if n >= 2 && matches!(t[n - 2].text.as_str(), "al" | "el" | "ar" | "ad" | "at" | "az" | "as") {
            if let Some(x) = self.towns[1].get(&t[n - 1].text) { return Some((*x, 2)); }
        }
        if n >= 2 && matches!(t[n - 1].text.as_str(), "المكرمه" | "المنوره" | "mukarramah" | "munawwarah" | "city" | "ksa") {
            let e = if n >= 3 && t[n - 2].text == "al" { n - 2 } else { n - 1 };
            return self.town_at_end(&t[..e]).map(|x| (x.0, x.1 + n - e));
        }
        None
    }

    pub fn town(&self, s: &str) -> Option<u16> { let t = text::tokens(s); if t.is_empty() { None } else { self.town_at_end(&t).filter(|x| x.1 == t.len()).map(|x| x.0) } }

    /// Known word? The Arabic word may carry و, ل or ال in front.
    fn find(&self, w: &str, arabic: bool) -> Option<&Vec<u16>> {
        if !arabic { return self.latin.get(w); }
        let mut tries: Vec<&str> = vec![w, bare(w)];
        // بالسيارات
        if let Some(r) = w.strip_prefix("بال").filter(|r| r.chars().count() >= 3) { tries.push(r); }
        for x in ["و", ""] {
            if let Some(r) = w.strip_prefix(x) {
                tries.push(r);
                tries.push(bare(r));
                if let Some(r) = r.strip_prefix("لل") { tries.push(r); }
                if let Some(r) = r.strip_prefix("ل") { tries.push(bare(r)); }
            }
        }
        tries.into_iter().find_map(|x| self.arabic.get(x))
    }

    /// One slip away from a known word. "Planey" can be plane or planet, so all of them are kept if they are of one kind.
    fn find_slip(&self, w: &str, arabic: bool) -> Option<Vec<u16>> {
        let n = w.chars().count();
        if !(4..=30).contains(&n) { return None; }
        let w = if arabic { bare(w.strip_prefix("لل").unwrap_or(w)) } else { w };
        let bits = letter_bits(w);
        let mut found: Vec<u16> = vec![];
        for (b, m, k, v) in &self.slips[!arabic as usize] {
            // one slip changes at most two letters
            if m.abs_diff(n) > 3 || (b ^ bits).count_ones() > 2 { continue; }
            let d = if arabic { sound::arabic(w, k) } else { plain_edit(w, k) };
            if d <= 1.0 { found.extend(v); }
        }
        found.sort_unstable();
        found.dedup();
        // "Planwt" can be planet or plant: then it is read as a trade name. A short word is no slip of a business word: Rank, Bank.
        let kind = |x: &u16| self.kinds[*x as usize];
        if found.iter().any(|x| kind(x) == 'w') { found.retain(|x| kind(x) == 'w'); }
        let first = kind(found.first()?);
        (found.iter().all(|x| kind(x) == first) && (first == 'w' || n >= 6)).then_some(found)
    }

    pub fn looks_like_company(&self, s: &str) -> bool {
        join_letters(text::tokens(s)).iter().any(|t| t.text == "&" || self.find(&t.text, t.arabic).is_some_and(|v| v.iter().any(|x| matches!(self.kinds[*x as usize], 'k' | 'e' | 'a' | 'y' | 'g')))
            && !(t.text.chars().count() <= 2))
    }
}

/// The English name of a letter in Arabic letters, and the letters it can stand for, the usual one first.
fn letter_name(x: &Tok) -> &'static str {
    match x.text.as_str() {
        "اي" => if x.show.starts_with('إ') { "eia" } else if x.show.starts_with('أ') { "aei" } else { "iae" },
        "ايه" => "ae", "بي" => "bp", "سي" => "c", "دي" => "d", "اف" => "f", "جي" => "gj", "جيه" | "جاي" => "jg", "اتش" => "h", "كي" | "كيه" | "كاي" => "k",
        "ال" => "l", "ام" => "m", "ان" => "n", "او" => "o", "كيو" => "q", "ار" => "r", "اس" => "s", "تي" => "t", "يو" => "u", "في" => "v",
        "دبليو" | "دابليو" | "دبليوو" => "w", "اكس" => "x", "واي" => "y", "زد" | "زي" => "z", _ => "",
    }
}

/// كيو زد إف = QZF. The letters become one Latin word; what each of them can be is kept beside it.
fn spelled_letters(t: &mut Vec<Tok>) -> Vec<(String, Vec<&'static str>)> {
    let mut out = vec![];
    let mut i = 0;
    while i < t.len() {
        let n = t[i..].iter().take_while(|x| x.arabic && x.bracket == t[i].bracket && !letter_name(x).is_empty()).count();
        // "في" and "ال" are ordinary words too; one letter alone is only sure for W and X
        let sure = t[i..i + n].iter().filter(|x| !matches!(x.text.as_str(), "ال" | "ام" | "ان" | "او" | "في" | "اي")).count();
        if n >= 2 && sure >= 1 || n == 1 && matches!(letter_name(&t[i]), "w" | "x") {
            let v: Vec<&'static str> = t[i..i + n].iter().map(letter_name).collect();
            let show = t[i..i + n].iter().map(|x| x.show.as_str()).collect::<Vec<_>>().join(" ");
            let last = t[i + n - 1].clone();
            t.drain(i + 1..i + n);
            t[i] = Tok { text: v.iter().filter_map(|x| x.chars().next()).collect(), show, arabic: false, ..last };
            out.push((t[i].text.clone(), v));
        }
        i += 1;
    }
    out
}

/// "Saudi Arabia", المملكة العربية السعودية: the name of a state becomes one word.
fn states(t: &mut Vec<Tok>) {
    const LONG: &[(&[&str], &str)] = &[
        (&["kingdom", "of", "saudi"], "saudi"), (&["المملكه", "العربيه", "السعوديه"], "السعوديه"),
        (&["united", "arab", "emirates"], "emirates"), (&["الامارات", "العربيه", "المتحده"], "الامارات"), (&["دوله", "الامارات"], "الامارات"),
        (&["sultanate", "of", "oman"], "oman"), (&["سلطنه", "عمان"], "عمان"), (&["state", "of", "qatar"], "qatar"), (&["دوله", "قطر"], "قطر"),
        (&["state", "of", "kuwait"], "kuwait"), (&["دوله", "الكويت"], "الكويت"), (&["kingdom", "of", "bahrain"], "bahrain"), (&["مملكه", "البحرين"], "البحرين")];
    for (long, one) in LONG {
        while let Some(i) = t.windows(long.len()).position(|w| w.iter().zip(*long).all(|(x, y)| x.text == *y)) {
            let show = t[i..i + long.len()].iter().map(|x| x.show.as_str()).collect::<Vec<_>>().join(" ");
            let last = t.drain(i + 1..i + long.len()).next_back();
            t[i].text = one.to_string();
            t[i].show = show;
            if let Some(l) = last { (t[i].dot, t[i].comma) = (l.dot, l.comma); }
        }
    }
}

/// اوشن begins with the sound of o, ايجل with ee; تش is the English ch.
fn arabic_reading(w: &str) -> String { let w = w.replace("تش", "ش").replace("دج", "ج"); if w.chars().count() > 3 && (w.starts_with("او") || w.starts_with("اي")) { w.chars().skip(1).collect() } else { w } }

/// How an English word sounds when somebody writes it in Arabic letters: Prime برايم, House هاوس, Eagle ايجل, Station ستيشن.
/// `text::sound` reads Arab names in Latin letters, and there an e at the end or "ou" is something else.
fn english(w: &str) -> String {
    let c: Vec<char> = w.chars().collect();
    let vowel = |x: char| matches!(x, 'a' | 'e' | 'i' | 'o' | 'u' | 'y');
    let at = |i: usize| c.get(i).copied().unwrap_or(' ');
    let mut o = String::new();
    let mut i = 0;
    while i < c.len() {
        let rest: String = c[i..].iter().collect();
        // Prime, Times, Store: the e at the end is silent and makes the vowel before it long
        let long = vowel(c[i]) && !vowel(at(i + 1)) && at(i + 1) != ' ' && at(i + 2) == 'e' && (i + 3 == c.len() || i + 4 == c.len() && at(i + 3) == 's');
        const PIECES: &[(&str, &str)] = &[("dge", "j"), ("tech", "tik"), ("tion", "Sn"), ("sion", "Sn"), ("ture", "Sr"), ("tch", "S"), ("sch", "S"), ("igh", "ai"), ("ch", "S"), ("sh", "S"), ("ph", "f"), ("ck", "k"), ("wh", "w"), ("gh", "G"), ("kh", "x"), ("th", "T"),
            ("ou", "au"), ("ow", "au"), ("ea", "i"), ("ee", "i"), ("ai", "i"), ("ay", "i"), ("ei", "i"), ("ey", "i"), ("oa", "u"), ("oo", "u"), ("oy", "ui"), ("oi", "ui"), ("au", "u"), ("aw", "u"), ("ce", "se"), ("ci", "si"), ("cy", "si"), ("qu", "ku"), ("x", "ks"), ("c", "k"), ("o", "u")];
        let (piece, n) = if long { (match c[i] { 'i' | 'y' => "ai", 'a' | 'e' => "i", _ => "u" }, 1) }
            else if let Some((p, s)) = PIECES.iter().find(|x| rest.starts_with(x.0)) { (*s, p.len()) }
            else if rest == "ge" || rest == "ges" { ("j", rest.len()) }
            else if c[i] == 'e' && i > 1 && (i + 1 == c.len() || i + 2 == c.len() && at(i + 1) == 's') { ("", 1) }
            else { ("", 0) };
        if n == 0 { if !o.ends_with(c[i]) { o.push(c[i]); } } else { for x in piece.chars() { if !o.ends_with(x) { o.push(x); } } }
        i += n.max(1);
    }
    o
}

fn letter_bits(w: &str) -> u64 { w.chars().filter(|c| *c != 'ء').fold(0, |b, c| b | 1 << (c as u32 & 63)) }

/// Letters only, all worth the same: 1 = one letter more, less, changed or two swapped.
fn plain_edit(a: &str, b: &str) -> f32 {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    let (n, m) = (a.len(), b.len());
    if n.abs_diff(m) > 1 { return 9.0; }
    let p = a.iter().zip(b).take_while(|x| x.0 == x.1).count();
    let s = a[p..].iter().rev().zip(b[p..].iter().rev()).take_while(|x| x.0 == x.1).count();
    let (x, y) = (n - p - s, m - p - s);
    if x <= 1 && y <= 1 || x == 2 && y == 2 && a[p] == b[p + 1] && a[p + 1] == b[p] { 1.0 } else { 9.0 }
}

/// L.L.C. = LLC, ذ.م.م = ذمم, R.E. = RE
fn join_letters(t: Vec<Tok>) -> Vec<Tok> {
    let mut o: Vec<Tok> = vec![];
    let mut open = false;
    for x in t {
        let one = x.text.chars().count() == 1 && x.text.chars().all(|c| c.is_alphabetic());
        if one && open && o.last().is_some_and(|l| l.arabic == x.arabic && l.bracket == x.bracket && !l.comma) {
            let l = o.last_mut().unwrap();
            l.text.push_str(&x.text);
            l.show.push('.');
            l.show.push_str(&x.show);
            l.dot = x.dot;
            l.comma = x.comma;
        } else { o.push(x); }
        open = one;
    }
    o
}

/// `free`: "Arabia" behind "Saudi" may be missing.
#[derive(Clone, Debug, Default)]
pub struct CWord { pub id: u32, pub ideas: Vec<u16>, slip: bool, country: bool, free: bool, town: Option<u16>, spelled: Vec<&'static str>, read: String, read_bones: String }

#[derive(Clone, Debug, Default)]
pub struct Company {
    pub name: Vec<CWord>,
    pub work: Vec<u16>,
    /// The words of the business one by one, with everything they can mean: "manufacturing" is صناعة and مصنع.
    tasks: Vec<CWord>,
    work_show: String,
    /// 1 = company, 2 = establishment
    form: u8,
    form_show: String,
    group: String,
    with: Option<(u16, String)>,
    world: String,
    pub branch: Option<(u16, String)>,
    /// The branch is only a town at the end, without the word branch, a hyphen or brackets: it can be a part of the trade name.
    place: Option<CWord>,
    number: Option<(String, String)>,
    /// All words without spaces, as sounds, and their consonants: "karguzum" for كارجو زوم and CargoZoom. The third one is read like an Arab name.
    /// First the trade name alone, then with the business.
    cores: [(String, String, String); 2],
    /// First letters of the Latin words, and the words: "adc", "Arabian Dunes Contracting"
    letters: (String, String),
    /// The last word as typed, if it lost its end, and whether nobody knows what it was.
    cut: String,
    half: bool,
}

pub fn company(ws: &mut Words, bz: &Business, s: &str) -> Company { let n = s.trim().chars().count(); company_cut(ws, bz, s, matches!(n, 30 | 35)) }

/// `cut`: the end was cut off by another program, so the last word is only a part of a word.
pub fn company_cut(ws: &mut Words, bz: &Business, s: &str, cut: bool) -> Company {
    // GmbH has a capital in the middle and is still one word
    let mut t = join_letters(text::tokens(&s.replace("GmbH", "gmbh").replace("mbH", "mbh")));
    let spelled = spelled_letters(&mut t);
    // Bawabat Al Shamal is بوابة الشمال: before "Al" people write the t that they hear
    for i in 1..t.len() { if matches!(t[i].text.as_str(), "al" | "el") && t[i - 1].text.len() >= 5 && t[i - 1].text.ends_with("at") && !ws.lex.known(&t[i - 1].text, false) && bz.find(&t[i - 1].text, false).is_none() { t[i - 1].text.pop(); } }
    let mut c = Company::default();
    // "RED LION TRADING AND CONTRACTI": the last word is only a part. Can it be exactly one word of business or law?
    if cut && t.len() >= 3 && !t.iter().any(|x| x.bracket) {
        let x = t.last_mut().unwrap();
        let k = x.text.clone();
        let n = k.chars().count();
        if !x.dot && bz.find(&k, x.arabic).is_none() && !ws.lex.known(&k, x.arabic) {
            let map = if x.arabic { &bz.arabic } else { &bz.latin };
            let root = if x.arabic { bare(k.strip_prefix("لل").unwrap_or(&k)).to_string() } else { k.clone() };
            let mut v: Vec<(u16, &String)> = map.iter().filter(|(w, _)| n >= 3 && w.starts_with(&root)).flat_map(|(w, v)| v.iter().map(move |i| (*i, w))).filter(|(i, _)| matches!(bz.kinds[*i as usize], 'a' | 'k' | 'e' | 'x')).collect();
            v.sort_unstable();
            let one = v.first().filter(|f| v.iter().all(|x| x.0 == f.0)).map(|f| f.1.clone());
            c.cut = x.show.clone();
            match one { Some(w) => { x.text = w; } None => if n <= 2 { t.pop(); } else { c.half = true; } }
        } else { c.cut = String::new(); }
    }
    let legal = |x: &Tok| bz.latin.get(&x.text).is_some_and(|v| v.iter().any(|i| matches!(bz.kinds[*i as usize], 'k' | 'e' | 'x')));
    let latin: Vec<&Tok> = t.iter().filter(|x| !x.arabic && x.text != "&" && x.text.len() > 1 && !matches!(x.text.as_str(), "al" | "el" | "and" | "of" | "the" | "for") && !legal(x)).collect();
    if latin.len() >= 2 { c.letters = (latin.iter().filter_map(|x| x.text.chars().next()).collect(), latin.iter().map(|x| x.show.as_str()).collect::<Vec<_>>().join(" ")); }
    t.retain(|x| x.text != "&");
    states(&mut t);
    // "ذات مسؤولية محدودة" is one legal form. Alone, these words mean nothing.
    // branch: "Jeddah Branch", "فرع جدة", "(Jeddah)", "- Jeddah"
    let is_branch = |x: &Tok| matches!(x.text.as_str(), "branch" | "br" | "فرع");
    if let Some(i) = t.iter().position(is_branch) {
        let after: Vec<Tok> = t[i + 1..].to_vec();
        let mut done = false;
        for k in (1..=after.len().min(3)).rev() {
            if let Some((town, n)) = bz.town_at_end(&after[..k]) { if n == k {
                c.branch = Some((town, after[..k].iter().map(|x| x.show.clone()).collect::<Vec<_>>().join(" ")));
                t.drain(i..=i + k);
                done = true;
                break;
            } }
        }
        if !done {
            if let Some((town, n)) = bz.town_at_end(&t[..i]) {
                c.branch = Some((town, t[i - n..i].iter().map(|x| x.show.clone()).collect::<Vec<_>>().join(" ")));
                t.drain(i - n..=i);
            } else { t.remove(i); }
        }
    } else if t.len() >= 3 {
        let end = t.iter().position(|x| x.bracket).filter(|i| *i > 0).map_or(t.len(), |i| t[i..].iter().take_while(|x| x.bracket).count() + i);
        if let Some((town, n)) = bz.town_at_end(&t[..end]) {
            if end - n >= 2 {
                if !t[end - n - 1].joined && !t[end - n].bracket {
                    let x = &t[end - n];
                    let base = if n == 1 { if x.arabic { bare(&x.text).to_string() } else { x.text.clone() } } else { t[end - n..end].iter().map(|x| x.text.as_str()).collect() };
                    c.place = Some(CWord { id: ws.get(&base, Part::Plain, x.arabic, &x.show), ideas: bz.find(&x.text, x.arabic).filter(|_| n == 1).cloned().unwrap_or_default(), town: Some(town), ..CWord::default() });
                }
                c.branch = Some((town, t[end - n..end].iter().map(|x| x.show.clone()).collect::<Vec<_>>().join(" ")));
                t.drain(end - n..end);
            }
        }
    }
    // a number at the end
    if t.len() >= 2 {
        if let Some(i) = t.iter().rposition(|x| x.text.chars().all(|c| c.is_ascii_digit())) {
            if i > 0 { let x = t.remove(i); c.number = Some((x.text.trim_start_matches('0').to_string(), x.show)); }
        }
    }
    let words = parse::build(ws, &t, true);
    let mut work_words: Vec<String> = vec![];
    let mut core: Vec<(bool, String, String)> = vec![];
    let mut rest: Vec<(CWord, String)> = vec![];
    for w in words {
        let single = w.tok == w.to || !w.apart;
        let tok = &t[w.to as usize];
        let abbreviated = tok.dot;
        let mut ideas: Vec<u16> = vec![];
        let mut slip = false;
        if single {
            if let Some(v) = bz.find(&tok.text, tok.arabic) { ideas = v.clone(); }
            else if abbreviated && !tok.arabic && tok.text.len() >= 3 {
                // "Contr.": the beginning of exactly one business word
                let mut v: Vec<u16> = bz.latin.iter().filter(|(k, _)| k.starts_with(&tok.text)).flat_map(|x| x.1.clone()).filter(|x| bz.kinds[*x as usize] == 'a').collect();
                v.sort_unstable();
                v.dedup();
                if v.len() == 1 { ideas = v; }
            }
            if ideas.is_empty() && !ws.w(w.id).known() {
                if let Some(v) = bz.find_slip(&tok.text, tok.arabic) { ideas = v; slip = true; }
            }
        }
        if !tok.arabic && (tok.text == "re" || tok.text == "real") { continue; } // real estate: "estate" says it
        let kind = |k: char| ideas.iter().any(|x| bz.kinds[*x as usize] == k);
        let show = tok.show.clone();
        // a word can be a business and a trade name (Golden Light, Lights). The business wins only for business words.
        if kind('x') { continue; }
        // a corporation can be a company or a مؤسسة
        if kind('k') && kind('e') { continue; }
        if kind('k') { if c.form == 0 { c.form = 1; c.form_show = show; } continue; }
        if kind('e') { c.form = 2; c.form_show = show; continue; }
        if kind('g') { c.group = show; continue; }
        if kind('i') { c.world = show; continue; }
        if kind('y') { c.with = Some((ideas[0], show)); continue; }
        if kind('b') { continue; }
        let x = ws.w(w.id);
        core.push((true, if x.arabic { arabic_reading(&x.plain) } else { english(&x.plain) }, x.key.clone()));
        if kind('a') && !w.article_of_name(ws) {
            for x in &ideas { if bz.kinds[*x as usize] == 'a' && !c.work.contains(x) { c.work.push(*x); } }
            core.last_mut().unwrap().0 = false;
            c.tasks.push(CWord { id: w.id, ideas, slip, ..CWord::default() });
            work_words.push(show);
            continue;
        }
        let country = kind('c');
        ideas.retain(|x| matches!(bz.kinds[*x as usize], 'w' | 'c'));
        let free = matches!(tok.text.as_str(), "arabia" | "arabian") && w.to > 0 && t[w.to as usize - 1].text == "saudi";
        rest.push((CWord { id: w.id, ideas, slip, country, free, town: None, spelled: spelled.iter().find(|x| x.0 == tok.text).map(|x| x.1.clone()).unwrap_or_default(), ..CWord::default() }, show));
    }
    // the only word of a name is no slip of a business word
    if rest.is_empty() && c.tasks.len() == 1 && c.tasks[0].slip {
        rest.push((CWord { id: c.tasks.remove(0).id, ..CWord::default() }, work_words.remove(0)));
        c.work.clear();
        core.iter_mut().for_each(|x| x.0 = true);
    }
    // "R.E. Dev." has only "re" left of "real estate"
    if t.iter().any(|x| x.text == "re") {
        if let Some(v) = bz.latin.get("estate").filter(|v| !v.iter().any(|x| c.work.contains(x))) {
            c.work.extend(v);
            c.tasks.push(CWord { id: ws.get("estate", Part::Plain, false, "R.E."), ideas: v.clone(), ..CWord::default() });
            work_words.insert(0, "R.E.".into());
        }
    }
    // "General Trading": general says nothing beside a business
    if !c.work.is_empty() && rest.len() > 1 {
        if let Some(v) = bz.latin.get("general") { rest.retain(|x| !x.0.ideas.iter().any(|i| v.contains(i))); }
    }
    for x in &mut rest {
        let show = x.1.clone();
        let w = ws.w(x.0.id);
        if x.0.ideas.is_empty() && !w.known() { let k = if w.arabic { bare(&w.plain).to_string() } else { w.plain.clone() }; if let Some(t) = bz.towns[!w.arabic as usize].get(&k) { x.0.ideas.push(TOWN + t); } }
        let _ = show;
        let k = if w.arabic { bare(&w.plain).to_string() } else { w.plain.clone() };
        x.0.town = bz.towns[!w.arabic as usize].get(&k).copied();
    }
    // "Logistics Services" is Logistics
    if c.work.len() > 1 { if let Some(v) = bz.latin.get("services") { c.work.retain(|x| !v.contains(x)); c.tasks.retain(|t| !t.ideas.iter().any(|x| v.contains(x))); } }
    c.cores = [false, true].map(|all| { let v = || core.iter().filter(|x| all || x.0); let x: String = v().map(|x| x.1.as_str()).collect(); (x.clone(), sound::skeleton(&x), v().map(|x| x.2.as_str()).collect()) });
    c.work.sort_unstable();
    c.work_show = work_words.join(" ");
    c.name = rest.into_iter().map(|x| x.0).collect();
    for x in c.name.iter_mut().chain(&mut c.tasks) {
        let w = ws.w(x.id);
        x.read = if w.arabic { arabic_reading(&w.key) } else { english(&w.plain) };
        x.read_bones = sound::skeleton(&x.read);
    }
    c
}

impl parse::PWord {
    /// A word such as "Ghaz" stays a business even with an article, but Abd..., ...al-Din never is one.
    fn article_of_name(&self, _ws: &Words) -> bool { self.apart && self.tok != self.to && !self.article }
}

fn word(ws: &mut Words, a: &CWord, b: &CWord) -> (Rel, bool) {
    if a.id == b.id { return (Rel::Same { spelled: false }, false); }
    for (x, y) in [(a, b), (b, a)] {
        let w = ws.w(y.id);
        if !x.spelled.is_empty() && !w.arabic && w.plain.len() == x.spelled.len() && x.spelled.iter().zip(w.plain.chars()).all(|(l, c)| l.contains(c)) { return (Rel::Same { spelled: true }, false); }
    }
    if a.ideas.iter().any(|x| b.ideas.contains(x)) {
        let same = ws.w(a.id).arabic == ws.w(b.id).arabic;
        // نخلة مصر and النخلة المصرية are two companies, but nobody can see that in "Egypt" and المصرية
        if same && a.country && b.country && !a.slip && !b.slip {
            let stem = |i: u32| ws.w(i).plain.trim_end_matches('ه').to_string();
            if stem(a.id) != stem(b.id) { return (Rel::Maybe, false); }
        }
        return (if a.slip || b.slip { Rel::Typo } else { Rel::Same { spelled: a.id != b.id } }, !same);
    }
    let mut r = ws.rel(a.id, b.id);
    if matches!(r, Rel::Maybe | Rel::Diff { .. }) && a.read_bones == b.read_bones && !a.country && !b.country {
        let (p, q) = (ws.w(a.id), ws.w(b.id));
        if p.arabic != q.arabic && !p.arab() && !q.arab() && !(p.known() && q.known()) {
            let (x, y) = if p.arabic { (&a.read, &b.read) } else { (&b.read, &a.read) };
            if x.chars().count().min(y.chars().count()) >= 3 && sound::cross(x, y) <= 0.3 { r = Rel::Same { spelled: true }; }
        }
    }
    if !a.ideas.is_empty() && !b.ideas.is_empty() {
        // two known words with two meanings: only the very same name can save them (Fahd, فهد)
        return (if matches!(r, Rel::Same { .. }) { r } else { Rel::Diff { near: false } }, false);
    }
    // a word with a meaning against an unknown word: written by sound?
    if (a.ideas.is_empty() != b.ideas.is_empty()) && ws.w(a.id).arabic == ws.w(b.id).arabic && !matches!(r, Rel::Same { .. }) && !(a.slip || b.slip) {
        return (if r.differs() { r } else { Rel::Maybe }, false);
    }
    (r, false)
}

pub fn companies(ws: &mut Words, a: &Company, b: &Company, want: bool) -> Answer {
    let mut r = Answer { dec: Dec::Same, score: 1.0, facts: vec![], agree: vec![], missing: 0, own: false };
    let show = |ws: &Words, w: &CWord| ws.w(w.id).show.clone();
    let (n, m) = (a.name.len(), b.name.len());
    let mut different = false;
    let mut ask = false;

    // the trade name: the best partner for each word, in any order (White Wing, الجناح الأبيض)
    let mut used = vec![false; m];
    let mut left: Vec<usize> = vec![];
    let mut moved = false;
    let mut slips = 0;
    let mut translated: Vec<(u32, u32)> = vec![];
    let rank = |x: Rel| match x { Rel::Same { .. } => 5, Rel::Typo | Rel::Nick => 4, Rel::Initial => 3, Rel::Maybe => 2, _ => 0 };
    let mut all: Vec<(i32, usize, usize, Rel, bool)> = vec![];
    for i in 0..n {
        for j in 0..m {
            let (x, t) = word(ws, &a.name[i], &b.name[j]);
            if rank(x) > 0 { all.push((-(rank(x) * 2 + (i == j) as i32), i, j, x, t)); }
        }
    }
    // the closest pair of words first; the same order for (a, b) and (b, a)
    for (c, o, swap) in [(a, b, false), (b, a, true)] {
        if !c.half || c.name.is_empty() { continue; }
        let i = c.name.len() - 1;
        for j in 0..o.name.len() { if ws.is_cut(c.name[i].id, o.name[j].id) { let (i, j) = if swap { (j, i) } else { (i, j) }; all.push((-5, i, j, Rel::Cut, false)); } }
    }
    all.sort_by_key(|p| (p.0, p.1.min(p.2), p.1.max(p.2)));
    let mut taken = vec![false; n];
    for (_, i, j, x, t) in all {
        if taken[i] || used[j] { continue; }
        taken[i] = true;
        used[j] = true;
        if i != j && !t { moved = true; }
        if x == Rel::Typo { slips += 1; }
        if t { translated.push((a.name[i].id, b.name[j].id)); }
        if matches!(x, Rel::Maybe | Rel::Initial) { ask = true; }
        if want {
            let code = match x { Rel::Maybe => "maybe", Rel::Typo => "typo", Rel::Initial => "initial", _ => "" };
            if !code.is_empty() { r.facts.push(Fact::new(code).words(&show(ws, &a.name[i]), &show(ws, &b.name[j]))); }
        }
        r.agree.push((a.name[i].id, b.name[j].id, 3, x));
    }
    // the business: a word fits if one of its meanings fits
    let open = |x: &Company, y: &Company| -> Vec<usize> { (0..x.tasks.len()).filter(|i| !y.tasks.iter().any(|t| t.ideas.iter().any(|w| y.work.contains(w) && x.work.contains(w) && x.tasks[*i].ideas.contains(w)))).collect() };
    let (mut work_a, mut work_b) = if a.work == b.work { (vec![], vec![]) } else { (open(a, b), open(b, a)) };
    // شركة الإنتاج and Al Intaj: a business word on one side is the trade name on the other side, written by sound
    for (names, done, tasks, rest, swap) in [(&a.name, &mut taken, &b.tasks, &mut work_b, false), (&b.name, &mut used, &a.tasks, &mut work_a, true)] {
        for i in 0..names.len() {
            if done[i] || rest.is_empty() { continue; }
            let Some(k) = rest.iter().position(|k| matches!(word(ws, &names[i], &tasks[*k]).0, Rel::Same { .. })) else { continue };
            let t = &tasks[rest.remove(k)];
            done[i] = true;
            r.agree.push(if swap { (t.id, names[i].id, 3, Rel::Same { spelled: true }) } else { (names[i].id, t.id, 3, Rel::Same { spelled: true }) });
        }
    }
    // شركة حرير الدوحة and Doha Silk: a town at the end on one side, in front on the other side
    let mut place = false;
    for (x, y, done, swap) in [(a, b, &mut used, false), (b, a, &mut taken, true)] {
        let (Some(p), None) = (&x.place, &y.branch) else { continue };
        let Some(j) = (0..y.name.len()).find(|j| !done[*j] && (y.name[*j].town == p.town || y.name[*j].ideas.iter().any(|w| p.ideas.contains(w)))) else { continue };
        done[j] = true;
        place = true;
        r.agree.push(if swap { (y.name[j].id, p.id, 3, Rel::Same { spelled: true }) } else { (p.id, y.name[j].id, 3, Rel::Same { spelled: true }) });
    }
    if let (Some(p), Some(q)) = (&a.place, &b.place) { if n == 0 && m == 0 && p.town == q.town { r.agree.push((p.id, q.id, 3, Rel::Same { spelled: p.id != q.id })); } }
    left.extend((0..n).filter(|i| !taken[*i] && !a.name[*i].free));
    let right: Vec<usize> = (0..m).filter(|j| !used[*j] && !b.name[*j].free).collect();
    let mut whole = false;
    // كارجو زوم and CargoZoom, ستون بريدج and Stonebridge: written by sound, but the spaces are not in the same places.
    // Two known names decide by the list and never like this.
    if (!left.is_empty() || !right.is_empty() || !work_a.is_empty() || !work_b.is_empty()) && n > 0 && m > 0 && ws.w(a.name[0].id).arabic != ws.w(b.name[0].id).arabic {
        let (x, y) = if ws.w(a.name[0].id).arabic { (a, b) } else { (b, a) };
        let all = !(work_a.is_empty() && work_b.is_empty()) as usize;
        let ((x, x_bones, x_plain), (y, y_bones, y_plain)) = (&x.cores[all], &y.cores[all]);
        let known = |ws: &Words, c: &Company, v: &[usize]| v.iter().any(|i| ws.w(c.name[*i].id).arab());
        let k = x.chars().count().min(y.chars().count());
        // a word of vowels only (AI) would be lost in the sounds
        let heard = |c: &Company, v: &[usize], w: &[usize]| v.iter().map(|i| &c.name[*i]).chain(w.iter().map(|i| &c.tasks[*i])).all(|x| !x.read_bones.is_empty());
        if x_bones == y_bones && k >= 4 && heard(a, &left, &work_a) && heard(b, &right, &work_b) && !(known(ws, a, &left) && known(ws, b, &right)) && sound::cross(x, y).min(sound::cross(x_plain, y_plain)) <= (0.07 * k as f32).min(0.8) {
            whole = true;
            work_a.clear();
            work_b.clear();
        }
    }
    // ADC Contracting and Arabian Dunes Contracting
    let short = |ws: &Words, c: &Company, v: &[usize], o: &Company| match v {
        [i] => { let w = ws.w(c.name[*i].id); (!w.arabic && (2..=6).contains(&w.plain.len()) && o.letters.0.len() >= w.plain.len() && o.letters.0.starts_with(&w.plain)).then(|| w.show.clone()) }
        _ => None,
    };
    let letters = short(ws, a, &left, b).map(|x| (x, b.letters.1.clone())).or_else(|| short(ws, b, &right, a).map(|x| (x, a.letters.1.clone())));
    if !left.is_empty() || !right.is_empty() {
        // Smart Phone = SmartPhone
        let one = |ws: &Words, v: &[CWord]| v.iter().map(|x| ws.w(x.id).plain.clone()).collect::<String>();
        whole = whole || n > 0 && m > 0 && ws.w(a.name[0].id).arabic == ws.w(b.name[0].id).arabic && one(ws, &a.name) == one(ws, &b.name);
        if whole { left.clear(); ask = false; slips = 0; }
        else if let Some((x, y)) = &letters {
            ask = true;
            if want { r.facts.push(Fact::new("letters").words(x, y)); }
        }
        else if !left.is_empty() && !right.is_empty() && {
            // Our word list ends somewhere. "Humming Tree" and a word that we cannot translate: ask, do not say "different".
            // Two words are proven different only if we know the meaning of both, or if the Latin one is an Arab name:
            // that would be written by sound, and the sounds were compared already.
            let strange = |w: &CWord| w.ideas.is_empty() && !ws.w(w.id).known();
            let gap = |x: &CWord, y: &CWord| {
                let (p, q) = (ws.w(x.id), ws.w(y.id));
                let la = if p.arabic { y } else { x };
                p.arabic != q.arabic && (x.ideas.is_empty() || y.ideas.is_empty()) && !(la.ideas.is_empty() && ws.w(la.id).known() && ws.w(la.id).arab())
            };
            let near = !r.agree.is_empty() || a.name.iter().all(strange) || b.name.iter().all(strange);
            // every word of the shorter side needs a word that it could mean
            let open = (left.len() > right.len() || left.iter().all(|i| right.iter().any(|j| gap(&a.name[*i], &b.name[*j]))))
                && (right.len() > left.len() || right.iter().all(|j| left.iter().any(|i| gap(&a.name[*i], &b.name[*j]))));
            open && (near || left.len() == right.len() && left.iter().zip(&right).all(|(i, j)| strange(&a.name[*i]) && strange(&b.name[*j])))
        } {
            ask = true;
            if want { r.facts.push(Fact::new("no_translation").words(&show(ws, &a.name[left[0]]), &show(ws, &b.name[right[0]]))); }
        } else if !left.is_empty() && !right.is_empty() || r.agree.is_empty() && n > 0 && m > 0 {
            different = true;
            if want { if let (Some(i), Some(j)) = (left.first(), right.first()) { r.facts.push(Fact::new("different").words(&show(ws, &a.name[*i]), &show(ws, &b.name[*j]))); } }
        } else {
            ask = true;
            r.missing = (left.len() + right.len()) as u8;
            if want {
                let (w, l) = if let Some(i) = left.first() { (show(ws, &a.name[*i]), 'b') } else { (show(ws, &b.name[right[0]]), 'a') };
                r.facts.push(Fact::new("word_missing").words(&w, "").list(l));
            }
        }
    }
    r.own = !different && !r.agree.is_empty() || whole;
    // Ahmed Hassan and Hassan Ahmed
    if moved && !different && n >= 2 && a.name.iter().chain(&b.name).all(|x| ws.w(x.id).arab()) {
        ask = true;
        if want { r.facts.push(Fact::new("order_unsure")); }
    }
    if slips > 0 && r.agree.len() < 2 { ask = true; }
    // Only general words: "International Sweets and Coffee Company", "Group 718". Three of them, the same on both sides, are a name.
    let general = |c: &Company| c.tasks.len() + 2 * c.number.is_some() as usize + !c.world.is_empty() as usize + !c.group.is_empty() as usize;
    let only_general = n == 0 && m == 0 && a.with.is_none() && b.with.is_none() && work_a.is_empty() && work_b.is_empty() && general(a) >= 3 && general(b) >= 3;
    if (n == 0 || m == 0) && r.agree.is_empty() && !only_general { ask = true; if want { r.facts.push(Fact::new("short")); } }

    // the business
    if !work_a.is_empty() || !work_b.is_empty() {
        let (x, y) = (!work_a.is_empty(), !work_b.is_empty());
        if x && y { different = true; if want { r.facts.push(Fact::new("activity").words(&a.work_show, &b.work_show)); } }
        else { ask = true; if want { r.facts.push(Fact::new("activity_missing").words(if x { &a.work_show } else { &b.work_show }, "").list(if x { 'b' } else { 'a' })); } }
    }
    match (&a.branch, &b.branch) {
        (Some(x), Some(y)) if x.0 != y.0 => { different = true; if want { r.facts.push(Fact::new("branch").words(&x.1, &y.1)); } }
        _ if place => {}
        (Some(x), None) => { ask = true; if want { r.facts.push(Fact::new("branch_missing").words(&x.1, "").list('b')); } }
        (None, Some(x)) => { ask = true; if want { r.facts.push(Fact::new("branch_missing").words(&x.1, "").list('a')); } }
        _ => {}
    }
    match (&a.number, &b.number) {
        (Some(x), Some(y)) if x.0 != y.0 => { different = true; if want { r.facts.push(Fact::new("number").words(&x.1, &y.1)); } }
        (Some(x), None) => { ask = true; if want { r.facts.push(Fact::new("number_missing").words(&x.1, "").list('b')); } }
        (None, Some(x)) => { ask = true; if want { r.facts.push(Fact::new("number_missing").words(&x.1, "").list('a')); } }
        _ => {}
    }
    if a.form != b.form && a.form + b.form == 3 { ask = true; if want { r.facts.push(Fact::new("form").words(&a.form_show, &b.form_show)); } }
    if a.with.as_ref().map(|x| x.0) != b.with.as_ref().map(|x| x.0) {
        ask = true;
        if want { r.facts.push(Fact::new("partners").words(a.with.as_ref().or(b.with.as_ref()).map_or("", |x| &x.1), "")); }
    }
    for (x, y) in [(&a.group, &b.group), (&a.world, &b.world)] {
        if x.is_empty() != y.is_empty() { ask = true; if want { r.facts.push(Fact::new("partners").words(x, y)); } }
    }
    if want && !different { if let Some(w) = [&a.cut, &b.cut].into_iter().find(|w| !w.is_empty()) { r.facts.push(Fact::new("cut").words(w, "")); } }
    r.dec = if different { Dec::Different } else if ask { Dec::Ask } else { Dec::Same };
    let total = n.max(m).max(1) as f32;
    let good = r.agree.iter().filter(|x| x.3.strong()).count() as f32 / total;
    r.score = match r.dec { Dec::Same => 0.9 + 0.1 * good - 0.05 * slips as f32, Dec::Ask => 0.4 + 0.45 * good, Dec::Different => 0.3 * good };
    if want && r.dec != Dec::Different {
        if r.dec == Dec::Same { r.facts.insert(0, Fact::new("all_agree")); }
        for (x, y) in translated.iter().take(2) { let (p, q) = (ws.w(*x).show.clone(), ws.w(*y).show.clone()); r.facts.push(Fact::new("translated").words(&p, &q)); }
        if a.form == b.form && a.form == 1 && text::sound(&a.form_show) != text::sound(&b.form_show) { r.facts.push(Fact::new("legal_ignored")); }
    }
    r
}

