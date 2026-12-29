//! The list of known names, and the comparison of two single words.
//!
//! The order of the questions is the heart of the engine:
//!  1. Are both words known names? Then the list decides, never the letters (Salem and Saleh are two names).
//!  2. Is one of them known? Then the other one may be a spelling of it or a slip of the finger.
//!  3. Is none known? Then sound and letters decide, and only a very close pair counts.

use crate::sound;
use crate::text;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
pub struct Fast(u64);
impl Hasher for Fast {
    fn finish(&self) -> u64 { self.0 ^ (self.0 >> 29) }
    fn write(&mut self, b: &[u8]) { for x in b { self.write_u64(*x as u64); } }
    fn write_u8(&mut self, x: u8) { self.write_u64(x as u64); }
    fn write_u32(&mut self, x: u32) { self.write_u64(x as u64); }
    fn write_usize(&mut self, x: usize) { self.write_u64(x as u64); }
    fn write_u64(&mut self, x: u64) { self.0 = (self.0.rotate_left(5) ^ x).wrapping_mul(0x517c_c1b7_2722_0a95); }
}
pub type Map<K, V> = HashMap<K, V, BuildHasherDefault<Fast>>;

/// The answer for two words.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rel {
    /// The same name; `spelled` = in different letters or another spelling.
    Same { spelled: bool },
    /// One slip of the finger.
    Typo,
    /// Dave and David.
    Nick,
    /// M. and Mohammed.
    Initial,
    /// The end is cut off.
    Cut,
    /// It could be, and it could be not (Amir and عامر).
    Maybe,
    /// Another name; `near` = it looks alike.
    Diff { near: bool },
}
impl Rel {
    pub fn differs(self) -> bool { matches!(self, Rel::Diff { .. }) }
    pub fn strong(self) -> bool { matches!(self, Rel::Same { .. } | Rel::Typo | Rel::Nick) }
}

pub const MAN: u8 = 1;
pub const WOMAN: u8 = 2;
pub const FAMILY: u8 = 4;
pub const FOREIGN: u8 = 8;
pub const FOREIGN_FAMILY: u8 = 16;
pub const COMPOUND: u8 = 32;
const GIVEN: u8 = MAN | WOMAN | FOREIGN;

/// `spelled` holds the places of all spellings, Arabic and Latin.
struct Entry { flags: u8, first: u32, keys: Vec<String>, spelled: [Vec<u32>; 2] }

struct Spelled { id: u32, key: String, raw: String }

pub struct Lexicon {
    ids: Vec<Entry>,
    /// exact form -> (name, is it the first choice)
    arabic: Map<String, Vec<(u32, bool)>>,
    latin: Map<String, Vec<(u32, bool)>>,
    loose: Map<String, Vec<u32>>,
    nick: Map<String, Vec<u32>>,
    spelled: [Vec<Spelled>; 2],
    /// a word with one letter taken out -> spellings
    /// (Arabic, Latin by sound, Latin as typed)
    holes: [Map<u64, Vec<u32>>; 3],
    bones: Map<String, Vec<u32>>,
    /// Spellings from real life, with how often each one was seen.
    pub table: Table,
    pub din: Map<String, ()>,
    pub allah: Map<String, ()>,
}

/// data/spellings.tsv: what people really write. Up to 60,000 lines, so there are sorted lists and no map of texts.
/// `# 10743 people`, `Arabic word, Latin spelling, people`, or `Arabic word, =, the usual way to type the same name`.
#[derive(Default)]
pub struct Table {
    /// spelling -> name, people
    latin: Vec<(u64, u32, u32)>,
    /// the same by the sound of the spelling, for spellings that nobody has typed yet
    sound: Vec<(u64, u32, u32)>,
    arabic: Map<u64, u32>,
    /// how many people have this name, and its number in the hand-made list (or a number of its own)
    names: Vec<(u32, u32)>,
    pub people: u32,
}
/// Numbers of names that only the table knows begin here.
const TABLE: u32 = 0x4000_0000;
impl Table {
    fn load(s: &str, listed: impl Fn(&str) -> Option<u32>) -> Table {
        let mut t = Table::default();
        let plain = |s: &str| bare_arabic(s);
        let lines = || s.lines().filter_map(|l| { let mut p = l.split('\t'); Some((p.next()?.trim(), p.next()?.trim(), p.next()?.trim())) });
        let one: Map<u64, String> = lines().filter(|l| l.1 == "=").map(|l| (hash(&plain(l.0)), plain(l.2))).collect();
        if let Some(n) = s.strip_prefix('#').and_then(|x| x.split_whitespace().next()).and_then(|x| x.parse().ok()) { t.people = n; }
        for (ar, la, n) in lines() {
            let Some(n) = n.parse::<u64>().ok().map(|n| n.min(1_000_000) as u32).filter(|n| *n > 0) else { continue };
            let la: String = la.split(' ').collect();
            let word = plain(ar);
            if word.is_empty() || la.is_empty() { continue; }
            // the engine cuts the article off before it asks
            let bare = la.strip_prefix("al").or(la.strip_prefix("el")).map(|x| x.trim_start_matches('-')).filter(|x| x.len() >= 3 && ar.starts_with("ال")).unwrap_or(&la);
            let at = t.place(&word, &one, &listed);
            t.names[at as usize].0 = t.names[at as usize].0.saturating_add(n);
            t.latin.push((hash(bare), at, n));
            t.sound.push((hash(&text::sound(bare)), at, n));
        }
        for h in one.keys() { if let Some(at) = t.arabic.get(&hash(&one[h])).copied() { t.arabic.insert(*h, at); } }
        t.latin.sort_unstable();
        t.sound.sort_unstable();
        t
    }
    fn place(&mut self, word: &str, one: &Map<u64, String>, listed: &impl Fn(&str) -> Option<u32>) -> u32 {
        let h = hash(word);
        if let Some(at) = self.arabic.get(&h) { return *at; }
        let at = match one.get(&h).filter(|w| w.as_str() != word) {
            Some(usual) => self.place(usual, &Map::default(), listed),
            None => { let at = self.names.len() as u32; self.names.push((0, listed(word).unwrap_or(TABLE | at))); at }
        };
        self.arabic.insert(h, at);
        at
    }
    /// The names behind a spelling, the most frequent one first.
    fn get(list: &[(u64, u32, u32)], w: &str) -> Vec<(u32, u32)> {
        if w.len() < 2 { return vec![]; }
        let k = hash(w);
        let mut v: Vec<(u32, u32)> = vec![];
        for x in &list[list.partition_point(|x| x.0 < k)..] {
            if x.0 != k { break; }
            match v.iter_mut().find(|y| y.0 == x.1) { Some(y) => y.1 = (y.1 + x.2).min(10_000_000), None => v.push((x.1, x.2)) }
        }
        v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
        v
    }
}
fn bare_arabic(s: &str) -> String { let w = plain_arabic(s); match w.strip_prefix("ال") { Some(x) if x.chars().count() >= 3 => x.to_string(), _ => w } }

