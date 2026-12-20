//! 베트남어 → 正音 (사용자 원고 MIN .hwpx: MIN 「Em Mới Là Người Yêu Anh」 正音 가사·글자표·모음표; 사용자 지정 2026-12-19).
//!
//! 원본 키메라가 베트남어를 지원한다고 가정한다 (사용자 지정 2026-12-19): 베트남 문자는 영어와 모양이 달라 입력창에
//! 들어오면 자동 인식해 베트남어(하노이, 표준)로 소리 낸다. 북쪽 조각(⊙)이 꺼져 있으면 철자 그대로 보이고 (로마자 계열이라
//! 로마자 층이 따로 없다), 켜지면 正音이 보인다. 正音은 표시용이다: 소리는 철자에서 바로 만든 하노이 IPA 로 낸다.
//!
//! 인식: 베트남어에만 있는 글자 (ă đ ơ ư, 성조 부호가 붙은 모음 U+1EA0–1EF9) 가 든 낱말은 베트남어다. 부호 없는 낱말
//! (em anh ta nhau) 은 베트남어 음절 꼴이 맞고 바로 옆 낱말이 베트남어일 때 베트남어로 본다 (옆으로 번진다). 그래서
//! 가사 속 영어 (But I just can't say, oh) 는 영어로 남는다: 받침 p t c ch 는 sắc·nặng 성조와만 오므로 부호 없는 but 은
//! 베트남어 음절이 아니고, 한 글자 낱말 (I) 은 번지지 않는다.
//!
//! 正音 표기 (MIN .hwpx 글자표와 해설, 2026-12-19 대화):
//! - 성조는 적지 않는다 (너무 지저분해진다; 원고의 가사에도 성조 기호가 없다).
//! - 자음: b = `ㅂ, đ = `ㄷ (내파음: IPA 정규 자음표에도 없는 드문 음이라 음절 앞에 ` 를 붙인다) · t ㄸ · c k ㄲ · th ㅌ ·
//!   ch ㅊ · tr 츠+ㆁ (Trong 츠ᅌᆟᆼ) · kh ᅘ · ph ᅗ · v ᄫ · x ㅆ · s ㅅ · d r ㅿ · gi ᅀ+ㅣ (giờ ᅀᅧ) · g gh ㄱ
//!   (받침 n 앞에서 ㄱ 의 ㅁ 이 받침에 남는다: gần 거ퟞ) · ng ngh ㆁ · nh ㄴ+ㅣ (nhân 년, như ᄂퟃ) · h ㅎ · l ㄹ · m ㅁ · n ㄴ.
//! - 모음: a ㅏ · ă ᅙᅡ · â ᅙᅥ · e ㅐ · ê ㅔ · i y ㅣ · o ᆟ · ô ㅗ · ơ ᅟힺ · u ㅜ · ư ㅡ. ă â 의 ㆆ 은 가획자 ㄱ ㄷ ㅂ ㅈ 와
//!   만나 경음이 된다 (해례본: 가획자는 ㆆ 을 내포한다); ㄸ ㄲ 은 이미 경음이다 (tâm 떰).
//! - 받침: m ᆷ · n ᆫ · ng ᆼ · nh ᆫᇹ (cạnh 깐ᇹ) · c ch ᆨ · t ᇀ · p ᇁ.
//! - 겹모음은 원고의 모음표와 들리는 대로: ao ㅏ의 · au ㅓ의 · eo ㅐ의 · âu ㅓ우 · ây ㅔ이 · iêu ㅣ우 (yêu ᅙᅲ) ·
//!   iê ㅣ어 (biết 비엍) · ươ ㅡᄋힺ · uô ㅜᅙᆞ (luôn 루ᅙᆞᆫ) · ua ㅜ어 · uôi ㅜ와이 · uya ㅟ아 · uyê ㅟ에 · oai ᆟ아이 ·
//!   oao ㅘ오 · oeo ㅚ우 · uyu ㅟ우 · oay ㅘ이 · uây ㅞ이; qua 꿔.
//! - 들리는 대로 적은 낱말 (원고): em 엠 · anh 아ᅙᅵ · nhau 냐우 · sao 샤의 · sau 셔의 · nhiêu ᄂᆛ우.
//! - 이어 적기: 받침도 꼬리 모음도 없이 끝난 음절 뒤의 ng 는 앞 음절의 받침으로 넘어간다 (Ta ngồi 땅오이, là người
//!   랑으ᄋힺ이). 모음으로 시작하는 낱말은 앞 받침을 받지 않는다 (하노이는 그 앞에 [ʔ] 를 넣는다). 구절 부호를 넘지 않는다.
//!
//! 소리 (하노이; Kirby 2011, JIPA "Vietnamese (Hanoi Vietnamese)"): 무기음 t k c(ch tr), 유기음 th; b đ 는 내파음
//! [ɓ ɗ] (닫힌 동안 후두를 1 cm 내린다: inventory.rs, 2026-12-20); d gi r [z], s x [s], kh [x], g [ɣ], v [v]. 모음 앞 첫소리가 없으면 [ʔ]. anh ach [ăjŋ ăjk],
//! ênh êch [ə̆jŋ], inh ich [ɪŋ], ong [ăwŋ], ông [ə̆wŋ], ung [ʊŋ]; ưu ươu 는 하노이식 [iw iəw]. 성조는 노래가 곡조를
//! 따르므로 소리에도 넣지 않는다 (중국어 처리기와 같은 판단).

