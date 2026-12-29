//! Two whole lists.
//!
//! 1. Find rows that share two words, or a phone number. All others are never compared.
//! 2. Compare each such pair with the rules for two names.
//! 3. Ask: how many strangers would fit as well by chance? This comes from how often each word stands in the two lists.
//!    With it, each pair gets a chance p. Same needs the rules AND p >= 0.9, because a wrong "same" costs as much as ten questions.
//! 4. Every row gets at most one partner.

use crate::company::{self, Company};
use crate::parse::{self, Person};
use crate::person::{self, Answer};
use crate::reason::{Dec, Fact};
use crate::text;
use crate::codes::{self, KEYS};
use crate::words::{hash, Fast, Map, Rel};
use crate::{Engine, Kind};
use std::hash::Hasher;

pub const SURE: f64 = 0.9;
/// Two lists that somebody compares belong together, so a row that fits is more often the partner than a stranger.
/// The value was checked with lists of invented people whose partners are known (tools/own_lists.sh).
const PARTNER: f64 = 3.0;
/// The person said "the same" last time.
const DECIDED: f64 = 1e30;
/// Proposals for one row.
pub const PROPOSALS: usize = 3;
/// How common a name is among the people of the table weighs as much as so many hundred names in the lists.
const WORLD: f64 = 20.0;
/// A single word leads to other rows only if at most so many rows have it.
const RARE: usize = 8;
/// So many fitting rows are listed with a question.
pub const FITS: usize = 12;
/// At most one question for so many rows of the longer list. Nobody answers 1,500 questions.
/// The other doubtful rows are marked `later`: they go to a sheet "not sure" that nobody has to answer.
pub const ROWS_FOR_ONE_QUESTION: usize = 20;
/// Short lists may ask at least so many.
pub const QUESTIONS_AT_LEAST: usize = 10;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Role { Name, Father, Grandfather, Family, Name2, Town, Phone, Id, Iban, Code, Amount, Date, Email, Other }

impl Role {
    pub fn text(self) -> &'static str {
        match self { Role::Name => "name", Role::Father => "father", Role::Grandfather => "grandfather", Role::Family => "family", Role::Name2 => "name2", Role::Iban => "iban", Role::Code => "code", Role::Amount => "amount", Role::Town => "town", Role::Phone => "phone", Role::Id => "number", Role::Date => "date", Role::Email => "email", Role::Other => "other" }
    }
    pub fn from(s: &str) -> Role {
        match s { "name" | "first" => Role::Name, "father" => Role::Father, "grandfather" => Role::Grandfather, "family" | "last" => Role::Family, "name2" => Role::Name2, "iban" => Role::Iban, "code" => Role::Code, "amount" => Role::Amount, "town" | "city" => Role::Town, "phone" | "mobile" => Role::Phone, "number" | "id" => Role::Id, "date" => Role::Date, "email" => Role::Email, _ => Role::Other }
    }
}

#[derive(Clone, Debug, Default)]
pub struct List { pub head: Vec<String>, pub rows: Vec<Vec<String>>, pub roles: Vec<Role> }

/// What is in each column? First by the heading, then by the cells.
pub fn guess_roles(head: &[String], rows: &[Vec<String>], e: &Engine) -> Vec<Role> {
    let has = |h: &str, l: &[&str]| l.iter().any(|x| h.contains(x));
    let sample: Vec<&Vec<String>> = rows.iter().take(200).collect();
    let cells = |c: usize| -> Vec<&str> { sample.iter().filter_map(|r| r.get(c)).map(|x| x.trim()).filter(|x| !x.is_empty()).collect() };
    let most = |v: &[&str], f: &dyn Fn(&str) -> bool| !v.is_empty() && v.iter().filter(|x| f(x)).count() * 10 >= v.len() * 7;
    let mut company: Vec<bool> = vec![];
    // dates that are no birth dates
    let mut days: Vec<usize> = vec![];
    let mut out: Vec<Role> = (0..head.len()).map(|c| {
        let h: String = text::tokens(&head[c]).iter().map(|t| t.text.clone()).collect::<Vec<_>>().join(" ");
        let words: Vec<&str> = h.split(' ').collect();
        let w = |l: &[&str]| words.iter().any(|x| l.contains(x));
        let v = cells(c);
        // "Employee name" and "Account holder name" are names, "Employee" and "Account" can be numbers: then the cells decide
        let named = w(&["name", "names", "holder", "beneficiary", "اسم", "الاسم", "اسماء", "الاسماء", "المستفيد", "صاحب"]) || h.contains("fullname") || h.contains("name") && !h.contains("username");
        let letters = !v.is_empty() && v.iter().filter(|x| x.chars().filter(|c| c.is_alphabetic()).count() >= 4).count() * 2 > v.len();
        let numbers = most(&v, &|x| amount(x).is_some());
        let running = codes::running(&v);
        let coded = !running && codes::looks_like_codes(&v);
        company.push(has(&h, &["company", "شركه", "supplier", "vendor", "مورد"]));
        // the name of a bank or a department is not who we look for
        let aside = has(&h, &["bank", "department", "job", "position", "manager", "project", "البنك", "القسم", "الاداره", "الوظيفه", "المسمي", "المدير", "المشروع", "cost cent", "postal", "zip", "swift", "country", "nationality"]);
        // "Amount", "Net salary", الراتب الأساسي: only if the cells are numbers
        let money = numbers && (w(&["amount", "amounts", "salary", "salaries", "wage", "wages", "total", "balance", "price", "net", "gross", "pay", "paid", "payment", "debit", "credit", "sar", "aed", "usd", "value", "due", "sum", "مدين", "داين", "اجر", "مبلغ", "راتب", "رصيد", "سعر", "قيمه", "صافي", "ريال"])
            || has(&h, &["المبلغ", "الراتب", "الرواتب", "الرصيد", "السعر", "القيمه", "الصافي", "الاجمالي", "اجمالي", "الاجر", "المستحق", "المدفوع", "مدين", "الداين"])) && !w(&["no", "number", "id", "code", "رقم", "كود", "رمز"]);
        let staff = has(&h, &["employee no", "employee num", "employee id", "employee code", "emp no", "emp id", "empid", "emp code", "staff no", "staff id", "staff num", "staff code", "payroll no", "badge", "رقم الموظف", "رقم وظيفي", "الرقم الوظيفي", "الوظيفي", "كود الموظف", "رمز الموظف"]);
        let coding = w(&["code", "codes", "invoice", "invoices", "inv", "sku", "barcode", "ref", "reference", "order", "po", "item", "voucher", "receipt", "cheque", "check", "serial", "part", "document", "doc", "tracking", "كود", "رمز", "فاتوره", "مرجع", "باركود", "صنف"])
            || has(&h, &["الفاتوره", "فواتير", "الفواتير", "المرجع", "الكود", "الرمز", "الطلب", "الصنف", "السند", "الشيك", "التسلسلي", "المستند", "امر الشراء"]);
        if has(&h, &["mail", "بريد الكتروني", "البريد", "ايميل"]) { Role::Email }
        else if h.contains("iban") || has(&h, &["ايبان", "الايبان", "الدولي"]) && !letters || most(&v, &iban) { Role::Iban }
        else if has(&h, &["phone", "mobile", "جوال", "هاتف", "موبايل", "whatsapp", "واتس"]) || w(&["tel", "cell", "gsm"]) { Role::Phone }
        else if money { Role::Amount }
        else if has(&h, &["birth", "ميلاد"]) || w(&["dob"]) { Role::Date }
        else if has(&h, &["تاريخ"]) || w(&["date"]) { days.push(c); Role::Date }
        else if has(&h, &["town", "city", "مدينه", "المدينه", "بلده", "منطقه"]) || w(&["branch"]) && !coded { Role::Town }
        else if !named && !aside && !letters && !running && (staff || coding && coded || has(&h, &["employee", "موظف"])) { Role::Code }
        else if !named && has(&h, &["iqama", "national id", "national no", "national num", "nationalid", "passport", "هويه", "اقامه", "جواز", "سجل", "ضريب", "حساب", "account", "رقم العميل", "رقم المورد", "customer no", "vendor no"]) || !named && w(&["id", "vat", "cr"]) { Role::Id }
        else if has(&h, &["grandfather", "الجد"]) { Role::Grandfather }
        else if has(&h, &["father", "الاب", "middle", "second name"]) { Role::Father }
        else if has(&h, &["family", "surname", "last name", "lastname", "العائله", "اللقب", "القبيله"]) { Role::Family }
        else if aside { Role::Other }
        else if named || letters && has(&h, &["name", "اسم", "customer", "supplier", "vendor", "client", "company", "employee", "عميل", "مورد", "شركه", "موظف"]) { Role::Name }
        else { Role::Other }
    }).collect();
    let free = |out: &[Role], f: &dyn Fn(usize, &[&str]) -> bool| (0..out.len()).find(|c| out[*c] == Role::Other && { let v = cells(*c); v.len() >= 3 && f(*c, &v) });
    if !out.contains(&Role::Phone) {
        if let Some(c) = free(&out, &|_, v| most(v, &|x| { let d = x.chars().filter(|c| text::digit(*c).is_some()).count(); (9..=14).contains(&d) && !x.chars().any(|c| c.is_alphabetic()) && (x.starts_with("05") || x.starts_with('+') || x.starts_with("00") || x.contains(' ') || x.contains('-') && d >= 9) && !(amount(x).is_some() && x.contains(['.', ','])) })) { out[c] = Role::Phone; }
    }
    // 5,000.00 without a heading that says so
    if !out.contains(&Role::Amount) { if let Some(c) = free(&out, &|_, v| most(v, &|x| amount(x).is_some() && x.contains(['.', ',', '٫', '٬']))) { out[c] = Role::Amount; } }
    if !out.contains(&Role::Email) { if let Some(c) = free(&out, &|_, v| most(v, &|x| x.contains('@') && !x.contains(' '))) { out[c] = Role::Email; } }
    if !out.contains(&Role::Town) {
        if let Some(c) = free(&out, &|_, v| v.iter().filter(|x| e.business.town(x).is_some()).count() * 2 >= v.len()) { out[c] = Role::Town; }
    }
    if !out.contains(&Role::Name) {
        // the column with the most words made of letters
        let many = |c: usize, space: bool| cells(c).iter().filter(|x| x.chars().filter(|c| c.is_alphabetic()).count() >= 4 && (x.contains(' ') || !space) && x.chars().filter(|c| text::digit(*c).is_some()).count() < 3).count();
        let pick = |space: bool, out: &[Role]| (0..out.len()).filter(|c| out[*c] == Role::Other && many(*c, space) * 2 > cells(*c).len()).max_by_key(|c| (many(*c, space), usize::MAX - c));
        // words of one kind only ("Finance", "Nurse") are names only if there is no code beside them
        if let Some(c) = pick(true, &out).or_else(|| if out.iter().any(|r| KEYS.contains(r)) { None } else { pick(false, &out) }) { out[c] = Role::Name; }
    } else if out.iter().filter(|r| **r == Role::Name).count() > 1 {
        // "Name" and "Company name": the first one counts. The same name in the other letters is a second name column.
        let first = out.iter().position(|r| *r == Role::Name).unwrap();
        let arabic = |c: usize| { let v = cells(c); let n = v.iter().filter(|x| x.chars().filter(|c| text::arabic_letter(*c).is_some()).count() * 2 > x.chars().filter(|c| c.is_alphabetic()).count()).count(); if v.is_empty() { None } else if n * 10 >= v.len() * 7 { Some(true) } else if n * 10 <= v.len() * 3 { Some(false) } else { None } };
        let mut second = false;
        for c in first + 1..out.len() {
            if out[c] != Role::Name { continue; }
            let other = matches!((arabic(first), arabic(c)), (Some(x), Some(y)) if x != y);
            out[c] = if other && !second && company[c] == company[first] { second = true; Role::Name2 } else { Role::Other };
        }
    }
    // The day of a payment says nothing about a person. It helps only where invoices are compared.
    if out.contains(&Role::Name) { for c in &days { out[*c] = Role::Other; } }
    // a list without names: which column holds the codes?
    if !out.contains(&Role::Name) && !out.iter().any(|r| KEYS.contains(r)) {
        let all = |c: usize| cells(c);
        let good = |c: &usize| out[*c] == Role::Other && codes::looks_like_codes(&all(*c));
        let c = (0..out.len()).filter(good).find(|c| !codes::running(&all(*c)) && !all(*c).iter().all(|x| x.contains('.') && amount(x).is_some())).or_else(|| (0..out.len()).find(good));
        if let Some(c) = c.or_else(|| if out.len() == 1 && out[0] == Role::Other && !cells(0).is_empty() { Some(0) } else { None }) { out[c] = Role::Code; }
    }
    out
}

