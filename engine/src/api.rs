//! One door: JSON in, JSON out. The page and every other program use only this.
//!
//! {"op":"pair","kind":"person","a":"...","b":"..."}
//! {"op":"columns","rows":[["No","Name"],["1","..."]]}                 the first row holds the headings
//! {"op":"lists","kind":"auto","a":{"rows":[...],"roles":["other","name"]},"b":{...},"decided":{"key":"same"}}
//!                                                                      kind: person, company, code, auto
//! {"op":"key","a":{"row":[...],"roles":[...]},"b":{...}}              the memory key of two rows, for a match by hand
//! {"op":"find","text":"yas","list":{"rows":[...],"roles":[...]},"most":20}     without "list": in the last list again
//! {"op":"equal","pairs":[["town","Riyadh","الرياض"],["amount","5,500.00","٥٥٠٠"]]}
//!
//! Rows count from 1: row 0 holds the headings.

use crate::json::{self, quote, Json};
use crate::equal;
use crate::lists::{self, Decided, List, Outcome, Role};
use crate::reason::{sentence, Dec, Fact};
use crate::{Engine, Kind};

pub fn facts(f: &[Fact], o: &mut String) {
    o.push('[');
    for (i, x) in f.iter().enumerate() {
        if i > 0 { o.push(','); }
        o.push_str("{\"code\":");
        quote(x.code, o);
        for (k, v) in [("a", x.a.as_str()), ("b", x.b.as_str()), ("place", x.place), ("list", if x.list == ' ' { "" } else if x.list == 'a' { "a" } else { "b" })] {
            if !v.is_empty() { o.push_str(&format!(",\"{k}\":")); quote(v, o); }
        }
        o.push_str(",\"en\":");
        quote(&x.english(), o);
        o.push_str(",\"ar\":");
        quote(&x.arabic(), o);
        o.push('}');
    }
    o.push(']');
}

fn answer(dec: Dec, score: f64, f: &[Fact], o: &mut String) {
    let (en, ar) = sentence(dec, f);
    o.push_str(&format!("\"answer\":\"{}\",\"score\":{:.3},\"en\":", dec.text(), score));
    quote(&en, o);
    o.push_str(",\"ar\":");
    quote(&ar, o);
    o.push_str(",\"facts\":");
    facts(f, o);
}

fn table(j: &Json, e: &Engine) -> List {
    let mut rows: Vec<Vec<String>> = j.get("rows").arr().iter().map(|r| r.arr().iter().map(|c| c.cell()).collect()).collect();
    let head = if rows.is_empty() { vec![] } else { rows.remove(0) };
    let mut l = List { head, rows, roles: vec![] };
    l.roles = j.get("roles").arr().iter().map(|r| Role::from(r.str())).collect();
    if l.roles.is_empty() { l.roles = lists::guess_roles(&l.head, &l.rows, e); }
    l
}

pub fn outcome(r: &Outcome, la: &List, lb: &List) -> String {
    let mut o = String::with_capacity(r.pairs.len() * 400 + 1000);
    let rows = |k: Dec, later: bool| { let mut v: Vec<usize> = r.pairs.iter().filter(|p| p.dec == k && p.later == later).map(|p| p.a).collect(); v.dedup(); v.len() };
    o.push_str(&format!("{{\"kind\":\"{}\",\"rows_a\":{},\"rows_b\":{},\"same\":{},\"questions\":{},\"later\":{},\"compared\":{},\"roles_a\":[", match r.kind { Some(Kind::Company) => "company", Some(Kind::Code) => "code", _ => "person" }, la.rows.len(), lb.rows.len(), rows(Dec::Same, false), rows(Dec::Ask, false), rows(Dec::Ask, true), r.compared));
    o.push_str(&la.roles.iter().map(|x| format!("\"{}\"", x.text())).collect::<Vec<_>>().join(","));
    o.push_str("],\"roles_b\":[");
    o.push_str(&lb.roles.iter().map(|x| format!("\"{}\"", x.text())).collect::<Vec<_>>().join(","));
    o.push(']');
    if let Some((i, j, role)) = r.by { o.push_str(&format!(",\"by\":{{\"a\":{i},\"b\":{j},\"role\":\"{}\"}}", role.text())); }
    for (n, d) in ["doubles_a", "doubles_b"].iter().zip(&r.doubles) {
        o.push_str(&format!(",\"{n}\":["));
        o.push_str(&d.iter().map(|x| format!("{{\"rows\":[{}],\"same\":{}}}", x.rows.iter().map(|i| (i + 1).to_string()).collect::<Vec<_>>().join(","), x.same)).collect::<Vec<_>>().join(","));
        o.push(']');
    }
    o.push_str(&format!(",\"used\":[{}]", r.used.iter().map(|k| format!("\"{k}\"")).collect::<Vec<_>>().join(",")));
    o.push_str(",\"pairs\":[");
    for (i, p) in r.pairs.iter().enumerate() {
        if i > 0 { o.push(','); }
        o.push_str(&format!("{{\"a\":{},\"b\":{},", p.a + 1, p.b + 1));
        answer(p.dec, p.score, &p.facts, &mut o);
        if p.later { o.push_str(",\"later\":true"); }
        o.push_str(",\"key\":");
        quote(&p.key, &mut o);
        if p.dec == Dec::Ask {
            o.push_str(",\"fits\":[");
            for (k, f) in p.fits.iter().enumerate() {
                if k > 0 { o.push(','); }
                o.push_str(&format!("{{\"b\":{},", f.b + 1));
                answer(Dec::Ask, f.score, &f.facts, &mut o);
                o.push_str(",\"key\":");
                quote(&f.key, &mut o);
                o.push('}');
            }
            o.push(']');
            if p.more > 0 { o.push_str(&format!(",\"more_fits\":{}", p.more)); }
        }
        o.push('}');
    }
    o.push_str("]}");
    o
}