/// An Arabic word against a Latin word. The h of Janah was dropped as silent (Fatimah), but it can also be a real one.
fn across(ar: &Word, la: &Word) -> f32 {
    let k = if la.key.ends_with("LH") || la.key.ends_with("DN") { la.key.replace("LH", "la").replace("DN", "din") } else { la.key.clone() };
    let d = sound::cross(&ar.key, &k);
    if la.plain.ends_with("ah") { d.min(sound::cross(&ar.key, &(k + "h"))) } else { d }
}
pub fn hash(s: &str) -> u64 { let mut h = Fast::default(); for c in s.chars() { h.write_u64(c as u64); } h.finish() }
pub fn holes(s: &str) -> Vec<u64> {
    let c: Vec<char> = s.chars().collect();
    let mut v: Vec<u64> = (0..c.len()).map(|i| hash(&c.iter().enumerate().filter(|x| x.0 != i).map(|x| *x.1).collect::<String>())).collect();
    v.push(hash(s));
    v.sort_unstable();
    v.dedup();
    v
}
/// The coarse form of a word as a number.
fn coarse(key: &str) -> u32 { hash(&sound::skeleton(&key.replace("DN", "din").replace("LH", "lah"))) as u32 | 0x8000_0000 }
fn bones(s: &str) -> String { s.chars().filter(|c| !matches!(c, 'a' | 'A' | 'e' | 'i' | 'I' | 'u' | 'y' | 'h' | 'w')).collect() }
fn letter(c: char) -> u32 { if c.is_ascii_lowercase() { 1 << (c as u32 - 97) } else { 0 } }
fn letters(s: &str) -> u32 { s.chars().map(letter).sum() }

/// Which Latin letters can begin a name that begins with this Arabic letter.
pub fn first_latin(c: char) -> u32 {
    letters(match c {
        'ا' | 'ع' | 'ء' => "aeiou", 'ب' => "bp", 'ت' | 'ط' => "t", 'ث' => "ts", 'ج' => "jgd", 'ح' | 'ه' => "h", 'خ' => "k",
        'د' | 'ض' => "d", 'ذ' | 'ظ' => "tdz", 'ر' => "r", 'ز' => "z", 'س' | 'ص' => "s", 'ش' => "sc", 'غ' => "g", 'ف' => "fv",
        'ق' => "qkg", 'ك' => "kc", 'ل' => "l", 'م' => "m", 'ن' => "n", 'و' => "wou", 'ي' => "yie", _ => "",
    })
}

pub fn plain_arabic(s: &str) -> String { s.chars().filter_map(text::arabic_letter).collect() }

impl Lexicon {
    /// `skip` leaves out about one name in `skip` (0 = none). This is only for the test "what if a name is not in the list?".
    pub fn load(skip: u64, seed: u64) -> Lexicon { Lexicon::with(skip, seed, include_str!("../data/spellings.tsv")) }
    /// `table`: one line for each pair, Arabic word, Latin spelling, count. It may be empty.
    pub fn with(skip: u64, seed: u64, table: &str) -> Lexicon {
        let mut l = Lexicon {
            ids: vec![], arabic: Map::default(), latin: Map::default(), loose: Map::default(), nick: Map::default(),
            spelled: [vec![], vec![]], holes: [Map::default(), Map::default(), Map::default()], bones: Map::default(), din: Map::default(), allah: Map::default(), table: Table::default(),
        };
        let mut by_arabic: Map<String, u32> = Map::default();
        let mut nicks: Vec<(String, Vec<String>)> = vec![];
        let left_out = |w: &str| skip > 0 && (hash(w).wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(seed.wrapping_mul(0xD134_2543_DE82_EF95)) >> 20) % skip == 0;
        for (file, own) in [(include_str!("../data/names.txt"), true), (include_str!("../data/foreign.txt"), false)] {
            for line in file.lines() {
                if line.starts_with('#') { continue; }
                let (left, right) = line.split_once('=').unwrap_or((line, ""));
                let mut w = left.split_whitespace();
                let kind = w.next().unwrap_or("");
                let ar: Vec<String> = w.map(plain_arabic).collect();
                let (good, weak) = right.split_once('~').unwrap_or((right, ""));
                if kind == "n" {
                    let short = left.split_whitespace().nth(1).unwrap_or("").to_string();
                    nicks.push((short, good.split_whitespace().map(String::from).collect()));
                    continue;
                }
                if kind == "E" {
                    // names that only stand here in Latin letters; "a/b" are two spellings of one name
                    for group in left.split_whitespace().skip(1) {
                        if left_out(group) { continue; }
                        let known = group.split('/').any(|s| l.latin.contains_key(&text::sound(s)));
                        if known { continue; }
                        let id = l.ids.len() as u32;
                        l.ids.push(Entry { flags: FOREIGN, first: group.split('/').map(|s| letter(s.chars().next().unwrap_or(' '))).fold(0, |a, b| a | b), keys: vec![], spelled: Default::default() });
                        for s in group.split('/') { l.add(1, text::sound(s), s, id, true); }
                    }
                    continue;
                }
                if left_out(ar.first().map_or("", |x| x.as_str())) { continue; }
                // the second halves are stored as whole words: Abd + rahman, salah + din, jar + allah
                let (pre, post, apre, apost) = match kind {
                    "c" => ("abd", "", "عبد", ""),
                    "d" => ("", "DN", "", "دين"),
                    "l" => ("", "LH", "", "الله"),
                    _ => ("", "", "", ""),
                };
                let flags = match kind { "m" => MAN, "f" => WOMAN, "s" => FAMILY, "e" => FOREIGN, "v" => FOREIGN_FAMILY, _ => MAN | COMPOUND };
                let ar: Vec<String> = ar.iter().map(|a| format!("{apre}{a}{apost}")).collect();
                let id = if own { by_arabic.get(&ar[0]).copied() } else { None }.unwrap_or(l.ids.len() as u32);
                if id as usize == l.ids.len() {
                    l.ids.push(Entry { flags: 0, first: 0, keys: vec![], spelled: Default::default() });
                    if own { by_arabic.insert(ar[0].clone(), id); }
                }
                l.ids[id as usize].flags |= flags;
                for a in &ar { l.add(0, a.clone(), a, id, true); }
                for (list, first) in [(good, true), (weak, false)] {
                    for s in list.split_whitespace() {
                        let key = if s == "llah" { format!("{pre}LH") } else { format!("{pre}{}{post}", text::sound(s)) };
                        let base = text::sound(s);
                        if kind == "d" { l.din.insert(base, ()); } else if kind == "l" { l.allah.insert(base, ()); }
                        l.ids[id as usize].first |= if kind == "c" { 1 } else { letter(s.chars().next().unwrap_or(' ')) };
                        l.add(1, key, &format!("{pre}{s}{post}"), id, first);
                    }
                }
            }
        }
        for (s, long) in nicks {
            let mut v: Vec<u32> = long.iter().flat_map(|w| l.latin.get(&text::sound(w)).cloned().unwrap_or_default())
                .filter(|x| x.1 && l.ids[x.0 as usize].flags & FOREIGN != 0).map(|x| x.0).collect();
            v.dedup();
            if long.len() > 1 && v.len() == 1 { v.push(u32::MAX); }
            // by letters, not by sound: Tony (Anthony) and Toni (Antonia) sound alike
            l.nick.insert(s.to_lowercase(), v);
        }
        l.table = Table::load(table, |word| l.arabic.get(word).and_then(|v| v.iter().find(|x| x.1)).map(|x| x.0));
        l
    }

