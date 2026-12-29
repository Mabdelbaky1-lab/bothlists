//! What is new in version 1. One test for each promise to the other parts of the page. All people, companies and numbers are invented.
use lists_engine::json::{self, Json};
use lists_engine::lists::{self, Decided, List, Outcome, Role};
use lists_engine::reason::Dec::{self, *};
use lists_engine::{api, equal, Engine, Kind};

fn list(rows: &[&[&str]]) -> List {
    let v: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|x| x.to_string()).collect()).collect();
    let roles = lists::guess_roles(&v[0], &v[1..], &Engine::new());
    List { head: v[0].clone(), rows: v[1..].to_vec(), roles }
}
fn column(head: &str, cells: &[&str]) -> List { let mut v: Vec<Vec<&str>> = vec![vec![head]]; v.extend(cells.iter().map(|x| vec![*x])); list(&v.iter().map(|x| x.as_slice()).collect::<Vec<_>>()) }
fn go(a: &List, b: &List) -> Outcome { lists::run(&mut Engine::new(), a, b, None, &Decided::default()).unwrap() }
fn short(o: &Outcome) -> Vec<(usize, usize, Dec)> { o.pairs.iter().map(|p| (p.a, p.b, p.dec)).collect() }
fn has(o: &Outcome, code: &str) -> bool { o.pairs.iter().any(|p| p.facts.iter().any(|f| f.code == code)) }
fn ask(e: &mut Engine, q: &str) -> Json { let r = json::parse(&api::run(e, q)).unwrap(); assert_eq!(r.get("error"), &Json::Null, "{q}"); r }
fn pair(a: &str, b: &str) -> Dec { let mut e = Engine::new(); let r = e.person(a, b).dec; assert_eq!(r, e.person(b, a).dec, "{a} | {b}"); r }

// ---------- the plain case

#[test]
fn two_lists_with_the_same_spelling() {
    // one word, two words, a word that is no name, the same name twice with another town
    let a = list(&[&["Name", "Town"], &["Nasser", ""], &["Hani Omar", "Jeddah"], &["Blue 7", ""], &["Omar Fahd", "Jeddah"], &["Omar Fahd", "Tabuk"], &["Saad Hani", ""]]);
    let b = list(&[&["Name", "Town"], &["Omar Fahd", "Tabuk"], &["blue 7", ""], &["Hani  Omar", "Jeddah"], &["Omar Fahd", "Jeddah"], &["nasser", ""]]);
    assert_eq!(short(&go(&a, &b)), [(0, 4, Same), (1, 2, Same), (2, 1, Same), (3, 3, Same), (4, 0, Same)]);
}
#[test]
fn the_same_letters_are_asked_if_something_speaks_against_it() {
    let h = ["Name", "Mobile"];
    let r = go(&list(&[&h, &["Hani Omar", "+44 7700 900001"], &["Saad Nasser", "+44 7700 900002"]]), &list(&[&h, &["Hani Omar", "+44 7700 900003"], &["Saad Nasser", "+44 7700 900002"]]));
    assert_eq!(short(&r), [(0, 0, Ask), (1, 1, Same)]);
}
#[test]
fn a_list_and_itself() {
    let own = ["Nasser", "Omar", "Fahd", "Hani", "Saad"];
    let l = List { head: vec!["Name".into()], rows: (0..200).map(|i| vec![format!("{} {} {}", own[i % 5], own[i / 5 % 5], own[i / 25 % 5])]).collect(), roles: vec![Role::Name] };
    let r = go(&l, &l);
    // 125 different names, 75 of them twice
    assert!(r.pairs.iter().all(|p| p.dec == Same && p.a == p.b) && r.pairs.len() == 200, "{}", r.pairs.len());
}
#[test]
fn earlier_lists_change_nothing() {
    // "Ibrahmi" four times in a list is a name of its own there. Once in the next list it is a slip again.
    let four = column("Name", &["Ibrahmi Omar Al-Rawi", "Ibrahmi Saad Al-Ani", "Ibrahmi Fahd Al-Shami", "Ibrahmi Hani Al-Turk"]);
    let (one, b) = (column("Name", &["Ibrahmi Omar Al-Rawi"]), column("Name", &["إبراهيم عمر الراوي"]));
    let mut e = Engine::new();
    let mut go = |a: &List| short(&lists::run(&mut e, a, &b, None, &Decided::default()).unwrap());
    assert_eq!(go(&one), [(0, 0, Same)]);
    assert_eq!(go(&four), [(0, 0, Ask)]);
    assert_eq!(go(&one), [(0, 0, Same)]);
}
#[test]
fn one_day_for_all_rows_proves_nothing() {
    let h = ["Name", "Birth date"];
    let day = "2026-12-28";
    let a = list(&[&h, &["ناصر عمر الراوي", day], &["هاني سعد العاني", day], &["فهد عمر الشهري", day]]);
    let b = list(&[&h, &["Nasser Al-Rawi", day], &["Hani Al-Ani", day], &["Fahd Al-Shehri", day]]);
    assert!(go(&a, &b).pairs.iter().all(|p| p.dec == Ask));
}

// ---------- columns

#[test]
fn new_columns_are_recognised() {
    use Role::*;
    let l = list(&[&["Staff no", "Name in English", "الاسم بالعربي", "IBAN", "Net salary", "Mobile"], &["E-1041", "Nasser Omar", "ناصر عمر", "XX00 0000 0000 0000 0001", "5,000.00", "+44 7700 900001"], &["E-1042", "Hani Omar", "هاني عمر", "XX00 0000 0000 0000 0002", "5,500.00", "+44 7700 900002"]]);
    assert_eq!(l.roles, [Code, Name, Name2, Iban, Amount, Phone]);
    let l = list(&[&["م", "رقم الفاتورة", "المبلغ", "التاريخ"], &["1", "ف-2201", "٥٥٠٠", "2026-01-05"], &["2", "ف-2207", "٧٠", "2026-01-06"]]);
    assert_eq!(l.roles, [Other, Code, Amount, Date]);
    let l = list(&[&["Employee name", "Company name"], &["ناصر عمر", "Red Lion"], &["هاني عمر", "Red Lion"]]);
    assert_eq!(l.roles, [Name, Other]);
    // no headings
    let l = list(&[&["a", "b", "c"], &["Nasser Omar", "7001", "1,200.50"], &["Hani Omar", "7002", "900.00"], &["Omar Fahd", "7003", "1,000.00"]]);
    assert_eq!(l.roles, [Name, Other, Amount]);
    assert_eq!(column("x", &["1001", "1002", "1003"]).roles, [Code]);
    assert_eq!(column("x", &["1", "2", "3"]).roles, [Code]);
    assert_eq!(column("x", &["Nasser", "Hani", "Omar"]).roles, [Name]);
    // "Amount in words" is no amount, "Department code" is no code of a person
    let l = list(&[&["Name", "Amount in words", "Department code"], &["Nasser Omar", "five hundred", "D12"], &["Hani Omar", "seventy", "D12"]]);
    assert_eq!(l.roles, [Name, Other, Other]);
}

