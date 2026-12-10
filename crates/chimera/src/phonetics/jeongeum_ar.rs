//! 正音: Arabic script (사용자 지정 2026-12-10, DESIGN_arabic.md).
//!
//! Arabic writes its consonants and long vowels and leaves the short vowels out, so a word is read in
//! three steps, each falling back to the next:
//!
//! 1. A word table (`public/data/arabic.txt.gz`, tools/build-arabic.py): the unvowelled word → its
//!    ALA-LC romanization, the one library catalogues gave it most often (حبيبي ḥabībī). The table
//!    gives one answer a word and cannot see the sentence.
//! 2. Vowel marks on the word, when the lyric has them, come before the table: the table's answer is
//!    kept only where it agrees with them (كَتَبَ is kataba, not the table's kutub).
//! 3. A word the table lacks is read from its letters ([`spell`]): the consonants and the written long
//!    vowels as they stand, the short vowels filled in by rule.
//!
//! The romanization becomes two readings:
//!
//! - sound 2, standard Arabic, what the romanization writes ([`standard`]);
//! - sound 1, Cairo Arabic, made from it by rule ([`cairo`]): j → g, q → ʔ, th → s, dh → z, ẓ → zˤ,
//!   a → æ beside a plain consonant, short i u lowered, ay aw → ē ō, a final long vowel shortened,
//!   the article il-.
//!
//! The four states of the 正音 switch's top (⊙) and bottom (ㆆ ع) slices:
//!
//! | ⊙ | ع | shown | sound |
//! |---|---|---|---|
//! | off | off | nothing: the word is not read, as upstream leaves it | none |
//! | off | on | the romanization (ḥabībī) | 2 |
//! | on | off | 正音 | 1 |
//! | on | on | 正音 | 2 |
//!
//! 正音 is written from the sounds by the owner's Arabic table (arab.hwp) and the decisions of
//! 2026-12-10 ([`jeongeum_cells`]): one cell a syllable; a long vowel and a diphthong's second half are
//! an ㅇ block in the same cell; the pharyngeals and the emphatics are codes, initial + a vowel with ㆍ
//! + final ㅎ (ḥ: ㆆ), all in the first block.

use super::syllables::FrontEnd;
use super::{Segment, Syllable};
use std::collections::HashMap;

/// The word table: an unvowelled Arabic word ([`key`]) → its romanization.
#[derive(Default)]
pub struct ArabicLexicon {
    words: HashMap<String, String>,
}

impl ArabicLexicon {
    /// Lines "حبيبي<TAB>ḥabībī" (tools/build-arabic.py).
    pub fn load(&mut self, text: &str) {
        for line in text.lines() {
            if let Some((k, r)) = line.split_once('\t') {
                self.words.insert(k.to_string(), r.to_string());
            }
        }
    }
    pub fn is_loaded(&self) -> bool {
        !self.words.is_empty()
    }

    /// The word in the table, as written or by a spelling variant or with a particle taken off.
    fn table(&self, word: &str) -> Option<String> {
        let t = &self.words;
        let k = key(word);
        if let Some(r) = t.get(&k) {
            return Some(r.clone());
        }
        // spelling variants: a hamza's seat, a final ى/ي, a final ه/ة
        let chars: Vec<char> = k.chars().collect();
        let swap_last = |from: char, to: char| -> Option<String> {
            (chars.last() == Some(&from)).then(|| chars[..chars.len() - 1].iter().chain([&to]).collect())
        };
        let bare: String = chars.iter().map(|&c| if matches!(c, 'أ' | 'إ' | 'آ') { 'ا' } else { c }).collect();
        let mut variants: Vec<String> = vec![bare];
        variants.extend([swap_last('ى', 'ي'), swap_last('ي', 'ى'), swap_last('ه', 'ة'), swap_last('ة', 'ه')].into_iter().flatten());
        if chars.first() == Some(&'ا') {
            let rest: String = chars[1..].iter().collect();
            variants.push(format!("أ{rest}"));
            variants.push(format!("إ{rest}"));
        }
        if k.starts_with("ال") && chars.get(2) == Some(&'ا') {
            let rest: String = chars[3..].iter().collect();
            variants.push(format!("الأ{rest}"));
            variants.push(format!("الإ{rest}"));
        }
        if let Some(r) = variants.iter().filter(|v| **v != k).find_map(|v| t.get(v)) {
            return Some(r.clone());
        }
        // particles: لل + a word with the article, و ف ب ك ل + a word, the article put on or taken off
        if let Some(rest) = k.strip_prefix("لل") {
            if let Some(r) = t.get(&format!("ال{rest}")).and_then(|r| r.strip_prefix("al-")) {
                return Some(format!("lil-{r}"));
            }
        }
        if chars.len() > 2 {
            let particle = match chars[0] {
                'و' => Some("wa-"),
                'ف' => Some("fa-"),
                'ب' => Some("bi-"),
                'ك' => Some("ka-"),
                'ل' => Some("li-"),
                _ => None,
            };
            let rest: String = chars[1..].iter().collect();
            if let (Some(p), Some(r)) = (particle, t.get(&rest)) {
                return Some(format!("{p}{r}"));
            }
        }
        if let Some(r) = k.strip_prefix("ال").and_then(|rest| t.get(rest)) {
            if !r.starts_with("al-") {
                return Some(format!("al-{r}"));
            }
        }
        t.get(&format!("ال{k}")).and_then(|r| r.strip_prefix("al-")).map(String::from)
    }

    /// The word's romanization: the table's, checked against the word's vowel marks, or read from its
    /// letters.
    pub fn roman(&self, word: &str) -> String {
        let r = self.table(word);
        if !word.chars().any(is_vmark) {
            return r.unwrap_or_else(|| spell(word));
        }
        let l = letters(word);
        let end = l.last().and_then(|(_, m)| short_of(m));
        let marked_ta = end.is_some() && l.last().is_some_and(|(c, _)| *c == 'ة');
        if let Some(r) = &r {
            if agrees(word, r, false) && !marked_ta {
                return r.clone();
            }
            // only the case vowel at the word's end differs: the table's answer with that vowel
            // (اللَّهُ allāhu, مَدْرَسَةُ madrasatu)
            if let Some(e) = end {
                if !r.ends_with(['a', 'i', 'u', 'ā', 'ī', 'ū', 'á']) && agrees(word, r, true) {
                    let stem = if marked_ta && r.ends_with('h') { format!("{}t", &r[..r.len() - 1]) } else { r.clone() };
                    return format!("{stem}{e}");
                }
            }
        }
        spell(word)
    }
}

// ---------------------------------------------------------------- the script
const FATHA: char = '\u{64e}';
const DAMMA: char = '\u{64f}';
const KASRA: char = '\u{650}';
const SHADDA: char = '\u{651}';
const SUKUN: char = '\u{652}';
const FATHATAN: char = '\u{64b}';
const DAGGER: char = '\u{670}';
const TATWEEL: char = '\u{640}';

/// A vowel mark, shadda, sukūn or dagger alif.
fn is_vmark(c: char) -> bool {
    matches!(c, '\u{64b}'..='\u{652}' | DAGGER)
}
/// A letter the front end reads: the Arabic letters, and the Persian ones names are spelled with.
pub fn is_letter(c: char) -> bool {
    matches!(c, '\u{621}'..='\u{63a}' | '\u{641}'..='\u{64a}' | '\u{671}' | '\u{67e}' | '\u{686}' | '\u{6a4}' | '\u{6a9}' | '\u{6af}' | '\u{6be}' | '\u{6cc}')
}
/// Arabic script in the text (the page fetches the word table when there is).
pub fn has_arabic(text: &str) -> bool {
    text.chars().any(is_letter)
}

