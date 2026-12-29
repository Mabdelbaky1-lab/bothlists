//! Lists without names: invoices, items, orders, staff numbers. A code names one thing, so equal after cleaning is "same".
//! One digit swapped, wrong, missing or too many, O for 0, I for 1 and zeros lost in front are asked, never decided.

use crate::lists::{self, amount, dates, day, day_maybe, Decided, Double, Fit, List, Outcome, Pair, Role, FITS, PROPOSALS};
use crate::person::Answer;
use crate::reason::{Dec, Fact};
use crate::text;
use crate::words::{hash, holes, Map};

/// The order in which a column is taken to compare lists without names.
pub const KEYS: [Role; 5] = [Role::Code, Role::Id, Role::Iban, Role::Email, Role::Phone];

/// One code in its common forms.
#[derive(Clone, Debug, Default)]
pub struct Code {
    pub show: String,
    /// Letters and digits only, capital letters, Western digits.
    pub bare: String,
    /// Without spaces and hyphens, but with all other signs.
    clean: String,
    /// The parts between the signs: INV, 2026, 001
    parts: Vec<String>,
    /// A sign other than space and hyphen stands in it.
    signs: bool,
    dot: bool,
    /// Where hyphens and points cut the digits: 2026-1-11 and 2026-11-1 are two numbers. Empty if nothing is cut.
    split: Vec<usize>,
}

pub fn code(s: &str) -> Code {
    let mut c = Code { show: s.trim().to_string(), ..Default::default() };
    let mut part = String::new();
    for x in s.trim().chars() {
        let y = text::digit(x).or_else(|| text::arabic_letter(x)).or_else(|| if x.is_alphanumeric() { x.to_uppercase().next() } else { None });
        if let Some(y) = y { c.bare.push(y); c.clean.push(y); part.push(y); continue; }
        if text::dropped(x) { continue; }
        if !part.is_empty() { c.parts.push(std::mem::take(&mut part)); }
        if !x.is_whitespace() && c.bare.ends_with(|x: char| x.is_ascii_digit()) { if c.split.last() != Some(&c.bare.len()) { c.split.push(c.bare.len()); } }
        if x.is_whitespace() || matches!(x, '#' | '№' | '-' | '‐' | '‑' | '‒' | '–' | '—' | '−') { continue; }
        c.clean.push(x);
        c.signs = true;
        if x == '.' { c.dot = true; }
    }
    if !part.is_empty() { c.parts.push(part); }
    // a sign at the very end cuts nothing
    if c.split.last() == Some(&c.bare.len()) { c.split.pop(); }
    c
}
fn by_role(s: &str, role: Role) -> Code {
    let s = s.trim();
    match role {
        // 07700 900141 and +44 7700 900141
        Role::Phone => { let k = lists::phone(s).map_or(String::new(), |p| p.to_string()); Code { show: s.into(), clean: k.clone(), parts: vec![k.clone()], bare: k, signs: false, dot: false, split: vec![] } }
        // here a hyphen or a point is a part of the address
        Role::Email => { let k: String = s.chars().filter(|c| !c.is_whitespace() && !text::dropped(*c)).collect::<String>().to_lowercase(); Code { show: s.into(), clean: k.clone(), parts: vec![k.clone()], bare: k, signs: false, dot: false, split: vec![] } }
        // 5,500.00 = 5500
        Role::Amount => { let k = amount(s).map_or_else(|| code(s).bare, |x| format!("{x:.2}").trim_end_matches('0').trim_end_matches('.').to_string()); Code { show: s.into(), clean: k.clone(), parts: vec![k.clone()], bare: k, signs: false, dot: false, split: vec![] } }
        // spaces and signs mean nothing in an account or an ID number
        Role::Iban | Role::Id => Code { split: vec![], ..code(s) },
        _ => code(s),
    }
}