// ---------- codes

#[test]
fn codes_equal_after_cleaning() {
    let a = column("Invoice", &["INV-1001", "inv 1002", "INV1003", "٢٠٢٦-٠٠٧", "A/12-7", "INV-1009"]);
    let b = column("Invoice no", &["inv1003", "INV-10-01", "2026 007", "INV-1002", "A-12/7", "INV-5550"]);
    let r = go(&a, &b);
    assert_eq!(r.kind, Some(Kind::Code));
    assert_eq!(short(&r), [(0, 1, Same), (1, 3, Same), (2, 0, Same), (3, 2, Same), (4, 4, Same)]);
}
#[test]
fn two_columns_of_amounts() {
    let r = go(&column("Amount", &["5,500.00", "70", "1,250.50", "70", "4812"]), &column("المبلغ", &["٧٠", "5500", "1250.5", "4821", "71"]));
    assert_eq!((r.kind, r.by), (Some(Kind::Code), Some((0, 0, Role::Amount))));
    assert_eq!(short(&r), [(0, 1, Same), (1, 0, Same), (2, 2, Same), (4, 3, Ask)]);
    // a heading on one side only
    assert_eq!(short(&go(&column("Amount", &["5,500", "70"]), &column("x", &["70", "5500", "81"]))), [(0, 1, Same), (1, 0, Same)]);
}
#[test]
fn codes_with_one_slip_are_asked_and_the_reason_says_which() {
    let mut e = Engine::new();
    for (a, b, code) in [("INV-2207", "INV-2270", "code_swapped"), ("INV-2207", "INV-2209", "code_other"), ("INV-2207", "INV-227", "code_gap"), ("INV-2207", "INV-22207", "code_gap"), ("INV-2207", "INV-22O7", "code_letters"), ("7l001", "71001", "code_letters"), ("0045", "45", "code_zeros"), ("INV-0045", "INV-45", "code_zeros"), ("1.25", "12.5", "code_marks")] {
        for (x, y) in [(a, b), (b, a)] {
            let r = e.pair(Kind::Code, x, y);
            assert_eq!((r.dec, r.facts[0].code), (Ask, code), "{x} {y}");
            let o = go(&column("Code", &[x]), &column("Code", &[y]));
            assert_eq!((o.pairs[0].dec, o.pairs[0].facts[0].code), (Ask, code), "{x} {y}");
        }
    }
    for (a, b) in [("INV-2207", "INV-2290"), ("12", "13"), ("INV-2207", "PO-2207"), ("ABCD", "ABCE")] { assert_eq!(e.pair(Kind::Code, a, b).dec, Different, "{a} {b}"); }
}
#[test]
fn the_next_invoice_is_no_slip() {
    // A has 1001 to 1100, B has 1051 to 1150
    let l = |from: usize| List { head: vec!["Invoice".into()], rows: (from..from + 100).map(|i| vec![format!("INV-{i}")]).collect(), roles: vec![Role::Code] };
    let r = go(&l(1001), &l(1051));
    assert_eq!((r.pairs.iter().filter(|p| p.dec == Same).count(), r.pairs.iter().filter(|p| p.dec == Ask && p.facts[0].code == "code_other").count()), (50, 0));
}
#[test]
fn a_code_twice_goes_with_the_same_amount() {
    let h = ["Invoice", "Amount"];
    let a = list(&[&h, &["INV-7", "500"], &["INV-7", "70"], &["INV-8", "9"]]);
    let b = list(&[&h, &["INV-7", "70.00"], &["INV-8", "9"], &["INV-8", "9"]]);
    let r = go(&a, &b);
    assert_eq!(short(&r), [(1, 0, Same), (2, 1, Same)]);
    assert_eq!((r.doubles[0][0].rows.clone(), r.doubles[1][0].rows.clone()), (vec![0, 1], vec![1, 2]));
    assert!(has(&r, "code_twice") && has(&r, "amount_same"));
}
#[test]
fn the_key_column_is_the_first_one_that_both_have() {
    let a = list(&[&["Order", "E-mail"], &["PO-1", "a@example.com"], &["PO-2", "b@example.com"]]);
    let b = list(&[&["E-mail", "x"], &["B@example.com", "red"], &["c@example.com", "blue"]]);
    let r = go(&a, &b);
    assert_eq!((r.by, short(&r)[0]), (Some((1, 0, Role::Email)), (1, 0, Same)));
    // names on one side only: there is nothing to compare
    assert!(lists::run(&mut Engine::new(), &column("Name", &["Nasser Omar"]), &column("Invoice", &["INV-1"]), None, &Decided::default()).is_err());
}

// ---------- all rows that fit, two name columns

