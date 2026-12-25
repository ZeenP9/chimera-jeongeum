//! 프랑스어 처리기 (fork): 로마자 가사를 파리 프랑스어로 읽는다 (사용자 지정 2026-12-11 ~ 12).
//!
//! 프랑스어는 글자를 보고 알아보지 않는다. 正音 스위치의 동쪽 (ㅣ) 과 서쪽 (ㅡ) 조각이 함께 켜졌을 때만
//! ([`french_on`]: 화면이 `MARK_FR` 를 보낸다) 로마자 낱말을 모두 프랑스어로 읽고, 그때는 병음보다 먼저 읽는다 (mère, été, où 가 병음으로
//! 잡히지 않게). 화면에는 적은 철자가 그대로 보인다 (원간보). 다른 글자 (한글·한자·가나·아랍 문자) 는 제 처리기가 읽는다.
//!
//! 소리:
//! - 낱말의 소리는 프랑스어 사전 (`public/data/french.txt.gz`: MFA French dictionary v3.0.0, tools/build-french.py)
//!   에서 찾는다. 사전에 없는 낱말 (동사 변화형이 많다) 은 철자 규칙 ([`spell`]) 으로 읽는다.
//! - 모음 열 개는 프랑스어 모음표 (Fr-모음배치도, planner.rs `french_vowel_table`) 의 자세로 낸다: 북쪽 조각이
//!   켜져 있든 아니든 같다. 자음은 다른 언어와 같이 북쪽 조각을 따른다 (꺼지면 원본, 켜지면 정키).
//! - 비모음은 그 몸의 Fr-모음배치도 구강 모음에 원본의 틸데 처리 (연구개 0.3 cm²): an en = a, in ain un = ɛ (원본 ɛ),
//!   on = ɔ (사용자 지정 2026-12-12; 전에는 正音 프랑스어용 정키 ɒ ɛ ɔ). female 의 an 은 전처럼 연구개를 더 열고 입술을 둥글린다.
//! - schwa (je, le, petit 의 e) 는 ㅢ: ɵ 에서 ø̞ 로 미끄러지는 한 모음 (planner.rs `expand` 의 "ɵø̞").
//! - p t k 는 숨 없이 낸다.
//!
//! 낱말 잇기 (구두점이 끼지 않은 낱말 사이):
//! - 리에종은 french_liaison.rs 가 정한다 (파리 사람의 허용 목록). 살아난 자음은 뒤 낱말의 첫소리가 된다.
//!   n 으로 이을 때 bon ancien plein moyen 은 비모음이 풀리고 (bon appétit [bɔ.na.pe.ti]), ʁ 로 이을 때
//!   premier dernier 의 e 는 ɛ 가 된다. 살아난 자음과 같은 끝소리는 그 자음이 대신한다 (dix [dis] + z → [di.z]).
//! - 앙셰느망: 앞 낱말의 끝 자음은 모음으로 시작하는 뒤 낱말의 첫소리로 넘어간다 (il arrive [i.la.ʁiv]).
//!   h aspiré 앞에서는 넘어가지 않는다.
//! - 모음 없이 붙은 앞머리 (n'sais 의 n) 는 앞 낱말이 모음으로 끝나면 그 음절의 받침이 된다 (je n'sais [ʒən.sɛ]).
//!
//! 화면: 북쪽 조각이 꺼져 있으면 적은 철자 (원간보), 켜져 있으면 正音 (정간보, french_jeongeum.rs).
//!
//! 음표 하나에 음절 하나: 음절 수는 사전의 소리를 따른다. 사전은 말할 때의 꼴이라 낱말 끝의 e 는 자음+l/r 뒤
//! (autre [o.tʁə]) 에서만 음절이 된다.

use super::french_jeongeum::End;
use super::french_liaison::{self, Unit};
use super::syllables::FrontEnd;
use super::{Segment, Syllable};
use std::cell::{Cell, RefCell};
use std::collections::HashMap;

/// 프랑스어 사전: 낱말 → 소리 (사전의 음소 기호를 빈칸으로 나눈 것).
#[derive(Default)]
pub struct FrenchLexicon {
    words: HashMap<String, Box<str>>,
}

impl FrenchLexicon {
    /// 줄마다 "regrette<TAB>ʁ ə ɡ ʁ ɛ t" (tools/build-french.py).
    pub fn load(&mut self, text: &str) {
        for line in text.lines() {
            if let Some((w, p)) = line.split_once('\t') {
                self.words.insert(w.to_string(), p.into());
            }
        }
    }
    pub fn is_loaded(&self) -> bool {
        !self.words.is_empty()
    }
    /// 사전에 있는 낱말인가 (正音 키보드가 영어와 가를 때, jeongeum_text.rs)
    pub fn knows(&self, word: &str) -> bool {
        self.words.contains_key(word)
    }
    fn get(&self, word: &str) -> Option<Vec<String>> {
        self.words.get(word).map(|p| p.split(' ').map(str::to_string).collect())
    }
}

/// 동쪽 (ㅣ) 과 서쪽 (ㅡ) 조각이 함께 켜져 있다 (`MARK_FR`): 로마자 가사는 프랑스어.
pub fn french_on() -> bool {
    use super::jeongeum::{MARK_FR, mark};
    mark(MARK_FR)
}

/// 프랑스어 낱말에 쓰이는 글자 (로마자와 그 악센트 글자, œ æ).
pub fn is_french_letter(c: char) -> bool {
    c.is_alphabetic() && (c as u32) < 0x250
}

const SCHWA: &str = "ɵø\u{31e}";
const SPELL_VOWELS: &str = "aàâäeéèêëiîïoôöuùûüyœæ";

/// 음절로 나누기 전의 소리 하나.
#[derive(Clone)]
struct Sound {
    seg: Segment,
    vowel: bool,
}

fn vowel(ipa: &str, nasal: bool) -> Sound {
    Sound { seg: Segment { nasalized: nasal.then_some(true), ..Segment::new(ipa) }, vowel: true }
}

