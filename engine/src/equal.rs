//! Do two cells say the same, only written in another way? true, false, or "nobody can know".
//! A wrong "different" would be shown to a person as a fault in the list, so every doubt is None.

use crate::codes;
use crate::lists;
use crate::reason::Dec;
use crate::sound;
use crate::text;
use crate::words::{plain_arabic, Map};
use crate::{Engine, Kind};

/// Saudi = سعودي, Sales = المبيعات
pub struct Terms { at: Map<String, u16> }

fn bare(w: &str) -> &str { w.strip_prefix("ال").filter(|x| x.chars().count() >= 2).unwrap_or(w) }
fn norm(s: &str) -> String { text::tokens(s).iter().map(|t| if t.arabic { bare(&t.text).to_string() } else { t.text.clone() }).collect::<Vec<_>>().join(" ") }

impl Terms {
    pub fn load() -> Terms {
        let mut at = Map::default();
        for (i, line) in include_str!("../data/terms.txt").lines().filter(|l| !l.starts_with('#')).enumerate() {
            let Some((l, r)) = line.split_once('=') else { continue };
            for x in l.split_whitespace() { at.insert(x.split('_').map(|p| bare(&plain_arabic(p)).to_string()).collect::<Vec<_>>().join(" "), i as u16); }
            for x in r.split_whitespace() { at.insert(x.replace('_', " "), i as u16); }
        }
        Terms { at }
    }
    fn get(&self, s: &str) -> Option<u16> { self.at.get(&norm(s)).copied() }
}

/// 0 = no letters, 1 = Arabic, 2 = other letters, 3 = both
fn script(s: &str) -> u8 { s.chars().fold(0, |v, c| if text::arabic_letter(c).is_some() || ('\u{FE80}'..'\u{FEFD}').contains(&c) { v | 1 } else if c.is_alphabetic() { v | 2 } else { v }) }

fn words(e: &Engine, a: &str, b: &str) -> Option<bool> {
    let (x, y) = (norm(a), norm(b));
    if x == y || x.replace(' ', "") == y.replace(' ', "") { return if x.is_empty() { (a.trim() == b.trim()).then_some(true) } else { Some(true) }; }
    if let (Some(p), Some(q)) = (e.terms.get(a), e.terms.get(b)) { return Some(p == q); }
    match (script(a), script(b)) { (1, 1) | (2, 2) => Some(false), (0, _) | (_, 0) if script(a) != 3 && script(b) != 3 => Some(false), (3, _) | (_, 3) => None, _ => None }
}

fn town(e: &Engine, a: &str, b: &str) -> Option<bool> {
    let (x, y) = (norm(a), norm(b));
    if x == y || x.replace(' ', "") == y.replace(' ', "") { return Some(true); }
    match (e.business.town(a), e.business.town(b)) {
        (Some(p), Some(q)) => return Some(p == q),
        (None, None) | (Some(_), None) | (None, Some(_)) => {}
    }
    let (p, q) = (script(a), script(b));
    let (jx, jy) = (x.replace(' ', ""), y.replace(' ', ""));
    match (p, q) {
        // a slip or another spelling of a town that we do not know is no difference
        (2, 2) => if sound::latin(&text::sound(&jx), &text::sound(&jy)) <= 1.0 { None } else { Some(false) },
        (1, 1) => if sound::arabic(&jx, &jy) <= 1.0 { None } else { Some(false) },
        (1, 2) | (2, 1) => {
            let (ar, la) = if p == 1 { (jx, jy) } else { (jy, jx) };
            let la = la.strip_prefix("al").filter(|x| x.len() >= 3).unwrap_or(&la);
            if sound::cross(&ar, &text::sound(la)) <= 0.3 { Some(true) } else { None }
        }
        _ => None,
    }
}

const MONTHS: [&[&str]; 12] = [
    &["jan", "january", "يناير", "كانون الثاني"], &["feb", "february", "فبراير", "شباط"], &["mar", "march", "مارس", "اذار"], &["apr", "april", "ابريل", "نيسان"],
    &["may", "مايو", "ايار"], &["jun", "june", "يونيو", "حزيران"], &["jul", "july", "يوليو", "تموز"], &["aug", "august", "اغسطس", "اب"],
    &["sep", "sept", "september", "سبتمبر", "ايلول"], &["oct", "october", "اكتوبر", "تشرين الاول"], &["nov", "november", "نوفمبر", "تشرين الثاني"], &["dec", "december", "ديسمبر", "كانون الاول"]];