/// Two letters, two digits, then 11 to 30 letters and digits.
fn iban(s: &str) -> bool {
    let c = codes::code(s).bare;
    let b = c.as_bytes();
    (15..=34).contains(&b.len()) && b[..2].iter().all(|x| x.is_ascii_uppercase()) && b[2..4].iter().all(|x| x.is_ascii_digit()) && b.iter().filter(|x| x.is_ascii_digit()).count() >= 10
}

/// 5,500.00 = ٥٥٠٠ = SAR 5 500 = 5.500,00. None if it is no number.
pub fn amount(s: &str) -> Option<f64> {
    let mut t = String::new();
    let mut minus = false;
    let mut word = String::new();
    for c in s.trim().chars() {
        if let Some(d) = text::digit(c) { t.push(d); continue; }
        match c {
            '.' | ',' => t.push(c),
            '٫' => t.push('.'),
            '٬' | '\'' | '’' | ' ' | '\u{a0}' | '\u{202f}' => {}
            '-' | '−' | '(' => { if c == '(' || t.is_empty() || s.trim().ends_with(c) { minus = true; } else { return None; } }
            ')' | '+' | '$' | '€' | '£' | '﷼' | '\u{20c1}' => {}
            c if c.is_alphabetic() => word.push(c),
            c if text::dropped(c) => {}
            _ => return None,
        }
    }
    let w: String = word.to_lowercase();
    if !w.is_empty() && !["sar", "sr", "aed", "usd", "eur", "gbp", "egp", "kwd", "qar", "bhd", "omr", "jod", "inr", "pkr", "php", "ريال", "رس", "درهم", "دينار", "جنيه", "دولار", "ريالسعودي"].contains(&w.as_str()) { return None; }
    // "ر.س." leaves points behind
    let t = t.trim_matches(['.', ',']);
    if !t.chars().any(|c| c.is_ascii_digit()) { return None; }
    let (dots, commas) = (t.matches('.').count(), t.matches(',').count());
    let last = t.rfind(['.', ',']);
    // the last mark is the decimal point if it stands alone and is not followed by exactly three digits after a comma
    let point = match last {
        None => None,
        Some(i) => { let c = t.as_bytes()[i]; let n = t.len() - i - 1; let alone = if c == b'.' { dots == 1 } else { commas == 1 }; (alone && (c == b'.' || n != 3 || dots > 0)).then_some(i) }
    };
    let whole: String = t[..point.unwrap_or(t.len())].chars().filter(|c| c.is_ascii_digit()).collect();
    let part = point.map_or("", |i| &t[i + 1..]);
    if whole.len() > 15 { return None; }
    let v: f64 = format!("{}.{}", if whole.is_empty() { "0" } else { &whole }, if part.is_empty() { "0" } else { part }).parse().ok()?;
    Some(if minus { -v } else { v })
}

/// The last nine digits: 07700 900141 = +44 7700 900141 = 7700900141.
pub fn phone(s: &str) -> Option<u64> {
    let first = s.split(['/', ',', ';', '،']).next().unwrap_or("");
    let d: String = first.chars().filter_map(text::digit).collect();
    let d = d.trim_start_matches('0');
    if d.len() < 7 || d.len() > 15 { return None; }
    let k = &d[d.len().saturating_sub(9)..];
    k.trim_start_matches('0').parse().ok()
}

fn id_key(s: &str) -> Option<u64> {
    let d: String = s.chars().filter_map(|c| text::digit(c).or_else(|| c.is_ascii_alphabetic().then(|| c.to_ascii_lowercase()))).collect();
    let d = d.trim_start_matches('0');
    if d.len() < 3 { return None; }
    Some(hash(d))
}
fn email_key(s: &str) -> Option<u64> { let t = s.trim().to_lowercase(); if t.contains('@') { Some(hash(&t)) } else { None } }

/// Year, month, day. 03/04/1990 can be read in two ways, so both are kept.
pub fn date_key(s: &str) -> Option<[u32; 2]> {
    let v: Vec<u32> = s.split(|c: char| text::digit(c).is_none()).filter(|x| !x.is_empty()).filter_map(|x| x.chars().filter_map(text::digit).collect::<String>().parse().ok()).collect();
    if v.len() < 3 { return None; }
    let k = |y: u32, m: u32, d: u32| if (1..=12).contains(&m) && (1..=31).contains(&d) { y * 10000 + m * 100 + d } else { 0 };
    let y = |y: u32| if y < 100 { if y > 30 { 1900 + y } else { 2000 + y } } else { y };
    let r = if v[0] > 31 { [k(v[0], v[1], v[2]), 0] } else { [k(y(v[2]), v[1], v[0]), k(y(v[2]), v[0], v[1])] };
    if r == [0, 0] { None } else { Some(r) }
}