#[test]
fn all_fitting_rows_stand_with_the_question() {
    let own = ["Omar", "Fahd", "Hani", "Saad", "Khalid", "Badr", "Majdi", "Yasser", "Waleed", "Tariq", "Ziad", "Rami", "Sami", "Adel"];
    let b = List { head: vec!["Name".into()], rows: own.iter().map(|x| vec![format!("Nasser {x} Al-Rawi")]).collect(), roles: vec![Role::Name] };
    let mut e = Engine::new();
    let r = lists::run(&mut e, &column("الاسم", &["ناصر الراوي"]), &b, None, &Decided::default()).unwrap();
    assert!(!r.pairs.is_empty() && r.pairs.len() <= 3);
    for p in &r.pairs {
        assert_eq!((p.dec, p.fits.len(), p.more), (Ask, 12, 2));
        assert_eq!((p.fits[0].b, &p.fits[0].key), (p.b, &p.key));
        let mut rows: Vec<usize> = p.fits.iter().map(|f| f.b).collect();
        rows.sort_unstable();
        rows.dedup();
        assert_eq!(rows.len(), 12);
        assert!(p.fits[1..].windows(2).all(|w| w[0].score >= w[1].score));
    }
}
#[test]
fn the_better_of_two_names_counts_and_the_reason_says_it() {
    let a = list(&[&["Name", "الاسم"], &["N. Alrawy", "ناصر عمر الراوي"], &["", "هاني سعد العاني"], &["Saad Omar Al-Rawi", ""]]);
    assert_eq!(a.roles, [Role::Name, Role::Name2]);
    let r = go(&a, &column("Name", &["Nasser Omar Al-Rawi", "Hani Saad Al-Ani", "سعد عمر الراوي"]));
    assert_eq!(short(&r), [(0, 0, Same), (1, 1, Same), (2, 2, Same)]);
    let f = r.pairs[0].facts.iter().find(|f| f.code == "by_column").unwrap();
    assert_eq!((f.a.as_str(), f.b.as_str()), ("الاسم", "Name"));
    // the two columns say two different things: one of them is wrong
    let b = list(&[&["Name", "الاسم"], &["Hani Omar Al-Rawi", "ناصر عمر الراوي"]]);
    let a = list(&[&["Name", "الاسم"], &["Nasser Omar Al-Rawi", "ناصر عمر الراوي"]]);
    assert_eq!(short(&go(&a, &b)), [(0, 0, Ask)]);
}
#[test]
fn staff_numbers_help_only_if_they_are_the_same_numbers() {
    let h = ["Staff no", "Name"];
    let a = list(&[&h, &["E-1041", "ناصر عمر الراوي"], &["E-1042", "هاني سعد العاني"]]);
    assert_eq!(short(&go(&a, &list(&[&h, &["E1042", "Hani Al-Ani"], &["E1041", "Nasser Al-Rawi"]]))), [(0, 1, Same), (1, 0, Same)]);
    // the other company counts from 1041 too
    assert!(go(&a, &list(&[&h, &["E1042", "Nasser Al-Rawi"], &["E1041", "Hani Al-Ani"]])).pairs.iter().all(|p| p.dec == Ask && !p.facts.iter().any(|f| f.code.starts_with("code"))));
    // "Staff no" here, "ID" there
    assert_eq!(short(&go(&a, &list(&[&["ID", "Name"], &["E1042", "Hani Al-Ani"], &["E1041", "Nasser Al-Rawi"]]))), [(0, 1, Same), (1, 0, Same)]);
}
#[test]
fn another_bank_account_is_no_other_person() {
    let h = ["Name", "IBAN"];
    let a = list(&[&h, &["ناصر عمر الراوي", "XX00 0000 0000 0000 0001"], &["هاني سعد العاني", "XX00 0000 0000 0000 0002"], &["فهد عمر الشهري", "XX00 0000 0000 0000 0003"]]);
    let b = list(&[&h, &["Nasser Omar Al-Rawi", "XX00 0000 0000 0000 0009"], &["Hani Al-Ani", "XX000000000000000002"], &["Fahd Omar Al-Shehri", "XX00 0000 0000 0000 0003"]]);
    let r = go(&a, &b);
    assert_eq!(short(&r), [(0, 0, Same), (1, 1, Same), (2, 2, Same)]);
    assert!(has(&r, "iban_same"));
}

// ---------- names that were cut off

#[test]
fn cut_after_35_letters() {
    for (x, y, want) in [
        ("MOHAMMED ABDULRAHMAN KHALID AL-OTAI", "محمد عبدالرحمن خالد العتيبي", Same),
        ("ABDULRAHMAN NASSER OMAR KHALEED AL-", "عبدالرحمن ناصر عمر خالد الشهري", Same),
        ("ABDULRAHMAN NASSER OMAR KHALID AL-S", "عبدالرحمن ناصر عمر خالد الشهري", Same),
        // the end fell into the grandfather's name
        ("ABDULRAHMAN ABDULLAH SAAD ABDULAZIZ", "عبدالرحمن عبدالله سعد عبدالعزيز الراوي", Same),
        ("ABDULRAHMAN MUSTAFA NASSER ABDULRAH", "عبدالرحمن مصطفى ناصر عبدالرحمن الراوي", Same),
        ("عبدالرحمن عبدالعزيز عبدالكريم القحط", "Abdulrahman Abdulaziz Abdulkarim Al-Qahtani", Same),
        // the letters that are left belong to another name
        ("ABDULRAHMAN MUSTAFA NASSER ABDULRAH", "عبدالرحمن مصطفى ناصر عبدالعزيز الراوي", Different),
        ("ABDULRAHMAN NASSER OMAR KHALID AL-R", "عبدالرحمن ناصر عمر خالد الشهري", Different)] {
        assert_eq!(x.chars().count(), 35, "{x}");
        assert_eq!(pair(x, y), want, "{x} | {y}");
    }
}
#[test]
fn a_name_that_may_be_whole_is_asked() {
    // Harb can be the family Harb or a part of Harbi
    assert_eq!(pair("Nasser Omar Al-Harb", "Nasser Omar Al-Harbi"), Ask);
    assert_eq!(pair("Nasser Omar Al-Harb", "ناصر عمر الحربي"), Ask);
    assert_eq!(pair("Nasser Omar Al-Faraj", "Nasser Omar Al-Faraji"), Ask);
    assert_ne!(pair("Abdulaziz Nasser Al-Salem", "Abdulaziz Nasser Al-Salemi"), Same);
}
#[test]
fn the_list_shows_where_it_was_cut() {
    // every name of B has at most 22 letters, so 22 letters mean "cut off" here
    let names = ["ناصر عبدالرحمن الشهري", "هاني عبدالعزيز القحطاني", "سعد عبدالكريم الزهراني", "عمر عبدالرحمن الدوسري", "بدر عبدالمجيد الغامدي", "خالد عمر الراوي", "فهد سعد العاني"];
    let latin = ["Nasser Abdulrahman Al-Shehri", "Hani Abdulaziz Al-Qahtani", "Saad Abdulkarim Al-Zahrani", "Omar Abdulrahman Al-Dosari", "Badr Abdulmajeed Al-Ghamdi", "Khalid Omar Al-Rawi", "Fahd Saad Al-Ani"];
    let cut: Vec<String> = latin.iter().map(|x| x.chars().take(22).collect::<String>().trim().to_string()).collect();
    assert_eq!(cut.iter().filter(|x| x.chars().count() == 22).count(), 5);
    let r = go(&column("الاسم", &names), &column("Name", &cut.iter().map(|x| x.as_str()).collect::<Vec<_>>()));
    for i in 0..7 { assert!(r.pairs.iter().any(|p| (p.a, p.b) == (i, i)), "{} is lost: {:?}", cut[i], short(&r)); }
    assert!(r.pairs.iter().all(|p| p.a == p.b || p.dec == Ask));
}
#[test]
fn a_company_that_was_cut_off() {
    let mut e = Engine::new();
    for (a, b, want) in [("SEA PEARL TRADING AND GEN CONTRACTI", "شركة لؤلؤة البحر للتجارة والمقاولات", Same), ("AL NAKHLA AL ZARQA TRADING ESTABLIS", "مؤسسة النخلة الزرقاء للتجارة", Same), ("AL NAKHLA AL ZARQA TRADING ESTABLIS", "شركة النخلة الزرقاء للتجارة", Ask), ("AL NAKHLA AL ZARQA TRANSPORT ESTABL", "مؤسسة النخلة الزرقاء للتجارة", Different)] {
        assert_eq!(a.chars().count(), 35);
        for (x, y) in [(a, b), (b, a)] { assert_eq!(e.company(x, y).dec, want, "{x} | {y}"); }
    }
}