    /// What does this Latin spelling stand for in the hand-made list? The second value: only because e and i were taken as equal.
    fn latin_ids(&self, key: &str) -> (Vec<(u32, bool)>, bool) {
        let mut ids = self.latin.get(key).cloned().unwrap_or_default();
        let guessed = !ids.iter().any(|x| x.1);
        if guessed { for id in self.loose.get(&text::loose(key)).into_iter().flatten() { if !ids.iter().any(|x| x.0 == *id) { ids.push((*id, ids.is_empty())); } } }
        (ids, guessed)
    }

    fn add(&mut self, side: usize, key: String, raw: &str, id: u32, first: bool) {
        let map = if side == 0 { &mut self.arabic } else { &mut self.latin };
        let e = map.entry(key.clone()).or_default();
        let new = match e.iter_mut().find(|x| x.0 == id) { Some(x) => { x.1 |= first; false } None => { e.push((id, first)); true } };
        if !new && side == 0 { return; }
        if !first { return; }
        if side == 1 {
            for h in holes(raw) { self.holes[2].entry(h).or_default().push(self.spelled[1].len() as u32); }
            self.ids[id as usize].keys.push(key.clone());
            let v = self.loose.entry(text::loose(&key)).or_default();
            if !v.contains(&id) { v.push(id); }
            self.bones.entry(bones(&key)).or_default().push(self.spelled[1].len() as u32);
        }
        for h in holes(&key) { self.holes[side].entry(h).or_default().push(self.spelled[side].len() as u32); }
        let at = self.spelled[side].len() as u32;
        self.ids[id as usize].spelled[side].push(at);
        self.spelled[side].push(Spelled { id, key, raw: raw.to_string() });
    }

    fn near(&self, side: usize, key: &str, raw: &str) -> Vec<(u32, f32)> {
        let n = key.chars().count();
        if !(3..=30).contains(&n) { return vec![]; }
        let mut seen: Vec<u32> = holes(key).iter().filter_map(|h| self.holes[side].get(h)).flatten().copied().collect();
        if side == 1 { 
            if let Some(v) = self.bones.get(&bones(key)) { seen.extend(v); }
            seen.extend(holes(raw).iter().filter_map(|h| self.holes[2].get(h)).flatten());
        }
        seen.sort_unstable();
        seen.dedup();
        let mut out: Vec<(u32, f32)> = vec![];
        for s in seen {
            let s = &self.spelled[side][s as usize];
            let c = if side == 0 { sound::arabic(key, &s.key) } else { sound::latin(key, &s.key).min(sound::typed(raw, &s.raw)) };
            let limit = if n.min(s.key.chars().count()) < 4 { 0.95 } else { 1.3 };
            if c > limit { continue; }
            match out.iter_mut().find(|x| x.0 == s.id) { Some(x) => x.1 = x.1.min(c), None => out.push((s.id, c)) }
        }
        out.sort_by(|a, b| a.1.total_cmp(&b.1));
        out
    }

    pub fn known(&self, w: &str, arabic: bool) -> bool {
        if arabic { self.arabic.contains_key(w) } else { let k = text::sound(w); self.latin.contains_key(&k) || self.loose.contains_key(&text::loose(&k)) }
    }
    pub fn known_key(&self, k: &str) -> bool { self.latin.contains_key(k) || self.loose.contains_key(&text::loose(k)) }
    /// Is it an own name of a man or a woman?
    pub fn given(&self, w: &str, arabic: bool) -> bool {
        let v = if arabic { self.arabic.get(w) } else { self.latin.get(&text::sound(w)) };
        v.is_some_and(|v| v.iter().any(|x| x.1 && self.ids[x.0 as usize].flags & (MAN | WOMAN) != 0))
    }
}

pub struct Word {
    pub show: String,
    pub arabic: bool,
    /// Arabic letters in the common form, or the sounds of a Latin word.
    pub key: String,
    pub plain: String,
    /// The whole word as typed, with Abd and al-Din.
    raw: String,
    pub ids: Vec<(u32, bool)>,
    near: Vec<(u32, f32)>,
    /// a single letter
    pub initial: Option<char>,
    pub flags: u8,
    first: u32,
    /// What the word stands for when words are counted: a known name, or its coarse form.
    pub means: Vec<u32>,
    /// More coarse forms, only to find rows that are worth a look: Benzekri = بن زكري, ch = تش.
    pub also: Vec<u32>,
    /// Known only because e and i were taken as equal.
    guessed: bool,
    /// The names in the table of spellings that this word stands for, with the people who have it, the most frequent one first.
    table: Vec<(u32, u32)>,
    /// All these people together. 0: the table does not know the word.
    people: u32,
    /// The table does not know this spelling, only others with the same sound.
    by_sound: bool,
    /// Which kinds of other readings it has, see `readings`. 16: an article can stand inside.
    pub may: u8,
    /// How often it stands in the lists. A slip of the finger does not come back again and again.
    pub seen: u32,
}
impl Word {
    pub fn known(&self) -> bool { !self.ids.is_empty() }
    /// Known letter by letter, not only because e and i were taken as equal.
    pub fn listed(&self) -> bool { self.known() && !self.guessed }
    pub fn given(&self) -> bool { self.flags & GIVEN != 0 }
    /// Seifelnasr, سيفالنصر, Zulfiqar
    fn inner_article(&self) -> bool {
        let c: Vec<char> = self.plain.chars().collect();
        c.len() >= 7 && c[1] == 'u' && c[2] == 'l' || c.len() >= 6 && c[2..c.len() - 1].windows(2).any(|x| x[1] == 'l' && matches!(x[0], 'a' | 'e' | 'i' | 'o' | 'u') || x[1] == 'ل' && x[0] == 'ا')
    }
    pub fn arab(&self) -> bool { self.flags & (MAN | WOMAN | FAMILY) != 0 }
}

