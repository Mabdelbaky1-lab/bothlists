//! One test for each rule. All people and companies are invented.
use lists_engine::json::{self, Json};
use lists_engine::lists::{self, Decided, List, Role};
use lists_engine::reason::Dec::{self, *};
use lists_engine::{api, Engine, Kind};

fn people(cases: &[(&str, &str, Dec)]) {
    let mut e = Engine::new();
    for (a, b, want) in cases {
        for (x, y) in [(a, b), (b, a)] {
            let r = e.person(x, y);
            assert_eq!(r.dec, *want, "{x} | {y}: {:?}", r.facts.iter().map(|f| f.english()).collect::<Vec<_>>());
        }
    }
}
fn companies(cases: &[(&str, &str, Dec)]) {
    let mut e = Engine::new();
    for (a, b, want) in cases {
        for (x, y) in [(a, b), (b, a)] {
            let r = e.company(x, y);
            assert_eq!(r.dec, *want, "{x} | {y}: {:?}", r.facts.iter().map(|f| f.english()).collect::<Vec<_>>());
        }
    }
}
fn codes(a: &str, b: &str) -> Vec<&'static str> { Engine::new().person(a, b).facts.iter().map(|f| f.code).collect() }

#[test]
fn arabic_letters_are_equal_for_comparing() {
    people(&[("أحمد إبراهيم الشايع", "احمد ابراهيم الشايع", Same), ("فاطمة علي القاضي", "فاطمه على القاضى", Same), ("مُحَمَّد نـــاصر الراوي", "محمد ناصر الراوي", Same),
        ("رائد فؤاد العاني", "رايد فواد العاني", Same), ("علی کریم العانی", "علي كريم العاني", Same), ("ﻣﺤﻤﺪ ﻧﺎﺻﺮ الراوي", "محمد ناصر الراوي", Same)]);
}
#[test]
fn articles_joined_apart_or_missing() {
    people(&[("Nasser Khalid Al-Rawi", "Nasser Khalid AlRawi", Same), ("Nasser Khalid El Rawi", "ناصر خالد الراوي", Same), ("Nasser Khalid Rawi", "ناصر خالد الراوي", Same),
        ("Hani Omar As-Subaie", "Hani Omar Al Subaie", Same), ("Hani Omar Ash-Shehri", "هاني عمر الشهري", Same)]);
}
#[test]
fn abd_belongs_to_the_next_word() {
    people(&[("Abd al-Rahman Saad Al-Rawi", "عبدالرحمن سعد الراوي", Same), ("Abderrahmane Saad Al-Rawi", "Abdul Rahman Saad AlRawi", Same), ("عبد الله سعد الراوي", "Abdulla Saad Al Rawi", Same),
        ("Abdurrahman Saad Al-Rawi", "عبد الرحمن سعد الراوي", Same), ("Abdul Rahman Saad Al-Rawi", "Abdul Rahim Saad Al-Rawi", Different), ("عبدالعزيز سعد الراوي", "عبدالعظيم سعد الراوي", Different)]);
}
#[test]
fn din_and_allah_belong_to_the_word_before() {
    people(&[("Saif Eddine Omar Al-Rawi", "سيف الدين عمر الراوي", Same), ("Nooruddin Omar Al-Rawi", "نور الدين عمر الراوي", Same), ("Nasrallah Omar Al-Rawi", "نصر الله عمر الراوي", Same), ("Imad Al Din Omar Al-Rawi", "عماد عمر الراوي", Different)]);
}
#[test]
fn bin_and_titles_say_nothing() {
    people(&[("Fahad bin Nasser bin Omar Al-Rawi", "Fahad Nasser Omar Al-Rawi", Same), ("هند بنت ناصر الراوي", "Hind Nasser Al Rawi", Same), ("Dr. Hind Nasser Al Rawi", "أ. هند ناصر الراوي", Same), ("المهندس ناصر عمر الراوي", "Nasser Omar Al-Rawi", Same)]);
}
#[test]
fn regions_write_the_same_name_in_other_letters() {
    people(&[("Gamal Tarek Al-Rawi", "جمال طارق الراوي", Same), ("Djamel Cherif Al-Rawi", "جمال شريف الراوي", Same), ("Hocine Youssouf Al-Rawi", "حسين يوسف الراوي", Same), ("Mohd Gasem Al-Rawi", "محمد قاسم الراوي", Same)]);
}
#[test]
fn dangerous_neighbours_are_different() {
    people(&[("محمد ناصر الراوي", "محمود ناصر الراوي", Different), ("Hasan Nasser Al-Rawi", "حسين ناصر الراوي", Different), ("Salem Nasser Al-Rawi", "صالح ناصر الراوي", Different), ("عمر ناصر الراوي", "عمرو ناصر الراوي", Different),
        ("سعد ناصر الراوي", "Saud Nasser Al-Rawi", Different), ("منير ناصر الراوي", "منيرة ناصر الراوي", Different), ("Badr Nasser Al-Rawi", "بندر ناصر الراوي", Different), ("Omar Nasser Al-Harbi", "عمر ناصر الحارثي", Different)]);
    assert!(codes("محمد ناصر الراوي", "محمود ناصر الراوي").contains(&"lookalike"));
}
#[test]
fn a_spelling_that_fits_two_names_is_asked() {
    people(&[("Amir Nasser Al-Rawi", "عامر ناصر الراوي", Ask), ("Ameer Nasser Al-Rawi", "أمير ناصر الراوي", Same), 
        // these spellings stand in our list for two names each
        ("Salim Nasser Al-Rawi", "سالم ناصر الراوي", Ask), ("Salim Nasser Al-Rawi", "سليم ناصر الراوي", Ask), ("HAMID NASSER AL-RAWI", "حميد ناصر الراوي", Ask), ("Hamid Nasser Al-Rawi", "Hameed Nasser Al-Rawi", Ask),
        // our list has this one for two names, but the people in the table write only one of them like this
        ("Amina Nasser Al-Rawi", "آمنة ناصر الراوي", Ask), ("Amina Nasser Al-Rawi", "أمينة ناصر الراوي", Same),
        // and these for one only
        ("Salem Nasser Al-Rawi", "سالم ناصر الراوي", Same), ("Hameed Nasser Al-Rawi", "حميد ناصر الراوي", Same), ("Hamid Nasser Al-Rawi", "HAMID NASSER AL RAWI", Same), ("Hamad Nasser Al-Rawi", "حمد ناصر الراوي", Same)]);
}
#[test]
fn a_missing_name_is_a_question_only_when_too_little_is_left() {
    people(&[("ناصر عمر فهد الراوي", "Nasser Omar Al-Rawi", Same), ("ناصر عمر الراوي", "Nasser Al-Rawi", Ask), ("ناصر عمر فهد", "Nasser Omar", Ask), ("ناصر عمر فهد هاني", "Nasser Omar Fahd", Same), ("ناصر الراوي", "Nasser Al-Rawi", Same),
        ("ناصر عمر فهد الراوي", "ناصر فهد الراوي", Ask)]);
    let mut e = Engine::new();
    let r = e.person("ناصر عمر الراوي", "Nasser Al-Rawi");
    let f = r.facts.iter().find(|f| f.code == "missing").unwrap();
    assert_eq!((f.place, f.list, f.a.as_str()), ("father", 'b', "عمر"));
}
#[test]
fn family_relations() {
    // father and son, brothers, cousins
    people(&[("ناصر عمر الراوي", "عمر ناصر الراوي", Different), ("ناصر عمر فهد الراوي", "عمر فهد هاني الراوي", Different), ("هاني عمر فهد الراوي", "Nasser Omar Fahd Al-Rawi", Different), ("ناصر عمر فهد الراوي", "Nasser Omar Hani Al-Rawi", Different)]);
    assert!(codes("ناصر عمر فهد الراوي", "عمر فهد هاني الراوي").contains(&"father_son"));
}
#[test]
fn the_order_is_turned_only_when_the_family_name_is_marked() {
    people(&[("Al-Rawi, Nasser Omar", "ناصر عمر الراوي", Same), ("الراوي ناصر عمر", "Nasser Omar Al-Rawi", Same), ("Khalid Saad", "سعد خالد", Ask), ("HOLLOWAY Peter", "Peter Holloway", Same), ("Khalid Saad Omar", "سعد خالد عمر", Different)]);
}
#[test]
fn letters_nicknames_and_junior() {
    people(&[("N. Omar Al-Rawi", "Nasser Omar Al-Rawi", Ask), ("Nasser Omar F. Al-Rawi", "ناصر عمر فهد الراوي", Same), ("Nasser Omar H. Al-Rawi", "ناصر عمر فهد الراوي", Different), ("Bill Penrose", "William Penrose", Same), ("Alex Penrose", "Alexandra Penrose", Ask),
        ("Peter J. Penrose", "Peter John Penrose", Same), ("Edwin Penrose Jr.", "Penrose, Edwin Jr.", Same), ("Edwin Penrose Jr.", "Edwin Penrose Sr.", Different), ("Edwin Penrose Jr.", "Edwin Penrose", Ask), ("Jon Smyth", "Smith, John", Ask)]);
}
#[test]
fn slips_glued_words_and_cut_ends() {
    people(&[("Nasser Omar Al-Shehri", "Naser Omar Al-Sherhi", Same), ("Ibrahmi Omar Al-Rawi", "إبراهيم عمر الراوي", Same), ("ناصرعمر الراوي", "ناصر عمر الراوي", Same), ("NasserOmar Al-Rawi", "Nasser Omar Al-Rawi", Same),
        ("Mary Jane Penrose", "Maryjane Penrose", Same), ("ABDULRAHMAN NASSER OMAR AL-SHAMM", "عبدالرحمن ناصر عمر الشمري", Same)]);
}
#[test]
fn unknown_names_are_compared_by_sound() {
    people(&[("Bertil Kovalenkro", "بيرتيل كوفالينكرو", Same), ("Nasser Omar Al-Zurgumi", "ناصر عمر الزرقومي", Same), ("Bertil Kovalenkro", "Bertil Tomasowitz", Different), ("Olumide Adeyemi", "Olumide Adeyemo", Ask), ("Bertil Kovalenkro", "Bertil Kovalenrko", Same)]);
}
#[test]
fn legal_forms() {
    companies(&[("Sea Pearl Trading LLC", "شركة لؤلؤة البحر للتجارة المحدودة", Same), ("Sea Pearl Trading Co. Ltd.", "Sea Pearl Trading W.L.L.", Same), ("شركة لؤلؤة البحر للتجارة ذ.م.م", "شركة لؤلؤة البحر للتجارة ذات مسؤولية محدودة", Same), ("Sea Pearl Trading Est.", "Sea Pearl Trading Co.", Ask)]);
}
#[test]
fn trade_names_are_translated_or_written_by_sound() {
    companies(&[("Red Lion Transport Co.", "شركة الأسد الأحمر للنقل", Same), ("Al Asad Al Ahmar Transport Co.", "شركة الأسد الأحمر للنقل", Same), ("Red Lion Transport Co.", "شركة الأسد الأخضر للنقل", Different), ("Zumorix Transport Co.", "شركة زوموريكس للنقل", Same), ("Seven Hills Catering", "شركة التلال السبعة للتموين", Same), ("Quixotic Tree Trading", "شركة الشجرة الحالمة للتجارة", Ask)]);
}
#[test]
fn business_branch_and_number() {
    companies(&[("Red Lion Trading Co.", "Red Lion Transport Co.", Different), ("Red Lion Co.", "Red Lion Transport Co.", Ask), ("Red Lion Trading Co. - Jeddah Branch", "شركة الأسد الأحمر للتجارة فرع جدة", Same),
        ("Red Lion Trading Co. (Jeddah)", "شركة الأسد الأحمر للتجارة فرع الرياض", Different), ("Red Lion Trading Co. (Jeddah)", "Red Lion Trading Co.", Ask), ("Red Lion Trading Co. 1", "Red Lion Trading Co. 2", Different)]);
}
#[test]
fn owners_sons_and_partners() {
    companies(&[("Nasser Al-Rawi & Sons Trading Co.", "شركة ناصر الراوي وأولاده للتجارة", Same), ("Nasser Al-Rawi & Sons Trading Co.", "شركة ناصر الراوي للتجارة", Ask), ("شركة ناصر الراوي وشركاه للتجارة", "Nasser Al Rawi & Partners Trading", Same), ("Yasser Al-Rawi Trading Co.", "شركة ناصر الراوي للتجارة", Different)]);
}
#[test]
fn short_forms_of_business_words() {
    companies(&[("Red Lion Gen. Trdg. & Cont. Est.", "Red Lion General Trading and Contracting Establishment", Same), ("Red Lion R.E. Dev. Co.", "شركة الأسد الأحمر للتطوير العقاري", Same)]);
}