use super::syllables::FrontEnd;
use super::{Segment, Syllable};
use std::collections::HashSet;

/// 성조 부호가 붙은 모음 → (부호 없는 모음, 성조: 2 huyền 3 sắc 4 hỏi 5 ngã 6 nặng)
fn toned(c: char) -> Option<(char, u8)> {
    Some(match c {
        'à' => ('a', 2),
        'á' => ('a', 3),
        'ả' => ('a', 4),
        'ã' => ('a', 5),
        'ạ' => ('a', 6),
        'À' => ('a', 2),
        'Á' => ('a', 3),
        'Ả' => ('a', 4),
        'Ã' => ('a', 5),
        'Ạ' => ('a', 6),
        'ằ' => ('ă', 2),
        'ắ' => ('ă', 3),
        'ẳ' => ('ă', 4),
        'ẵ' => ('ă', 5),
        'ặ' => ('ă', 6),
        'Ằ' => ('ă', 2),
        'Ắ' => ('ă', 3),
        'Ẳ' => ('ă', 4),
        'Ẵ' => ('ă', 5),
        'Ặ' => ('ă', 6),
        'ầ' => ('â', 2),
        'ấ' => ('â', 3),
        'ẩ' => ('â', 4),
        'ẫ' => ('â', 5),
        'ậ' => ('â', 6),
        'Ầ' => ('â', 2),
        'Ấ' => ('â', 3),
        'Ẩ' => ('â', 4),
        'Ẫ' => ('â', 5),
        'Ậ' => ('â', 6),
        'è' => ('e', 2),
        'é' => ('e', 3),
        'ẻ' => ('e', 4),
        'ẽ' => ('e', 5),
        'ẹ' => ('e', 6),
        'È' => ('e', 2),
        'É' => ('e', 3),
        'Ẻ' => ('e', 4),
        'Ẽ' => ('e', 5),
        'Ẹ' => ('e', 6),
        'ề' => ('ê', 2),
        'ế' => ('ê', 3),
        'ể' => ('ê', 4),
        'ễ' => ('ê', 5),
        'ệ' => ('ê', 6),
        'Ề' => ('ê', 2),
        'Ế' => ('ê', 3),
        'Ể' => ('ê', 4),
        'Ễ' => ('ê', 5),
        'Ệ' => ('ê', 6),
        'ì' => ('i', 2),
        'í' => ('i', 3),
        'ỉ' => ('i', 4),
        'ĩ' => ('i', 5),
        'ị' => ('i', 6),
        'Ì' => ('i', 2),
        'Í' => ('i', 3),
        'Ỉ' => ('i', 4),
        'Ĩ' => ('i', 5),
        'Ị' => ('i', 6),
        'ò' => ('o', 2),
        'ó' => ('o', 3),
        'ỏ' => ('o', 4),
        'õ' => ('o', 5),
        'ọ' => ('o', 6),
        'Ò' => ('o', 2),
        'Ó' => ('o', 3),
        'Ỏ' => ('o', 4),
        'Õ' => ('o', 5),
        'Ọ' => ('o', 6),
        'ồ' => ('ô', 2),
        'ố' => ('ô', 3),
        'ổ' => ('ô', 4),
        'ỗ' => ('ô', 5),
        'ộ' => ('ô', 6),
        'Ồ' => ('ô', 2),
        'Ố' => ('ô', 3),
        'Ổ' => ('ô', 4),
        'Ỗ' => ('ô', 5),
        'Ộ' => ('ô', 6),
        'ờ' => ('ơ', 2),
        'ớ' => ('ơ', 3),
        'ở' => ('ơ', 4),
        'ỡ' => ('ơ', 5),
        'ợ' => ('ơ', 6),
        'Ờ' => ('ơ', 2),
        'Ớ' => ('ơ', 3),
        'Ở' => ('ơ', 4),
        'Ỡ' => ('ơ', 5),
        'Ợ' => ('ơ', 6),
        'ù' => ('u', 2),
        'ú' => ('u', 3),
        'ủ' => ('u', 4),
        'ũ' => ('u', 5),
        'ụ' => ('u', 6),
        'Ù' => ('u', 2),
        'Ú' => ('u', 3),
        'Ủ' => ('u', 4),
        'Ũ' => ('u', 5),
        'Ụ' => ('u', 6),
        'ừ' => ('ư', 2),
        'ứ' => ('ư', 3),
        'ử' => ('ư', 4),
        'ữ' => ('ư', 5),
        'ự' => ('ư', 6),
        'Ừ' => ('ư', 2),
        'Ứ' => ('ư', 3),
        'Ử' => ('ư', 4),
        'Ữ' => ('ư', 5),
        'Ự' => ('ư', 6),
        'ỳ' => ('y', 2),
        'ý' => ('y', 3),
        'ỷ' => ('y', 4),
        'ỹ' => ('y', 5),
        'ỵ' => ('y', 6),
        'Ỳ' => ('y', 2),
        'Ý' => ('y', 3),
        'Ỷ' => ('y', 4),
        'Ỹ' => ('y', 5),
        'Ỵ' => ('y', 6),
        _ => return None,
    })
}

