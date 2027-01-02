//! 데바나가리(산스크리트) → 正音 (《正音으로 듣고쓰다》, hun-min.com/?p=235 의 표).
//!
//! 아크샤라(자음 + 모음 기호) 하나가 노래 한 음절이다. 음절 글자는 책의 正音 표기로 보이고, 소리는 산스크리트
//! 음가로 낸다 (일본어 가나 처리기와 같은 방식).
//!
//! 표기 (책의 표, 유성 유기음은 사용자 지정 2026-11-23):
//! - 무성 무기 ㄲ ㅊ+ᇹ ㄸ ㄸ+ᇫ ㅃ, 무성 유기 ㅋ ㅊ ㅌ ㅌ+ᇫ ㅍ, 유성 무기 ㄱ ㅈ ㄷ ㄷ+ᇫ ㅂ,
//!   유성 유기는 ㅡ 를 뒤에 품은 결합모음: घ ᄀᅼ · झ ᄌᅼ · ढ ᄃᅼᇫ · ध ᄃᅼ · भ ᄇᅼ (i 앞 ᆜ, ā 앞 ᆣ).
//! - 권설음은 받침 ㅿ (ट 떠ᇫ, ष 셔ᇫ), ś 셔, s 써, h ㅎ, 비음 ङ ㆁ · ञ ㄴ · ण ㄴ+ᇫ · न ㄴ · म ㅁ, y ㅇ+j, r ㄹ, l ㄹ, v ㅸ.
//! - 모음: a ㅓ, ā ㅏ, i·ī ㅣ, u·ū ㅜ, e ㅔ, o ㅗ, ai ㆎ, au ᆠ, ṛ 리 — 책의 실제 표기(간ᄃᆜ, 써마ᄃᆜ, 빠러미ᇹ따)대로
//!   길이는 적지 않는다 (ퟅ ퟄ ᆍ 로 장단을 기계적으로 가르는 표기도 책에 있으나 쓰지 않음, 사용자 지정).
//! - anusvāra ं 는 뒤 초성의 계열에 맞춘 받침 (책 105–108쪽): 연구개 ㅇ (책은 ㆁ, 2026-12-14 규정으로 종성 [ŋ] = ㅇ),
//!   구개 ㄴㆆ, 권설 ㄴㅿ, 치 ㄴ, 순 ㅁ. 마찰음·ह·r l v y·낱말 끝 앞은 비모음 (받침 ㆁ). 앞의 짧은 a 는 ㅓ 대신 ㆍ
//!   (ᄊᆞᆫ, ᄊᆞᇰ), 긴 ā 는 ㅏ 대신 ᅟퟅ (गांधी ᄀퟅᆫᄃᆜ; ś ṣ y 뒤는 y 계열 그대로: शांति 샨띠). candrabindu 에는 쓰지 않는다.
//!   visarga ः 는 받침 ㅎ. candrabindu ँ 는 비모음: 받침 ㅎㄴ (책: 종성 ㅎㄴ 또는 다음 음절 초성 ㆁ),
//!   힌디어의 세부는 아래 힌디어 읽기.
//! - 자음 연결(virāma ्): 앞 음절이 있으면 그 받침으로, 아니면 ㅡ 를 붙인 한 음절(끄).
//!
//! 소리: a [ɐ], ā [aː], i, ī [iː], u, ū [uː], e [eː], o [oː], ai [ɐi], au [ɐu]; 무기 파열음은 기식 없음,
//! 유기는 [ʰ], 유성 유기는 숨 섞인 개방 [ʱ] (엔진의 breathy release); 권설 ʈ ʈʰ ɖ ɖʱ ɳ ʂ, 구개 tɕ dʑ ɲ ɕ.

// 힌디어 읽기 (사용자 지정 2026-12-12): 正音 스위치의 위 조각(⊙)과 오른쪽 조각(ㅡ ḥ)이 함께 켜지면 데바나가리를
// 힌디어로 읽고 힌디어식 正音 으로 적는다. 오른쪽만 켜지면 화면은 IAST, 소리는 산스크리트 그대로다. 책 《正音으로
// 듣고쓰다》의 힌디어 예 (san.pdf 3·4쪽) 에서 온 규칙:
// - 내재 모음 a 의 탈락: 낱말 끝 (बल 벌, घर ᄀᅼ르), 낱말 안의 VC_CV (पड़ना 뻐ퟛ나). 떨어져 나온 자음은 앞 음절의
//   받침 (ㅁ ㄴ ㄹ 과 ड़ ढ़; 낱말 안에서는 다른 자음도), r 은 '르', 받침으로 못 가는 자음은 ㅡ 블록 (रस 러쓰, 뜨, 드),
//   h 는 a ā 뒤에서 가로지른ㅡ (मल्लाह 멀ᄅᆣ), 그 밖에는 흐. y 로 끝나는 낱말과 낱말 안의 v y h 는 탈락시키지 않는다.
// - ai = ㅐ [ɛ], au = ᆟ [ɔ] (유성 유기음 뒤에는 ㅡ 를 따로: ओघैः 오개ㅡ해), 짧은 i [ɪ], 짧은 u = ᆗ [ʊ], a [ə], ṛ = 리 [ɾɪ],
//   비모음이 된 a 는 ㆍ (संस्कृत ᄊᆞᇰ쓰끄리ᇹ뜨).
// - 긴 ū 는 'ㅇ' 블록을 더해 적는다 (पूछ 뿌우츠, 사용자 지정 2026-12-15). 받침은 뒤 블록에 붙는다.
// - candrabindu ँ 는 산스크리트처럼 받침 ㅎㄴ 이다 (हाँ 하ᇵ, 사용자 지정 2027-01-02; 그 전에는 받침 ㆁ). 뒤 자음은 앞
//   블록의 받침으로 올리지 않고 제 블록에 적는다 (माँगने 마ᇵ그네, बाँटने 바ᇵ뜨ᇫ네, हँसते 허ᇵ스떼; 전에는 마ᇰᆨ네 처럼 받침
//   둘이 겹쳤다). 뒤 음절의 초성이 비었으면 받침 대신 그 자리에 ㆁ (कुँआ ᄁᆗᅌᅡ; 긴 ū 의 'ㅇ' 블록도: पूँछ 뿌ᅌᅮ츠).
//   권설 음절은 블록의 ㅿ 과 한 글자인 ᇲ 그대로 (टाँग 따ᇲ그: ㅿ 과 ㅎㄴ 을 합친 글자가 없다).
// - ड़ ढ़ 는 앞 음절의 받침 ퟛ ᆶ, 제 모음은 ㅇ 음절 (बड़ा 버ퟛ아, बढ़िया 벓이야). 모음 사이의 l 은 ㄹㄹ (भला ᄇᅼᆯ라),
//   권설 음절 아래에서는 ᇗ (कुण्डलिनी ᄁᆗᇈ더ᇗ리니). 받침 ṇ 은 ᇈ, 받침 r 은 '르' (कर्म 꺼르므).
// - 짧은 a 는 책에 ㅓ (벌 멀) 와 ㅏ (라쓰 랏씨) 가 섞여 있어 ㅓ 로 통일했다 (Claude 판단, 사용자에게 알림).
use super::jeongeum::{mark, MARK_ARAE, MARK_EU};
use super::syllables::FrontEnd;
use super::{Segment, Syllable};

