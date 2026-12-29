//! Lists the names whose Arabic and Latin spellings do not sound alike: most of them are typing mistakes in data/.
//!   cargo run --release --offline --example check_names [LIMIT]
use lists_engine::{sound, text, words};
fn main() {
    let limit: f32 = std::env::args().nth(1).and_then(|x| x.parse().ok()).unwrap_or(0.7);
    for (file, s) in [("names.txt", include_str!("../data/names.txt")), ("foreign.txt", include_str!("../data/foreign.txt"))] {
        for (n, l) in s.lines().enumerate() {
            let Some((a, r)) = l.split_once('=') else { continue };
            let kind = a.split_whitespace().next().unwrap_or("");
            if !["m", "f", "s", "e", "v"].contains(&kind) { continue; }
            let ar: Vec<String> = a.split_whitespace().skip(1).map(words::plain_arabic).collect();
            for la in r.split_whitespace().filter(|x| *x != "~") {
                let d = ar.iter().map(|x| sound::cross(x, &text::sound(la))).fold(9.0, f32::min);
                if d > limit { println!("{file}:{} {d:.2} {} {la}", n + 1, a.trim()); }
            }
        }
    }
}