fn consonant(ipa: &str) -> Segment {
    // 프랑스어의 p t k 는 숨이 없다
    Segment { aspirated: matches!(ipa, "p" | "t" | "k").then_some(false), ..Segment::new(ipa) }
}

fn is_dict_vowel(p: &str) -> bool {
    matches!(p, "a" | "ɑ" | "ɑ\u{303}" | "e" | "ɛ" | "ɛ\u{303}" | "œ\u{303}" | "ə" | "i" | "o" | "ɔ" | "ɔ\u{303}" | "u" | "y" | "ø" | "œ")
}

/// 사전의 음소 → 엔진의 소리. 사전은 앞모음 앞의 k g l n m 을 구개음 기호 (c ɟ ʎ ɲ mʲ) 로 적는다:
/// c ɟ 는 소리로는 k g 이고 正音 표기에서만 가른다 (`written_palatal`: 끼 기). i 앞에서는 그 자음 그대로, 다른 모음 앞의 ʎ mʲ 는 자음 + j (lieu [ljø], premier [pʁəmje]).
fn sounds(phones: &[String]) -> Vec<Sound> {
    let mut pending: Vec<Sound> = Vec::new();
    for (i, p) in phones.iter().enumerate() {
        let next = phones.get(i + 1).map(String::as_str);
        let before_i = next == Some("i");
        let glide = next.is_some_and(is_dict_vowel) && !before_i;
        let v = match p.as_str() {
            "i" => Some(vowel("iᶠ", false)),
            "e" => Some(vowel("eᶠ", false)),
            "ɛ" => Some(vowel("ɛᶠ", false)),
            "a" | "ɑ" => Some(vowel("aᶠ", false)),
            "ɔ" => Some(vowel("ɔᶠ", false)),
            "o" => Some(vowel("oᶠ", false)),
            "u" => Some(vowel("uᶠ", false)),
            "y" => Some(vowel("yᶠ", false)),
            "ø" => Some(vowel("øᶠ", false)),
            "œ" => Some(vowel("œᶠ", false)),
            "ə" => Some(vowel(SCHWA, false)),
            // 비모음: 그 몸의 Fr-모음배치도 구강 모음 (ɑ̃ 은 a, ɛ̃ 은 ɛ, ɔ̃ 은 ɔ) 에 원본의 틸데 처리 (연구개 열림)
            // (사용자 지정 2026-12-12; 키 이름 ɒᶠ ɛᶠⁿ ɔᶠⁿ 는 正音 표기와 리에종의 비음 풀기가 알아보는 이름으로 남김)
            "ɑ\u{303}" => Some(vowel("ɒᶠ", true)),
            "ɛ\u{303}" => Some(vowel("ɛᶠⁿ", true)),
            "œ\u{303}" => Some(vowel("œᶠⁿ", true)),
            "ɔ\u{303}" => Some(vowel("ɔᶠⁿ", true)),
            _ => None,
        };
        if let Some(v) = v {
            pending.push(v);
            continue;
        }
        match p.as_str() {
            "c" => pending.push(Sound { seg: Segment { written_palatal: true, ..consonant("k") }, vowel: false }),
            "ɟ" => pending.push(Sound { seg: Segment { written_palatal: true, ..consonant("g") }, vowel: false }),
            "ɡ" | "g" => pending.push(Sound { seg: consonant("g"), vowel: false }),
            "ʎ" | "mʲ" => {
                pending.push(Sound { seg: consonant(if p == "ʎ" { "l" } else { "m" }), vowel: false });
                if glide {
                    pending.push(Sound { seg: consonant("j"), vowel: false });
                }
            }
            "ɲ" => pending.push(Sound { seg: consonant(if before_i { "n" } else { "ɲ" }), vowel: false }),
            "ts" => {
                pending.push(Sound { seg: consonant("t"), vowel: false });
                pending.push(Sound { seg: consonant("s"), vowel: false });
            }
            "p" | "b" | "t" | "d" | "k" | "f" | "v" | "s" | "z" | "ʃ" | "ʒ" | "m" | "n" | "l" | "ʁ" | "j" | "w" | "ɥ" | "ŋ" | "tʃ" | "dʒ" | "ʔ" => {
                pending.push(Sound { seg: consonant(p), vowel: false })
            }
            _ => {}
        }
    }
    pending
}

/// 음절 첫소리가 될 수 있는 자음 무리: 자음 하나, 자음 + 반모음 (j w ɥ), 막힘소리·f v + l ʁ (+ 반모음).
fn legal_onset(c: &[&str]) -> bool {
    let glide = |s: &str| matches!(s, "j" | "w" | "ɥ");
    let liquid = |s: &str| matches!(s, "l" | "ʁ");
    let obstruent = |s: &str| matches!(s, "p" | "b" | "t" | "d" | "k" | "g" | "f" | "v");
    match c {
        [] | [_] => true,
        [a, b] => (glide(b) && !glide(a)) || (obstruent(a) && liquid(b) && !matches!((*a, *b), ("t", "l") | ("d", "l"))),
        [a, b, g] => glide(g) && obstruent(a) && liquid(b),
        _ => false,
    }
}

/// 한 낱말의 소리 → 음절. 모음 사이의 자음은 첫소리가 될 수 있는 가장 긴 뒤쪽 무리가 뒤 음절로 간다.
/// 낱말 첫머리의 자음은 모두 첫 음절의 첫소리, 끝의 자음은 모두 마지막 음절의 받침.
fn syllabify(sounds: &[Sound]) -> Vec<Syllable> {
    let at: Vec<usize> = sounds.iter().enumerate().filter(|(_, s)| s.vowel).map(|(i, _)| i).collect();
    let mut out = Vec::new();
    let mut start = 0;
    for (n, &v) in at.iter().enumerate() {
        let mut end = sounds.len();
        if let Some(&next) = at.get(n + 1) {
            let between: Vec<&str> = sounds[v + 1..next].iter().map(|s| s.seg.ipa.as_str()).collect();
            let k = (0..=between.len().min(3)).rev().find(|&k| legal_onset(&between[between.len() - k..])).unwrap_or(0);
            end = next - k;
        }
        let nucleus = sounds[v].seg.clone();
        let closing = (nucleus.ipa == SCHWA).then_some(1.0);
        out.push(Syllable {
            onset: sounds[start..v].iter().map(|s| s.seg.clone()).collect(),
            nucleus,
            coda: sounds[v + 1..end].iter().map(|s| s.seg.clone()).collect(),
            closing,
            ..Default::default()
        });
        start = end;
    }
    out
}