/// A column of dates. 12/10/2026 alone can be read in two ways, but one value above 12 in the column says for all of them which number is the day.
pub fn dates(rows: &[Vec<String>], c: Option<usize>) -> Vec<Option<[u32; 2]>> {
    let Some(c) = c else { return vec![None; rows.len()] };
    // [day first, month first]; a year in front leaves the second place empty
    let mut v: Vec<Option<[u32; 2]>> = rows.iter().map(|r| r.get(c).and_then(|x| crate::equal::date(x))).collect();
    // a year in front and a month in words say nothing about the others
    let front = |i: usize| rows[i].get(c).is_some_and(|x| x.chars().any(|c| c.is_alphabetic()) || x.split(|c: char| text::digit(c).is_none()).find(|x| !x.is_empty()).is_some_and(|x| x.chars().count() > 2));
    let only = |p: usize| (0..rows.len()).any(|i| v[i].is_some_and(|d| d[p] != 0 && d[1 - p] == 0) && !front(i));
    let (day, month) = (only(0), only(1));
    if day != month { for d in v.iter_mut().flatten() { if d[0] != 0 && d[1] != 0 { *d = [d[if day { 0 } else { 1 }], 0]; } } }
    v
}
/// Hijri and ours: nobody turns one into the other here.
fn calendar(d: [u32; 2]) -> bool { d[0].max(d[1]) / 10_000 < 1600 }
/// The same day? None if nobody knows.
pub fn day(p: Option<[u32; 2]>, q: Option<[u32; 2]>) -> Option<bool> {
    let (p, q) = (p?, q?);
    if calendar(p) != calendar(q) { return None; }
    let sure = |d: [u32; 2]| d[0] == 0 || d[1] == 0 || d[0] == d[1];
    if !p.iter().any(|d| *d != 0 && q.contains(d)) { Some(false) } else if p == q || sure(p) && sure(q) { Some(true) } else { None }
}
/// One of the two dates can be read in two ways, and only one of them fits.
pub fn day_maybe(p: Option<[u32; 2]>, q: Option<[u32; 2]>) -> bool { p.is_some() && q.is_some() && day(p, q).is_none() && p.zip(q).is_some_and(|(p, q)| calendar(p) == calendar(q)) }

enum Who { Person(Person), Company(Company) }

struct Row {
    who: Who,
    /// The same name in the other letters, from a second column.
    who2: Option<Who>,
    town: Option<u16>, town_text: String, phone: Option<u64>, id: Option<u64>, code: Option<u64>, iban: Option<u64>, email: Option<u64>, date: Option<[u32; 2]>,
    /// The name as it is compared letter by letter, and the second name.
    text: String, text2: String, amount: Option<i64>,
    /// The fingerprint of name and number for the memory key.
    print: Print,
    key: u64, twice: bool,
    /// No other row of its list has this name and number, so an answer about it means this row.
    alone: bool,
}

#[derive(Clone, Debug)]
pub struct Pair { pub a: usize, pub b: usize, pub dec: Dec, pub score: f64, pub facts: Vec<Fact>, pub key: String, /// Doubtful, but not among the questions that are asked first.
    pub later: bool,
    /// All rows of B that fit this row of A, the best first; the first one is the pair itself. Only for questions.
    pub fits: Vec<Fit>,
    /// Fitting rows that are not in `fits`.
    pub more: usize }

#[derive(Clone, Debug)]
pub struct Fit { pub b: usize, pub score: f64, pub facts: Vec<Fact>, pub key: String }

#[derive(Clone, Debug)]
pub struct Double { pub rows: Vec<usize>, pub same: bool }

#[derive(Default)]
pub struct Outcome { pub pairs: Vec<Pair>, pub doubles: [Vec<Double>; 2], pub kind: Option<Kind>, pub compared: usize, /// The keys of earlier decisions that were used.
    pub used: Vec<String>, /// For lists of codes: the column in A, in B, and what it is.
    pub by: Option<(usize, usize, Role)> }

/// What the person decided before: key -> is it the same?
pub type Decided = Map<String, bool>;

struct Counts { by: [Map<u32, f64>; 4], total: [f64; 4], work: Map<u64, f64>, towns: Map<u16, f64>, town_total: f64 }

fn means(e: &Engine, w: u32) -> &[u32] { &e.words.w(w).means }
/// Everything under which a word can be found.
fn finds(e: &Engine, w: u32) -> Vec<u32> { let w = e.words.w(w); w.means.iter().chain(&w.also).copied().collect() }

/// Bank and government systems cut names after 20, 30 or 35 letters. Then many names have exactly that length and none is longer.
fn limit(lengths: &[usize]) -> Option<usize> {
    let top = lengths.iter().copied().max()?;
    let at = |n: usize| lengths.iter().filter(|x| **x == n).count();
    // a cut that falls on a space leaves one letter less
    let usual = matches!(top, 20 | 25 | 30 | 32 | 35 | 40 | 50) && at(top) >= 2;
    (top >= 15 && (at(top) >= 4 || usual) && at(top) >= 2 * at(top - 2).max(at(top - 3)) + 1).then_some(top)
}

fn who(e: &mut Engine, kind: Kind, name: &str, family: bool, cut: Option<usize>) -> Who {
    // 2 = surely cut off, 1 = perhaps, 0 = surely not
    let n = name.chars().count();
    let sure = cut.map(|l| if n + 1 >= l { 2 } else { 0 });
    let w = match kind {
        Kind::Company => Who::Company(company::company_cut(&mut e.words, &e.business, name, sure == Some(2) || sure.is_none() && matches!(n, 30 | 35))),
        _ => { let mut p = parse::person(&mut e.words, name); if let Some(c) = sure { p.cut = c; } if family && p.w.len() > 1 { p.family = true; } Who::Person(p) }
    };
    match &w { Who::Person(p) => for w in &p.w { e.words.all[w.id as usize].seen += 1; }, Who::Company(c) => for w in &c.name { e.words.all[w.id as usize].seen += 1; } }
    w
}

fn plain(s: &str) -> String { text::tokens(s).iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join(" ") }

fn read(e: &mut Engine, l: &List, kind: Kind) -> Vec<Row> {
    let col = |r: Role| l.roles.iter().position(|x| *x == r);
    let names: Vec<usize> = [Role::Name, Role::Father, Role::Grandfather, Role::Family].iter().filter_map(|r| col(*r)).collect();
    let (ca, ct, cp, ci, cd, ce, cc, cb, c2) = (col(Role::Amount), col(Role::Town), col(Role::Phone), col(Role::Id), col(Role::Date), col(Role::Email), col(Role::Code), col(Role::Iban), col(Role::Name2));
    let fam = col(Role::Family);
    let cut = |c: usize| limit(&l.rows.iter().filter_map(|r| r.get(c)).map(|x| x.trim().chars().count()).collect::<Vec<_>>());
    let (cut1, cut2) = (if names.len() == 1 { cut(names[0]) } else { None }, c2.and_then(cut));
    let mut days = dates(&l.rows, cd).into_iter();
    let mut rows: Vec<Row> = l.rows.iter().map(|r| {
        let cell = |c: Option<usize>| c.and_then(|c| r.get(c)).map_or("", |x| x.trim());
        let mut name = names.iter().map(|c| cell(Some(*c))).filter(|x| !x.is_empty()).collect::<Vec<_>>().join(" ");
        let mut other = cell(c2).to_string();
        if name.is_empty() { name = std::mem::take(&mut other); }
        let who1 = who(e, kind, &name, !cell(fam).is_empty(), cut1);
        let who2 = if other.is_empty() { None } else { Some(who(e, kind, &other, false, cut2)) };
        let mut h = Fast::default();
        match &who1 {
            Who::Person(p) => for w in &p.w { let x = e.words.w(w.id); h.write_u64(if x.known() { x.means[0] as u64 } else { hash(&x.key) }); },
            Who::Company(c) => {
                let mut v: Vec<u64> = c.name.iter().map(|w| if let Some(i) = w.ideas.first() { *i as u64 } else { let x = e.words.w(w.id); if x.known() { x.means[0] as u64 + 100_000 } else { hash(&x.key) } }).collect();
                v.sort_unstable();
                for x in v { h.write_u64(x); }
                for x in &c.work { h.write_u64(*x as u64 + 1000); }
                h.write_u64(c.branch.as_ref().map_or(0, |x| x.0 as u64 + 1));
            }
        }
        let (text, text2) = (plain(&name), plain(&other));
        let (ph, id) = (phone(cell(cp)), id_key(cell(ci)));
        // names that hold nothing we understand still differ by their letters
        if matches!(&who1, Who::Person(p) if p.w.is_empty()) { h.write_u64(hash(&text)); }
        Row { who: who1, who2, town: e.business.town(cell(ct)), town_text: cell(ct).to_string(), phone: ph, id, code: id_key(cell(cc)), iban: id_key(cell(cb)), email: email_key(cell(ce)), date: days.next().flatten(),
            print: print(&format!("{text}|{}", ph.or(id).unwrap_or(0))), key: if text.is_empty() { 0 } else { h.finish().max(1) }, text, text2, amount: amount(cell(ca)).map(|x| (x * 100.0).round() as i64), twice: false, alone: true }
    }).collect();
    let mut n: Map<Print, u32> = Map::default();
    for r in &rows { *n.entry(r.print).or_default() += 1; }
    for r in &mut rows { r.alone = n[&r.print] == 1; }
    rows
}