/// 베트남어에만 있는 글자: ă đ ơ ư 와 성조 부호가 붙은 모음 (라틴 확장 추가 U+1EA0–1EF9).
pub fn is_vietnamese_signal(c: char) -> bool {
    matches!(c, 'ă' | 'Ă' | 'đ' | 'Đ' | 'ơ' | 'Ơ' | 'ư' | 'Ư' | '\u{1EA0}'..='\u{1EF9}')
}

fn is_letter(c: char) -> bool {
    c.is_alphabetic() && (c.is_ascii() || matches!(c, '\u{C0}'..='\u{24F}' | '\u{1EA0}'..='\u{1EF9}'))
}

fn is_vowel(c: char) -> bool {
    "aăâeêioôơuưy".contains(c)
}

/// 낱말을 부호 없는 글자와 성조로 (조합형 성조 부호도 받는다).
fn base(word: &str) -> Option<(String, u8)> {
    let mut out = String::new();
    let mut tone = 1;
    for c in word.chars().flat_map(char::to_lowercase) {
        if let Some((b, t)) = toned(c) {
            out.push(b);
            tone = t;
        } else if let Some(t) = match c {
            '\u{300}' => Some(2),
            '\u{301}' => Some(3),
            '\u{309}' => Some(4),
            '\u{303}' => Some(5),
            '\u{323}' => Some(6),
            _ => None,
        } {
            tone = t;
        } else if c.is_ascii_lowercase() || "ăâđêôơư".contains(c) {
            out.push(c);
        } else {
            return None;
        }
    }
    Some((out, tone))
}

/// 한 음절의 짜임: 첫소리, 가운데 w (o u q 의 반모음), 모음, 받침.
#[derive(Clone, Debug, PartialEq)]
struct Parts {
    initial: &'static str,
    medial: bool,
    core: String,
    fin: &'static str,
    base: String,
}

const INITIALS: [&str; 27] = ["ngh", "ng", "nh", "gh", "gi", "kh", "ph", "th", "tr", "ch", "qu", "b", "c", "d", "đ", "g", "h", "k", "l", "m", "n", "p", "r", "s", "t", "v", "x"];
const FINALS: [&str; 8] = ["ch", "ng", "nh", "c", "m", "n", "p", "t"];
/// 받침 없이 오는 꼬리 모음 겹모음 (꼬리 i y o u 가 받침 자리를 차지한다)
const GLIDING: [&str; 24] = ["ai", "ay", "ao", "au", "âu", "ây", "eo", "êu", "iu", "ưu", "oi", "ôi", "ơi", "ui", "ưi", "iêu", "ươi", "ươu", "uôi", "uyu", "ai·w", "ay·w", "ao·w", "eo·w"];

fn parse(word: &str) -> Option<Parts> {
    let (b, tone) = base(word)?;
    if b.is_empty() {
        return None;
    }
    let mut initial = "";
    for i in INITIALS {
        if b.starts_with(i) {
            initial = i;
            break;
        }
    }
    // gi 뒤에 모음이 없으면 i 가 그 음절의 모음이다 (gì [zi], gìn [zin])
    let rest = if initial == "gi" && !b[2..].chars().next().is_some_and(is_vowel) { &b[1..] } else { &b[initial.len()..] };
    let v_end = rest.char_indices().find(|(_, c)| !is_vowel(*c)).map_or(rest.len(), |(k, _)| k);
    let (mut v, fin_s) = rest.split_at(v_end);
    if v.is_empty() {
        return None;
    }
    let fin = if fin_s.is_empty() { "" } else { *FINALS.iter().find(|f| **f == fin_s)? };
    // 받침 p t c ch 는 sắc·nặng 성조와만 온다
    if matches!(fin, "p" | "t" | "c" | "ch") && !matches!(tone, 3 | 6) {
        return None;
    }
    let mut medial = initial == "qu";
    let cs: Vec<char> = v.chars().collect();
    if !medial && cs.len() > 1 && ((cs[0] == 'o' && matches!(cs[1], 'a' | 'ă' | 'e')) || (cs[0] == 'u' && matches!(cs[1], 'y' | 'ê' | 'â' | 'ơ'))) {
        medial = true;
        v = &v[1..];
    }
    // y 는 i 와 같은 모음 (ay ây 의 꼬리는 따로 둔다)
    let core = match v {
        "y" => "i".to_string(),
        _ if v.starts_with("yê") => format!("i{}", &v[1..]),
        _ if medial && v.starts_with('y') => format!("i{}", &v[1..]),
        _ => v.to_string(),
    };
    let gliding = GLIDING.contains(&core.as_str()) || (medial && matches!(core.as_str(), "ai" | "ay" | "ao" | "eo" | "ây" | "iu"));
    if gliding && !fin.is_empty() {
        return None;
    }
    let p = Parts { initial, medial, core, fin, base: b.clone() };
    sound_rhyme(&p)?;
    Some(p)
}

/// 받침도 꼬리 모음도 없이 끝나는 음절: 뒤 낱말의 ng 를 받침으로 받는다.
fn open_end(p: &Parts) -> bool {
    p.fin.is_empty() && !GLIDING.contains(&p.core.as_str()) && !(p.medial && matches!(p.core.as_str(), "ai" | "ay" | "ao" | "eo" | "ây" | "iu")) && !EXCEPT.iter().any(|(w, _)| *w == p.base)
}

// ---------------------------------------------------------------- 소리