/// 적은 낱말을 음절 수만큼 나눈다 (화면에 보일 글자). 모음 글자 무리마다 한 조각이고, 남는 모음 글자 (소리 없는 e)
/// 는 마지막 조각에 붙는다. 모음 글자 무리가 모자라면 낱말을 첫 칸에 두고 나머지는 이어 부르는 표시 (~).
fn split_spelling(word: &str, n: usize) -> Vec<String> {
    if n <= 1 {
        return vec![word.to_string()];
    }
    let w: Vec<char> = word.chars().collect();
    let is_v = |c: char| SPELL_VOWELS.contains(c.to_lowercase().next().unwrap_or(c));
    // 모음 글자 무리의 시작 자리
    let mut groups: Vec<usize> = Vec::new();
    for i in 0..w.len() {
        // qu gu 의 u 는 자음 글자의 일부
        let silent_u = w[i].eq_ignore_ascii_case(&'u') && i > 0 && matches!(w[i - 1].to_ascii_lowercase(), 'q' | 'g') && w.get(i + 1).is_some_and(|c| is_v(*c));
        if is_v(w[i]) && !silent_u && (i == 0 || !is_v(w[i - 1]) || matches!(w[i], 'ë' | 'ï' | 'ü' | 'Ë' | 'Ï' | 'Ü') || (w[i - 1].eq_ignore_ascii_case(&'u') && i > 1 && matches!(w[i - 2].to_ascii_lowercase(), 'q' | 'g'))) {
            groups.push(i);
        }
    }
    if groups.len() < n {
        let mut out = vec![word.to_string()];
        out.extend(std::iter::repeat_n("~".to_string(), n - 1));
        return out;
    }
    // 조각의 경계: 다음 모음 무리 앞의 자음 글자 하나 (ch ph th gn qu gu, 자음 + l r 은 둘) 부터 뒤 조각
    let mut cuts = vec![0];
    for &g in &groups[1..n] {
        let mut cut = g;
        let prev_vowel_end = (0..g).rev().find(|&i| is_v(w[i])).map_or(0, |i| i + 1);
        if g > prev_vowel_end {
            cut = g - 1;
            if cut > prev_vowel_end {
                let pair: String = w[cut - 1..=cut].iter().collect::<String>().to_lowercase();
                let cluster = matches!(pair.as_str(), "ch" | "ph" | "th" | "gn" | "qu" | "gu")
                    || (matches!(w[cut].to_ascii_lowercase(), 'l' | 'r') && "bcdfgkptv".contains(w[cut - 1].to_ascii_lowercase()));
                if cluster {
                    cut -= 1;
                }
            }
        }
        cuts.push(cut);
    }
    cuts.push(w.len());
    cuts.windows(2).map(|c| w[c[0]..c[1]].iter().collect()).collect()
}