/// The word with the Persian letter forms made Arabic, a hamza or madda written as a mark put on its
/// letter, and the tatweel dropped; the vowel marks stay.
fn forms(word: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    for c in word.chars() {
        let c = match c {
            '\u{6a9}' => 'ك',
            '\u{6be}' => 'ه',
            '\u{6cc}' => 'ي',
            '\u{671}' => 'ا',
            c => c,
        };
        let on = |base: char, mark: char| match (base, mark) {
            ('ا', '\u{653}') => Some('آ'),
            ('ا', '\u{654}') => Some('أ'),
            ('ا', '\u{655}') => Some('إ'),
            ('و', '\u{654}') => Some('ؤ'),
            ('ي', '\u{654}') => Some('ئ'),
            _ => None,
        };
        match (out.last().copied(), c) {
            (_, TATWEEL) => {}
            (Some(b), m) if on(b, m).is_some() => *out.last_mut().unwrap() = on(b, m).unwrap(),
            _ => out.push(c),
        }
    }
    out
}

/// The word as the table spells it: no vowel marks (tools/build-arabic.py `key`).
fn key(word: &str) -> String {
    forms(word).into_iter().filter(|c| !is_vmark(*c)).collect()
}

/// (letter, the marks on it).
fn letters(word: &str) -> Vec<(char, Vec<char>)> {
    let mut out: Vec<(char, Vec<char>)> = Vec::new();
    for c in forms(word) {
        if is_vmark(c) {
            if let Some(l) = out.last_mut() {
                l.1.push(c);
            }
        } else {
            out.push((c, vec![]));
        }
    }
    out
}

fn short_of(marks: &[char]) -> Option<char> {
    [(FATHA, 'a'), (DAMMA, 'u'), (KASRA, 'i')].into_iter().find(|(m, _)| marks.contains(m)).map(|(_, v)| v)
}

/// A consonant letter's romanization.
fn letter(c: char) -> Option<&'static str> {
    Some(match c {
        'ب' => "b",
        'ت' => "t",
        'ث' => "th",
        'ج' => "j",
        'ح' => "ḥ",
        'خ' => "kh",
        'د' => "d",
        'ذ' => "dh",
        'ر' => "r",
        'ز' => "z",
        'س' => "s",
        'ش' => "sh",
        'ص' => "ṣ",
        'ض' => "ḍ",
        'ط' => "ṭ",
        'ظ' => "ẓ",
        'ع' => "ʻ",
        'غ' => "gh",
        'ف' => "f",
        'ق' => "q",
        'ك' => "k",
        'ل' => "l",
        'م' => "m",
        'ن' => "n",
        'ه' => "h",
        'ء' | 'ؤ' | 'ئ' => "ʼ",
        'پ' => "p",
        'چ' => "ch",
        'ڤ' => "v",
        'گ' => "g",
        _ => return None,
    })
}

const ARTICLES: [(&str, &str); 6] = [("وال", "wa-al-"), ("بال", "bi-al-"), ("فال", "fa-al-"), ("كال", "ka-al-"), ("لل", "lil-"), ("ال", "al-")];

// ---------------------------------------------------------------- reading a word from its letters
/// A consonant or a vowel as written; `closed`: a consonant no vowel may be filled in after (a sukūn,
/// the first half of a shadda).
#[derive(Clone, Debug, PartialEq)]
struct El {
    vowel: bool,
    s: String,
    closed: bool,
}
fn el_c(s: &str, closed: bool) -> El {
    El { vowel: false, s: s.into(), closed }
}
fn el_v(s: &str) -> El {
    El { vowel: true, s: s.into(), closed: false }
}

/// What the letters and their marks write: the consonants, the long-vowel letters, the marks.
fn spell_elements(l: &[(char, Vec<char>)]) -> Vec<El> {
    let mut e: Vec<El> = Vec::new();
    fn cons(e: &mut Vec<El>, x: &str, marks: &[char]) {
        if marks.contains(&SHADDA) {
            e.push(el_c(x, true));
        }
        e.push(el_c(x, marks.contains(&SUKUN)));
        if let Some(v) = short_of(marks) {
            e.push(el_v(&v.to_string()));
        }
        if marks.contains(&DAGGER) {
            e.push(el_v("ā"));
        }
        if marks.contains(&FATHATAN) {
            e.push(el_v("a"));
            e.push(el_c("n", false));
        }
    }
    let is_cons = |c: Option<&char>| c.is_some_and(|c| letter(*c).is_some());
    for (i, (c, marks)) in l.iter().enumerate() {
        let rest: Vec<char> = l[i + 1..].iter().map(|(c, _)| *c).collect();
        let bare = e.last().is_some_and(|x| !x.vowel);
        let open = e.last().is_some_and(|x| !x.vowel && !x.closed);
        let last = |e: &Vec<El>, v: &str| e.last().is_some_and(|x| x.vowel && x.s == v);
        let after_an = i > 0 && l[i - 1].1.contains(&FATHATAN);
        if let Some(x) = letter(*c) {
            cons(&mut e, x, marks);
        } else if matches!(c, 'ا' | 'أ' | 'إ' | 'آ') {
            if e.is_empty() {
                // the word's first letter: a hamza and a short vowel (آ: ā). The mark's when it has one;
                // else i for a bare ا before two consonants (ism, ibn, istiqbāl: 59 % in the table), a otherwise
                let wasl = *c == 'ا' && is_cons(rest.first()) && is_cons(rest.get(1));
                let v = match short_of(marks) {
                    Some(v) => v.to_string(),
                    None if wasl || *c == 'إ' => "i".into(),
                    None if *c == 'آ' => "ā".into(),
                    None => "a".into(),
                };
                e.push(el_v(&v));
            } else if *c == 'آ' {
                e.push(el_c("ʼ", false));
                e.push(el_v("ā"));
            } else if matches!(c, 'أ' | 'إ') {
                cons(&mut e, "ʼ", marks);
            } else if after_an {
                // شكرًا: the ا after a tanwīn is silent
            } else if marks.contains(&FATHATAN) && bare {
                e.push(el_v("a"));
                e.push(el_c("n", false));
            } else if bare {
                e.push(el_v("ā"));
            } else if last(&e, "a") {
                e.last_mut().unwrap().s = "ā".into();
            }
        } else if *c == 'ى' {
            if after_an {
            } else if bare {
                e.push(el_v("á"));
            } else if last(&e, "a") {
                e.last_mut().unwrap().s = "á".into();
            }
        } else if *c == 'ة' {
            // the pausal form: its own marks are not read
            if bare {
                e.push(el_v("a"));
            }
            e.push(el_c("h", false));
        } else if matches!(c, 'و' | 'ي') {
            let (long, short, glide) = if *c == 'و' { ("ū", "u", "w") } else { ("ī", "i", "y") };
            let vowel_next = matches!(rest.first(), Some('ا' | 'ى' | 'ة'));
            if marks.iter().any(|m| matches!(*m, FATHA | DAMMA | KASRA | SHADDA | FATHATAN | DAGGER)) {
                cons(&mut e, glide, marks); // a و ي with a vowel or a shadda is a consonant
            } else if last(&e, short) {
                e.last_mut().unwrap().s = long.into();
            } else if *c == 'ي' && open && (rest == ['ة'] || rest == ['ا', 'ت']) {
                e.push(el_v("ī")); // -īyah, -īyāt (ʻarabīyah)
                e.push(el_c("y", false));
            } else if e.len() == 1 && !e[0].vowel && e[0].s == "w" && l[0].0 == 'و' {
                cons(&mut e, glide, marks); // after a first و the next و ي is a consonant (wa-yawm)
            } else if open && matches!(rest.first(), Some('و' | 'ي')) && !matches!(rest.get(1), Some('ا' | 'ى' | 'ة')) && l[i + 1].1.is_empty() {
                cons(&mut e, glide, marks); // two in a row: the first a consonant, the second the long vowel (ʻuyūn, ṭawīl)
            } else if open && !marks.contains(&SUKUN) && !vowel_next {
                e.push(el_v(long)); // after a consonant, with no vowel following: the long vowel
            } else {
                cons(&mut e, glide, marks);
            }
        }
    }
    e
}

