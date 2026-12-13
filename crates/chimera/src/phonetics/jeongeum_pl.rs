//! 폴란드어 → 正音 (《正音으로 듣고쓰다》 216–218쪽, hun-min.com/?p=384; 구분 표기 재정리 사용자 지정 2026-12-06).
//!
//! 가나·데바나가리 처리기와 같은 방식: 음절 글자는 正音 표기로 보이고 (화면은 북쪽 조각 ⊙ 이 켜졌을 때 正音, 꺼져 있으면 철자 그대로),
//! 소리는 폴란드어 음가로 낸다. 폴란드어 글자(ą ć ę ł ń ś ź ż)가 하나라도 든 가사, 또는 동쪽 조각(ɨ ㅣ, MARK_I)이
//! 켜진 가사는 로마자 낱말 전부를 폴란드어로 읽는다 (`whole`). ó 는 스페인어(corazón)·헝가리어 등에도 있어 신호로 쓰지 않는다.
//!
//! 표기:
//! - 모음 a ㅏ · e ㅔ · i ㅣ · o ᆟ · u ó ㅜ · y ᆜ ([ɨ]; 자음 없이 ᅙᆜ) · ą ᆟ+비음 · ę ㅐ+비음.
//!   ą ę 의 비음은 뒤 자음을 따른다: b p 앞 ㅁ, c cz d dz dż t 앞 ㄴ, ć dź 앞 ㄴㆆ ([ɲ]: 앤ᇹ), g k 앞 ㅇ([ŋ]),
//!   l ł 앞 구강모음; 마찰음 앞과 낱말 끝은 비모음 ą ㅗᇰ (프랑스어 on 과 같은 표기) · ę ㅐᇰ, 다만 낱말 끝 ę 는 [ɛ] (imię 이미애).
//! - 자음 p ㅍ · b ㅂ · t ㅌ · d ㄷ · k ㅋ · g ㄱ · f ㆄ · w ㅸ(무성 ㆄ) · s ㅅ · z ㅿ · c ㅊ · dz ㅈ · m ㅁ · n ㄴ ·
//!   h ch ㆅ · r ᄛ · l ㄹㄹ (Ale 알레; 어두 ㄹ) · ł [w] ㅜ 계열 · j ㅑ ㅖ ㅛ ㅠ.
//! - 치음 · 경구개음 · 권설음은 글자가 갈린다:
//!   | 계열 | 모음 앞 | y 앞 | 자음 앞·낱말 끝 |
//!   | 치음 s z c dz | 사 ᅀᅡ 차 자 | ᄉᆜ ᅀᆜ ᄎᆜ ᄌᆜ | 스 ᅀᅳ 츠 즈 |
//!   | 경구개 ś ź ć dź ń (si zi ci dzi ni) | y계 중성 한 블록 샤 ᅀᅣ 챠 쟈 냐 (i 앞 시 ᅀᅵ 치 지 니) | | ᄉᆛ ᅀᆛ ᄎᆛ ᄌᆛ ᄂᆛ |
//!   | 권설 sz ż·rz cz dż | y계 중성 + 종성 ㅿ: 샤ᇫ ᅀᅨᇫ 챠ᇫ 쟈ᇫ (치ᇫ 꼴); u·ó 앞은 ᄉᆗ ᅀᆗ ᄎᆗ ᄌᆗ | ᄉᆜᇫ ᅀᆜᇫ ᄎᆜᇫ ᄌᆜᇫ | 싀 ᅀᅴ 츼 즤 (북경어 shi zhi chi 처럼) |
//!   trz drz 는 한 자음 cz dż (trzy ᄎᆜᇫ, drzewo 제ᇫᄫᆟ). 권설 음절에 받침이 더 서면 겹받침 ᇈ ᇗ ᇟ ᇲ (szyn ᄉᆜᇈ): 正音은 음절 단위로 권설 성향을 더하므로 겹쳐도 된다.
//!   ᇫ 와 겹칠 받침 글자가 없으면 (ㅇ, ㄴㆆ) 권설 자음을 제 블록으로 (츼 + 앵).
//!   낱말 끝에서 무성음이 된 ź dź 는 ś ć 와 같은 ᄉᆛ ᄎᆛ.
//! - ł: 모음 앞이 아니면 앞 블록의 종성 ㅱ (grał 그ᄛᅡᇢ, jabłko 야브ᇢᄏᆟ; 받침 자리가 차 있으면 '우').
//! - 자음 + ł + 모음은 두 블록: 자음의 ㅡ 블록 + 워 웨 와 (krzesło 크세ᇫ스워, złe ᅀᅳ웨); y·u 앞은 자음+ㅜ (błysk 부ᅙᆜ스크).
//! - 자음 + i + 모음 (pie kie wie): 자음+ㅣ 블록, 이어 모음 (ᄫᅵ에, 피앤); 모음 없는 자음은 ㅡ 블록 (브 크 스).
//! - rz 도 소리대로 적는다: 무성음 뒤 [ʂ] 는 ㅅ (krzesło 크세ᇫ스워, przy 프ᄉᆜᇫ; 사용자 지정 2026-12-07, 그 전에는 글자를 ᅀ 로 두었다).
//!
//! 소리: a [a] · e [ɛ] · i [i] · o [ɔ] · u [u] · y [ɨ]; 낱말 끝과 무성음 앞의 유성 장애음은 무성음이 되고
//! (역행 동화), w 와 rz 는 앞 무성음을 따른다 (twarz [tf], krzesło [kʂ]); 모음 없는 낱말(w z)은 뒤 낱말에 붙는다.

use super::syllables::FrontEnd;
use super::{Segment, Syllable};

pub fn is_polish_letter(c: char) -> bool {
    matches!(c, 'ą' | 'ć' | 'ę' | 'ł' | 'ń' | 'ó' | 'ś' | 'ź' | 'ż' | 'Ą' | 'Ć' | 'Ę' | 'Ł' | 'Ń' | 'Ó' | 'Ś' | 'Ź' | 'Ż')
}

/// 가사가 폴란드어라는 신호인 글자: 폴란드어 글자에서 ó 를 뺀 것 (스페인어 corazón, 헝가리어, 체코어에도 있다).
pub fn is_polish_signal(c: char) -> bool {
    is_polish_letter(c) && !matches!(c, 'ó' | 'Ó')
}

/// `whole`: 가사 어딘가에 폴란드어 글자가 있어, 로마자 낱말을 모두 폴란드어로 읽는다.
pub struct JeongeumPolish {
    pub whole: bool,
    /// 가사에 sz cz rz 가 든 낱말 (그 낱말은 폴란드어로 읽는다) 이 있다: 그 앞의 모음 없는 w z 도 폴란드어의
    /// 전치사로 읽는다 (W Szczebrzeszynie 의 W 는 영어 글자 이름 '더블유' 가 아니다; 사용자 지정 2026-12-09)
    pub digraphs: bool,
    /// 가사에 폴란드어가 쓰지 않는 라틴 글자 (č š ž đ ő ű ė ų ä ü ß á é …) 가 있어, 자동 인식으로는 폴란드어로
    /// 읽지 않는다 (동쪽 조각이 켜져 있으면 예외)
    pub off: bool,
}