/// A number that stands in many rows is an office number and proves nothing. The same for the day of a payment that all rows share.
fn drop_shared(rows: &mut [Row]) {
    let fields: [fn(&mut Row) -> &mut Option<u64>; 5] = [|r| &mut r.phone, |r| &mut r.id, |r| &mut r.code, |r| &mut r.iban, |r| &mut r.email];
    for f in fields {
        let mut n: Map<u64, u32> = Map::default();
        for r in rows.iter_mut() { if let Some(p) = *f(r) { *n.entry(p).or_default() += 1; } }
        let few = n.len() * 2 < n.values().sum::<u32>() as usize;
        for r in rows.iter_mut() { let x = f(r); if x.is_some_and(|p| few || n[&p] > 4) { *x = None; } }
    }
    let mut n: Map<[u32; 2], u32> = Map::default();
    for r in rows.iter() { if let Some(d) = r.date { *n.entry(d).or_default() += 1; } }
    let few = n.len() * 2 < n.values().sum::<u32>() as usize;
    let most = 4.max(rows.len() as u32 / 500);
    for r in rows.iter_mut() { if r.date.is_some_and(|d| few || n[&d] > most) { r.date = None; } }
}

/// Is a column worth comparing? Staff numbers and bank numbers never meet, so different numbers say nothing there.
fn overlap(a: &[Row], b: &[Row], f: impl Fn(&Row) -> Option<u64>) -> bool {
    let set: std::collections::HashSet<u64> = a.iter().filter_map(&f).collect();
    let v: Vec<u64> = b.iter().filter_map(&f).collect();
    let both = v.iter().filter(|x| set.contains(x)).count();
    both >= 2 && both * 5 >= v.len().min(set.len())
}

/// Keys under which a row can be found.
fn keys(e: &Engine, r: &Row, out: &mut Vec<u64>, rare: &mut Vec<u64>) {
    out.clear();
    rare.clear();
    let mix = |t: u64, a: u64, b: u64| { let mut h = Fast::default(); h.write_u64(t); h.write_u64(a); h.write_u64(b); h.finish() };
    for who in std::iter::once(&r.who).chain(&r.who2) { match who {
        Who::Person(p) => {
            let w: Vec<u32> = p.w.iter().map(|x| x.id).collect();
            if w.is_empty() { continue; }
            // the same words in any order: Vinod Kumar Patel, Patel Vinod Kumar
            if (3..=6).contains(&w.len()) {
                let mut sets: Vec<Vec<u32>> = vec![vec![]];
                for x in &w { let m = means(e, *x); let m = if m.len() > 1 { &m[..m.len() - 1] } else { m }; let few = if sets.len() * m.len() > 8 { 1 } else { m.len() }; sets = sets.iter().flat_map(|s| m[..few].iter().map(move |y| { let mut s = s.clone(); s.push(*y); s })).collect(); }
                for mut s in sets { s.sort_unstable(); out.push(s.iter().fold(mix(14, s.len() as u64, 0), |h, x| mix(14, h, *x as u64))); }
            }
            let own = &finds(e, w[0]);
            for x in &w[1..] {
                for o in own { for m in &finds(e, *x) { out.push(mix(1, *o as u64, *m as u64)); } }
            }
            let last = &finds(e, w[w.len() - 1]);
            if w.len() > 2 { for o in &finds(e, w[1]) { for m in last { out.push(mix(2, *o as u64, *m as u64)); } } }
            if w.len() == 2 { for o in own { for m in last { out.push(mix(1, *m as u64, *o as u64)); } } }
            if w.len() == 1 { for o in own { out.push(mix(11, *o as u64, 0)); } continue; }
            // سيد نواز خان was read as "Mr Nawaz Khan", but the other list has Syed Nawaz Khan
            if p.sayed { for o in own { for m in last { out.push(mix(2, *o as u64, *m as u64)); } } }
            // K. Ravindran
            let mask = e.words.first_mask(w[0]);
            for m in last { for bit in 0..26u64 { if mask >> bit & 1 == 1 { out.push(mix(if e.words.w(w[0]).initial.is_some() { 3 } else { 4 }, bit, *m as u64)); } } }
            // a name that hardly anybody has is enough by itself, however the other one is spelled
            for x in &w { for m in finds(e, *x) { rare.push(mix(15, m as u64, 0)); } }
        }
        Who::Company(c) => {
            let mut v: Vec<u64> = vec![];
            for w in &c.name { if w.ideas.is_empty() { v.extend(means(e, w.id).iter().map(|x| *x as u64 + 100_000)); } else { v.extend(w.ideas.iter().map(|x| *x as u64)); v.push(*means(e, w.id).last().unwrap() as u64 + 100_000); } }
            for (i, x) in v.iter().enumerate() {
                out.push(mix(5, *x, 0));
                for y in &v[i + 1..] { out.push(mix(6, *x.min(y), *x.max(y))); }
            }
        }
    } }
    out.push(mix(10, hash(&r.text), 0));
    // Hari B K, Hari Bk: only the spaces differ
    if r.text.contains(' ') || r.text.len() > 5 { out.push(mix(15, hash(&r.text.replace(' ', "")), 0)); }
    for (t, x) in [(7, r.phone), (8, r.id), (9, r.email), (12, r.code), (13, r.iban)] { if let Some(x) = x { out.push(mix(t, x, 0)); } }
    for v in [out, rare] { v.sort_unstable(); v.dedup(); }
}

struct Cand { a: u32, b: u32, odds: f64, rule: Dec, hard: bool, against: bool,
    /// The same salary? It never makes two rows "same", but it says which of several rows to look at first.
    amount: Option<bool> }

fn count(e: &Engine, a: &[Row], b: &[Row]) -> Counts {
    let mut c = Counts { by: Default::default(), total: [0.0; 4], work: Map::default(), towns: Map::default(), town_total: 0.0 };
    let mut had: Vec<(usize, u32)> = vec![];
    for r in a.iter().chain(b) {
        had.clear();
        for who in std::iter::once(&r.who).chain(&r.who2) {
            // the second name says most words again: each one counts once
            let mut add = |place: usize, w: u32| { let m = means(e, w); if had.iter().any(|h| h.0 == place && m.contains(&h.1)) && r.who2.is_some() { return; } c.total[place] += 1.0; for m in m { *c.by[place].entry(*m).or_default() += 1.0; had.push((place, *m)); } };
            match who {
                Who::Person(p) => for (i, w) in p.w.iter().enumerate() { add(if i == 0 { 0 } else if i + 1 == p.w.len() && p.family { 2 } else { 1 }, w.id); },
                Who::Company(k) => for w in &k.name { add(3, w.id); },
            }
        }
        if let Who::Company(k) = &r.who { *c.work.entry(k.work.iter().fold(7, |h, x| h * 31 + *x as u64)).or_default() += 1.0; }
        if let Some(t) = r.town { *c.towns.entry(t).or_default() += 1.0; c.town_total += 1.0; }
    }
    c
}