/// Fill in the short vowels the script leaves out. An Arabic syllable starts with one consonant and
/// has a vowel, so a run of consonants is cut from its start into consonant + a + consonant, and the
/// word may end in two (qalb). The vowel and its exceptions are the table's commonest (61 % of its
/// short vowels are a). None is filled in after a closed consonant.
fn spell_fill(e: &[El]) -> Vec<El> {
    let mut out: Vec<El> = Vec::new();
    let (mut i, n) = (0, e.len());
    let mut nucleus = String::new();
    while i < n {
        if !e[i].vowel {
            if e[i].closed && !out.is_empty() && !(i + 1 < n && e[i + 1].vowel) {
                out.push(e[i].clone()); // a closed consonant: the coda of the syllable before
                i += 1;
                continue;
            }
            out.push(e[i].clone());
            i += 1;
            if i < n && e[i].vowel {
                out.push(e[i].clone());
                i += 1;
            } else {
                // after ā, in a last syllable that ends in one consonant: i (kātib, ṭālib: 86 %)
                out.push(el_v(if nucleus == "ā" && i == n - 1 { "i" } else { "a" }));
            }
        } else {
            out.push(e[i].clone());
            i += 1;
        }
        nucleus = out.last().unwrap().s.clone();
        let long = matches!(nucleus.as_str(), "ā" | "ī" | "ū" | "á");
        let mut j = i;
        while j < n && !e[j].vowel {
            j += 1;
        }
        let run = j - i;
        if j == n {
            if run <= 1 || (run == 2 && !long) {
                out.extend_from_slice(&e[i..j]);
                i = j;
            } else if !long {
                out.push(e[i].clone());
                i += 1;
            }
        } else if run >= 2 && !long {
            // no coda after a long vowel (ka.rā.ma.tī)
            out.push(e[i].clone());
            i += 1;
        }
    }
    out
}

/// A word read from its letters and marks, in ALA-LC's spelling.
pub fn spell(word: &str) -> String {
    let mut l = letters(word);
    let bases: String = l.iter().map(|(c, _)| *c).collect();
    let mut head = "";
    for (pre, r) in ARTICLES {
        let n = pre.chars().count();
        if bases.starts_with(pre) && l.len() >= n + 2 {
            head = r;
            l.drain(..n);
            l[0].1.retain(|m| *m != SHADDA); // a sun letter's shadda (الشَّمس) is not romanized
            break;
        }
    }
    let mut out = String::from(head);
    for x in spell_fill(&spell_elements(&l)) {
        let digraph = ["th", "kh", "dh", "sh", "gh"].iter().any(|d| out.ends_with(d));
        if !x.vowel && x.s == "h" && out.ends_with(['t', 'k', 'd', 's', 'g']) && !digraph {
            out.push('ʹ'); // so it is not read as th kh dh sh gh
        }
        out.push_str(&x.s);
    }
    out
}

/// Whether the table's romanization agrees with the marks on the word: for each marked consonant, the
/// sound after that consonant in the romanization. `skip_last`: the short vowel on the last letter
/// (the case vowel) is not compared.
fn agrees(word: &str, roman: &str, skip_last: bool) -> bool {
    let ph = part_phones(&roman.replace('-', ""));
    let l = letters(word);
    let bases: String = l.iter().map(|(c, _)| *c).collect();
    // the letter right after the article: its shadda (a sun letter's) is not in the romanization
    let sun = ARTICLES.iter().find(|(pre, _)| bases.starts_with(pre)).map(|(pre, _)| pre.chars().count());
    let mut j = 0;
    for (i, (c, marks)) in l.iter().enumerate() {
        let want: String = match letter(*c) {
            Some(x) => part_phones(x)[0].s.clone(),
            None if matches!(c, 'و' | 'ي') && marks.iter().any(|m| matches!(*m, FATHA | DAMMA | KASRA | SHADDA)) => (if *c == 'و' { "w" } else { "j" }).into(),
            None => continue,
        };
        let Some(mut p) = (j..ph.len()).find(|&x| !ph[x].v && ph[x].s == want) else { return false };
        if marks.contains(&SHADDA) && Some(i) != sun {
            if !ph.get(p + 1).is_some_and(|n| n.s == want) {
                return false;
            }
            p += 1;
        }
        let next = ph.get(p + 1);
        if let Some(v) = short_of(marks) {
            if !(skip_last && i == l.len() - 1) && !next.is_some_and(|n| n.v && n.s == v.to_string()) {
                return false;
            }
        }
        if marks.contains(&SUKUN) && next.is_some_and(|n| n.v) {
            return false;
        }
        j = p + 1;
    }
    true
}

// ---------------------------------------------------------------- the romanization's sounds
/// One sound. `v`: a vowel; `long`: a long one; `art`: the article's (its vowel is i in Cairo, its
/// hamza is not written in 正音).
#[derive(Clone, Debug, PartialEq)]
pub struct P {
    pub s: String,
    pub v: bool,
    pub long: bool,
    pub art: bool,
}
fn pc(s: &str) -> P {
    P { s: s.into(), v: false, long: false, art: false }
}
fn pv(s: &str, long: bool) -> P {
    P { s: s.into(), v: true, long, art: false }
}

fn part_phones(part: &str) -> Vec<P> {
    let c: Vec<char> = part.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < c.len() {
        let two = match (c[i], c.get(i + 1)) {
            ('t', Some('h')) => Some("θ"),
            ('k', Some('h')) => Some("x"),
            ('d', Some('h')) => Some("ð"),
            ('s', Some('h')) => Some("ʃ"),
            ('g', Some('h')) => Some("ɣ"),
            ('c', Some('h')) => Some("tʃ"), // چ (qubānchī)
            _ => None,
        };
        if let Some(s) = two {
            out.push(pc(s));
            i += 2;
            continue;
        }
        match c[i] {
            'a' => out.push(pv("a", false)),
            'i' => out.push(pv("i", false)),
            'u' => out.push(pv("u", false)),
            'ā' | 'á' => out.push(pv("a", true)),
            'ī' => out.push(pv("i", true)),
            'ū' => out.push(pv("u", true)),
            x => {
                let s = match x {
                    'b' => "b",
                    't' => "t",
                    'j' => "dʒ",
                    'ḥ' => "ħ",
                    'd' => "d",
                    'r' => "r",
                    'z' => "z",
                    's' => "s",
                    'ṣ' => "sˤ",
                    'ḍ' => "dˤ",
                    'ṭ' => "tˤ",
                    'ẓ' => "ðˤ",
                    'ʻ' => "ʕ",
                    'f' => "f",
                    'q' => "q",
                    'k' => "k",
                    'l' => "l",
                    'm' => "m",
                    'n' => "n",
                    'h' => "h",
                    'w' => "w",
                    'y' => "j",
                    'ʼ' => "ʔ",
                    'g' => "g",
                    'p' => "p",
                    'v' => "v",
                    _ => "", // ʹ (adʹham: d and h read apart) and anything else
                };
                if !s.is_empty() {
                    out.push(pc(s));
                }
            }
        }
        i += 1;
    }
    out
}

