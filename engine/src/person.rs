//! Two names of people: same, ask or different.
//!
//! The rule in one sentence: "same" needs the own name and two more names that agree (or every name on both sides),
//! and no name that speaks against it.

use crate::parse::Person;
use crate::reason::{Dec, Fact};
use crate::words::{Rel, Words};

#[derive(Clone, Debug)]
pub struct Answer {
    pub dec: Dec,
    /// 0..1, for the order of the questions.
    pub score: f32,
    pub facts: Vec<Fact>,
    /// Pairs of words that agree: word in a, word in b, place (0 own, 1 middle, 2 family), how.
    pub agree: Vec<(u32, u32, u8, Rel)>,
    /// Names that only one side has.
    pub missing: u8,
    /// The own name agrees. If not, no other column can make it one person.
    pub own: bool,
}

fn place(i: usize, foreign: bool) -> &'static str { if foreign { "middle" } else { match i { 0 => "father", 1 => "grandfather", _ => "middle" } } }

/// Juergen = Jürgen is no second spelling, only another keyboard.
fn umlaut(s: &str) -> String { s.replace("ue", "u").replace("oe", "o").replace("ae", "a") }

/// Takes another reading of a word (Lahcen: Hcen) where the other list has exactly that. Both sides are read before one is changed.
fn reread(ws: &mut Words, a: &Person, b: &Person, aw: &mut [u32], bw: &mut [u32]) {
    if aw.len() != a.w.len() || bw.len() != b.w.len() { return; }
    let mut found: Vec<(bool, usize, u32, usize)> = vec![];
    for swap in [false, true] {
        let (w, o, pw, po) = if swap { (&*bw, &*aw, &b.w, &a.w) } else { (&*aw, &*bw, &a.w, &b.w) };
        for i in 0..w.len() {
            let may = ws.w(w[i]).may;
            if may == 0 || o.iter().any(|x| ws.rel(w[i], *x).strong()) { continue; }
            'near: for j in i.saturating_sub(1)..(i + 2).min(o.len()) {
                let how = (po[j].article && !pw[i].article) as u8 | ((po[j].bin && !pw[i].bin) as u8) << 1 | ((i + 1 < w.len()) as u8) << 2 | ((pw[i].article && !po[j].article && pw[i].tok == pw[i].to) as u8) << 3;
                if how & may == 0 { continue; }
                for k in 0.. {
                    let Some(x) = ws.reading(w[i], how & may, k) else { break };
                    if matches!(ws.rel(x, o[j]), Rel::Same { .. }) { found.push((swap, i, x, j)); break 'near; }
                }
            }
        }
    }
    if found.is_empty() { return; }
    let (aw0, bw0) = (aw.to_vec(), bw.to_vec());
    for f in &found {
        // each of the two words was read like the other one: one change is enough, the Latin word first
        let rank = |f: &(bool, usize, u32, usize)| { let w = ws.w(if f.0 { bw0[f.1] } else { aw0[f.1] }); (w.arabic, w.key.clone()) };
        if found.iter().any(|g| g.0 != f.0 && g.1 == f.3 && rank(g) < rank(f)) { continue; }
        if f.0 { bw[f.1] = f.2; } else { aw[f.1] = f.2; }
    }
}

struct Side<'a> { w: &'a [u32], family: bool }