/// How much does the agreement prove, in bits? 10 bits = one stranger in a thousand fits as well.
fn bits(e: &Engine, c: &Counts, r: &Answer, x: &Row, y: &Row, n: f64) -> f64 {
    let mut s = 0.0;
    for (p, q, place, rel) in &r.agree {
        let i = (*place as usize).min(3);
        let f = |w: u32| means(e, w).first().and_then(|m| c.by[i].get(m)).copied().unwrap_or(0.0);
        let known = e.words.w(*p).known() || e.words.w(*q).known();
        let seen = (f(*p).max(f(*q)) - 2.0).max(0.0);
        let world = e.words.common(*p).into_iter().chain(e.words.common(*q)).reduce(f64::max);
        let mut share = (seen + if world.is_some() || !known { 0.1 } else { 0.4 }) / (c.total[i] + 100.0);
        // Short lists do not show that half the world is called Mohamed Ali. The more careful of the two counts decides.
        if let Some(x) = world { share = share.max((seen + x.max(0.05) * WORLD) / (c.total[i] + 100.0 * WORLD)); }
        let b = -share.log2();
        s += match rel { Rel::Same { .. } => b, Rel::Nick => b - 1.0, Rel::Typo => b - 2.0, Rel::Initial => 2.0, Rel::Cut => b * 0.5, _ => b * 0.4 };
    }
    s -= r.missing as f64;
    if let (Who::Company(p), Who::Company(q)) = (&x.who, &y.who) {
        if p.work == q.work && !p.work.is_empty() {
            let k = c.work.get(&p.work.iter().fold(7, |h, x| h * 31 + *x as u64)).copied().unwrap_or(1.0);
            s += -((k + 1.0) / (n * 2.0 + 10.0)).min(1.0).log2();
        }
        if p.branch.is_some() && p.branch.as_ref().map(|x| x.0) == q.branch.as_ref().map(|x| x.0) { s += 2.0; }
    }
    if let (Some(t), Some(u)) = (x.town, y.town) {
        // people move and lists are old, so a town says only a little
        s += if t == u { (-(c.towns[&t] / c.town_total).log2()).min(3.0) } else { -1.5 };
    }
    s
}

/// The plain case: the same name in the same letters in both lists, and nothing that speaks against it. No rule is needed for it.
/// A name that stands several times counts only if both lists have it equally often with the same other columns; then the first belongs to the first.
#[allow(clippy::too_many_arguments)]
fn plain_pairs(e: &mut Engine, a: &[Row], b: &[Row], cols: Cols, held: &Held, decided: &Decided, used: &mut Vec<String>) -> Vec<(u32, u32)> {
    let mut at: Map<&str, [Vec<u32>; 2]> = Map::default();
    for (side, rows) in [a, b].into_iter().enumerate() { for (i, r) in rows.iter().enumerate() { if r.key != 0 { at.entry(r.text.as_str()).or_default()[side].push(i as u32); } } }
    let other = |p: Option<u64>, q: Option<u64>| p.is_some() && q.is_some() && p != q;
    let clash = |x: &Row, y: &Row| other(x.phone, y.phone) || cols.ids && other(x.id, y.id) || cols.codes && other(x.code, y.code) || cols.dates && date_same(x, y) == Some(false)
        || x.town.is_some() && y.town.is_some() && x.town != y.town || !x.text2.is_empty() && !y.text2.is_empty() && x.text2 != y.text2;
    let mut sums: [Map<i64, Vec<u32>>; 2] = Default::default();
    if cols.amounts { for (side, rows) in [a, b].into_iter().enumerate() { for (i, r) in rows.iter().enumerate() { if let Some(x) = r.amount { sums[side].entry(x).or_default().push(i as u32); } } } }
    let mut out = vec![];
    for (i, x) in a.iter().enumerate() {
        let Some([ga, gb]) = at.get(x.text.as_str()) else { continue };
        if x.key == 0 || gb.is_empty() || ga[0] != i as u32 { continue; }
        let pairs: Vec<(u32, u32)> = if ga.len() == 1 && gb.len() == 1 { vec![(ga[0], gb[0])] } else {
            type All<'a> = (Option<u64>, Option<u64>, Option<u64>, Option<u64>, Option<u64>, Option<[u32; 2]>, Option<u16>, &'a str, &'a str, Option<i64>);
            let all = |r: &Row| -> u64 { let k: All = (r.phone, r.id, r.code, r.iban, r.email, r.date, r.town, "", "", r.amount); hash(&format!("{k:?}{}{}", r.text2, if r.town.is_none() { &r.town_text } else { "" })) };
            let mut m: Map<u64, [Vec<u32>; 2]> = Map::default();
            for p in ga { m.entry(all(&a[*p as usize])).or_default()[0].push(*p); }
            for q in gb { m.entry(all(&b[*q as usize])).or_default()[1].push(*q); }
            m.into_values().filter(|[p, q]| p.len() == q.len()).flat_map(|[p, q]| p.into_iter().zip(q)).collect()
        };
        for (p, q) in pairs {
            let (x, y) = (&a[p as usize], &b[q as usize]);
            if clash(x, y) || held.elsewhere(x, y) { continue; }
            // the same name with another amount, and beside it a row with the same amount whose name fits too: that is a question
            if cols.amounts && amounts_same(x, y) == Some(false) {
                let fits = |e: &mut Engine, x: &Row, v: Option<&Vec<u32>>, rows: &[Row]| v.is_some_and(|v| v.iter().take(300).any(|j| compare(e, x, &rows[*j as usize], false).0.dec != Dec::Different));
                if fits(e, x, sums[1].get(&x.amount.unwrap()), b) || fits(e, y, sums[0].get(&y.amount.unwrap()), a) { continue; }
            }
            if !decided.is_empty() && x.alone && y.alone { let k = pair_key(x, y); if let Some(same) = decided.get(&k) { if !*same { continue; } used.push(k); } }
            out.push((p, q));
        }
    }
    out
}

/// Which columns are worth comparing?
#[derive(Clone, Copy, Default)]
struct Cols { ids: bool, codes: bool, dates: bool, amounts: bool }

fn amounts_same(x: &Row, y: &Row) -> Option<bool> { Some(x.amount? == y.amount?) }

/// Which accounts, ID numbers and so on stand in each list.
struct Held([[std::collections::HashSet<u64>; 5]; 2]);
impl Held {
    fn of(r: &Row) -> [Option<u64>; 5] { [r.iban, r.id, r.code, r.phone, r.email] }
    fn new(a: &[Row], b: &[Row]) -> Held { Held([a, b].map(|rows| std::array::from_fn(|k| rows.iter().filter_map(|r| Held::of(r)[k]).collect()))) }
    /// The account, ID or staff number of one row stands in another row of the other list. Then these two rows are hardly one person.
    /// Phones do not count here: father and son often share one.
    fn elsewhere(&self, x: &Row, y: &Row) -> bool {
        let (p, q) = (Held::of(x), Held::of(y));
        (0..3).any(|k| p[k] != q[k] && (p[k].is_some_and(|v| self.0[1][k].contains(&v)) || q[k].is_some_and(|v| self.0[0][k].contains(&v))))
    }
}

/// Staff number 1041 can be one person in list A and another one in list B. So the names have to agree in most of the rows that share a number.
fn trusted(e: &mut Engine, a: &[Row], b: &[Row], f: impl Fn(&Row) -> Option<u64>) -> bool {
    let at: Map<u64, usize> = b.iter().enumerate().filter_map(|(j, r)| Some((f(r)?, j))).collect();
    let both: Vec<(usize, usize)> = a.iter().enumerate().filter_map(|(i, r)| Some((i, *at.get(&f(r)?)?))).take(200).collect();
    let good = both.iter().filter(|(i, j)| compare(e, &a[*i], &b[*j], false).0.own).count();
    good * 2 >= both.len()
}