/// A sun letter: the article's l becomes it.
fn is_sun(s: &str) -> bool {
    matches!(s, "θ" | "t" | "d" | "ð" | "r" | "z" | "s" | "ʃ" | "sˤ" | "dˤ" | "tˤ" | "ðˤ" | "l" | "n")
}

/// The sounds a romanized word writes (the frame of the standard reading). `ta`: the Arabic word ends
/// in tāʼ marbūṭah, so it is read in its pausal form (madrasah, madrasat → madrasa).
fn phones(roman: &str, ta: bool) -> Vec<P> {
    let parts: Vec<&str> = roman.split('-').filter(|p| !p.is_empty()).collect();
    let mut out: Vec<P> = Vec::new();
    let mut article_l: Option<usize> = None; // the article's l, to become the next part's first consonant
    for (n, part) in parts.iter().enumerate() {
        if n < parts.len() - 1 && matches!(*part, "al" | "ʼal" | "lil") {
            if *part == "lil" {
                out.push(pc("l"));
                out.push(pv("i", false));
            } else if out.last().is_some_and(|p| p.v) {
                out.last_mut().unwrap().long = false; // wa-al- → wal-, bi-al- → bil-
            } else {
                out.push(P { art: true, ..pc("ʔ") });
                out.push(P { art: true, ..pv("a", false) });
            }
            article_l = Some(out.len());
            out.push(P { art: true, ..pc("l") });
            continue;
        }
        let mut ph = part_phones(part);
        if ph.is_empty() {
            continue;
        }
        if ph[0].v {
            ph.insert(0, pc("ʔ")); // a part that starts with a vowel starts with a hamza
        }
        if let Some(at) = article_l.take() {
            if is_sun(&ph[0].s) {
                out[at].s = ph[0].s.clone();
            }
        }
        out.append(&mut ph);
    }
    // īy + vowel = iyy, ūw + vowel = uww (ʻarabīyah, qūwah)
    let mut i = 0;
    while i + 2 < out.len() {
        let glide = match out[i].s.as_str() {
            "i" => "j",
            "u" => "w",
            _ => "",
        };
        if out[i].v && out[i].long && out[i + 2].v && out[i + 1].s == glide {
            out[i].long = false;
            out.insert(i + 1, pc(glide));
            i += 1;
        }
        i += 1;
    }
    let n = out.len();
    if ta && n >= 2 && matches!(out[n - 1].s.as_str(), "h" | "t") && out[n - 2].v {
        out.pop();
    }
    out
}

/// CV, CVC, CVCC …: one consonant between vowels starts the later syllable; of two or more, the last.
fn syllables(ph: Vec<P>) -> Vec<Vec<P>> {
    let nuclei: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| p.v).map(|(i, _)| i).collect();
    if nuclei.is_empty() {
        return if ph.is_empty() { vec![] } else { vec![ph] };
    }
    let mut cuts = vec![0];
    for w in nuclei.windows(2) {
        cuts.push(if w[1] - w[0] > 1 { w[1] - 1 } else { w[1] });
    }
    cuts.push(ph.len());
    cuts.windows(2).map(|w| ph[w[0]..w[1]].to_vec()).collect()
}

/// Allāh: the heavy l, light after an i (lillāh, billāh); its first hamza, like the article's, is not
/// written in 正音 (알ᄅퟅᇂ).
fn allah(roman: &str, ph: &mut [P]) {
    let tail = roman.rsplit('-').next().unwrap_or("");
    if !(tail == "lāh" || tail == "llāh" || roman.ends_with("allāh")) {
        return;
    }
    let ls: Vec<usize> = ph.iter().enumerate().filter(|(_, p)| p.s == "l").map(|(i, _)| i).collect();
    if ls.len() >= 2 {
        let (a, b) = (ls[ls.len() - 2], ls[ls.len() - 1]);
        if b == a + 1 && !(a > 0 && ph[a - 1].s == "i") {
            ph[a].s = "ɫ".into();
            ph[b].s = "ɫ".into();
            if ph[0].s == "ʔ" && a == 2 {
                ph[0].art = true;
            }
        }
    }
}

/// Sound 2, standard Arabic: the romanization's sounds. An a is deep (ɑ) in a syllable with an
/// emphatic (ṣ ḍ ṭ ẓ q, Allāh's l). A word ending in a doubled qalqala letter (ق ط ب ج د) releases it
/// (ḥubb → ħub.bə; here only, not in Cairo: 사용자 지정 2026-12-10).
pub fn standard(roman: &str, ta: bool) -> Vec<Vec<P>> {
    let mut ph = phones(roman, ta);
    allah(roman, &mut ph);
    let n = ph.len();
    if n >= 2 && ph[n - 1].s == ph[n - 2].s && matches!(ph[n - 1].s.as_str(), "q" | "tˤ" | "b" | "dʒ" | "d") {
        ph.push(pv("ə", false));
    }
    let mut syls = syllables(ph);
    for s in &mut syls {
        if s.iter().any(|p| matches!(p.s.as_str(), "sˤ" | "dˤ" | "tˤ" | "ðˤ" | "q" | "ɫ")) {
            for p in s.iter_mut().filter(|p| p.v && p.s == "a") {
                p.s = "ɑ".into();
            }
        }
    }
    syls
}

/// Sound 1, Cairo Arabic, from the same romanization by rule.
pub fn cairo(roman: &str, ta: bool) -> Vec<Vec<P>> {
    let mut ph = phones(roman, ta);
    for p in ph.iter_mut().filter(|p| !p.v) {
        let to = match p.s.as_str() {
            "dʒ" => "g",
            "q" => "ʔ",
            "θ" => "s",
            "ð" => "z",
            "ðˤ" => "zˤ",
            _ => continue,
        };
        p.s = to.into();
    }
    allah(roman, &mut ph);
    // ay, aw → ē, ō: where the glide stands alone at a syllable's end (no vowel and no twin after it)
    let mut i = 0;
    while i + 1 < ph.len() {
        let glide = ph[i + 1].s.clone();
        let stays = ph.get(i + 2).is_some_and(|n| n.v || n.s == glide);
        if ph[i].v && ph[i].s == "a" && !ph[i].long && !ph[i].art && matches!(glide.as_str(), "j" | "w") && !stays {
            ph.splice(i..i + 2, [pv(if glide == "j" { "e" } else { "o" }, true)]);
        }
        i += 1;
    }
    // a long vowel at the word's end is short
    let final_vowel = ph.last().is_some_and(|p| p.v).then(|| ph.len() - 1);
    if let Some(f) = final_vowel {
        ph[f].long = false;
    }
    let total = ph.len();
    let mut syls = syllables(ph);
    let mut at = 0;
    for s in &mut syls {
        let back = s.iter().any(|p| matches!(p.s.as_str(), "sˤ" | "dˤ" | "tˤ" | "zˤ" | "ɫ"));
        for p in s.iter_mut() {
            let is_final = Some(at) == final_vowel && at == total - 1;
            at += 1;
            if !p.v {
                continue;
            }
            if p.art {
                p.s = "i".into(); // the article is il-
            } else if p.s == "a" {
                p.s = (if back { "ɑ" } else { "æ" }).into();
            } else if p.s == "i" && !p.long && !is_final {
                p.s = "e".into(); // the short i and u are lowered
            } else if p.s == "u" && !p.long && !is_final {
                p.s = "o".into();
            }
        }
    }
    syls
}

// ---------------------------------------------------------------- the sounds in 正音
const IEUNG: char = '\u{110b}';
const ARAEA: char = '\u{119e}';
const EU: char = '\u{1173}';
const JUNG_I: char = '\u{1175}';
const JUNG_U: char = '\u{116e}';
const JUNG_FILL: char = '\u{1160}';
/// Finals ㅎ, ㆆ, ㅿ; `NONE`: the final's place is free.
const JH: char = '\u{11c2}';
const JQ: char = '\u{11f9}';
const JSS: char = '\u{11eb}';
const NONE: char = '\0';