/// 사전에 없는 낱말을 철자 규칙으로 읽는다 (사전의 음소 기호로). 동사 변화형 (-ais -ait -aient -ez -er -ons
/// -ent) 과 규칙적인 철자를 읽는 정도이고, 불규칙한 낱말은 사전의 몫이다.
pub fn spell(word: &str) -> Vec<String> {
    let w: Vec<char> = word.to_lowercase().chars().filter(|c| c.is_alphabetic()).collect();
    let is_v = |c: char| SPELL_VOWELS.contains(c);
    let s: String = w.iter().collect();
    let mut n = w.len();
    // 소리 없는 끝, 또는 통째로 읽는 끝
    let mut tail: Vec<&str> = Vec::new();
    let vowels = w.iter().filter(|c| is_v(**c)).count();
    if vowels >= 2 {
        if s.ends_with("aient") {
            (n, tail) = (n - 5, vec!["ɛ"]);
        } else if s.ends_with("ais") || s.ends_with("ait") {
            (n, tail) = (n - 3, vec!["ɛ"]);
        } else if s.ends_with("ment") || s.ends_with("ments") {
            (n, tail) = (s.rfind("ment").map_or(n, |b| s[..b].chars().count()), vec!["m", "ɑ\u{303}"]);
        } else if s.ends_with("ent") {
            n -= 3;
        } else if s.ends_with("er") || s.ends_with("ez") {
            (n, tail) = (n - 2, vec!["e"]);
        } else if s.ends_with("et") {
            (n, tail) = (n - 2, vec!["ɛ"]);
        } else if s.ends_with("ons") {
            (n, tail) = (n - 3, vec!["ɔ\u{303}"]);
        } else if s.ends_with("es") {
            n -= 2;
        } else {
            for _ in 0..2 {
                if n > 1 && "sxztdp".contains(w[n - 1]) {
                    n -= 1;
                }
            }
            if n > 1 && w[n - 1] == 'e' {
                n -= 1;
            }
        }
    } else {
        // 모음 글자가 하나인 낱말: 끝의 s x z t d p 는 소리가 없다 (ils, pas, nez, trop)
        for _ in 0..2 {
            if n > 2 && "sxztdp".contains(w[n - 1]) {
                n -= 1;
            }
        }
        // 소리 없는 끝 자음 앞의 e 는 schwa 가 아니라 [e]: les des mes tes ses ces, chez nez, et
        // (사전을 받기 전에만 쓰이는 규칙; 사전은 les 를 [le] 로 적는다). est, es 는 [ɛ]
        match s.as_str() {
            "est" | "es" => return vec!["ɛ".to_string()],
            "et" => return vec!["e".to_string()],
            _ => {}
        }
        if n < w.len() && w[n - 1] == 'e' {
            (n, tail) = (n - 1, vec!["e"]);
        }
    }
    let full = w.clone();
    let w = &w[..n];
    // 떼어 낸 끝 (-ez -er -es -e -ent) 도 앞 글자 c g 의 소리를 정한다 (avancez [s], mangent [ʒ])
    let soft = |i: usize| matches!(full.get(i + 1), Some('e' | 'é' | 'è' | 'ê' | 'i' | 'î' | 'y'));
    let at = |i: usize| w.get(i).copied().unwrap_or(' ');
    let mut out: Vec<&str> = Vec::new();
    let mut i = 0;
    while i < w.len() {
        let (c, c1, c2) = (w[i], at(i + 1), at(i + 2));
        let rest: String = w[i..].iter().collect();
        // 비모음: 모음 글자 + n m, 그 뒤가 낱말 끝이거나 (n m h 가 아닌) 자음
        let nasal_after = |k: usize| matches!(at(i + k), 'n' | 'm') && !is_v(at(i + k + 1)) && !matches!(at(i + k + 1), 'n' | 'm' | 'h');
        let prev_v = i > 0 && is_v(w[i - 1]);
        let ends = |k: usize| i + k >= w.len();
        let (len, ph): (usize, &[&str]) = if rest.starts_with("aill") || (rest.starts_with("ail") && ends(3)) {
            // 모음 + il(l): 모음 + j (travail, soleil, feuille, grenouille)
            (if rest.starts_with("aill") { 4 } else { 3 }, &["a", "j"])
        } else if rest.starts_with("eill") || (rest.starts_with("eil") && ends(3)) {
            (if rest.starts_with("eill") { 4 } else { 3 }, &["ɛ", "j"])
        } else if rest.starts_with("euill") || (rest.starts_with("euil") && ends(4)) || (rest.starts_with("ueil") && (ends(4) || rest.starts_with("ueill"))) {
            (rest.chars().take_while(|c| "euil".contains(*c)).count(), &["œ", "j"])
        } else if rest.starts_with("ouill") {
            (5, &["u", "j"])
        } else if rest.starts_with("eau") {
            (3, &["o"])
        } else if rest.starts_with("oin") && nasal_after(2) {
            (3, &["w", "ɛ\u{303}"])
        } else if rest.starts_with("ien") && nasal_after(2) {
            (3, &["j", "ɛ\u{303}"])
        } else if (rest.starts_with("ain") || rest.starts_with("ein") || rest.starts_with("aim")) && nasal_after(2) {
            (3, &["ɛ\u{303}"])
        } else if rest.starts_with("tion") && !(i > 0 && w[i - 1] == 's') {
            (4, &["s", "j", "ɔ\u{303}"])
        } else if rest.starts_with("œu") || rest.starts_with("oeu") {
            (rest.chars().take_while(|c| "œoeu".contains(*c)).count().min(3), &["œ"])
        } else if rest.starts_with("ou") || rest.starts_with("où") || rest.starts_with("oû") {
            (2, &["u"])
        } else if rest.starts_with("oi") || rest.starts_with("oî") || rest.starts_with("oy") {
            (if c1 == 'y' { 1 } else { 2 }, &["w", "a"])
        } else if rest.starts_with("au") {
            (2, &["o"])
        } else if rest.starts_with("ai") || rest.starts_with("aî") || rest.starts_with("ei") {
            (2, &["ɛ"])
        } else if rest.starts_with("eu") {
            (2, if i + 2 >= w.len() { &["ø"] } else { &["œ"] })
        } else if matches!(c, 'a' | 'e') && nasal_after(1) {
            (2, &["ɑ\u{303}"])
        } else if matches!(c, 'i' | 'y' | 'u') && nasal_after(1) && !prev_v {
            (2, &["ɛ\u{303}"])
        } else if c == 'o' && nasal_after(1) {
            (2, &["ɔ\u{303}"])
        } else if rest.starts_with("ch") {
            (2, &["ʃ"])
        } else if rest.starts_with("ph") {
            (2, &["f"])
        } else if rest.starts_with("th") {
            (2, &["t"])
        } else if rest.starts_with("gn") {
            (2, &["ɲ"])
        } else if rest.starts_with("qu") {
            (2, &["k"])
        } else if c == 'g' && c1 == 'u' && matches!(c2, 'e' | 'é' | 'è' | 'ê' | 'i' | 'y') {
            (2, &["ɡ"])
        } else if c == 'g' && c1 == 'e' && matches!(c2, 'a' | 'o' | 'u') {
            (2, &["ʒ"])
        } else if rest.starts_with("ill") && prev_v {
            (3, &["j"])
        } else if rest.starts_with("ill") && i > 0 {
            (3, &["i", "j"])
        } else if rest.starts_with("il") && prev_v && i + 2 >= w.len() {
            (2, &["j"])
        } else if c == c1 && !is_v(c) {
            (2, match c {
                's' => &["s"],
                'c' if matches!(c2, 'e' | 'é' | 'è' | 'i' | 'y') => &["k", "s"],
                'c' => &["k"],
                'g' => &["ɡ"],
                'r' => &["ʁ"],
                'l' => &["l"],
                'm' => &["m"],
                'n' => &["n"],
                'p' => &["p"],
                't' => &["t"],
                'f' => &["f"],
                'b' => &["b"],
                'd' => &["d"],
                'z' => &["z"],
                _ => &[],
            })
        } else {
            (1, match c {
                'a' | 'à' | 'â' | 'ä' | 'æ' => &["a"],
                'é' => &["e"],
                'è' | 'ê' | 'ë' => &["ɛ"],
                // e: 자음 둘 앞이나 낱말 끝 자음 앞에서는 ɛ, 그 밖에는 schwa
                'e' if !is_v(c1) && c1 != ' ' && (!is_v(c2) || c1 == 'x') => &["ɛ"],
                'e' => &["ə"],
                'i' | 'î' | 'ï' | 'y' if is_v(c1) && i > 0 && !prev_v => &["j"],
                'y' if prev_v && is_v(c1) => &["j"],
                'i' | 'î' | 'ï' | 'y' => &["i"],
                'ô' => &["o"],
                'o' | 'ö' if c1 == ' ' || (c1 == 's' && is_v(c2)) => &["o"],
                'o' | 'ö' => &["ɔ"],
                'u' | 'û' | 'ü' | 'ù' if is_v(c1) && c1 != 'e' && i > 0 => &["ɥ"],
                'u' | 'û' | 'ü' | 'ù' => &["y"],
                'œ' => &["œ"],
                'b' => &["b"],
                'c' if soft(i) => &["s"],
                'c' | 'k' | 'q' => &["k"],
                'ç' => &["s"],
                'd' => &["d"],
                'f' => &["f"],
                'g' if soft(i) => &["ʒ"],
                'g' => &["ɡ"],
                'j' => &["ʒ"],
                'l' => &["l"],
                'm' => &["m"],
                'n' => &["n"],
                'p' => &["p"],
                'r' => &["ʁ"],
                's' if prev_v && is_v(c1) => &["z"],
                's' => &["s"],
                't' => &["t"],
                'v' => &["v"],
                'w' => &["w"],
                'x' if i > 0 && w[i - 1] == 'e' && is_v(c1) => &["ɡ", "z"],
                'x' => &["k", "s"],
                'z' => &["z"],
                _ => &[], // h, 그 밖의 글자
            })
        };
        out.extend_from_slice(ph);
        i += len.max(1);
    }
    out.extend(tail);
    out.into_iter().map(str::to_string).collect()
}