pub fn is_deva(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c)
}

const VIRAMA: char = '\u{094D}';
const ANUSVARA: char = '\u{0902}';
const VISARGA: char = '\u{0903}';
const CANDRABINDU: char = '\u{0901}';
const NUKTA: char = '\u{093C}';

/// 자음: (正音 초성 자모, 받침 ㅿ 여부(권설), 유성 유기 여부, IPA, 기식 Some(true)/무기 Some(false)/None, 받침 자모).
struct Cons {
    lead: char,
    retro: bool,
    murmur: bool,
    ipa: &'static str,
    asp: Option<bool>,
    tail: Option<char>,
    /// ś ṣ: 모음을 y 계열로 (śa 셔)
    palatal_vowel: bool,
}

fn cons(c: char) -> Option<Cons> {
    let k = |lead, retro, murmur, ipa, asp, tail| Cons { lead, retro, murmur, ipa, asp, tail, palatal_vowel: false };
    Some(match c {
        'क' => k('ᄁ', false, false, "k", Some(false), Some('ᆨ')),
        'ख' => k('ᄏ', false, false, "k", Some(true), Some('ᆨ')),
        'ग' => k('ᄀ', false, false, "g", None, Some('ᆨ')),
        'घ' => k('ᄀ', false, true, "g", None, Some('ᆨ')),
        'ङ' => k('ᅌ', false, false, "ŋ", None, Some('ᆼ')),
        // च: 초성 ㅊ + 종성 ㆆ (처ᇹ; 사용자 지정 2026-11-27, 그 전에는 쩌). ㆆ 은 `syllable_text` 가 붙이고, 다른
        // 받침이 있는 음절에서는 ㅉ 으로 적는다 (쩐ᆮ)
        'च' => k('ᄎ', false, false, "tɕ", Some(false), Some('ᆮ')),
        'छ' => k('ᄎ', false, false, "tɕ", Some(true), Some('ᆮ')),
        'ज' => k('ᄌ', false, false, "dʑ", None, Some('ᆮ')),
        'झ' => k('ᄌ', false, true, "dʑ", None, Some('ᆮ')),
        'ञ' => k('ᄂ', false, false, "ɲ", None, Some('ᆫ')),
        'ट' => k('ᄄ', true, false, "ʈ", Some(false), Some('ᆮ')),
        'ठ' => k('ᄐ', true, false, "ʈ", Some(true), Some('ᆮ')),
        'ड' => k('ᄃ', true, false, "ɖ", None, Some('ᆮ')),
        'ढ' => k('ᄃ', true, true, "ɖ", None, Some('ᆮ')),
        'ण' => k('ᄂ', true, false, "ɳ", None, Some('ᆫ')),
        'त' => k('ᄄ', false, false, "t", Some(false), Some('ᆮ')),
        'थ' => k('ᄐ', false, false, "t", Some(true), Some('ᆮ')),
        'द' => k('ᄃ', false, false, "d", None, Some('ᆮ')),
        'ध' => k('ᄃ', false, true, "d", None, Some('ᆮ')),
        'न' => k('ᄂ', false, false, "n", None, Some('ᆫ')),
        'प' => k('ᄈ', false, false, "p", Some(false), Some('ᆸ')),
        'फ' => k('ᄑ', false, false, "p", Some(true), Some('ᆸ')),
        'ब' => k('ᄇ', false, false, "b", None, Some('ᆸ')),
        'भ' => k('ᄇ', false, true, "b", None, Some('ᆸ')),
        'म' => k('ᄆ', false, false, "m", None, Some('ᆷ')),
        'य' => Cons { palatal_vowel: true, ..k('ᄋ', false, false, "j", None, None) },
        'र' => k('ᄅ', false, false, "ɾ", None, Some('ᇙ')), // 받침 r: 책 까ᇙ마 (karma)
        'ल' => k('ᄅ', false, false, "l", None, Some('ᆯ')),
        // ळ ḷ [ɭ]: 앞 음절의 받침 ㄹㅿ 으로 적고 제 모음은 ㅇ 음절 (काळा 까ᇗ아; 사용자 지정 2026-12-12). `lateral_text`
        'ळ' => k('ᄅ', true, false, "ɭ", None, Some('ᇗ')),
        'व' => k('ᄫ', false, false, "ʋ", None, None),
        'श' => Cons { palatal_vowel: true, ..k('ᄉ', false, false, "ɕ", None, Some('ᆺ')) },
        'ष' => Cons { palatal_vowel: true, ..k('ᄉ', true, false, "ʂ", None, Some('ᆺ')) },
        'स' => k('ᄊ', false, false, "s", None, Some('ᆺ')),
        'ह' => k('ᄒ', false, false, "ɦ", None, None),
        _ => return None,
    })
}