/// One 正音 block: initial, medial, final (`NONE`: no final).
type Block = [char; 3];

#[derive(Clone, Debug)]
enum Item {
    Block(Block),
    Text(&'static str),
}

/// A block as text: a modern syllable precomposed, an old one as its jamo.
fn compose(b: Block) -> String {
    let [l, v, t] = b;
    let modern = ('\u{1100}'..='\u{1112}').contains(&l) && ('\u{1161}'..='\u{1175}').contains(&v);
    if !modern {
        return [l, v, t].into_iter().filter(|c| *c != NONE).collect();
    }
    let lv = 0xAC00 + (l as u32 - 0x1100) * 588 + (v as u32 - 0x1161) * 28;
    if t == NONE {
        char::from_u32(lv).unwrap().to_string()
    } else if ('\u{11a8}'..='\u{11c2}').contains(&t) {
        char::from_u32(lv + (t as u32 - 0x11a7)).unwrap().to_string()
    } else {
        format!("{}{t}", char::from_u32(lv).unwrap())
    }
}

/// The vowel's key: a long e or o is ē, ō; a short one is a lowered i, u.
fn vowel_key(v: &P) -> String {
    if v.long && matches!(v.s.as_str(), "e" | "o") { format!("{}ː", v.s) } else { v.s.clone() }
}
/// Medials. A short i, u is ㅣ, ㅜ lowered or not; ㅔ, ㅗ are the long ē, ō only; ə is ㆍ.
fn v_plain(k: &str) -> char {
    match k {
        "a" | "ɑ" => '\u{1161}',
        "æ" => '\u{1162}',
        "i" | "e" => JUNG_I,
        "u" | "o" => JUNG_U,
        "eː" => '\u{1166}',
        "oː" => '\u{1169}',
        _ => ARAEA,
    }
}
fn v_y(k: &str) -> char {
    match k {
        "a" | "ɑ" => '\u{1163}',
        "æ" => '\u{1164}',
        "i" | "e" => JUNG_I,
        "u" | "o" => '\u{1172}',
        "eː" => '\u{1168}',
        "oː" => '\u{116d}',
        _ => ARAEA,
    }
}
fn v_w(k: &str) -> char {
    match k {
        "a" | "ɑ" => '\u{116a}',
        "æ" => '\u{116b}',
        "i" | "e" => '\u{1171}',
        "u" | "o" => JUNG_U,
        "eː" => '\u{1170}',
        "oː" => '\u{1169}',
        _ => ARAEA,
    }
}
/// With ㆍ: ㆍㅏ ㆍㅣ ㆍㅜ ㆍㅔ. None for ō, which has no such medial.
fn v_arae(k: &str) -> Option<char> {
    Some(match k {
        "a" | "ɑ" | "æ" => '\u{d7c5}',
        "i" | "e" => '\u{11a1}',
        "u" | "o" => '\u{11a0}',
        "eː" => '\u{d7c6}',
        "ə" => ARAEA,
        _ => return None,
    })
}
/// With ㅡ: ㅡㅏ ㅢ ㅡㅜ ㅡㅔ ㅡㅗ. None for æ.
fn v_eu(k: &str) -> Option<char> {
    Some(match k {
        "a" | "ɑ" => '\u{d7b9}',
        "i" | "e" => '\u{1174}',
        "u" | "o" => '\u{1195}',
        "eː" => '\u{d7bb}',
        "oː" => '\u{d7bc}',
        "ə" => EU,
        _ => return None,
    })
}
/// A code with ㆍ: the pharyngeals and the emphatics (initial, final).
fn code_arae(s: &str) -> Option<(char, char)> {
    Some(match s {
        "tˤ" => ('\u{1104}', JH),
        "dˤ" | "ðˤ" => ('\u{1103}', JH),
        "sˤ" => ('\u{1109}', JH),
        "ʕ" => ('\u{1159}', JH),
        "ħ" => ('\u{1112}', JQ),
        "ɫ" => ('\u{1105}', JH),
        _ => return None,
    })
}
/// A code with ㅡ.
fn code_eu(s: &str) -> Option<(char, char)> {
    Some(match s {
        "q" => ('\u{1101}', NONE),
        "g" => ('\u{1100}', NONE),
        "zˤ" => ('\u{1140}', JH),
        "θ" => ('\u{1110}', JSS),
        "ð" => ('\u{1103}', JSS),
        _ => return None,
    })
}
/// A plain consonant's initial.
fn cho(s: &str) -> char {
    match s {
        "m" => '\u{1106}',
        "n" => '\u{1102}',
        "t" => '\u{1104}',
        "k" => '\u{110f}',
        "b" => '\u{1107}',
        "d" => '\u{1103}',
        "dʒ" => '\u{110c}',
        "f" => '\u{1157}',
        "s" => '\u{110a}',
        "h" => '\u{1112}',
        "z" => '\u{1140}',
        "r" => '\u{111b}',
        "l" | "ɣ" => '\u{1105}',
        "x" => '\u{1158}',
        "ʔ" => '\u{1159}',
        "p" => '\u{1111}',
        "v" => '\u{112b}',
        "tʃ" => '\u{110e}',
        _ => IEUNG,
    }
}
fn jong(s: &str) -> char {
    match s {
        "n" => '\u{11ab}',
        "m" => '\u{11b7}',
        "l" => '\u{11af}',
        "t" => '\u{11c0}',
        "k" => '\u{11bf}',
        "p" => '\u{11c1}',
        "b" => '\u{11b8}',
        "d" => '\u{11ae}',
        "g" => '\u{11a8}',
        "dʒ" => '\u{11bd}',
        "q" => '\u{11a9}',
        "s" => '\u{11bb}',
        "ʃ" => '\u{11ba}',
        _ => JQ,
    }
}
/// A final together with ㅎ.
fn jong_h(s: &str) -> char {
    match s {
        "n" => '\u{11f5}',
        "l" => '\u{11f6}',
        "m" => '\u{11f7}',
        _ => '\u{11f8}',
    }
}
/// A consonant with no vowel as a letter.
fn bare_letter(s: &str) -> &'static str {
    match s {
        "n" => "ㄴ",
        "m" => "ㅁ",
        "l" => "ㄹ",
        "t" => "ㅌ",
        "k" => "ㅋ",
        "p" => "ㅍ",
        "s" => "ㅆ",
        "z" => "ㅿ",
        "f" => "ㆄ",
        "h" => "ㅎ",
        "ʔ" => "ㆆ",
        "ɣ" => "ㅎㄹ",
        "v" => "ㅸ",
        "tʃ" => "ㅊ",
        "b" => "브",
        "d" => "드",
        "g" => "그",
        "dʒ" => "지",
        "q" => "끄",
        "x" => "흐",
        "ʃ" => "시",
        _ => "",
    }
}
/// A code with no vowel, one block (a coda, the first half of a doubled one).
fn bare_code(s: &str) -> Block {
    if s == "ðˤ" {
        return ['\u{1103}', EU, JH]; // 듷
    }
    match (code_arae(s), code_eu(s)) {
        (Some((l, t)), _) => [l, ARAEA, t],
        (_, Some((l, t))) => [l, EU, t],
        _ => [IEUNG, EU, NONE],
    }
}
fn is_code(s: &str) -> bool {
    code_arae(s).is_some() || code_eu(s).is_some()
}
/// A consonant standing with no vowel of its own where no block takes it (before another consonant at
/// a syllable's start, in a foreign word): a code as its bare block, r as its own block, a glide as its
/// vowel, the rest as letters.
fn standalone(s: &str) -> Item {
    match s {
        s if is_code(s) && !matches!(s, "q" | "g") => Item::Block(bare_code(s)),
        "r" => Item::Block(['\u{111b}', JUNG_FILL, NONE]),
        "j" => Item::Text("이"),
        "w" => Item::Text("우"),
        s => Item::Text(bare_letter(s)),
    }
}

