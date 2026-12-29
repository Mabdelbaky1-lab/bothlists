//! Just enough JSON for one door: reading and writing, no crate.

#[derive(Clone, Debug, PartialEq)]
pub enum Json { Null, Bool(bool), Num(f64), Str(String), Arr(Vec<Json>), Obj(Vec<(String, Json)>) }

impl Json {
    pub fn get(&self, k: &str) -> &Json { if let Json::Obj(v) = self { if let Some(x) = v.iter().find(|x| x.0 == k) { return &x.1; } } &Json::Null }
    pub fn str(&self) -> &str { if let Json::Str(s) = self { s } else { "" } }
    pub fn arr(&self) -> &[Json] { if let Json::Arr(v) = self { v } else { &[] } }
    /// A cell: numbers become text without ".0".
    pub fn cell(&self) -> String {
        match self { Json::Str(s) => s.clone(), Json::Num(n) => if n.fract() == 0.0 && n.abs() < 1e17 { format!("{}", *n as i64) } else { n.to_string() }, Json::Bool(b) => b.to_string(), _ => String::new() }
    }
}

pub fn quote(s: &str, o: &mut String) {
    o.push('"');
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if (c as u32) < 32 => o.push_str(&format!("\\u{:04x}", c as u32)),
            c => o.push(c),
        }
    }
    o.push('"');
}

pub fn parse(s: &str) -> Result<Json, String> {
    let mut p = P { b: s.as_bytes(), s, i: 0 };
    let v = p.value(0)?;
    p.space();
    if p.i < p.b.len() { return Err(format!("unexpected text at {}", p.i)); }
    Ok(v)
}
struct P<'a> { b: &'a [u8], s: &'a str, i: usize }
impl P<'_> {
    fn space(&mut self) { while self.i < self.b.len() && matches!(self.b[self.i], b' ' | b'\n' | b'\r' | b'\t') { self.i += 1; } }
    fn err<T>(&self, m: &str) -> Result<T, String> { Err(format!("{m} at {}", self.i)) }
    fn value(&mut self, deep: u32) -> Result<Json, String> {
        if deep > 64 { return self.err("too deep"); }
        self.space();
        match self.b.get(self.i) {
            None => self.err("the text ends too early"),
            Some(b'"') => Ok(Json::Str(self.string()?)),
            Some(b'[') => {
                self.i += 1;
                let mut v = vec![];
                loop {
                    self.space();
                    if self.b.get(self.i) == Some(&b']') { self.i += 1; return Ok(Json::Arr(v)); }
                    if !v.is_empty() { if self.b.get(self.i) != Some(&b',') { return self.err("a comma is missing"); } self.i += 1; }
                    v.push(self.value(deep + 1)?);
                }
            }
            Some(b'{') => {
                self.i += 1;
                let mut v = vec![];
                loop {
                    self.space();
                    if self.b.get(self.i) == Some(&b'}') { self.i += 1; return Ok(Json::Obj(v)); }
                    if !v.is_empty() { if self.b.get(self.i) != Some(&b',') { return self.err("a comma is missing"); } self.i += 1; self.space(); }
                    if self.b.get(self.i) != Some(&b'"') { return self.err("a name is missing"); }
                    let k = self.string()?;
                    self.space();
                    if self.b.get(self.i) != Some(&b':') { return self.err("a colon is missing"); }
                    self.i += 1;
                    v.push((k, self.value(deep + 1)?));
                }
            }
            _ => {
                for (w, v) in [("true", Json::Bool(true)), ("false", Json::Bool(false)), ("null", Json::Null)] { if self.s[self.i..].starts_with(w) { self.i += w.len(); return Ok(v); } }
                let from = self.i;
                while self.i < self.b.len() && matches!(self.b[self.i], b'0'..=b'9' | b'-' | b'+' | b'.' | b'e' | b'E') { self.i += 1; }
                self.s[from..self.i].parse().map(Json::Num).or_else(|_| self.err("not a value"))
            }
        }
    }
    fn hex(&mut self) -> Result<u32, String> {
        let h = self.b.get(self.i..self.i + 4).and_then(|x| std::str::from_utf8(x).ok()).and_then(|x| u32::from_str_radix(x, 16).ok());
        self.i += 4;
        h.map_or_else(|| self.err("bad \\u"), Ok)
    }
    fn string(&mut self) -> Result<String, String> {
        self.i += 1;
        let mut o = String::new();
        loop {
            let from = self.i;
            while self.i < self.b.len() && self.b[self.i] != b'"' && self.b[self.i] != b'\\' { self.i += 1; }
            o.push_str(&self.s[from..self.i]);
            match self.b.get(self.i) {
                None => return self.err("a text does not end"),
                Some(b'"') => { self.i += 1; return Ok(o); }
                _ => {
                    let c = self.b.get(self.i + 1).copied().unwrap_or(0);
                    self.i += 2;
                    match c {
                        b'n' => o.push('\n'), b't' => o.push('\t'), b'r' => o.push('\r'), b'b' => o.push('\u{8}'), b'f' => o.push('\u{c}'),
                        b'"' | b'\\' | b'/' => o.push(c as char),
                        b'u' => {
                            let mut u = self.hex()?;
                            if (0xD800..0xDC00).contains(&u) && self.s.get(self.i..self.i + 2) == Some("\\u") {
                                self.i += 2;
                                let l = self.hex()?;
                                u = 0x10000 + ((u - 0xD800) << 10) + (l.wrapping_sub(0xDC00) & 0x3FF);
                            }
                            o.push(char::from_u32(u).unwrap_or('\u{FFFD}'));
                        }
                        _ => return self.err("bad escape"),
                    }
                }
            }
        }
    }
}
