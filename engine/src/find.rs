//! Searches a list for a name, in both alphabets, also with half words: "yas" finds Yasser and ياسر.

use crate::json::Json;
use crate::lists::Role;
use crate::parse;
use crate::sound;
use crate::text;
use crate::words::{hash, Rel, Word};
use crate::Engine;

struct Line { words: Vec<u32>, first: u16, /// All cells of the row in the common form.
    cells: String, digits: String }
/// The last list that was searched.
pub struct Finder { mark: u64, lines: Vec<Line>, /// Every word once, with its place in `words`.
    all: Vec<u32> }

const NAMES: [Role; 5] = [Role::Name, Role::Father, Role::Grandfather, Role::Family, Role::Name2];

impl Engine {
    /// `rows` with the headings first. The work is done only once for a list.
    pub fn remember(&mut self, rows: &[Json], roles: &[Json]) {
        let mut mark = 7u64;
        for r in roles { mark = mark.rotate_left(9) ^ hash(r.str()); }
        for r in rows { for c in r.arr() { mark = mark.rotate_left(5).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ match c { Json::Str(s) => hash(s), c => hash(&c.cell()) }; } mark = mark.rotate_left(1); }
        if self.finder.as_ref().is_some_and(|f| f.mark == mark) { return; }
        let roles: Vec<Role> = roles.iter().map(|r| Role::from(r.str())).collect();
        let named = roles.iter().any(|r| NAMES.contains(r));
        let mut lines = Vec::with_capacity(rows.len());
        let mut all: Vec<u32> = vec![];
        for r in rows.iter().skip(1) {
            let mut l = Line { words: vec![], first: 0, cells: String::new(), digits: String::new() };
            for (i, c) in r.arr().iter().enumerate() {
                let c = c.cell();
                let t = text::tokens(&c);
                for t in &t { l.cells.push(' '); l.cells.push_str(&t.text); }
                l.cells.push('\n');
                let d = l.digits.len();
                l.digits.extend(c.chars().filter_map(text::digit));
                if l.digits.len() > d { l.digits.push('\n'); }
                if if named { roles.get(i).is_some_and(|r| NAMES.contains(r)) } else { true } {
                    let v = parse::build(&mut self.words, &t, false);
                    if l.words.is_empty() { l.first = v.len().min(1) as u16; }
                    l.words.extend(v.iter().map(|w| w.id));
                }
            }
            all.extend(&l.words);
            lines.push(l);
        }
        all.sort_unstable();
        all.dedup();
        for l in &mut lines { for w in &mut l.words { *w = all.binary_search(w).unwrap() as u32; } }
        self.finder = Some(Finder { mark, lines, all });
    }

    /// The best rows (1 = the first one below the headings) and how many there are.
    pub fn find(&mut self, s: &str, most: usize) -> Option<(Vec<(usize, f64)>, usize)> {
        self.finder.as_ref()?;
        let t = text::tokens(s);
        let query = parse::build(&mut self.words, &t, false);
        let f = self.finder.as_ref()?;
        let whole = t.iter().map(|t| t.text.as_str()).collect::<Vec<_>>().join(" ");
        let number: String = if s.chars().any(|c| c.is_alphabetic()) { String::new() } else { s.chars().filter_map(text::digit).collect() };
        if whole.is_empty() { return Some((vec![], 0)); }
        // each word of the list once
        let fits: Vec<Vec<f32>> = query.iter().map(|q| f.all.iter().map(|w| self.word(self.words.w(q.id), self.words.w(*w))).collect()).collect();
        let mut out: Vec<(usize, f64)> = vec![];
        for (i, l) in f.lines.iter().enumerate() {
            let mut best = 0f32;
            if !fits.is_empty() && !l.words.is_empty() {
                let (mut sum, mut all, mut before, mut ordered) = (0f32, true, 0, true);
                for q in &fits {
                    let (mut b, mut at) = (0f32, 0);
                    for (k, w) in l.words.iter().enumerate() { if q[*w as usize] > b { b = q[*w as usize]; at = k; } }
                    if b == 0.0 { all = false; break; }
                    // the own name is what people type first
                    sum += if at == 0 { b } else { b - 0.02 };
                    ordered &= at >= before;
                    before = at;
                }
                if all { best = sum / fits.len() as f32 - if ordered { 0.0 } else { 0.05 }; }
            }
            if best < 0.9 {
                if let Some(p) = l.cells.find(&whole) { best = best.max(if l.cells[..p].ends_with(' ') { 0.9 } else if whole.chars().count() > 2 { 0.6 } else { 0.0 }); }
                if number.len() > 2 { if let Some(p) = l.digits.find(&number) { best = best.max(if p == 0 || l.digits[..p].ends_with('\n') { 0.9 } else { 0.8 }); } }
            }
            if best > 0.0 { out.push((i + 1, best.min(1.0) as f64)); }
        }
        let n = out.len();
        out.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        out.truncate(most);
        Some((out, n))
    }

    /// How well does a typed word, perhaps only half of it, fit a word of the list?
    fn word(&self, q: &Word, w: &Word) -> f32 {
        if q.arabic == w.arabic {
            if q.plain == w.plain { return 1.0; }
            if q.key == w.key { return 0.97; }
        }
        let n = q.key.chars().count();
        let mut s = 0f32;
        for x in &q.ids { for y in &w.ids { if x.0 == y.0 { s = s.max(if x.1 && y.1 { 0.95 } else { 0.85 }); } } }
        if s > 0.0 { return s; }
        if self.words.begins(q, w) { return 0.8; }
        if n >= 3 && q.arabic == w.arabic && w.plain.contains(&q.plain) { return 0.6; }
        // a slip, or a name that we do not know in the other letters
        if n >= 4 && w.key.chars().count() >= 4 && (!q.known() || !w.known()) {
            let r = self.words.look(q, w);
            if matches!(r, Rel::Same { .. }) { return 0.85; }
            if r.strong() { return 0.7; }
            if r == Rel::Maybe && q.arabic == w.arabic && sound::skeleton(&q.key).chars().next() == sound::skeleton(&w.key).chars().next() { return 0.5; }
        }
        0.0
    }
}