/// Onset + vowel → blocks. A long vowel's second half is an ㅇ block; a code's ㆍ and final are in the
/// first block (사용자 지정 2026-12-10).
fn onset_blocks(o: Option<&P>, v: &P) -> Vec<Block> {
    let k = vowel_key(v);
    let tail: Vec<Block> = if v.long { vec![[IEUNG, v_plain(&k), NONE]] } else { vec![] };
    let with = |first: Vec<Block>| first.into_iter().chain(tail.clone()).collect::<Vec<Block>>();
    let s = o.map(|p| p.s.as_str());
    if let Some((l, t)) = s.and_then(code_arae) {
        if s == Some("ðˤ") && matches!(k.as_str(), "u" | "o") {
            return with(vec![[l, '\u{1195}', t]]); // ᄃᆕᇂ (arab.hwp's aẓ-ẓuhr)
        }
        return match v_arae(&k) {
            Some(m) => with(vec![[l, m, t]]),
            None => with(vec![[l, ARAEA, t], [IEUNG, v_plain(&k), NONE]]), // ō: the code, then the vowel
        };
    }
    if let Some((l, t)) = s.and_then(code_eu) {
        return with(vec![[l, v_eu(&k).unwrap_or(v_plain(&k)), t]]);
    }
    match s {
        Some("ʃ") => with(vec![['\u{1109}', v_y(&k), NONE]]),
        Some("j") => with(vec![[IEUNG, v_y(&k), NONE]]),
        Some("w") => with(vec![[IEUNG, v_w(&k), NONE]]),
        // the article's hamza is not written (알, 일)
        Some("ʔ") if o.is_some_and(|p| p.art) => with(vec![[IEUNG, v_plain(&k), NONE]]),
        Some(c) => with(vec![[cho(c), v_plain(&k), NONE]]),
        None => with(vec![[IEUNG, v_plain(&k), NONE]]),
    }
}

/// The final's place of the block at (cell, item).
fn final_of(cells: &mut [Vec<Item>], at: Option<(usize, usize)>) -> Option<&mut char> {
    let (c, i) = at?;
    match &mut cells[c][i] {
        Item::Block(b) => Some(&mut b[2]),
        _ => None,
    }
}

/// A word's syllables → its cells, one a syllable, as text.
pub fn jeongeum_cells(syls: &[Vec<P>]) -> Vec<String> {
    let mut cells: Vec<Vec<Item>> = Vec::new();
    // the block of the syllable before that takes a final: (cell, item)
    let mut prev_block: Option<(usize, usize)> = None;
    for (si, syl) in syls.iter().enumerate() {
        let Some(n) = syl.iter().position(|p| p.v) else {
            // a piece with no vowel
            cells.push(syl.iter().map(|p| standalone(&p.s)).collect());
            continue;
        };
        let (onset, v) = (&syl[..n], &syl[n]);
        let codas: Vec<&str> = syl[n + 1..].iter().map(|p| if p.s == "ɫ" { "l" } else { p.s.as_str() }).collect();
        let next_onset: Option<&str> = syls.get(si + 1).and_then(|s| s.iter().find(|p| !p.v)).map(|p| p.s.as_str());
        let last_syl = si == syls.len() - 1;
        let mut cell: Vec<Item> = Vec::new();
        let o = onset.last();
        let prev_open = si > 0 && syls[si - 1].last().is_some_and(|p| p.v);
        let prev_coda: Option<&str> = if si > 0 && !prev_open { syls[si - 1].last().map(|p| p.s.as_str()) } else { None };
        if let Some(p) = o {
            if matches!(p.s.as_str(), "l" | "ɫ") && prev_open {
                // an l between vowels: the block before takes a final ㄹ too (ᅙퟅᇶ리, ᄄퟅᇂ알립)
                if let Some(t) = final_of(&mut cells, prev_block) {
                    *t = match *t {
                        NONE => jong("l"),
                        JH => jong_h("l"),
                        JQ => '\u{11d9}',
                        JSS => '\u{11d7}',
                        other => other,
                    };
                }
            }
            if p.s == "ɣ" {
                // ɣ: a final ㅎ on the block before + initial ㄹ
                match final_of(&mut cells, prev_block) {
                    Some(t) if prev_open && *t == NONE => *t = JH,
                    _ => cell.push(Item::Text("ㅎ")),
                }
            }
        }
        // more than one consonant before the vowel (a foreign word): the earlier ones as letters
        for p in &onset[..onset.len().saturating_sub(1)] {
            cell.push(standalone(&p.s));
        }
        let mut blocks = onset_blocks(o, v);
        if o.is_some_and(|p| p.s == "r") && prev_coda == Some("r") {
            blocks[0][0] = '\u{1119}'; // a doubled r: one strong trill ᄙ (ᄒᆠᇹᄙᅵ이야)
        }
        let first = cell.len();
        let single = blocks.len() == 1;
        cell.extend(blocks.into_iter().map(Item::Block));
        // the block that takes the next final; None once something else stands after it
        let mut b: Option<usize> = Some(cell.len() - 1);
        for (ci, &c) in codas.iter().enumerate() {
            let next: Option<&str> = codas.get(ci + 1).copied().or(next_onset);
            let last = ci == codas.len() - 1;
            let fin = last_syl && last;
            let twin_before = ci > 0 && codas[ci - 1] == c;
            if twin_before && is_code(c) && !matches!(c, "q" | "g") {
                continue; // a doubled code is written once (ᄒퟅᇹ듷)
            }
            if b != Some(cell.len() - 1) {
                b = None;
            }
            let short = b == Some(first) && single;
            let free = match b.map(|i| &cell[i]) {
                Some(Item::Block(x)) => x[2],
                _ => 'x',
            };
            let at = b;
            let set = |cell: &mut Vec<Item>, t: char| {
                if let Some(Item::Block(x)) = at.map(|i| &mut cell[i]) {
                    x[2] = t;
                }
            };
            match c {
                // a diphthong's second half: an ㅇ block (바잍, 야움)
                "j" | "w" => {
                    cell.push(Item::Block([IEUNG, if c == "j" { JUNG_I } else { JUNG_U }, NONE]));
                    b = Some(cell.len() - 1);
                }
                "n" | "m" | "l" => match free {
                    NONE => set(&mut cell, jong(c)),
                    JH => set(&mut cell, jong_h(c)),
                    JSS if c != "m" => set(&mut cell, if c == "n" { '\u{11c8}' } else { '\u{11d7}' }),
                    JQ if c == "l" => set(&mut cell, '\u{11d9}'),
                    // the second of a final double (암ㅁ, 쿨ㄹ), or the final's place is taken
                    _ => cell.push(Item::Text(bare_letter(c))),
                },
                "b" | "d" | "g" | "dʒ" | "q" => {
                    if next == Some(c) && !last {
                        // the first of a word-final double, not released: final ㆆ (ᄒᆠᇹ브)
                        if free == NONE {
                            set(&mut cell, JQ);
                        }
                    } else if next == Some(c) || !fin {
                        // doubled with the next syllable's onset, or a coda inside the word
                        if matches!(free, NONE | JQ) {
                            set(&mut cell, jong(c));
                        } else if free == JH && c == "b" {
                            set(&mut cell, jong_h("b"));
                        } else if next != Some(c) {
                            cell.push(Item::Text(bare_letter(c)));
                        }
                    } else if short && !twin_before && matches!(free, NONE | JQ) {
                        set(&mut cell, jong(c)); // the word's end after a short vowel: a final (ᅙퟅᇂᄛᅡᆸ)
                    } else if short && !twin_before && free == JH && c == "b" {
                        set(&mut cell, jong_h("b"));
                    } else {
                        // the word's end after a long vowel or another final: an ㅡ block (비이브, 이드, ᄁힹᆯ브)
                        cell.push(Item::Text(bare_letter(c)));
                    }
                }
                "t" | "k" | "p" => {
                    if free == NONE {
                        set(&mut cell, jong(c));
                    } else {
                        cell.push(Item::Text(bare_letter(c)));
                    }
                }
                // the first of a doubled s, sh: a final
                "s" | "ʃ" if next == Some(c) && free == NONE => set(&mut cell, jong(c)),
                "ʔ" if free == NONE => set(&mut cell, JQ),
                "r" => {
                    if next == Some("r") && last {
                        // doubled with the next syllable's r: its initial ᄙ writes both
                    } else if last_syl && codas[ci..].iter().all(|x| *x == "r") && free == NONE {
                        set(&mut cell, '\u{d7db}'); // the word's last r: final ퟛ where there is room
                    } else {
                        cell.push(Item::Block(['\u{111b}', JUNG_FILL, NONE])); // no room, or inside the word (미ᄉᆞᇂᄛᅠ, ᅙᅡᄛᅠᄃᆞᇂ)
                    }
                }
                "h" if next == Some("r") && last_syl && ci + 2 == codas.len() => {
                    // h + the word's last r: h is a ㆍ block and takes the r as its final (…ᄒᆞퟛ)
                    cell.push(Item::Block(['\u{1112}', ARAEA, NONE]));
                    b = Some(cell.len() - 1);
                }
                c if is_code(c) => cell.push(Item::Block(bare_code(c))),
                c => cell.push(Item::Text(bare_letter(c))),
            }
        }
        prev_block = cell.iter().rposition(|x| matches!(x, Item::Block(_))).map(|i| (cells.len(), i));
        cells.push(cell);
    }
    cells
        .into_iter()
        .map(|cell| {
            cell.into_iter()
                .map(|x| match x {
                    Item::Block(b) => compose(b),
                    Item::Text(t) => t.to_string(),
                })
                .collect()
        })
        .collect()
}