impl JeongeumPolish {
    /// 이 가사를 읽을 폴란드어 처리기. `fixed`: 동쪽 조각(ɨ ㅣ)이 켜져 폴란드어로 고정됐다.
    ///
    /// 자동 인식 (사용자 지정 2026-12-09: 스위치 조각에 신경 쓰지 않아도 가사의 언어가 최대한 맞게):
    /// 폴란드어 글자 (ą ć ę ł ń ś ź ż) 가 있거나, sz cz rz dz 가 든 낱말은 폴란드어다. 다만 폴란드어가 쓰지 않는
    /// 라틴 글자가 하나라도 있으면 다른 언어로 본다: 헝가리어 (sz 가 [s]; ő ű á é), 크로아티아어·세르비아어
    /// (ć 와 함께 č š ž đ), 리투아니아어 (ą ę 와 함께 ė į ų ū), 독일어 (rz; ä ö ü ß), 체코어·슬로바키아어 (y 가 [i];
    /// č ř ě ů ý). 폴란드어 가사에는 이 글자들이 나오지 않는다.
    pub fn for_lyrics(text: &str, fixed: bool) -> Self {
        if !fixed && text.chars().any(is_foreign_latin) {
            return JeongeumPolish { whole: false, digraphs: false, off: true };
        }
        let digraphs = text.split(|c: char| !c.is_alphabetic()).any(|w| has_digraph(w));
        JeongeumPolish { whole: fixed || text.chars().any(is_polish_signal), digraphs, off: false }
    }
}

/// 폴란드어가 쓰지 않는 라틴 글자: 발음 구별 부호가 붙은 라틴 글자 (라틴-1 보충, 확장 A·B) 가운데 폴란드어
/// 글자 (ą ć ę ł ń ó ś ź ż) 가 아닌 것.
fn is_foreign_latin(c: char) -> bool {
    matches!(c, '\u{C0}'..='\u{24F}') && c.is_alphabetic() && !is_polish_letter(c)
}

/// sz cz rz dz: 폴란드어 낱말의 신호 (dz: odznaka nadzór, 영어에는 드물다; 사용자 지정 2026-12-09)
fn has_digraph(word: &str) -> bool {
    let w = word.to_lowercase();
    ["sz", "cz", "rz", "dz"].iter().any(|d| w.contains(d))
}

#[derive(Clone, Copy, PartialEq)]
struct Ph {
    /// 접두사 끝 d (D_SPLIT): 사전 IPA 의 '.' 처럼 앞 음절에서 끝난다 (ɔd.ʐɨ)
    brk: bool,
    /// 자음의 IPA, 모음은 철자 (a e i o u y ą ę)
    k: &'static str,
    vowel: bool,
    /// ą ę 의 비음 받침 글자 (모음), 또는 그 비음 자음 자체 (자음: 글자는 모음 블록에 이미 있다)
    nasal: Option<char>,
    /// rz: 동화에서 따르기만 하고 이끌지 않는다 (krzesło [kʂ], brzmi [bʐ]); 글자는 소리대로
    rz: bool,
    /// 모음 앞 i 에서 온 [j]: 앞 자음을 구개음화한다 (소리만; PR #139 의 규칙: pies [pʲɛs], kiedy [cɛdɨ])
    soft: bool,
}

fn c(k: &'static str) -> Ph {
    Ph { k, vowel: false, nasal: None, rz: false, soft: false, brk: false }
}
fn v(k: &'static str) -> Ph {
    Ph { k, vowel: true, nasal: None, rz: false, soft: false, brk: false }
}

/// rz 가 한 소리가 아니라 r 와 z 인 낱말 (marznąć, zamarzać): 원본 저장소 PR #139 (alpatrykos) 의 목록
const RZ_SPLIT: &[&str] = &["marzn", "marzł", "zamarza", "tarzan"];

/// 접두사 od- pod- nad- 의 d 가 뒤 z ż rz ź 와 한 소리(dz dż dź)가 되지 않는 낱말.
/// 판단은 사전의 음절 경계다 (사용자 지정 2026-12-10): 사전 IPA 가 d 뒤에 '.' 를 찍으면 (강세 음절 앞에서는
/// '.' 자리에 강세표 ˈ 가 온다: odżywić /ɔdˈʐɨ.vit͡ɕ/ od‧ży‧wić, odżyć /ˈɔd.ʐɨt͡ɕ/) 그 d 는 '드' 한 블록
/// (ɔd. = ᄋᆟ드, pɔd. = ᄑᆟ드); 경계가 d 앞이면 한 소리 (podzielić /pɔˈd͡ʑɛ.lit͡ɕ/ po‧dzie‧lić, nadzieja).
/// 正音 은 한 음절을 한 글자로 적으므로 사전의 음절 경계가 곧 글자의 경계다.
///
/// ż 앞은 목록이 필요 없다: 낱말 첫머리의 접두사 + ż 는 언제나 경계다 (D_PREFIX; 맞춤법 사전
/// dictionary-pl 에서 그렇게 시작하는 줄기 306개가 모두 접두사 + ż 였다: odżyć odżegnać podżegać
/// nadżerka przedżołądek …). 한 소리 dż 는 낱말 안의 żdż (miażdżyć) 와 외래어 (dżem brydż Tadżyk) 에만 있다.
const D_PREFIX: &[&str] = &["od", "pod", "nad", "przed", "spod", "znad", "sprzed", "ponad", "śród"];

/// z rz 앞과 낱말 안 (współodżywianie) 은 철자로 알 수 없어 줄기 목록으로: '|' 가 경계 자리.
/// 위키낱말사전의 음절 나눔으로 확인한 줄기만 넣는다 (2026-12-10; pod|zwrotnik 은 사용자가 준 IPA).
const D_SPLIT: &[&str] = &[
    "od|ży", "od|rzuc", "od|rzut", "od|rzec", "od|zew", "od|zysk", "od|zyw",
    "od|znak", "od|znacz", "od|zwycza", "od|zwierciedl",
    "pod|rzuc", "pod|rzęd", "pod|zwrotnik", "pod|ziem", "pod|zesp",
    "nad|zór", "nad|zor", "nad|zwycza", "nad|ziem", "nad|rzęd",
];

fn is_vowel_letter(ch: char) -> bool {
    matches!(ch, 'a' | 'ą' | 'e' | 'ę' | 'o' | 'ó' | 'u' | 'y' | 'i')
}