/// (모음, 받침 소리). None: 베트남어에 없는 운.
fn sound_rhyme(p: &Parts) -> Option<(&'static str, &'static str)> {
    let fin = match p.fin {
        "" => "",
        "m" => "m",
        "n" => "n",
        "ng" | "nh" => "ŋ",
        "c" | "ch" => "k",
        "p" => "p",
        "t" => "t",
        _ => return None,
    };
    let palatal = matches!(p.fin, "nh" | "ch");
    let velar = matches!(p.fin, "ng" | "c");
    let v = match (p.core.as_str(), p.medial) {
        ("a", _) if palatal => "ɐɪ",
        ("ê", _) if palatal => "əɪ",
        ("i", _) if palatal => "ɪ",
        ("o", false) if velar => "ɐʊ",
        ("ô", false) if velar => "əʊ",
        ("u", false) if velar => "ʊ",
        ("a", _) => "a",
        ("ă", _) => "ɐ",
        ("â", _) => "ə",
        ("e", _) => "ɛ",
        ("ê", _) => "e",
        ("i", _) => "i",
        ("o", _) => "ɔ",
        ("ô", _) => "o",
        ("ơ", _) => "ɤ",
        ("u", _) => "u",
        ("ư", _) => "ɯ",
        ("iê" | "ia", _) => "iə",
        ("ươ" | "ưa", _) => "ɯə",
        ("uô" | "ua", false) => "uə",
        ("ai", _) => "aɪ",
        ("ay", _) => "ɐɪ",
        ("ao", _) => "aʊ",
        ("au", false) => "ɐʊ",
        ("âu", false) => "əʊ",
        ("ây", _) => "əɪ",
        ("eo", _) => "ɛʊ",
        ("êu", false) => "eʊ",
        ("iu" | "ưu", _) => "iu",
        ("oi", false) => "ɔɪ",
        ("ôi", false) => "oɪ",
        ("ơi", false) => "ɤɪ",
        ("ui", false) => "ui",
        ("ưi", false) => "ɯɪ",
        ("iêu" | "ươu", false) => "iəʊ",
        ("ươi", false) => "ɯəɪ",
        ("uôi", false) => "uəɪ",
        _ => return None,
    };
    if !fin.is_empty() && matches!(v, "aɪ" | "aʊ" | "ɛʊ" | "eʊ" | "iu" | "ɔɪ" | "oɪ" | "ɤɪ" | "ui" | "ɯɪ" | "iəʊ" | "ɯəɪ" | "uəɪ") {
        return None;
    }
    Some((v, fin))
}

fn seg(ipa: &str) -> Segment {
    Segment::new(ipa)
}
fn plain(ipa: &str) -> Segment {
    Segment { aspirated: Some(false), ..Segment::new(ipa) }
}

fn sound(p: &Parts) -> (Vec<Segment>, Segment, Vec<Segment>) {
    let mut onset = match p.initial {
        // 내파음 (사용자 지정 2026-12-20): 닫힌 동안 후두가 내려간다 (inventory ɓ ɗ)
        "b" => vec![seg("ɓ")],
        "đ" => vec![seg("ɗ")],
        "c" | "k" | "qu" => vec![plain("k")],
        "t" => vec![plain("t")],
        "p" => vec![plain("p")],
        "th" => vec![Segment { aspirated: Some(true), vot: Some(0.07), ..Segment::new("t") }],
        "ch" | "tr" => vec![plain("tɕ")],
        "d" | "gi" | "r" => vec![seg("z")],
        "g" | "gh" => vec![seg("ɣ")],
        "h" => vec![seg("h")],
        "kh" => vec![seg("x")],
        "l" => vec![seg("l")],
        "m" => vec![seg("m")],
        "n" => vec![seg("n")],
        "ng" | "ngh" => vec![seg("ŋ")],
        "nh" => vec![seg("ɲ")],
        "ph" => vec![seg("f")],
        "s" | "x" => vec![seg("s")],
        "v" => vec![seg("v")],
        _ => vec![seg("ʔ")],
    };
    if p.medial {
        onset.push(seg("w"));
    }
    let (v, f) = sound_rhyme(p).unwrap_or(("a", ""));
    let coda = if f.is_empty() { Vec::new() } else { vec![plain(f)] };
    (onset, Segment::new(v), coda)
}

// ---------------------------------------------------------------- 正音

/// 한 블록: 첫소리 (None: 낱말의 첫소리, 둘째 블록부터는 ㅇ), 가운데소리, 받침.
#[derive(Clone)]
struct Blk {
    lead: Option<char>,
    v: char,
    tail: &'static str,
}

fn blk(v: char) -> Blk {
    Blk { lead: None, v, tail: "" }
}
fn blk_t(v: char, tail: &'static str) -> Blk {
    Blk { lead: None, v, tail }
}

const EU_EO: char = '\u{D7BA}'; // ᅟힺ (ㅡ+ㅓ): ơ
const ARAE_EO: char = '\u{119F}'; // ᆟ (ㆍ+ㅓ): o
const I_YU: char = '\u{D7C3}'; // ퟃ (ㅣ+ㅠ): nh·gi + ư
const ARAE: char = '\u{119E}'; // ㆍ