pub fn people(ws: &mut Words, a: &Person, b: &Person, facts: bool) -> Answer {
    // Qazi Omar Rawi and قاضي عمر راوي: only one of them was turned, but both begin with the same word
    if a.guess != b.guess && a.w.len() > 1 && b.w.len() > 1 {
        let (t, o) = if a.guess { (a, b) } else { (b, a) };
        if ws.rel(t.w[t.w.len() - 1].id, o.w[0].id).strong() && !ws.rel(t.w[0].id, o.w[0].id).strong() {
            let mut p = t.clone();
            p.w.rotate_right(1);
            (p.turned, p.guess, p.family) = (false, false, false);
            return if a.guess { people(ws, &p, b, facts) } else { people(ws, a, &p, facts) };
        }
    }
    let mut aw: Vec<u32> = a.w.iter().map(|x| x.id).collect();
    let mut bw: Vec<u32> = b.w.iter().map(|x| x.id).collect();
    if aw.is_empty() || bw.is_empty() {
        return Answer { dec: Dec::Ask, score: 0.0, facts: vec![Fact::new("empty")], agree: vec![], missing: 0, own: false };
    }
    // السيد was read as "Mr", but the other side has Sayed as own name
    for (p, w, o) in [(a, &mut aw, &b.w), (b, &mut bw, &a.w)] {
        if p.sayed {
            let s = ws.get("السيد", crate::words::Part::Plain, true, "السيد");
            if ws.rel(s, o[0].id) == (Rel::Same { spelled: true }) || o[0].id == s { w.insert(0, s); }
        }
    }
    for (p, w, o) in [(a, &mut aw, &b.w), (b, &mut bw, &a.w)] {
        if let Some(s) = p.rank { if s == o[0].id || ws.rel(s, o[0].id).strong() { w.insert(0, s); } }
    }
    reread(ws, a, b, &mut aw, &mut bw);
    // Mary Ann = Maryann
    if aw.len() != bw.len() {
        let swap = aw.len() < bw.len();
        let (l, s) = if swap { (&mut bw, &aw) } else { (&mut aw, &bw) };
        let mut i = 0;
        while i + 1 < l.len() && l.len() > s.len() {
            let apart = s.iter().all(|x| !(ws.rel(l[i], *x).strong() && s.len() > 1 && s.iter().any(|y| y != x && ws.rel(l[i + 1], *y).strong())));
            if apart {
                if let Some(g) = ws.glue(l[i], l[i + 1]) {
                    let fits = |ws: &mut Words, g: u32| s.iter().any(|x| matches!(ws.rel(g, *x), Rel::Same { .. }));
                    if fits(ws, g) { l[i] = g; l.remove(i + 1); }
                    else if !s.iter().any(|x| ws.w(*x).may & 16 > 0) {}
                    else if let Some(g) = ws.glue_al(l[i], l[i + 1]).filter(|g| fits(ws, *g)) { l[i] = g; l.remove(i + 1); }
                }
            }
            i += 1;
        }
    }
    let foreign = a.foreign && b.foreign;
    // Cut off by a bank after 30 or 35 letters. First the usual case: the family name lost its end.
    let end = |p: &Person| !p.turned && p.w.last().is_some_and(|x| x.to == p.last_tok);
    let own = !ws.rel(aw[0], bw[0]).differs();
    let mut cut = 0;
    if own {
        let mut c = |p: &Person, w: &[u32], o: &[u32]| if p.cut > 0 && end(p) && w.len() >= 3 && o.len() >= 3 && ws.is_cut(w[w.len() - 1], o[o.len() - 1]) { p.cut } else { 0 };
        cut = c(a, &aw, &bw).max(c(b, &bw, &aw));
    }
    let (mut fa, mut fb) = (a.family, b.family);
    let mut stump: Option<Fact> = None;
    if own && cut == 0 {
        // The end fell into a name before the family name: "...KHALID ABDULA" and "...خالد عبدالعزيز العتيبي". The half word goes away.
        for swap in [false, true] {
            let (p, w, o, f) = if swap { (b, &mut bw, &aw, &mut fb) } else { (a, &mut aw, &bw, &mut fa) };
            let n = w.len();
            if p.cut < 2 || !end(p) || n < 3 || o.len() <= n || stump.is_some() { continue; }
            if !ws.rel(w[n - 1], o[n - 1]).strong() && !ws.rel(w[n - 1], o[o.len() - 1]).strong() && ws.is_cut(w[n - 1], o[n - 1]) {
                stump = Some(Fact::new("cut").words(&ws.w(w[n - 1]).show, ""));
                w.pop();
                *f = false;
            }
        }
    }
    let mut best = core(ws, &Side { w: &aw, family: fa }, &Side { w: &bw, family: fb }, foreign, cut, facts);
    if facts && best.dec != Dec::Different {
        if let Some(f) = stump { best.facts.push(f); }
        else if a.stump != b.stump { best.facts.push(Fact::new("cut_end").list(if a.stump { 'a' } else { 'b' })); }
    }

    // Another order. Without a comma nobody knows which one is the family name.
    if best.dec == Dec::Different && aw.len() == bw.len() && aw.len() >= 2 {
        let n = aw.len();
        // Vietnamese and Philippine names can turn by two words: Nguyen Thi Lan Huong, Lan Huong Nguyen Thi
        let turns: Vec<usize> = if foreign && n <= 5 { (1..n).collect() } else if n == 2 { vec![1] } else { vec![1, n - 1] };
        for t in turns {
            let mut r = bw.clone();
            r.rotate_left(t);
            // K. Rajan and Rajan Krishnan: in the south of India the letter of the father stands in front
            if n == 2 && foreign && (0..2).any(|i| ws.rel(aw[i], r[i]).strong()) && (0..2).any(|i| ws.rel(aw[i], r[i]) == Rel::Initial) {
                best = core(ws, &Side { w: &aw, family: true }, &Side { w: &r, family: true }, foreign, 0, facts);
                best.dec = Dec::Ask;
                best.score = 0.5;
                best.facts.retain(|f| f.code != "all_agree");
                best.facts.insert(0, Fact::new("order_unsure"));
                break;
            }
            if !(0..n).all(|i| matches!(ws.rel(aw[i], r[i]), Rel::Same { .. } | Rel::Typo)) { continue; }
            // every word can be an own name: then the order means something
            let all_given = (0..n).all(|i| ws.w(aw[i]).given() || ws.w(r[i]).given());
            let mut x = core(ws, &Side { w: &aw, family: true }, &Side { w: &r, family: true }, foreign, 0, facts);
            if all_given {
                x.dec = Dec::Ask;
                x.score = if n > 2 { 0.45 } else { 0.55 };
                x.facts.retain(|f| f.code != "all_agree");
                x.facts.insert(0, Fact::new("order_unsure"));
            } else { x.facts.push(Fact::new("order")); }
            best = x;
            break;
        }
    }
    if best.dec == Dec::Different && aw.len() == bw.len() && aw.len() >= 3 {
        let n = aw.len();
        let mut free: Vec<usize> = (0..n).collect();
        let whole = (0..n).all(|i| free.iter().position(|j| !matches!(ws.rel(aw[i], bw[*j]), Rel::Diff { .. } | Rel::Initial)).map(|k| free.remove(k)).is_some());
        // Ahmed Omar Al-Rawi and Omar Ahmed Al-Rawi are father and son
        let father = ws.rel(aw[0], bw[1]).strong() && ws.rel(aw[1], bw[0]).strong() && (2..n).all(|i| ws.rel(aw[i], bw[i]).strong());
        let off: Vec<usize> = (0..n).filter(|i| !ws.rel(aw[*i], bw[*i]).strong()).collect();
        if whole && !father {
            best.dec = Dec::Ask;
            best.score = 0.42;
            best.facts = vec![Fact::new("order_unsure")];
        } else if let [i] = off[..] {
            // One word that our list does not know, and all others agree: we cannot call that two people.
            let known = ws.w(aw[i]).known() && ws.w(bw[i]).known();
            let rel = ws.rel(aw[i], bw[i]);
            if !known && rel.differs() && ws.w(aw[i]).initial.is_none() && ws.w(bw[i]).initial.is_none() && (n >= 4 || !foreign && rel == (Rel::Diff { near: true })) {
                best.dec = Dec::Ask;
                best.score = 0.41;
                best.agree = (0..n).filter(|k| *k != i).map(|k| (aw[k], bw[k], if k == 0 { 0 } else if k + 1 == n { 2 } else { 1 }, ws.rel(aw[k], bw[k]))).collect();
                best.facts = vec![Fact::new("maybe").words(&ws.w(aw[i]).show, &ws.w(bw[i]).show), Fact::new("names_agree").words(&(n - 1).to_string(), "")];
            }
        }
    }
    // Benomar is بن عمر, but beside a plain عمر it can also be another family.
    if best.dec == Dec::Same {
        for (p, o) in [(a, b), (b, a)] {
            if o.w.iter().any(|x| x.bin) { continue; }
            if let Some(x) = p.w.iter().find(|x| x.hung) {
                best.dec = Dec::Ask;
                best.score = 0.7;
                best.facts.retain(|f| f.code != "all_agree");
                if let Some(y) = o.w.iter().find(|y| ws.rel(x.id, y.id).strong()) { best.facts.insert(0, Fact::new("maybe").words(&ws.w(x.id).show, &ws.w(y.id).show)); }
                break;
            }
        }
    }
    if a.suffix != b.suffix && best.dec != Dec::Different {
        let n = |s: Option<u8>| s.map_or("", |x| ["", "Jr.", "Sr.", "II", "III", "IV"][x as usize]);
        best.dec = if a.suffix.is_some() && b.suffix.is_some() { Dec::Different } else { Dec::Ask };
        best.score = best.score.min(0.5);
        best.facts.insert(0, Fact::new("suffix").words(n(a.suffix), n(b.suffix)));
    }
    if facts && best.dec != Dec::Different {
        if a.turned != b.turned && !best.facts.iter().any(|f| f.code.starts_with("order")) { best.facts.push(Fact::new("order")); }
        for (x, y) in a.w.iter().flat_map(|x| b.w.iter().map(move |y| (x, y))) {
            if x.apart != y.apart && ws.w(x.id).key.starts_with(|c| c == 'a' || c == 'ع') && matches!(ws.rel(x.id, y.id), Rel::Same { .. }) {
                let show = if x.apart { &ws.w(x.id).show } else { &ws.w(y.id).show };
                best.facts.push(Fact::new("joined").words(show, ""));
                break;
            }
        }
    }
    best
}