fn phonemes(word: &str) -> Vec<Ph> {
    let cs: Vec<char> = word.chars().flat_map(|x| x.to_lowercase()).filter(|x| x.is_alphabetic()).collect();
    let mut out = Vec::new();
    let mut i = 0;
    let at = |i: usize, s: &str| s.chars().enumerate().all(|(j, x)| cs.get(i + j) == Some(&x));
    // marznąć 의 rz 는 r + z (PR #139): 목록의 줄기 안에 있는 rz 의 r 자리
    let mut rz_split = Vec::new();
    for stem in RZ_SPLIT {
        let st: Vec<char> = stem.chars().collect();
        let r = st.windows(2).position(|x| x == ['r', 'z']).unwrap_or(0);
        for (k, win) in cs.windows(st.len()).enumerate() {
            if win == st.as_slice() {
                rz_split.push(k + r);
            }
        }
    }
    // od|znaka: 접두사 d 의 자리 (D_SPLIT)
    let mut d_split = Vec::new();
    for stem in D_SPLIT {
        let cut = stem.chars().position(|x| x == '|').unwrap_or(0);
        let st: Vec<char> = stem.chars().filter(|&x| x != '|').collect();
        for (k, win) in cs.windows(st.len()).enumerate() {
            if win == st.as_slice() {
                d_split.push(k + cut - 1);
            }
        }
    }
    // 낱말 첫머리의 (nie-, współ-) 접두사 + ż: 언제나 경계 (D_PREFIX)
    let lead = if at(0, "nie") { 3 } else if at(0, "współ") { 5 } else { 0 };
    for pre in D_PREFIX {
        let n = lead + pre.chars().count();
        if at(lead, pre) && cs.get(n) == Some(&'ż') {
            d_split.push(n - 1);
        }
    }
    while i < cs.len() {
        if d_split.contains(&i) {
            out.push(Ph { brk: true, ..c("d") });
            i += 1;
            continue;
        }
        // ci si zi ni dzi: 모음 앞에서는 i 가 구개음 표지일 뿐, 자음 앞·끝에서는 모음 i 도 된다
        let soft = [("dzi", "dʑ"), ("ci", "tɕ"), ("si", "ɕ"), ("zi", "ʑ"), ("ni", "ɲ")].into_iter().find(|(s, _)| at(i, s));
        if let Some((s, k)) = soft {
            out.push(c(k));
            let n = s.chars().count();
            let next_vowel = cs.get(i + n).is_some_and(|&x| is_vowel_letter(x) && x != 'i' && x != 'y');
            i += if next_vowel { n } else { n - 1 };
            continue;
        }
        // trz drz 는 한 자음 cz dż (사용자 지정 2026-12-06: trzy ≈ czy, drzewo ≈ dżem);
        // tsz 도 cz (사용자 지정 2026-12-09: najświętsze …얜쳬ᇫ)
        let tri = [("trz", "tʂ"), ("drz", "dʐ"), ("tsz", "tʂ")].into_iter().find(|(s, _)| at(i, s));
        if let Some((_, k)) = tri {
            out.push(c(k));
            i += 3;
            continue;
        }
        let di = [("ch", "x"), ("cz", "tʂ"), ("dź", "dʑ"), ("dż", "dʐ"), ("dz", "dz"), ("rz", "ʐ"), ("sz", "ʂ")]
            .into_iter()
            .find(|(s, _)| at(i, s) && !(*s == "rz" && rz_split.contains(&i)));
        if let Some((s, k)) = di {
            out.push(Ph { rz: s == "rz", ..c(k) });
            i += 2;
            continue;
        }
        let ch = cs[i];
        i += 1;
        if ch == 'x' {
            out.push(c("k"));
            out.push(c("s"));
            continue;
        }
        out.push(match ch {
            'a' => v("a"),
            'e' => v("e"),
            'o' => v("o"),
            'u' | 'ó' => v("u"),
            'y' => v("y"),
            'ą' => v("ą"),
            'ę' => v("ę"),
            // 모음 앞의 i 는 [j] (pie [pjɛ])
            'i' if cs.get(i).is_some_and(|&x| is_vowel_letter(x) && x != 'i') => Ph { soft: true, ..c("j") },
            'i' => v("i"),
            'p' => c("p"),
            'b' => c("b"),
            't' => c("t"),
            'd' => c("d"),
            'k' | 'q' => c("k"),
            'g' => c("g"),
            'f' => c("f"),
            'w' | 'v' => c("v"),
            's' => c("s"),
            'z' => c("z"),
            'c' => c("ts"),
            'ć' => c("tɕ"),
            'ś' => c("ɕ"),
            'ź' => c("ʑ"),
            'ż' => c("ʐ"),
            'ń' => c("ɲ"),
            'm' => c("m"),
            'n' => c("n"),
            'l' => c("l"),
            'r' => c("r"),
            'ł' => c("w"),
            'j' => c("j"),
            'h' => c("x"),
            _ => continue,
        });
    }
    // 겹자음 (ll nn): 모음 앞이 아니면 하나로 (moll)
    let mut i = 1;
    while i < out.len() {
        if !out[i].vowel && out[i] == out[i - 1] && out.get(i + 1).is_none_or(|n| !n.vowel) {
            out.remove(i);
        } else {
            i += 1;
        }
    }
    out
}

fn voiceless(k: &str) -> Option<&'static str> {
    Some(match k {
        "b" => "p",
        "d" => "t",
        "g" => "k",
        "v" => "f",
        "z" => "s",
        "ʐ" => "ʂ",
        "ʑ" => "ɕ",
        "dz" => "ts",
        "dʐ" => "tʂ",
        "dʑ" => "tɕ",
        _ => return None,
    })
}
fn voiced(k: &str) -> Option<&'static str> {
    Some(match k {
        "p" => "b",
        "t" => "d",
        "k" => "g",
        "f" => "v",
        "s" => "z",
        "ʂ" => "ʐ",
        "ɕ" => "ʑ",
        "ts" => "dz",
        "tʂ" => "dʐ",
        "tɕ" => "dʑ",
        _ => return None,
    })
}
fn obstruent(k: &str) -> bool {
    voiceless(k).is_some() || voiced(k).is_some() || k == "x"
}