// Repairs after the first exam (notes/RESULT.md). The names are new ones, not those of the exam.
#[test]
fn amna_and_ameena_are_two_women() {
    people(&[("آمنة ناصر الراوي", "أمينة ناصر الراوي", Different), ("Amnah Nasser Al-Rawi", "أمينة ناصر الراوي", Different), ("Ameena Nasser Al-Rawi", "أمينة ناصر الراوي", Same), ("Amna Nasser Al-Rawi", "آمنة ناصر الراوي", Same)]);
}
#[test]
fn a_doubtful_family_name_is_asked_even_if_three_names_agree() {
    people(&[("هاني عمر فهد البدري", "هاني عمر فهد البكري", Ask), ("Hani Omar Fahd Al-Badri", "هاني عمر فهد البكري", Ask)]);
}
#[test]
fn aamri_and_omari_are_two_families() {
    people(&[("Hani Fahd Al-Aamri", "Hani Fahd Al-Omari", Different), ("Hani Fahd Al-Aamri", "هاني فهد العامري", Same), 
        // everybody in the table who writes Amri is a عمري
        ("Hani Fahd Al-Amri", "هاني فهد العمري", Same)]);
}
#[test]
fn michel_and_michele_are_a_man_and_a_woman() {
    people(&[("Michel Penrose", "Michèle Penrose", Different), ("Michelle Penrose", "Michèle Penrose", Same)]);
}
#[test]
fn dhaif_allah_is_one_name() {
    people(&[("Omar Dhaif Allah Al-Rawi", "عمر ضيف الله الراوي", Same), ("Dhaifallah Omar Al-Rawi", "ضيفالله عمر الراوي", Same), ("Daifullah Omar Al-Rawi", "ضيف الله عمر الراوي", Same)]);
}
#[test]
fn a_gap_in_the_word_list_is_a_question() {
    companies(&[
        // "wobbly" and "المتأرجحة" are in no list of ours
        ("Wobbly Tree Trading Co.", "شركة الشجرة المتأرجحة للتجارة", Ask), ("Sharon Tree Trading Co.", "شركة شجرة السكينة للتجارة", Ask),
        // the meaning of both words is known, so these are two companies
        ("Red Tree Trading Co.", "شركة الشجرة الخضراء للتجارة", Different),
        // an Arab name would be written by sound
        ("Nasser Trading Co.", "شركة النخلة للتجارة", Different),
        ("Secret Lantern Trading Co.", "شركة الفانوس السري للتجارة", Same)]);
}
#[test]
fn tony_is_anthony_and_toni_is_antonia() {
    people(&[("Tony Penrose", "Anthony Penrose", Same), ("Tony Penrose", "Antonia Penrose", Different)]);
}
#[test]
fn two_other_last_names_are_more_than_a_missing_one() {
    people(&[("هاني عمر فهد البقمي", "HANI OMAR FAHD NAJM", Ask), ("هاني عمر فهد البقمي", "HANI OMAR FAHD", Same)]);
}
#[test]
fn names_of_other_countries() {
    people(&[
        ("محمد شفيق الإسلام", "Md Shafiqul Islam", Same), ("SHAFIQUR RAHMAN", "Shafiq Rahman", Same),
        ("عبدرب النبي عمر الراوي", "Abdrabalnabi Omar Al-Rawi", Same), ("عبد رب النبي عمر الراوي", "Abd Rab Al Nabi Omar Al-Rawi", Same), ("عبدرب النبي عمر الراوي", "Abdulnabi Omar Al-Rawi", Different),
        ("Suresh S/O Mohan Nair", "Suresh Mohan Nair", Same), ("Suresh Kumar S/O Mohan", "Suresh Kumar S/O Gopal", Different),
        ("TRAN THI MAI ANH", "Mai Anh Tran Thi", Same), ("Tran Van Binh", "Tran Van Bich", Different),
        ("S. Mohan", "Mohan Suresh", Ask), ("Ana Lopez Ramos", "Ana Ramos Torres", Ask)]);
}
#[test]
fn a_letter_can_stand_for_the_grandfather() {
    people(&[("Hani F. Al-Rawi", "هاني عمر فهد الراوي", Ask), ("Hani K. Al-Rawi", "هاني عمر فهد الراوي", Different)]);
}
#[test]
fn first_letters_of_a_company() {
    companies(&[("RLT Transport", "Red Lion Trading Transport Co.", Ask), ("BWC Contracting", "Blue Wing Contracting Co.", Ask), ("XYZ Contracting", "Blue Wing Contracting Co.", Different), ("Zumorix GmbH", "ZUMORIX G.M.B.H.", Same)]);
}
#[test]
fn few_questions_and_the_best_first() {
    // 300 people without a father's name on one side: all of them are doubtful
    let own = ["Nasser", "Omar", "Fahd", "Hani", "Saad", "Khalid", "Badr", "Majdi", "Yasser", "Waleed"];
    let fam = ["Rawi", "Ani", "Shehri", "Harbi", "Subaie", "Anazi", "Dosari", "Ghamdi", "Zahrani", "Qahtani"];
    let head = vec!["Name".to_string()];
    let a = List { head: head.clone(), rows: (0..300).map(|i| vec![format!("{} {} Al-{}", own[i % 10], own[i / 10 % 10], fam[(i / 100 * 3 + i) % 10])]).collect(), roles: vec![Role::Name] };
    let b = List { head, rows: (0..100).map(|i| vec![format!("{} Al-{}", own[i % 10], fam[i / 10])]).collect(), roles: vec![Role::Name] };
    let r = lists::run(&mut Engine::new(), &a, &b, None, &Decided::default()).unwrap();
    let rows = |later: bool| { let mut v: Vec<usize> = r.pairs.iter().filter(|p| p.dec == Ask && p.later == later).map(|p| p.a).collect(); v.dedup(); v.len() };
    assert_eq!(rows(false), 300 / lists::ROWS_FOR_ONE_QUESTION);
    assert!(rows(true) > 20, "{}", rows(true));
    let best = |later: bool| r.pairs.iter().filter(move |p| p.dec == Ask && p.later == later).map(|p| p.score);
    let last = r.pairs.iter().filter(|p| !p.later).map(|p| (p.a, p.score)).fold(std::collections::HashMap::<usize, f64>::new(), |mut m, (a, s)| { let e = m.entry(a).or_default(); *e = e.max(s); m }).into_values().fold(1.0, f64::min);
    assert!(best(true).fold(0.0, f64::max) <= last);
}