pub fn run(e: &mut Engine, la: &List, lb: &List, kind: Option<Kind>, decided: &Decided) -> Result<Outcome, String> {
    let named = |l: &List| l.roles.iter().any(|r| matches!(r, Role::Name | Role::Name2));
    if kind == Some(Kind::Code) || kind.is_none() && !(named(la) && named(lb)) {
        let r = codes::run(la, lb, decided);
        // what is missing is said in the words of the lists with names
        if kind.is_none() && r.is_err() { return Err(format!("list {} has no column with names", if named(la) { "b" } else { "a" })); }
        return r;
    }
    for (n, l) in [("a", la), ("b", lb)] { if !named(l) { return Err(format!("list {n} has no column with names")); } }
    let kind = kind.unwrap_or_else(|| {
        let look = |l: &List, e: &Engine| {
            let Some(c) = l.roles.iter().position(|r| *r == Role::Name).or(l.roles.iter().position(|r| *r == Role::Name2)) else { return (0, 0) };
            let v: Vec<&String> = l.rows.iter().filter_map(|r| r.get(c)).filter(|x| !x.trim().is_empty()).take(300).collect();
            (v.iter().filter(|x| e.business.looks_like_company(x)).count(), v.len())
        };
        let (p, q) = (look(la, e), look(lb, e));
        if (p.0 + q.0) * 2 > p.1 + q.1 { Kind::Company } else { Kind::Person }
    });
    // the same question gets the same answer, whatever was asked before
    e.words.forget();
    let mut a = read(e, la, kind);
    let mut b = read(e, lb, kind);
    drop_shared(&mut a);
    drop_shared(&mut b);
    let mut out = Outcome { kind: Some(kind), ..Default::default() };
    for (side, rows) in [&mut a, &mut b].into_iter().enumerate() { out.doubles[side] = doubles(rows); }
    // "Staff no" in one list and "ID" in the other
    let has = |l: &List, r: Role| l.roles.contains(&r);
    for (x, y, l, o) in [(true, false, la, lb), (false, true, lb, la)] {
        if has(l, Role::Code) && !has(l, Role::Id) && has(o, Role::Id) && !has(o, Role::Code) {
            let ids: std::collections::HashSet<u64> = if x { &b } else { &a }.iter().filter_map(|r| r.id).collect();
            let rows = if y { &mut b } else { &mut a };
            if rows.iter().filter(|r| r.code.is_some_and(|c| ids.contains(&c))).count() * 5 >= rows.len() { for r in rows { r.id = r.code.take(); } }
        }
    }
    if !trusted(e, &a, &b, |r| r.code) { for r in a.iter_mut().chain(b.iter_mut()) { r.code = None; } }
    if !trusted(e, &a, &b, |r| r.id) { for r in a.iter_mut().chain(b.iter_mut()) { r.id = None; } }
    let birth = la.roles.contains(&Role::Date) && lb.roles.contains(&Role::Date);
    let cols = Cols { ids: overlap(&a, &b, |r| r.id), codes: overlap(&a, &b, |r| r.code), dates: birth, amounts: {
        // net salary here and basic salary there: hardly one amount agrees, so the amounts say nothing
        let set: std::collections::HashSet<i64> = a.iter().filter_map(|r| r.amount).collect();
        let v: Vec<i64> = b.iter().filter_map(|r| r.amount).collect();
        let both = v.iter().filter(|x| set.contains(x)).count();
        both >= 2 && both * 2 >= v.len()
    } };
    let held = Held::new(&a, &b);
    for (side, rows) in [&a, &b].into_iter().enumerate() { repeated(e, rows, &mut out.doubles[side]); }
    let c = count(e, &a, &b);

    let sure = plain_pairs(e, &a, &b, cols, &held, decided, &mut out.used);
    let (mut da, mut db) = (vec![false; a.len()], vec![false; b.len()]);
    for (i, j) in &sure { da[*i as usize] = true; db[*j as usize] = true; }

    // rows of b, by key
    let mut index: Map<u64, Vec<u32>> = Map::default();
    let (mut k, mut rare): (Vec<u64>, Vec<u64>) = (vec![], vec![]);
    for (j, r) in b.iter().enumerate() { if db[j] { continue; } keys(e, r, &mut k, &mut rare); for x in k.iter().chain(&rare) { index.entry(*x).or_default().push(j as u32); } }
    let mut cands: Vec<Cand> = vec![];
    let mut seen: Vec<u32> = vec![u32::MAX; b.len()];
    for (i, x) in a.iter().enumerate() {
        if x.key == 0 || da[i] { continue; }
        keys(e, x, &mut k, &mut rare);
        for (n, key) in k.iter().chain(&rare).enumerate() {
            let Some(v) = index.get(key) else { continue };
            if n >= k.len() && v.len() > RARE { continue; }
            for &j in v {
                if seen[j as usize] == i as u32 { continue; }
                seen[j as usize] = i as u32;
                let y = &b[j as usize];
                if y.key == 0 { continue; }
                out.compared += 1;
                let r = compare(e, x, y, false).0;
                if let Some(c) = weigh(e, &c, &r, x, y, a.len().max(b.len()) as f64, b.len() as f64, cols, &held) { cands.push(Cand { a: i as u32, b: j, ..c }); }
            }
        }
    }
    if !decided.is_empty() {
        for c in &mut cands {
            let (x, y) = (&a[c.a as usize], &b[c.b as usize]);
            // the answer was about one row. If the name stands several times, nobody knows which one was meant
            if !x.alone || !y.alone { continue; }
            let key = pair_key(x, y);
            if let Some(same) = decided.get(&key) {
                out.used.push(key);
                if *same { c.odds = DECIDED; c.hard = true; c.rule = Dec::Same; c.against = false; } else { c.odds = -1.0; }
            }
        }
        cands.retain(|c| c.odds >= 0.0);
        let prints = |r: &[Row]| r.iter().map(|r| r.print).collect::<Vec<_>>();
        for (i, j, key) in by_hand(&prints(&a), &prints(&b), decided, &out.used) {
            if a[i].key == 0 || b[j].key == 0 || da[i] || db[j] || !a[i].alone || !b[j].alone { continue; }
            out.used.push(key);
            cands.push(Cand { a: i as u32, b: j as u32, odds: DECIDED, rule: Dec::Same, hard: true, against: false, amount: None });
        }
        out.used.sort_unstable();
        out.used.dedup();
    }
    let head = |l: &List| [Role::Name, Role::Name2].map(|r| l.roles.iter().position(|x| *x == r).and_then(|c| l.head.get(c)).map_or(String::new(), |x| x.trim().to_string()));
    settle(e, &a, &b, sure, cands, decided, &mut out, cols, [head(la), head(lb)]);
    Ok(out)
}

/// A key for the memory, made of both names and the phone numbers, so it still fits after the lists are sorted again,
/// and also when list A and list B are swapped. Only a fingerprint: nobody can read a name out of what the page keeps.
fn pair_key(x: &Row, y: &Row) -> String {
    fingerprint(x.print, y.print)
}

/// The key of two single rows, for a match by hand. It is the same one that `run` gives.
pub fn row_key(e: &mut Engine, a: &List, b: &List, kind: Option<Kind>) -> Result<String, String> {
    let named = |l: &List| l.roles.iter().any(|r| matches!(r, Role::Name | Role::Name2));
    if kind == Some(Kind::Code) || kind.is_none() && !(named(a) && named(b)) {
        let (i, j, role) = codes::columns(&a.roles, &b.roles).ok_or("the rows have no names and no codes")?;
        let cell = |l: &List, c: usize| l.rows.first().and_then(|r| r.get(c)).cloned().unwrap_or_default();
        return Ok(codes::key(&cell(a, i), &cell(b, j), role));
    }
    let (x, y) = (read(e, a, Kind::Person), read(e, b, Kind::Person));
    match (x.first(), y.first()) { (Some(x), Some(y)) => Ok(pair_key(x, y)), _ => Err("a row is missing".into()) }
}

pub type Print = (u64, u64);
/// The fingerprint of one row.
pub fn print(s: &str) -> Print {
    let one = |start: u64, by: u64| {
        let h = s.bytes().fold(start, |h, b| (h ^ b as u64).wrapping_mul(by));
        let h = (h ^ h >> 32).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        let h = (h ^ h >> 29).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        h ^ h >> 32
    };
    (one(0xcbf2_9ce4_8422_2325, 0x100_0000_01b3), one(0x6c62_272e_07bb_0142, 0x0000_0100_0000_0233))
}
/// The sum of both, so A and B can change places, and so the partner of a row can be found from a key without trying all pairs.
pub fn fingerprint(a: Print, b: Print) -> String { format!("{:016x}{:016x}", a.0.wrapping_add(b.0), a.1.wrapping_add(b.1)) }

/// Pairs that the person made by hand last time are often no candidates of ours. This finds the rows that belong to a key.
pub fn by_hand(a: &[Print], b: &[Print], decided: &Decided, used: &[String]) -> Vec<(usize, usize, String)> {
    let used: std::collections::HashSet<&str> = used.iter().map(|x| x.as_str()).collect();
    let mut open: Vec<(&String, Print)> = decided.iter().filter(|(k, same)| **same && k.len() == 32 && !used.contains(k.as_str()))
        .filter_map(|(k, _)| Some((k, (u64::from_str_radix(k.get(..16)?, 16).ok()?, u64::from_str_radix(k.get(16..)?, 16).ok()?)))).collect();
    if open.is_empty() { return vec![]; }
    open.sort_unstable();
    // most lookups end at this table of single bits
    let mut bits = vec![0u64; 1 << 14];
    let mut at: Map<u64, Vec<u32>> = Map::default();
    for (j, y) in b.iter().enumerate() { bits[(y.0 >> 50) as usize] |= 1 << (y.0 >> 44 & 63); at.entry(y.0).or_default().push(j as u32); }
    let mut out = vec![];
    for (k, want) in open { for (i, x) in a.iter().enumerate() {
        let y = want.0.wrapping_sub(x.0);
        if bits[(y >> 50) as usize] >> (y >> 44 & 63) & 1 == 0 { continue; }
        for j in at.get(&y).into_iter().flatten() { if b[*j as usize].1 == want.1.wrapping_sub(x.1) { out.push((i, *j as usize, k.clone())); } }
    } }
    out
}

