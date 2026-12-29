use lists_engine::lists::{self, Decided, List};
use lists_engine::reason::{sentence, Dec};
use lists_engine::{api, Engine, Kind};
use std::io::{Read, Write};
use std::time::Instant;

const HELP: &str = "lists-engine: finds the same people and companies in two lists, in Arabic and Latin letters

  lists-engine pair [--company|--code] \"Name\" \"Name\"     two names and the reason
  lists-engine pairs [--company] file.tsv         id, first, second   ->   id, answer, score, reason
  lists-engine lists [--company|--person|--code] a.tsv b.tsv
                                                  row in a, row in b, same / ask / unsure, score, reason, reason in Arabic
                                                  (ask: at most 1 row in 20, the best first; unsure: the other doubtful ones)
  lists-engine json                               the same door as the web page: JSON in, JSON out

Files hold one row in each line, with tabs, headings first. Nothing is written except to the screen.
";

fn fail(m: &str) -> ! { eprintln!("lists-engine: {m}"); std::process::exit(2) }
fn table(p: &str) -> Vec<Vec<String>> {
    let b = std::fs::read(p).unwrap_or_else(|e| fail(&format!("{p}: {e}")));
    let s = String::from_utf8(b).unwrap_or_else(|_| fail(&format!("{p} is not UTF-8")));
    s.trim_start_matches('\u{feff}').lines().filter(|l| !l.trim().is_empty()).map(|l| l.split('\t').map(|c| c.trim().to_string()).collect()).collect()
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    let mut flag = |f: &str| { let n = args.len(); args.retain(|a| a != f); n != args.len() };
    let (company, person, code, time) = (flag("--company"), flag("--person"), flag("--code"), flag("--time"));
    // only for the test "what if names are missing in our list?": GAPS=10,1 leaves out one name in ten
    // SPELLINGS=file takes another table of spellings than data/spellings.tsv
    let mut e = match std::env::var("GAPS").ok().and_then(|g| g.split_once(',').and_then(|(a, b)| Some((a.parse().ok()?, b.parse().ok()?)))) { Some((n, s)) => Engine::with_gaps(n, s), None => match std::env::var("SPELLINGS") { Ok(f) => Engine::with_table(&std::fs::read_to_string(&f).unwrap_or_else(|x| fail(&format!("{f}: {x}")))), Err(_) => Engine::new() } };
    let kind = if company { Kind::Company } else if code { Kind::Code } else { Kind::Person };
    let mut o = std::io::BufWriter::new(std::io::stdout().lock());
    let a: Vec<&str> = args.iter().map(|x| x.as_str()).collect();
    let r = match a.as_slice() {
        ["pair", x, y] => {
            let r = e.pair(kind, x, y);
            let (en, ar) = sentence(r.dec, &r.facts);
            writeln!(o, "{} ({:.2})\n{en}\n{ar}", r.dec.text(), r.score)
        }
        ["pairs", f] => table(f).iter().skip(1).try_for_each(|r| {
            if r.len() < 3 { return Ok(()); }
            let x = e.pair(kind, &r[1], &r[2]);
            writeln!(o, "{}\t{}\t{:.2}\t{}", r[0], x.dec.text(), x.score, sentence(x.dec, &x.facts).0)
        }),
        ["lists", x, y] => {
            let t = Instant::now();
            let mut l: Vec<List> = vec![];
            for f in [x, y] {
                let mut rows = table(f);
                if rows.is_empty() { fail(&format!("{f} is empty")); }
                let head = rows.remove(0);
                let roles = lists::guess_roles(&head, &rows, &e);
                l.push(List { head, rows, roles });
            }
            let r = lists::run(&mut e, &l[0], &l[1], if company || person || code { Some(kind) } else { None }, &Decided::default()).unwrap_or_else(|m| fail(&m));
            if time {
                let n = |d: Dec| r.pairs.iter().filter(|p| p.dec == d).count();
                eprintln!("{} and {} rows, {} pairs compared, {} same, {} proposals, {} of them only on the sheet \"not sure\", {:.2} s", l[0].rows.len(), l[1].rows.len(), r.compared, n(Dec::Same), n(Dec::Ask), r.pairs.iter().filter(|p| p.later).count(), t.elapsed().as_secs_f64());
            }
            r.pairs.iter().try_for_each(|p| { let (en, ar) = sentence(p.dec, &p.facts); writeln!(o, "{}\t{}\t{}\t{:.3}\t{en}\t{ar}", p.a + 1, p.b + 1, if p.later { "unsure" } else { p.dec.text() }, p.score) })
        }
        ["json"] => {
            let mut s = String::new();
            if std::io::stdin().read_to_string(&mut s).is_err() { fail("the input is not UTF-8"); }
            writeln!(o, "{}", api::run(&mut e, &s))
        }
        _ => { print!("{HELP}"); std::process::exit(if a.is_empty() || a == ["--help"] { 0 } else { 2 }) }
    };
    if r.and_then(|_| o.flush()).is_err() { std::process::exit(1); }
}