/// 들리는 대로 적은 낱말 (원고 MIN .hwpx; 사용자 지정 2026-12-19): 부호 없는 철자 → 正音
const EXCEPT: [(&str, &str); 6] = [("em", "엠"), ("anh", "아ᅙᅵ"), ("nhau", "냐우"), ("sao", "샤의"), ("sau", "셔의"), ("nhiêu", "ᄂᆛ우")];

fn tail_of(fin: &str) -> &'static str {
    match fin {
        "m" => "\u{11B7}",
        "n" => "\u{11AB}",
        "ng" => "\u{11BC}",
        "nh" => "\u{11AB}\u{11F9}",
        "c" | "ch" => "\u{11A8}",
        "t" => "\u{11C0}",
        "p" => "\u{11C1}",
        _ => "",
    }
}

fn v1(c: char) -> char {
    match c {
        'a' | 'ă' => 'ᅡ',
        'â' => 'ᅥ',
        'e' => 'ᅢ',
        'ê' => 'ᅦ',
        'i' | 'y' => 'ᅵ',
        'o' => ARAE_EO,
        'ô' => 'ᅩ',
        'ơ' => EU_EO,
        'u' => 'ᅮ',
        _ => 'ᅳ',
    }
}

/// 운 → 블록들. 첫 블록이 낱말의 첫소리를 받는다.
fn rhyme_blocks(p: &Parts) -> Vec<Blk> {
    let t = tail_of(p.fin);
    let i = |v: char| Blk { lead: Some('ᄋ'), v, tail: "" };
    let core = p.core.as_str();
    if p.medial {
        return match core {
            "ai" => vec![blk(ARAE_EO), i('ᅡ'), i('ᅵ')],
            "ay" => vec![blk('ᅪ'), i('ᅵ')],
            "ây" => vec![blk('ᅰ'), i('ᅵ')],
            "ao" => vec![blk('ᅪ'), i('ᅩ')],
            "eo" => vec![blk('ᅬ'), i('ᅮ')],
            "ia" => vec![blk('ᅱ'), i('ᅡ')],
            "iê" => vec![blk('ᅱ'), Blk { lead: Some('ᄋ'), v: 'ᅦ', tail: t }],
            "iu" => vec![blk('ᅱ'), i('ᅮ')],
            "i" if t.is_empty() => vec![blk('ᅮ'), i('ᅵ')],
            "i" => vec![blk_t('ᅱ', t)],
            // qua 꿔 (원고), oa 는 ㅘ
            "a" | "ă" if p.initial == "qu" => vec![blk_t('ᅯ', t)],
            "a" | "ă" => vec![blk_t('ᅪ', t)],
            "â" | "ơ" | "o" | "ô" => vec![blk_t('ᅯ', t)],
            "e" => vec![blk_t('ᅫ', t)],
            "ê" => vec![blk_t('ᅰ', t)],
            _ => vec![blk_t('ᅮ', t)],
        };
    }
    match core {
        "a" if p.fin == "ch" => vec![blk_t('ᅢ', t)],
        "ai" => vec![blk('ᅡ'), i('ᅵ')],
        "ay" => vec![blk('ᅢ'), i('ᅵ')],
        "ao" => vec![blk('ᅡ'), i('ᅴ')],
        "au" => vec![blk('ᅥ'), i('ᅴ')],
        "âu" => vec![blk('ᅥ'), i('ᅮ')],
        "ây" => vec![blk('ᅦ'), i('ᅵ')],
        "eo" => vec![blk('ᅢ'), i('ᅴ')],
        "êu" => vec![blk('ᅦ'), i('ᅮ')],
        "iu" => vec![blk('ᅵ'), i('ᅮ')],
        "ưu" => vec![blk('ᅳ'), i('ᅮ')],
        "oi" => vec![blk(ARAE_EO), i('ᅵ')],
        "ôi" => vec![blk('ᅩ'), i('ᅵ')],
        "ơi" => vec![blk(EU_EO), i('ᅵ')],
        "ui" => vec![blk('ᅮ'), i('ᅵ')],
        "ưi" => vec![blk('ᅳ'), i('ᅵ')],
        // yêu ᅙᅲ: 첫소리 없는 iêu 는 한 블록 (원고)
        "iêu" if p.initial.is_empty() => vec![Blk { lead: Some('ᅙ'), v: 'ᅲ', tail: "" }],
        "iêu" => vec![blk('ᅵ'), i('ᅮ')],
        "iê" => vec![blk('ᅵ'), Blk { lead: Some('ᄋ'), v: 'ᅥ', tail: t }],
        "ia" => vec![blk('ᅵ'), i('ᅥ')],
        "ươ" => vec![blk('ᅳ'), Blk { lead: Some('ᄋ'), v: EU_EO, tail: t }],
        "ưa" => vec![blk('ᅳ'), i('ᅥ')],
        "ươi" => vec![blk('ᅳ'), i(EU_EO), i('ᅵ')],
        "ươu" => vec![blk('ᅳ'), i(EU_EO), i('ᅮ')],
        "uô" => vec![blk('ᅮ'), Blk { lead: Some('ᅙ'), v: ARAE, tail: t }],
        "ua" => vec![blk('ᅮ'), i('ᅥ')],
        "uôi" => vec![blk('ᅮ'), i('ᅪ'), i('ᅵ')],
        _ => vec![blk_t(v1(core.chars().next().unwrap_or('a')), t)],
    }
}