/// 5 Jan 2026 and ٥ يناير ٢٠٢٦ become 5/1/2026.
pub fn date(s: &str) -> Option<[u32; 2]> {
    let t: Vec<String> = text::tokens(s).into_iter().flat_map(|t| {
        // 5Jan2026
        let mut v: Vec<String> = vec![String::new()];
        for c in t.text.chars() { let d = c.is_ascii_digit(); if v.last().unwrap().chars().last().is_some_and(|l| l.is_ascii_digit() != d) { v.push(String::new()); } v.last_mut().unwrap().push(c); }
        v
    }).collect();
    if t.len() >= 3 { for (m, names) in MONTHS.iter().enumerate() { for n in *names {
        let k = n.split(' ').count();
        if let Some(i) = (0..=t.len() - k).find(|i| t[*i..i + k].join(" ") == *n) {
            let num: Vec<&String> = t[..i].iter().chain(&t[i + k..]).filter(|x| x.chars().all(|c| c.is_ascii_digit())).collect();
            if num.len() < 2 { return None; }
            let (p, q) = (num[0], num[1]);
            let (y, d) = if p.len() == 4 { (p, q) } else { (q, p) };
            let r = lists::date_key(&format!("{d}/{}/{y}", m + 1))?;
            return Some([r[0], 0]);
        }
    } } }
    // 20260105
    let d: String = s.trim().chars().filter_map(text::digit).collect();
    if d.len() == 8 && s.trim().chars().count() == 8 { return lists::date_key(&format!("{}/{}/{}", &d[..4], &d[4..6], &d[6..])); }
    lists::date_key(s)
}

pub fn equal(e: &mut Engine, kind: &str, a: &str, b: &str) -> Option<bool> {
    let (a, b) = (a.trim(), b.trim());
    if a == b { return Some(true); }
    if a.is_empty() || b.is_empty() { return None; }
    match kind {
        "town" | "city" => town(e, a, b),
        "amount" => match (lists::amount(a), lists::amount(b)) {
            (Some(x), Some(y)) => {
                let same = (x - y).abs() < 0.005;
                // 1.234 is one and a bit, or one thousand
                let thousand = |s: &str| (s.matches('.').count() == 1 && !s.contains(',')).then(|| lists::amount(&s.replace('.', ","))).flatten();
                Some(same || thousand(a).is_some_and(|x| (x - y).abs() < 0.005 && y >= 1000.0) || thousand(b).is_some_and(|y| (x - y).abs() < 0.005 && x >= 1000.0))
            }
            _ => words(e, a, b),
        },
        "date" => match (date(a), date(b)) {
            (Some(x), Some(y)) => {
                // 1447 and 2026 are two calendars
                let old = |d: &[u32; 2]| { let y = d[0].max(d[1]) / 10000; (1300..1600).contains(&y) };
                if old(&x) != old(&y) { return None; }
                Some(x.iter().any(|d| *d != 0 && y.contains(d)))
            }
            _ => words(e, a, b).filter(|x| *x),
        },
        "iban" | "number" | "code" | "id" => {
            let (x, y) = (codes::code(a), codes::code(b));
            match codes::compare(&x, &y) {
                Some(codes::How::Same) => Some(true),
                // Excel takes zeros away: for a bank or ID number that is no difference
                Some(codes::How::Zeros) => if kind == "code" { None } else { Some(true) },
                Some(codes::How::Marks) => None,
                _ => if x.bare.is_empty() || y.bare.is_empty() { None } else { Some(false) },
            }
        }
        "phone" | "mobile" => match (lists::phone(a), lists::phone(b)) { (Some(x), Some(y)) => Some(x == y), _ => None },
        "email" => Some(a.to_lowercase() == b.to_lowercase()),
        "name" | "father" | "grandfather" | "family" | "name2" | "person" | "company" => {
            if norm(a) == norm(b) { return Some(true); }
            let k = if kind == "company" || kind != "person" && (e.business.looks_like_company(a) || e.business.looks_like_company(b)) { Kind::Company } else { Kind::Person };
            match e.pair(k, a, b).dec { Dec::Same => Some(true), Dec::Different => Some(false), Dec::Ask => None }
        }
        _ => {
            // a column without a kind can still hold amounts or dates
            if let (Some(x), Some(y)) = (lists::amount(a), lists::amount(b)) { if !zero_front(a) && !zero_front(b) { return Some((x - y).abs() < 0.005); } }
            words(e, a, b)
        }
    }
}
fn zero_front(s: &str) -> bool { let c: Vec<char> = s.chars().filter_map(text::digit).collect(); c.len() > 1 && c[0] == '0' && !s.contains(['.', '٫']) }