/// 유성·무성 동화: 장애음 무리는 마지막 장애음을 따르고 (w rz 는 따르기만 한다), 낱말 끝은 무성음.
fn assimilate(ps: &mut [Ph]) {
    let mut i = 0;
    while i < ps.len() {
        if ps[i].vowel || !obstruent(ps[i].k) {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < ps.len() && !ps[j].vowel && obstruent(ps[j].k) {
            j += 1;
        }
        let at_end = j == ps.len();
        let run = &mut ps[i..j];
        let single = run.len() == 1;
        // w 와 rz 는 따르기만 한다. ż 는 이끈다 (także [tagʐɛ]: 그 전에는 ż 도 빼서 [takʂɛ] 였다)
        let leader = run.iter().rev().find(|p| !(p.k == "v" || p.rz) || single).map(|p| p.k);
        let make_voiced = if at_end {
            false
        } else {
            match leader {
                Some(k) => voiceless(k).is_some(),
                None => true,
            }
        };
        for p in run.iter_mut() {
            if make_voiced {
                if let Some(x) = voiced(p.k) {
                    p.k = x;
                }
            } else if let Some(x) = voiceless(p.k) {
                p.k = x;
            }
        }
        i = j;
    }
}

/// ą ę 의 비음: 뒤 소리에 따라 비음 자음을 세우거나 비모음으로.
/// k g 앞 n 은 [ŋ], 받침 ㅇ 으로 소리대로 (사용자 지정 2026-12-08: Szymankowszczyzna ᄉᆜᇫ망ᄏᆟ…, bank 방크).
/// 표준 폴란드어에서 형태소 안은 규칙적이고, ę ą + k g 의 ᆼ 과 같은 소리다.
fn velar_n(ps: &mut [Ph]) {
    for i in 0..ps.len().saturating_sub(1) {
        if !ps[i].vowel && ps[i].k == "n" && ps[i].nasal.is_none() && matches!(ps[i + 1].k, "k" | "g") {
            ps[i].k = "ŋ";
        }
    }
}

fn nasals(ps: Vec<Ph>) -> Vec<Ph> {
    let mut out = Vec::with_capacity(ps.len() + 2);
    for (i, p) in ps.iter().enumerate() {
        if !(p.vowel && matches!(p.k, "ą" | "ę")) {
            out.push(*p);
            continue;
        }
        let (tail, cons) = match ps.get(i + 1).map(|n| n.k) {
            None if p.k == "ę" => (None, None),
            Some("l" | "w") => (None, None),
            Some("p" | "b") => (Some('ᆷ'), Some("m")),
            Some("t" | "d" | "ts" | "dz" | "tʂ" | "dʐ") => (Some('ᆫ'), Some("n")),
            Some("tɕ" | "dʑ") => (Some('ᆫ'), Some("ɲ")),
            Some("k" | "g") => (Some('ᆼ'), Some("ŋ")),
            _ => (Some('ᇰ'), None),
        };
        out.push(Ph { nasal: tail, ..*p });
        if let Some(k) = cons {
            out.push(Ph { k, vowel: false, nasal: tail, rz: false, soft: false, brk: false });
        }
    }
    out
}

fn lead(k: &str) -> char {
    match k {
        "p" => 'ᄑ',
        "b" => 'ᄇ',
        "t" => 'ᄐ',
        "d" => 'ᄃ',
        "k" => 'ᄏ',
        "g" => 'ᄀ',
        "f" => 'ᅗ',
        "v" => 'ᄫ',
        "s" | "ʂ" | "ɕ" => 'ᄉ',
        "z" | "ʐ" | "ʑ" => 'ᅀ',
        "ts" | "tʂ" | "tɕ" => 'ᄎ',
        "dz" | "dʐ" | "dʑ" => 'ᄌ',
        "m" => 'ᄆ',
        "n" | "ɲ" => 'ᄂ',
        "l" => 'ᄅ',
        // r 은 ᄛ: l 의 ㄹ 과 가른다 (사용자 지정 2026-12-06; 어두에서 lak 과 rak 이 둘 다 라크였다)
        "r" => 'ᄛ',
        "x" => 'ᅘ',
        _ => 'ᄋ',
    }
}

/// 모음 없이 선 자음의 블록. 권설음은 북경어 shi zhi chi (싀 즤 츼) 처럼 ㅢ 로 (사용자 지정 2026-12-06),
/// 경구개음은 ᆛ, 그 밖은 ㅡ.
fn alone(k: &str) -> String {
    match k {
        "ʂ" => "싀".into(),
        "tʂ" => "츼".into(),
        "ʐ" => "ᅀᅴ".into(),
        "dʐ" => "즤".into(),
        "tɕ" | "dʑ" | "ɕ" | "ʑ" | "ɲ" => format!("{}ᆛ", lead(k)),
        "w" => "우".into(),
        "j" => "이".into(),
        // 모음 없는 w [v] [f] 는 ᄫᅳ ᅗᅳ 대신 낱자 ㅸ ㆄ: 더 간결한 기본형 (사용자 지정 2026-12-09: wziąć ㅸᅀᅯᆫᇹᄎᆛ)
        "v" => "ㅸ".into(),
        "f" => "ㆄ".into(),
        _ => format!("{}ᅳ", lead(k)),
    }
}

fn retroflex(k: &str) -> bool {
    matches!(k, "ʂ" | "tʂ" | "ʐ" | "dʐ")
}
fn palatal(k: &str) -> bool {
    matches!(k, "tɕ" | "dʑ" | "ɕ" | "ʑ" | "ɲ")
}

/// 권설 음절의 받침: 받침이 없으면 ᇫ, 있으면 ᇫ 와 겹친 겹받침 (사용자 지정 2026-12-06: szyn ᄉᆜᇈ). 겹받침 글자가
/// 없는 받침이면 None: 권설 자음을 제 블록으로 쓴다.
/// 경구개음 뒤 모음의 y계 중성 (사용자 지정 2026-12-07: cia 챠, nie 녜). 철자 i 로 경구개가 된 자음 + o 와 구강 ą (ᆟ)
/// 는 자음이 유성 (ź dź ń) 이면 ㅕ, 무성 (ś ć) 이면 ㅝ (사용자 지정 2026-12-09: wziąć ㅸᅀᅧᆫᇹᄎᆛ, anioł 아녀ᇢ /
/// siostra 숴스트ᄛᅡ, miesiąc 미에숸츠, pociąg ᄑᆟ췅크); ą 의 비모음 ㅗ 는 ㅛ (wciąż ㆄ쵸ᇰ싀).
fn palatal_vowel(k: &str, vk: &str, v: char) -> char {
    match (vk, v) {
        (_, 'ᅩ') => 'ᅭ',
        ("o" | "ą", _) if matches!(k, "ɕ" | "tɕ") => 'ᅯ',
        ("o" | "ą", _) => 'ᅧ',
        _ => with_j(vk),
    }
}

/// 권설음 뒤 모음의 y계 중성 (사용자 지정 2026-12-07: cze 쳬ᇫ). 다만 o 와 구강 ą 는 y 없이 ᆟ 그대로, 종성 ㅿ 이
/// 권설 표지 (사용자 지정 2026-12-08: żona ᅀᆟᇫ나, czoło ᄎᆟᇫ워, rząd ᅀᆟᇈ트); ą 의 비모음 ㅗ 는 ㅛ (chrząszcz).
fn retroflex_vowel(vk: &str, v: char) -> char {
    match (vk, v) {
        (_, 'ᅩ') => 'ᅭ',
        ("o" | "ą", _) => 'ᆟ',
        _ => with_j(vk),
    }
}

/// 권설음 뒤 y 의 중성: 모두 ᆜ (사용자 지정 2026-12-07: rzy ży 도 ᅀᆜᇫ — 잠시 ᅀᅴᇫ 였던 것은 사용자 오기)
fn y_after_retroflex(_k: &str) -> char {
    'ᆜ'
}

/// 블록 끝에 받침 하나를 더한다. 받침이 이미 있으면 None. 완성형은 풀어서 붙인다 (옛한글 받침 ᇢ 도 되게).
fn add_tail(text: &str, tail: char) -> Option<String> {
    let mut cs: Vec<char> = text.chars().collect();
    let lastc = *cs.last()?;
    let u = lastc as u32;
    if (0xAC00..=0xD7A3).contains(&u) {
        if (u - 0xAC00) % 28 != 0 {
            return None;
        }
        let i = u - 0xAC00;
        cs.pop();
        cs.push(char::from_u32(0x1100 + i / 588)?);
        cs.push(char::from_u32(0x1161 + (i % 588) / 28)?);
    } else if !(('\u{1161}'..='\u{11A7}').contains(&lastc) || ('\u{D7B0}'..='\u{D7C6}').contains(&lastc)) {
        return None;
    }
    cs.push(tail);
    Some(cs.into_iter().collect())
}

/// ㅇ 받침은 한 글자 겹받침이 없어 ᇫ + ᆼ 두 자모로 적는다: 정키 글꼴(jeongeum-hangul)이 이 둘을 겹종성 ㅿㅇ
/// 한 글리프로 합친다 (사용자 지정 2026-12-08: dżyngiel ᄌᆜᇫᆼ기엘).
fn retroflex_tail(tail: Option<char>) -> Option<&'static str> {
    match tail {
        None => Some("ᇫ"),
        // ć dź 앞 [ɲ] (받침 ㄴㆆ) 도 ᇈ: 종성 ㅿ ㄴ ㆆ 셋은 붐벼서 ㆆ 을 빼고 그 구개성을 중성의 j 로 옮긴다
        // (사용자 지정 2026-12-09: żąć ᅀᅧᇈᄎᆛ, żęcie ᅀᅤᇈ쳬)
        Some('ᆫ') => Some("ᇈ"),
        Some('ᆯ') => Some("ᇗ"),
        Some('ᆷ') => Some("ᇟ"),
        Some('ᇰ') => Some("ᇲ"),
        Some('ᆼ') => Some("ᇫᆼ"),
        _ => None,
    }
}