/// All words of both lists, each one stored once, with a memory for answers.
pub struct Words {
    pub lex: Lexicon,
    pub all: Vec<Word>,
    index: Map<String, u32>,
    answers: Map<u64, Rel>,
    read: Map<u64, Vec<u32>>,
    glued: Map<u64, Option<u32>>,
    cuts: Map<u64, bool>,
}

/// How a word was put together: Abd + x, x + al-Din, x + Allah.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part { Plain, Abd, Din, Allah }

impl Words {
    pub fn new(lex: Lexicon) -> Words { Words { lex, all: vec![], index: Map::default(), answers: Map::default(), read: Map::default(), glued: Map::default(), cuts: Map::default() } }

    pub fn get(&mut self, base: &str, part: Part, arabic: bool, show: &str) -> u32 {
        let name = format!("{base}|{}", part as u8);
        if let Some(i) = self.index.get(&name) { return *i; }
        let key: String = match (arabic, part) {
            (true, Part::Plain) => base.to_string(),
            (true, Part::Abd) => format!("عبد{base}"),
            (true, Part::Din) => format!("{base}دين"),
            (true, Part::Allah) => format!("{base}الله"),
            (false, Part::Plain) => text::sound(base),
            (false, Part::Abd) => if base == "allah" { "abdLH".into() } else { format!("abd{}", text::sound(base)) },
            (false, Part::Din) => format!("{}DN", text::sound(base)),
            (false, Part::Allah) => format!("{}LH", text::sound(base)),
        };
        let one = base.chars().count() == 1 && part == Part::Plain;
        let initial = if one { base.chars().next().filter(|c| c.is_alphabetic()) } else { None };
        let raw = match part { Part::Plain => base.to_string(), Part::Abd => format!("abd{base}"), Part::Din => format!("{base}DN"), Part::Allah => format!("{base}LH") };
        let l = &self.lex;
        let (mut ids, mut near) = (vec![], vec![]);
        let mut guessed = false;
        if initial.is_none() {
            if arabic {
                ids = l.arabic.get(&key).cloned().unwrap_or_default();
            } else {
                (ids, guessed) = l.latin_ids(&key);
            }
            if ids.is_empty() {
                near = l.near(!arabic as usize, &key, &raw);
            }
        }
        let (mut table, mut by_sound) = (vec![], false);
        if initial.is_none() && matches!(part, Part::Plain | Part::Abd) {
            if arabic { table = l.table.arabic.get(&hash(&key)).map(|at| (*at, l.table.names[*at as usize].0)).into_iter().collect(); } else {
                table = Table::get(&l.table.latin, &raw);
                if table.is_empty() { table = Table::get(&l.table.sound, &text::sound(&raw)); by_sound = !table.is_empty(); }
            }
        }
        let people = table.iter().map(|x| x.1).sum::<u32>();
        // a spelling that two names share stands for both of them
        let none = !ids.iter().any(|x| x.1);
        let mut flags = ids.iter().fold(0, |f, x| f | if x.1 || none { l.ids[x.0 as usize].flags } else { 0 });
        // a spelling of a known name that is not in the list yet
        if let Some(x) = near.first() { if x.1 <= 0.45 { flags |= l.ids[x.0 as usize].flags; } }
        let first = if let Some(c) = initial { if arabic { first_latin(c) } else { letter(c) } } else {
            ids.iter().fold(0, |f, x| f | if x.1 || none { l.ids[x.0 as usize].first } else { 0 })
                | if arabic { first_latin(key.chars().next().unwrap_or(' ')) } else { letter(base.chars().next().unwrap_or(' ')) }
                | if part == Part::Abd { 1 } else { 0 }
        };
        let mut means: Vec<u32> = ids.iter().filter(|x| x.1 || none).map(|x| x.0).collect();
        if means.is_empty() { if let Some(b) = near.first() { means = near.iter().filter(|x| x.1 <= b.1 + 0.1 && x.1 <= 1.15).map(|x| x.0).collect(); } }
        for x in table.iter().filter(|x| x.1 * 20 >= people).take(3) { let m = l.table.names[x.0 as usize].1; if !means.contains(&m) { means.push(m); } }
        means.truncate(5);
        means.push(coarse(&key));
        let id = self.all.len() as u32;
        self.all.push(Word { show: show.to_string(), arabic, key, plain: base.to_string(), raw, ids, near, initial, flags, first, means, also: vec![], guessed, table, people, by_sound, may: 0, seen: 0 });
        self.index.insert(name, id);
        let key = self.w(id).key.clone();
        let w = self.w(id);
        let may = [1u8, 2, 4, 8].iter().filter(|h| !Words::readings(w, **h).is_empty()).sum::<u8>()
            | if w.inner_article() { 16 } else { 0 };
        let ch = if arabic { key.replace("تش", "ش") } else { key.replace('C', "S") };
        let mut also: Vec<u32> = [1u8, 2, 4].iter().flat_map(|h| Words::readings(w, *h)).map(|r| if arabic { r } else { text::sound(&r) }).chain((ch != key).then_some(ch)).map(|k| coarse(&k)).collect();
        also.sort_unstable();
        also.dedup();
        also.retain(|x| !w.means.contains(x));
        let w = &mut self.all[id as usize];
        w.may = may;
        w.also = also;
        id
    }

    /// Before two new lists: how often a word stood in the last lists says nothing about these.
    pub fn forget(&mut self) { for w in &mut self.all { w.seen = 0; } self.answers.clear(); }

    pub fn w(&self, i: u32) -> &Word { &self.all[i as usize] }