/// un um eun 으로 적은 비모음은 [œ̃] (사용자 지정 2026-12-12; french.hwpx 글자표 [œ̃] ᅟᆟᇰ). 사전 (MFA) 은 파리처럼
/// brin 과 brun 을 같게 [ɛ̃] 으로만 적으므로, 낱말의 비모음 철자를 차례로 찾아 사전의 비모음과 하나씩 맞추고 u eu 로
/// 적은 자리의 [ɛ̃] 만 [œ̃] 으로 바꾼다 (lundi parfum brun chacun emprunt). 수가 맞지 않으면 (album [albɔm], rhum)
/// 사전 그대로.
fn un_nasal(word: &str, mut phones: Vec<String>) -> Vec<String> {
    let w: Vec<char> = word.to_lowercase().chars().collect();
    let is_v = |c: char| SPELL_VOWELS.contains(c);
    let mut runs: Vec<bool> = Vec::new(); // 비모음 철자마다: u eu 인가
    let mut i = 0;
    while i < w.len() {
        if is_v(w[i]) {
            let start = i;
            while i < w.len() && is_v(w[i]) {
                i += 1;
            }
            let nasal = i < w.len() && matches!(w[i], 'n' | 'm') && w.get(i + 1).is_none_or(|c| !is_v(*c) && !matches!(c, 'n' | 'm' | 'h'));
            if nasal {
                let run: String = w[start..i].iter().collect();
                // qu 의 u 는 자음 글자: quand 의 모음은 a
                let run = if start > 0 && w[start - 1] == 'q' { run[1..].to_string() } else { run };
                runs.push(run == "u" || run == "eu");
            }
        } else {
            i += 1;
        }
    }
    let nasal_phones: Vec<usize> = (0..phones.len()).filter(|&k| phones[k].ends_with('\u{303}')).collect();
    if runs.len() == nasal_phones.len() {
        for (is_un, k) in runs.into_iter().zip(nasal_phones) {
            if is_un && phones[k] == "ɛ\u{303}" {
                phones[k] = "œ\u{303}".to_string();
                // 앞의 [c] [ɟ] 는 [ɛ̃] 앞이라 적힌 것이다: [œ̃] 앞에서는 k g (qu'un ᄁᆟᇰ, aucun 오ᄁᆟᇰ)
                match k.checked_sub(1).map(|j| phones[j].as_str()) {
                    Some("c") => phones[k - 1] = "k".to_string(),
                    Some("ɟ") => phones[k - 1] = "ɡ".to_string(),
                    _ => {}
                }
            }
        }
    }
    phones
}

/// 귀로 들은 소리가 사전과 다른 낱말: (낱말, 사전 기호로 적은 소리).
const HEARD_SOUND: &[(&str, &str)] = &[("hélène", "ʔ i l ɛ n")];

/// 사전에 없는 낱말의 k g 를 사전처럼 적는다: [i] [e] [ɛ] [ɛ̃] 앞은 [c] [ɟ] (사전의 qu'il [cil], qu'elle [cɛl] 처럼 qu'est 도 [cɛ]).
fn like_dict(mut phones: Vec<String>) -> Vec<String> {
    for i in 1..phones.len() {
        if matches!(phones[i].as_str(), "i" | "e" | "ɛ" | "ɛ\u{303}") {
            match phones[i - 1].as_str() {
                "k" => phones[i - 1] = "c".into(),
                "ɡ" | "g" => phones[i - 1] = "ɟ".into(),
                _ => {}
            }
        }
    }
    phones
}

/// 모음 앞에서 줄어든 앞머리 (l' qu' …) 의 자음.
fn head_phones(head: &str) -> Vec<String> {
    let p: &[&str] = match head.trim_end_matches('\'') {
        "l" => &["l"],
        "d" => &["d"],
        "j" => &["ʒ"],
        "n" => &["n"],
        "m" => &["m"],
        "t" => &["t"],
        "s" | "c" | "ç" => &["s"],
        "qu" => &["k"],
        _ => return spell(head).into_iter().filter(|p| !is_dict_vowel(p)).collect(),
    };
    p.iter().map(|s| s.to_string()).collect()
}

/// 앞 낱말의 마지막 음절과, 그 낱말 뒤의 리에종.
#[derive(Clone)]
struct Left {
    syllable: Syllable,
    link: Option<&'static str>,
    denasal: bool,
}