/// 모음: (正音 중성 자모, IPA, 긴 모음 여부). `a` 는 내재 모음.
fn vowel_of(c: Option<char>) -> Option<(char, &'static str, bool)> {
    Some(match c {
        None | Some('अ') => ('ᅥ', "ɐ", false),
        Some('ा' | 'आ') => ('ᅡ', "a", true),
        Some('ि' | 'इ') => ('ᅵ', "i", false),
        Some('ी' | 'ई') => ('ᅵ', "i", true),
        Some('ु' | 'उ') => ('ᅮ', "u", false),
        Some('ू' | 'ऊ') => ('ᅮ', "u", true),
        Some('े' | 'ए') => ('ᅦ', "e", true),
        Some('ै' | 'ऐ') => ('\u{11A1}', "aɪ", true),
        Some('ो' | 'ओ') => ('ᅩ', "o", true),
        Some('ौ' | 'औ') => ('\u{11A0}', "aʊ", true),
        // 성절 r·l (사용자 지정 2026-12-12): ṛ 은 ㅡ 블록 + 받침 ㆆㄹ (그ᇹᆯ), ṝ 은 ᄛᅠ으, ḷ 은 받침 ㄹㅿ (끄ᇗ), ḹ 은
        // 받침 ㄹㅿ + 으. 표시는 `render`, 소리는 자음 + [ɾi] / [li]
        Some('ृ' | 'ऋ') => ('ᅳ', "ri", false),
        Some('ॄ' | 'ॠ') => ('ᅳ', "rii", true),
        Some('ॢ' | 'ऌ') => ('ᅳ', "li", false),
        Some('ॣ' | 'ॡ') => ('ᅳ', "lii", true),
        _ => return None,
    })
}

/// 로마자 층 (`Syllable::roman`, 사용자 지정 2026-12-10): IAST. 북쪽 조각이 꺼지고 다른 조각이 켜지면 화면이 이 층을
/// 보인다 (roman.rs). 음절마다 그 음절에 든 글자를 적는다: 초성 자음, 모음(짧은 a 는 글자가 없어도 a), anusvāra ṃ,
/// candrabindu m̐, visarga ḥ, 그리고 virāma 로 이 음절의 받침이 된 자음. 正音 표기가 적지 않는 모음의 길이(ā ī ū)도 적힌다.
fn iast_cons(c: char, nukta: bool) -> &'static str {
    match c {
        // ड़ ढ़: 힌디어의 권설 탄음 (IAST 밖의 글자, 힌디어 전사의 관례대로)
        'ड' if nukta => "ṛ",
        'ढ' if nukta => "ṛh",
        'क' => "k",
        'ख' => "kh",
        'ग' => "g",
        'घ' => "gh",
        'ङ' => "ṅ",
        'च' => "c",
        'छ' => "ch",
        'ज' => "j",
        'झ' => "jh",
        'ञ' => "ñ",
        'ट' => "ṭ",
        'ठ' => "ṭh",
        'ड' => "ḍ",
        'ढ' => "ḍh",
        'ण' => "ṇ",
        'त' => "t",
        'थ' => "th",
        'द' => "d",
        'ध' => "dh",
        'न' => "n",
        'प' => "p",
        'फ' => "ph",
        'ब' => "b",
        'भ' => "bh",
        'म' => "m",
        'य' => "y",
        'र' => "r",
        'ल' => "l",
        'ळ' => "ḷ",
        'व' => "v",
        'श' => "ś",
        'ष' => "ṣ",
        'स' => "s",
        'ह' => "h",
        _ => "",
    }
}

fn iast_vowel(c: Option<char>) -> &'static str {
    match c {
        None | Some('अ') => "a",
        Some('ा' | 'आ') => "ā",
        Some('ि' | 'इ') => "i",
        Some('ी' | 'ई') => "ī",
        Some('ु' | 'उ') => "u",
        Some('ू' | 'ऊ') => "ū",
        Some('े' | 'ए') => "e",
        Some('ै' | 'ऐ') => "ai",
        Some('ो' | 'ओ') => "o",
        Some('ौ' | 'औ') => "au",
        Some('ृ' | 'ऋ') => "ṛ",
        Some('ॄ' | 'ॠ') => "ṝ",
        Some('ॢ' | 'ऌ') => "ḷ",
        Some('ॣ' | 'ॡ') => "ḹ",
        _ => "",
    }
}

fn is_matra(c: char) -> bool {
    matches!(c, '\u{093E}'..='\u{094C}' | '\u{0962}' | '\u{0963}')
}
fn is_independent_vowel(c: char) -> bool {
    matches!(c, '\u{0904}'..='\u{0914}' | '\u{0960}' | '\u{0961}')
}

/// 유성 유기음 뒤 모음: ㅡ 를 품은 결합모음 (a ᅼ, i ᆜ, ā ᆣ, u ᆕ = ㅡ+ㅜ: भु ᄇᆕ, 사용자 지정 2026-11-27), 그 밖은
/// 그대로. e 는 한 글자로 짤 수 없어 뒤에 ㅡ 를 따로 붙인다 (भे 베ㅡ: `syllable_text`). ᆖ 는 쓰지 않는다.
fn murmur_vowel(v: char) -> char {
    match v {
        'ᅥ' => 'ᅼ',
        'ᅵ' => 'ᆜ',
        'ᅡ' => 'ᆣ',
        'ᅮ' => 'ᆕ',
        other => other,
    }
}

/// ś ṣ 의 모음: y 계열 (śa 셔, śā 샤, śu 슈, śo 쇼)
fn palatal(v: char) -> char {
    match v {
        'ᅥ' => 'ᅧ',
        'ᅡ' => 'ᅣ',
        'ᅮ' => 'ᅲ',
        'ᅩ' => 'ᅭ',
        other => other,
    }
}

fn compose(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let l = |c: char| ('\u{1100}'..='\u{1112}').contains(&c);
    let v = |c: char| ('\u{1161}'..='\u{1175}').contains(&c);
    let t = |c: char| ('\u{11A8}'..='\u{11C2}').contains(&c);
    match cs[..] {
        [a, b] if l(a) && v(b) => char::from_u32(0xAC00 + (a as u32 - 0x1100) * 588 + (b as u32 - 0x1161) * 28).map(String::from).unwrap_or(s.into()),
        [a, b, c] if l(a) && v(b) && t(c) => {
            char::from_u32(0xAC00 + (a as u32 - 0x1100) * 588 + (b as u32 - 0x1161) * 28 + (c as u32 - 0x11A7)).map(String::from).unwrap_or(s.into())
        }
        _ => s.to_string(),
    }
}