fn plain(vk: &str) -> char {
    match vk {
        "a" => 'ᅡ',
        "e" => 'ᅦ',
        "i" => 'ᅵ',
        "o" | "ą" => 'ᆟ',
        "u" => 'ᅮ',
        "ę" => 'ᅢ',
        _ => 'ᆜ',
    }
}
fn with_j(vk: &str) -> char {
    match vk {
        "a" => 'ᅣ',
        "e" => 'ᅨ',
        "o" | "ą" => 'ᅭ',
        "u" => 'ᅲ',
        "ę" => 'ᅤ',
        other => plain(other),
    }
}
fn with_w(vk: &str) -> char {
    match vk {
        "a" => 'ᅪ',
        "e" => 'ᅰ',
        "o" | "ą" => 'ᅯ',
        "i" | "u" => 'ᅱ',
        "ę" => 'ᅫ',
        other => plain(other),
    }
}

fn compose(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let l = |x: char| ('\u{1100}'..='\u{1112}').contains(&x);
    let vw = |x: char| ('\u{1161}'..='\u{1175}').contains(&x);
    let t = |x: char| ('\u{11A8}'..='\u{11C2}').contains(&x);
    match cs[..] {
        [a, b] if l(a) && vw(b) => char::from_u32(0xAC00 + (a as u32 - 0x1100) * 588 + (b as u32 - 0x1161) * 28).map(String::from).unwrap_or(s.into()),
        [a, b, d] if l(a) && vw(b) && t(d) => char::from_u32(0xAC00 + (a as u32 - 0x1100) * 588 + (b as u32 - 0x1161) * 28 + (d as u32 - 0x11A7)).map(String::from).unwrap_or(s.into()),
        _ => s.to_string(),
    }
}

/// 소리: 권설 sz ż/rz cz dż 는 엔진의 후치경음 [ʃ ʒ tʃ dʒ] 로 낸다. 엔진의 권설음은 폴란드인의 것보다
/// 6-8 dB 약해 뭉개지게 들려서다 (원본 저장소 PR #139, 폴란드어 화자가 듣고 정함; 사용자 지정 2026-12-09).
/// 正音 글자는 그대로 권설 (싀 쳬ᇫ ᅀᆜᇫ): 글자는 `k` 의 ʂ ʐ tʂ dʐ 로 정해진다.
fn ipa(k: &'static str) -> Segment {
    let k = match k {
        "ʂ" => "ʃ",
        "ʐ" => "ʒ",
        "tʂ" => "tʃ",
        "dʐ" => "dʒ",
        other => other,
    };
    match k {
        "r" => Segment::new("ɾ"),
        // 무성 파열·파찰음의 기식은 엔진 기본값(원본 키메라) 그대로 둔다 (사용자 지정 2026-12-12). 그 전에는 기식 없음으로
        // 냈는데, 이 엔진에서는 터진 뒤의 기식 잡음이 닫는 자리의 단서라서 p t k 와 kie 의 [c] 가 모두 [d] 처럼 들렸다.
        // 동쪽 조각이 켜지면 p t k 만 영어보다 약한 기식 (`polish_stop`)
        "p" | "t" | "k" => polish_stop(k),
        _ => Segment::new(k),
    }
}

/// 동쪽 조각(MARK_I)을 켠 폴란드어 p t k (와 kie 의 [c]) 의 기식: 30 ms (사용자 지정 2026-12-13). 폴란드어 무성
/// 파열음의 VOT 는 영어보다 짧다 (보고된 평균 34 ms). 엔진에서 30 ms 아래는 30 ms 와 같은 소리이고, 그 아래의
/// '기식 없음'은 닫는 자리의 단서가 사라져 [d] 처럼 들린다. 동쪽 off 면 엔진 기본값. 파찰음은 늘 엔진 기본값
const EAST_VOT: f64 = 0.03;

fn polish_stop(k: &str) -> Segment {
    let s = Segment::new(k);
    if super::jeongeum::mark(super::jeongeum::MARK_I) {
        Segment { aspirated: Some(true), vot: Some(EAST_VOT), ..s }
    } else {
        s
    }
}

/// 모음 앞 i 가 앞 자음에 주는 소리 (PR #139): 순음·l·ch 는 구개음화 (pies [pʲɛs]), k g 는 [c ɟ]
/// (kiedy [cɛdɨ]); 이때 [j] 는 따로 나지 않는다. t d r 은 [j] 를 그대로 둔다 (radio [radjɔ]).
/// 그 밖의 자음은 None.
fn softened(k: &str) -> Option<Segment> {
    match k {
        "p" | "b" | "m" | "f" | "v" | "l" | "x" => Some(Segment { palatalized: Some(true), ..ipa_owned(k) }),
        "k" => Some(Segment { ipa: "c".into(), ..polish_stop("k") }),
        "g" => Some(Segment::new("ɟ")),
        _ => None,
    }
}

fn ipa_owned(k: &str) -> Segment {
    match k {
        "p" => ipa("p"),
        "b" => ipa("b"),
        "m" => ipa("m"),
        "f" => ipa("f"),
        "v" => ipa("v"),
        "l" => ipa("l"),
        _ => ipa("x"),
    }
}