#[test]
fn a_whole_column_was_cut_at_the_same_letter() {
    let arabic = ["مصطفى عمر ناصر عبدالرحمن الراوي", "ناصر عبدالرحمن هاني العتيبي", "خالد عبدالعزيز عمر الدوسري", "يوسف عبدالكريم سعد الزهراني", "عمر سعد الراوي"];
    let latin = ["MUSTAFA OMAR NASSER ABDULRAHMAN AL-RAWI", "NASSER ABDULRAHMAN HANI AL-OTAIBI", "KHALID ABDULAZIZ OMAR AL-DOSARI", "YOUSEF ABDULKARIM SAAD AL-ZAHRANI", "OMAR SAAD AL-RAWI"].map(|x| x.chars().take(28).collect::<String>());
    assert_eq!(latin.iter().map(|x| x.chars().count()).collect::<Vec<_>>(), [28, 28, 28, 28, 17]);
    let r = go(&column("الاسم", &arabic), &column("Name", &latin.iter().map(|x| x.as_str()).collect::<Vec<_>>()));
    assert_eq!(short(&r), (0..5).map(|i| (i, i, Same)).collect::<Vec<_>>());
    // the same name alone: 28 letters are no usual limit, so nobody knows that it was cut
    assert_ne!(pair(&latin[0], arabic[0]), Same);
}

// ---------- find, equal, key

