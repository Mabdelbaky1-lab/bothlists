//! Three measures of how far two words are apart. 0 = written the same way, 1 = about one real mistake.
//! They are only used when the list of known names does not decide.

/// Letters that lie next to each other on the English keyboard.
fn near_key(a: char, b: char) -> bool {
    const R: [&str; 3] = ["qwertyuiop", "asdfghjkl", "zxcvbnm"];
    near_in(&R, a, b)
}
/// The same for the Arabic keyboard.
fn near_key_ar(a: char, b: char) -> bool {
    const R: [&str; 3] = ["ضصثقفغعهخحجد", "شسيبلاتنمكط", "ئءؤرىةوزظ"];
    near_in(&R, a, b)
}
fn near_in(rows: &[&str; 3], a: char, b: char) -> bool {
    let find = |c: char| rows.iter().enumerate().find_map(|(r, s)| s.chars().position(|x| x == c).map(|p| (r as i32, p as i32)));
    match (find(a), find(b)) {
        (Some((r1, p1)), Some((r2, p2))) => (r1 - r2).abs() <= 1 && (p1 - p2).abs() <= 1,
        _ => false,
    }
}

const FAR: f32 = 1.2;
/// Nobody asks for more than 1.6, so the work ends as soon as every way costs more than this.
const ENOUGH: f32 = 1.7;

/// The letters without a list on the heap. More than 30 are never compared.
fn letters(s: &str) -> ([char; 31], usize) {
    let (mut c, mut n) = ([' '; 31], 0);
    for x in s.chars().take(31) { c[n] = x; n += 1; }
    (c, n)
}

fn latin_sub(a: char, b: char) -> f32 {
    if a == b { return 0.0; }
    let (x, y) = if a < b { (a, b) } else { (b, a) };
    match (x, y) {
        ('A', 'a') | ('I', 'i') => 0.05,
        ('A', 'e') => 0.35,
        ('I', 'e') => 0.15,
        ('e', 'i') => 0.1,
        ('i', 'y') => 0.05,
        ('a', 'e') => 0.3,
        ('a', 'i') => 0.35,
        ('a', 'u') | ('e', 'u') => 0.4,
        ('i', 'u') => 0.6,
        ('u', 'w') => 0.1,
        ('k', 'q') => 0.15,
        ('g', 'q') => 0.25,
        ('g', 'j') => 0.25,
        ('g', 'k') => 0.6,
        ('D', 'd') | ('D', 'z') | ('D', 'T') => 0.2,
        ('T', 't') => 0.3,
        ('G', 'g') => 0.15,
        ('k', 'x') => 0.3,
        ('h', 'x') => 0.4,
        ('C', 'S') => 0.15,
        ('S', 's') => 0.45,
        ('C', 'k') => 0.45,
        ('C', 'j') => 0.4,
        ('s', 'z') => 0.4,
        ('v', 'w') | ('f', 'v') => 0.3,
        ('b', 'p') => 0.45,
        _ if near_key(a, b) => 0.95,
        _ => FAR,
    }
}

fn vowel(c: char) -> bool { matches!(c, 'a' | 'A' | 'e' | 'i' | 'u' | 'I' | 'y') }

fn latin_gap(s: &[char], i: usize) -> f32 {
    let c = s[i];
    let last = i + 1 == s.len();
    match c {
        'a' if last && i > 0 => 0.6, // Martin, Martina
        'e' if i > 0 => 0.25,
        'a' | 'A' | 'i' | 'u' | 'I' | 'y' if i > 0 => 0.4,
        'h' if last || (i > 0 && !vowel(s[i - 1])) => 0.25,
        _ => 0.95,
    }
}