fn two(e: &mut Engine, x: &Who, y: &Who, want: bool) -> Answer {
    match (x, y) {
        (Who::Person(p), Who::Person(q)) => person::people(&mut e.words, p, q, want),
        (Who::Company(p), Who::Company(q)) => company::companies(&mut e.words, p, q, want),
        _ => unreachable!(),
    }
}
fn arabic(e: &Engine, w: &Who) -> Option<bool> { match w { Who::Person(p) => p.w.first().map(|w| e.words.w(w.id).arabic), Who::Company(c) => c.name.first().map(|w| e.words.w(w.id).arabic) } }

/// With two name columns the better pair of names counts. The second value says which columns these are (0 = name, 1 = the second name).
fn compare(e: &mut Engine, x: &Row, y: &Row, want: bool) -> (Answer, (usize, usize)) {
    if x.who2.is_none() && y.who2.is_none() { return (two(e, &x.who, &y.who, want), (0, 0)); }
    let mut best: Option<(Answer, (usize, usize))> = None;
    let mut against = false;
    let empty = |w: &Who| match w { Who::Person(p) => p.w.is_empty(), Who::Company(c) => c.name.is_empty() && c.work.is_empty() };
    for (i, p) in std::iter::once(&x.who).chain(&x.who2).enumerate() { for (j, q) in std::iter::once(&y.who).chain(&y.who2).enumerate() {
        if empty(p) || empty(q) { continue; }
        let r = two(e, p, q, false);
        // Two names in the same letters that are surely different: one of the columns is wrong.
        if r.dec == Dec::Different && !r.own && arabic(e, p) == arabic(e, q) { against = true; }
        let strong = |r: &Answer| r.agree.iter().filter(|a| a.3.strong()).count();
        if best.as_ref().is_none_or(|(b, _)| (r.dec, strong(&r)) > (b.dec, strong(b)) || r.dec == b.dec && strong(&r) == strong(b) && r.score > b.score) { best = Some((r, (i, j))); }
    } }
    let Some((mut r, at)) = best else { return (two(e, &x.who, &y.who, want), (0, 0)) };
    if want { r = two(e, if at.0 == 0 { &x.who } else { x.who2.as_ref().unwrap() }, if at.1 == 0 { &y.who } else { y.who2.as_ref().unwrap() }, true); }
    if against && r.dec == Dec::Same { r.dec = Dec::Ask; r.score = 0.6; if want { r.facts.retain(|f| f.code != "all_agree"); r.facts.push(Fact::new("columns_differ")); } }
    (r, at)
}

fn exact(x: &Row, y: &Row) -> bool { x.text == y.text && !x.text.is_empty() }

fn date_same(x: &Row, y: &Row) -> Option<bool> { day(x.date, y.date) }

#[allow(clippy::too_many_arguments)]
fn weigh(e: &Engine, c: &Counts, r: &Answer, x: &Row, y: &Row, n: f64, other: f64, cols: Cols, held: &Held) -> Option<Cand> {
    let both = |p: Option<u64>, q: Option<u64>| Some(p? == q?);
    let (ph, id, em, co, ib) = (both(x.phone, y.phone), both(x.id, y.id), both(x.email, y.email), both(x.code, y.code), both(x.iban, y.iban));
    let da = date_same(x, y);
    let amount = if cols.amounts { amounts_same(x, y) } else { None };
    let hard = ph == Some(true) || id == Some(true) || em == Some(true) || co == Some(true) || ib == Some(true);
    let mut rule = r.dec;
    if rule == Dec::Different && !exact(x, y) {
        // Hari B K and Hari Bk
        if x.text.len() > 5 && x.text.replace(' ', "") == y.text.replace(' ', "") { return Some(Cand { a: 0, b: 0, odds: 4000.0 / other.max(1.0), rule: Dec::Ask, hard, against: false, amount }); }
        // The same account or number under another name: a spelling that we do not know, a marriage, or father and son. Never "same", but always a question.
        if !hard { return None; }
        let strong = r.own || id == Some(true) || em == Some(true) || co == Some(true) || ib == Some(true);
        return Some(Cand { a: 0, b: 0, odds: if strong { 1.0 } else { 0.2 }, rule: Dec::Different, hard: false, against: true, amount });
    }
    let mut s = bits(e, c, r, x, y, n);
    if hard { s += 25.0; if r.own { rule = Dec::Same; } }
    if ph == Some(false) {
        s -= 4.0;
        // two names are not much: another number is a reason to look
        if !hard && r.agree.len() <= 2 && matches!(x.who, Who::Person(_)) { rule = Dec::Ask; }
    }
    let mut against = false;
    if da == Some(true) { s += 10.0; if r.own && r.agree.len() >= 2 { rule = Dec::Same; } }
    if da == Some(false) && cols.dates { s -= 8.0; against = true; }
    if id == Some(false) && cols.ids { s -= 8.0; against = true; }
    if co == Some(false) && cols.codes { s -= 8.0; against = true; }
    // somebody else has this account
    if !hard && held.elsewhere(x, y) { s -= 8.0; against = true; }
    // The very same letters in both lists. Nobody who compares two lists expects a question here, unless another column speaks against it.
    if exact(x, y) && !against && ph != Some(false) { s += 12.0; rule = Dec::Same; }
    Some(Cand { a: 0, b: 0, odds: PARTNER * s.exp2() / other.max(1.0), rule, hard: hard || da == Some(true), against, amount })
}

/// Rows with the same whole name in one list.
fn doubles(rows: &mut [Row]) -> Vec<Double> {
    let mut m: Map<u64, Vec<usize>> = Map::default();
    for (i, r) in rows.iter().enumerate() { if r.key != 0 { m.entry(r.key).or_default().push(i); } }
    let mut v: Vec<Double> = vec![];
    for g in m.into_values().filter(|g| g.len() > 1) {
        for i in &g { rows[*i].twice = true; }
        let f = &rows[g[0]];
        let same = g[1..].iter().all(|i| { let r = &rows[*i]; f.phone.is_some() && r.phone == f.phone || f.id.is_some() && r.id == f.id || f.email.is_some() && r.email == f.email || f.code.is_some() && r.code == f.code || f.iban.is_some() && r.iban == f.iban });
        // the very same entry twice is one person, so its partner is not in doubt
        v.push(Double { rows: g, same });
    }
    v.sort_by_key(|d| d.rows[0]);
    v
}

/// The same person twice in one list under two spellings: the mobile number, the account or the ID is the same, and the names fit.
fn repeated(e: &mut Engine, rows: &[Row], v: &mut Vec<Double>) {
    let mut had: std::collections::HashSet<(usize, usize)> = v.iter().flat_map(|d| d.rows[1..].iter().map(|i| (d.rows[0], *i))).collect();
    for k in 0..5 {
        let mut m: Map<u64, Vec<usize>> = Map::default();
        for (i, r) in rows.iter().enumerate() { if let Some(x) = Held::of(r)[k].filter(|_| r.key != 0) { m.entry(x).or_default().push(i); } }
        for g in m.into_values().filter(|g| g.len() > 1) {
            if g[1..].iter().all(|i| had.contains(&(g[0], *i))) || !g[1..].iter().all(|i| compare(e, &rows[g[0]], &rows[*i], false).0.dec != Dec::Different) { continue; }
            had.extend(g[1..].iter().map(|i| (g[0], *i)));
            v.push(Double { rows: g, same: true });
        }
    }
    v.sort_by_key(|d| d.rows[0]);
}