    pub fn rel(&mut self, a: u32, b: u32) -> Rel {
        if a == b { return Rel::Same { spelled: false }; }
        let (x, y) = if a < b { (a, b) } else { (b, a) };
        let k = (x as u64) << 32 | y as u64;
        if let Some(r) = self.answers.get(&k) { return *r; }
        let mut r = self.compare(self.w(x), self.w(y));
        if !matches!(r, Rel::Same { .. }) { r = self.compare_inside(x, y, r); }
        self.answers.insert(k, r);
        r
    }

    /// First what people really write, then the hand-made list and the letters.
    fn compare(&self, a: &Word, b: &Word) -> Rel {
        let mut r = self.by_list(a, b);
        if r == (Rel::Same { spelled: true }) && self.other_end(a, b) { r = Rel::Maybe; }
        if a.initial.is_some() || b.initial.is_some() || a.people == 0 || b.people == 0 || r == (Rel::Same { spelled: false }) || r == Rel::Nick { return r; }
        if a.arabic == b.arabic { return self.one_name(a, b, r); }
        if a.arabic { self.counted(a, b, r) } else { self.counted(b, a, r) }
    }

    /// Redouani is a family and رضوان a man, also if all other letters fit. Only a spelling that our list has letter by letter is sure.
    fn other_end(&self, a: &Word, b: &Word) -> bool {
        const I: [char; 3] = ['i', 'y', 'ي'];
        let listed = |w: &Word| w.arabic || w.ids.iter().any(|x| x.1) && !w.guessed;
        if a.arabic == b.arabic { return !a.arabic && (a.guessed || b.guessed) && a.plain.ends_with(I) != b.plain.ends_with(I) && (a.plain.ends_with('e') || b.plain.ends_with('e')); }
        let (ar, la) = if a.arabic { (a, b) } else { (b, a) };
        if listed(la) && la.ids.iter().any(|x| x.1 && ar.ids.iter().any(|y| y.1 && y.0 == x.0)) { return false; }
        if la.plain.ends_with(I) { !ar.key.ends_with(['ي', 'ا', 'ه', 'ء', 'ع']) } else { ar.key.ends_with('ي') && !la.plain.ends_with(['e', 'a', 'h', 'j']) }
    }

    /// An Arabic word and a Latin spelling: how many of the people who write it like this have this name?
    fn counted(&self, ar: &Word, la: &Word, r: Rel) -> Rel {
        const SPELLED: Rel = Rel::Same { spelled: true };
        let n = la.table.iter().find(|x| x.0 == ar.table[0].0).map_or(0, |x| x.1);
        let listed = ar.ids.iter().any(|x| x.1 && la.ids.iter().any(|y| y.1 && y.0 == x.0));
        // one among twenty is a mistake in the source
        if n * 20 >= la.people.max(1) {
            if n * 4 < la.people * 3 {
                let keep = r == SPELLED && (listed || !self.rival(ar, la));
                return if keep { r } else { Rel::Maybe };
            }
            if r == SPELLED { return r; }
            // one or two people are not enough by themselves: then the letters have to fit, and the hand-made list may not say something else
            let sure = if n >= 3 && !la.by_sound { true } else { !r.differs() && self.distance(ar, la) <= 0.7 };
            return if sure { SPELLED } else { Rel::Maybe };
        }
        // Both are known, but nobody writes this name like this: only the hand-made list can still say "same".
        if (la.people >= 3 && ar.people >= 3 && !la.by_sound || ar.people >= 10) && !listed && r.strong() { return Rel::Maybe; }
        r
    }

    /// Does the spelling also stand for a really different name, and not only for another way to type this one?
    fn rival(&self, ar: &Word, la: &Word) -> bool {
        let (t, me) = (&self.lex.table, ar.table[0].0);
        la.table.iter().filter(|x| x.0 != me && x.1 * 10 >= la.people).any(|x| { let (o, m) = (t.names[x.0 as usize].1, t.names[me as usize].1); o < TABLE && m < TABLE })
    }

    /// Two words in the same letters that the table takes for one name: كمار and كومار, Khondokar and Khandaker.
    fn one_name(&self, a: &Word, b: &Word, r: Rel) -> Rel {
        if a.table[0].0 != b.table[0].0 || matches!(r, Rel::Same { .. }) || a.by_sound || b.by_sound { return r; }
        let sure = |w: &Word| w.arabic || w.table[0].1 >= 3 && w.table[0].1 * 10 >= w.people * 9;
        if sure(a) && sure(b) { Rel::Same { spelled: true } } else { r }
    }

