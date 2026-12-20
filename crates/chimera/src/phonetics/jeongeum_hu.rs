//! 헝가리어 → 正音 (《正音으로 듣고쓰다》 189–191쪽, hun-min.com/?p=464; 저자 결정 2026-12-19).
//!
//! 폴란드어 처리기 (jeongeum_pl.rs) 와 같은 방식: 철자 규칙으로 소리를 정하고, 음절 글자는 正音 표기로 보인다
//! (화면은 북쪽 조각 ⊙ 이 켜졌을 때 正音, 꺼져 있으면 철자 그대로). 헝가리어는 철자와 소리가 거의 일대일이라
//! 사전을 붙이지 않는다. 철자로 알 수 없는 합성어·접두사 경계만 줄기 목록 (`stems`, Wiktionary) 으로 가른다.
//! 규정집 docs/jeongeum/rulebook.md 3.10 이 정본이다.
//!
//! 언제 쓰이는가 (`JeongeumHungarian::for_lyrics`): 가사에 ő ű 가 있거나, 한 낱말 안에 헝가리어 모음 글자 (á é í ö ú ü) 와
//! 헝가리어 겹글자 (sz zs cs gy ny ty ly) 낱말이 함께 있고 헝가리어가 쓰지 않는 라틴 글자 (ä ß ç ñ č …) 가 없을 때.
//! ó 만으로는 신호로 삼지 않는다 (폴란드어·스페인어에도 있다).
//!
//! 표기 (책 190쪽 표):
//! - 모음 a ᆟ [ɒ] · á ㅏ · e ㅐ · é ㅣ · i ㅣ · o ㅗ · ö ᆚ · u ㅜ · ü ᆛ. 장모음 í ó ő ú ű 는 뒤에 ː (ㅣː ㅗː ᆚː ㅜː ᆛː).
//!   á é 는 소리 바탕이 다른 짝 (a/á, e/é) 이라 ː 를 붙이지 않는다. é 는 기본값 ㅣ, ː 없이 (저자 2026-12-20).
//! - 자음 b ㅂ · d ㄷ · g ㄱ · f ㆄ · v ㅸ · m ㅁ · n ㄴ · l ㄹ · h ㅎ · sz ㅅ · z ㅿ · c ᄎᆞᇹ · dz ㅈ.
//!   gy ny ty ly·j 는 ㅣ 를 품은 자음이라 y 줄 모음으로 적는다 (gye 걔, nyá 냐, tyú 튜ᇹ, ja 여). ty 와 c 는 열린
//!   음절에 ᇹ (티ᇹ, 치ᇹ). s zs cs dzs 도 y 줄이되 i 와 ü 앞은 ㅟ (si 쉬, csi 취), ö 앞은 ᆈ (csö ᄎᆈ).
//! - p t k = ㅍ ㅌ ㅋ / ㅃ ㄸ ㄲ (저자 2026-12-19, 일본어 청음과 같은 현상): 결합한 모음이 정한다.
//!   0. 앞 음절이 ᇹ 로 닫혔으면 (c, ty) ㅃ ㄸ ㄲ (cipó 치ᇹ뽀)
//!   1. 장모음 á é ó ő 와 결합하면 ㅍ ㅌ ㅋ (á 도 장모음 쪽, 저자 2026-12-19)
//!   2. 단모음 a e i o ö u ü 와 높은 장모음 í ú ű 와 결합하면 낱말 첫머리여도 ㅃ ㄸ ㄲ
//!      (저자 2026-12-19: e a 도 단모음; í ú ű 는 노래에서 짧게 들린다, tűz ᄄᆛᅀ)
//!   받침과 모음 없는 p t k 는 ㅍ ㅌ ㅋ 이다: ㄲ ㄸ ㅃ 는 CODA 표 (책 275쪽) 에 없는 종성이다.
//! - r: 초성 ᄛ, 종성 ퟛ (bárhol 바ퟛ홀), 낱말 끝은 작은 ᄛ (nyár 냐ᄛ). 뒤에 파열음이 오면, 또 다음 음절을 여는 파찰음·ny 가 오면 받침 없는 작은 ᄛ
//!   (kert 깨ᄛ트, gyertya 걔ᄛ텨ᇹ, hercegnő 해ᄛ채ᇹ그ᄂᆚː, szörnyű ᄊᆚᄛ뉘ː: `r_small`).
//! - 음절을 닫는 무성 파열음 p t k 는 받침 (csak 쳨, itt 잍), 받침 자리가 찼으면 낱자 (szilánk 씰앙ㅋ),
//!   울림소리 l m n ny r 앞에서는 터지므로 ㅡ 블록 (hit remény 히트 ᄛᅦ…). 그 밖의 모음 없는 자음은 ㅡ 블록이나
//!   제 꼴 (드 그 브 스 ᅀᅳ ᄉᆛ ᄎᆛ ᅀᆛ ᄌᆛ ᄎᆞᇹ 기 니 이, 낱자 ㆄ ㅸ). 종성 j·ly 는 제 블록 '이' (jajszó 여이쏘ː).
//! - 겹자음 (tt ll ssz nny …) 은 모음 사이에서 앞 음절 받침 + 뒤 음절 초성 (fullaszt ㆄ울라스트), 낱말 끝에서는
//!   받침 + ː (kell 깰ː, 저자 2026-12-19: ~ 는 비격식 표기). 모음 앞의 l 은 앞 블록에도 ㄹ (szilánk 씰앙ㅋ; 단모음 i 의 ᇹ 와는 ㄹㆆ: világ ᄫᅵᇙ락).
//!
//! 동화 (正音은 바뀐 소리를 적는다, 책 191쪽 "실제발음 중에서"):
//! 1. 유·무성 역행 동화: 장애음이 이어지면 앞 소리가 뒤 소리의 유·무성을 따른다. 낱말 경계도 넘는다 (`leans_on`).
//!    v 는 무성음이 되지만 앞 소리를 유성음으로 만들지 않고, h 앞에서는 무성음이 된다.
//! 2. 경구개 동화: t d n l (ty gy ny) + j → 긴 경구개음 (látja [laːcːɒ] 랕텨ᇹ, adja ᄋᆟᆮ겨, hallja ᄒᆟ이여).
//! 3. 치찰음 동화: t d ty gy + s sz z zs → 긴 파찰음 (barátság [tʃː] ᄇᆟᄛᅡᇀ챸, bújhatsz [tsː] …ᇀ쯔);
//!    치찰음끼리는 뒤 소리로 (egészség [ʃː]).
//! 4. n 의 위치 동화: p b 앞 [m] ㅁ, k g 앞 [ŋ] ㅇ (színpad 심ᄈᆟ드, munka 뭉꺼).
//! 5. 낱말 끝 h 탈락 (méh 미, doh 도).
//!
//! 소리: 모음 [ɒ a ɛ e i o ø u y], 장모음은 1.7 배 길이; 자음은 철자의 IPA (r 은 [ɾ], 낱말 끝 겹자음은 1.6 배).
//! 무성 파열음의 기식은 엔진 기본값 그대로다 (폴란드어와 같은 까닭: 기식을 빼면 [d] 처럼 들린다).

use super::syllables::FrontEnd;
use super::{Segment, Syllable};

/// 긴 모음은 길이 규칙이 주는 것의 이만큼 (IPA 의 ː 와 같은 값, turkish.rs)
const LONG_VOWEL: f64 = 1.7;
/// 낱말 끝 겹자음 (kell) 은 홑자음의 이만큼 (turkish.rs 와 같은 값)
const GEMINATE: f64 = 1.6;

/// 헝가리어 알파벳의 발음 구별 글자
pub fn is_hungarian_letter(c: char) -> bool {
    "áéíóöőúüűÁÉÍÓÖŐÚÜŰ".contains(c)
}