#[allow(clippy::too_many_arguments)]
fn settle(e: &mut Engine, a: &[Row], b: &[Row], plain: Vec<(u32, u32)>, mut cands: Vec<Cand>, decided: &Decided, out: &mut Outcome, cols: Cols, heads: [[String; 2]; 2]) {
    let (mut ta, mut tb) = (vec![false; a.len()], vec![false; b.len()]);
    // rows for which a fitting row has the same amount
    let rivals = |cands: &[Cand]| -> (Vec<bool>, Vec<bool>) {
        let (mut ra, mut rb) = (vec![false; a.len()], vec![false; b.len()]);
        for c in cands { if c.amount == Some(true) && c.rule != Dec::Different { ra[c.a as usize] = true; rb[c.b as usize] = true; } }
        (ra, rb)
    };
    let chance = |cands: &[Cand], amounts: bool| -> Vec<f64> {
        let (ra, rb) = rivals(cands);
        // the same letters with another salary stand behind another spelling with the same salary
        let odds = |c: &Cand| c.odds * match c.amount { Some(true) if amounts => 20.0, Some(false) if amounts => if ra[c.a as usize] || rb[c.b as usize] { 0.0001 } else { 0.1 }, _ => 1.0 };
        let (mut sa, mut sb) = (vec![0f64; a.len()], vec![0f64; b.len()]);
        for c in cands { sa[c.a as usize] += odds(c); sb[c.b as usize] += odds(c); }
        cands.iter().map(|c| odds(c) / (1.0 + sa[c.a as usize] + sb[c.b as usize] - odds(c))).collect()
    };
    let mut same: Vec<(u32, u32, f64)> = plain.into_iter().map(|(i, j)| (i, j, 1.0)).collect();
    for _ in 0..4 {
        let p = chance(&cands, false);
        let (ra, rb) = rivals(&cands);
        let mut order: Vec<usize> = (0..cands.len()).filter(|i| {
            let c = &cands[*i];
            let twice = (a[c.a as usize].twice || b[c.b as usize].twice) && !c.hard;
            let rival = c.amount == Some(false) && !c.hard && (ra[c.a as usize] || rb[c.b as usize]);
            c.rule == Dec::Same && !c.against && !twice && !rival && (p[*i] >= SURE || c.odds >= DECIDED)
        }).collect();
        order.sort_by(|x, y| p[*y].total_cmp(&p[*x]).then((cands[*x].a, cands[*x].b).cmp(&(cands[*y].a, cands[*y].b))));
        let mut any = false;
        for i in order {
            let c = &cands[i];
            if ta[c.a as usize] || tb[c.b as usize] { continue; }
            ta[c.a as usize] = true;
            tb[c.b as usize] = true;
            same.push((c.a, c.b, p[i]));
            any = true;
        }
        if !any { break; }
        cands.retain(|c| !ta[c.a as usize] && !tb[c.b as usize]);
    }
    let p = chance(&cands, true);
    // the questions: the best proposals for each row
    let mut by_a: Map<u32, Vec<usize>> = Map::default();
    let mut fits_b: Map<u32, u32> = Map::default();
    for (i, c) in cands.iter().enumerate() { by_a.entry(c.a).or_default().push(i); if c.rule != Dec::Different { *fits_b.entry(c.b).or_default() += 1; } }
    // for each row of a with a question: all rows that fit, the best first
    let mut fit: Map<u32, Vec<(u32, f64, bool)>> = Map::default();
    // how much a question is worth: the chance of a yes; the same phone or number with another name comes near the front
    let mut worth: Vec<(f64, u32)> = vec![];
    for (i, mut v) in by_a {
        v.sort_by(|x, y| p[*y].total_cmp(&p[*x]));
        let best = p[v[0]];
        // Companies that share only the business with this one are no help beside a much better row. Names of people are all shown.
        if matches!(a[i as usize].who, Who::Company(_)) { v.retain(|x| p[*x] >= best * 0.05); }
        let mut asked = vec![false; v.len()];
        let odd = v.iter().any(|x| cands[*x].rule == Dec::Different);
        for (n, x) in v.iter().enumerate() {
            if n >= PROPOSALS || n > 0 && p[*x] < best * 0.08 { break; }
            let c = &cands[*x];
            // hopeless: a common short name that fits to very many rows
            if p[*x] < 0.02 && c.rule != Dec::Different { continue; }
            asked[n] = true;
        }
        if asked.contains(&true) { worth.push((if odd { best.max(0.5) } else { best }, i)); fit.insert(i, v.iter().zip(&asked).map(|(x, y)| (cands[*x].b, p[*x], *y)).collect()); }
    }
    let later = later(worth, a.len().max(b.len()));
    let mut tell = |i: u32, j: u32, p: f64, dec: Dec, others: usize| -> (Vec<Fact>, String) {
        let (x, y) = (&a[i as usize], &b[j as usize]);
        let (r, at) = compare(e, x, y, true);
        let mut f = r.facts;
        if dec == Dec::Same { f.retain(|f| f.code != "short"); if r.dec != Dec::Same && exact(x, y) { f.retain(|f| f.code == "all_agree"); f.push(Fact::new("written_same")); } }
        if at != (0, 0) { f.push(Fact::new("by_column").words(&heads[0][at.0], &heads[1][at.1])); }
        let key = if x.alone && y.alone { pair_key(x, y) } else { String::new() };
        if decided.contains_key(&key) { f.push(Fact::new("decided")); }
        let both = |p: Option<u64>, q: Option<u64>| Some(p? == q?);
        match both(x.phone, y.phone) { Some(true) => f.push(Fact::new("phone_same")), Some(false) => f.push(Fact::new("phone_other")), _ => {} }
        match both(x.id, y.id) { Some(true) => f.push(Fact::new("id_same")), Some(false) if cols.ids => f.push(Fact::new("id_other")), _ => {} }
        match both(x.code, y.code) { Some(true) => f.push(Fact::new("code_same")), Some(false) if cols.codes => f.push(Fact::new("codes_differ")), _ => {} }
        if both(x.iban, y.iban) == Some(true) { f.push(Fact::new("iban_same")); }
        if both(x.email, y.email) == Some(true) { f.push(Fact::new("email_same")); }
        match date_same(x, y) { Some(true) => f.push(Fact::new("date_same")), Some(false) if cols.dates => f.push(Fact::new("date_other")), _ => if day_maybe(x.date, y.date) { f.push(Fact::new("date_maybe")) } }
        if let (Some(t), Some(u)) = (x.town, y.town) { f.push(if t == u { Fact::new("town_same") } else { Fact::new("town_other").words(&x.town_text, &y.town_text) }); }
        if dec == Dec::Ask {
            if r.dec == Dec::Different && x.text.replace(' ', "") == y.text.replace(' ', "") { f.retain(|f| f.code != "different" && f.code != "lookalike"); f.push(Fact::new("spaces")); }
            if cols.amounts { match amounts_same(x, y) { Some(true) => f.push(Fact::new("amount_same")), Some(false) => f.push(Fact::new("amount_other")), None => {} } }
            if x.twice { f.push(Fact::new("twice").list('a')); }
            if y.twice { f.push(Fact::new("twice").list('b')); }
            let back = fits_b.get(&j).copied().unwrap_or(1).max(1) as usize - 1;
            if others > 0 { f.push(Fact::new("others_fit").words(&others.to_string(), "").list('b')); }
            else if back > 0 { f.push(Fact::new("others_fit").words(&back.to_string(), "").list('a')); }
            else if r.dec == Dec::Same && !x.twice && !y.twice && p < SURE { f.push(Fact::new("common")); }
        }
        (f, key)
    };
    let mut pairs: Vec<Pair> = same.into_iter().map(|(i, j, p)| { let (facts, key) = tell(i, j, p, Dec::Same, 0); Pair { a: i as usize, b: j as usize, dec: Dec::Same, score: p.min(1.0), facts, key, later: false, fits: vec![], more: 0 } }).collect();
    for (i, v) in &fit {
        let told: Vec<Fit> = v.iter().take(FITS).map(|(j, p, _)| { let (facts, key) = tell(*i, *j, *p, Dec::Ask, v.len() - 1); Fit { b: *j as usize, score: p.min(1.0), facts, key } }).collect();
        for (n, (j, p, _)) in v.iter().enumerate().take(PROPOSALS).filter(|x| x.1.2) {
            let mut fits = told.clone();
            fits[..=n].rotate_right(1);
            debug_assert_eq!(fits[0].b, *j as usize);
            pairs.push(Pair { a: *i as usize, b: *j as usize, dec: Dec::Ask, score: p.min(1.0), facts: fits[0].facts.clone(), key: fits[0].key.clone(), later: later.contains(i), fits, more: v.len().saturating_sub(FITS) });
        }
    }
    out.pairs = pairs;
    out.pairs.sort_by(|x, y| x.a.cmp(&y.a).then(y.score.total_cmp(&x.score)).then(x.b.cmp(&y.b)));
}

/// The rows whose questions are not asked first: at most one question for 20 rows, the best chance first.
pub fn later(mut worth: Vec<(f64, u32)>, rows: usize) -> std::collections::HashSet<u32> {
    worth.sort_by(|x, y| y.0.total_cmp(&x.0).then(x.1.cmp(&y.1)));
    worth.iter().skip((rows / ROWS_FOR_ONE_QUESTION).max(QUESTIONS_AT_LEAST)).map(|x| x.1).collect()
}