    fn by_list(&self, a: &Word, b: &Word) -> Rel {
        const SPELLED: Rel = Rel::Same { spelled: true };
        if a.initial.is_some() || b.initial.is_some() {
            let fits = match (a.initial, b.initial) {
                (Some(x), Some(y)) if a.arabic == b.arabic => x == y,
                (Some(x), None) if a.arabic && b.arabic => b.key.starts_with(x),
                (None, Some(y)) if a.arabic && b.arabic => a.key.starts_with(y),
                _ => a.first & b.first != 0,
            };
            return if fits { Rel::Initial } else { Rel::Diff { near: false } };
        }
        if a.arabic == b.arabic && a.key == b.key { return Rel::Same { spelled: !a.plain.eq(&b.plain) }; }
        if let Some(r) = self.nickname(a, b) { return r; }
        if a.known() && b.known() {
            let mut maybe = false;
            for x in &a.ids { for y in &b.ids { if x.0 == y.0 { if x.1 && y.1 && !self.two_names(a, b, x.0) && !self.two_names(b, a, x.0) { return SPELLED; } maybe = true; } } }
            if maybe { return Rel::Maybe; }
            // two known names. Only an e for an i (Amer, Amir) leaves a doubt.
            if !a.arabic && !b.arabic && sound::latin(&a.key, &b.key) <= 0.16 { return Rel::Maybe; }
            // Qureshi is not in our line for قريشي, but the letters fit at least as well as those of its own line. The list has a gap: ask.
            // Omar stays different from عمار, because عمر fits better. The last meaning is the coarse form: a quick look before the slow one.
            if a.arabic != b.arabic && a.means.last() == b.means.last() {
                let (ar, la) = if a.arabic { (a, b) } else { (b, a) };
                let d = across(ar, la);
                let own = || la.ids.iter().filter(|x| x.1).flat_map(|x| &self.lex.ids[x.0 as usize].spelled[0]).any(|i| sound::cross(&self.lex.spelled[0][*i as usize].key, &la.key) < d - 0.001);
                if d <= 0.21 && !own() { return Rel::Maybe; }
            }
            // Ghanme is read as Ghanmi, but it is just as near to Ghanem
            if a.guessed && self.one_slip(a, b) || b.guessed && self.one_slip(b, a) { return Rel::Maybe; }
            return Rel::Diff { near: false };
        }
        if self.with_i(a, b) || self.with_i(b, a) { return Rel::Maybe; }
        if a.known() != b.known() {
            let (k, u) = if a.known() { (a, b) } else { (b, a) };
            let best = u.near.first().map_or(9.0, |x| x.1);
            let own = u.near.iter().find(|x| k.ids.iter().any(|y| y.0 == x.0 && y.1)).map(|x| x.1);
            // the sound of the two words themselves
            let direct = self.distance(a, b);
            let limit = if a.arabic != b.arabic { 0.3 } else { 0.4 };
            if direct <= limit && best > 0.3 { return SPELLED; }
            // near a spelling of our list, but the sound fits much worse than that spelling does: Yessef is not يوسف
            let far = || a.arabic != b.arabic && direct > 0.5 && {
                let (ar, la) = if a.arabic { (a, b) } else { (b, a) };
                let id = |w: &Word| w.ids.first().or(w.near.first().map(|x| (x.0, true)).as_ref()).map(|x| x.0);
                let spelled = id(k).map_or(9.0, |i| { let e = &self.lex.ids[i as usize]; if ar.known() { e.keys.iter().map(|l| sound::cross(&ar.key, l)).fold(9.0, f32::min) } else { e.spelled[0].iter().map(|x| sound::cross(&self.lex.spelled[0][*x as usize].key, &la.key)).fold(9.0, f32::min) } });
                direct > spelled + 0.3
            };
            return match own {
                Some(c) if c <= best + 0.3 => if c <= 0.45 { if far() { Rel::Maybe } else { SPELLED } } else if c <= 1.15 && u.key.chars().count() >= 4 { self.slip(u, k) } else { Rel::Maybe },
                Some(c) if c <= 1.0 => if self.swapped(u, k) { Rel::Typo } else { Rel::Maybe },
                _ if direct <= 0.7 => Rel::Maybe,
                _ => Rel::Diff { near: direct <= 1.3 },
            };
        }
        // both unknown: a spelling of the same unlisted name?
        for x in &a.near { for y in &b.near { if x.0 == y.0 && x.1 <= 0.45 && y.1 <= 0.45 { return SPELLED; } } }
        let d = self.distance(a, b);
        let n = a.key.chars().count().min(b.key.chars().count());
        if a.arabic != b.arabic {
            // Chaturvedi, Kejriwal: with so many consonants in the right order a few vowels do not matter
            let long = n >= 6 && d <= 0.7 && bones(&if a.arabic { b } else { a }.key).chars().count() >= 4;
            return if d <= 0.35 || (n >= 6 && d <= 0.5) || long { SPELLED } else if d <= 1.0 && n >= 4 || d <= 0.7 { Rel::Maybe } else { Rel::Diff { near: d <= 1.6 && n >= 4 } };
        }
        if d <= 0.3 && !a.arabic { return SPELLED; }
        // Adeyemi and Adeyemo: other vowels can be another name
        if d <= 1.0 && n >= 7 && (a.arabic || bones(&a.key) != bones(&b.key) || sound::typed(&a.raw, &b.raw) == 0.9) { return Rel::Typo; }
        if d <= 1.2 && n >= 4 || d <= 0.45 { return Rel::Maybe; }
        Rel::Diff { near: d <= 1.6 }
    }

    /// Hamid is حامد and حميد, Salim is سالم and سليم. Such a spelling cannot say which of the two is meant,
    /// unless the other side has both of them too.
    fn two_names(&self, w: &Word, other: &Word, id: u32) -> bool {
        const ARAB: u8 = MAN | WOMAN | FAMILY;
        let f = self.lex.ids[id as usize].flags & ARAB;
        // Only a spelling that our list has letter by letter for both. Hamad and Hammad meet by sound, but they are two spellings.
        let listed = |x: u32| self.lex.ids[x as usize].spelled[1].iter().any(|i| self.lex.spelled[1][*i as usize].raw == w.raw);
        !w.arabic && w.ids.iter().any(|x| x.1 && x.0 != id && listed(x.0) && self.lex.ids[x.0 as usize].flags & f != 0 && !other.ids.iter().any(|y| y.1 && y.0 == x.0))
    }

    /// Harb and Harbi, سالم and سالمي: an i at the end makes the name of a family out of another name.
    fn with_i(&self, short: &Word, long: &Word) -> bool {
        const I: [char; 3] = ['i', 'y', 'ي'];
        let Some(l) = long.plain.strip_suffix(I) else { return false };
        if l.chars().count() < 3 || short.plain.ends_with(I) || short.plain.ends_with('e') || l.ends_with(['e', 'a']) { return false; }
        match (short.arabic, long.arabic) {
            (true, false) => sound::cross(&short.key, &text::sound(l)) <= 0.15,
            (false, true) => sound::cross(l, &short.key) <= 0.15,
            _ => l == short.plain,
        }
    }

    /// One letter is wrong. Is it a slip of the finger, or another name that our list does not know?
    /// For own names the doubtful kinds are asked: Hassan and Hussein, عامر and عمار, Raed and Zayed.
    fn slip(&self, u: &Word, k: &Word) -> Rel {
        if u.seen > 3 { return Rel::Maybe; }
        let side = !u.arabic as usize;
        let mut spelled = k.ids.iter().flat_map(|x| &self.lex.ids[x.0 as usize].spelled[side]).map(|i| &self.lex.spelled[side][*i as usize]);
        if !u.arabic && self.swapped(u, k) { return Rel::Typo; }
        let given = k.flags & (MAN | WOMAN) != 0 && k.flags & COMPOUND == 0;
        let safe = spelled.any(|s| {
            if u.arabic {
                let short = |s: &str| s.chars().filter(|c| !matches!(c, 'ا' | 'و' | 'ي' | 'ه' | 'ء')).collect::<String>();
                if sound::arabic(&u.key, &s.key) > 1.15 { return false; }
                !given || short(&u.key) != short(&s.key) && u.key.chars().next() == s.key.chars().next()
            } else {
                if sound::typed(&u.raw, &s.raw) > 1.0 && sound::latin(&u.key, &s.key) > 1.0 { return false; }
                let body = |s: &str| s.chars().filter(|c| !matches!(c, 'a' | 'A' | 'e' | 'i' | 'I' | 'u' | 'y')).collect::<String>();
                let vowels_only = body(&u.key) == body(&s.key);
                let other_letter = u.raw.len() == s.raw.len() && u.key.len() < 7;
                if given { !vowels_only && !other_letter && u.raw.chars().next() == s.raw.chars().next() } else { !vowels_only || sound::typed(&u.raw, &s.raw) <= 0.95 }
            }
        });
        if safe { Rel::Typo } else { Rel::Maybe }
    }