/// 헝가리어에만 있는 글자 (이중 양음 부호)
fn is_signal(c: char) -> bool {
    matches!(c, 'ő' | 'ű' | 'Ő' | 'Ű')
}

/// 헝가리어가 쓰지 않는 라틴 글자 (라틴-1 보충, 확장 A·B 가운데)
fn is_foreign_latin(c: char) -> bool {
    matches!(c, '\u{C0}'..='\u{24F}') && c.is_alphabetic() && !is_hungarian_letter(c)
}

fn has_digraph(word: &str) -> bool {
    let w = word.to_lowercase();
    ["sz", "zs", "cs", "gy", "ny", "ty", "ly"].iter().any(|d| w.contains(d))
}

/// 이 가사를 읽을 헝가리어 처리기. `on` 이 아니면 아무 낱말도 받지 않는다.
pub struct JeongeumHungarian {
    pub on: bool,
}

impl JeongeumHungarian {
    pub fn for_lyrics(text: &str) -> Self {
        if text.chars().any(is_foreign_latin) {
            return JeongeumHungarian { on: false };
        }
        let strong = text.chars().any(is_signal);
        // 악센트 글자와 겹글자가 한 낱말 안에 (szép, gyümölcs): 영어 café really, Beyoncé is pretty 는 아니다
        let word = text.split(|c: char| !c.is_alphabetic()).any(|w| w.chars().any(|c| is_hungarian_letter(c) && !matches!(c, 'ó' | 'Ó')) && has_digraph(w));
        JeongeumHungarian { on: strong || word }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
struct Ph {
    /// 자음은 IPA (r 은 "r", 소리는 [ɾ]), 모음은 IPA 바탕 (ɒ a ɛ e i o ø u y)
    k: &'static str,
    vowel: bool,
    /// 장모음 (á é 포함: 소리의 길이)
    long: bool,
    /// 이 소리 앞이 합성어·접두사 경계 (`stems`)
    brk: bool,
    /// 동화 전의 소리 (철자가 정하는 표기에 쓴다: 낱말 끝 철자 d 는 무성화돼도 드)
    spelled: &'static str,
}

fn con(k: &'static str) -> Ph {
    Ph { k, vowel: false, long: false, brk: false, spelled: k }
}
fn vow(k: &'static str, long: bool) -> Ph {
    Ph { k, vowel: true, long, brk: false, spelled: k }
}

/// 합성어·접두사 줄기: '|' 가 경계 자리, 낱말 첫머리에서 찾는다. 철자로는 알 수 없는 음절 경계 (meg|áll 은
/// me-gáll 이 아니다) 와 겹글자가 아닌 자리 (vad|zab 의 dz 는 d + z) 를 가른다. 사전의 음절 나눔이 기준이다
/// (규정집 제10조): Wiktionary (CC BY-SA 4.0) 에서 tools/build-hungarian-stems.py 가 뽑은 목록 (1146 줄).
/// leg- 최상급 (leg|okosabb) 은 목록 대신 `phonemes` 의 규칙이 가른다
const STEM_FILE: &str = include_str!("jeongeum_hu_stems.txt");

fn stems() -> &'static [(Vec<char>, usize)] {
    static STEMS: std::sync::OnceLock<Vec<(Vec<char>, usize)>> = std::sync::OnceLock::new();
    STEMS.get_or_init(|| {
        STEM_FILE
            .lines()
            .filter(|l| !l.starts_with('#') && l.contains('|'))
            .map(|l| {
                let at = l.find('|').map(|b| l[..b].chars().count()).unwrap_or(0);
                (l.chars().filter(|&x| x != '|').collect(), at)
            })
            .collect()
    })
}

/// 낱말 → 소리 (동화 전)
fn phonemes(word: &str) -> Vec<Ph> {
    let mut cs: Vec<char> = word.chars().flat_map(|x| x.to_lowercase()).filter(|x| x.is_alphabetic()).collect();
    for c in cs.iter_mut() {
        // 라틴-1 글꼴로 친 ő ű
        *c = match *c {
            'õ' | 'ô' => 'ő',
            'û' => 'ű',
            o => o,
        };
    }
    // 경계: cs 의 그 자리 앞에서 겹글자가 끊긴다
    let mut cut = vec![false; cs.len() + 1];
    for (st, at) in stems() {
        if cs.starts_with(st) {
            cut[*at] = true;
        }
    }
    // leg- 최상급: leg + 모음 ... bb (legalább, legokosabb; legelő legény 은 아니다)
    if cs.starts_with(&['l', 'e', 'g']) && cs.get(3).is_some_and(|c| "aáeéiíoóöőuúüű".contains(*c)) && cs.windows(2).any(|w| w == ['b', 'b']) {
        cut[3] = true;
    }
    for k in 1..cs.len().saturating_sub(1) {
        // zs 뒤에 z (tűzszerész: z + sz), 그리고 -ság -ség 앞의 z (község: köz + ség) 는 겹글자 zs 가 아니다
        if cs[k] == 'z' && cs[k + 1] == 's' && k > 0 && !matches!(cs[k - 1], 's' | 'd') {
            let tail: String = cs[k + 1..].iter().take(3).collect();
            if cs.get(k + 2) == Some(&'z') || tail == "ség" || tail == "ság" {
                cut[k + 1] = true;
            }
        }
    }
    let mut out = Vec::new();
    let mut i = 0;
    // `n` 글자가 i 에서 경계를 넘지 않고 `s` 인가
    let at = |i: usize, s: &str| {
        let n = s.chars().count();
        s.chars().enumerate().all(|(j, x)| cs.get(i + j) == Some(&x)) && (i + 1..i + n).all(|j| !cut[j])
    };
    while i < cs.len() {
        let brk = cut[i] && i > 0;
        let start = out.len();
        // 겹쳐 쓴 겹글자 (ssz = sz sz, nny = ny ny, ddzs = dzs dzs)
        let doubled: &[(&str, &str)] = &[("ddzs", "dʒ"), ("ccs", "tʃ"), ("ssz", "s"), ("zzs", "ʒ"), ("ggy", "ɟ"), ("nny", "ɲ"), ("tty", "c"), ("lly", "j")];
        if let Some((s, k)) = doubled.iter().find(|(s, _)| at(i, s)) {
            out.push(con(k));
            out.push(con(k));
            i += s.chars().count();
        } else if at(i, "dzs") {
            out.push(con("dʒ"));
            i += 3;
        } else if let Some((s, k)) = [("cs", "tʃ"), ("dz", "dz"), ("gy", "ɟ"), ("ly", "j"), ("ny", "ɲ"), ("sz", "s"), ("ty", "c"), ("zs", "ʒ"), ("ch", "x")]
            .iter()
            .find(|(s, _)| at(i, s))
        {
            out.push(con(k));
            i += s.chars().count();
        } else {
            match cs[i] {
                'a' => out.push(vow("ɒ", false)),
                'á' => out.push(vow("a", true)),
                'e' => out.push(vow("ɛ", false)),
                'é' => out.push(vow("e", true)),
                'i' | 'y' => out.push(vow("i", false)),
                'í' => out.push(vow("i", true)),
                'o' => out.push(vow("o", false)),
                'ó' => out.push(vow("o", true)),
                'ö' => out.push(vow("ø", false)),
                'ő' => out.push(vow("ø", true)),
                'u' => out.push(vow("u", false)),
                'ú' => out.push(vow("u", true)),
                'ü' => out.push(vow("y", false)),
                'ű' => out.push(vow("y", true)),
                'b' => out.push(con("b")),
                'c' => out.push(con("ts")),
                'd' => out.push(con("d")),
                'f' => out.push(con("f")),
                'g' => out.push(con("g")),
                'h' => out.push(con("h")),
                'j' => out.push(con("j")),
                'k' | 'q' => out.push(con("k")),
                'l' => out.push(con("l")),
                'm' => out.push(con("m")),
                'n' => out.push(con("n")),
                'p' => out.push(con("p")),
                'r' => out.push(con("r")),
                's' => out.push(con("ʃ")),
                't' => out.push(con("t")),
                'v' | 'w' => out.push(con("v")),
                'x' => {
                    out.push(con("k"));
                    out.push(con("s"));
                }
                'z' => out.push(con("z")),
                _ => {}
            }
            i += 1;
        }
        if brk && let Some(p) = out.get_mut(start) {
            p.brk = true;
        }
    }
    // 5. 낱말 끝 h 는 모음 뒤에서 소리 나지 않는다 (méh [meː])
    if out.len() >= 2 && out.last().is_some_and(|p| p.k == "h") && out[out.len() - 2].vowel {
        out.pop();
    }
    out
}

fn obstruent(k: &str) -> bool {
    matches!(k, "p" | "b" | "t" | "d" | "k" | "g" | "c" | "ɟ" | "ts" | "dz" | "tʃ" | "dʒ" | "f" | "v" | "s" | "z" | "ʃ" | "ʒ" | "h" | "x")
}

fn voiced(k: &str) -> bool {
    matches!(k, "b" | "d" | "g" | "ɟ" | "dz" | "dʒ" | "v" | "z" | "ʒ")
}

fn devoice(k: &'static str) -> &'static str {
    match k {
        "b" => "p",
        "d" => "t",
        "g" => "k",
        "ɟ" => "c",
        "dz" => "ts",
        "dʒ" => "tʃ",
        "v" => "f",
        "z" => "s",
        "ʒ" => "ʃ",
        o => o,
    }
}

fn voice(k: &'static str) -> &'static str {
    match k {
        "p" => "b",
        "t" => "d",
        "k" => "g",
        "c" => "ɟ",
        "ts" => "dz",
        "tʃ" => "dʒ",
        "f" => "v",
        "s" => "z",
        "ʃ" => "ʒ",
        o => o,
    }
}

/// 유·무성 동화에서 `k` 가 앞 장애음에 주는 것: Some(true) 유성, Some(false) 무성, None 아무것도.
/// v 는 앞 소리를 유성음으로 만들지 않고, h 는 앞 소리를 무성음으로 만든다.
fn voicing_of(k: &str) -> Option<bool> {
    if !obstruent(k) || k == "v" {
        return None;
    }
    Some(voiced(k))
}

/// 동화 1~4 (5 는 `phonemes`). `next`: 뒤 낱말의 첫 소리 (낱말 경계를 넘는 유·무성 동화)
fn assimilate(ps: &mut Vec<Ph>, next: Option<&str>) {
    // 2. 경구개 동화: t d n l (ty gy ny) + j → 긴 경구개음 (látja [cː], hallja [jː])
    let mut i = 0;
    while i + 1 < ps.len() {
        let pal = match ps[i].k {
            "t" | "c" => Some("c"),
            "d" | "ɟ" => Some("ɟ"),
            "n" | "ɲ" => Some("ɲ"),
            "l" => Some("j"),
            _ => None,
        };
        if !ps[i].vowel && ps[i + 1].k == "j" && !ps[i + 1].vowel && let Some(p) = pal {
            let was = ps[i].k;
            ps[i].k = p;
            ps[i + 1].k = p;
            // 겹자음 + j (hallja: ll + j) 는 긴 소리 하나
            if i > 0 && ps[i - 1].k == was && !ps[i - 1].vowel {
                ps.remove(i - 1);
                continue;
            }
        }
        i += 1;
    }
    // 3. 치찰음 동화: t d ty gy + s sz z zs → 긴 파찰음 (유·무성은 뒤 소리), 치찰음 + 치찰음 → 뒤 소리
    for i in 0..ps.len().saturating_sub(1) {
        let (a, b) = (ps[i], ps[i + 1]);
        if a.vowel || b.vowel {
            continue;
        }
        if matches!(a.k, "t" | "d" | "c" | "ɟ") {
            if let Some(af) = match b.k {
                "s" => Some("ts"),
                "z" => Some("dz"),
                "ʃ" => Some("tʃ"),
                "ʒ" => Some("dʒ"),
                _ => None,
            } {
                ps[i].k = af;
                ps[i + 1].k = af;
            }
        } else if matches!(a.k, "s" | "z") && matches!(b.k, "ʃ" | "ʒ") || matches!(a.k, "ʃ" | "ʒ") && matches!(b.k, "s" | "z") {
            ps[i].k = b.k;
        }
    }
    // 1. 유·무성 역행 동화 (오른쪽에서 왼쪽으로: 무리 전체가 마지막 장애음을 따른다)
    if let (Some(last), Some(n)) = (ps.last().copied(), next)
        && !last.vowel
        && obstruent(last.k)
        && let Some(v) = voicing_of(n)
    {
        let l = ps.len() - 1;
        ps[l].k = if v { voice(last.k) } else { devoice(last.k) };
    }
    for i in (0..ps.len().saturating_sub(1)).rev() {
        let (a, b) = (ps[i], ps[i + 1]);
        if a.vowel || b.vowel || !obstruent(a.k) {
            continue;
        }
        if let Some(v) = voicing_of(b.k) {
            ps[i].k = if v { voice(a.k) } else { devoice(a.k) };
        }
    }
    // 4. n 의 위치 동화: p b 앞 [m], k g 앞 [ŋ]
    for i in 0..ps.len().saturating_sub(1) {
        if ps[i].k == "n" && !ps[i].vowel {
            match ps[i + 1].k {
                "p" | "b" => ps[i].k = "m",
                "k" | "g" => ps[i].k = "ŋ",
                _ => {}
            }
        }
    }
    // 겹자음은 다른 자음 곁에서 짧아진다 (folttal [foltɒl])
    let mut i = 0;
    while i + 1 < ps.len() {
        let gem = !ps[i].vowel && ps[i].k == ps[i + 1].k && !ps[i + 1].vowel;
        let before = i > 0 && !ps[i - 1].vowel;
        let after = ps.get(i + 2).is_some_and(|p| !p.vowel);
        if gem && (before || after) {
            ps.remove(i);
            continue;
        }
        i += 1;
    }
}

/// 초성 글자가 모음을 받는 줄
#[derive(Clone, Copy, PartialEq)]
enum Row {
    Plain,
    /// gy ny ty ly·j: y 줄
    Pal,
    /// s zs cs dzs: y 줄, i ü 는 ㅟ
    Sib,
}

fn lead(k: &str) -> (char, Row) {
    match k {
        "b" => ('ᄇ', Row::Plain),
        "d" => ('ᄃ', Row::Plain),
        "g" => ('ᄀ', Row::Plain),
        "p" => ('ᄑ', Row::Plain),
        "t" => ('ᄐ', Row::Plain),
        "k" => ('ᄏ', Row::Plain),
        "f" => ('\u{1157}', Row::Plain), // ᅗ
        "v" => ('\u{112b}', Row::Plain), // ᄫ
        "m" => ('ᄆ', Row::Plain),
        "n" | "ŋ" => ('ᄂ', Row::Plain),
        "l" => ('ᄅ', Row::Plain),
        "r" => ('\u{111b}', Row::Plain), // ᄛ
        "h" | "x" => ('ᄒ', Row::Plain),
        // sz 는 ㅆ (저자 2026-12-20, személy 쌔미이)
        "s" => ('ᄊ', Row::Plain),
        "z" => ('\u{1140}', Row::Plain), // ᅀ
        "ts" => ('ᄎ', Row::Plain),
        "dz" => ('ᄌ', Row::Plain),
        "ʃ" => ('ᄉ', Row::Sib),
        "ʒ" => ('\u{1140}', Row::Sib),
        "tʃ" => ('ᄎ', Row::Sib),
        "dʒ" => ('ᄌ', Row::Sib),
        "c" => ('ᄐ', Row::Pal),
        "ɟ" => ('ᄀ', Row::Pal),
        "ɲ" => ('ᄂ', Row::Pal),
        "j" => ('ᄋ', Row::Pal),
        _ => ('ᄋ', Row::Plain),
    }
}

fn is_vowel(k: &str) -> bool {
    matches!(k, "ɒ" | "a" | "ɛ" | "e" | "i" | "o" | "ø" | "u" | "y")
}

fn vowel(k: &str, row: Row) -> char {
    match row {
        Row::Plain => match k {
            "ɒ" => '\u{119f}', // ᆟ
            "a" => 'ᅡ',
            "ɛ" => 'ᅢ',
            // é 는 ㅣ, ː 없이 (저자 2026-12-20: í ᅵː, 단모음 i ᅵᇹ 과 구분된다)
            "e" => 'ᅵ',
            "i" => 'ᅵ',
            "o" => 'ᅩ',
            "ø" => '\u{119a}', // ᆚ
            "u" => 'ᅮ',
            _ => '\u{119b}', // ᆛ
        },
        _ => match k {
            "ɒ" => 'ᅧ',
            "a" => 'ᅣ',
            "ɛ" => 'ᅤ',
            "i" | "e" if row == Row::Sib => 'ᅱ',
            "i" | "e" => 'ᅵ',
            "o" => 'ᅭ',
            "ø" => '\u{1188}', // ᆈ (csönd ᄎᆈᆫ드)
            "u" => 'ᅲ',
            _ => 'ᅱ',
        },
    }
}

/// 한 블록 (초성, 중성, 종성들) 또는 낱자
#[derive(Clone, PartialEq, Debug)]
enum Piece {
    Blk(char, char, Vec<char>),
    Raw(String),
}

impl Piece {
    fn blk(l: char, v: char) -> Piece {
        Piece::Blk(l, v, Vec::new())
    }
    /// 받침을 받을 수 있는 열린 블록 (중성 채움 ᅠ·ㅡ 블록은 아니다)
    fn open(&self) -> bool {
        matches!(self, Piece::Blk(_, v, t) if t.is_empty() && *v != '\u{1160}' && *v != 'ᅳ')
    }
    fn text(&self) -> String {
        match self {
            Piece::Raw(s) => s.clone(),
            Piece::Blk(l, v, t) => {
                let (li, vi) = (*l as u32, *v as u32);
                let modern = (0x1100..=0x1112).contains(&li) && (0x1161..=0x1175).contains(&vi);
                let tj = match t.as_slice() {
                    [] => Some(0),
                    [x] if (0x11a8..=0x11c2).contains(&(*x as u32)) => Some(*x as u32 - 0x11a7),
                    _ => None,
                };
                if modern && let Some(tj) = tj {
                    return char::from_u32(0xac00 + (li - 0x1100) * 588 + (vi - 0x1161) * 28 + tj).map(String::from).unwrap_or_default();
                }
                let mut s = String::new();
                s.push(*l);
                s.push(*v);
                s.extend(t.iter());
                s
            }
        }
    }
}

/// 모음 없이 적는 자음의 꼴
fn bare(k: &str) -> Piece {
    let b = |l: char| Piece::blk(l, 'ᅳ');
    match k {
        "f" => Piece::Raw("\u{3184}".into()), // ㆄ
        "v" => Piece::Raw("\u{3178}".into()), // ㅸ
        "r" => Piece::blk('\u{111b}', '\u{1160}'), // 작은 ᄛ (받침 없는 ᄛ)
        "ʃ" | "ʒ" | "tʃ" | "dʒ" => Piece::blk(lead(k).0, '\u{119b}'), // ᄉᆛ ᅀᆛ ᄎᆛ ᄌᆛ
        "ts" => Piece::Blk('ᄎ', '\u{119e}', vec!['\u{11f9}']), // ᄎᆞᇹ
        "c" => Piece::Blk('ᄐ', 'ᅵ', vec!['\u{11f9}']),       // 티ᇹ
        "ɟ" => Piece::blk('ᄀ', 'ᅵ'),
        "ɲ" => Piece::blk('ᄂ', 'ᅵ'),
        "j" => Piece::blk('ᄋ', 'ᅵ'),
        "ŋ" => Piece::Raw("ㅇ".into()),
        "m" => Piece::Raw("ㅁ".into()),
        "n" => Piece::Raw("ㄴ".into()),
        "l" => Piece::Raw("ㄹ".into()),
        _ => b(lead(k).0),
    }
}

/// 겹자음의 앞 절반이 앞 음절에서 받는 받침 (CODA 표, 책 275쪽에 있는 것만). None: 받침으로 못 적는다
fn gem_jong(k: &str) -> Option<char> {
    Some(match k {
        "p" => 'ᇁ',
        "b" => 'ᆸ',
        "t" | "c" | "ts" | "tʃ" => 'ᇀ',
        "d" | "ɟ" | "dz" | "dʒ" => 'ᆮ',
        "k" => 'ᆿ',
        "g" => 'ᆨ',
        "s" | "ʃ" => 'ᆺ',
        "f" => '\u{11f4}', // ㆄ
        "v" => '\u{11e6}', // ㅸ
        "m" => 'ᆷ',
        "n" | "ɲ" => 'ᆫ',
        "l" => 'ᆯ',
        "r" => '\u{d7db}', // ퟛ
        "h" => 'ᇂ',
        _ => return None,
    })
}

fn stop(k: &str) -> bool {
    matches!(k, "p" | "b" | "t" | "d" | "k" | "g" | "c" | "ɟ")
}

/// r 뒤에 오면 r 을 받침 ퟛ 이 아니라 받침 없는 작은 ᄛ 으로 적는 소리 (책 새 판의 가사에서, 저자 2026-12-19 지적).
/// 파열음 앞은 늘 (kert 깨ᄛ트, gyertya 걔ᄛ텨ᇹ), 파찰음과 ny 앞은 그 소리가 다음 음절을 열 때만 (hercegnő 해ᄛ채ᇹ그ᄂᆚː,
/// szörnyű ᄊᆚᄛ뉘ː; 낱말 끝 álarc 알ᄋᆟퟛᄎᆞᇹ 은 책대로 ퟛ). 마찰음·n 앞 (bárhol 바ퟛ홀, sorsod 쇼ퟛ쇼드, tűrnéd ᄄᆛퟛː니드)
/// 은 ퟛ. 낱말 끝 r 은 모두 작은 ᄛ (저자 2026-12-20, 받침 처리에서)
fn r_small(k: &str, opens_next: bool) -> bool {
    stop(k) || opens_next && matches!(k, "ts" | "dz" | "tʃ" | "dʒ" | "ɲ")
}

/// 유성 자음 (장애음과 공명음)
fn voiced_any(k: &str) -> bool {
    voiced(k) || matches!(k, "m" | "n" | "ɲ" | "l" | "r" | "j")
}

fn sonorant(k: &str) -> bool {
    matches!(k, "l" | "r" | "m" | "n" | "ɲ")
}

fn sound(k: &str) -> Segment {
    Segment::new(if k == "r" { "ɾ" } else { k })
}

/// p t k 를 ㅃ ㄸ ㄲ 로 적는가 (저자 2026-12-19, 2.3): 결합한 모음이 정한다
fn tense(v: Ph, after_glottal: bool) -> bool {
    if after_glottal {
        return true;
    }
    // 장모음 á é ó ő 는 ㅍ ㅌ ㅋ (á 도 장모음 쪽, 저자 2026-12-19),
    // 단모음 a e i o ö u ü 와 높은 장모음 í ú ű 는 낱말 첫머리여도 ㅃ ㄸ ㄲ
    // (저자 2026-12-19: e a 도 단모음; í ú ű 는 노래에서 짧게 들린다, tűz ᄄᆛᅀ)
    !v.long || matches!(v.k, "i" | "u" | "y")
}

/// `pre`: 앞의 모음 없는 낱말 (s = és) 에서 온 소리 수. 소리는 첫 음절의 초성이고 글자는 제 꼴 (s a ház ᄉᆛᄋᆟ…)
fn syllables(ps: &[Ph], next: Option<&str>, pre: usize) -> Vec<Syllable> {
    let vi: Vec<usize> = (0..ps.len()).filter(|&i| ps[i].vowel).collect();
    let mut out: Vec<Syllable> = Vec::new();
    // 음절의 모음 블록이 받침 없이 글자 끝에 있나 (모음 앞 l 의 겹ㄹ 을 받을 수 있나)
    let mut open_end = false;
    // 앞 음절이 c ty 의 ᇹ 로 닫혔나 (2.3 의 0번; ny 의 ᆫᇹ 은 아니다)
    let mut glottal = false;
    // 앞 음절에서 겹친 p t k 의 첫 소리를 뺐나 (뒤 초성을 된소리로)
    let mut gem_stop = false;
    // 앞 음절이 받침 없는 장모음으로 끝났나 (장모음 + p t k + 단모음, 저자 2026-12-19 밤)
    let mut long_open = false;
    // 앞 음절이 단모음 i 의 ᅵᇹ 으로 끝났나 (모음 앞 l 의 겹ㄹ 이 오면 ㄹㆆ 겹받침: világ ᄫᅵᇙ락)
    let mut short_i = false;
    let mut start = 0;
    for (n, &i) in vi.iter().enumerate() {
        let last = n + 1 == vi.len();
        let end = vi.get(n + 1).copied().unwrap_or(ps.len());
        let between = &ps[i + 1..end];
        // 모음 사이의 자음은 마지막 하나가 뒤 음절의 초성 (ab-lak, csók-ja), 합성어 경계가 있으면 거기서 (meg|áll)
        let coda_n = if last {
            between.len()
        } else if ps[end].brk {
            between.len()
        } else if let Some(b) = between.iter().position(|p| p.brk) {
            b
        } else {
            between.len().saturating_sub(1)
        };
        let onset = &ps[start..i];
        let coda = &between[..coda_n];
        start = i + 1 + coda_n;
        // 이 음절의 받침 뒤에 오는 소리 (같은 낱말의 다음 초성, 또는 뒤 낱말의 첫소리)
        let after = if last { next } else { Some(ps[i + 1 + coda_n].k) };
        let v = ps[i];

        // ---- 글자
        let mut pieces: Vec<Piece> = Vec::new();
        let pre_n = if n == 0 { pre.min(onset.len()) } else { 0 };
        for p in &onset[..pre_n] {
            pieces.push(bare(p.k));
        }
        let (main, rest) = match onset[pre_n..].split_last() {
            Some((m, r)) => (Some(m.k), r),
            None => (None, &onset[..0]),
        };
        for p in rest {
            pieces.push(bare(p.k));
        }
        let after_glottal = glottal || std::mem::take(&mut gem_stop);
        // r 앞의 단모음 i 는 길게 들린다 (저자 2026-12-20, király 키ᄛᅡ이): p t k 는 ㅋ ㅍ ㅌ, ᇹ 없음. p t k 는 철자가 아니라
        // 들리는 모음 길이를 따른다
        let i_before_r = v.k == "i" && !v.long && ps.get(i + 1).is_some_and(|p| p.k == "r");
        // 일반 원칙 (저자 2026-12-20): r 앞의 단모음은 모두 장모음처럼 들린다. 앞의 p t k 는 ㅋ ㅍ ㅌ
        // (kert 캐ᄛ트, csütörtök 취ᄐᆚퟛᄄᆚᆿ). ᇹ 생략은 i 만 (위)
        // 단모음 e 는 유성자음 r n m l 앞에서도 장모음처럼 들린다 (저자 2026-12-20: kell 캘ː, étel 이탤). ny 도 n 으로 본다
        // (kenyér 캐니이ᄛ: 「기계적으로는 ken/yér 로 자를 수도 있다」)
        let short_before_r = !v.long
            && ps.get(i + 1).is_some_and(|p| p.k == "r" || (v.k == "ɛ" && matches!(p.spelled, "r" | "n" | "m" | "l" | "ɲ")));
        let (mut l, mut row) = main.map(lead).unwrap_or(('ᄋ', Row::Plain));
        // ː 를 붙이는 장모음 앞의 gy 는 ᅀ 줄 (책 gyógyító ᅀᅭːᅀᅱ토ː, 저자 2026-12-19 「요ᅀᅵ토 정도로 들린다」):
        // 혀가 덜 닿아 [ʝ] 쪽으로 들린다. 단모음 앞은 ㄱ 줄 그대로 (gyertya 걔ᄛ텨ᇹ, legyen 래걘)
        if main == Some("ɟ") && v.long && !matches!(v.k, "a" | "e") {
            (l, row) = ('\u{1140}', Row::Sib);
        }
        // 장모음과 단모음 사이의 p t k 는 ᄪ ㄷ ㄱ (저자 2026-12-19 밤: átok 아독, cápa 차ᄪᅡ, rákos 라고ᄉᆛ).
        // 같은 낱말 안, 받침 없이 바로 이어질 때만
        let lenis = long_open && !v.long && !short_before_r && pre_n == 0 && onset.len() == 1 && !onset[0].brk;
        if matches!(main, Some("p" | "t" | "k")) && lenis {
            l = match l {
                'ᄑ' => '\u{112a}',
                'ᄐ' => 'ᄃ',
                _ => 'ᄀ',
            };
        } else if matches!(main, Some("p" | "t" | "k")) && tense(v, after_glottal) && !(short_before_r && !after_glottal) {
            l = match l {
                'ᄑ' => 'ᄈ',
                'ᄐ' => 'ᄄ',
                _ => 'ᄁ',
            };
        }
        // 모음 앞의 l (저자 2026-12-20 밤): 기본은 앞 블록 받침 ㄹ + 초성 ㄹ (Ölel ᄋᆚᆯ랠, világ ᄫᅵᇙ락), a 와 á 사이 (alá)
        // 에서만 초성 ㄹ 만 (talán ᄄᆟ란, család 쳐라드, vállalás ᄫᅡᆯᄅᆟ라ᄉᆛ). 자음 앞의 l 은 받침 ㄹ (아래 받침 처리)
        let l_before_a = v.k == "a" && v.long && n > 0 && ps[vi[n - 1]].k == "ɒ";
        if main == Some("l") && rest.is_empty() && onset.len() == 1 && !onset[0].brk && open_end && !l_before_a {
            if let Some(prev) = out.last_mut() {
                // 단모음 i 의 ᅵᇹ 뒤는 ㄹㆆ 겹받침
                if short_i && let Some(t) = prev.text.strip_suffix('\u{11f9}') {
                    prev.text = format!("{t}\u{11d9}");
                } else if let Some(t) = add_jong(&prev.text, 'ᆯ') {
                    prev.text = t;
                }
            }
        }
        // 유성 자음 + ér 의 é 는 ㅔ (저자 2026-12-20: mért 「미에릍처럼 들린다」, vér ᄫᅦᄛ)
        // ny 는 빼고 ㅣ 그대로 (저자 2026-12-20: kenyér 캐니이ᄛ)
        let e_before_r = v.k == "e" && v.long && main.is_some_and(|m| voiced_any(m) && m != "ɲ") && ps.get(i + 1).is_some_and(|p| p.k == "r");
        // ny + é 는 니 + 이 두 블록 (저자 2026-12-20: enyém 애니임, kenyér 캐니이ᄛ). 받침은 뒤의 이 블록에
        if main == Some("ɲ") && v.k == "e" && v.long {
            pieces.push(Piece::blk('ᄂ', 'ᅵ'));
            (l, row) = ('ᄋ', Row::Plain);
        }
        // 무성음 사이의 é 는 ㅔ, 앞 자음이 혀끝 자음 t sz s c cs 일 때만 (저자 2026-12-20: széttép 쎄뗖, fénykép 킾 은 k 뒤라
        // ㅣ 그대로). s zs cs 줄은 ㅟ 대신 ㅞ
        let e_voiceless = v.k == "e"
            && v.long
            && main.is_some_and(|m| matches!(m, "t" | "s" | "ʃ" | "ts" | "tʃ"))
            && ps.get(i + 1).is_some_and(|p| !p.vowel && !voiced_any(p.k));
        let nv = if e_before_r || e_voiceless {
            match row {
                Row::Plain => 'ᅦ',
                Row::Sib if e_voiceless => 'ᅰ',
                _ => 'ᅨ',
            }
        } else {
            vowel(v.k, row)
        };
        let mut nucleus = Piece::blk(l, nv);
        // 받침 (첫 받침 자음만 블록 밑에 들어간다)
        let mut tail: Vec<Piece> = Vec::new();
        let mut host_closed = false;
        // 낱말 끝 겹자음 (kell, itt): 받침 + ː
        let final_gem = last && coda.len() >= 2 && coda[coda.len() - 1].k == coda[coda.len() - 2].k;
        let coda_list: &[Ph] = if final_gem { &coda[..coda.len() - 1] } else { coda };
        let mut long_mark = v.long && !matches!(v.k, "a" | "e");
        let mut final_affricate = false;
        for (j, p) in coda_list.iter().enumerate() {
            let k = p.k;
            let follows = coda_list.get(j + 1).map(|x| x.k).or(after);
            // 받침을 받을 블록: 모음 블록, 또는 바로 앞에 쓴 '이' 블록 (sújt 슈잍)
            let host_open = if tail.is_empty() {
                nucleus.open()
            } else {
                tail.last().is_some_and(|t| *t == Piece::blk('ᄋ', 'ᅵ') || matches!(t, Piece::Blk('\u{114c}', _, c) if c.is_empty()))
            };
            let put = |c: char, tail: &mut Vec<Piece>, nucleus: &mut Piece| {
                let host = if tail.is_empty() { nucleus } else { tail.last_mut().unwrap() };
                if let Piece::Blk(_, _, t) = host {
                    t.push(c);
                }
            };
            let gem_first = !last && j + 1 == coda_list.len() && after == Some(k) || final_gem && j + 1 == coda_list.len();
            // 치찰음이 겹치면 (동화 egészség, 철자 asszony) 뒤 음절 초성에만 적는다 (저자 2026-12-20, egészség 애기쉭:
            // 받침 ㅅ 은 없다). 낱말 끝 겹자음은 그대로 ː
            if gem_first && !final_gem && matches!(k, "s" | "ʃ" | "z" | "ʒ") {
                continue;
            }
            // 낱말 안의 겹친 p t k 도 뒤 음절 초성에만, 된소리로 (저자 2026-12-20: széttép 쎄뗖, 원고도 tt 를 한 번만 적음)
            if gem_first && !final_gem && matches!(k, "p" | "t" | "k") {
                gem_stop = true;
                continue;
            }
            if gem_first && k != "j" {
                if let Some(c) = gem_jong(k).filter(|_| host_open) {
                    put(c, &mut tail, &mut nucleus);
                    // 긴 ny 는 받침 ㄴㆆ (hányja 한ᇹ녀, könny ᄁᆚᆫᇹː)
                    if k == "ɲ" {
                        put('\u{11f9}', &mut tail, &mut nucleus);
                    }
                    host_closed = true;
                } else {
                    tail.push(bare(k));
                }
                // 낱말 끝의 긴 파찰음·경구개음은 ː 가 아니라 받침 (막는 소리) + 제 꼴 (bújhatsz …ᇀ쯔): 받침만으로는
                // 터지는 소리 s ʃ 와 ㅣ 가 사라진다
                if final_gem && matches!(k, "ts" | "dz" | "tʃ" | "dʒ" | "c" | "ɟ") {
                    tail.push(if k == "ts" { Piece::blk('ᄍ', 'ᅳ') } else { bare(k) });
                    final_affricate = true;
                }
                continue;
            }
            // L-vocalization (책 189쪽, 저자 2026-12-19): 장모음 á ó ú 뒤, 자음 앞의 l 은 ᅌ 으로. 초성 없는 음절은 ㅇ 자리에 ᅌ 을
            // 쓰고 ㄹ 받침은 남긴다 (álmot ᅌᅡᆯ모트), 초성이 있으면 l 이 ᅌ + 같은 모음 블록이 되고 뒤 받침은 그 블록에 (múlt 무ᅌᅮᇀ)
            if k == "l" && j == 0 && v.long && matches!(v.k, "a" | "o" | "u") && (j + 1 < coda_list.len() || !last) && follows.is_some_and(|f| !is_vowel(f)) {
                if let Piece::Blk(lead @ 'ᄋ', _, t) = &mut nucleus {
                    *lead = '\u{114c}';
                    t.push('ᆯ');
                    host_closed = true;
                } else {
                    tail.push(Piece::blk('\u{114c}', vowel(v.k, row)));
                    long_mark = false;
                }
                continue;
            }
            match k {
                // 낱말 끝 r 은 모두 받침 없는 작은 ᄛ (저자 2026-12-20 「모두 함께 바꿔라」: nyár 냐ᄛ, nyer 냬ᄛ, kenyér 캐니이ᄛ)
                "r" if last && j + 1 == coda_list.len() => tail.push(bare("r")),
                "r" if follows.is_some_and(|f| r_small(f, j + 1 == coda_list.len() && after.is_some() && !last)) => tail.push(bare("r")),
                "r" | "m" | "n" | "ŋ" | "l" if host_open => {
                    let c = match k {
                        "r" => '\u{d7db}', // ퟛ
                        "m" => 'ᆷ',
                        "n" => 'ᆫ',
                        "ŋ" => 'ᆼ',
                        _ => 'ᆯ',
                    };
                    put(c, &mut tail, &mut nucleus);
                    host_closed = true;
                }
                "ɲ" if host_open => {
                    put('ᆫ', &mut tail, &mut nucleus);
                    put('\u{11f9}', &mut tail, &mut nucleus);
                    host_closed = true;
                }
                "p" | "t" | "k" if follows.is_some_and(sonorant) => tail.push(bare(k)),
                // 낱말 끝 파열음 하나는 받침. 받침의 꼴은 초성의 갈래를 따른다 (저자 2026-12-20): 초성이 ㅋ ㅌ ㅍ ㅊ ㅎ ㆄ 이면
                // ㅋ ㅌ ㅍ (csók 춐ː, hit 힡), 그 밖은 ㄱ ㄷ ㅂ (átok 아독, véd ᄫᅵ드, még 믹). 된소리 초성은 소리대로 (titok 띠똨)
                // 낱말 끝 철자 d 는 ㅡ 블록 드, 장모음이어도 ː 없이 (저자 2026-12-20 밤
                // 「헝가리 단어끝 철자 d는 '드'로」: erőd 애ᄛᆚ드, család 쳐라드, véd ᄫᅵ드)
                _ if last && coda_list.len() == 1 && p.spelled == "d" && k == "d" => {
                    tail.push(bare("d"));
                    long_mark = false;
                }
                // 뒤 무성 자음에 무성화된 끝 d 는 받침 ㄷ (저자 2026-12-20 밤: rád talál ᄛᅡᆮ ᄄᆟ랄; 원고 fényed 앧, szíved ᄫᅢᆮ)
                _ if last && coda_list.len() == 1 && p.spelled == "d" && host_open => {
                    put('ᆮ', &mut tail, &mut nucleus);
                    host_closed = true;
                }
                "p" | "t" | "k" | "b" | "d" | "g" if last && coda_list.len() == 1 && host_open => {
                    let lead_c = match &nucleus {
                        Piece::Blk(c, _, _) => *c,
                        _ => 'ᄋ',
                    };
                    let aspirated = match lead_c {
                        'ᄏ' | 'ᄐ' | 'ᄑ' | 'ᄎ' | 'ᄒ' | '\u{1157}' => true,
                        'ᄁ' | 'ᄄ' | 'ᄈ' | 'ᄍ' | 'ᄊ' => matches!(k, "p" | "t" | "k"),
                        _ => false,
                    };
                    let c = match (k, aspirated) {
                        ("p" | "b", true) => 'ᇁ',
                        ("t" | "d", true) => 'ᇀ',
                        (_, true) => 'ᆿ',
                        ("p" | "b", false) => 'ᆸ',
                        ("t" | "d", false) => 'ᆮ',
                        _ => 'ᆨ',
                    };
                    put(c, &mut tail, &mut nucleus);
                    host_closed = true;
                }
                "p" | "t" | "k" if host_open => {
                    let c = match k {
                        "p" => 'ᇁ',
                        "t" => 'ᇀ',
                        _ => 'ᆿ',
                    };
                    put(c, &mut tail, &mut nucleus);
                    host_closed = true;
                }
                // 받침 자리가 찬 뒤의 p t k 는 낱자 (szilánk 씰앙ㅋ); ㅡ 블록 뒤에서는 ㅡ 블록 (kert 깨ᄛ트)
                "p" | "t" | "k" if host_closed && tail.is_empty() => {
                    tail.push(Piece::Raw(match k {
                        "p" => "ㅍ",
                        "t" => "ㅌ",
                        _ => "ㅋ",
                    }.into()));
                }
                _ => tail.push(bare(k)),
            }
        }
        // ty c 의 받침 없는 음절은 ᇹ (티ᇹ, 치ᇹ, kutyus 꾸튜ᇹᄉᆛ; tyúk 튴 처럼 받침이 있으면 없다)
        glottal = false;
        short_i = false;
        if matches!(main, Some("c" | "ts")) && nucleus.open() {
            // c 뒤에 장모음이 오면 ᇹ 없이 초성 ㅊ 만 (저자 2026-12-20, cápa 차ᄈᆟ). 뒤 p t k 의 ㅃ ㄸ ㄲ 는 그대로
            if !(main == Some("ts") && v.long) {
                if let Piece::Blk(_, _, t) = &mut nucleus {
                    t.push('\u{11f9}');
                }
            }
            glottal = true;
        } else if v.k == "i" && !v.long && !i_before_r && !gem_stop && tail.is_empty() && nucleus.open() && !matches!(l, 'ᄁ' | 'ᄄ' | 'ᄈ' | 'ᄊ' | 'ᄍ') {
            // 단모음 i 는 ᅵᇹ (저자 2026-12-20). 받침이 없는 음절에만. ㆆ 는 초성에 오든 종성에 오든 음절에 미치는
            // 효과가 같고 경음 초성은 이미 ㆆ 를 품으므로 (ㆆ+ㄱㄷㅂㅈ = ㄲㄸㅃㅉ) 경음 뒤에는 적지 않는다 (ki 끼, titok 띠똨).
            // 뒤 p t k 를 ㅃ ㄸ ㄲ 로 바꾸지는 않는다
            if let Piece::Blk(_, _, t) = &mut nucleus {
                t.push('\u{11f9}');
            }
            short_i = true;
        }
        if final_gem && !final_affricate {
            long_mark = true;
        }
        open_end = tail.is_empty() && !long_mark && (nucleus.open() || short_i);
        long_open = v.long && coda.is_empty() && !glottal;
        pieces.push(nucleus);
        let mut text: String = pieces.iter().map(Piece::text).collect();
        if long_mark {
            text.push('ː');
        }
        text.extend(tail.iter().map(Piece::text));

        // ---- 소리
        let onset_seg: Vec<Segment> = onset.iter().map(|p| sound(p.k)).collect();
        let nucleus_seg = Segment { length: v.long.then_some(LONG_VOWEL), ..Segment::new(v.k) };
        let mut coda_seg: Vec<Segment> = coda_list.iter().map(|p| sound(p.k)).collect();
        if final_gem && let Some(c) = coda_seg.last_mut() {
            c.length = Some(GEMINATE);
        }
        out.push(Syllable { text, onset: onset_seg, nucleus: nucleus_seg, coda: coda_seg, ..Default::default() });
    }
    out
}

/// 글자 `s` 의 마지막 블록이 열려 있으면 받침 `j` 를 더한 글자
fn add_jong(s: &str, j: char) -> Option<String> {
    let mut cs: Vec<char> = s.chars().collect();
    let last = *cs.last()?;
    let u = last as u32;
    if (0xac00..=0xd7a3).contains(&u) && (u - 0xac00) % 28 == 0 {
        *cs.last_mut()? = char::from_u32(u + (j as u32 - 0x11a7))?;
    } else if (0x1161..=0x11a7).contains(&u) && last != '\u{1160}' && last != 'ᅳ' || (0xd7b0..=0xd7c6).contains(&u) {
        cs.push(j);
    } else {
        return None;
    }
    Some(cs.into_iter().collect())
}

/// 낱말 하나를 읽는다. `next`: 뒤 낱말의 첫 소리 (IPA, r 은 "r")
fn read(prefix: Option<&str>, word: &str, next: Option<&str>) -> Vec<Syllable> {
    let mut ps = prefix.map(phonemes).unwrap_or_default();
    let pre = ps.len();
    ps.extend(phonemes(word));
    assimilate(&mut ps, next);
    let mut out = syllables(&ps, next, pre);
    egy(word, &mut out);
    out
}

/// 관사·수사 egy 는 책대로 늘 받침 ㄱ (egy csók 액쵹, egy kert 액컈ᄛ트, bezár egy 배ᅀᅡᄛᅢᆨ: 저자 2026-12-19) 이고
/// 뒤 모음에 잇지 않는다. 소리는 동화를 따른다 ([ɛc] [ɛɟ])
fn is_egy(word: &str) -> bool {
    word.to_lowercase() == "egy"
}

fn egy(word: &str, syls: &mut [Syllable]) {
    if !is_egy(word) {
        return;
    }
    if let Some(s) = syls.last_mut() {
        s.text = egy_text(&s.text);
    }
}

/// '애기' '애티ᇹ' 'ᄛᅢ기' → 첫 블록의 초성 + ㅐ + 받침 ㄱ (액, ᄛᅢᆨ)
fn egy_text(t: &str) -> String {
    let Some(c) = t.chars().next() else { return t.to_string() };
    let u = c as u32;
    let lead = if (0xAC00..=0xD7A3).contains(&u) { char::from_u32(0x1100 + (u - 0xAC00) / 588).unwrap() } else { c };
    let l = lead as u32;
    if (0x1100..=0x1112).contains(&l) {
        char::from_u32(0xAC00 + (l - 0x1100) * 588 + (0x1162 - 0x1161) * 28 + 1).unwrap().to_string()
    } else {
        format!("{lead}\u{1162}\u{11a8}")
    }
}

/// 앞 낱말에서 이어 받은 첫소리 (`lead`) 를 앞에 두고 읽는다 (az idő 의 idő → ᅀᅵᄃᆚː)
fn read_led(lead: &[Ph], word: &str, next: Option<&str>) -> Vec<Syllable> {
    let mut ps = lead.to_vec();
    ps.extend(phonemes(word));
    assimilate(&mut ps, next);
    let mut out = syllables(&ps, next, 0);
    egy(word, &mut out);
    out
}

/// 소리 (IPA) → 자음 (Ph): 앞 낱말에서 이어 받은 초성을 되찾는다
fn con_of(ipa: &str) -> Option<Ph> {
    const KS: [&str; 30] = ["p", "b", "t", "d", "c", "ɟ", "k", "g", "ts", "dz", "tʃ", "dʒ", "f", "v", "s", "z", "ʃ", "ʒ", "h", "m", "n", "ɲ", "ŋ", "l", "r", "j", "x", "w", "ʔ", "ɦ"];
    let k = if ipa == "ɾ" { "r" } else { ipa };
    KS.iter().find(|x| **x == k).map(|x| con(x))
}

fn vowelless(word: &str) -> bool {
    !phonemes(word).iter().any(|p| p.vowel)
}

impl FrontEnd for JeongeumHungarian {
    fn writes_jeongeum(&self) -> bool {
        true
    }
    fn starts(&self, ch: char) -> bool {
        ch.is_ascii_alphabetic() || is_hungarian_letter(ch) || matches!(ch, 'õ' | 'û' | 'ô' | 'Õ' | 'Û' | 'Ô')
    }
    fn claims(&self, _word: &str) -> bool {
        self.on
    }
    fn word(&self, word: &str) -> Vec<Syllable> {
        read(None, word, None)
    }
    /// 모음 없는 낱말 (s = és, 그리고 pszt 같은 감탄사): 제 음표가 없고, 뒤 낱말의 첫 음절 앞에 붙는다
    /// (s a ház [ʃɒ …]). 구절 끝에 홀로 오면 소리 나지 않는다
    fn word_after(&self, word: &str, prev: Option<&str>) -> Vec<Syllable> {
        if vowelless(word) {
            return Vec::new();
        }
        read(prev.filter(|p| vowelless(p)), word, None)
    }
    /// 뒤 낱말의 첫소리에 따라 이 낱말의 끝 음절을 다시 읽는다: 유·무성 동화는 낱말 경계를 넘고
    /// (egy kert [c k]), 울림소리 앞의 p t k 는 ㅡ 블록이다 (hit remény 히트 ᄛᅦ…). 正音 층과 소리를 바꾸고,
    /// 철자 (`text`) 와 앞 낱말 (s) 에서 붙은 글자는 그대로 둔다.
    /// 뒤 낱말이 모음으로 시작하면 이 낱말의 끝 자음을 그 모음에 이어 적는다 (연음, 책 189쪽, 저자 2026-12-19:
    /// titok a 띠또 ᄁᆟ, ez a 애ᅀᆟ; 잇지 않는 자리는 아래). 소리도 옮긴다: 그 자음은 뒤 낱말 첫 음절의 초성이다
    fn leans_on(&self, prev: &str, word: &mut [Syllable], next: &mut [Syllable]) {
        let Some(first) = next.first() else { return };
        let plain = read(None, prev, None);
        if plain.is_empty() || word.len() < plain.len() {
            return;
        }
        // 앞 낱말에서 이어 받은 초성 (이 낱말이 모음으로 시작하는데 첫 음절에 초성이 있다)
        let lead: Vec<Ph> = if plain[0].onset.is_empty() && !word[0].onset.is_empty() {
            match word[0].onset.iter().map(|o| con_of(&o.ipa)).collect::<Option<Vec<Ph>>>() {
                Some(l) => l,
                None => return,
            }
        } else {
            Vec::new()
        };
        let base = if lead.is_empty() { plain.clone() } else { read_led(&lead, prev, None) };
        let vowel_next = first.onset.is_empty() && first.melisma.is_none();
        let ends_in_consonant = phonemes(prev).last().is_some_and(|p| !p.vowel);
        let melisma = word.len() > plain.len();
        // L-vocalization 으로 ᅌ 이 첫소리 자리에 선 낱말 (álmot ᅌᅡᆯ모트) 에는 잇지 않는다: 책 ᅗᅵᆫㆆ킾 ᅌᅡ모트
        // (저자 2026-12-19: 이어 적으면 파ᅌᅡ 모트 가 됐다)
        let lvoc_next = first.jeongeum.as_deref().is_some_and(|j| j.starts_with('\u{114c}'));
        let spelled: String = next.iter().map(|s| s.text.as_str()).collect();
        // 잇지 않는 자리 (저자 2026-12-20, 프랑스어 연음처럼 앞뒤 낱말에 따라): 뒤 낱말이 장모음 á ó ő í ú ű 로 시작할 때
        // (é 는 正音 에서 ㅣ, 중간 길이라 장모음으로 치지 않는다: óv és 오ᄫᅵ슈), 앞 낱말이 l 이나 y (gy ny ty ly) 로 끝날 때
        // (Ölel a, vagy el ᄫᅡ기 앨)
        let long_next = phonemes(&spelled).first().is_some_and(|p| p.vowel && p.long && p.k != "e");
        let l_or_y = prev.chars().rev().find(|c| c.is_alphabetic()).is_some_and(|c| matches!(c.to_ascii_lowercase(), 'l' | 'y'));
        if vowel_next && ends_in_consonant && !melisma && !vowelless(prev) && !is_egy(prev) && !lvoc_next && !long_next && !l_or_y {
            // 이 낱말 + 뒤 낱말을 한 줄로 읽고 다시 나눈다
            let mut ps = lead.clone();
            ps.extend(phonemes(prev));
            let n_a = plain.len();
            ps.extend(phonemes(&spelled));
            assimilate(&mut ps, None);
            let both = syllables(&ps, None, 0);
            if both.len() <= n_a {
                return;
            }
            for (i, (s, a)) in word.iter_mut().zip(both.iter()).enumerate().take(n_a) {
                let shown = s.jeongeum.clone().unwrap_or_default();
                let head = if lead.is_empty() && i == 0 { shown.strip_suffix(plain[0].text.as_str()).unwrap_or("") } else { "" };
                s.jeongeum = Some(format!("{head}{}", a.text));
                s.onset = a.onset.clone();
                s.nucleus = a.nucleus.clone();
                s.coda = a.coda.clone();
            }
            let b = &both[n_a];
            next[0].jeongeum = Some(if is_egy(&spelled) && next.len() == 1 { egy_text(&b.text) } else { b.text.clone() });
            next[0].onset = b.onset.clone();
            next[0].nucleus = b.nucleus.clone();
            next[0].coda = b.coda.clone();
            return;
        }
        let k = first.onset.first().map(|o| if o.ipa == "ɾ" { "r".to_string() } else { o.ipa.clone() });
        let Some(k) = k else { return };
        let again = if lead.is_empty() { read(None, prev, Some(&k)) } else { read_led(&lead, prev, Some(&k)) };
        // `word` 뒤에는 이 낱말에 이어 부르는 멜리스마 (~) 가 붙어 있을 수 있다
        if word.len() < again.len() || base.len() != again.len() {
            return;
        }
        for (s, (p, a)) in word.iter_mut().zip(base.into_iter().zip(again)) {
            if p.text == a.text && p.coda == a.coda && p.onset == a.onset {
                continue;
            }
            let shown = s.jeongeum.clone().unwrap_or_default();
            let head = shown.strip_suffix(p.text.as_str()).unwrap_or("");
            s.jeongeum = Some(format!("{head}{}", a.text));
            s.onset = a.onset;
            s.nucleus = a.nucleus;
            s.coda = a.coda;
        }
    }
}