/// Edit distance with weights and with swapped neighbours, for any alphabet.
fn edit(a: &[char], b: &[char], sub: impl Fn(char, char) -> f32, gap: impl Fn(&[char], usize) -> f32) -> f32 {
    let (n, m) = (a.len(), b.len());
    if n > 30 || m > 30 { return 9.0; }
    let mut d = [[0f32; 32]; 32];
    for i in 1..=n { d[i][0] = d[i - 1][0] + gap(a, i - 1); }
    for j in 1..=m { d[0][j] = d[0][j - 1] + gap(b, j - 1); }
    for i in 1..=n {
        // two rows, because swapped neighbours jump over one
        if i > 1 && d[i - 1][..=m].iter().chain(&d[i - 2][..=m]).all(|x| *x > ENOUGH) { return 9.0; }
        for j in 1..=m {
            let mut x = d[i - 1][j - 1] + sub(a[i - 1], b[j - 1]);
            x = x.min(d[i - 1][j] + gap(a, i - 1)).min(d[i][j - 1] + gap(b, j - 1));
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] && a[i - 1] != a[i - 2] {
                x = x.min(d[i - 2][j - 2] + 0.9);
            }
            d[i][j] = x;
        }
    }
    d[n][m]
}

/// Two Latin words, given as sounds.
pub fn latin(a: &str, b: &str) -> f32 {
    let ((a, n), (b, m)) = (letters(a), letters(b));
    edit(&a[..n], &b[..m], latin_sub, latin_gap)
}

/// Two Latin words as typed, letter by letter: finds slips such as Harthi, Haryhi that change the sound a lot.
pub fn typed(a: &str, b: &str) -> f32 {
    let ((a, n), (b, m)) = (letters(a), letters(b));
    edit(&a[..n], &b[..m], |x, y| if x == y { 0.0 } else if near_key(x, y) { 0.95 } else { FAR }, |s, i| if i > 0 && s[i - 1] == s[i] { 0.3 } else { 0.95 })
}

fn arabic_sub(a: char, b: char) -> f32 {
    if a == b { return 0.0; }
    let g = ["بتثني", "جحخ", "دذ", "رز", "سش", "صض", "طظ", "عغ", "فق"];
    if g.iter().any(|s| s.contains(a) && s.contains(b)) || near_key_ar(a, b) { return 0.95; }
    FAR
}
fn arabic_gap(s: &[char], i: usize) -> f32 {
    match s[i] {
        'ء' => 0.2,
        c if i > 0 && s[i - 1] == c => 0.35,
        _ => 0.95,
    }
}
/// Two Arabic words in the common form.
pub fn arabic(a: &str, b: &str) -> f32 {
    let ((a, n), (b, m)) = (letters(a), letters(b));
    edit(&a[..n], &b[..m], arabic_sub, arabic_gap)
}