/// nh·gi 의 ㅣ 가 뒤 모음과 한 블록이 된다 (nhân 년, giờ ᅀᅧ, như ᄂퟃ, giống ᅀᅭᆼ).
fn y_merge(v: char) -> char {
    match v {
        'ᅡ' => 'ᅣ',
        'ᅥ' | EU_EO => 'ᅧ',
        'ᅩ' | ARAE_EO => 'ᅭ',
        'ᅮ' => 'ᅲ',
        'ᅢ' => 'ᅤ',
        'ᅦ' => 'ᅨ',
        'ᅳ' => I_YU,
        x => x,
    }
}

fn tensed(l: char) -> char {
    match l {
        'ᄀ' => 'ᄁ',
        'ᄃ' => 'ᄄ',
        'ᄇ' => 'ᄈ',
        'ᄌ' => 'ᄍ',
        x => x,
    }
}

/// 첫 블록의 첫소리와 그 앞에 붙는 것 (` 또는 tr 의 츠).
fn lead_of(initial: &str) -> (&'static str, char) {
    match initial {
        "b" => ("`", 'ᄇ'),
        "đ" => ("`", 'ᄃ'),
        "c" | "k" | "qu" => ("", 'ᄁ'),
        "t" => ("", 'ᄄ'),
        "th" => ("", 'ᄐ'),
        "ch" => ("", 'ᄎ'),
        "tr" => ("츠", 'ᅌ'),
        "d" | "gi" | "r" => ("", 'ᅀ'),
        "g" | "gh" => ("", 'ᄀ'),
        "h" => ("", 'ᄒ'),
        "kh" => ("", 'ᅘ'),
        "l" => ("", 'ᄅ'),
        "m" => ("", 'ᄆ'),
        "n" | "nh" => ("", 'ᄂ'),
        "ng" | "ngh" => ("", 'ᅌ'),
        "p" => ("", 'ᄑ'),
        "ph" => ("", 'ᅗ'),
        "s" => ("", 'ᄉ'),
        "x" => ("", 'ᄊ'),
        "v" => ("", 'ᄫ'),
        _ => ("", 'ᄋ'),
    }
}

/// 한 블록의 자모 → 완성형이 되면 완성형으로.
fn render(l: char, v: char, tail: &str) -> String {
    let modern_l = ('\u{1100}'..='\u{1112}').contains(&l);
    let modern_v = ('\u{1161}'..='\u{1175}').contains(&v);
    let ts: Vec<char> = tail.chars().collect();
    let modern_t = match ts[..] {
        [] => Some(0),
        [t] if ('\u{11A8}'..='\u{11C2}').contains(&t) => Some(t as u32 - 0x11A7),
        _ => None,
    };
    if modern_l && modern_v && let Some(t) = modern_t {
        let s = 0xAC00 + (l as u32 - 0x1100) * 588 + (v as u32 - 0x1161) * 28 + t;
        if let Some(c) = char::from_u32(s) {
            return c.to_string();
        }
    }
    format!("{l}{v}{tail}")
}

/// 正音 한 음절. `liaison_in`: 앞 음절이 이 낱말의 ng 를 받침으로 가져갔다 (첫소리 ㆁ 이 ㅇ 이 된다).
fn spell(p: &Parts, liaison_in: bool) -> String {
    if let Some((_, j)) = EXCEPT.iter().find(|(w, _)| *w == p.base) {
        return j.to_string();
    }
    let (prefix, mut lead) = lead_of(p.initial);
    let mut blocks = rhyme_blocks(p);
    // ă â 의 ㆆ: 가획자와 만나 경음, 첫소리가 없으면 ㆆ (b đ 는 ` 로 이미 적었다)
    let glottal = !p.medial && (p.core.starts_with('ă') || p.core.starts_with('â') || p.core == "au");
    // g 의 ㄱ 은 마찰음 [ɣ] 라 경음이 되지 않는다 (원고 gần 거ퟞ)
    if glottal && prefix.is_empty() && !matches!(p.initial, "g" | "gh") {
        lead = if p.initial.is_empty() { 'ᅙ' } else { tensed(lead) };
    }
    if matches!(p.initial, "nh" | "gi") && let Some(b) = blocks.first_mut() {
        b.v = y_merge(b.v);
    }
    // ng + ươ: ᅌᅳᆼᄋힺ (원고 người)
    let ng_uo = matches!(p.initial, "ng" | "ngh") && p.core.starts_with("ươ");
    if liaison_in && matches!(p.initial, "ng" | "ngh") {
        lead = 'ᄋ';
    } else if ng_uo && let Some(b) = blocks.first_mut() {
        b.tail = "\u{11BC}";
    }
    // g 의 ㅁ 이 받침 n 과 겹받침 ퟞ 이 된다 (원고 gần 거ퟞ)
    if matches!(p.initial, "g" | "gh") && let Some(b) = blocks.last_mut() && b.tail == "\u{11AB}" {
        b.tail = "\u{D7DE}";
    }
    let mut out = prefix.to_string();
    for (k, b) in blocks.iter().enumerate() {
        let l = if k == 0 { b.lead.unwrap_or(lead) } else { b.lead.unwrap_or('ᄋ') };
        out.push_str(&render(l, b.v, b.tail));
    }
    out
}