    /// Shehri and Sherhi: such a slip hardly ever makes another real name.
    pub fn turned(&self, a: u32, b: u32) -> bool {
        let (a, b) = (self.w(a), self.w(b));
        // المطيير for المطيري
        let arabic = |u: &Word, k: &Word| u.arabic && !u.known() && k.ids.iter().filter(|x| x.1).flat_map(|x| &self.lex.ids[x.0 as usize].spelled[0]).any(|i| { let s = &self.lex.spelled[0][*i as usize].key; s.chars().count() == u.key.chars().count() && sound::arabic(&u.key, s) == 0.9 });
        arabic(a, b) || arabic(b, a) || self.swapped(a, b) || self.swapped(b, a) || !a.arabic && !b.arabic && a.raw.len() == b.raw.len() && sound::typed(&a.raw, &b.raw) == 0.9
    }
    /// Two neighbours changed places (Shehri, Sherhi): that is never another spelling.
    fn swapped(&self, u: &Word, k: &Word) -> bool {
        !u.arabic && u.seen <= 3 && k.ids.iter().flat_map(|x| &self.lex.ids[x.0 as usize].spelled[1]).any(|i| {
            let s = &self.lex.spelled[1][*i as usize].raw;
            s.len() == u.raw.len() && s != &u.raw && sound::typed(&u.raw, s) == 0.9
        })
    }

    fn one_slip(&self, u: &Word, k: &Word) -> bool {
        k.ids.iter().flat_map(|x| &self.lex.ids[x.0 as usize].spelled[1]).any(|i| sound::typed(&u.raw, &self.lex.spelled[1][*i as usize].raw) <= 0.95)
    }

    fn distance(&self, a: &Word, b: &Word) -> f32 {
        match (a.arabic, b.arabic) {
            (true, true) => sound::arabic(&a.key, &b.key),
            (false, false) => sound::latin(&a.key, &b.key),
            (true, false) => across(a, b),
            (false, true) => across(b, a),
        }
    }

    /// Do two different names look alike? Only for the wording of the reason, so it is asked only then.
    pub fn alike(&self, a: u32, b: u32) -> bool {
        let (a, b) = (self.w(a), self.w(b));
        if !a.known() || !b.known() { return false; }
        if a.arabic == b.arabic { return self.distance(a, b) <= 1.3; }
        let (ar, la) = if a.arabic { (a, b) } else { (b, a) };
        self.distance(a, b) <= 1.3 || ar.ids.iter().any(|x| self.lex.ids[x.0 as usize].keys.iter().any(|k| sound::latin(k, &la.key) <= 1.25))
    }

    fn nickname(&self, a: &Word, b: &Word) -> Option<Rel> {
        for (s, l) in [(a, b), (b, a)] {
            if s.arabic { continue; }
            if let Some(v) = self.lex.nick.get(&s.plain) {
                if l.ids.iter().any(|x| v.contains(&x.0)) { return Some(if v.len() == 1 { Rel::Nick } else { Rel::Maybe }); }
            }
        }
        None
    }

    /// Is `cut` the beginning of `full`? Old systems cut long names after 20 or 30 letters.
    pub fn is_cut(&mut self, cut: u32, full: u32) -> bool {
        let k = (cut as u64) << 32 | full as u64;
        if let Some(x) = self.cuts.get(&k) { return *x; }
        let x = self.look_cut(cut, full);
        self.cuts.insert(k, x);
        x
    }
    fn look_cut(&self, cut: u32, full: u32) -> bool {
        let (c, f) = (self.w(cut), self.w(full));
        if c.plain.chars().count() < 2 { return false; }
        if c.arabic && !f.arabic { return f.ids.iter().any(|x| self.lex.ids[x.0 as usize].spelled[0].iter().any(|i| { let k = &self.lex.spelled[0][*i as usize].key; k != &c.key && k.starts_with(&c.key) })); }
        if c.arabic == f.arabic && f.plain != c.plain && f.plain.starts_with(&c.plain) { return true; }
        // the cut can go through "sh": AL-QORAS
        let mut half = c.key.clone();
        if let Some(l) = half.pop() { half.push(match l { 's' => 'S', 'k' => 'x', 'g' => 'G', 'd' => 'D', 't' => 'T', l => l }); }
        !c.arabic && f.ids.iter().chain(f.near.iter().map(|x| (x.0, true)).collect::<Vec<_>>().iter())
            .any(|x| self.lex.ids[x.0 as usize].keys.iter().any(|k| k != &c.key && (k.starts_with(&c.key) || k.starts_with(&half))))
            || (!c.arabic && f.arabic && f.key.chars().count() > 3 && {
                let k: String = f.key.chars().take(c.key.chars().filter(|c| !matches!(c, 'a' | 'e' | 'i' | 'u')).count().max(2)).collect();
                sound::cross(&k, &c.key) <= 0.2
            })
    }

    /// How many of 100 people have this name? None: the table does not know it.
    pub fn common(&self, i: u32) -> Option<f64> {
        let (w, t) = (self.w(i), &self.lex.table);
        if w.table.is_empty() || t.people < 1000 { return None; }
        Some(w.table.iter().map(|x| t.names[x.0 as usize].0 as f64 * x.1 as f64 / w.people as f64).sum::<f64>() * 100.0 / t.people as f64)
    }

    /// The same as `rel`, without its memory: for single questions.
    pub fn look(&self, a: &Word, b: &Word) -> Rel { self.compare(a, b) }