/// 프랑스어 처리기. 가사 전체의 리에종을 먼저 읽어 두고 ([`french_liaison::read`]), 낱말을 받을 때마다 차례로 쓴다.
pub struct French<'a> {
    lex: &'a FrenchLexicon,
    units: Vec<Unit>,
    at: Cell<usize>,
    /// 구절 안에서 바로 앞 낱말의 마지막 음절
    last: RefCell<Option<Left>>,
    /// 뒤 낱말을 읽으며 고친 앞 낱말의 마지막 음절: `leans_on` 이 제자리에 넣는다
    fix: RefCell<Option<Syllable>>,
    /// 앞 낱말이 리에종으로 이 낱말과 이어졌다 (`leans_on` 이 앞 낱말의 正音을 다시 적을 때 쓴다)
    linked: Cell<bool>,
    /// 모음 없는 조각 (따로 적은 l', a-t-il 의 t) 의 자음: 다음 조각의 첫소리가 된다
    lead: RefCell<Vec<Segment>>,
}

impl<'a> French<'a> {
    pub fn for_lyrics(text: &str, lex: &'a FrenchLexicon) -> French<'a> {
        French { lex, units: french_liaison::read(text), at: Cell::new(0), last: RefCell::new(None), fix: RefCell::new(None), linked: Cell::new(false), lead: RefCell::new(Vec::new()) }
    }

    /// 낱말 (조각) 의 소리: 사전, œ 로 고쳐 적은 꼴, 앞머리를 뗀 꼴, 철자 규칙의 순서.
    fn phones(&self, word: &str) -> Vec<String> {
        un_nasal(word, self.dict_phones(word))
    }

    /// 사전 (과 그 앞의 예외), 없으면 철자 규칙의 소리.
    fn dict_phones(&self, word: &str) -> Vec<String> {
        // 귀로 들은 소리가 사전과 다른 낱말 (사용자 지정 2026-12-12): Hélène 은 [e.lɛn] 이 아니라 첫 음절에 강세가
        // 실린 [ʔi.lɛn] (正音 ᅙᅵᆯ렌). 노래에서는 음표마다 강세가 같으므로, 강세는 성문 파열의 첫소리로 낸다
        if let Some((_, p)) = HEARD_SOUND.iter().find(|(w, _)| *w == word) {
            return p.split(' ').map(str::to_string).collect();
        }
        // 사전은 le me 를 [lø mø] 로 적는다: 다른 접어 (je te se ce de ne que) 처럼 schwa 로
        match word {
            "le" => return vec!["l".into(), "ə".into()],
            "me" => return vec!["m".into(), "ə".into()],
            _ => {}
        }
        // oe 로 적은 낱말은 œ 꼴을 먼저 (사전의 coeur 는 [kɔœʁ] 로 잘못 적혀 있고 cœur 는 [kœʁ])
        let ligature = word.replace("oe", "œ").replace("ae", "æ");
        if ligature != word && let Some(p) = self.lex.get(&ligature) {
            return p;
        }
        // 사전의 bouquets 는 [bukt] 로 잘못 적혀 있다: 단수 bouquet [bucɛ] 와 같이 (사용자 지정 2026-12-25)
        let word = if word == "bouquets" { "bouquet" } else { word };
        if let Some(p) = self.silent_plural(word).or_else(|| self.lex.get(word)) {
            return p;
        }
        if let Some(k) = word.rfind('\'') {
            let (head, rest) = word.split_at(k + 1);
            let mut p = self.lex.get(head).unwrap_or_else(|| head_phones(head));
            if !rest.is_empty() {
                let tail = self.phones(rest);
                // 앞머리의 자음과 뒤 낱말의 첫 모음만: 뒤 낱말 안은 사전이 적은 대로
                if let (Some(k), Some(v)) = (p.pop(), tail.first()) {
                    p.extend(like_dict(vec![k, v.clone()]).into_iter().take(1));
                }
                p.extend(tail);
            }
            return p;
        }
        like_dict(spell(word))
    }

    /// 사전이 단수에는 적지 않고 복수에만 적은 끝소리 [k] [t] [ɡ] [l] (banc [bɑ̃] / bancs [bɑ̃k], lait [lɛ] / laits [lɛt]) 는 사전의
    /// 잘못이다: 복수 -s 는 소리가 없어 단수와 같다. 그런 복수면 단수의 소리 (사용자 지정 2026-12-25). 32낱말. 단수가 모음이나 r 로
    /// 끝나야 한다 (bourg / bourgs; reconnaissables 는 다른 잘못이라 아니다)
    fn silent_plural(&self, word: &str) -> Option<Vec<String>> {
        let (one, many) = (self.lex.get(word.strip_suffix('s')?)?, self.lex.get(word)?);
        let extra = many.split_last().is_some_and(|(k, rest)| matches!(k.as_str(), "k" | "c" | "t" | "ɡ" | "ɟ" | "l") && rest == one);
        (extra && one.last().is_some_and(|p| is_dict_vowel(p) || p == "ʁ")).then_some(one)
    }

    /// 이 낱말 끝에서 노래로 부를 수 있는 e muet 음절 (사용자 지정 2026-12-13, 작시법의 e caduc 규칙): 적힌 끝이
    /// -e -es 또는 소리 없는 동사 -ent 이고, 그 앞이 자음 소리 (낱말의 마지막 소리가 자음) 이며, 바로 뒤 낱말이 같은 줄에서
    /// 자음 (h aspiré 포함) 으로 시작할 때. 모음 앞에서는 앙셰느망으로 사라지고 줄 끝은 셈하지 않는다. 이미 schwa
    /// 음절로 읽은 낱말 (autre 의 -tre, le je) 은 넣지 않는다. 낱말의 마지막 받침이 그 음절의 첫소리가 된다.
    fn mute_e(&self, word: &str, syls: &[Syllable]) -> Option<Syllable> {
        let lower = word.to_lowercase();
        let last = syls.last()?;
        let c = last.coda.last()?;
        if last.nucleus.ipa == SCHWA || matches!(c.ipa.as_str(), "j" | "w" | "ɥ") {
            return None;
        }
        let w: Vec<char> = lower.chars().collect();
        // 소리 없는 동사 -ent (chantent [ʃɑ̃t]): 받침이 있으면 (seulement [sœl.mɑ̃] 은 받침이 없어 위에서 걸렀다)
        let ending = if lower.ends_with("ent") {
            3
        } else if lower.ends_with("es") {
            2
        } else if lower.ends_with('e') {
            1
        } else {
            return None;
        };
        // 끝 e 앞의 글자: 자음 글자 (qu gu 의 u 도 자음 글자의 일부)
        let before = w.len().checked_sub(ending + 1).map(|i| (i, w[i]))?;
        let consonant_letter = !SPELL_VOWELS.contains(before.1) || (before.1 == 'u' && before.0 > 0 && matches!(w[before.0 - 1], 'q' | 'g'));
        if !consonant_letter {
            return None;
        }
        // 뒤 낱말: 같은 줄 (구두점·줄바꿈 없이), 자음 소리로 시작
        let here = self.at.get().checked_sub(1).and_then(|i| self.units.get(i))?;
        if here.pause || here.joined {
            return None;
        }
        let next = self.units.get(self.at.get())?;
        if french_liaison::takes_liaison(&next.word) {
            return None;
        }
        // 화면에 보일 글자: 낱말 끝의 자음 글자 무리 + e (comme → me)
        let nasal = last.nucleus.ipa.ends_with('ⁿ') || last.nucleus.ipa == "ɒᶠ";
        let mut k = w.len() - ending;
        while k > 0 && !SPELL_VOWELS.contains(w[k - 1]) && !(nasal && matches!(w[k - 1], 'n' | 'm') && k >= 2 && SPELL_VOWELS.contains(w[k - 2])) {
            k -= 1;
        }
        // qu gu 의 u 도 (langue → gue)
        if k >= 2 && w[k - 1] == 'u' && matches!(w[k - 2], 'q' | 'g') {
            k -= 2;
        }
        let text: String = word.chars().skip(k).collect();
        // 첫소리: 받침 끝에서 첫소리가 될 수 있는 가장 긴 무리 (chambre [ʃɑ̃.bʁə], reste [ʁɛs.tə])
        let n = (1..=last.coda.len().min(2)).rev().find(|&k| legal_onset(&last.coda[last.coda.len() - k..].iter().map(|x| x.ipa.as_str()).collect::<Vec<_>>())).unwrap_or(1);
        let onset: Vec<Segment> = last.coda[last.coda.len() - n..].to_vec();
        let mut e = Syllable { text, onset, nucleus: Segment::new(SCHWA), closing: Some(1.0), ..Default::default() };
        // 正音: e 를 부를 때의 낱말 전체를 다시 적는다 (뒤 음절이 자음으로 시작하는 s 는 스, r 은 앞 음절의 받침 ㅎ).
        // 받침 하나가 넘어간 앞 음절은 표기를 그대로 둔다 (comme ᄁᆟᆷ믜, 사용자 지정 2026-12-13)
        let mut sung: Vec<Syllable> = syls.to_vec();
        if let Some(h) = sung.last_mut() {
            h.coda.truncate(h.coda.len() - n);
        }
        sung.push(e.clone());
        super::french_jeongeum::spell_word_end(word, &mut sung, End { sung_e: true, ..Default::default() });
        e.jeongeum = sung.last().and_then(|x| x.jeongeum.clone());
        // 받침으로 적히지 않은 자음 (자음 무리의 끝, 비모음 뒤의 ㅡ 블록) 이 넘어가면 앞 음절을 다시 적는다
        if last.coda.len() > n || n > 1 || nasal {
            e.mute_host = sung.get(sung.len() - 2).and_then(|x| x.jeongeum.clone());
        }
        Some(e)
    }

    /// 이 조각의 리에종 판정: 미리 읽어 둔 차례에서 같은 낱말을 찾는다.
    fn unit(&self, part: &str) -> Unit {
        let want = part.to_lowercase();
        let from = self.at.get();
        for i in from..self.units.len().min(from + 8) {
            if self.units[i].word.to_lowercase().replace(['\u{2019}', '\u{02bc}'], "'") == want {
                self.at.set(i + 1);
                return self.units[i].clone();
            }
        }
        Unit { word: part.to_string(), joined: false, link: None, denasal: false, pause: true }
    }
}

/// 앞 음절 `l` 과 뒤 낱말의 첫 음절 `r` 을 잇는다: 리에종, 앙셰느망, 음절 첫소리가 못 되는 앞머리.
fn join(l: &mut Left, r: &mut Syllable, takes: bool, headed: bool) {
    let s = &mut l.syllable;
    if let Some(c) = l.link {
        let same: &[&str] = match c {
            "z" => &["s", "z"],
            "t" => &["t", "d"],
            "n" => &["n"],
            _ => &[],
        };
        if s.coda.last().is_some_and(|x| same.contains(&x.ipa.as_str())) {
            s.coda.pop();
        }
        if l.denasal {
            let oral = match s.nucleus.ipa.as_str() {
                "ɔᶠⁿ" => Some("ɔᶠ"),
                "ɛᶠⁿ" => Some("ɛᶠ"),
                "œᶠⁿ" => Some("œᶠ"),
                "ɒᶠ" => Some("aᶠ"),
                _ => None,
            };
            if let Some(oral) = oral {
                s.nucleus = Segment::new(oral);
            }
        }
        if c == "ʁ" && s.nucleus.ipa == "eᶠ" {
            s.nucleus.ipa = "ɛᶠ".into();
        }
        r.onset.insert(0, consonant(c));
    } else if takes && !s.coda.is_empty() {
        // 앙셰느망: 뒤 음절의 첫소리가 될 수 있는 가장 긴 끝 무리가 넘어간다
        let n = (1..=s.coda.len().min(2))
            .rev()
            .find(|&k| {
                let c: Vec<&str> = s.coda[s.coda.len() - k..].iter().chain(&r.onset).map(|x| x.ipa.as_str()).collect();
                legal_onset(&c)
            })
            .unwrap_or(0);
        let moved = s.coda.split_off(s.coda.len() - n);
        r.onset.splice(0..0, moved);
    } else if headed && s.coda.is_empty() && r.onset.len() >= 2 {
        // je n'sais: 앞머리 n 은 앞 음절의 받침
        s.coda.push(r.onset.remove(0));
    }
}

impl FrontEnd for French<'_> {
    fn starts(&self, c: char) -> bool {
        is_french_letter(c)
    }
    fn continues(&self, c: char) -> bool {
        is_french_letter(c) || c == '\'' || c == '-'
    }
    fn word(&self, word: &str) -> Vec<Syllable> {
        self.word_after(word, None)
    }
    fn word_after(&self, word: &str, prev: Option<&str>) -> Vec<Syllable> {
        if prev.is_none() {
            // 구절의 첫 낱말: 앞 낱말과 잇지 않는다
            self.last.replace(None);
            self.lead.borrow_mut().clear();
        }
        self.fix.replace(None);
        self.linked.set(false);
        let mut out: Vec<Syllable> = Vec::new();
        let mut left: Option<Left> = self.last.borrow_mut().take();
        // left 가 이 낱말 안의 음절 (out 의 마지막) 인가, 앞 낱말의 음절인가
        let mut inside = false;
        for part in word.split('-').filter(|p| !p.is_empty()) {
            let unit = self.unit(part);
            let lower = part.to_lowercase();
            // a-t-il 의 t 는 글자 이름 [te] 가 아니라 자음 하나
            let sound = if lower == "t" && unit.joined { vec![Sound { seg: consonant("t"), vowel: false }] } else { sounds(&self.phones(&lower)) };
            let mut syls = syllabify(&sound);
            if syls.is_empty() {
                // 모음 없는 조각: 리에종으로 이미 받은 자음 (a-t-il 의 t) 이 아니면 다음 조각의 첫소리로 둔다
                match (unit.link, left.as_mut()) {
                    (Some(c), Some(l)) => (l.link, l.denasal) = (Some(c), false),
                    (Some(c), None) => self.lead.borrow_mut().push(consonant(c)),
                    (None, _) => self.lead.borrow_mut().extend(sound.into_iter().map(|s| s.seg)),
                }
                continue;
            }
            let texts = split_spelling(part, syls.len());
            for (s, t) in syls.iter_mut().zip(texts) {
                s.text = t;
            }
            let lead: Vec<Segment> = self.lead.borrow_mut().drain(..).collect();
            syls[0].onset.splice(0..0, lead);
            if let Some(l) = left.as_mut() {
                if !inside && l.link.is_some() {
                    self.linked.set(true);
                }
                let headed = lower.split_once('\'').is_some_and(|(_, rest)| rest.chars().next().is_some_and(|c| !SPELL_VOWELS.contains(c) && c != 'h'));
                join(l, &mut syls[0], french_liaison::takes_liaison(part), headed);
                if inside {
                    if let Some(last) = out.last_mut() {
                        (last.nucleus, last.coda) = (l.syllable.nucleus.clone(), l.syllable.coda.clone());
                    }
                } else {
                    self.fix.replace(Some(l.syllable.clone()));
                }
            }
            // 낱말 끝의 schwa 음절 (autre 의 -tre) 은 모음으로 시작하는 낱말 앞에서 사라지고, 그 자음이 뒤 낱말의
            // 첫소리가 된다 (quatre amis [ka.tʁa.mi]). 리에종으로 이을 때 (autres‿enfants) 는 남는다
            let next_takes = !unit.pause && unit.link.is_none() && self.units.get(self.at.get()).is_some_and(|n| french_liaison::takes_liaison(&n.word));
            if next_takes && syls.len() > 1 && syls.last().is_some_and(|s| s.nucleus.ipa == SCHWA && s.coda.is_empty() && !s.onset.is_empty()) {
                let gone = syls.pop().unwrap();
                self.lead.borrow_mut().extend(gone.onset);
                if let Some(last) = syls.last_mut() {
                    last.text.push_str(&gone.text);
                }
            }
            out.append(&mut syls);
            left = out.last().map(|s| Left { syllable: s.clone(), link: unit.link, denasal: unit.denasal });
            inside = true;
        }
        self.last.replace(left);
        // 정간보의 正音 (북쪽 조각이 켜졌을 때 화면이 보인다; 소리는 그대로)
        super::french_jeongeum::spell_word(word, &mut out);
        // 노래로 부를 수 있는 끝 e muet (작시법의 e caduc): 곡조에 음표가 남으면 화면이 넣는다
        if let Some(e) = self.mute_e(word, &out)
            && let Some(last) = out.last_mut()
        {
            last.mute_e = Some(Box::new(e));
        }
        out
    }
    /// 뒤 낱말을 읽으며 정한 앞 낱말의 끝 (넘어간 받침, 풀린 비모음) 을 앞 낱말의 마지막 음절에 넣는다.
    fn leans_on(&self, prev: &str, word: &mut [Syllable], next: &mut [Syllable]) {
        if let Some(fixed) = self.fix.borrow_mut().take()
            && let Some(last) = word.iter_mut().rev().find(|s| s.melisma.is_none())
        {
            (last.nucleus, last.coda) = (fixed.nucleus, fixed.coda);
            let end = End { linked: self.linked.get(), gave_r: next.first().and_then(super::french_jeongeum::took_r), ..Default::default() };
            super::french_jeongeum::spell_word_end(prev, word, end);
            // que 뒤에 혀끝소리 t d 로 시작하는 낱말이 오면 schwa 가 앞으로 당겨져 ᆜ (que tu ᄁᆜ ᄄᆛ, que des ᄁᆜ 데; 사용자
            // 지정 2026-12-25, french.hwpx 의 Paroles paroles). 그 밖의 schwa 는 ㅢ 그대로
            let dental = next.first().and_then(|s| s.onset.first()).is_some_and(|o| matches!(o.ipa.as_str(), "t" | "d"));
            if dental
                && prev.eq_ignore_ascii_case("que")
                && let [s] = word
            {
                s.jeongeum = Some("ᄁᆜ".into());
            }
        }
    }
}