/// Zeros in front, also behind the letters: 0012 = 12, INV0012 = INV12
fn no_zeros(s: &str) -> String {
    let at = s.find(|c: char| c.is_ascii_digit()).unwrap_or(0);
    let (p, d) = s.split_at(at);
    let r = d.trim_start_matches('0');
    if r.is_empty() { s.to_string() } else { format!("{p}{r}") }
}
/// The number behind the letters, without zeros in front: INV020729 and 20729 give 20729.
fn tail(s: &str) -> Option<&str> {
    let d = s.trim_start_matches(|c: char| !c.is_ascii_digit());
    let r = d.trim_start_matches('0');
    (!r.is_empty() && d.chars().all(|c| c.is_ascii_digit())).then_some(r)
}
fn no_letters(s: &str) -> String { s.chars().map(|c| match c { 'O' => '0', 'I' | 'L' => '1', c => c }).collect() }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How { Same, Marks, Zeros, Bare, Letters, Swapped, Gap, Other }
impl How {
    /// The chance before we look at anything else: one other digit is most often another invoice.
    fn odds(self) -> f64 { match self { How::Same => 1e9, How::Marks | How::Zeros | How::Letters => 9.0, How::Bare => 6.0, How::Swapped => 1.5, How::Gap => 1.0, How::Other => 0.4 } }
}

pub fn compare(a: &Code, b: &Code) -> Option<How> {
    if a.bare.is_empty() || b.bare.is_empty() { return None; }
    if a.bare == b.bare {
        let one = (!a.signs || !b.signs) && !(a.dot || b.dot);
        let moved = !a.split.is_empty() && !b.split.is_empty() && a.split != b.split;
        return Some(if moved { How::Marks } else if a.clean == b.clean || a.parts == b.parts || one { How::Same } else { How::Marks });
    }
    if no_zeros(&a.bare) == no_zeros(&b.bare) { return Some(How::Zeros); }
    if no_letters(&a.bare) == no_letters(&b.bare) { return Some(How::Letters); }
    let digit = |c: &Code| c.bare.starts_with(|c: char| c.is_ascii_digit());
    if digit(a) != digit(b) && tail(&a.bare).is_some() && tail(&a.bare) == tail(&b.bare) { return Some(How::Bare); }
    let (x, y): (Vec<char>, Vec<char>) = (a.bare.chars().collect(), b.bare.chars().collect());
    // short numbers and plain words have too many neighbours
    if x.len().min(y.len()) < 4 || x.len().abs_diff(y.len()) > 1 || !x.iter().any(|c| c.is_ascii_digit()) { return None; }
    let p = x.iter().zip(&y).take_while(|c| c.0 == c.1).count();
    let s = x[p..].iter().rev().zip(y[p..].iter().rev()).take_while(|c| c.0 == c.1).count();
    match (x.len() - p - s, y.len() - p - s) {
        (2, 2) if x[p] == y[p + 1] && x[p + 1] == y[p] => Some(How::Swapped),
        (1, 1) => Some(How::Other),
        (0, 1) | (1, 0) => Some(How::Gap),
        _ => None,
    }
}

fn fact(how: How, a: &Code, b: &Code, role: Role) -> Fact {
    let code = match how {
        How::Same => return Fact::new(match role { Role::Phone => "phone_same", Role::Email => "email_same", Role::Iban => "iban_same", Role::Id => "id_same", Role::Amount => "amount_same", _ => "code_same" }),
        How::Marks => "code_marks", How::Zeros => "code_zeros", How::Bare => "code_bare", How::Letters => "code_letters", How::Swapped => "code_swapped", How::Gap => "code_gap", How::Other => "code_other",
    };
    // "digit" or "character"?
    let (x, y): (Vec<char>, Vec<char>) = (a.bare.chars().collect(), b.bare.chars().collect());
    let p = x.iter().zip(&y).take_while(|c| c.0 == c.1).count();
    let digit = |v: &[char]| v.get(p).is_none_or(|c| c.is_ascii_digit());
    Fact::new(code).words(&a.show, &b.show).at(if digit(&x) && digit(&y) { "digit" } else { "" })
}