pub fn run(e: &mut Engine, input: &str) -> String {
    match door(e, input) {
        Ok(s) => s,
        Err(m) => { let mut o = String::from("{\"error\":"); quote(&m, &mut o); o.push('}'); o }
    }
}

fn door(e: &mut Engine, input: &str) -> Result<String, String> {
    let j = json::parse(input)?;
    let kind = match j.get("kind").str() { "person" => Some(Kind::Person), "company" => Some(Kind::Company), "code" => Some(Kind::Code), "" | "auto" => None, k => return Err(format!("unknown kind: {k}")) };
    match j.get("op").str() {
        "pair" => {
            let (a, b) = (j.get("a").cell(), j.get("b").cell());
            let k = kind.unwrap_or(if e.business.looks_like_company(&a) || e.business.looks_like_company(&b) { Kind::Company } else { Kind::Person });
            let r = e.pair(k, &a, &b);
            let mut o = String::from("{");
            answer(r.dec, r.score as f64, &r.facts, &mut o);
            o.push('}');
            Ok(o)
        }
        "columns" => { let l = table(&j, e); Ok(format!("{{\"roles\":[{}]}}", l.roles.iter().map(|x| format!("\"{}\"", x.text())).collect::<Vec<_>>().join(","))) }
        "lists" => {
            let (a, b) = (table(j.get("a"), e), table(j.get("b"), e));
            let mut d = Decided::default();
            if let Json::Obj(v) = j.get("decided") { for (k, x) in v { match x.str() { "same" => { d.insert(k.clone(), true); } "different" => { d.insert(k.clone(), false); } _ => {} } } }
            let r = lists::run(e, &a, &b, kind, &d)?;
            Ok(outcome(&r, &a, &b))
        }
        "key" => {
            let one = |j: &Json| { let row: Vec<String> = j.get("row").arr().iter().map(|c| c.cell()).collect(); List { head: vec![String::new(); row.len()], rows: vec![row], roles: j.get("roles").arr().iter().map(|r| Role::from(r.str())).collect() } };
            let k = lists::row_key(e, &one(j.get("a")), &one(j.get("b")), kind)?;
            Ok(format!("{{\"key\":\"{k}\"}}"))
        }
        "find" => {
            let l = j.get("list");
            if *l != Json::Null { e.remember(l.get("rows").arr(), l.get("roles").arr()); }
            let most = if let Json::Num(n) = j.get("most") { (*n).clamp(1.0, 1000.0) as usize } else { 20 };
            let (v, all) = e.find(&j.get("text").cell(), most).ok_or("there is no list to search in")?;
            Ok(format!("{{\"rows\":[{}],\"found\":{all}}}", v.iter().map(|(r, s)| format!("{{\"row\":{r},\"score\":{s:.3}}}")).collect::<Vec<_>>().join(",")))
        }
        "equal" => {
            let v: Vec<&str> = j.get("pairs").arr().iter().map(|p| { let c = |i: usize| p.arr().get(i).map_or(String::new(), |x| x.cell()); match equal::equal(e, &c(0), &c(1), &c(2)) { Some(true) => "true", Some(false) => "false", None => "null" } }).collect();
            Ok(format!("{{\"equal\":[{}]}}", v.join(",")))
        }
        o => Err(format!("unknown op: {o}")),
    }
}

/// For the browser: `room` gives memory, `run` answers, and the answer lies at `answer_at` with `answer_size` bytes.
#[cfg(target_arch = "wasm32")]
pub mod door {
    use super::*;
    use std::cell::RefCell;
    thread_local! {
        static IN: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
        static OUT: RefCell<String> = const { RefCell::new(String::new()) };
        static ENGINE: RefCell<Option<Engine>> = const { RefCell::new(None) };
    }
    #[no_mangle]
    pub extern "C" fn room(n: usize) -> *mut u8 { IN.with(|v| { let mut v = v.borrow_mut(); v.clear(); v.resize(n, 0); v.as_mut_ptr() }) }
    #[no_mangle]
    pub extern "C" fn run() -> usize {
        let s = IN.with(|v| String::from_utf8_lossy(&std::mem::take(&mut *v.borrow_mut())).into_owned());
        let r = ENGINE.with(|e| super::run(e.borrow_mut().get_or_insert_with(Engine::new), &s));
        OUT.with(|o| { *o.borrow_mut() = r; o.borrow().len() })
    }
    #[no_mangle]
    pub extern "C" fn answer_at() -> *const u8 { OUT.with(|o| o.borrow().as_ptr()) }
}