// ---------------------------------------------------------------- the front end
/// The romanization cut into `n` pieces, one a syllable, for the lyric chips when 正音 is not shown:
/// by its vowels where they are as many as the syllables, else evenly.
fn roman_pieces(roman: &str, n: usize) -> Vec<String> {
    if n == 0 {
        return vec![];
    }
    let c: Vec<char> = roman.chars().collect();
    let is_v = |x: char| matches!(x, 'a' | 'i' | 'u' | 'ā' | 'ī' | 'ū' | 'á');
    // units: a consonant (a digraph is one), a vowel, with a hyphen or prime kept on the unit before it
    let mut units: Vec<(String, bool)> = Vec::new();
    let mut i = 0;
    while i < c.len() {
        if matches!(c[i], '-' | 'ʹ') {
            match units.last_mut() {
                Some(u) => u.0.push(c[i]),
                None => units.push((c[i].to_string(), false)),
            }
            i += 1;
        } else if i + 1 < c.len() && matches!((c[i], c[i + 1]), ('t' | 'k' | 'd' | 's' | 'g' | 'c', 'h')) {
            units.push((format!("{}{}", c[i], c[i + 1]), false));
            i += 2;
        } else {
            // the article's a after a particle's vowel is not sung (wa-al- is wal-): not a syllable of its own
            let elided = c[i] == 'a' && c.get(i + 1) == Some(&'l') && c.get(i + 2) == Some(&'-') && i >= 2 && c[i - 1] == '-' && is_v(c[i - 2]);
            units.push((c[i].to_string(), is_v(c[i]) && !elided));
            i += 1;
        }
    }
    let nuclei: Vec<usize> = units.iter().enumerate().filter(|(_, u)| u.1).map(|(i, _)| i).collect();
    let mut cuts = vec![0];
    if nuclei.len() == n {
        for w in nuclei.windows(2) {
            cuts.push(if w[1] - w[0] > 1 { w[1] - 1 } else { w[1] });
        }
    } else {
        cuts.extend((1..n).map(|k| units.len() * k / n));
    }
    cuts.push(units.len());
    cuts.windows(2).map(|w| units[w[0]..w[1]].iter().map(|u| u.0.as_str()).collect()).collect()
}

/// A sound as the engine's segment: it has no pharyngealization, so an emphatic is its plain consonant
/// (the deep vowel beside it carries the difference).
fn segment(s: &str) -> Segment {
    Segment::new(&s.replace('ˤ', ""))
}

/// The Arabic front end, in the state the 正音 switch's top and bottom slices put it in.
pub struct JeongeumArab<'a> {
    pub lexicon: &'a ArabicLexicon,
    /// ⊙: 正音 is shown, and without `south` the Cairo reading is sung
    pub north: bool,
    /// ㆆ ع: the standard reading is sung, and without `north` the romanization is shown
    pub south: bool,
}

impl<'a> JeongeumArab<'a> {
    /// The front end as the reading switches stand (jeongeum.rs `MARK_ARAE`, `MARK_AIN`).
    pub fn for_marks(lexicon: &'a ArabicLexicon) -> Self {
        use super::jeongeum::{MARK_AIN, MARK_ARAE, mark};
        JeongeumArab { lexicon, north: mark(MARK_ARAE), south: mark(MARK_AIN) }
    }
}