fn syllables(ps: &[Ph], prefix: usize) -> Vec<Syllable> {
    let vi: Vec<usize> = (0..ps.len()).filter(|&i| ps[i].vowel).collect();
    let mut out: Vec<Syllable> = Vec::new();
    // 앞 음절의 마지막 블록이 받침 없이 열려 있나 (l 의 겹ㄹ 표기용)
    let mut open = false;
    let mut start = 0;
    for (n, &i) in vi.iter().enumerate() {
        // 이 모음 뒤, 다음 모음 앞의 자음: ą ę 가 세운 비음과, 둘 이상일 때 첫 공명음은 이 음절의 받침
        let end = vi.get(n + 1).copied().unwrap_or(ps.len());
        let between = &ps[i + 1..end];
        let coda_n = if n + 1 == vi.len() {
            between.len()
        } else {
            let glued = between.first().is_some_and(|p| p.nasal.is_some()) as usize;
            // 공명음 + 자음은 받침과 초성으로 갈린다 (Ta-jem-ny, gar-dła); 자음 + j·w 는 한 초성 (i-mię)
            let rest = &between[glued..];
            let son = rest.len() >= 2 && matches!(rest[0].k, "m" | "n" | "ŋ" | "ɲ" | "l" | "r" | "w" | "j") && !(rest.len() == 2 && matches!(rest[1].k, "j" | "w"));
            let brk = rest.first().is_some_and(|p| p.brk);
            // 무성 파열음 뒤에 파열음·파찰음·비음이 오면 그 파열음까지가 앞 음절이다: 사전의 음절 나눔
            // (wód‧ka /vut.ka/, mat‧ka, pięk‧ny, chęt‧ny, od‧po‧wiedź, wszyst‧ko). 마찰음 s sz ś 앞도 같다
            // (lep‧szy /ˈlɛp.ʂɨ/, tak‧sów‧ka /takˈsuf.ka/). 유음·반모음과, 옛 r 인 rz·무성음 뒤 w [f] 앞은
            // 사전도 뒤 음절의 초성으로 둔다 (świa‧tło, sre‧bro, o‧przeć /ˈɔ.pʂɛt͡ɕ/, o‧krzyk, o‧twar‧ty)
            let closed = (0..rest.len().saturating_sub(1)).rev().find(|&j| {
                matches!(rest[j].k, "p" | "t" | "k")
                    && (matches!(rest[j + 1].k, "p" | "b" | "t" | "d" | "k" | "g" | "ts" | "dz" | "tʂ" | "dʐ" | "tɕ" | "dʑ" | "m" | "n" | "ŋ" | "ɲ" | "s" | "ɕ")
                        || (rest[j + 1].k == "ʂ" && !rest[j + 1].rz))
            });
            (glued + (son || brk) as usize).max(closed.map_or(0, |j| glued + j + 1))
        };
        let onset = &ps[start..i];
        let coda = &between[..coda_n];
        // 겹자음 nn: 앞 n 은 받침이 아니라 제 블록 '느' 이고 뒤 n 은 초성 (사용자 지정 2026-12-10, 들어 보고: Anna 아느나,
        // Kuchenne 쿠ᅘᅦ느네; 그 전에는 받침 + 느 안느나). 소리의 음절은 그대로 an na
        let double_n = start > 0 && ps[start - 1].k == "n" && ps[start - 1].nasal.is_none() && !ps[start - 1].vowel && onset.first().is_some_and(|p| p.k == "n");
        // 이 음절의 받침 n 이 그 앞 n 인가: 그러면 받침 글자로 적지 않는다 (다음 음절이 '느' 를 적는다)
        let n_block = coda_n == 1 && coda[0].k == "n" && coda[0].nasal.is_none() && ps.get(i + 2).is_some_and(|p| p.k == "n" && !p.vowel) && ps.get(i + 3).is_some_and(|p| p.vowel || matches!(p.k, "j"));
        start = i + 1 + coda_n;
        let vk = ps[i].k;

        // ---- 글자
        let mut blocks: Vec<String> = Vec::new();
        // 모음 없는 앞 낱말 (w z): 소리는 이 음절의 초성이지만 글자는 제 블록
        let pre = if n == 0 { prefix.min(onset.len()) } else { 0 };
        for p in &onset[..pre] {
            blocks.push(alone(p.k));
        }
        if double_n {
            blocks.push("느".into());
        }
        let onset_w = &onset[pre..];
        let glide = onset_w.last().filter(|p| matches!(p.k, "j" | "w")).map(|p| p.k);
        let cons = &onset_w[..onset_w.len() - glide.is_some() as usize];
        // 무성음 뒤 rz 는 [ʂ] 소리대로 ㅅ 계열 (trzcinie 는 trz = cz)
        for (ci, p) in cons.iter().take(cons.len().saturating_sub(1)).enumerate() {
            // 모음 앞이 아닌 ł 은 앞 블록의 종성 ㅱ (사용자 지정 2026-12-07: jabłko 야브ᇢᄏᆟ)
            if p.k == "w" && let Some(b) = blocks.last().and_then(|b| add_tail(b, 'ᇢ')) {
                *blocks.last_mut().unwrap() = b;
                continue;
            }
            // 초성 자리의 모음 없는 무성 파열음 p t k (사용자 지정 2026-12-10):
            // - 울림소리 l ł r m n ń 앞에서는 ㅡ 블록: 터지며 울림으로 넘어간다 (klasa 클라사, płyta 프ᇢᅙᆜ타, tronem 트…,
            //   knuć 크…). 그 블록이 겹ㄹ 의 ㄹ 과 ł 의 받침 ㅱ 도 받는다
            // - 무성 장애음 앞에서는 ㅡ 없이: 같은 무리의 앞 ㅡ 블록이 있으면 그 받침 (sprzedać 슾셰ᇫ다ᄎᆛ; most ᄆᆟ슽 과 같은
            //   꼴), 없으면 낱자 ㅍ ㅌ ㅋ (twym ㅌᅗᆜᆷ, krzesło ㅋ셰ᇫ스워, o‧przeć ᄋᆟㅍ셰ᇫᄎᆛ). 앞 음절의 받침으로는 보내지
            //   않는다: 사전이 그 앞에서 음절을 끊는다. 앞 낱말 (w z) 의 블록에도 붙이지 않는다
            let stop = match p.k {
                "p" => Some(('ᇁ', "ㅍ")),
                "t" => Some(('ᇀ', "ㅌ")),
                "k" => Some(('ᆿ', "ㅋ")),
                _ => None,
            };
            if let Some((tail, letter)) = stop
                && !matches!(cons[ci + 1].k, "l" | "w" | "r" | "m" | "n" | "ɲ" | "ŋ" | "j")
            {
                if ci > 0 && let Some(b) = blocks.last().and_then(|b| add_tail(b, tail)) {
                    *blocks.last_mut().unwrap() = b;
                } else {
                    blocks.push(letter.into());
                }
                continue;
            }
            blocks.push(alone(p.k));
        }
        // rz 도 소리대로: 무성음 뒤 [ʂ] 는 ㅅ (사용자 지정 2026-12-07: krzesło 크세ᇫ스워, przy 프ᄉᆜᇫ)
        let main = cons.last().map(|p| p.k);
        // 받침 글자: ą ę 의 비음, 아니면 첫 받침 자음이 l m n 일 때 그것
        let tail: Option<char> = ps[i].nasal.or(match coda.first().filter(|_| !n_block).map(|p| p.k) {
            Some("l") => Some('ᆯ'),
            Some("m") => Some('ᆷ'),
            Some("n") => Some('ᆫ'),
            Some("ŋ") => Some('ᆼ'),
            // 받침 자리의 ń [ɲ] 도 겹받침 ㄴㆆ (사용자 지정 2026-12-10: koń ᄏᆟᆫᇹ; 그 전에는 제 블록 ᄂᆛ 이라 koni 와 같았다)
            Some("ɲ") => Some('ᆫ'),
            _ => None,
        });
        let tail_from_coda = ps[i].nasal.is_none() && tail.is_some();
        // ć dź 앞 ą ę 의 [ɲ]: 받침 ㄴ 에 ㆆ 을 더한 겹받침 ㄴㆆ (사용자 지정 2026-12-06: 앤ᇹ; t 앞 [n] 은 앤)
        let palatal_n = coda.first().is_some_and(|p| p.k == "ɲ") && (ps[i].nasal.is_none() || (ps[i].nasal == Some('ᆫ') && coda[0].nasal.is_some()));
        let tails: String = match tail {
            Some(t) if palatal_n => format!("{t}ᇹ"),
            Some(t) => t.to_string(),
            None => String::new(),
        };
        // 모음 글자: ą 의 비모음은 ㅗ (ㅗᇰ, 사용자 지정 2026-12-06; ᆟᇰ 은 프랑스어 un 의 자리)
        let v = if vk == "ą" && ps[i].nasal == Some('ᇰ') { 'ᅩ' } else { plain(vk) };
        let bare = |v: char| format!("ᄋ{v}");
        // l 은 겹ㄹ: 앞 블록이 받침 없이 열려 있으면 거기에도 ㄹ (Ale 알레, blask 블라스크)
        if main == Some("l") {
            if let Some(b) = blocks.last_mut() {
                *b = regroup(b, 'ᆯ');
            } else if open && let Some(prev) = out.last_mut() {
                prev.text = regroup(&prev.text, 'ᆯ');
            }
        }
        let mut tail_done = false;
        let mut block = match (main, glide) {
            (None, None) if vk == "y" => "ᅙᆜ".to_string(),
            (None, None) => bare(v),
            // j + o 는 ㅛ 가 아니라 ㅕ (사용자 지정 2026-12-09: jodła 여드와)
            (None, Some("j")) => bare(if vk == "o" { 'ᅧ' } else { with_j(vk) }),
            (None, _) if matches!(vk, "y" | "u") => {
                blocks.push("우".into());
                if vk == "y" { "ᅙᆜ".to_string() } else { bare(v) }
            }
            (None, _) => bare(with_w(vk)),
            // 자음 + ł + y·u: 자음의 ㅡ 블록에 받침 ㅱ, 이어 ᅙᆜ · 우 (사용자 지정 2026-12-10: błysk 브ᇢᅙᆜ슼, 자음 + ł 에서는
            // ㅜ 대신 ㅡ + ㅱ; 그 전에는 자음+ㅜ 블록 부ᅙᆜ슼 두우ᄀᆟ). jabłko 야브ᇢᄏᆟ 의 브ᇢ 과 같은 꼴이다.
            // 받침을 붙일 수 없는 낱자 (ㅸ ㆄ) 뒤에서는 '우' 블록
            (Some(k), Some("w")) if matches!(vk, "y" | "u") => {
                let b = alone(k);
                match add_tail(&b, 'ᇢ') {
                    Some(t) => blocks.push(t),
                    None => {
                        blocks.push(b);
                        blocks.push("우".into());
                    }
                }
                if vk == "y" { "ᅙᆜ".to_string() } else { bare(v) }
            }
            // 자음 + ł + 그 밖의 모음: 두 블록, 자음의 블록과 워 웨 와 (사용자 지정 2026-12-06: krzesło 크세ᇫ스워, złe ᅀᅳ웨)
            (Some(k), Some("w")) => {
                blocks.push(alone(k));
                bare(with_w(vk))
            }
            // 경구개 ć ś ź dź ń: 모음 i 와는 ᆛ (ᄎᆛ ᄉᆛ ᅀᆛ ᄌᆛ ᄂᆛ), 다른 모음 앞에서는 y계 중성 한 블록 (챠 샤 ᅀᅣ 쟈 냐 녜)
            (Some(k), _) if palatal(k) => {
                if vk == "i" {
                    // 책의 표 (217쪽) 대로 ć/ci ś/si ź/zi dź/dzi ń/ni 는 ㅊ ㅅ ㅿ ㅈ ㄴ + ᆛ 이다. ni 는 2026-12-10 에 먼저 고쳤고
                    // (pani 파ᄂᆛ, nic ᄂᆛᆾ), ci si zi dzi 는 그날 사용자가 표를 들어 바로잡았다 (그 전에는 치 시 ᅀᅵ 지).
                    // 모음 앞의 i 는 구개음 표지일 뿐이라 그대로 (nie 녜, cia 챠). 모음 없는 ć ś ź dź 와 같은 글자가 된다
                    format!("{}ᆛ", lead(k))
                } else {
                    format!("{}{}", lead(k), palatal_vowel(k, vk, v))
                }
            }
            // 권설 sz ż rz cz dż + 모음: 종성 ㅿ 이 권설 표지 (사ᇫ ᅀᅦᇫ 체ᇫ 자ᇫ, y 와는 ᄉᆜᇫ);
            // 받침이 더 서면 ᇫ 와 겹친 겹받침 (ᄉᆜᇈ), 겹받침이 없으면 권설 자음을 제 블록으로 (츼 + 앵)
            // 권설 + u·ó 는 ᆗ (ㅢ→ㅜ), ᇫ 없이: 낱자 권설 싀 츼 ᅀᅴ 즤 의 ㅢ 에 ㅜ 가 붙은 꼴
            // (사용자 지정 2026-12-07: czuje ᄎᆗ예, zarzucasz ᅀᅡᅀᆗ차싀). 받침은 그대로 붙는다
            (Some(k), None) if retroflex(k) && vk == "u" => format!("{}ᆗ", lead(k)),
            (Some(k), None) if retroflex(k) => match retroflex_tail(tail) {
                // 모음은 y계 중성 + ᇫ: ᄎᆞᇫ 꼴에서 치ᇫ 꼴로 (사용자 지정 2026-12-07: cze 쳬ᇫ, sza 샤ᇫ, rzo ᅀᅭᇫ);
                // y 와는 ᆜ + ᇫ (ᄉᆜᇫ ᅀᆜᇫ ᄎᆜᇫ ᄌᆜᇫ). 받침이 더 서면 겹받침 (szyn ᄉᆜᇈ)
                Some(t) => {
                    tail_done = true;
                    let rv = if vk == "y" {
                        y_after_retroflex(k)
                    } else if palatal_n && retroflex_vowel(vk, v) == 'ᆟ' {
                        // 받침 ㄴㆆ 의 ㆆ 이 j 로 옮겨 와 j+ᆟ ≈ ㅕ (ę 는 이미 ㅒ)
                        'ᅧ'
                    } else {
                        retroflex_vowel(vk, v)
                    };
                    format!("{}{}{}", lead(k), rv, t)
                }
                None => {
                    blocks.push(alone(k));
                    if vk == "y" { "ᅙᆜ".to_string() } else { bare(retroflex_vowel(vk, v)) }
                }
            },
            (Some(k), Some(_)) if retroflex(k) => {
                blocks.push(alone(k));
                bare(with_j(vk))
            }
            // 자음 + i + 모음: 자음+ㅣ 블록, 이어 모음 (키에, ᄫᅵ에, 피앵)
            (Some(k), Some(_)) => {
                blocks.push(format!("{}ᅵ", lead(k)));
                bare(v)
            }
            (Some(k), None) => format!("{}{}", lead(k), v),
        };
        if !tail_done {
            block.push_str(&tails);
        }
        let mut after: Vec<String> = Vec::new();
        let mut w_tail = false;
        let mut stop_tail = false;
        for (j, p) in coda.iter().enumerate() {
            if p.nasal.is_some() || (j == 0 && (tail_from_coda || n_block)) {
                continue;
            }
            // 모음 뒤 ł 은 종성 ㅱ (사용자 지정 2026-12-07: grał 그ᄛᅡᇢ, był ᄇᆜᇢ); 받침 자리가 차 있으면 앞 ㅡ 블록이나 '우'
            if p.k == "w" {
                let host = if after.is_empty() { &mut block } else { after.last_mut().unwrap() };
                if let Some(b) = add_tail(host, 'ᇢ') {
                    *host = b;
                    w_tail = true;
                    continue;
                }
            }
            // 음절을 닫는 무성 파열음 p t k 와 c [ts] 는 ㅡ 블록이 아니라 받침이다 (사용자 지정 2026-12-10: tak 탘,
            // nic ᄂᆛᆾ; 폴란드어는 소리를 압축해 내므로 받침에 넣는 것을 우선한다). 앞 블록이 모음 없는 ㅡ 블록이어도
            // 그 블록의 받침이다 (błysk 부ᅙᆜ슼, most ᄆᆟ슽). 받침 자리가 이미 차 있으면 낱자 ㅍ ㅌ ㅋ (takt 탘ㅌ, bank 방ㅋ),
            // c 는 츠 (miesiąc 미에숸츠). 유성음은 ㅡ 가 유성을 밝히므로 그대로 (드 그 브).
            // 폴란드어 正音 에만 쓰는 규칙이다: 다른 언어의 正音 표기로 넓히지 않는다 (사용자 지정 2026-12-10).
            let stop = match p.k {
                "p" => Some(('ᇁ', "ㅍ")),
                "t" => Some(('ᇀ', "ㅌ")),
                "k" => Some(('ᆿ', "ㅋ")),
                "ts" => Some(('ᆾ', "")),
                _ => None,
            };
            if let Some((tail, letter)) = stop {
                let host = if after.is_empty() { &mut block } else { after.last_mut().unwrap() };
                if let Some(b) = add_tail(host, tail) {
                    *host = b;
                    stop_tail = true;
                    continue;
                }
                if !letter.is_empty() {
                    after.push(letter.into());
                    continue;
                }
            }
            after.push(alone(p.k));
        }
        open = !tail_done && !w_tail && !stop_tail && tails.is_empty() && after.is_empty();
        blocks.push(block);
        blocks.extend(after);
        let text: String = blocks.iter().map(|b| compose(b)).collect();

        // ---- 소리
        // 모음 앞 i 의 [j] 와 모음 i 앞에서 순음·k g 는 구개음화 (소리만, 글자는 그대로 키에 피앤ᇹ)
        let mut onset_seg: Vec<Segment> = Vec::with_capacity(onset.len());
        let mut j = 0;
        while j < onset.len() {
            let p = onset[j];
            let next_soft = onset.get(j + 1).is_some_and(|n| n.soft);
            let before_i = j + 1 == onset.len() && vk == "i";
            if !p.vowel && (next_soft || before_i) && let Some(seg) = softened(p.k) {
                onset_seg.push(seg);
                j += 1 + next_soft as usize;
                continue;
            }
            onset_seg.push(ipa(p.k));
            j += 1;
        }
        let nucleus = Segment {
            nasalized: (ps[i].nasal == Some('ᇰ')).then_some(true),
            ..Segment::new(match vk {
                "a" => "a",
                "e" | "ę" => "ɛ",
                "i" => "i",
                "o" | "ą" => "ɔ",
                "u" => "u",
                // 동쪽 조각(MARK_I)이 켜지면 치찰음 뒤 y 는 그 자음의 혀끝을 붙잡은 ɨ (planner::tip_held)
                _ if super::jeongeum::mark(super::jeongeum::MARK_I) => match onset_seg.last().map(|s| s.ipa.as_str()) {
                    Some("s" | "z" | "ts" | "dz") => "ɨˢ",
                    Some("ʃ" | "ʒ" | "tʃ" | "dʒ") => "ɨᶴ",
                    _ => "ɨ",
                },
                _ => "ɨ",
            })
        };
        let coda_seg: Vec<Segment> = coda.iter().map(|p| ipa(p.k)).collect();
        out.push(Syllable { text, onset: onset_seg, nucleus, coda: coda_seg, ..Default::default() });
    }
    out
}