/// How well one Arabic letter fits one Latin sound.
fn cross_sub(a: char, l: char, start: bool) -> f32 {
    let t: &[(char, f32)] = match a {
        // a long a in the middle is hardly ever written e or i: that is the difference between Firas and Fares
        'ا' if start => &[('a', 0.0), ('e', 0.05), ('i', 0.05), ('I', 0.15), ('u', 0.05)],
        'ا' => &[('a', 0.0), ('e', 0.4), ('i', 0.6), ('u', 0.6)],
        'ب' => &[('b', 0.0), ('p', 0.05), ('v', 0.4)],
        'ت' => &[('t', 0.0), ('T', 0.3)],
        'ث' => &[('T', 0.0), ('t', 0.25), ('s', 0.25)],
        'ج' => &[('j', 0.0), ('g', 0.1), ('G', 0.15), ('z', 0.25), ('C', 0.3), ('S', 0.5)],
        'ح' => &[('h', 0.0), ('x', 0.45)],
        'خ' => &[('x', 0.0), ('k', 0.3), ('h', 0.45)],
        'د' => &[('d', 0.0), ('D', 0.4)],
        'ذ' => &[('D', 0.0), ('d', 0.25), ('z', 0.2), ('T', 0.1), ('j', 0.25)],
        'ر' => &[('r', 0.0)],
        'ز' => &[('z', 0.0), ('j', 0.25), ('s', 0.4)],
        'س' => &[('s', 0.0), ('z', 0.35)],
        'ش' => &[('S', 0.0), ('C', 0.05), ('s', 0.4)],
        'ص' => &[('s', 0.0)],
        'ض' => &[('D', 0.0), ('d', 0.0), ('z', 0.2), ('j', 0.25)],
        'ط' => &[('t', 0.0)],
        'ظ' => &[('D', 0.0), ('z', 0.05), ('T', 0.1), ('d', 0.25), ('j', 0.25)],
        'ع' => &[('a', 0.0), ('e', 0.05), ('i', 0.1), ('u', 0.05)],
        'غ' => &[('G', 0.0), ('g', 0.0), ('q', 0.4), ('j', 0.4)],
        'ف' => &[('f', 0.0), ('v', 0.05), ('p', 0.3)],
        'ق' => &[('q', 0.0), ('k', 0.05), ('g', 0.1), ('G', 0.25)],
        'ك' => &[('k', 0.0), ('g', 0.2), ('x', 0.2), ('C', 0.45), ('q', 0.2)],
        'ل' => &[('l', 0.0)],
        'م' => &[('m', 0.0)],
        'ن' => &[('n', 0.0)],
        'ه' => &[('h', 0.0), ('a', 0.1), ('e', 0.1), ('T', 0.8), ('t', 0.3)],
        'و' => &[('u', 0.0), ('w', 0.0), ('v', 0.15)],
        'ي' => &[('i', 0.0), ('I', 0.0), ('y', 0.0), ('e', 0.15), ('a', 0.35)],
        'ء' => &[('a', 0.05), ('e', 0.1), ('i', 0.1), ('u', 0.15)],
        _ => &[],
    };
    let l = if l == 'A' { 'a' } else { l };
    t.iter().find(|x| x.0 == l).map_or(FAR, |x| x.1)
}

/// Two Arabic letters for one Latin sound: تش for the ch of Chandra, كه for kh and ده for dh in India, and th in Fathi, which is t and h.
fn two_for_one(a: char, b: char, l: char) -> bool {
    matches!((a, b, l), ('ت', 'ش', 'C' | 'S') | ('ك', 'ه', 'x' | 'G') | ('ت' | 'ط', 'ه' | 'ح', 'T') | ('د', 'ه' | 'ح', 'D') | ('ض', 'ح', 'D') | ('ج' | 'غ', 'ه', 'G') | ('ب' | 'ف', 'ه', 'f')
        | ('س' | 'ص', 'ح' | 'ه', 'S') | ('د', 'ج', 'j') | ('ت', 'س', 'z') | ('ي', 'و', 'u'))
}