impl FrontEnd for JeongeumArab<'_> {
    // with both slices off Arabic script is not read, as upstream leaves it
    fn starts(&self, c: char) -> bool {
        (self.north || self.south) && is_letter(c)
    }
    fn continues(&self, c: char) -> bool {
        (self.north || self.south) && (is_letter(c) || is_vmark(c) || matches!(c, TATWEEL | '\u{653}'..='\u{655}'))
    }
    fn writes_jeongeum(&self) -> bool {
        self.north
    }
    fn word(&self, word: &str) -> Vec<Syllable> {
        let roman = self.lexicon.roman(word);
        let ta = key(word).ends_with('ة');
        let syls = if self.south { standard(&roman, ta) } else { cairo(&roman, ta) };
        let syls: Vec<Vec<P>> = syls.into_iter().filter(|s| s.iter().any(|p| p.v)).collect();
        let shown = if self.north { jeongeum_cells(&syls) } else { roman_pieces(&roman, syls.len()) };
        syls.iter()
            .zip(shown)
            .map(|(s, text)| {
                let n = s.iter().position(|p| p.v).unwrap();
                Syllable {
                    text,
                    onset: s[..n].iter().map(|p| segment(&p.s)).collect(),
                    nucleus: segment(&s[n].s),
                    coda: s[n + 1..].iter().map(|p| segment(&p.s)).collect(),
                    ..Default::default()
                }
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(syls: &[Vec<P>]) -> String {
        syls.iter().map(|s| s.iter().map(|p| format!("{}{}", p.s, if p.long { "ː" } else { "" })).collect::<String>()).collect::<Vec<_>>().join(".")
    }
    fn lexicon() -> ArabicLexicon {
        let mut l = ArabicLexicon::default();
        l.load("كتب\tkutub\nالشمس\tal-shams\nمدرسة\tmadrasah\nالله\tallāh\nحبيبي\tḥabībī\nعلم\tʻilm\nالقاهرة\tal-qāhirah\nبيت\tbayt\nشكرا\tshukran\nالقمر\tal-qamar\n");
        l
    }

    #[test]
    fn sounds() {
        assert_eq!(show(&standard("ḥabībī", false)), "ħa.biː.biː");
        assert_eq!(show(&cairo("ḥabībī", false)), "ħæ.biː.bi");
        assert_eq!(show(&standard("al-shams", false)), "ʔaʃ.ʃams");
        assert_eq!(show(&cairo("al-shams", false)), "ʔiʃ.ʃæms");
        assert_eq!(show(&standard("wa-al-qamar", false)), "wal.qɑ.mar");
        assert_eq!(show(&cairo("wa-al-nujūm", false)), "wæn.no.guːm");
        assert_eq!(show(&cairo("al-bayt", false)), "ʔil.beːt");
        assert_eq!(show(&standard("madrasah", true)), "mad.ra.sa");
        assert_eq!(show(&standard("ḥurrīyah", true)), "ħur.rij.ja");
        assert_eq!(show(&standard("ḥubb", false)), "ħub.bə");
        assert_eq!(show(&cairo("ḥubb", false)), "ħobb");
        assert_eq!(show(&standard("allāh", false)), "ʔɑɫ.ɫɑːh");
        assert_eq!(show(&cairo("al-ṣabāḥ", false)), "ʔisˤ.sˤɑ.bæːħ");
    }

    #[test]
    fn words() {
        let l = lexicon();
        // the table, a spelling variant, a particle, the article taken off
        assert_eq!(l.roman("كتب"), "kutub");
        assert_eq!(l.roman("والشمس"), "wa-al-shams");
        assert_eq!(l.roman("للقاهرة"), "lil-qāhirah");
        assert_eq!(l.roman("قاهرة"), "qāhirah");
        assert_eq!(l.roman("شمس"), "shams");
        // vowel marks come before the table
        assert_eq!(l.roman("كُتُب"), "kutub");
        assert_eq!(l.roman("كَتَبَ"), "kataba");
        assert_eq!(l.roman("عَلَم"), "ʻalam");
        assert_eq!(l.roman("الشَّمْس"), "al-shams");
        assert_eq!(l.roman("اللَّهُ"), "allāhu");
        assert_eq!(l.roman("مَدْرَسَةُ"), "madrasatu");
        assert_eq!(l.roman("مَدْرَسَةٌ"), "madrasah");
        assert_eq!(l.roman("شُكْرًا"), "shukran");
        // read from the letters
        assert_eq!(l.roman("مكتب"), "maktab");
        assert_eq!(l.roman("كاتب"), "kātib");
        assert_eq!(l.roman("كرامتي"), "karāmatī");
        assert_eq!(l.roman("استقبال"), "istaqbāl");
        assert_eq!(l.roman("عيون"), "ʻayūn");
        assert_eq!(l.roman("عربية"), "ʻarbīyah");
        assert_eq!(l.roman("أدهم"), "adʹham");
        assert_eq!(l.roman("حُبّ"), "ḥubb");
    }

    /// One line of the reference's answers (claude/jeongeum/arab_sounds.py, the Python the rules were
    /// settled in): "r", a romanization, whether its word ends in ة, the sounds 2 and 1, the 正音 2 and 1
    /// with · between the cells; or "s", an Arabic word, and its reading from the letters.
    fn check(line: &str) -> Result<(), String> {
        let c: Vec<&str> = line.split('\t').collect();
        match c[0] {
            "r" => {
                let (roman, ta) = (c[1], c[2] == "1");
                let (s2, s1) = (standard(roman, ta), cairo(roman, ta));
                let got = [show(&s2), show(&s1), jeongeum_cells(&s2).join("·"), jeongeum_cells(&s1).join("·")];
                if got.iter().map(String::as_str).ne(c[3..7].iter().copied()) {
                    return Err(format!("{roman}: {got:?}, the reference {:?}", &c[3..7]));
                }
            }
            _ => {
                if spell(c[1]) != c[2] {
                    return Err(format!("{}: {}, the reference {}", c[1], spell(c[1]), c[2]));
                }
            }
        }
        Ok(())
    }

    /// The owner's examples (arab.hwp) and decisions of 2026-12-10, and a sample of the table, as the
    /// reference answers them.
    #[test]
    fn reference() {
        let wrong: Vec<String> = include_str!("jeongeum_ar_cases.tsv").lines().filter_map(|l| check(l).err()).collect();
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }

    /// The whole table against the reference, when CHIMERA_AR_CASES names a file of such lines.
    #[test]
    fn reference_whole() {
        let Ok(path) = std::env::var("CHIMERA_AR_CASES") else { return };
        let text = std::fs::read_to_string(path).unwrap();
        let wrong: Vec<String> = text.lines().filter_map(|l| check(l).err()).collect();
        assert!(wrong.is_empty(), "{} of {} differ:\n{}", wrong.len(), text.lines().count(), wrong[..wrong.len().min(25)].join("\n"));
    }

    #[test]
    fn front_end() {
        let l = lexicon();
        let off = JeongeumArab { lexicon: &l, north: false, south: false };
        assert!(!off.starts('ح'));
        // the bottom slice alone: the romanization, the standard reading
        let south = JeongeumArab { lexicon: &l, north: false, south: true };
        let s = south.word("حبيبي");
        assert_eq!(s.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["ḥa", "bī", "bī"]);
        assert_eq!(s[0].onset[0].ipa, "ħ");
        assert_eq!(s[0].nucleus.ipa, "a");
        assert_eq!(south.word("والشمس").iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["wa-al-", "shams"]);
        // the top slice: 正音; alone, the Cairo reading
        let north = JeongeumArab { lexicon: &l, north: true, south: false };
        let s = north.word("حبيبي");
        assert_eq!(s.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["\u{1112}\u{d7c5}\u{11f9}", "비이", "비"]);
        assert_eq!(s[0].nucleus.ipa, "æ");
        let both = JeongeumArab { lexicon: &l, north: true, south: true };
        assert_eq!(both.word("حبيبي")[2].text, "비이");
        // an emphatic is sung as its plain consonant
        assert_eq!(both.word("صباح")[0].onset[0].ipa, "s");
        assert_eq!(south.word("والقمر").iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["wa-al-", "qa", "mar"]);
    }

    /// Through the router: with ⊙ on a syllable carries its 正音 and the word as written; with both
    /// slices off Arabic script is not read.
    #[test]
    fn routed() {
        use crate::phonetics::jeongeum::{MARK_AIN, MARK_ARAE, set_marks};
        use crate::phonetics::mandarin::MandarinLexicon;
        use crate::phonetics::syllables::{Lang, lyrics_in};
        let mut lex = MandarinLexicon::new();
        lex.arabic = lexicon();
        let read = |bits: u8| {
            set_marks(bits);
            let out = lyrics_in("حبيبي بيت", &|_: &str, _: bool| Vec::<Segment>::new(), &lex, Lang::En);
            set_marks(0);
            out
        };
        assert!(read(0).is_empty());
        let s = read(MARK_AIN);
        assert_eq!(s.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["ḥa", "bī", "bī", "bayt"]);
        assert!(s.iter().all(|x| x.jeongeum.is_none()));
        assert!(s[2].word_end && !s[1].word_end);
        let s = read(MARK_ARAE);
        assert_eq!(s.iter().map(|x| x.jeongeum.as_deref().unwrap()).collect::<Vec<_>>(), ["\u{1112}\u{d7c5}\u{11f9}", "비이", "비", "베엩"]);
        assert_eq!(s.iter().map(|x| x.text.as_str()).collect::<String>(), "حبيبيبيت");
        let s = read(MARK_ARAE | MARK_AIN);
        assert_eq!(s[3].jeongeum.as_deref(), Some("바잍"));
    }
}