/// 음절 글자의 마지막 블록에 받침 ᆼ 을 더한다 (이어 적기).
fn add_ng(text: &str) -> String {
    let mut cs: Vec<char> = text.chars().collect();
    let Some(&last) = cs.last() else { return text.to_string() };
    let u = last as u32;
    if (0xAC00..=0xD7A3).contains(&u) && (u - 0xAC00) % 28 == 0 {
        *cs.last_mut().unwrap() = char::from_u32(u + 0x11BC - 0x11A7).unwrap_or(last);
    } else if ('\u{1161}'..='\u{11A7}').contains(&last) || ('\u{D7B0}'..='\u{D7C6}').contains(&last) {
        cs.push('\u{11BC}');
    }
    cs.into_iter().collect()
}

fn read(word: &str, liaison_in: bool) -> Vec<Syllable> {
    let Some(p) = parse(word) else { return Vec::new() };
    let (onset, nucleus, coda) = sound(&p);
    vec![Syllable { text: spell(&p, liaison_in), onset, nucleus, coda, ..Default::default() }]
}

fn starts_ng(p: &Parts) -> bool {
    matches!(p.initial, "ng" | "ngh")
}

// ---------------------------------------------------------------- 처리기

/// 이 가사에서 베트남어로 읽을 낱말들 (소문자). 비어 있으면 베트남어 가사가 아니다.
pub struct JeongeumViet {
    words: HashSet<String>,
}

impl JeongeumViet {
    pub fn for_lyrics(text: &str) -> Self {
        let mut words = HashSet::new();
        if !text.chars().any(is_vietnamese_signal) {
            return JeongeumViet { words };
        }
        let toks: Vec<String> = text.split(|c: char| !is_letter(c) && !matches!(c, '\u{300}'..='\u{36F}')).filter(|w| !w.is_empty()).map(str::to_lowercase).collect();
        let ok: Vec<bool> = toks.iter().map(|w| parse(w).is_some()).collect();
        let mut vn: Vec<bool> = toks.iter().zip(&ok).map(|(w, o)| *o && w.chars().any(is_vietnamese_signal)).collect();
        // 부호 없는 낱말은 옆 낱말이 베트남어일 때 (한 글자 낱말은 번지지 않는다)
        loop {
            let mut changed = false;
            for k in 0..toks.len() {
                if vn[k] || !ok[k] || toks[k].chars().count() < 2 {
                    continue;
                }
                if (k > 0 && vn[k - 1]) || (k + 1 < toks.len() && vn[k + 1]) {
                    vn[k] = true;
                    changed = true;
                }
            }
            if !changed {
                break;
            }
        }
        for (w, v) in toks.into_iter().zip(vn) {
            if v {
                words.insert(w);
            }
        }
        JeongeumViet { words }
    }
}

impl JeongeumViet {
    /// 정음 키보드의 🇻🇳 줄 (jeongeum_text.rs `Flag::Vi`): 베트남어 음절로 읽히는 낱말은 베트남 글자가 없어도 모두
    pub fn every(text: &str) -> Self {
        let words = text.split(|c: char| !is_letter(c) && !matches!(c, '\u{300}'..='\u{36F}')).filter(|w| !w.is_empty()).map(str::to_lowercase).filter(|w| parse(w).is_some()).collect();
        JeongeumViet { words }
    }
}