/// Two codes alone.
pub fn pair(a: &str, b: &str) -> Answer {
    let (x, y) = (code(a), code(b));
    let how = compare(&x, &y);
    let (dec, score) = match how { Some(How::Same) => (Dec::Same, 1.0), Some(h) => (Dec::Ask, (h.odds() / (1.0 + h.odds())) as f32), None => (Dec::Different, 0.0) };
    let f = how.map_or_else(|| if x.bare.is_empty() || y.bare.is_empty() { Fact::new("empty") } else { Fact::new("different").words(&x.show, &y.show) }, |h| fact(h, &x, &y, Role::Code));
    Answer { dec, score, facts: vec![f], agree: vec![], missing: 0, own: how.is_some() }
}

/// The column that is compared in each list: the first kind that both have. Without such a pair, the first one of each.
pub fn columns(a: &[Role], b: &[Role]) -> Option<(usize, usize, Role)> {
    let at = |l: &[Role], r: Role| l.iter().position(|x| *x == r);
    for r in KEYS { if let (Some(i), Some(j)) = (at(a, r), at(b, r)) { return Some((i, j, r)); } }
    // "Invoice" in one list and "Number" in the other can still be the same thing; an address or a phone number cannot
    let any = |l: &[Role]| KEYS[..3].iter().find_map(|r| at(l, *r));
    if let (Some(i), Some(j)) = (any(a), any(b)) { return Some((i, j, Role::Code)); }
    // two columns of numbers and nothing else
    let sum = |l: &[Role]| any(l).or_else(|| at(l, Role::Amount));
    Some((sum(a)?, sum(b)?, Role::Amount))
}

/// The memory key of two rows.
pub fn key(a: &str, b: &str, role: Role) -> String { lists::fingerprint(mark(&by_role(a, role)), mark(&by_role(b, role))) }
fn mark(c: &Code) -> lists::Print { lists::print(&if c.split.is_empty() { format!("#{}", c.bare) } else { format!("#{}|{:?}", c.bare, c.split) }) }

struct Row { code: Code, amount: Option<f64>, date: Option<[u32; 2]>, twice: bool }

fn read(l: &List, at: usize, role: Role) -> Vec<Row> {
    let col = |r: Role| l.roles.iter().position(|x| *x == r);
    let (ca, cd) = (col(Role::Amount), col(Role::Date));
    let mut days = dates(&l.rows, cd).into_iter();
    l.rows.iter().map(|r| {
        let cell = |c: Option<usize>| c.and_then(|c| r.get(c)).map_or("", |x| x.trim());
        Row { code: by_role(cell(Some(at)), role), amount: if role == Role::Amount { None } else { amount(cell(ca)) }, date: days.next().flatten(), twice: false }
    }).collect()
}

fn same_date(x: &Row, y: &Row) -> Option<bool> { day(x.date, y.date) }
fn same_amount(x: &Row, y: &Row) -> Option<bool> { Some((x.amount? - y.amount?).abs() < 0.005) }
/// What the other columns say, as a factor.
fn others(x: &Row, y: &Row) -> f64 {
    (match same_amount(x, y) { Some(true) => 8.0, Some(false) => 0.4, None => 1.0 }) * match same_date(x, y) { Some(true) => 3.0, Some(false) => 0.6, None => 1.0 }
}