fn list(rows: &[&[&str]]) -> List {
    let v: Vec<Vec<String>> = rows.iter().map(|r| r.iter().map(|x| x.to_string()).collect()).collect();
    let e = Engine::new();
    let roles = lists::guess_roles(&v[0], &v[1..], &e);
    List { head: v[0].clone(), rows: v[1..].to_vec(), roles }
}
fn run(a: &List, b: &List) -> Vec<(usize, usize, Dec)> { lists::run(&mut Engine::new(), a, b, None, &Decided::default()).unwrap().pairs.iter().map(|p| (p.a, p.b, p.dec)).collect() }

#[test]
fn columns_are_recognised() {
    let l = list(&[&["م", "اسم الموظف", "المدينة", "رقم الجوال", "تاريخ الميلاد", "رقم الهوية"], &["1", "ناصر عمر الراوي", "جدة", "0500000001", "1990-01-02", "1000000001"]]);
    assert_eq!(l.roles, [Role::Other, Role::Name, Role::Town, Role::Phone, Role::Date, Role::Id]);
    let l = list(&[&["a", "b", "c"], &["1", "Nasser Omar", "+966 50 000 0001"], &["2", "Hani Omar", "0500000002"], &["3", "Omar Fahd", "0500000003"]]);
    assert_eq!(l.roles, [Role::Other, Role::Name, Role::Phone]);
    let l = list(&[&["Employee", "Employee name", "Account number", "Bank name"], &["1041", "Nasser Omar", "7001", "First Palm Bank"], &["1042", "Hani Omar", "7002", "First Palm Bank"]]);
    assert_eq!(l.roles, [Role::Code, Role::Name, Role::Id, Role::Other]);
    let l = list(&[&["اسم البنك", "اسم صاحب الحساب", "رقم الحساب"], &["بنك النخلة", "ناصر عمر", "7001"]]);
    assert_eq!(l.roles, [Role::Other, Role::Name, Role::Id]);
    let l = list(&[&["Account holder name", "Employee"], &["Nasser Omar", "Hani Omar"]]);
    assert_eq!(l.roles, [Role::Name, Role::Other]);
}
#[test]
fn a_phone_decides_a_short_name_but_never_two_own_names() {
    let a = list(&[&["Name", "Phone"], &["ناصر عمر فهد الراوي", "0500000001"], &["عمر فهد الراوي", "0500000009"]]);
    assert_eq!(run(&a, &list(&[&["Name", "Phone"], &["Nasser Al-Rawi", "+966 50 000 0001"]])), [(0, 0, Same)]);
    assert_eq!(run(&a, &list(&[&["Name", "Phone"], &["Nasser Al-Rawi", ""]])), [(0, 0, Ask)]);
    // the son has the phone of his father
    assert_eq!(run(&a, &list(&[&["Name", "Phone"], &["Nasser Omar Fahd Al-Rawi", "0500000009"]])), [(0, 0, Same)]);
    assert_eq!(run(&a, &list(&[&["Name", "Phone"], &["Hani Omar Fahd Al-Rawi", "0500000009"]])), [(1, 0, Ask)]);
}
#[test]
fn the_same_name_twice_in_one_list_is_asked() {
    let b = [&["Name", "Phone"][..], &["Nasser Omar Al-Rawi", ""]];
    let a = list(&[&["Name", "Phone"], &["ناصر عمر الراوي", "0500000001"], &["ناصر عمر الراوي", "0500000002"]]);
    assert!(run(&a, &list(&b)).iter().all(|x| x.2 == Ask));
    let r = lists::run(&mut Engine::new(), &a, &list(&b), None, &Decided::default()).unwrap();
    assert_eq!(r.doubles[0].len(), 1);
    assert_eq!((r.doubles[0][0].rows.clone(), r.doubles[0][0].same), (vec![0, 1], false));
    // another column decides
    assert_eq!(run(&a, &list(&[&["Name", "Phone"], &["Nasser Omar Al-Rawi", "0500000002"]])), [(1, 0, Same)]);
}
#[test]
fn another_birth_date_speaks_against_it() {
    let h = ["Name", "Birth date"];
    let a = list(&[&h, &["ناصر عمر الراوي", "1990-01-02"], &["هاني عمر الراوي", "1991-03-04"], &["فهد سعد العاني", "1980-05-06"]]);
    let b = list(&[&h, &["Nasser Omar Al-Rawi", "1955-07-08"], &["Hani Omar Al-Rawi", "04/03/1991"], &["Fahd Saad Al-Ani", "06/05/1980"]]);
    assert_eq!(run(&a, &b), [(0, 0, Ask), (1, 1, Same), (2, 2, Same)]);
}
#[test]
fn one_partner_for_each_row() {
    let a = list(&[&["Name"], &["ناصر عمر الراوي"], &["ناصر عمر فهد الراوي"]]);
    let b = list(&[&["Name"], &["Nasser Omar Fahd Al-Rawi"], &["Nasser Omar Hani Al-Rawi"]]);
    let r = run(&a, &b);
    let same: Vec<_> = r.iter().filter(|x| x.2 == Same).collect();
    assert!(same.contains(&&(1, 0, Same)), "{r:?}");
    assert!(same.iter().all(|x| same.iter().filter(|y| y.1 == x.1 || y.0 == x.0).count() == 1));
}
#[test]
fn a_common_name_proves_less_than_a_rare_one() {
    // the same pair "own name, father, family" among many people who share these names, and alone
    let (own, fam) = (["Nasser", "Omar", "Fahd", "Hani", "Saad", "Khalid"], ["Rawi", "Ani", "Shehri"]);
    let mut v: Vec<Vec<String>> = vec![vec!["Name".into()]];
    for i in 0..1500 { v.push(vec![format!("{} {} {} Al-{}", own[i % 6], own[i / 6 % 6], own[i / 36 % 6], fam[i / 216 % 3])]); }
    let mut l = List { head: v[0].clone(), rows: v[1..].to_vec(), roles: vec![Role::Name] };
    let b = List { head: v[0].clone(), rows: vec![vec!["ناصر عمر الراوي".into()], vec!["ظافر معاذ التكريتي".into()]], roles: vec![Role::Name] };
    l.rows.push(vec!["Dhafer Muath Fahd Al-Tikriti".into()]);
    let r = run(&l, &b);
    assert!(r.contains(&(1500, 1, Same)));
    assert!(!r.iter().any(|x| x.1 == 0 && x.2 == Same));
}
#[test]
fn the_engine_remembers_a_decision() {
    let (a, b) = (list(&[&["Name"], &["ناصر عمر الراوي"]]), list(&[&["Name"], &["Nasser Al-Rawi"]]));
    let mut e = Engine::new();
    let first = lists::run(&mut e, &a, &b, None, &Decided::default()).unwrap();
    assert_eq!(first.pairs[0].dec, Ask);
    // the key shows no name, and it is the same when the lists are swapped
    assert!(first.pairs[0].key.len() == 32 && first.pairs[0].key.chars().all(|c| c.is_ascii_hexdigit()));
    assert_eq!(lists::run(&mut e, &b, &a, None, &Decided::default()).unwrap().pairs[0].key, first.pairs[0].key);
    for (say, want) in [(true, vec![Same]), (false, vec![])] {
        let mut d = Decided::default();
        d.insert(first.pairs[0].key.clone(), say);
        assert_eq!(lists::run(&mut e, &a, &b, None, &d).unwrap().pairs.iter().map(|p| p.dec).collect::<Vec<_>>(), want);
    }
}
#[test]
fn a_repeated_unknown_word_is_a_name_and_no_slip() {
    // "Ibrahima" again and again in one list is a name
    let mut e = Engine::new();
    let a = List { head: vec!["Name".into()], rows: vec![vec!["Ibrahmi Omar Al-Rawi".into()], vec!["Ibrahmi Saad Al-Ani".into()], vec!["Ibrahmi Fahd Al-Shami".into()], vec!["Ibrahmi Hani Al-Turk".into()]], roles: vec![Role::Name] };
    let b = List { head: vec!["Name".into()], rows: vec![vec!["إبراهيم عمر الراوي".into()]], roles: vec![Role::Name] };
    let r = lists::run(&mut e, &a, &b, Some(Kind::Person), &Decided::default()).unwrap();
    assert_eq!(r.pairs.iter().map(|p| p.dec).collect::<Vec<_>>(), [Ask]);
}
#[test]
fn the_door_speaks_json() {
    let mut e = Engine::new();
    let r = api::run(&mut e, r#"{"op":"lists","a":{"rows":[["No","Name"],[1,"Red Lion Trading \"LLC\""]]},"b":{"rows":[["الرقم","اسم الشركة"],[1,"\u0634ركة الأسد الأحمر للتجارة"]]}}"#);
    let j = json::parse(&r).unwrap();
    assert_eq!(j.get("kind").str(), "company");
    assert_eq!(j.get("same"), &Json::Num(1.0));
    let p = &j.get("pairs").arr()[0];
    assert_eq!(p.get("answer").str(), "same");
    assert!(p.get("en").str().ends_with('.') && p.get("ar").str().contains('«'));
    for bad in ["", "{", "{\"op\":\"x\"}", "[1,2", "{\"op\":\"lists\"}", "{\"op\":\"pair\",\"kind\":\"cat\"}"] { assert!(json::parse(&api::run(&mut e, bad)).unwrap().get("error") != &Json::Null, "{bad}"); }
}
#[test]
fn every_fact_has_an_arabic_sentence() {
    let mut e = Engine::new();
    for (a, b) in [("Jon Smyth", "Smith, John"), ("ناصر عمر الراوي", "Nasser Al-Rawi"), ("محمد ناصر الراوي", "محمود ناصر الراوي"), ("Edwin Penrose Jr.", "Edwin Penrose")] {
        for f in e.person(a, b).facts { assert!(f.arabic().chars().any(|c| ('ا'..='ي').contains(&c)), "{}", f.code); assert!(!f.arabic().contains('_')); }
    }
}
/// Nothing a cell can hold may stop the engine, and the answer is the same in both directions.
#[test]
fn strange_cells_do_no_harm() {
    let bits = ["", " ", "Al", "ال", "عبد", "Abd", "bin", "بن", ",", "،", "(", ")", "-", ".", "&", "😀", "محمد", "Mohammed", "A.", "م.", "٣", "12", "الله", "Allah", "din", "الدين", "Jr.", "é", "ß", "李", "\u{202b}", "شركة", "Co.", "branch", "فرع", "جدة", "abdul", "Abu", "'", "ur", "eldin", "ﻻ", "\t", "O'Neil", "x"];
    let mut e = Engine::new();
    let mut uneven = vec![];
    let mut s = 12345u64;
    let mut next = |n: usize| { s ^= s << 13; s ^= s >> 7; s ^= s << 17; (s % n as u64) as usize };
    for _ in 0..20_000 {
        let mut make = || (0..next(6)).map(|_| bits[next(bits.len())]).collect::<Vec<_>>().join(if next(4) == 0 { "" } else { " " });
        let (a, b) = (make(), make());
        for k in [Kind::Person, Kind::Company] {
            if e.pair(k, &a, &b).dec != e.pair(k, &b, &a).dec { uneven.push(format!("{k:?} {a:?} | {b:?}")); }
        }
    }
    assert!(uneven.is_empty(), "{} of 40000: {:#?}", uneven.len(), &uneven[..uneven.len().min(12)]);
    let long = "x".repeat(100_000);
    e.person(&long, &format!("{long}y"));
}
#[test]
fn letters_of_the_scholars() {
    people(&[("ʻAbd al-Raḥmān Saʻd al-Rāwī", "عبد الرحمن سعد الراوي", Same), ("Hišām Ḫālid al-Rāwī", "هشام خالد الراوي", Same), ("ʿUmar Nāṣir al-Rāwī", "Omar Nasser Al-Rawi", Same),
        // without such a letter š stays s: another language
        ("Marko Šimek", "Marko Simek", Same)]);
}
#[test]
fn letters_written_as_they_are_spoken() {
    people(&[("كيه. ناصر عمر راوي", "K. Nasser Omar Rawi", Same), ("ناصر آر. عمر الراوي", "Nasser R. Omar Al-Rawi", Same), ("ناصر سي. عمر الراوي", "Nasser D. Omar Al-Rawi", Different), ("سي بي ناصر", "C P Nasser", Ask),
        ("في. جي. ناصر", "V. J. Nasser", Ask), ("في. جي. ناصر", "V. K. Nasser", Different)]);
}
#[test]
fn ranks_are_titles_unless_both_have_them() {
    people(&[("Prince Nasser bin Omar of Rawa", "ناصر بن عمر", Same), ("Maulana Nasser Omar Rawi", "ناصر عمر راوي", Same), ("الأمير ناصر عمر الراوي", "Nasser Omar Al-Rawi", Same), ("Prince Edwin Penrose", "Prince Edwin Penrose", Same),
        ("Cheikh Nasser Omar Rawi", "الشيخ ناصر عمر راوي", Same), ("سيد ناصر عمر راوي", "Syed Nasser Omar Rawi", Same)]);
}
#[test]
fn abu_din_and_allah_with_any_word() {
    people(&[("Omar Abu Rida Al-Rawi", "عمر أبو رضا الراوي", Same), ("Abul Khair Omar Rawi", "أبو الخير عمر راوي", Same), ("Nasser Aboulkheir", "ناصر أبو الخير", Same), ("Nasser Abou El Kheir", "ناصر أبو الخير", Same), ("Nasser Abu Rida", "ناصر أبو سالم", Different),
        ("Mufizuddin Omar Rawi", "مفيض الدين عمر راوي", Same), ("Shafiq Uddin Omar Rawi", "شفيق الدين عمر راوي", Same), ("Shafiq Uddin Omar Rawi", "سيف الدين عمر راوي", Different),
        ("Shafiqullah Omar Rawi", "شفيق الله عمر راوي", Same), ("Abdellah Omar Rawi", "عبد الله عمر راوي", Same), ("عبدال رحمن عمر راوي", "Abdul Rahman Omar Rawi", Same), ("Abdou Salem Rawi", "عبده سالم راوي", Same)]);
}
#[test]
fn what_is_an_article_and_what_is_not() {
    people(&[("ناصر عمر التل", "Nasser Omar Tal", Same), ("ألفارو سالم", "Alvaro Salem", Same), ("ناصر عمر العلوي", "Nasser Omar Al-Alawi", Same), ("Othmane Nasser Rawi", "عثمان ناصر راوي", Same)]);
}
#[test]
fn other_readings_of_a_word() {
    people(&[("Lahcen Omar Rawi", "الحسن عمر راوي", Same), ("Nasser Lamghazli", "ناصر المغازلي", Same), ("Nasser Errachid", "ناصر الرشيد", Same), ("Nasser Benomar", "ناصر بن عمر", Same), ("Nasser Benomar", "ناصر عمر", Ask),
        ("Shafiqul Islam Rawi", "شفيق الإسلام راوي", Same), ("Nasser Alioui", "ناصر عليوي", Same), ("Omar Seifelnasr Rawi", "عمر سيف النصر راوي", Same), ("Nasser Bensalem", "ناصر بن عمر", Different)]);
}
#[test]
fn sounds_of_morocco_and_south_asia() {
    people(&[("Nasser Chandrani", "ناصر تشاندراني", Same), ("Nasser Khotwani", "ناصر كهوتواني", Same), ("Nasser Dhalwani", "ناصر دهالواني", Same), ("Nasser Rhazouli", "ناصر غزولي", Same), ("Nasser Siddhani", "ناصر سدهاني", Same),
        ("Nasser Jafri", "ناصر جعفر", Ask), ("Nasser Al-Naber", "ناصر عنبر", Ask)]);
}
#[test]
fn a_gap_in_the_list_is_a_question() {
    people(&[("سعد ناصر الراوي", "Saud Nasser Al-Rawi", Different), ("Salim Omar Al-Rawi", "سليمان عمر الراوي", Different)]);
}
#[test]
fn a_first_mohammed_or_syed_can_be_left_out() {
    people(&[("Mohammed Nasser Omar Rawi", "ناصر عمر راوي", Ask), ("Syed Nasser Rawi", "ناصر راوي", Ask), ("Khalid Nasser Omar Rawi", "ناصر عمر راوي", Different)]);
}

// Repairs after the first real names of companies. The companies here are invented.
#[test]
fn a_business_word_can_be_the_trade_name() {
    companies(&[("شركة الإنتاج للمقاولات", "Al Intaj Contracting Co.", Same), ("شركة التدريب", "Al Tadreeb Company", Same),
        // the same business word on both sides stays a business
        ("شركة النخلة للإنتاج", "Al Nakhla Contracting Co.", Different), ("شركة النخلة للإنتاج", "Al Nakhla Co.", Ask)]);
}
#[test]
fn a_short_word_is_no_slip_of_a_business_word() {
    // Dato is not "data", Rank is not "bank"; the very same word is never a slip
    companies(&[("Zumoda Ltd", "ZUMODA", Same), ("Deltaz Trading", "DELTAZ TRADING LLC", Same)]);
}
#[test]
fn english_business_words_in_arabic_letters() {
    companies(&[("زوموركس ميديا", "Zumorix Media", Same), ("بلمار سوليوشنز", "Balmar Solutions", Same), ("بلمار ميديا جروب", "Balmar Media Group", Same), ("مصرف النخلة الخضراء", "Green Palm Bank", Same),
        ("شركة بلمار للتأمين التعاوني", "Balmar Cooperative Insurance Co.", Same), ("شركة بلمار للتأمين", "Balmar Cooperative Insurance Co.", Ask), ("صندوق بلمار ريت", "Balmar REIT Fund", Same),
        ("Balmar Medical Corporation", "مؤسسة بلمار الطبية", Same), ("Balmar Medical Corporation", "شركة بلمار الطبية", Same), ("Balmar Medical Co.", "مؤسسة بلمار الطبية", Ask),
        ("الصندوق الأحمر للنقل", "Red Box Transport", Same), ("بلمار للبتروكيماويات", "Balmar Beverages", Different)]);
}
#[test]
fn countries_in_company_names() {
    companies(&[("شركة بلمار النيبالية", "Balmar Nepal Company", Ask), ("بلمار العراقية للنقل", "Balmar Iraq Transport", Same), ("Balmar Transport of Saudi Arabia", "بلمار السعودية للنقل", Same), ("بلمار الأردن", "Balmar Jordan", Same),
        ("بلمار الأردن", "Balmar", Ask), ("بلمار الأردن", "Balmar Lebanon", Different), ("بلمار سلطنة عمان للنقل", "Balmar Oman Transport", Same),
        // two companies can be called after the country and after its people
        ("نخلة مصر للتأمين", "النخلة المصرية للتأمين", Ask), ("نخلة مصر للتأمين", "نخلة مصر للتأمين ش.م.م", Same)]);
}
#[test]
fn a_town_at_the_end_or_in_front() {
    companies(&[("شركة حرير الدوحة", "Doha Silk Company", Same), ("شركة حرير الدوحة", "Muscat Silk Company", Ask), ("شركة حرير الدوحة", "Silk Company", Ask), ("شركة صيانة الدوحة", "Doha Maintenance Company", Same),
        ("مصرف النخلة الزرقاء", "Blue Palm Bank", Same),
        // a hyphen, brackets or the word say that it is a branch
        ("شركة النخلة الزرقاء للنقل - الدوحة", "Doha Blue Palm Transport", Ask), ("شركة النخلة الخضراء للنقل فرع الدوحة", "Green Palm Transport", Ask)]);
}
#[test]
fn a_name_of_general_words_only() {
    companies(&[("الشركة الدولية للحلويات والعصائر والقهوة", "International Sweets and Coffee Company", Ask), ("الشركة الدولية للحلويات والقهوة", "International Sweets and Coffee Company", Same), ("المجموعة 718", "Group 718", Same), ("المجموعة 718", "Group 719", Different),
        ("شركة الحلويات", "Sweets Company", Ask), ("شركة الحلويات والقهوة", "Sweets and Coffee Company", Ask), ("شركة الحلويات والقهوة الدولية", "Sweets and Coffee Company", Ask)]);
}
#[test]
fn english_letters_in_arabic_letters() {
    companies(&[("مجموعة كيو زد إف", "QZF Group", Same), ("كيو زد إف للنقل", "Q.Z.F. Transport", Same), ("كيو زد إف للنقل", "QZD Transport", Different), ("كي بي زد للنقل", "KPZ Transport", Same), ("كيو زد إف للنقل", "كيو زد إف للنقل", Same),
        ("دبليو للنقل", "W Transport", Same), ("مجموعة كيو زد إف", "QZ Group", Different), ("النخلة في الدوحة للنقل", "Al Nakhla Transport Doha", Same)]);
}
#[test]
fn spaces_in_other_places() {
    companies(&[("كارجو زوم", "CargoZoom", Same), ("كارجوزوم", "CargoZoom", Same), ("كارجوزوم", "CargoZip", Ask), ("فارس الزعبي للنقل", "Feras Alzuabi Transport", Different)]);
}
#[test]
fn one_word_is_a_trade_name() {
    companies(&[("مجوهرتي", "Mujawharati", Same), ("Logistica", "LOGISTICA LLC", Same)]);
}
#[test]
fn words_that_are_near_but_not_the_same() {
    // الأهلي is not "national"; علي is a man and not the word على
    companies(&[("بنك بلمار الأهلي", "Balmar National Bank", Ask), ("شركة هاني علي للنقل", "شركة هاني للنقل", Ask), ("Hani Ali Transport", "شركة هاني علي للنقل", Same)]);
}
#[test]
fn english_words_written_by_sound() {
    companies(&[("بلمار نايتلاين", "Balmar Nightline", Same), ("إيدجوود للنقل", "Edgewood Transport", Same), ("أليسون للنقل", "Alison Transport", Same), ("شركة زوموريا", "Zumoria", Same),
        ("شركة زوموريا", "Zumoria AI", Ask), ("ستون بريدج للنقل", "Stonebridge Transport", Same), ("مجموعة بومو", "BoMo Group", Same), ("بلمار نايتلاين", "Balmar Nutline", Ask), ("شركة سالم للنقل", "Saleem Transport", Ask)]);
}
#[test]
fn more_words_of_trade_names() {
    companies(&[("شركة قلعة الحصاد للترميم", "Harvest Castle Restoration Co.", Same), ("كراون ريفر ستوديو", "Crown River Studios", Same), ("شركة الحصاد للنقل", "Harvest Transport", Same), ("شركة الحصاد للنقل", "Generation Transport", Different),
        ("بلمار للمنظفات", "Balmar Cleaning", Different)]);
}

// ---------- what the table of real spellings taught. The people here are invented.
#[test]
fn the_table_is_asked_before_the_list() {
    people(&[("Shahid Nasser Al-Rawi", "شهيد ناصر الراوي", Same), ("Nasser Omar Qureshi", "ناصر عمر قريشي", Same),
        // two real names that share a spelling stay a question, whatever the letters say
        ("Hamid Nasser Al-Rawi", "حامد ناصر الراوي", Ask), ("Rashid Nasser Al-Rawi", "رشيد ناصر الراوي", Ask), ("Salim Nasser Al-Rawi", "سليم ناصر الراوي", Ask),
        // كمار and كومار are one name
        ("ناصر عمر كمار", "ناصر عمر كومار", Same), ("ناصر عمر كمار", "Nasser Omar Kumar", Same)]);
}
#[test]
fn two_letters_for_one_vowel_and_the_h_of_india() {
    people(&[("Nasser Omanko", "ناصر أومانكو", Same), ("Nasser Bharwani", "ناصر بارواني", Same), ("Nasser Guessmani", "ناصر جسماني", Same), ("Nasser Dhamoni", "ناصر داموني", Same)]);
}
#[test]
fn a_family_name_made_of_an_own_name() {
    people(&[("Nasser Redouani", "ناصر رضوان", Ask), ("Nasser Slimani", "ناصر سليمان", Ask), ("Nasser Slimane", "ناصر سليمان", Same), ("Nasser Said", "ناصر سهد", Ask)]);
}
#[test]
fn half_the_world_is_called_mohamed_ali() {
    // each name stands once in both lists; only the table knows that one of them is common
    let syllable = ["ba", "do", "ki", "lu", "me", "no", "ru", "sa", "ti", "zo"];
    let odd = |i: usize| format!("{}{}{}n {}{}{}s", syllable[i % 10], syllable[i / 10 % 10], syllable[i / 100 % 10], syllable[(i + 3) % 10], syllable[i / 10 % 10], syllable[(i / 100 + 7) % 10]);
    let head = vec!["Name".to_string()];
    let mut l = List { head: head.clone(), rows: (0..900).map(|i| vec![odd(i)]).collect(), roles: vec![Role::Name] };
    l.rows.extend([vec!["Mohamed Ali".to_string()], vec!["Zufar Tikriti".to_string()]]);
    let b = List { head, rows: vec![vec!["محمد علي".into()], vec!["ظفار التكريتي".into()]], roles: vec![Role::Name] };
    // the chance that it is a stranger
    let stranger = |mut e: Engine, j: usize| { let r = lists::run(&mut e, &l, &b, Some(Kind::Person), &Decided::default()).unwrap(); 1.0 - r.pairs.iter().find(|x| x.a == 900 + j && x.b == j).unwrap().score };
    assert!(stranger(Engine::new(), 0) > 100.0 * stranger(Engine::with_table(""), 0));
    assert!(stranger(Engine::new(), 0) > 10_000.0 * stranger(Engine::new(), 1));
}
#[test]
fn a_rare_name_is_enough_to_look_at_a_row() {
    let r = run(&list(&[&["Name"], &["Nasser Benzorki"], &["Dhumail Chaghwani"]]), &list(&[&["Name"], &["ناصر بن زركي"], &["ضميل تشغواني"]]));
    assert!(r.iter().any(|x| (x.0, x.1) == (0, 0)) && r.iter().any(|x| (x.0, x.1) == (1, 1)), "{r:?}");
}
#[test]
fn a_word_that_sounds_different_is_asked() {
    // near a spelling of our list, but not this word: Yessef is not يوسف; and nobody of 125 people called يوسف writes it like this
    people(&[("Nasser Yessef", "ناصر يوسف", Ask), ("Nasser Youssef", "ناصر يوسف", Same),
        // the finger stayed on the key
        ("Nasser Omar Al-Mansouri", "ناصر عمر المننصوري", Same),
        // with many consonants in the right order a few vowels do not matter
        ("Nasser Darganvadkar", "ناصر درجنفيدكر", Same), ("Nasser Kota", "ناصر كاتا", Ask)]);
}
#[test]
fn small_words_and_more_towns_in_company_names() {
    companies(&[("النخلة السعودية للنقل", "Saudi Arabian Palm Transport", Same), ("بنك بلمار السويس", "Balmar Suez Bank", Same), ("شركة بلمار للنقل", "Societe Balmar du Transport", Same)]);
}
#[test]
fn family_names_of_bangladesh() {
    people(&[("Nasser Omar Mia", "ناصر عمر ميان", Same), ("Nasser Omar Khondoker", "ناصر عمر خوندكار", Same), ("Nasser Omar Chowdhury", "ناصر عمر الصودري", Same), ("Nasser Omar Talukder", "ناصر عمر تعلقدار", Same),
        ("Nasser Omar Mazumder", "ناصر عمر مجموعدار", Same), ("Nasser Omar Mazumder", "ناصر عمر تعلقدار", Different)]);
}
#[test]
fn two_arabic_letters_that_changed_places() {
    // a slip in the family name is asked, but this one never makes another name
    people(&[("Marwan Nasser Al-Mutairi", "مروان ناصر المطيير", Same), ("Marwan Nasser Al-Mutairi", "مروان ناصر المطيرر", Ask)]);
}