    /// Is `q` the beginning of `w`, in the same letters or by sound? yas: Yasser, ياسر
    pub fn begins(&self, q: &Word, w: &Word) -> bool {
        let n = q.key.chars().count();
        if n == 0 { return false; }
        // "zzz" is no half word
        if n == 1 && q.plain.chars().count() > 1 { return q.arabic == w.arabic && w.plain.starts_with(&q.plain); }
        if q.arabic == w.arabic && (w.plain.starts_with(&q.plain) || w.key.starts_with(&q.key)) { return true; }
        // "abdulr": the engine keeps Abdulrahman as abd + rahman
        let abd = if q.arabic { q.key.strip_prefix("عبدال").map(|r| format!("عبد{r}")) } else { q.raw.strip_prefix("abd").map(|r| { let r = r.trim_start_matches(['a', 'e', 'i', 'o', 'u']); format!("abd{}", r.strip_prefix('l').unwrap_or(r)) }) };
        if q.arabic == w.arabic { return abd.is_some_and(|a| if q.arabic { w.key.starts_with(&a) } else { w.raw.starts_with(&a) }); }
        let side = !q.arabic as usize;
        if w.ids.iter().filter(|x| x.1).any(|x| self.lex.ids[x.0 as usize].spelled[side].iter().any(|i| { let s = &self.lex.spelled[side][*i as usize]; s.raw.starts_with(&q.plain) || s.key.starts_with(&q.key) || abd.as_ref().is_some_and(|a| s.raw.starts_with(a)) })) { return true; }
        if w.known() { return false; }
        // as many letters of the Arabic word as the Latin one can stand for
        let (ar, la) = if q.arabic { (q, w) } else { (w, q) };
        let (a, l): (Vec<char>, Vec<char>) = (ar.key.chars().collect(), la.key.chars().collect());
        if q.arabic { (1..=l.len()).any(|k| sound::cross(&ar.key, &l[..k].iter().collect::<String>()) <= 0.15) }
        else { (1..=a.len().min(n)).any(|k| sound::cross(&a[..k].iter().collect::<String>(), &la.key) <= 0.15) }
    }

    /// Two words of one side that are one word on the other side: Mary Ann, Maryann.
    pub fn glue(&mut self, a: u32, b: u32) -> Option<u32> {
        let (x, y) = (self.w(a), self.w(b));
        if x.arabic != y.arabic || x.initial.is_some() != y.initial.is_some() || x.key.starts_with("abd") { return None; }
        let (p, s, ar) = (format!("{}{}", x.plain, y.plain), format!("{} {}", x.show, y.show), x.arabic);
        Some(self.get(&p, Part::Plain, ar, &s))
    }
    /// Abu + x, x + al-Din, x + Allah: which word stands inside, and in which of the three?
    fn inside(w: &Word) -> Option<(u8, String)> {
        if w.raw.ends_with("DN") { return Some((1, w.plain.clone())); }
        if w.raw.ends_with("LH") { return Some((2, w.plain.clone())); }
        let r = w.plain.strip_prefix(if w.arabic { "ابو" } else { "abu" })?;
        let r = if w.arabic { r } else { ["el", "al", "l"].iter().find_map(|x| r.strip_prefix(x)).filter(|x| x.len() >= 3).unwrap_or(r) };
        if r.chars().count() < 2 { None } else { Some((3, r.to_string())) }
    }
    /// Two such words agree if the words inside agree. So the list needs أبو طه and معين الدين only once: as طه and معين.
    fn compare_inside(&mut self, a: u32, b: u32, whole: Rel) -> Rel {
        let (x, y) = (self.w(a), self.w(b));
        let (Some((i, p)), Some((j, q))) = (Words::inside(x), Words::inside(y)) else { return whole };
        if i != j { return whole; }
        let (m, n) = (x.arabic, y.arabic);
        let (p, q) = (self.get(&p, Part::Plain, m, &p), self.get(&q, Part::Plain, n, &q));
        let r = self.compare(self.w(p), self.w(q));
        if matches!(r, Rel::Same { .. }) || whole.differs() && !r.differs() { r } else { whole }
    }

    /// سيف النصر and Seifelnasr: the article between the two words is still there.
    pub fn glue_al(&mut self, a: u32, b: u32) -> Option<u32> {
        let at = (a as u64) << 32 | b as u64;
        if let Some(g) = self.glued.get(&at) { return *g; }
        let (x, y) = (self.w(a), self.w(b));
        if x.arabic != y.arabic || x.initial.is_some() || y.initial.is_some() { return None; }
        let (p, s, ar) = (format!("{}{}{}", x.plain, if x.arabic { "ال" } else { "al" }, y.plain), format!("{} {}", x.show, y.show), x.arabic);
        let g = Some(self.get(&p, Part::Plain, ar, &s));
        self.glued.insert(at, g);
        g
    }

    /// Other ways to read a word. They only count if the other list has exactly such a word at this place.
    /// `how`: 1 only the word in the other list has an article, 2 the same with bin, 4 another word follows, 8 the article was cut off this word.
    /// Gives the reading number `k`. They are remembered, because long lists ask for them a million times.
    pub fn reading(&mut self, w: u32, how: u8, k: usize) -> Option<u32> {
        let at = (w as u64) << 8 | how as u64;
        if !self.read.contains_key(&at) {
            let ar = self.w(w).arabic;
            let v = Words::readings(self.w(w), how).iter().map(|r| self.get(r, Part::Plain, ar, r)).collect();
            self.read.insert(at, v);
        }
        self.read[&at].get(k).copied()
    }
    fn readings(w: &Word, how: u8) -> Vec<String> {
        let (article, bin, before, whole) = (how & 1 > 0, how & 2 > 0, how & 4 > 0, how & 8 > 0);
        let p = w.plain.as_str();
        if w.initial.is_some() || w.plain != w.raw { return vec![]; }
        let mut v: Vec<String> = vec![];
        if w.arabic {
            // لمرابطي = المرابطي, بنسالم = بن سالم
            if article { v.extend(p.strip_prefix('ل').map(String::from)); }
            if bin { v.extend(p.strip_prefix("بن").map(String::from)); }
            v.retain(|x| x.chars().count() >= 3);
            if whole { v.push(format!("ال{p}")); }
        } else if p.is_ascii() {
            // Lahcen = الحسن, Errachid = الرشيد, Bensalem = بن سالم, Shafiqul = شفيق ال...
            if article {
                for x in ["la", "le", "l", "el"] { v.extend(p.strip_prefix(x).map(String::from)); }
                let c = p.as_bytes();
                if c.len() > 5 && matches!(c[0], b'a' | b'e' | b'i') && c[1] == c[2] { v.push(p[2..].into()); }
            }
            if bin { for x in ["ben", "bel", "bin"] { v.extend(p.strip_prefix(x).map(String::from)); } }
            if before && p.len() >= 5 { for x in ["ul", "ur", "ool", "oor", "us", "un", "ush", "el"] { v.extend(p.strip_suffix(x).map(String::from)); } }
            v.retain(|x| x.len() >= 3);
            // Alioui is no Al-Ioui
            if whole { for x in ["al", "el"] { if w.show.to_lowercase().starts_with(x) { v.push(format!("{x}{p}")); } } }
        }
        v
    }

    pub fn first_mask(&self, i: u32) -> u32 { self.w(i).first }
}