#[test]
fn find_in_both_alphabets_and_with_half_words() {
    let mut e = Engine::new();
    let list = r#""list":{"rows":[["Name","Mobile","Note"],["ياسر حسن عطية","+44 7700 900123","new"],["Yasser Omar Al-Rawi","",""],["عمر ياسين","",""],["Abdulrahman Nasser","+1 202 555 0147",""],["عبدالرحمن هاني","","INV-7"]],"roles":["name","phone","other"]}"#;
    let mut find = |t: &str| -> Vec<u32> { ask(&mut e, &format!(r#"{{"op":"find","text":"{t}",{list},"most":20}}"#)).get("rows").arr().iter().map(|r| if let Json::Num(n) = r.get("row") { *n as u32 } else { 0 }).collect() };
    let sorted = |mut v: Vec<u32>| { v.sort_unstable(); v };
    assert_eq!(find("Yasser")[0], 2);
    assert_eq!(sorted(find("yaser")), [1, 2]);
    assert_eq!(sorted(find("ياسر")), [1, 2]);
    assert_eq!(sorted(find("yas")), [1, 2, 3]);
    assert_eq!(sorted(find("يا")), [1, 2, 3]);
    assert_eq!(sorted(find("abdul rah")), [4, 5]);
    assert_eq!(sorted(find("abdulr")), [4, 5]);
    assert_eq!(sorted(find("عبدالر")), [4, 5]);
    assert_eq!(find("yasser rawi"), [2]);
    assert_eq!(find("alrawi"), [2]);
    assert_eq!(find("900 123"), [1]);
    assert_eq!(find("٥٥٥"), [4]);
    assert_eq!(find("inv-7"), [5]);
    assert_eq!(find("zzzz"), []);
    assert_eq!(find("  "), []);
    // the last list is still there
    assert_eq!(ask(&mut e, r#"{"op":"find","text":"عطية"}"#).get("rows").arr().len(), 1);
    assert_ne!(json::parse(&api::run(&mut Engine::new(), r#"{"op":"find","text":"x"}"#)).unwrap().get("error"), &Json::Null);
}
#[test]
fn equal_only_says_different_when_it_is_sure() {
    let mut e = Engine::new();
    let (yes, no, open) = (Some(true), Some(false), None);
    for (kind, a, b, want) in [
        ("town", "Riyadh", "الرياض", yes), ("town", "Al Khobar", "الخبر", yes), ("town", "Riyadh", "جدة", no), ("town", "Zurgum", "زرقوم", yes), ("town", "Zurgum", "بلمند", open), ("town", "Riyadh", "Riaydh", open),
        ("text", "Nurse", "ممرض", open), ("text", "Nurse", "nurse ", yes), ("text", "Nurse", "Driver", no), ("text", "Sales", "المبيعات", yes), ("text", "Saudi", "مصري", no), ("text", "ممرض", "سائق", no), ("text", "Nurse", "", open), ("text", "Room 7", "Room ٧", yes),
        ("amount", "5,500.00", "٥٥٠٠", yes), ("amount", "SAR 5 500", "5.500,00", yes), ("amount", "٥٬٥٠٠٫٥٠ ر.س", "5500.5", yes), ("amount", "1.234", "1,234", yes), ("amount", "5,000", "5,500", no), ("amount", "(70)", "-70", yes), ("amount", "70", "-70", no), ("amount", "0.5", "5", no),
        ("date", "2026-01-05", "05/01/2026", yes), ("date", "03/04/2026", "2026-03-04", yes), ("date", "03/04/2026", "2026-04-03", yes), ("date", "03/04/2026", "2026-05-03", no), ("date", "5 Jan 2026", "٥ يناير ٢٠٢٦", yes), ("date", "1447/07/16", "2026-01-05", open), ("date", "soon", "2026-01-05", open), ("date", "20260105", "5-Jan-26", yes),
        ("iban", "XX00 0000 1", "xx0000001", yes), ("iban", "XX00 0000 1", "XX00 0000 2", no), ("number", "0012", "12", yes), ("code", "0012", "12", open), ("phone", "07700 900123", "+44 7700 900123", yes), ("phone", "+44 7700 900123", "+44 7700 900124", no), ("email", "A@example.com", "a@example.com", yes),
        ("name", "ناصر عمر الراوي", "Nasser Omar Al-Rawi", yes), ("name", "ناصر عمر الراوي", "Hani Omar Al-Rawi", no), ("name", "ناصر عمر الراوي", "Nasser Al-Rawi", open)] {
        for (x, y) in [(a, b), (b, a)] { assert_eq!(equal::equal(&mut e, kind, x, y), want, "{kind}: {x} | {y}"); }
    }
    assert_eq!(ask(&mut e, r#"{"op":"equal","pairs":[["town","Riyadh","الرياض"],["text","Nurse","ممرض"],["amount","5,500.00","٥٥٠٠"]]}"#).get("equal"), &Json::Arr(vec![Json::Bool(true), Json::Null, Json::Bool(true)]));
}
#[test]
fn a_match_by_hand_is_remembered() {
    let mut e = Engine::new();
    // two names that no rule brings together, for people and for codes
    for (role, a, b) in [("name", "ناصر عمر الراوي", "Bertil Kovalenkro"), ("code", "INV-1", "77-B")] {
        let k = ask(&mut e, &format!(r#"{{"op":"key","a":{{"row":["x","{a}"],"roles":["other","{role}"]}},"b":{{"row":["{b}"],"roles":["{role}"]}}}}"#)).get("key").str().to_string();
        assert!(k.len() == 32 && k.chars().all(|c| c.is_ascii_hexdigit()));
        let q = |decided: &str| format!(r#"{{"op":"lists","a":{{"rows":[["n","t"],["","{a}"],["","{a}9"]],"roles":["other","{role}"]}},"b":{{"rows":[["t"],["7"],["{b}"]],"roles":["{role}"]}},"decided":{{{decided}}}}}"#);
        assert_eq!(ask(&mut e, &q("")).get("pairs").arr().iter().filter(|p| p.get("answer").str() == "same").count(), 0);
        let r = ask(&mut e, &q(&format!(r#""{k}":"same""#)));
        let p: Vec<&Json> = r.get("pairs").arr().iter().filter(|p| p.get("answer").str() == "same").collect();
        assert_eq!((p.len(), p[0].get("a"), p[0].get("b"), p[0].get("key").str()), (1, &Json::Num(1.0), &Json::Num(2.0), k.as_str()));
        assert_eq!(r.get("used").arr().len(), 1);
    }
    // the key of a phone number that the whole office shares is the same one that "lists" makes
    let h = ["Name", "Mobile"];
    let office = "+44 7700 900100";
    let a = list(&[&h, &["Nasser Omar Al-Rawi", office], &["Hani Saad Al-Ani", office], &["Omar Fahd Al-Turk", office], &["Saad Hani Al-Shami", office], &["Fahd Badr Al-Harbi", office]]);
    let r = go(&a, &a);
    let one = |i: usize| List { head: a.head.clone(), rows: vec![a.rows[i].clone()], roles: a.roles.clone() };
    assert_eq!(lists::row_key(&mut e, &one(2), &one(2), None).unwrap(), r.pairs[2].key);
}
#[test]
fn names_keep_their_own_direction() {
    let mut e = Engine::new();
    for f in e.person("ناصر عمر الراوي", "N. Al-Rawi").facts.iter().filter(|f| !f.a.is_empty() && !f.a.chars().all(|c| c.is_ascii_digit())) {
        for s in [f.english(), f.arabic()] { assert!(s.contains(&format!("\u{2068}{}\u{2069}", f.a)), "{s}"); }
        assert!(!f.a.contains('\u{2068}'));
    }
}

// ---------- the table of spellings

#[test]
fn the_counts_decide_what_a_spelling_stands_for() {
    // zurbit is nearly always زربيط, dalmex is shared by two names, and one line is a mistake that was seen once
    let table = "زربيط\tzurbit\t95\nصربيت\tzurbit\t2\nدالمكس\tdalmex\t40\nظلمكش\tdalmex\t30\nزربيط\tsurpeet\t60\nدالمكس\tsurpeet\t1\nبردوش\tkrampol\t2\nحميد\thamid\t200\nحامد\thamid\t3\n";
    let mut e = Engine::with_table(table);
    let mut p = |a: &str, b: &str| { let r = e.person(a, b).dec; assert_eq!(r, e.person(b, a).dec); r };
    assert_eq!(p("Zurbit Omar Al-Rawi", "زربيط عمر الراوي"), Same);
    assert_eq!(p("Surpeet Omar Al-Rawi", "زربيط عمر الراوي"), Same);
    assert_eq!(p("Surpeet Omar Al-Rawi", "Zurbit Omar Al-Rawi"), Same);
    // two names share this one: the letters have to fit as well
    assert_eq!(p("Dalmex Omar Al-Rawi", "دالمكس عمر الراوي"), Same);
    assert_eq!(p("Dalmex Omar Al-Rawi", "ظلمكش عمر الراوي"), Ask);
    assert_eq!(p("Dalmex Omar Al-Rawi", "DALMEX OMAR AL RAWI"), Same);
    assert_eq!(p("Surpeet Omar Al-Rawi", "دالمكس عمر الراوي"), Different);
    // seen twice in all: that is no proof
    assert_ne!(p("Krampol Omar Al-Rawi", "بردوش عمر الراوي"), Same);
    // so many counts also settle a spelling that the hand-made list shares between two names
    assert_eq!(p("Hamid Omar Al-Rawi", "حميد عمر الراوي"), Same);
    assert_ne!(p("Hamid Omar Al-Rawi", "حامد عمر الراوي"), Same);
}
#[test]
fn the_table_may_be_empty_or_broken() {
    for table in ["", "\n\n", "محمد\tmohammed\n\tx\t3\nمحمد\t\t5\nx\ty\tz\n", "محمد\tmohammed\t4000000000\n"] {
        let mut e = Engine::with_table(table);
        assert_eq!(e.person("Mohammed Omar Al-Rawi", "محمد عمر الراوي").dec, Same);
        assert_eq!(e.person("Hamid Omar Al-Rawi", "حميد عمر الراوي").dec, Ask);
    }
}
#[test]
fn the_table_has_the_form_that_was_agreed() {
    let t = include_str!("../data/spellings.tsv");
    let arabic = |s: &str| !s.is_empty() && s.chars().all(|c| ('\u{0621}'..='\u{064A}').contains(&c));
    assert!(t.starts_with("# 1") && t.lines().next().unwrap().ends_with(" people"));
    let (mut pairs, mut names) = (0, std::collections::HashSet::new());
    for l in t.lines().skip(1) {
        let v: Vec<&str> = l.split('\t').collect();
        assert_eq!(v.len(), 3, "{l}");
        // one single word, or Abd and one word: never a whole name of somebody
        assert!(arabic(v[0].strip_prefix("عبد ").unwrap_or(v[0])), "{l}");
        if v[1] == "=" { assert!(arabic(v[2]) && v[2] != v[0], "{l}"); continue; }
        assert!(v[1].strip_prefix("abd ").unwrap_or(v[1]).chars().all(|c| c.is_ascii_lowercase()) && v[2].parse::<u32>().is_ok_and(|n| n > 0), "{l}");
        assert!(v[0].starts_with("عبد ") == v[1].starts_with("abd "), "{l}");
        assert!(names.insert((v[0], v[1])), "twice: {l}");
        pairs += 1;
    }
    assert!(pairs > 8000);
}

// ---------- names of other countries

#[test]
fn more_names_of_other_countries() {
    for (a, b, want) in [
        ("Ngozi Waweru", "نغوزي واويرو", Same), ("Emeka Kariuki", "إيميكا كاريوكي", Same), ("Mariama Kamau", "مارياما كاماو", Same), ("Jomar Villafuerte", "جومار فيلافويرتي", Same),
        ("Shahzad Cheema", "شهزاد تشيما", Same), ("Rukhsana Durrani", "رخسانا دوراني", Same), ("Nimal Gunawardena", "نيمال غوناواردينا", Same), ("Bishnu Koirala", "بيشنو كويرالا", Same),
        ("Chinedu Kulkarni", "Chinedu Deshpande", Different), ("Chinedu Koirala", "Chioma Koirala", Different), ("Emma Larsen", "Emma Larsson", Different), ("Pawel Kowalski", "Pawel Kaminski", Different)] {
        assert_eq!(pair(a, b), want, "{a} | {b}");
    }
}

/// Nothing a cell can hold may stop the engine, and A against B says the same as B against A.
#[test]
fn strange_cells_do_no_harm_here_either() {
    let bits = ["", " ", "0", "00", "O0", "-", "/", ".", ",", "٣", "٫", "INV", "inv-1", "1001", "1010", "١٠٠١", "ف", "محمد", "Al", "ال", "abd", "عبد", "(", ")", "@", "x@y", "€", "\u{202b}", "\u{2068}", "😀", "é", "ß", "\t", "Jan", "يناير", "2026", "31", "12", "99999999999999999999", "SAR", "ر.س", "din", "i", "ي"];
    let mut e = Engine::new();
    let mut s = 4711u64;
    let mut next = |n: usize| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % n as u64) as usize };
    let kinds = ["town", "amount", "date", "iban", "number", "code", "phone", "email", "name", "company", "text", "other"];
    let heads = ["Name", "الاسم", "Invoice", "Amount", "IBAN", "Date", "Mobile", "x", "", "Staff no", "E-mail", "Town"];
    for round in 0..4000 {
        let mut make = || (0..next(5)).map(|_| bits[next(bits.len())]).collect::<Vec<_>>().join(if next(3) > 0 { "" } else { " " });
        let (a, b) = (make(), make());
        for k in kinds { assert_eq!(equal::equal(&mut e, k, &a, &b), equal::equal(&mut e, k, &b, &a), "{k}: {a:?} | {b:?}"); }
        assert_eq!(e.pair(Kind::Code, &a, &b).dec, e.pair(Kind::Code, &b, &a).dec, "{a:?} | {b:?}");
        if round % 8 > 0 { continue; }
        // two small lists out of the same cells
        let mut table = |n: usize| { let w = 1 + next(3); let mut v = vec![(0..w).map(|_| heads[next(heads.len())].to_string()).collect::<Vec<_>>()]; for _ in 0..n { v.push((0..w).map(|_| (0..next(4)).map(|_| bits[next(bits.len())]).collect::<Vec<_>>().join(" ")).collect()); } v };
        let (x, y) = (table(6), table(5));
        let q = |v: &Vec<Vec<String>>| { let mut o = String::from("["); for (i, r) in v.iter().enumerate() { if i > 0 { o.push(','); } o.push('['); for (j, c) in r.iter().enumerate() { if j > 0 { o.push(','); } json::quote(c, &mut o); } o.push(']'); } o + "]" };
        for kind in ["auto", "person", "company", "code"] {
            let r = json::parse(&api::run(&mut e, &format!(r#"{{"op":"lists","kind":"{kind}","a":{{"rows":{}}},"b":{{"rows":{}}}}}"#, q(&x), q(&y)))).unwrap();
            let same: Vec<&Json> = r.get("pairs").arr().iter().filter(|p| p.get("answer").str() == "same").collect();
            for side in ["a", "b"] { let mut v: Vec<String> = same.iter().map(|p| format!("{:?}", p.get(side))).collect(); v.sort(); v.dedup(); assert_eq!(v.len(), same.len(), "one partner for each row"); }
        }
        let mut t = String::new();
        json::quote(&a, &mut t);
        json::parse(&api::run(&mut e, &format!(r#"{{"op":"find","text":{t},"list":{{"rows":{},"roles":["name"]}}}}"#, q(&x)))).unwrap();
    }
}

// ---------- found while the finished page was used with invented payrolls

#[test]
fn bin_can_hang_on_the_name_behind_it() {
    assert_eq!(pair("SARA ABDELRAHMAN BINSAEED", "سارة عبدالرحمن بن سعيد"), Same);
    assert_eq!(pair("Khaled Adel Bin Saeed", "Khalid Adel Binsaeed"), Same);
    assert_eq!(pair("Omar Hassan Bensaid", "عمر حسن بن سعيد"), Same);
    assert_eq!(pair("Omar Hassan Binsaeed", "عمر حسن بن سعد"), Different);
    // Bandar and Benjamin are names of their own
    assert_eq!(pair("Fahad Bandar Alharbi", "فهد بندر الحربي"), Same);
    assert_eq!(pair("Peter Benjamin Cole", "Peter Jamin Cole"), pair("Peter Benjamin Cole", "Peter Yamin Cole"));
}
#[test]
fn anand_is_one_name_in_both_scripts() {
    assert_eq!(pair("VIJAY ANAND SHARMA", "فيجاي أناند شارما"), Same);
    assert_ne!(pair("Vijay Anant Sharma", "فيجاي أناند شارما"), Same);
}

// ---------- what three office people and a tester found

fn told(o: &Outcome, a: usize) -> Vec<&'static str> { o.pairs.iter().filter(|p| p.a == a).flat_map(|p| p.facts.iter().map(|f| f.code)).collect() }
fn yes(keys: &[&str]) -> Decided { let mut d = Decided::default(); for k in keys { d.insert(k.to_string(), true); } d }

#[test]
fn a_name_that_is_only_mohammed_is_found() {
    let own = ["محمد", "Mohammed", "Md", "Mohammed Mohammed", "محمد محمد"];
    for x in own { assert_eq!(short(&go(&column("Name", &[x, "Nasser Omar"]), &column("Name", &["Nasser Omar", x]))), [(0, 1, Same), (1, 0, Same)], "{x}"); }
    assert_eq!(short(&go(&column("Name", &["محمد"]), &column("Name", &["Mohammed"]))), [(0, 0, Ask)]);
}
#[test]
fn an_answer_about_one_of_two_namesakes_is_not_used_again() {
    let h = ["Name", "Salary"];
    let a = list(&[&h, &["MOHAMMED RIZWAN", "3800"], &["MOHAMMED RIZWAN", "1650"], &["SAMEH GHONEIM", "2000"]]);
    let b = |rows: [&[&str]; 3]| list(&[&["الاسم", "الراتب"], rows[0], rows[1], rows[2]]);
    let first = go(&a, &b([&["محمد رضوان", "3800"], &["محمد رضوان", "1650"], &["سامح غنيم", "2000"]]));
    // the right row stands first because of the salary, but it stays a question
    for (i, want) in [(0, 0), (1, 1)] { let p = first.pairs.iter().find(|p| p.a == i).unwrap(); assert_eq!((p.dec, p.b, p.key.as_str()), (Ask, want, "")); assert_eq!(p.fits.len(), 2); }
    // the keys as an older version kept them: they fit four pairs of rows
    let one = |s: &str| lists::print(&format!("{s}|0"));
    let old = lists::fingerprint(one("mohammed rizwan"), one("محمد رضوان"));
    let again = lists::run(&mut Engine::new(), &a, &b([&["محمد رضوان", "1650"], &["سامح غنيم", "2000"], &["محمد رضوان", "3800"]]), None, &yes(&[&old])).unwrap();
    assert!(again.used.is_empty() && again.pairs.iter().filter(|p| p.a < 2).all(|p| p.dec == Ask));
    assert_eq!((again.pairs.iter().find(|p| p.a == 0).unwrap().b, again.pairs.iter().find(|p| p.a == 1).unwrap().b), (2, 0));
    // the same key is good if both names stand alone
    let single = lists::run(&mut Engine::new(), &column("Name", &["MOHAMMED RIZWAN"]), &column("Name", &["محمد رضوان"]), None, &yes(&[&old])).unwrap();
    assert_eq!((short(&single), single.used.len()), (vec![(0, 0, Same)], 1));
}
#[test]
fn the_same_account_is_never_only_in_one_list() {
    let h = ["Name", "IBAN"];
    // names whose spelling we do not know, a wife who is paid into the account of her husband
    let a = list(&[&h, &["Quillon Zabrek", "XX00 0000 0000 0000 0001"], &["Ferdok Omlin", "XX00 0000 0000 0000 0002"], &["Huda Sami Alnajjar", "XX00 0000 0000 0000 0003"], &["Nasser Omar Al-Rawi", "XX00 0000 0000 0000 0004"]]);
    let b = list(&[&h, &["كويلان زابراق", "XX000000000000000001"], &["Pherdog Hommelyn", "XX000000000000000002"], &["Tariq Nabil Shaheen", "XX000000000000000003"], &["ناصر عمر الراوي", "XX000000000000000004"]]);
    let r = go(&a, &b);
    for i in 0..4 { assert!(r.pairs.iter().any(|p| p.a == i && p.b == i), "{i}: {:?}", short(&r)); }
    assert_eq!(r.pairs.iter().find(|p| p.a == 2).unwrap().dec, Ask);
    assert!(told(&r, 2).contains(&"iban_same"));
}
#[test]
fn the_row_with_the_same_account_wins() {
    let h = ["Name", "IBAN", "Salary"];
    let a = list(&[&h, &["MOHAMMED SAIFUL ISLAM", "XX00 0000 0000 0000 0001", "1800"], &["Hani Omar", "XX00 0000 0000 0000 0002", "900"]]);
    let b = list(&[&h, &["MOHAMMED SAIFUL ISLAM", "XX00 0000 0000 0000 0007", "4250"], &["MD SAIFUL ISLAM", "XX00 0000 0000 0000 0001", "1800"], &["Hani Omar", "XX00 0000 0000 0000 0002", "900"]]);
    assert_eq!(short(&go(&a, &b)), [(0, 1, Same), (1, 2, Same)]);
}
#[test]
fn the_salary_chooses_the_row_to_look_at_and_never_decides() {
    let h = ["Name", "Salary"];
    let a = list(&[&h, &["MOHAMMED SAIFUL ISLAM", "1800"], &["Hani Omar", "900"], &["Omar Fahd", "700"]]);
    let b = list(&[&h, &["MOHAMMED SAIFUL ISLAM", "4250"], &["MD SAIFUL ISLAM", "1800"], &["Hani Omar", "900"], &["Omar Fahd", "750"]]);
    let r = go(&a, &b);
    let first = r.pairs.iter().find(|p| p.a == 0).unwrap();
    assert_eq!((first.dec, first.b, first.fits.len()), (Ask, 1, 2));
    // another salary alone is no question: this is what "What differs" is for
    assert!(short(&r).contains(&(2, 3, Same)) && short(&r).contains(&(1, 2, Same)));
    // the same salary makes nobody the same person
    assert_eq!(go(&list(&[&h, &["Nasser Al-Rawi", "1800"], &["Hani Omar", "900"]]), &list(&[&h, &["Nasser Omar Al-Rawi", "1800"], &["Hani Omar", "900"]])).pairs[0].dec, Ask);
}
#[test]
fn bare_numbers_belong_to_invoices() {
    let h = ["Invoice", "Amount"];
    let a = list(&[&h, &["INV-020729", "900"], &["INV-0104", "70"], &["INV-0105", "80"], &["PO-0301", "5"], &["INV-0301", "6"]]);
    let b = list(&[&h, &["20729", "900"], &["#0104", "70"], &["INV#0105", "80"], &["301", "5"]]);
    let r = go(&a, &b);
    assert_eq!(short(&r).iter().map(|x| (x.0, x.1, x.2)).collect::<Vec<_>>(), [(0, 0, Ask), (1, 1, Ask), (2, 2, Same), (3, 3, Ask), (4, 3, Ask)]);
    assert!(told(&r, 0).contains(&"code_bare"));
}
#[test]
fn hyphens_cut_a_number_into_parts() {
    let r = go(&column("Invoice", &["2026-1-11", "2026-11-1", "1-23", "1/2026", "12026"]), &column("Invoice", &["2026-11-1", "2026-1-11", "12-3", "12026", "1/2026"]));
    assert_eq!(short(&r), [(0, 1, Same), (1, 0, Same), (2, 2, Ask), (3, 4, Same), (4, 3, Same)]);
    assert!(r.doubles.iter().all(|d| d.is_empty()));
    assert_eq!(go(&column("Invoice", &["2026-1-11"]), &column("Invoice", &["2026-11-1"])).pairs[0].dec, Ask);
    // the spaces of an account mean nothing
    let h = ["IBAN"];
    assert_eq!(short(&go(&list(&[&h, &["XX00 0000 0000 0000 0001"]]), &list(&[&h, &["XX-0000-000000-0000-0001"]]))), [(0, 0, Same)]);
}
#[test]
fn a_date_is_a_birth_date_only_if_the_heading_says_so() {
    let roles = |head: &str| list(&[&["Name", head], &["Nasser Omar", "2026-12-01"], &["Hani Omar", "2026-12-02"]]).roles[1];
    assert_eq!(["Birth date", "DOB", "تاريخ الميلاد"].map(roles), [Role::Date; 3]);
    assert_eq!(["Date", "Payment date", "تاريخ التحويل"].map(roles), [Role::Other; 3]);
}
#[test]
fn another_birth_date_is_a_question_even_if_no_other_date_is_there() {
    let h = ["Name", "Birth date"];
    let r = go(&list(&[&h, &["Ahmed Ali Alharbi", "1960-01-02"], &["Hani Omar", ""]]), &list(&[&h, &["Ahmed Ali Alharbi", "1990-05-06"], &["Hani Omar", ""]]));
    assert_eq!(short(&r), [(0, 0, Ask), (1, 1, Same)]);
    assert!(told(&r, 0).contains(&"date_other"));
    // Hijri and ours: nobody knows
    assert_eq!(go(&list(&[&h, &["Ahmed Ali Alharbi", "1410-01-02"]]), &list(&[&h, &["Ahmed Ali Alharbi", "1990-05-06"]])).pairs[0].dec, Same);
}
#[test]
fn the_whole_column_says_which_number_is_the_day() {
    let h = ["Invoice", "Date"];
    let code = |a: [&str; 2], b: [&str; 2]| { let r = go(&list(&[&h, &["INV-0683", a[0]], &["INV-0900", a[1]]]), &list(&[&h, &["INV-683", b[0]], &["INV-0900", b[1]]])); told(&r, 0).into_iter().find(|c| c.starts_with("date")).unwrap_or("") };
    // day first in both: 12 October and 10 December
    assert_eq!(code(["12/10/2026", "25/10/2026"], ["10/12/2026", "26/10/2026"]), "date_other");
    // day first here, month first there
    assert_eq!(code(["12/10/2026", "25/10/2026"], ["10/12/2026", "10/25/2026"]), "date_same");
    // nobody knows
    assert_eq!(code(["12/10/2026", "05/10/2026"], ["10/12/2026", "05/10/2026"]), "date_maybe");
    assert_eq!(code(["12/10/2026", "05/10/2026"], ["12/10/2026", "05/10/2026"]), "date_same");
}
#[test]
fn a_slip_in_the_family_name_is_a_question() {
    for (a, b) in [("طارق وليد العتيبي", "طارق وليد العتيقي"), ("Tariq Waleed Almutairi", "طارق وليد المطري"), ("ناصر سعد العنزي", "ناصر سعد العنيزي"), ("Nasser Omar Al-Zurgumi", "Nasser Omar Al-Zurdumi"), ("Sahar Omar Alharbi", "سهر عمر الحربي")] { assert_ne!(pair(a, b), Same, "{a} | {b}"); }
    let mut e = Engine::new();
    for (a, b) in [("طارق وليد الزرقومي", "طارق وليد الزرقولي"), ("Nasser Omar Al-Zurgumi", "Nasser Omar Al-Zurdumi")] {
        let r = e.person(a, b);
        assert!(r.dec == Ask && !r.facts.iter().any(|f| f.code == "all_agree"), "{a} | {b}: {:?}", r.facts);
    }
    // the mobile number settles it
    let h = ["Name", "Mobile"];
    assert_eq!(go(&list(&[&h, &["طارق وليد الزرقومي", "+44 7700 900001"]]), &list(&[&h, &["طارق وليد الزرقولي", "07700 900001"]])).pairs[0].dec, Same);
}
#[test]
fn sayed_is_a_name_and_the_order_can_change() {
    let a = ["SYED NAWAZ KHAN", "VINOD KUMAR PATEL", "HARI B K", "PAPPU KUMAR MAHTO", "RAMI ADEL OMAR ZENDUK", "لمى مهند الخالدي"];
    let b = ["سيد نواز خان", "Patel Vinod Kumar", "Hari Bk", "Mahato Pappu Kumar", "Rami Adel Omar Quelfit", "لما مهند الخالدي"];
    let r = go(&column("Name", &a), &column("Name", &b));
    for i in 0..a.len() { assert!(r.pairs.iter().any(|p| p.a == i && p.b == i), "{} | {}", a[i], b[i]); }
    // father and son stay two people
    assert_eq!(pair("Nasser Omar Al-Rawi", "Omar Nasser Al-Rawi"), Different);
}
#[test]
fn bawabat_al_shamal_is_bawaba() {
    let mut e = Engine::new();
    for (a, b) in [("Bawabat Al Shamal Trading", "بوابة الشمال للتجارة"), ("Khutwat Al Shamal Trading", "خطوة الشمال للتجارة")] { assert_eq!(e.company(a, b).dec, Same, "{a}"); }
}
#[test]
fn one_person_twice_under_two_spellings() {
    let h = ["Name", "Mobile"];
    let a = list(&[&h, &["Huda Sami Alnajjar", "+44 7700 900001"], &["هدى النجار", "07700900001"], &["Nasser Omar", "+44 7700 900002"], &["Omar Fahd", "+44 7700 900002"]]);
    let r = go(&a, &column("Name", &["Priya Menon"]));
    assert_eq!(r.doubles[0].iter().map(|d| d.rows.clone()).collect::<Vec<_>>(), [vec![0, 1]]);
}