/// 음절 글자의 마지막 블록에 받침을 더한다 (완성형이면 풀어서).
fn regroup(text: &str, tail: char) -> String {
    let mut cs: Vec<char> = text.chars().collect();
    let Some(&lastc) = cs.last() else { return text.to_string() };
    let u = lastc as u32;
    if (0xAC00..=0xD7A3).contains(&u) && (u - 0xAC00) % 28 == 0 {
        *cs.last_mut().unwrap() = char::from_u32(u + (tail as u32 - 0x11A7)).unwrap_or(lastc);
    } else if ('\u{1161}'..='\u{11A7}').contains(&lastc) || ('\u{D7B0}'..='\u{D7C6}').contains(&lastc) {
        cs.push(tail);
    }
    cs.into_iter().collect()
}

fn read(prefix: Option<&str>, word: &str) -> Vec<Syllable> {
    let mut ps = prefix.map(phonemes).unwrap_or_default();
    let n = ps.len();
    ps.extend(phonemes(word));
    assimilate(&mut ps);
    let mut ps = nasals(ps);
    velar_n(&mut ps);
    syllables(&ps, n)
}

fn vowelless(word: &str) -> bool {
    !phonemes(word).iter().any(|p| p.vowel)
}

impl FrontEnd for JeongeumPolish {
    fn writes_jeongeum(&self) -> bool {
        true
    }
    fn starts(&self, ch: char) -> bool {
        ch.is_ascii_alphabetic() || is_polish_letter(ch)
    }
    fn claims(&self, word: &str) -> bool {
        // 폴란드어 글자가 없어도 sz cz rz 가 든 낱말은 폴란드어로 본다 (Twarz, Szczebrzeszyn)
        if self.off {
            return false;
        }
        let w = word.to_lowercase();
        self.whole || w.chars().any(is_polish_signal) || has_digraph(&w) || (self.digraphs && matches!(w.as_str(), "w" | "z"))
    }
    fn word(&self, word: &str) -> Vec<Syllable> {
        read(None, word)
    }
    /// 모음 없는 낱말 (w z): 제 음표가 없고, 뒤 낱말의 첫 음절 앞에 붙는다 (w Szczebrzeszynie [fʂtʂ…]).
    fn word_after(&self, word: &str, prev: Option<&str>) -> Vec<Syllable> {
        if vowelless(word) {
            return Vec::new();
        }
        read(prev.filter(|p| vowelless(p)), word)
    }
}