pub fn run(la: &List, lb: &List, decided: &Decided) -> Result<Outcome, String> {
    let (ca, cb, role) = columns(&la.roles, &lb.roles).ok_or_else(|| "the lists have no names and no column with codes or numbers in both".to_string())?;
    let (mut a, mut b) = (read(la, ca, role), read(lb, cb, role));
    let mut out = Outcome { kind: Some(crate::Kind::Code), by: Some((ca, cb, role)), ..Default::default() };
    let mut groups: [Map<String, Vec<usize>>; 2] = Default::default();
    for (side, rows) in [&mut a, &mut b].into_iter().enumerate() {
        for (i, r) in rows.iter().enumerate() { if !r.code.bare.is_empty() { groups[side].entry(r.code.bare.clone()).or_default().push(i); } }
        let mut same: Map<(&str, &[usize]), Vec<usize>> = Map::default();
        for (i, r) in rows.iter().enumerate() { if !r.code.bare.is_empty() { same.entry((&r.code.bare, &r.code.split)).or_default().push(i); } }
        let same: Vec<Vec<usize>> = same.into_values().filter(|g| g.len() > 1).collect();
        for g in &same {
            for i in g { rows[*i].twice = true; }
            out.doubles[side].push(Double { rows: g.clone(), same: true });
        }
        out.doubles[side].sort_by_key(|d| d.rows[0]);
    }
    let (mut ta, mut tb) = (vec![false; a.len()], vec![false; b.len()]);
    let mut done: Vec<(usize, usize, Option<How>, bool)> = vec![];
    // An answer belongs to one pair of rows. If a number stands twice in a list, nobody knows which of the two was meant.
    let alone = |x: usize, y: usize| !a[x].twice && !b[y].twice;
    let say = |x: usize, y: usize, out: &mut Outcome| -> Option<bool> {
        if decided.is_empty() || !alone(x, y) { return None; }
        let k = lists::fingerprint(mark(&a[x].code), mark(&b[y].code));
        let d = decided.get(&k).copied();
        if d.is_some() { out.used.push(k); }
        d
    };

    // 1. the same code. If it stands several times, the rows with the same amount and date belong together.
    let mut asks: Vec<(usize, usize, How, f64)> = vec![];
    for (i, x) in a.iter().enumerate() {
        if ta[i] || x.code.bare.is_empty() { continue; }
        let Some(gb) = groups[1].get(&x.code.bare) else { continue };
        let ga = &groups[0][&x.code.bare];
        let mut v: Vec<((bool, bool, f64), usize, usize, How)> = vec![];
        for &p in ga.iter().filter(|p| !ta[**p]).take(200) { for &q in gb.iter().filter(|q| !tb[**q]).take(200) {
            out.compared += 1;
            if let Some(h) = compare(&a[p].code, &b[q].code) { v.push(((h == How::Same, a[p].code.clean == b[q].code.clean, others(&a[p], &b[q])), p, q, h)); }
        } }
        // what is written in the same way goes together first: 1/2026 with 1/2026, not with 12026
        v.sort_by(|x, y| (y.0.0, y.0.1).cmp(&(x.0.0, x.0.1)).then(y.0.2.total_cmp(&x.0.2)).then((x.1, x.2).cmp(&(y.1, y.2))));
        for (_, p, q, h) in v {
            if ta[p] || tb[q] { continue; }
            let d = if h == How::Same && ga.len() * gb.len() == 1 || h != How::Same { say(p, q, &mut out) } else { None };
            if d == Some(false) { continue; }
            if h == How::Same || d == Some(true) { ta[p] = true; tb[q] = true; done.push((p, q, Some(h), d == Some(true))); } else { asks.push((p, q, h, h.odds() * others(&a[p], &b[q]))); }
        }
    }

    // pairs that the person made by hand last time
    let prints = |r: &[Row]| r.iter().map(|r| mark(&r.code)).collect::<Vec<_>>();
    if !decided.is_empty() { for (i, j, key) in lists::by_hand(&prints(&a), &prints(&b), decided, &out.used) {
        if ta[i] || tb[j] || a[i].code.bare.is_empty() || b[j].code.bare.is_empty() || !alone(i, j) { continue; }
        (ta[i], tb[j]) = (true, true);
        out.used.push(key);
        done.push((i, j, compare(&a[i].code, &b[j].code), true));
    } }

    // 2. what is left: one slip away from a code that is left on the other side
    const FAR: usize = 300;
    let mut near: Map<u64, Vec<u32>> = Map::default();
    let forms = |c: &Code| { let mut v = if c.bare.chars().count() <= 40 { holes(&c.bare) } else { vec![] }; v.push(hash(&format!("0{}", no_zeros(&c.bare)))); v.push(hash(&format!("O{}", no_letters(&c.bare)))); if let Some(t) = tail(&c.bare) { v.push(hash(&format!("N{t}"))); } v };
    // all codes of both lists, to see whether the numbers stand close together
    let mut codes: Vec<(&Code, Option<usize>, &[Row])> = vec![];
    for (side, rows) in [&a, &b].into_iter().enumerate() { for (i, r) in rows.iter().enumerate() {
        if r.code.bare.is_empty() { continue; }
        let free = side == 1 && !tb[i];
        if !free && groups[side][&r.code.bare][0] != i || side == 1 && !free && groups[0].contains_key(&r.code.bare) { continue; }
        for h in forms(&r.code) { let v = near.entry(h).or_default(); if v.len() < FAR { v.push(codes.len() as u32); } }
        codes.push((&r.code, free.then_some(i), rows.as_slice()));
    } }
    let mut seen = vec![u32::MAX; codes.len()];
    // Do the codes of one list alone differ by one digit all the time? Then such a neighbour is chance.
    let crowded = [&a, &b].into_iter().any(|rows| rows.len() >= 50 && {
        let step = rows.len() / 50;
        let near_one = |r: &Row| forms(&r.code).iter().any(|h| near.get(h).into_iter().flatten().any(|k| { let c = codes[*k as usize]; std::ptr::eq(c.2, rows.as_slice()) && c.0.bare != r.code.bare && compare(&r.code, c.0) == Some(How::Other) }));
        rows.iter().step_by(step).filter(|r| near_one(r)).count() * 10 > rows.len() / step
    });
    for (i, x) in a.iter().enumerate() {
        if ta[i] || x.code.bare.is_empty() { continue; }
        let (mut v, mut close) = (vec![], 0);
        for h in forms(&x.code) { for &k in near.get(&h).into_iter().flatten() {
            if seen[k as usize] == i as u32 { continue; }
            seen[k as usize] = i as u32;
            let (c, free, _) = codes[k as usize];
            if c.bare == x.code.bare { continue; }
            out.compared += 1;
            let Some(how) = compare(&x.code, c) else { continue };
            if how == How::Other { close += 1; }
            // among sums of money one other digit is simply another sum
            if role == Role::Amount && how != How::Swapped { continue; }
            if let Some(j) = free { if how != How::Same { v.push((j, how)); } }
        } }
        for (j, how) in v {
            let o = others(x, &b[j]);
            // In a row of numbers (1001, 1002, 1003...) the next number is simply another invoice, and so is one with another amount.
            if how == How::Other && (o < 1.0 || (close > 3 || crowded) && o <= 1.0) || how == How::Swapped && (close > 3 || crowded) && o < 1.0 { continue; }
            match say(i, j, &mut out) {
                Some(false) => {}
                Some(true) => if !ta[i] && !tb[j] { ta[i] = true; tb[j] = true; done.push((i, j, Some(how), true)); },
                None => asks.push((i, j, how, how.odds() * o)),
            }
        }
    }
    asks.retain(|x| !ta[x.0] && !tb[x.1]);
    let (mut sa, mut sb) = (vec![0f64; a.len()], vec![0f64; b.len()]);
    for x in &asks { sa[x.0] += x.3; sb[x.1] += x.3; }
    let mut by_a: Map<usize, Vec<(usize, How, f64)>> = Map::default();
    for x in &asks { by_a.entry(x.0).or_default().push((x.1, x.2, x.3 / (1.0 + sa[x.0] + sb[x.1] - x.3))); }
    let mut worth: Vec<(f64, u32)> = vec![];
    for (i, v) in &mut by_a { v.sort_by(|x, y| y.2.total_cmp(&x.2).then(x.0.cmp(&y.0))); worth.push((v[0].2, *i as u32)); }
    let later = lists::later(worth, a.len().max(b.len()));

    let tell = |i: usize, j: usize, how: Option<How>, by_you: bool| {
        let (x, y) = (&a[i], &b[j]);
        let mut f: Vec<Fact> = how.map(|h| fact(h, &x.code, &y.code, role)).into_iter().collect();
        if by_you { f.push(Fact::new("decided")); }
        match same_amount(x, y) { Some(true) => f.push(Fact::new("amount_same")), Some(false) => f.push(Fact::new("amount_other")), None => {} }
        match same_date(x, y) { Some(true) => f.push(Fact::new("date_same")), Some(false) => f.push(Fact::new("date_other")), None => if day_maybe(x.date, y.date) { f.push(Fact::new("date_maybe")) } }
        if x.twice { f.push(Fact::new("code_twice").list('a')); }
        if y.twice { f.push(Fact::new("code_twice").list('b')); }
        (f, if alone(i, j) { lists::fingerprint(mark(&x.code), mark(&y.code)) } else { String::new() })
    };
    for (i, j, how, you) in done { let (facts, key) = tell(i, j, how, you); out.pairs.push(Pair { a: i, b: j, dec: Dec::Same, score: 1.0, facts, key, later: false, fits: vec![], more: 0 }); }
    for (i, v) in &by_a {
        for n in 0..v.len().min(PROPOSALS) {
            if n > 0 && v[n].2 < v[0].2 * 0.08 { break; }
            let order = std::iter::once(n).chain((0..v.len()).filter(|k| *k != n)).take(FITS);
            let fits: Vec<Fit> = order.map(|k| { let (j, how, p) = v[k]; let (facts, key) = tell(*i, j, Some(how), false); Fit { b: j, score: p, facts, key } }).collect();
            let mut facts = fits[0].facts.clone();
            if v.len() > 1 { facts.push(Fact::new("others_fit").words(&(v.len() - 1).to_string(), "").list('b')); }
            out.pairs.push(Pair { a: *i, b: v[n].0, dec: Dec::Ask, score: v[n].2, facts, key: fits[0].key.clone(), later: later.contains(&(*i as u32)), fits, more: v.len().saturating_sub(FITS) });
        }
    }
    out.pairs.sort_by(|x, y| x.a.cmp(&y.a).then(y.score.total_cmp(&x.score)));
    Ok(out)
}

