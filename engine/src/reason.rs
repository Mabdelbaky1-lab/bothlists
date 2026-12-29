//! Small facts, and each one as a short sentence in English and Arabic.

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Dec { Different, Ask, Same }
impl Dec { pub fn text(self) -> &'static str { match self { Dec::Same => "same", Dec::Ask => "ask", Dec::Different => "different" } } }

#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub code: &'static str,
    /// The word in list A and in list B, as typed. Either can be empty.
    pub a: String,
    pub b: String,
    /// The list that misses something: 'a', 'b' or ' '.
    pub list: char,
    /// own, father, grandfather, middle, family
    pub place: &'static str,
}

/// A name keeps its own direction inside a sentence: ناصر in an English line must not turn the words around it.
/// U+2068 and U+2069 do this in a page and in an Excel cell. Numbers that we counted ourselves need none.
fn own_way(s: &str) -> String { if s.chars().all(|c| c.is_ascii_digit()) { s.to_string() } else { format!("\u{2068}{s}\u{2069}") } }

impl Fact {
    pub fn new(code: &'static str) -> Fact { Fact { code, a: String::new(), b: String::new(), list: ' ', place: "" } }
    pub fn words(mut self, a: &str, b: &str) -> Fact { self.a = a.into(); self.b = b.into(); self }
    pub fn at(mut self, p: &'static str) -> Fact { self.place = p; self }
    pub fn list(mut self, l: char) -> Fact { self.list = l; self }

    pub fn english(&self) -> String {
        let (a, b) = (&own_way(&self.a), &own_way(&self.b));
        let one = if a.is_empty() { b } else { a };
        let l = self.list.to_ascii_uppercase();
        let sign = if self.place == "digit" { "digit" } else { "character" };
        let p = match self.place { "own" => "first name", "father" => "father's name", "grandfather" => "grandfather's name", "middle" => "middle name", "family" => "family name", _ => "name" };
        match self.code {
            "all_agree" => "all names agree".into(),
            "names_agree" => if a == "1" { "only one name agrees".into() } else { format!("{a} names agree") },
            "spelling" => format!("{a} and {b} are the same name in another spelling"),
            "typo" => format!("{a} and {b} differ by one typing mistake"),
            "joined" => format!("{one} is written in two words in one list and in one word in the other"),
            "order" => "the family name stands first in one list".into(),
            "order_unsure" => "the same names stand in another order, so it could be father and son".into(),
            "nickname" => format!("{a} and {b} are the long and the short form of one name"),
            "initial" => format!("the letter {} fits {}", if self.a.chars().count() <= self.b.chars().count() { a } else { b }, if self.a.chars().count() <= self.b.chars().count() { b } else { a }),
            "cut" => format!("{one} is cut off at the end"),
            "cut_end" => format!("the name is cut off at the end in list {l}"),
            "translated" => format!("{a} means {b}"),
            "no_translation" => format!("we do not know whether {a} means {b}"),
            "missing" => format!("the {p} ({one}) is missing in list {l}"),
            "gap" => format!("{one} stands in another place, so a name may be left out"),
            "maybe" => format!("{a} and {b} can be one name or two"),
            "last_names" => format!("one ends with {a} and the other with {b}"),
            "letters" => format!("{a} can be the first letters of {b}"),
            "lookalike" => format!("{a} and {b} look alike but are different names"),
            "different" => match self.place { "" => format!("{a} and {b} are different"), _ => format!("the {p} is different: {a} and {b}") },
            "father_son" => "these look like father and son".into(),
            "suffix" => if a.is_empty() || b.is_empty() { format!("{one} stands in one list only") } else { format!("{a} and {b} are two people of one family") },
            "short" => "too few names to be sure".into(),
            "form" => format!("one is an establishment and the other a company ({a}, {b})"),
            "legal_ignored" => "only the legal form is written differently".into(),
            "activity" => format!("the business is different: {a} and {b}"),
            "activity_missing" => format!("the business ({one}) is missing in list {l}"),
            "branch" => format!("two branches: {a} and {b}"),
            "branch_missing" => format!("the branch ({one}) is missing in list {l}"),
            "number" => format!("the numbers are different: {a} and {b}"),
            "number_missing" => format!("the number {one} is missing in list {l}"),
            "partners" => format!("\"{one}\" stands in one list only"),
            "word_missing" => format!("the word {one} is missing in list {l}"),
            "phone_same" => "the phone number is the same".into(),
            "phone_other" => "the phone numbers are different".into(),
            "id_same" => "the number is the same".into(),
            "id_other" => "the numbers are different".into(),
            "date_same" => "the date is the same".into(),
            "date_other" => "the dates are different".into(),
            "date_maybe" => "the date can be read in two ways, so it may be the same".into(),
            "spaces" => "only the spaces are different".into(),
            "town_same" => "the town is the same".into(),
            "town_other" => format!("the towns are different: {a} and {b}"),
            "twice" => format!("this name stands more than once in list {l}"),
            "others_fit" => match (a.as_str(), self.list) {
                ("1", 'a') => "one other row in list A fits this one as well".into(),
                (_, 'a') => format!("{a} other rows in list A fit this one as well"),
                ("1", _) => "one other row fits as well".into(),
                _ => format!("{a} other rows fit as well"),
            },
            "written_same" => "both lists write it in the same way".into(),
            "by_column" => if self.a == self.b || b.is_empty() || a.is_empty() { format!("found by the column {one}") } else { format!("found by the columns {a} and {b}") },
            "columns_differ" => "one name column says the same and the other one does not".into(),
            "code_same" => "the code is the same".into(),
            "codes_differ" => "the codes are different".into(),
            "iban_same" => "the IBAN is the same".into(),
            "email_same" => "the e-mail address is the same".into(),
            "amount_same" => "the amount is the same".into(),
            "amount_other" => "the amounts are different".into(),
            "code_twice" => format!("the same one stands more than once in list {l}"),
            "code_marks" => format!("{a} and {b} have the same letters and digits, but they are divided in another way"),
            "code_zeros" => format!("{a} and {b} differ only by zeros in front"),
            "code_bare" => format!("{a} and {b} have the same number, but the letters in front are missing in one of them"),
            "code_letters" => format!("{a} and {b} differ only by a letter in place of a digit, such as O and 0"),
            "code_swapped" => format!("two neighbouring {}s are swapped: {a} and {b}", sign),
            "code_gap" => format!("one {sign} is missing or one too many: {a} and {b}"),
            "code_other" => format!("one {sign} is different: {a} and {b}"),
            "common" => "these names are common in your lists".into(),
            "decided" => "you decided this before".into(),
            "empty" => "one name is empty".into(),
            c => c.replace('_', " "),
        }
    }

    pub fn arabic(&self) -> String {
        let (a, b) = (&own_way(&self.a), &own_way(&self.b));
        let one = if a.is_empty() { b } else { a };
        let digit = self.place == "digit";
        let l = if self.list == 'a' { "القائمة الأولى" } else { "القائمة الثانية" };
        let p = match self.place { "own" => "الاسم الأول", "father" => "اسم الأب", "grandfather" => "اسم الجد", "middle" => "الاسم الأوسط", "family" => "اسم العائلة", _ => "الاسم" };
        match self.code {
            "all_agree" => "الأسماء كلها متطابقة".into(),
            "names_agree" => match a.as_str() { "1" => "يتطابق اسم واحد فقط".into(), "2" => "يتطابق اسمان".into(), _ => format!("تتطابق {a} أسماء") },
            "spelling" => format!("«{a}» و«{b}» اسم واحد بكتابتين"),
            "typo" => format!("الفرق بين «{a}» و«{b}» خطأ مطبعي بسيط"),
            "joined" => format!("«{one}» مكتوب في كلمتين في قائمة وفي كلمة واحدة في الأخرى"),
            "order" => "اسم العائلة مكتوب أولًا في إحدى القائمتين".into(),
            "order_unsure" => "الأسماء نفسها بترتيب مختلف، فقد يكونان أبًا وابنه".into(),
            "nickname" => format!("«{a}» و«{b}» صيغتان لاسم واحد، كاملة ومختصرة"),
            "initial" => format!("الحرف «{}» يوافق «{}»", if self.a.chars().count() <= self.b.chars().count() { a } else { b }, if self.a.chars().count() <= self.b.chars().count() { b } else { a }),
            "cut" => format!("«{one}» مبتور في آخره"),
            "cut_end" => format!("نهاية الاسم مبتورة في {l}"),
            "translated" => format!("«{a}» ترجمة «{b}»"),
            "no_translation" => format!("لا نعرف هل «{a}» ترجمة «{b}»"),
            "missing" => format!("{p} («{one}») غير موجود في {l}"),
            "gap" => format!("«{one}» في موضع آخر، فربما سقط اسم من إحدى القائمتين"),
            "last_names" => format!("أحد الاسمين ينتهي بـ«{a}» والآخر بـ«{b}»"),
            "letters" => format!("قد تكون «{a}» الأحرف الأولى من «{b}»"),
            "maybe" => format!("«{a}» و«{b}» قد يكونان اسمًا واحدًا وقد يكونان اسمين"),
            "lookalike" => format!("«{a}» و«{b}» متشابهان في الكتابة لكنهما اسمان مختلفان"),
            "different" => match self.place { "" => format!("«{a}» و«{b}» مختلفان"), _ => format!("{p} مختلف: «{a}» و«{b}»") },
            "father_son" => "يبدو أنهما أب وابنه".into(),
            "suffix" => if a.is_empty() || b.is_empty() { format!("«{one}» موجود في قائمة واحدة فقط") } else { format!("«{a}» و«{b}» شخصان من عائلة واحدة") },
            "short" => "الأسماء المشتركة أقل من أن تكفي للتأكد".into(),
            "form" => format!("إحداهما مؤسسة والأخرى شركة («{a}» و«{b}»)"),
            "legal_ignored" => "الاختلاف في كتابة الشكل القانوني فقط".into(),
            "activity" => format!("النشاط مختلف: «{a}» و«{b}»"),
            "activity_missing" => format!("النشاط («{one}») غير مذكور في {l}"),
            "branch" => format!("فرعان مختلفان: «{a}» و«{b}»"),
            "branch_missing" => format!("الفرع («{one}») غير مذكور في {l}"),
            "number" => format!("الرقمان مختلفان: {a} و{b}"),
            "number_missing" => format!("الرقم {one} غير موجود في {l}"),
            "partners" => format!("«{one}» موجودة في قائمة واحدة فقط"),
            "word_missing" => format!("كلمة «{one}» غير موجودة في {l}"),
            "phone_same" => "رقم الهاتف واحد".into(),
            "phone_other" => "رقما الهاتف مختلفان".into(),
            "id_same" => "الرقم التعريفي واحد".into(),
            "id_other" => "الرقمان التعريفيان مختلفان".into(),
            "date_same" => "التاريخ واحد".into(),
            "date_other" => "التاريخان مختلفان".into(),
            "date_maybe" => "يمكن قراءة التاريخ بطريقتين، فقد يكون واحدًا".into(),
            "spaces" => "الاختلاف في المسافات فقط".into(),
            "town_same" => "المدينة واحدة".into(),
            "town_other" => format!("المدينتان مختلفتان: «{a}» و«{b}»"),
            "twice" => format!("هذا الاسم مكرر في {l}"),
            "others_fit" if self.list == 'a' => match a.as_str() { "1" => "يوجد صف آخر في القائمة الأولى يناسب هذا الصف أيضًا".into(), "2" => "يوجد صفان آخران في القائمة الأولى يناسبان هذا الصف أيضًا".into(), _ => format!("توجد في القائمة الأولى صفوف أخرى تناسب هذا الصف أيضًا، عددها {a}") },
            "others_fit" => match a.as_str() { "1" => "يوجد صف آخر مناسب أيضًا".into(), "2" => "يوجد صفان آخران مناسبان أيضًا".into(), _ => format!("توجد صفوف أخرى مناسبة أيضًا، عددها {a}") },
            "written_same" => "الكتابة واحدة في القائمتين".into(),
            "by_column" => if self.a == self.b || b.is_empty() || a.is_empty() { format!("المقارنة حسب العمود «{one}»") } else { format!("المقارنة حسب العمودين «{a}» و«{b}»") },
            "columns_differ" => "أحد عمودي الاسم متطابق والآخر مختلف".into(),
            "code_same" => "الرمز واحد".into(),
            "codes_differ" => "الرمزان مختلفان".into(),
            "iban_same" => "رقم الآيبان واحد".into(),
            "email_same" => "البريد الإلكتروني واحد".into(),
            "amount_same" => "المبلغ واحد".into(),
            "amount_other" => "المبلغان مختلفان".into(),
            "code_twice" => format!("القيمة نفسها مكررة في {l}"),
            "code_marks" => format!("الحروف والأرقام واحدة في «{a}» و«{b}» لكن تقسيمها مختلف"),
            "code_zeros" => format!("الفرق بين «{a}» و«{b}» أصفار في البداية فقط"),
            "code_bare" => format!("الرقم واحد في «{a}» و«{b}»، لكن الحروف التي قبله ناقصة في إحدى القائمتين"),
            "code_letters" => format!("الفرق بين «{a}» و«{b}» حرف مكتوب مكان رقم يشبهه، مثل O و0"),
            "code_swapped" => format!("تبدّل موضعا {} متجاورين: «{a}» و«{b}»", if digit { "رقمين" } else { "حرفين" }),
            "code_gap" => format!("{} ناقص أو زائد: «{a}» و«{b}»", if digit { "رقم واحد" } else { "حرف واحد" }),
            "code_other" => format!("{} مختلف: «{a}» و«{b}»", if digit { "رقم واحد" } else { "حرف واحد" }),
            "common" => "هذه الأسماء شائعة في قائمتيك".into(),
            "decided" => "سبق أن قررت ذلك".into(),
            "empty" => "أحد الاسمين فارغ".into(),
            c => c.replace('_', " "),
        }
    }
}

/// One plain sentence. The facts that decided come first; spellings only when there is room.
pub fn sentence(dec: Dec, facts: &[Fact]) -> (String, String) {
    let weight = |f: &Fact| match f.code {
        "decided" => 0,
        "phone_same" | "id_same" | "code_same" | "iban_same" | "email_same" | "date_same" | "id_other" | "codes_differ" | "date_other" | "by_column" => 1,
        "code_marks" | "code_zeros" | "code_bare" | "spaces" | "code_letters" | "code_swapped" | "code_gap" | "code_other" | "written_same" | "columns_differ" => 2,
        "names_agree" | "all_agree" => if dec == Dec::Same { 2 } else { 8 },
        "different" | "lookalike" | "activity" | "branch" | "number" | "father_son" | "form" | "suffix" => 2,
        "amount_same" | "amount_other" | "date_maybe" | "code_twice" | "last_names" | "letters" | "twice" | "others_fit" | "no_translation" | "maybe" | "gap" | "order_unsure" | "short" | "missing" | "branch_missing" | "activity_missing" | "number_missing" | "partners" | "word_missing" => 3,
        "common" | "initial" | "cut" | "cut_end" | "typo" => 4,
        "nickname" | "order" | "translated" => 5,
        "phone_other" => if dec == Dec::Ask { 3 } else { 6 },
        _ => 6,
    };
    let mut v: Vec<&Fact> = facts.iter().collect();
    v.sort_by_key(|f| weight(f));
    v.truncate(3);
    if v.is_empty() { return (String::new(), String::new()); }
    let e: Vec<String> = v.iter().map(|f| f.english()).collect();
    let a: Vec<String> = v.iter().map(|f| f.arabic()).collect();
    let mut en = e.join("; ");
    if let Some(c) = en.chars().next() { en = c.to_uppercase().collect::<String>() + &en[c.len_utf8()..]; }
    (en + ".", a.join("، و") + ".")
}