impl FrontEnd for JeongeumViet {
    fn writes_jeongeum(&self) -> bool {
        true
    }
    fn starts(&self, c: char) -> bool {
        !self.words.is_empty() && is_letter(c)
    }
    fn continues(&self, c: char) -> bool {
        is_letter(c) || matches!(c, '\u{300}'..='\u{36F}')
    }
    fn claims(&self, word: &str) -> bool {
        self.words.contains(&word.to_lowercase())
    }
    fn word(&self, word: &str) -> Vec<Syllable> {
        read(word, false)
    }
    fn word_after(&self, word: &str, prev: Option<&str>) -> Vec<Syllable> {
        let liaison = prev.and_then(parse).is_some_and(|p| open_end(&p)) && parse(word).is_some_and(|p| starts_ng(&p));
        read(word, liaison)
    }
    /// 이어 적기: 열린 음절 뒤의 ng 는 앞 음절의 받침 ᆼ 으로 (Ta ngồi 땅오이).
    fn leans_on(&self, prev: &str, word: &mut [Syllable], next: &mut [Syllable]) {
        let next_ng = next.first().and_then(|s| s.onset.first()).is_some_and(|s| s.ipa == "ŋ");
        if next_ng && parse(prev).is_some_and(|p| open_end(&p)) && let Some(last) = word.last_mut() && let Some(j) = last.jeongeum.as_mut() {
            *j = add_ng(j);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn j(w: &str) -> String {
        jamo(&read(w, false).first().map(|s| s.text.clone()).unwrap_or_default())
    }

    /// 완성형을 자모로 (겹받침 블록은 자모로 적히므로 같은 꼴로 견준다)
    fn jamo(s: &str) -> String {
        s.chars()
            .flat_map(|c| {
                let u = c as u32;
                if (0xAC00..=0xD7A3).contains(&u) {
                    let i = u - 0xAC00;
                    let mut v = vec![char::from_u32(0x1100 + i / 588).unwrap(), char::from_u32(0x1161 + (i % 588) / 28).unwrap()];
                    if i % 28 != 0 {
                        v.push(char::from_u32(0x11A7 + i % 28).unwrap());
                    }
                    v
                } else {
                    vec![c]
                }
            })
            .collect()
    }

    #[test]
    fn letters_as_the_manuscript_writes_them() {
        let mut bad = Vec::new();
        for (w, want) in [
            ("bây", "`베이"), ("giờ", "ᅀᅧ"), ("hai", "하이"), ("sáng", "상"), ("ở", "ᄋힺ"), ("ngã", "ᅌᅡ"), ("tư", "뜨"),
            ("đường", "`드ᄋힺᆼ"), ("ta", "따"), ("bên", "`벤"), ("cạnh", "깐ᇹ"), ("nhau", "냐우"), ("lặng", "랑"), ("im", "임"),
            ("ngắm", "ᅌᅡᆷ"), ("phố", "ᅗᅩ"), ("phường", "ᅗᅳᄋힺᆼ"), ("trong", "츠ᅌᆟᆼ"), ("lòng", "ᄅᆟᆼ"), ("em", "엠"),
            ("từng", "뜽"), ("xúc", "쑥"), ("bất", "`벝"), ("thường", "트ᄋힺᆼ"), ("anh", "아ᅙᅵ"), ("hỏi", "ᄒᆟ이"),
            ("biết", "`비엍"), ("làm", "람"), ("gì", "ᅀᅵ"), ("khi", "ᅘᅵ"), ("người", "ᅌᅳᆼᄋힺ이"), ("yêu", "ᅙᅲ"),
            ("đã", "`다"), ("chia", "치어"), ("mang", "망"), ("theo", "태의"), ("con", "ᄁᆟᆫ"), ("tim", "띰"), ("của", "꾸어"),
            ("nói", "ᄂᆟ이"), ("câu", "꺼우"), ("sao", "샤의"), ("không", "ᅘᅩᆼ"), ("nhận", "년"), ("ra", "ᅀᅡ"),
            ("sau", "셔의"), ("bao", "`바의"), ("nhiêu", "ᄂᆛ우"), ("ngày", "ᅌᅢ이"), ("qua", "꿔"), ("luôn", "루ᅙᆞᆫ"),
            ("gần", "거ퟞ"), ("như", "ᄂퟃ"), ("đành", "`단ᇹ"), ("vội", "ᄫᅩ이"), ("mới", "ᄆힺ이"), ("đâu", "`더우"),
            ("hôm", "홈"), ("quan", "꿘"), ("tâm", "떰"), ("giống", "ᅀᅭᆼ"), ("tuy", "뚜이"), ("đến", "`덴"), ("tựa", "뜨어"),
            ("vai", "ᄫᅡ이"), ("một", "뫁"), ("mình", "민ᇹ"), ("lần", "런"), ("muốn", "무ᅙᆞᆫ"), ("lấy", "레이"),
            ("rằng", "ᅀᅡᆼ"), ("thương", "트ᄋힺᆼ"), ("rất", "ᅀᅥᇀ"), ("này", "내이"), ("chung", "충"), ("lối", "로이"),
            ("lời", "ᄅힺ이"), ("vẫn", "ᄫᅥᆫ"),
            // 원고와 다르게 규칙대로 두기로 한 판례 (사용자 지정 2026-12-20): 원고 따이 ᅘᆟᆿ 꺔 챵 넘 뭔 테으 뤼
            ("tay", "때이"), ("khóc", "ᅘᆟᆨ"), ("cảm", "깜"), ("chẳng", "창"), ("nắm", "남"), ("muộn", "무ᅙᆞᆫ"), ("thể", "테"), ("ly", "리"),
            // 원고에 예가 없는 ach êch ich (같은 날): 액 엑 익
            ("sách", "색"), ("lệch", "렉"), ("thích", "틱"),
        ] {
            if j(w) != jamo(want) {
                bad.push(format!("{w}: {} (원고 {want})", read(w, false)[0].text));
            }
        }
        assert!(bad.is_empty(), "{bad:#?}");
    }

    #[test]
    fn english_in_the_lyrics_stays_english() {
        let v = JeongeumViet::for_lyrics("Trong lòng em giờ đây từng cảm xúc bất thường But I just can't say, oh");
        for w in ["but", "i", "just", "can", "say", "oh"] {
            assert!(!v.claims(w), "{w}");
        }
        for w in ["trong", "lòng", "em", "thường"] {
            assert!(v.claims(w), "{w}");
        }
        assert!(!JeongeumViet::for_lyrics("hello em anh").claims("em"));
    }

    #[test]
    fn hanoi_sounds() {
        let s = |w: &str| {
            let y = &read(w, false)[0];
            (y.onset.iter().map(|s| s.ipa.clone()).collect::<Vec<_>>().join(""), y.nucleus.ipa.clone(), y.coda.iter().map(|s| s.ipa.clone()).collect::<String>())
        };
        assert_eq!(s("anh"), ("ʔ".into(), "ɐɪ".into(), "ŋ".into()));
        assert_eq!(s("không"), ("x".into(), "əʊ".into(), "ŋ".into()));
        assert_eq!(s("người"), ("ŋ".into(), "ɯəɪ".into(), "".into()));
        assert_eq!(s("qua"), ("kw".into(), "a".into(), "".into()));
        assert_eq!(s("giờ"), ("z".into(), "ɤ".into(), "".into()));
        assert_eq!(s("thương"), ("t".into(), "ɯə".into(), "ŋ".into()));
    }
}