/// Does this column hold codes? Enough letters and digits without a text around them, and nearly every cell another one.
pub fn looks_like_codes(cells: &[&str]) -> bool {
    let v: Vec<&&str> = cells.iter().filter(|x| !x.trim().is_empty()).collect();
    if v.is_empty() { return false; }
    let good = v.iter().filter(|x| { let c = code(x); let n = c.bare.chars().count(); let d = c.bare.chars().filter(|c| c.is_ascii_digit()).count(); (1..=40).contains(&n) && d * 5 >= n && c.parts.len() <= 6 }).count();
    let mut u: Vec<String> = v.iter().map(|x| code(x).bare).collect();
    u.sort_unstable();
    u.dedup();
    good * 10 >= v.len() * 8 && u.len() * 2 > v.len()
}
/// 1, 2, 3, 4: only the number of the row.
pub fn running(cells: &[&str]) -> bool {
    let v: Vec<Option<u64>> = cells.iter().filter(|x| !x.trim().is_empty()).map(|x| x.trim().chars().map(text::digit).collect::<Option<String>>().and_then(|d| d.parse().ok())).collect();
    v.len() > 1 && v[0].is_some_and(|x| x <= 1) && v.windows(2).all(|w| matches!((w[0], w[1]), (Some(p), Some(q)) if q == p + 1))
}