/// An Arabic word against a Latin word (as sounds). Short vowels are not written in Arabic, so they cost almost nothing.
pub fn cross(ar: &str, lat: &str) -> f32 {
    let ((a, n), (b, m)) = (letters(ar), letters(lat));
    if n > 30 || m > 30 || n == 0 || m == 0 { return 9.0; }
    let ga = |i: usize| match a[i] {
        // عنبر is not Naber
        'ع' if i == 0 && !vowel(b[0]) => 0.4,
        'ا' if i + 1 == n => 0.4,
        'ع' | 'ء' => 0.0,
        'ه' if i + 1 == n => 0.4,
        'ا' => if i == 0 { 0.4 } else { 0.35 },
        'و' | 'ي' => if i > 0 && a[i - 1] == a[i] { 0.1 } else { 0.5 },
        // the finger stayed on the key: المننصوري
        c if i > 0 && a[i - 1] == c => 0.35,
        _ => 0.95,
    };
    let gb = |j: usize| match b[j] {
        // Samira is not سمر
        'a' | 'A' if j + 1 == m && j > 0 => 0.45,
        // Jafri is not جعفر
        'i' | 'I' if j + 1 == m && j > 0 => 0.45,
        'I' | 'A' => 0.35,
        // ربيع is not Araby
        'a' | 'e' | 'i' | 'u' | 'y' => if j == 0 { 0.4 } else if vowel(b[j - 1]) { 0.2 } else { 0.05 },
        'h' if j + 1 == m => 0.15,
        'h' if j > 0 && matches!(b[j - 1], 'D' | 'T' | 'G' | 'S' | 'x') => 0.35,
        // Bharat, Jhulka: in India the h only hangs on the letter before
        'h' if j > 0 && matches!(b[j - 1], 'b' | 'j' | 'g' | 'k' | 'C' | 'p') => 0.15,
        't' | 's' | 'r' | 'd' | 'S' if j + 1 == m => 0.3, // silent at the end in French names
        _ => 0.95,
    };
    // each letter is priced once and not in every cell
    let (mut pa, mut pb) = ([0f32; 32], [0f32; 32]);
    let mut d = [[0f32; 32]; 32];
    for i in 1..=n { pa[i] = ga(i - 1); d[i][0] = d[i - 1][0] + pa[i]; }
    for j in 1..=m { pb[j] = gb(j - 1); d[0][j] = d[0][j - 1] + pb[j]; }
    for i in 1..=n {
        if d[i - 1][..=m].iter().all(|x| *x > ENOUGH) { return 9.0; }
        for j in 1..=m {
            let mut sub = cross_sub(a[i - 1], b[j - 1], i == 1);
            // only a last ه is a vowel: سهد is not Said
            if a[i - 1] == 'ه' && i < n && vowel(b[j - 1]) { sub = 0.5; }
            // Dhami, Thapa
            if matches!((a[i - 1], b[j - 1]), ('د', 'D') | ('ت', 'T')) { sub = 0.15; }
            d[i][j] = (d[i - 1][j - 1] + sub)
                .min(d[i - 1][j] + pa[i])
                .min(d[i][j - 1] + pb[j]);
            // اوباما, ايلاريا: two letters for a vowel in front, and رايس for Rice
            if i >= 2 && a[i - 2] == 'ا' && (a[i - 1] == 'و' && b[j - 1] == 'u' && i == 2 || a[i - 1] == 'ي' && matches!(b[j - 1], 'i' | 'I' | 'e' | 'y')) { d[i][j] = d[i][j].min(d[i - 2][j - 1] + if i == 2 { 0.05 } else { 0.15 }); }
            if i >= 2 && two_for_one(a[i - 2], a[i - 1], b[j - 1]) { d[i][j] = d[i][j].min(d[i - 2][j - 1] + 0.05); }
            // rh is غ in Morocco, and in front it is a plain r in India
            if j >= 2 && b[j - 1] == 'h' && b[j - 2] == 'r' && (a[i - 1] == 'غ' || a[i - 1] == 'ر' && j == 2) { d[i][j] = d[i][j].min(d[i - 1][j - 2] + 0.05); }
        }
    }
    d[n][m]
}

/// A very coarse form for both alphabets. It only decides which rows are looked at, never the answer.
pub fn skeleton(w: &str) -> String {
    let mut o = String::new();
    for c in w.chars() {
        let k = match c {
            'b' | 'p' | 'ب' => 'b',
            't' | 'T' | 'ت' | 'ط' | 'ث' => 't',
            'd' | 'D' | 'z' | 'د' | 'ذ' | 'ض' | 'ظ' | 'ز' => 'd',
            'j' | 'g' | 'G' | 'q' | 'k' | 'x' | 'C' | 'ج' | 'غ' | 'ق' | 'ك' | 'خ' => 'k',
            's' | 'S' | 'س' | 'ش' | 'ص' => 's',
            'r' | 'ر' => 'r',
            'l' | 'ل' => 'l',
            'm' | 'م' => 'm',
            'n' | 'ن' => 'n',
            'f' | 'v' | 'ف' => 'f',
            '0'..='9' => c,
            _ => continue,
        };
        if !o.ends_with(k) { o.push(k); }
    }
    o
}