fn core(ws: &mut Words, a: &Side, b: &Side, foreign: bool, cut: u8, want: bool) -> Answer {
    let (n, m) = (a.w.len(), b.w.len());
    let mut r = Answer { dec: Dec::Different, score: 0.0, facts: vec![], agree: vec![], missing: 0, own: false };
    let show = |ws: &Words, i: u32| ws.w(i).show.clone();
    let diff = |ws: &Words, x: u32, y: u32, rel: Rel, p: &'static str| {
        let code = if matches!(rel, Rel::Diff { near: true }) || ws.alike(x, y) { "lookalike" } else { "different" };
        Fact::new(code).words(&ws.w(x).show, &ws.w(y).show).at(p)
    };
    let own = ws.rel(a.w[0], b.w[0]);
    if own.differs() {
        if want {
            r.facts.push(diff(ws, a.w[0], b.w[0], own, "own"));
            if n > 1 && ws.rel(a.w[1], b.w[0]).strong() && (m < 2 || n < 3 || !ws.rel(a.w[2], b.w[1]).differs())
                || m > 1 && ws.rel(a.w[0], b.w[1]).strong() && (n < 2 || m < 3 || !ws.rel(a.w[1], b.w[2]).differs()) {
                r.facts.push(Fact::new("father_son"));
            }
        }
        // "Mohammed Rafiq Khan" and "Rafiq Khan": in South Asia the first Mohammed is often left out
        if foreign && n.abs_diff(m) == 1 && n.min(m) >= 2 {
            let (l, s) = if n > m { (a.w, b.w) } else { (b.w, a.w) };
            if ws.w(l[0]).ids.iter().any(|x| ws.w(l[0]).key.starts_with('m') && x.1) && ws.w(l[0]).arab() && (0..s.len()).all(|i| ws.rel(l[i + 1], s[i]).strong()) {
                r.dec = Dec::Ask;
                r.score = 0.5;
                r.facts = vec![Fact::new("missing").words(&show(ws, l[0]), "").at("own").list(if n > m { 'b' } else { 'a' })];
            }
        }
        // The first Mohammed or Syed is often left out. But it can also be the own name of the son, so this is never more than a question.
        if r.dec == Dec::Different && n.abs_diff(m) == 1 && n.min(m) >= 2 {
            let (l, s) = if n > m { (a.w, b.w) } else { (b.w, a.w) };
            if ["mohammed", "syed"].iter().any(|x| { let x = ws.get(x, crate::words::Part::Plain, false, x); ws.rel(x, l[0]).strong() }) && (0..s.len()).all(|i| ws.rel(l[i + 1], s[i]).strong()) {
                r.dec = Dec::Ask;
                r.score = 0.42;
                r.facts = vec![Fact::new("missing").words(&show(ws, l[0]), "").at("own").list(if n > m { 'b' } else { 'a' })];
            }
        }
        if n == 1 || m == 1 {
            let (one, many) = if n == 1 { (a.w[0], b.w) } else { (b.w[0], a.w) };
            if many.iter().any(|x| ws.rel(one, *x).strong()) { r.dec = Dec::Ask; r.score = 0.4; r.facts = vec![Fact::new("short")]; }
        }
        return r;
    }
    r.own = true;
    r.agree.push((a.w[0], b.w[0], 0, own));

    // the family name
    let (mut ea, mut eb) = (n, m); // the names between own name and family name end here
    // Ali Hassan Omar Khalid and Ali Hassan Khalid: no family name is marked, but the last names agree
    let ends = !a.family && !b.family && n != m && n.min(m) >= 3 && ws.rel(a.w[1], b.w[1]).strong() && ws.rel(a.w[n - 1], b.w[m - 1]).strong();
    let mut doubt = false;
    let mut fam_missing = ' ';
    if n > 1 && m > 1 && (a.family || b.family || ends) {
        let (x, y) = (a.w[n - 1], b.w[m - 1]);
        let rel = ws.rel(x, y);
        let good = !rel.differs() && rel != Rel::Initial || rel == Rel::Initial && a.family && b.family;
        if good && !(rel == Rel::Maybe && !(a.family && b.family)) && !(cut > 0 && rel != (Rel::Same { spelled: false }) && !rel.strong()) {
            r.agree.push((x, y, 2, rel));
            ea -= 1;
            eb -= 1;
        } else if cut > 0 {
            r.agree.push((x, y, 2, Rel::Cut));
            // Harb is the beginning of Harbi, but it is a family of its own. Only a name that was surely cut off is no question.
            let short = if ws.w(x).key.chars().count() < ws.w(y).key.chars().count() { x } else { y };
            if cut < 2 && ws.w(short).known() { doubt = true; }
            ea -= 1;
            eb -= 1;
        } else if a.family && b.family {
            // James Harris and James Harris Foster: the family name of one stands inside the other
            // Maria Luisa Garcia Cruz and Maria Luisa Cruz Mendoza: after the wedding the old family name moves one place
            let married = foreign && n == m && n >= 3 && (ws.rel(x, b.w[m - 2]).strong() || ws.rel(y, a.w[n - 2]).strong());
            let inside = married || b.w[1..m - 1].iter().any(|w| ws.rel(x, *w).strong()) || a.w[1..n - 1].iter().any(|w| ws.rel(y, *w).strong());
            if inside && (n != m || married) {
                doubt = true;
                if want { let w = if n < m || married && ws.rel(x, b.w[m - 2]).strong() { x } else { y }; let s = show(ws, w); r.facts.push(Fact::new("gap").words(&s, "").at("family")); }
                if married { ea = (n - 2).max(1); eb = (m - 2).max(1); } else if n < m { eb -= 1 } else { ea -= 1 }
            } else {
                if want { r.facts.push(diff(ws, x, y, rel, "family")); }
                r.score = 0.2;
                return r;
            }
        } else if a.family { ea -= 1; fam_missing = 'b'; } else { eb -= 1; fam_missing = 'a'; }
    }

    // father, grandfather and so on, one place after the other
    let (ma, mb) = (&a.w[1..ea.max(1)], &b.w[1..eb.max(1)]);
    let k = ma.len().min(mb.len());
    for i in 0..k {
        let rel = ws.rel(ma[i], mb[i]);
        if rel.differs() {
            // a letter counts here too: Saleh M. Al-Ghamdi and صالح أحمد محمد الغامدي
            let fits = |r: Rel| r.strong() || r == Rel::Initial;
            let later = mb[i + 1..].iter().any(|w| fits(ws.rel(ma[i], *w))).then_some(ma[i])
                .or_else(|| ma[i + 1..].iter().any(|w| fits(ws.rel(mb[i], *w))).then_some(mb[i]));
            if let Some(w) = later {
                doubt = true;
                if want { let s = show(ws, w); r.facts.push(Fact::new("gap").words(&s, "").at(place(i, foreign))); }
                break;
            }
            // "Ali Yassin Mohamed" (no family name) and "Ali Mohamed Khoury"
            r.dec = Dec::Different;
            r.score = 0.25;
            if want { r.facts.push(diff(ws, ma[i], mb[i], rel, place(i, foreign))); }
            return r;
        }
        r.agree.push((ma[i], mb[i], 1, rel));
    }
    let rest = ma.len().abs_diff(mb.len());
    // One side ends with a marked family name, the other side with a name that the first one lacks: that is more than "missing".
    if fam_missing == 'b' && mb.len() > ma.len() || fam_missing == 'a' && ma.len() > mb.len() {
        doubt = true;
        if want { let (p, q) = (show(ws, a.w[n - 1]), show(ws, b.w[m - 1])); r.facts.push(Fact::new("last_names").words(&p, &q)); }
    }
    r.missing = rest as u8 + (fam_missing != ' ') as u8;
    if want {
        let (long, l) = if ma.len() > mb.len() { (ma, 'b') } else { (mb, 'a') };
        if !doubt { for i in k..long.len() { let s = show(ws, long[i]); r.facts.push(Fact::new("missing").words(&s, "").at(place(i, foreign)).list(l)); } }
        if fam_missing != ' ' && !r.facts.iter().any(|f| f.code == "last_names") { let s = show(ws, if fam_missing == 'b' { a.w[n - 1] } else { b.w[m - 1] }); r.facts.push(Fact::new("missing").words(&s, "").at("family").list(fam_missing)); }
    }

    // count what agrees
    let strong = r.agree.iter().filter(|x| x.3.strong()).count();
    let slips = r.agree.iter().filter(|x| x.3 == Rel::Typo).count();
    let weak = r.agree.iter().filter(|x| !x.3.strong()).count();
    // One doubtful name is enough for a question, also when three others agree: Al-Badri and Al-Bakri can be cousins.
    let maybe = r.agree.iter().any(|x| x.3 == Rel::Maybe);
    let family_ok = r.agree.iter().any(|x| x.2 == 2 && x.3.strong());
    let full = r.missing == 0 && !doubt;
    // Allan Greene and Alan Green: two spellings that both exist
    let two_spellings = r.agree.iter().filter(|x| {
        let (p, q) = (ws.w(x.0), ws.w(x.1));
        x.3 == (Rel::Same { spelled: true }) && !p.arabic && !q.arabic && !p.arab() && !q.arab() && umlaut(&p.plain) != umlaut(&q.plain)
    }).count() >= 2;
    let clean = strong - slips;
    let slip_ok = slips == 0 || clean >= 2
        || clean == 1 && slips == 1 && full && foreign && r.agree.iter().any(|x| x.3 == Rel::Typo && ws.w(x.0).key.chars().count().min(ws.w(x.1).key.chars().count()) >= 7);
    let enough = if full && weak == 0 { strong >= 2 }
        else if full && foreign { family_ok && own.strong() && strong >= 2 }
        else { strong >= 3 };
    // Al-Otaibi and Al-Otaiqi are two families, so a slip in the own name or in the family name is asked. A number that agrees settles it.
    let slip = r.agree.iter().any(|x| x.3 == Rel::Typo && x.2 != 1 && !ws.turned(x.0, x.1));
    r.dec = if own.strong() && enough && slip_ok && !slip && !maybe && !doubt && !two_spellings { Dec::Same } else { Dec::Ask };
    let total = (n.max(m)) as f32;
    r.score = ((strong as f32 + 0.4 * weak as f32 - 0.3 * slips as f32) / total).clamp(0.1, 1.0);
    r.score = if r.dec == Dec::Same { 0.9 + 0.1 * r.score } else { 0.4 + 0.45 * r.score };

    if want {
        let open = slips + r.agree.iter().filter(|x| x.3 == Rel::Maybe).count();
        if full && weak == 0 && slips == 0 { r.facts.push(Fact::new("all_agree")); } else if strong + weak > open { r.facts.push(Fact::new("names_agree").words(&(strong + weak - open).to_string(), "")); }
        for (x, y, _, rel) in r.agree.clone() {
            let (p, q) = (ws.w(x), ws.w(y));
            let code = match rel {
                Rel::Same { spelled: true } if p.arabic == q.arabic && p.plain != q.plain && p.key != q.key => "spelling",
                Rel::Typo => "typo",
                Rel::Nick => "nickname",
                Rel::Initial => "initial",
                Rel::Cut => "cut",
                Rel::Maybe => "maybe",
                _ => continue,
            };
            let (s, t) = if code == "cut" && q.key.chars().count() < p.key.chars().count() && p.arabic == q.arabic { (q.show.clone(), String::new()) } else { (p.show.clone(), q.show.clone()) };
            r.facts.push(Fact::new(code).words(&s, &t));
        }
        if two_spellings { r.facts.push(Fact::new("maybe").words(&show(ws, a.w[n - 1]), &show(ws, b.w[m - 1]))); }
        if r.dec == Dec::Ask && strong < 3 && !full { r.facts.push(Fact::new("short")); }
    }
    r
}