/// 한 음절의 재료.
struct Syl {
    onset: Vec<Cons>,
    vowel: (char, &'static str, bool),
    tail: Vec<(Option<char>, Segment)>,
    nasal_vowel: bool,
    /// visarga ः: 모음 뒤 ㅎ+같은 모음 한 블록 (शक्तिः 샼티히)
    visarga: bool,
    /// 낱말 끝이 아닌 짧은 i: 받침 ㆆ (पारमिता 빠러미ᇹ따, बोधिसत्त्व 보ᄃᆜᇹ싿ᄫᅡ)
    short_i_inside: bool,
    /// IAST 로 적은 이 음절 (`Syllable::roman`)
    roman: String,
    /// 힌디어로 읽는가 (위 + 오른쪽 조각)
    hindi: bool,
    /// 모음이 글자 없는 내재 모음 a 인가 (힌디어에서 탈락할 수 있다)
    inherent: bool,
    /// 힌디어: 블록 뒤에 따로 적는 자음 블록 (르, 쓰, 뜨)
    after: String,
    /// 힌디어: 낱말 끝 h 를 모음의 가로지른ㅡ 로 (멀ᄅᆣ)
    h_cross: bool,
    /// 힌디어: ड़ ढ़ 가 앞 음절의 받침으로 적혀 이 블록의 초성은 ㅇ (버ퟛ아)
    hide_lead: bool,
    /// anusvāra 가 붙었다 (앞의 a 는 ㆍ)
    anusvara: bool,
    /// candrabindu 가 붙었다
    candrabindu: bool,
    /// 힌디어: 이 음절의 candrabindu 를 받침 대신 다음 음절의 빈 초성 자리에 ㆁ 으로 적는다 (कुँआ ᄁᆗᅌᅡ)
    nasal_moves: bool,
    /// 힌디어: 앞 음절의 candrabindu 를 이 음절의 빈 초성 자리에 ㆁ 으로
    nasal_lead: bool,
}

impl Syl {
    fn new(onset: Vec<Cons>, vowel: (char, &'static str, bool), roman: String, hindi: bool, inherent: bool) -> Syl {
        let vowel = if hindi { hindi_vowel(vowel) } else { vowel };
        Syl { onset, vowel, tail: Vec::new(), nasal_vowel: false, visarga: false, short_i_inside: false, roman, hindi, inherent, after: String::new(), h_cross: false, hide_lead: false, anusvara: false, candrabindu: false, nasal_moves: false, nasal_lead: false }
    }
    /// 받침도, 뒤에 붙은 블록도 없다
    fn open(&self) -> bool {
        self.tail.is_empty() && self.after.is_empty() && !self.h_cross
    }
    fn retro(&self) -> bool {
        self.onset.last().is_some_and(|k| k.retro) && !self.hide_lead
    }
    /// 힌디어의 긴 ū: 'ㅇ' 블록을 더해 적는다. 유성 유기음 뒤는 이미 ㅎ 블록으로 적고 (धूलि 두훌), ś ṣ y 뒤는 ㅠ 다
    fn long_u(&self) -> bool {
        self.hindi && self.vowel.0 == 'ᅮ' && self.vowel.2 && !self.onset.last().is_some_and(|k| k.palatal_vowel || (k.murmur && !self.hide_lead))
    }
}

/// 힌디어의 모음: a [ə], 짧은 i [ɪ], 짧은 u [ʊ], ai ㅐ [ɛ], au ᆟ [ɔ]
fn hindi_vowel(v: (char, &'static str, bool)) -> (char, &'static str, bool) {
    match v.1 {
        "ɐ" => ('ᅥ', "ə", false),
        "i" if !v.2 => ('ᅵ', "ɪ", false),
        "u" if !v.2 => ('ᅮ', "ʊ", false),
        "aɪ" => ('ᅢ', "ɛ", true),
        "aʊ" => ('\u{119F}', "ɔ", true),
        _ => v,
    }
}

/// virāma 자음을 앞 음절의 받침으로. 힌디어의 r 은 받침 글자가 아니라 뒤의 '르' (कर्म 꺼르므)
fn close(prev: &mut Syl, p: &Cons) {
    let seg = Segment { aspirated: p.asp, ..Segment::new(p.ipa) };
    if prev.hindi && p.ipa == "ɾ" {
        prev.after.push_str("르");
        prev.tail.push((None, seg));
    } else {
        prev.tail.push((p.tail, seg));
    }
}

/// 힌디어: 내재 모음이 탈락한 자음 `k` 를 앞 음절에 붙인다. `last`: 낱말 끝에서 탈락했다
fn attach(prev: &mut Syl, k: &Cons, last: bool) {
    let seg = Segment { aspirated: k.asp, ..Segment::new(if k.ipa == "ɦ" { "h" } else { k.ipa }) };
    let open = prev.open();
    // candrabindu 뒤의 자음은 받침으로 올리지 않고 제 블록에 (माँगने 마ᇵ그네; 사용자 지정 2027-01-02)
    let nasal = prev.candrabindu;
    let plain_a = matches!(prev.vowel.0, 'ᅥ' | 'ᅡ') && !prev.nasal_vowel && !prev.onset.last().is_some_and(|c| c.murmur || c.palatal_vowel);
    // 권설 음절 아래에는 ㄹ ㄴ 만 겹쳐 적을 수 있다 (ᇗ ᇈ)
    let fits = |ch: char| open && !nasal && (!prev.retro() || matches!(ch, 'ᆯ' | 'ᆫ'));
    let sonorant = matches!(k.ipa, "m" | "n" | "l" | "ɽ" | "ɳ" | "ɭ");
    let block = match (k.ipa, k.tail) {
        ("ɦ", _) if open && plain_a => {
            prev.h_cross = true;
            None
        }
        ("ɦ", _) => Some("흐".to_string()),
        ("ɾ", _) => Some("르".to_string()),
        (_, Some(ch)) if (sonorant || !last) && fits(ch) => {
            prev.tail.push((Some(ch), seg));
            return;
        }
        ("ʋ", _) => Some("ㅸ".to_string()),
        // 낱말 안의 s 는 스 (हँसते 허ᇵ스떼), 낱말 끝은 전처럼 쓰 (साँस 싸ᇵ쓰)
        ("s", _) if nasal && !last => Some("스".to_string()),
        ("ʂ", _) => Some(compose(&format!("{}ᅴ", k.lead))),
        _ => Some(compose(&format!("{}ᅳ{}", k.lead, if k.retro { "ᇫ" } else { "" }))),
    };
    if let Some(b) = block {
        prev.after.push_str(&b);
    }
    prev.tail.push((None, seg));
}

/// 힌디어: 내재 모음 a 의 탈락
fn hindi_schwa(syls: &mut Vec<Syl>) {
    let deletable = |s: &Syl| s.inherent && s.tail.is_empty() && s.after.is_empty() && !s.nasal_vowel && !s.visarga && !s.onset.is_empty();
    let bare = |s: &Syl| s.roman.strip_suffix('a').unwrap_or(&s.roman).to_string();
    // 낱말 끝
    if syls.len() >= 2 && deletable(&syls[syls.len() - 1]) && syls[syls.len() - 1].onset.last().is_some_and(|k| k.ipa != "j") {
        let last = syls.pop().unwrap();
        let prev = syls.last_mut().unwrap();
        for k in &last.onset {
            attach(prev, k, true);
        }
        prev.roman.push_str(&bare(&last));
    }
    // 낱말 안: 열린 음절과 자음 하나로 시작하는 음절 사이 (VC_CV), 뒤에서부터
    let mut j = syls.len().saturating_sub(2);
    while j >= 1 && j + 1 < syls.len() {
        let k = &syls[j].onset;
        // 뒤 음절의 모음이 낱말 끝에 남겨 둔 내재 모음이면 (समय 의 य) 그것은 소리로는 없는 모음이다: 탈락시키지 않는다
        let next_real = !(j + 2 == syls.len() && deletable(&syls[j + 1]));
        if deletable(&syls[j]) && k.len() == 1 && (k[0].tail.is_some() || k[0].ipa == "ɾ") && syls[j - 1].open() && !syls[j - 1].visarga && syls[j + 1].onset.len() == 1 && next_real {
            let s = syls.remove(j);
            attach(&mut syls[j - 1], &s.onset[0], false);
            let r = bare(&s);
            syls[j - 1].roman.push_str(&r);
        }
        j -= 1;
    }
}

/// 앞 음절의 받침으로 적는 자음: ळ 는 언제나 ᇗ (까ᇗ아). 힌디어에서는 ड़ ढ़ 도 ퟛ ᆶ 로 (버ퟛ아), 모음 사이의 l 은 앞
/// 음절에도 ㄹ (ᄇᅼᆯ라). 소리는 제 음절의 초성 그대로다
fn lateral_text(syls: &mut [Syl], hindi: bool) {
    for j in 1..syls.len() {
        let (a, b) = syls.split_at_mut(j);
        let (prev, cur) = (a.last_mut().unwrap(), &mut b[0]);
        if cur.onset.len() != 1 || !prev.open() || prev.visarga || (hindi && prev.candrabindu) {
            continue;
        }
        let k = &cur.onset[0];
        if (k.ipa == "ɭ" || (hindi && k.ipa == "ɽ")) && !prev.retro() {
            prev.tail.push((k.tail, Segment::new("")));
            cur.hide_lead = true;
        } else if hindi && k.ipa == "l" {
            prev.tail.push((Some('ᆯ'), Segment::new("")));
        }
    }
}

pub struct JeongeumDeva;

impl FrontEnd for JeongeumDeva {
    fn writes_jeongeum(&self) -> bool {
        true
    }
    fn starts(&self, c: char) -> bool {
        is_deva(c) && c != '\u{0964}' && c != '\u{0965}'
    }
    fn word(&self, run: &str) -> Vec<Syllable> {
        let cs: Vec<char> = run.chars().collect();
        let hindi = mark(MARK_ARAE) && mark(MARK_EU);
        let mut syls: Vec<Syl> = Vec::new();
        let mut pending: Vec<Cons> = Vec::new(); // virāma 로 이어진 자음
        let mut pending_iast: Vec<&'static str> = Vec::new(); // 그 자음들의 IAST
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            // nukta: ड़ ढ़ = 권설 탄음 ɽ (ᅟᅠퟛ), 그 밖은 무시
            let nukta = cs.get(i + 1) == Some(&NUKTA);
            if let Some(mut k) = cons(c) {
                if nukta && matches!(c, 'ड' | 'ढ') {
                    // 힌디어: 받침으로 적을 때 ड़ 는 ퟛ, ढ़ 는 ᆶ (뻐ퟛ나, 뻟나)
                    k = Cons { lead: 'ᄅ', retro: true, ipa: "ɽ", tail: Some(if hindi && c == 'ढ' { 'ᆶ' } else { 'ퟛ' }), asp: None, ..k };
                }
                if hindi && c == 'ण' {
                    k.tail = Some('ᇈ'); // 받침 ṇ = ㄴㅿ (ᄁᆗᇈ)
                }
                i += if nukta { 2 } else { 1 };
                let latin = iast_cons(c, nukta);
                if cs.get(i) == Some(&VIRAMA) {
                    pending.push(k);
                    pending_iast.push(latin);
                    i += 1;
                    continue;
                }
                let matra = (i < cs.len() && is_matra(cs[i])).then(|| cs[i]);
                let v = if let Some(m) = matra {
                    i += 1;
                    vowel_of(Some(m))
                } else {
                    vowel_of(None)
                };
                let Some(v) = v else { continue };
                // 앞 음절이 있으면 virāma 자음의 첫째(같은 자음이 겹치면 그것까지: त्त 싿)만 앞 음절 받침으로 가고
                // (धर्म 덜.머, बुद्ध 붇.ᄃᅼ), 나머지는 이 자음과 함께 초성 (आङ्ग्ले 앙.그레, चन्द्र 쩐.드러, शास्त्र 샷.뜨라;
                // 사용자 지정 2026-12-12). 앞 음절의 받침 자리를 anusvāra 가 이미 차지했으면 모두 초성 (संस्कृत 써ᇰ.스끄리).
                // 낱말 첫머리의 겹자음(क्ष, प्र)은 초성으로 남는다
                let mut onset = std::mem::take(&mut pending);
                let mut roman = String::new();
                if !syls.is_empty() {
                    let prev = syls.last_mut().unwrap();
                    // 권설 음절(받침 ㅿ)에는 다른 받침을 붙이지 않고 virāma 자음을 모두 뒤 음절 초성으로 넘긴다:
                    // ᇫ 뒤의 받침은 글꼴에서 깨진다 (णस्य 너ᇫ.셔, षष्ठ 셔ᇫ.싀터ᇫ; 사용자 지정 2026-12-12)
                    // 성절 r·l 음절(그ᇹᆯ, 끄ᇗ)도 받침 자리가 차 있으므로 같다 (कृष्ण 끄ᇹᆯ.싀너ᇫ)
                    let retro_syllable = prev.onset.last().is_some_and(|k| k.retro) || (!hindi && matches!(prev.vowel.1, "ri" | "rii" | "li" | "lii"));
                    // 힌디어의 candrabindu 뒤도 모두 초성으로 (अँग्रेज़ी 어ᇵ.그레.지)
                    let nasal = hindi && prev.candrabindu;
                    let n = if prev.tail.is_empty() && !onset.is_empty() && !retro_syllable && !nasal {
                        1 + onset[1..].iter().take_while(|p| p.lead == onset[0].lead && p.ipa == onset[0].ipa).count()
                    } else {
                        0
                    };
                    // s + y 는 받침으로 가르지 않고 함께 뒤 음절 초성 (रामस्य 라.머.셔; 사용자 지정 2026-12-12). 다른 자음 + y
                    // 는 그대로 (सत्य 썯.여)
                    let n = if n > 0 && n == onset.len() && onset[n - 1].ipa == "s" && k.ipa == "j" { n - 1 } else { n };
                    for p in onset.drain(..n) {
                        close(prev, &p);
                    }
                    prev.roman.extend(pending_iast.drain(..n));
                    roman.extend(pending_iast.drain(..));
                } else {
                    roman.extend(pending_iast.drain(..));
                }
                onset.push(k);
                roman.push_str(latin);
                roman.push_str(iast_vowel(matra));
                syls.push(Syl::new(onset, v, roman, hindi, matra.is_none()));
            } else if is_independent_vowel(c) {
                i += 1;
                let Some(v) = vowel_of(Some(c)) else { continue };
                let mut roman: String = pending_iast.drain(..).collect();
                roman.push_str(iast_vowel(Some(c)));
                syls.push(Syl::new(std::mem::take(&mut pending), v, roman, hindi, false));
            } else if c == ANUSVARA {
                i += 1;
                // 뒤 초성의 계열에 맞춘 비음 받침 (책 105–108쪽): 연구개 ㅇ (책 고호ᇰᄀᆣ 의 ㆁ 을 2026-12-14 규정의
                // 종성 [ŋ] = ㅇ 으로), 구개 ㄴㆆ, 권설 ㄴㅿ, 치 ㄴ, 순 ㅁ. 마찰음·ह·끝 앞은 비모음. 소리는 전과 같다
                // (구개·권설 앞도 [n])
                let next = cs.get(i).copied().and_then(cons);
                if let Some(prev) = syls.last_mut() {
                    prev.roman.push('ṃ');
                    prev.anusvara = true;
                    match next.as_ref().map(|n| n.ipa) {
                        Some("k" | "g" | "ŋ") => prev.tail.push((Some('ᆼ'), Segment::new("ŋ"))),
                        Some("p" | "b" | "m") => prev.tail.push((Some('ᆷ'), Segment::new("m"))),
                        Some("tɕ" | "dʑ" | "ɲ") => {
                            prev.tail.push((Some('ᆫ'), Segment::new("n")));
                            prev.tail.push((Some('ᇹ'), Segment::new("")));
                        }
                        Some("ʈ" | "ɖ" | "ɳ") => prev.tail.push((Some('ᇈ'), Segment::new("n"))),
                        Some("t" | "d" | "n") => prev.tail.push((Some('ᆫ'), Segment::new("n"))),
                        _ => {
                            prev.tail.push((Some('ᇰ'), Segment::new("")));
                            prev.nasal_vowel = true;
                        }
                    }
                }
            } else if c == VISARGA {
                i += 1;
                if let Some(prev) = syls.last_mut() {
                    prev.visarga = true;
                    prev.tail.push((None, Segment::new("h")));
                    prev.roman.push('ḥ');
                }
            } else if c == CANDRABINDU {
                i += 1;
                if let Some(prev) = syls.last_mut() {
                    prev.nasal_vowel = true;
                    prev.candrabindu = true;
                    prev.roman.push_str("m\u{310}");
                }
            } else {
                i += 1;
            }
        }
        // 낱말 끝의 virāma 자음: 마지막 음절의 받침
        for p in pending.drain(..) {
            if let Some(prev) = syls.last_mut() {
                if hindi && prev.candrabindu {
                    attach(prev, &p, true);
                } else {
                    close(prev, &p);
                }
            }
        }
        if let Some(prev) = syls.last_mut() {
            prev.roman.extend(pending_iast.drain(..));
        }
        if hindi {
            hindi_schwa(&mut syls);
        }
        lateral_text(&mut syls, hindi);
        if hindi {
            for j in 1..syls.len() {
                let (a, b) = syls.split_at_mut(j);
                let (prev, cur) = (a.last_mut().unwrap(), &mut b[0]);
                if prev.candrabindu && !prev.long_u() && cur.onset.is_empty() && !matches!(cur.vowel.1, "ri" | "rii" | "li" | "lii") {
                    prev.nasal_moves = true;
                    cur.nasal_lead = true;
                }
            }
        }
        // 책: 짧은 i 뒤 무성 자음 앞에서만 ㆆ (빠러미ᇹ따, 보ᄃᆜᇹ싿, 바후띠ᇹ꺼; ᄫᅵ베더 는 없음)
        let next_voiceless: Vec<bool> = (0..syls.len())
            .map(|j| {
                syls.get(j + 1).and_then(|n| n.onset.first()).is_some_and(|k| {
                    matches!(k.ipa.chars().next(), Some('k' | 't' | 'p' | 's' | 'ɕ' | 'ʂ' | 'ʈ'))
                })
            })
            .collect();
        // 힌디어: 탈락한 자음이 뒤에 블록으로 붙은 음절도 받침 자리는 비어 있다 (끄리ᇹ뜨); 그 자음이 무성이면 ㆆ
        let own_voiceless: Vec<Option<bool>> = syls
            .iter()
            .map(|s| s.tail.iter().find(|(_, g)| !g.ipa.is_empty()).map(|(_, g)| matches!(g.ipa.chars().next(), Some('k' | 't' | 'p' | 's' | 'ɕ' | 'ʂ' | 'ʈ'))))
            .collect();
        for (j, s) in syls.iter_mut().enumerate() {
            s.short_i_inside = if s.hindi {
                let short_i = (s.vowel.0 == 'ᅵ' && !s.vowel.2) || s.vowel.1 == "ri";
                // candrabindu 의 ㅎㄴ 도 받침이다: ㆆ 을 겹쳐 적지 않는다 (सिँचाई 씨ᇵ차ᇹ이; 그 전에는 씨ᇰᇹ)
                short_i && !s.candrabindu && s.tail.iter().all(|(t, _)| t.is_none()) && !s.h_cross && !s.visarga && own_voiceless[j].unwrap_or(next_voiceless[j])
            } else {
                s.vowel.1 == "i" && !s.vowel.2 && s.vowel.0 == 'ᅵ' && s.tail.is_empty() && next_voiceless[j]
            };
        }
        syls.into_iter().map(render).collect()
    }
}

fn render(s: Syl) -> Syllable {
    let (mut vj, vipa, long) = s.vowel;
    let plain_v = vj;
    let main = s.onset.last();
    // 유성 유기음 + 2모라 모음(ū o ai au): ㅎ 를 다시 살려 뒤에 한 블록 (भूमि 부후.미, भौतिक 바후.띠꺼, घो 고호;
    // 책). ā ī i a 는 ㅡ 결합모음(ᆣ ᆜ ᅼ)에 수납, e 는 숨을 적지 않는다 (विभेद ᄫᅵ베더)
    let mut revived: Option<char> = None;
    // 유성 유기음 + e: 베ㅡ 처럼 블록 뒤에 ㅡ 를 따로 적는다 (한 글자로 조합되지 않는다; 사용자 지정 2026-11-27)
    let mut trailing_eu = false;
    if let Some(k) = main {
        if k.murmur && !s.hide_lead {
            match (vj, long) {
                ('ᅮ', true) => revived = Some('ᅮ'),
                ('ᅩ', _) => revived = Some('ᅩ'),
                ('\u{11A1}', _) => {
                    vj = 'ᅡ';
                    revived = Some('ᅵ');
                }
                ('\u{11A0}', _) => {
                    vj = 'ᅡ';
                    revived = Some('ᅮ');
                }
                // 힌디어의 ai au (ㅐ ᆟ) 도 e 처럼 (ओघैः 오개ㅡ해)
                ('ᅦ' | 'ᅢ' | '\u{119F}', _) => trailing_eu = true,
                _ => vj = murmur_vowel(vj),
            }
        }
        if k.palatal_vowel {
            vj = palatal(vj);
        }
    }
    if s.hindi {
        if s.h_cross {
            vj = murmur_vowel(vj);
        }
        if vj == 'ᅮ' && !long {
            vj = '\u{1197}'; // 짧은 u [ʊ] = ᆗ
        }
    }
    // anusvāra 앞의 짧은 a 는 ㅓ 대신 ㆍ: 받침을 비음 자음으로 만들거나 모음을 비음화하므로 (책: ᄊᆞᆫ쓰까르,
    // ᄊᆞᇰ쓰끄리ᇹ뜨). 긴 ā 는 ㅏ 대신 ᅟퟅ (गांधी ᄀퟅᆫᄃᆜ). ś ṣ y 뒤의 y 계열(샨)과 유성 유기음 뒤의 ᆣ 는 그대로.
    // candrabindu 에는 쓰지 않는다 (हाँ 하ᇵ, हँस 허ᇵ). 사용자 지정 2026-12-15. 소리는 그대로
    if s.anusvara {
        if vj == 'ᅥ' {
            vj = '\u{119E}';
        } else if vj == 'ᅡ' {
            vj = '\u{D7C5}';
        }
    }
    // 힌디어의 긴 ū: 'ㅇ' 블록을 더해 길이를 적는다 (पूछ 뿌우츠). candrabindu 가 붙으면 그 블록의 초성이 ㆁ
    // (पूँछ 뿌ᅌᅮ츠; 사용자 지정 2026-12-15). 받침은 뒤 블록에 붙는다. 소리는 모음 하나 그대로
    let long_u = s.long_u();
    let nasal_block = long_u && s.candrabindu;
    // 正音 글자: 겹자음 초성은 앞 자음마다 ㅡ 를 붙인 블록 (끄셔ᇫ), 마지막 자음 + 모음 + 받침
    let mut text = String::new();
    // s + y (स्य) 는 한 블록: 초성 ㅅ + y 계열 모음 (णस्य 너ᇫ.셔; 사용자 지정 2026-12-12). 소리는 [s j] 그대로
    let n_on = s.onset.len();
    let sy = n_on >= 2 && s.onset[n_on - 2].ipa == "s" && main.is_some_and(|k| k.ipa == "j");
    for k in s.onset.iter().take(n_on.saturating_sub(if sy { 2 } else { 1 })) {
        // 모음 없는 권설 ʂ 는 싀 (लक्ष्मी 럭.싀미; 사용자 지정 2026-12-12, tʂ 츼 · dʐ 즤 와 같은 짝). 다른 권설음은 ㅡ
        // 블록에 받침 ㅿ
        if k.ipa == "ʂ" {
            text.push_str(&compose(&format!("{}ᅴ", k.lead)));
        } else {
            text.push_str(&compose(&format!("{}ᅳ{}", k.lead, if k.retro { "ᇫ" } else { "" })));
        }
    }
    let lead = if sy {
        'ᄉ'
    } else if s.hide_lead {
        'ᄋ'
    } else if s.nasal_lead {
        'ᅌ'
    } else {
        main.map_or('ᄋ', |k| k.lead)
    };
    // 성절 r·l (사용자 지정 2026-12-12): ṛ 그ᇹᆯ (ㅡ 블록 + 받침 ㆆㄹ), ṝ (끄)ᄛᅠ으, ḷ 끄ᇗ (받침 ㄹㅿ), ḹ 끄ᇗ으.
    // 자음이 없으면 (ऋ ॠ ऌ ॡ) 으ᇹᆯ · ᄛᅠ으 · 으ᇗ · 으ᇗ으. 소리는 자음 + [ɾi] / [li]
    let vocalic_r = matches!(vipa, "ri" | "rii");
    let vocalic_l = matches!(vipa, "li" | "lii");
    let mut block = match vipa {
        // 힌디어: ṛ = 리 (끄리)
        "ri" | "rii" if s.hindi => {
            if lead != 'ᄋ' {
                text.push_str(&compose(&format!("{lead}ᅳ")));
            }
            "리".to_string()
        }
        "ri" => format!("{lead}ᅳᇹᆯ"),
        "li" => format!("{lead}ᅳᇗ"),
        "rii" => {
            if lead != 'ᄋ' {
                text.push_str(&compose(&format!("{lead}ᅳ")));
            }
            text.push_str("ᄛᅠ");
            "으".to_string()
        }
        "lii" => {
            text.push_str(&format!("{lead}ᅳᇗ"));
            "으".to_string()
        }
        _ => format!("{lead}{vj}"),
    };
    let retro = s.retro();
    if retro {
        block.push('ᇫ');
    }
    // 받침 (같은 자음이 겹치면 하나만: त्त 싿) — ㅎ 를 살린 블록이 있으면 그 블록에 (고호ᇰ)
    let mut tails: Vec<char> = Vec::new();
    for t in s.tail.iter().filter_map(|(t, _)| *t) {
        if tails.last() != Some(&t) {
            tails.push(t);
        }
    }
    // candrabindu: 받침 ㅎㄴ (책 105–108쪽, 힌디어도: 사용자 지정 2027-01-02), 힌디어는 다음 블록의 초성이 비었으면 그 자리의 ㆁ.
    // 힌디어의 권설 음절은 받침 ㆁ 으로 두어 아래에서 블록의 ㅿ 과 함께 ᇲ 가 된다 (टाँग 따ᇲ그). ㅎ 를 살린 블록(ढूँ 두ᇫ후ᇵ)에는
    // ㅿ 이 없다
    if s.candrabindu && !nasal_block && !s.nasal_moves {
        tails.insert(0, if s.hindi && retro && revived.is_none() { 'ᇰ' } else { 'ᇵ' });
    }
    // 권설 음절 + 권설 앞 anusvāra (ㄴㅿ): 블록의 ㅿ 은 ᇈ 에 든다
    if retro && tails.first() == Some(&'ᇈ') {
        block.pop();
    }
    // 권설 음절의 비모음: 받침 ㆁ 과 블록의 ㅿ 를 한 글자 ᇲ 로 (षां 샤ᇲ; 사용자 지정 2026-12-15, 폴란드어 쇼ᇲ 와 같은
    // 꼴). ᇫᇰ 두 자모는 글꼴에서 깨진다. 2026-12-12 에는 ᇫᆼ 으로 피해 갔으나 2026-12-14 규정으로 ᆼ 은 [ŋ] 이다
    if retro && tails.first() == Some(&'ᇰ') {
        block.pop();
        tails[0] = 'ᇲ';
    }
    // 힌디어: 권설 음절 아래의 받침 ㄹ ㄴ 은 ㅿ 과 한 글자로 (더ᇗ, ᇈ)
    if s.hindi && retro && tails.len() == 1 && matches!(tails[0], 'ᆯ' | 'ᆫ') {
        block.pop();
        tails[0] = if tails[0] == 'ᆯ' { 'ᇗ' } else { 'ᇈ' };
    }
    // च (무기 ㅊ) 는 받침 ㆆ 으로 छ (처) 와 가른다 (처ᇹ). 다른 받침이 있으면 ㆆ 을 적을 자리가 없으므로 ㅉ 으로
    // 적는다 (चन्द्र 쩐ᆮ러; 사용자 지정 2026-11-27)
    let unaspirated_c = main.is_some_and(|k| k.lead == 'ᄎ' && k.asp == Some(false)) && revived.is_none();
    let ca = unaspirated_c && tails.is_empty();
    let block = if unaspirated_c && !ca { block.replacen('ᄎ', "ᄍ", 1) } else { block };
    let mut last_block = match revived {
        Some(r) => {
            text.push_str(&compose(&block));
            format!("ᄒ{r}")
        }
        None => block,
    };
    if long_u {
        text.push_str(&compose(&last_block));
        last_block = format!("{}ᅮ", if nasal_block { 'ᅌ' } else { 'ᄋ' });
    }
    last_block.extend(tails);
    // 짧은 i 의 ㆆ 이 다른 받침(권설 ㅿ)과 겹치면 ㆆ 을 뺀다. 초성이 ㅅ 이면 ㆆ 대신 ㅆ (षितं 씨ᇫ.떠ᇰ); ㄱ ㄷ ㅂ ㅈ 은 된소리로
    // 바꾸지 않는다 (पीडित 삐.디ᇫ.떠, मणि 머.니ᇫ; 사용자 지정 2026-12-12). ᇫᇹ 는 글꼴에서 깨진다
    let mut glottal = s.short_i_inside || ca;
    if s.short_i_inside && !ca && retro {
        glottal = false;
        if last_block.starts_with('ᄉ') {
            last_block = last_block.replacen('ᄉ', "ᄊ", 1);
        }
    }
    if glottal {
        last_block.push('ᇹ');
    }
    text.push_str(&compose(&last_block));
    if trailing_eu {
        text.push('ㅡ');
    }
    text.push_str(&s.after);
    if s.visarga {
        // ḥ: 직전 모음에 ㅎ (iḥ 히, uḥ 후, aḥ 허)
        let v = match plain_v {
            'ᅵ' => 'ᅵ',
            'ᅮ' => 'ᅮ',
            'ᅦ' | '\u{11A1}' => 'ᅦ',
            'ᅩ' | '\u{11A0}' => 'ᅩ',
            'ᅡ' => 'ᅡ',
            'ᅢ' => 'ᅢ',
            _ => 'ᅥ',
        };
        text.push_str(&compose(&format!("ᄒ{v}")));
    }
    // 소리
    let onset: Vec<Segment> = s
        .onset
        .iter()
        .map(|k| Segment { aspirated: k.asp, vot: (k.asp == Some(true)).then_some(0.07), breathy: k.murmur.then_some(true), ..Segment::new(k.ipa) })
        .collect();
    let mut onset = onset;
    let vipa = if vocalic_r {
        onset.push(Segment::new("ɾ"));
        if s.hindi { "ɪ" } else { "i" }
    } else if vocalic_l {
        onset.push(Segment::new("l"));
        "i"
    } else {
        vipa
    };
    let coda: Vec<Segment> = s.tail.into_iter().map(|(_, seg)| seg).filter(|seg| !seg.ipa.is_empty()).collect();
    // 긴 모음은 노래에서 음표가 길이를 정하므로 소리값은 짧은 모음과 같다
    let _ = long;
    let nucleus = Segment { nasalized: s.nasal_vowel.then_some(true), ..Segment::new(vipa) };
    Syllable { text, roman: (!s.roman.is_empty()).then_some(s.roman), onset, nucleus, coda, ..Default::default() }
}
