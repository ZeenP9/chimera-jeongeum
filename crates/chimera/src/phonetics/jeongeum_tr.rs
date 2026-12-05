//! 터키어 → 正音 표기 (fork). 화면의 정간보에만 쓰인다: 소리는 원본 터키어 처리기(turkish.rs)가 내는
//! 그대로이고, 이 파일은 그 소리(IPA)와 철자(ğ 의 자리)를 正音 글자로 옮겨 적는다.
//!
//! 근거: 사용자의 터키어 正音 표기 예 (tur.hwpx) 와 2026-12-01 ~ 02 의 결정.
//! 일반 원칙은 사용자의 「튀르키예어」 글자표 (tur2.hwpx, 2026-12-02) 를 따른다.
//! 줄마다의 꼴은 사용자의 표 (tur.hwpx 의 고친 판, 2026-12-02) 그대로이고, 프로젝트 문서 tur.md 에 전체 표가 있다.
//! - 모음 a e i ı o u ö ü = ㅏ ㅔ ㅣ ㅡ ㅗ ㅜ ᆚ ᆛ. ö 뒤의 받침 y 는 합치지 않고 제 블록 이 (böyle ᄇᆚ일레, öyle ᄋᆚ일레;
//!   사용자 지정 2026-12-06: b d f h l m n p r t v 와 초성 없는 자리). 그 목록에 없는 s z 줄만 이전대로 ㅚ 한 글자 (söyle 쐬레).
//! - 같은 음절의 받침 m n l r 앞의 e 는 [ɛ~æ] 라 ㅐ (Özlem ᄋᆚᅀᅳᆯ램, ben 밴; y 계는 ㅒ).
//! - 구개음 k g ([c ɟ]: 전설모음 앞, 그리고 â û 앞) 는 y 줄로 적는다: ge 계, ke 켸 (받침 m n l r 앞은 걔 컈),
//!   gi 기, gü 귀, kü 퀴, kâr 캬ퟝ; ö 는 ㅚ (gö 괴, kö 쾨), öy 는 합치지 않고 ㅚ + 이 (köy 쾨이), üy 는 ᆔ. 받침 자리의 k 는 그대로 ㅋ.
//! - y = ㅇ + ㅑ ㅕ ㅛ ㅠ 줄 (yı ᄋᆜ); yö 는 ᄋퟂ (ㅣ+ㅛ), yü 는 ᄋퟃ (ㅣ+ㅠ) (사용자 지정 2026-12-05 밤; 그 전에는 외, 위).
//!   yöy 는 낱말이 없어 표기를 정하지 않았다 (사용자의 표에서 빈칸). 전용 꼴 없이 일반 규칙대로 ᄋퟂ이 가 나온다.
//! - ş ç c j (ᄉᆞ ᄎᆞ ᄌᆞ ᅀᆞ) 는 자음이 품은 성분에 모음을 더한 꼴로 네 줄이 같다: a ㅘ, e ㅞ, ı ᆜㅜ (正音 의 [ʏ] 글자),
//!   i ㅟ, o ㅛ, ö ㅚ, u ㅠ, ü ퟃ (ㅣ+ㅠ), üy ᆔ (ㅠ+ㅣ) (şimdi 쉼디, çocuk 쵸즄, gücün 귀ᄌퟃᆫ). öy 는 합치지 않는다: ㅚ + 이 (şöyle 쇠일레).
//!   ü üy 의 꼴과 öy 를 합치지 않는 것은 사용자 지정 2026-12-05 (öy 는 낮에 ퟂ 로 했다가 밤에 ㅚ + 이 로 바꿈):
//!   이전의 öy = ᆈ (ㆉ) 가 다른 언어의 ㆉ = œ 와 겹치던 것을 푼다. 이 줄 (ş ç c j, öy üy 는 g k 도) 에만 해당하고 다른 자음 줄로 넓히지 않는다.
//!   모음 없는 자리 (낱말 끝·자음 앞) 는 ᆛ (baş 바ᄉᆛ, maç 마ᄎᆛ, sac 싸ᄌᆛ, garaj 가라ᅀᆛ). EN 창의 끝소리와 같은 꼴.
//! - p t k = ㅍ ㅌ ㅋ (된소리로 적지 않는다), s = ㅆ (모음 없는 s 는 스: as 아스 / ası 아쓰),
//!   z = ㅿ (낱말 끝은 낱글자 ㅿ: kız 크ㅿ / kızı 크ᅀᅳ; 자음 앞은 ᅀᅳ: özlem ᄋᆚᅀᅳᆯ램), v ㅸ, f ㆄ, h ㅎ.
//! - 받침 r = ퟝ (가벼운 ㄹ): 키메라는 노래가 기본이라 탄음 r 을 모음 뒤 받침으로 넣어 한 음절로 적는다
//!   (bir 비ퟝ; 「빌」 은 bil 로 읽힌다). 외래어 표기법식의 「르」 는 쓰지 않는다. 느리게 부르는 자리에서는
//!   같은 칸 안의 제 블록 ᄛᅠ 로 적는다 (şoför 쇼ᅗᆚᄛᅠ). 받침 h 도 같다: 빠르면 받침 (쌓네), 느리면 낱글자
//!   (싸ㅎ네). 두 꼴을 함께 내고 (`spell`), 음표 길이 (1 박 이하면 빠른 꼴) 로 고르는 일은 화면이 한다.
//! - 모음 앞의 l: 앞 블록에 ㄹ 받침을 넣고, 엔진의 [l] 은 ㄹ 초성 (kraliçe 크랄리체), [ɫ] 은 ㆆ 초성
//!   (yalana 얄ᅙᅡ나). 앞 블록에 받침을 넣을 자리가 없으면 ㄹ 초성 하나 (parla 파ퟝ라, bizimle 비ᅀᅵᆷ레).
//!   l 앞의 받침 p t k 는 ㅡ 를 붙인 제 블록으로 나와 ㄹ 받침을 받는다 (saklan 싸클ᅙᅡᆫ).
//! - ğ: 모음 사이에서 끊어지면 초성 ㆆ (yüreğim ᄋퟃ레ᅙᅵᆷ, bağır 바ᅙᅳퟝ), 부드럽게 이어지면 초성 ㆁ
//!   (büyüğüm ᄇᆛᄋퟃᅌᆛᆷ); 뒤에 모음이 없으면 낱글자 ㆁ (dağ 다ㆁ), e i 뒤에서는 ᅙᅵ 블록 (eğri 에ᅙᅵ리).
//!   이 ㆁ 은 받침이 아니고 [ŋ] 도 아니다.
//! - 받침 y 는 제 블록 이 (haykır 하이크ퟝ, köy 쾨이, böyle ᄇᆚ일레); ş ç c j g k 줄의 ü 뒤 (üy ᆔ), s z 줄의 ö 뒤 (ㅚ: söyle 쐬레) 에서만 모음과 합친다.
//! - 받침 r 뒤에 받침 자음이 또 오면 r 은 ᄛᅳ 블록의 초성이 되고 뒤 자음이 그 받침이 된다 (korktum 코ᄛᅳᆿ툼).
//!   그 밖에 받침 자리가 찬 뒤의 자음은 낱글자, 받침으로 못 적는 자음은 ㅡ 를 붙인 제 블록 (grup 그뤂).
//! - 감탄사 oh 는 오 (엔진은 [oh]).
//! 낱말 사이 이어 적기, 들리는 대로의 모음, 구절 끝 ㆆ 은 적지 않는다 (철자대로, 낱말 단위).

use super::Syllable;

const RIEUL: char = '\u{11af}';
const LIGHT_RIEUL: char = '\u{d7dd}'; // ퟝ
const YESIEUNG_LETTER: char = '\u{3181}'; // 낱글자 ㆁ

/// 초성이 뒤 모음을 어느 줄로 받는가.
#[derive(Clone, Copy, PartialEq)]
enum Row {
    /// 보통 모음
    Plain,
    /// y: ㅑ ㅕ ㅛ ㅠ 줄
    Y,
    /// 구개음 [c ɟ] (k g): 전설모음 ㅔ ㅣ ᆚ ᆛ 는 ㅣ 를 이미 품고 있어 그대로 적고, 후설모음 앞 (â û) 에서만 y 줄
    Palatal,
    /// c ç j (ᄌᆞ ᄎᆞ ᅀᆞ): 낱말 안에서는 주/조 추/초 의 꼴, 곧 ㅜ·ㅗ 를 품은 줄 (ci 쥐, ça 촤)
    W,
    /// ş (ᄉᆞ): 수/소 의 꼴 (şa 솨, şe 쉐). şi 는 ᄉᆛ (s 의 씨 와 갈린다)
    Sh,
}

/// 초성 자모와 그 줄.
fn lead(c: &str) -> (char, Row) {
    match c {
        "b" => ('ᄇ', Row::Plain),
        "p" => ('ᄑ', Row::Plain),
        "t" => ('ᄐ', Row::Plain),
        "d" => ('ᄃ', Row::Plain),
        "k" => ('ᄏ', Row::Plain),
        "c" => ('ᄏ', Row::Palatal),
        "g" => ('ᄀ', Row::Plain),
        "ɟ" => ('ᄀ', Row::Palatal),
        "f" => ('\u{1157}', Row::Plain), // ᅗ
        "v" => ('\u{112b}', Row::Plain), // ᄫ
        "s" => ('ᄊ', Row::Plain),
        "z" => ('\u{1140}', Row::Plain), // ᅀ
        "ʃ" => ('ᄉ', Row::Sh),
        "ʒ" => ('\u{1140}', Row::W),
        "tʃ" => ('ᄎ', Row::W),
        "dʒ" => ('ᄌ', Row::W),
        "h" => ('ᄒ', Row::Plain),
        "m" => ('ᄆ', Row::Plain),
        "n" => ('ᄂ', Row::Plain),
        "ɾ" | "l" | "ɫ" => ('ᄅ', Row::Plain),
        "j" => ('ᄋ', Row::Y),
        _ => ('ᄋ', Row::Plain),
    }
}

/// 중성 자모. `low` 는 받침 m n l r 앞의 e ([ɛ~æ]: ㅐ, y 줄은 ㅒ).
fn vowel(ipa: &str, row: Row, low: bool) -> char {
    let v = ipa.chars().next().unwrap_or('a');
    // 구개음 [ɟ c] (g k) 는 y 줄 (사용자 지정 2026-12-02): ge 계, ke 켸 (받침 m n l r 앞은 걔 컈), gi 기, gü 귀, kü 퀴,
    // gâ 갸. ö 만 ㅚ (gö 괴, kö 쾨); öy 는 합치지 않아 받침 y 가 제 블록 이 로 나온다 (köy 쾨이)
    if matches!(row, Row::Palatal) && v == 'ø' {
        return 'ᅬ';
    }
    // gü 귀, kü 퀴 는 그대로 ㅟ (y 줄의 yü 는 2026-12-05 부터 ퟃ)
    if matches!(row, Row::Palatal) && v == 'y' {
        return 'ᅱ';
    }
    let row = if matches!(row, Row::Palatal) { Row::Y } else { row };
    match row {
        Row::Y => match v {
            'a' => 'ᅣ',
            'e' if low => 'ᅤ',
            'e' => 'ᅨ',
            'i' => 'ᅵ',
            'ɯ' => '\u{119c}', // ᆜ
            'o' => 'ᅭ',
            'u' => 'ᅲ',
            'y' => '\u{d7c3}', // yü ᄋퟃ (ㅣ+ㅠ; 사용자 지정 2026-12-05 밤. 그 전에는 위)
            'ø' => '\u{d7c2}', // yö ᄋퟂ (ㅣ+ㅛ; 사용자 지정 2026-12-05 밤. 그 전에는 낮에 정한 외: 초성 없는 öy 의 외 와 겹쳤다)
            _ => 'ᅣ',
        },
        // ş (사용자 지정 2026-12-02, ü 는 2026-12-05): şa 솨, şe 쉐, şi 쉬, şı ᄉᆜㅜ, şo 쇼, şu 슈, şö 쇠, şü ᄉퟃ; 모음 없는 ş 는 ᄉᆛ.
        // ş 가 품은 ᆛ 에 모음을 더한 꼴: + i = ㅟ, + ı = ᆜㅜ (正音 의 [ʏ] 글자; ㅜ 는 `spell_as` 가 잇는다), + ü = ퟃ
        Row::Sh => match v {
            'a' => 'ᅪ',
            'e' => 'ᅰ',
            'i' => 'ᅱ',
            'ɯ' => '\u{119c}', // ᆜ (+ ㅜ)
            'o' => 'ᅭ',
            'u' => 'ᅲ',
            'ø' => 'ᅬ',
            'y' => '\u{d7c3}', // ퟃ
            _ => 'ᅪ',
        },
        // c ç j: ca 좌, ce 줴, ci 쥐, cı 즈, co 조, cu 주, cö ᄌᆚ, cü ᄌᆛ (ç 의 çı çü 는 `spell_as` 가 따로 정한다)
        Row::W => match v {
            'a' => 'ᅪ',
            'e' => 'ᅰ',
            'i' => 'ᅱ',
            'ɯ' => 'ᅳ',
            'o' => 'ᅩ',
            'u' => 'ᅮ',
            'ø' => '\u{119a}', // ᆚ
            'y' => '\u{119b}', // cü ᄌᆛ
            _ => 'ᅪ',
        },
        _ => match v {
            'a' => 'ᅡ',
            'e' if low => 'ᅢ',
            'e' => 'ᅦ',
            'i' => 'ᅵ',
            'ɯ' => 'ᅳ',
            'o' => 'ᅩ',
            'u' => 'ᅮ',
            'ø' => '\u{119a}', // ᆚ
            'y' => '\u{119b}', // ᆛ
            _ => 'ᅡ',
        },
    }
}

/// 모음 없이 적는 자음의 제 블록 (첫소리 겹자음의 앞 자음, 받침 자리에서 블록으로 나오는 자음).
/// 모음 없이 적는 자음의 블록.
fn bare(c: &str) -> String {
    match c {
        // 모음 없는 ş ç c j: 모두 ᆛ 꼴 (baş 바ᄉᆛ, maç 마ᄎᆛ), EN 창과 같다. 초성 자리 (çay 촤이) 는 글자표대로
        "ʃ" | "tʃ" | "dʒ" | "ʒ" => block(lead(c).0, '\u{119b}', None),
        "j" => "이".to_string(),
        // 모음 없는 s 는 언제나 「스」 (sı 쓰 와 갈린다; 사용자 지정 2026-12-02)
        "s" => "스".to_string(),
        _ => block(lead(c).0, 'ᅳ', None),
    }
}

/// 한 블록: 현대 음절이면 완성형, 아니면 조합용 자모.
fn block(c: char, v: char, j: Option<char>) -> String {
    let (ci, vi) = (c as u32, v as u32);
    let ji = j.map(|x| x as u32);
    if (0x1100..=0x1112).contains(&ci) && (0x1161..=0x1175).contains(&vi) && ji.is_none_or(|x| (0x11a8..=0x11c2).contains(&x)) {
        let t = ji.map_or(0, |x| x - 0x11a7);
        if let Some(s) = char::from_u32(0xac00 + (ci - 0x1100) * 588 + (vi - 0x1161) * 28 + t) {
            return s.to_string();
        }
    }
    let mut s = String::new();
    s.push(c);
    s.push(v);
    if let Some(j) = j {
        s.push(j);
    }
    s
}

/// `s` 의 마지막 블록 밑에 받침을 넣는다. 이미 받침이 있거나 블록이 아니면 false.
fn add_jong(s: &mut String, j: char) -> bool {
    let Some(last) = s.chars().last() else { return false };
    let li = last as u32;
    if (0xac00..=0xd7a3).contains(&li) && (li - 0xac00) % 28 == 0 {
        let ji = j as u32;
        s.pop();
        if (0x11a8..=0x11c2).contains(&ji) {
            s.push(char::from_u32(li + ji - 0x11a7).unwrap_or(last));
        } else {
            // 옛 받침: 조합용 자모로 풀어 적는다
            let (l, v) = ((li - 0xac00) / 588, ((li - 0xac00) % 588) / 28);
            s.push(char::from_u32(0x1100 + l).unwrap_or(last));
            s.push(char::from_u32(0x1161 + v).unwrap_or(last));
            s.push(j);
        }
        return true;
    }
    if (0x1161..=0x11a7).contains(&li) || (0xd7b0..=0xd7c6).contains(&li) {
        s.push(j);
        return true;
    }
    false
}

fn is_l(c: &str) -> bool {
    c == "l" || c == "ɫ"
}

/// 한 낱말의 음절들에 正音 표기를 붙인다. `text` 와 소리는 건드리지 않는다.
/// `Syllable::jeongeum` 은 느리게 부를 때의 꼴 (받침 r 은 제 블록 ᄛᅠ, 받침 h 는 낱글자 ㅎ: 비ᄛᅠ, 싸ㅎ네),
/// `Syllable::jeongeum_quick` 은 빠르게 부를 때의 꼴 (둘 다 받침에 수납: 비ퟝ, 쌓네) 로 두 꼴이 다를 때만 채운다.
/// 어느 쪽을 보일지는 그 음절의 음표 길이를 아는 화면이 고른다.
pub fn spell(word: &mut [Syllable]) {
    let slow = spell_as(word, false);
    let quick = spell_as(word, true);
    for ((s, a), b) in word.iter_mut().zip(slow).zip(quick) {
        s.jeongeum_quick = (a != b).then_some(b);
        s.jeongeum = Some(a);
    }
}

fn spell_as(word: &[Syllable], quick: bool) -> Vec<String> {
    let n = word.len();
    let mut out: Vec<String> = Vec::with_capacity(n);
    // 앞 블록이 받침을 받지 않는 음절 (ㅚ = ö + y)
    let mut sealed: Vec<bool> = Vec::with_capacity(n);
    for k in 0..n {
        let s = &word[k];
        let typed = s.text.to_lowercase();
        let g_first = typed.starts_with('ğ');
        let g_last = !g_first && typed.contains('ğ');
        let mut onset: Vec<&str> = s.onset.iter().map(|o| o.ipa.as_str()).collect();
        if g_first && onset.first() == Some(&"j") {
            onset.remove(0); // 엔진이 전설모음 사이의 ğ 를 [j] 로 낸 것: 글자는 ㆆ
        }
        let mut text = String::new();
        let (last, rest) = match onset.split_last() {
            Some((l, r)) => (Some(*l), r),
            None => (None, &onset[..]),
        };
        for c in rest {
            text.push_str(&bare(c));
        }
        // 초성과 모음
        let (l, row) = match last {
            Some(c) if is_l(c) => {
                // 모음 앞의 l: 앞 블록에 ㄹ 받침. 넣었으면 [ɫ] 은 ㆆ 초성, [l] 은 ㄹ 초성
                let doubled = if !text.is_empty() {
                    add_jong(&mut text, RIEUL)
                } else if sealed.last() == Some(&true) {
                    false
                } else {
                    out.last_mut().is_some_and(|p| add_jong(p, RIEUL))
                };
                if doubled && c == "ɫ" { ('\u{1159}', Row::Plain) } else { ('ᄅ', Row::Plain) }
            }
            Some(c) => lead(c),
            // 모음 사이의 ğ: 부드럽게 이어지면 초성 ㆁ, 끊어지면 초성 ㆆ. 기계의 기준 (2026-12-02, 예시에서 뽑음):
            // 앞뒤 모음이 같거나 둘 다 원순이면 ㆁ (büyüğüm, istediğimi, yoğurt), 아니면 ㆆ (değil, bağır)
            None if g_first => {
                let first = |x: &Syllable| x.nucleus.ipa.chars().next().unwrap_or('a');
                let round = |v: char| matches!(v, 'o' | 'u' | 'ø' | 'y');
                let smooth = k > 0 && {
                    let (a, b) = (first(&word[k - 1]), first(s));
                    a == b || (round(a) && round(b))
                };
                (if smooth { '\u{114c}' } else { '\u{1159}' }, Row::Plain)
            }
            None => ('ᄋ', Row::Plain),
        };
        let sonorant = |c: &str| matches!(c, "m" | "n" | "l" | "ɫ" | "ɾ");
        let low = s.coda.first().is_some_and(|c| sonorant(&c.ipa));
        // ö + 받침 y: 거의 모든 줄에서 합치지 않는다 (böyle ᄇᆚ일레: ö 는 ᆚ, 받침 y 는 제 블록 이, 뒤의 l 은 그 블록에 ㄹ 받침).
        // 아래 꼴은 사용자의 표 (2026-12-02, tur.hwpx 의 고친 판) 그대로다.
        // 합쳐서 ㅚ 한 글자로 적는 것은 s z 줄뿐이다 (söyle 쐬레: y 를 따로 적지 않고, 뒤의 l 도 받침을 겹치지 않는다).
        // ş ç c j g k 줄은 ö 가 이미 ㅚ 라서 (şö 쇠, kö 쾨) 합치지 않고 받침 y 를 제 블록 이 로 적는다 (şöyle 쇠일레, köy 쾨이;
        // 사용자 지정 2026-12-05 밤, 낮의 ퟂ 를 대체). y 줄도 합치지 않는다: yöy 는 낱말이 없어 정하지 않았고 (표에서 빈칸)
        // 일반 규칙대로 yö ᄋퟂ + 이. 터키어 표기에 ㆉ 는 없다. 같은 줄 (ş ç c j g k) 의 üy 는 한 글자 ᆔ 로 합친다
        // 같은 줄 (ş ç c j g k) 의 üy 도 한 글자 ᆔ 로 합친다 (사용자 지정 2026-12-05)
        let hush = matches!(row, Row::Sh | Row::W);
        let first = s.nucleus.ipa.chars().next();
        let y_coda = s.coda.first().is_some_and(|c| c.ipa == "j");
        // 합치는 줄은 s z 뿐: 사용자가 고쳐 준 목록 (2026-12-06) b d f h l m n p r t v · 초성 없음 에 들지 않은 두 줄.
        // 그 전날 밤의 목록에는 v 대신 s 가 있어 c8692c6 이 söyle 를 ᄊᆚ일레 로 냈다: 그것을 되돌린다
        let oy = first == Some('ø') && y_coda && matches!(last, Some("s" | "z"));
        let uy = first == Some('y') && y_coda && (hush || matches!(row, Row::Palatal));
        // ç c j 의 o u 는 ş 와 같이 ㅛ ㅠ (쵸 츄, 죠 쥬, ᅀᅭ ᅀᅲ): j 가 z (ᅀᅩ ᅀᅮ) 와 갈린다
        let j = matches!(row, Row::W);
        let v = if uy {
            '\u{1194}' // ᆔ (ㅠ+ㅣ)
        } else if oy {
            'ᅬ'
        } else if j && first == Some('o') {
            'ᅭ'
        } else if j && first == Some('u') {
            'ᅲ'
        } else if hush && first == Some('ɯ') {
            '\u{119c}' // ᆜ, 아래에 ㅜ 를 잇는다: 正音 의 [ʏ] 글자 (şı ᄉᆜㅜ, çı ᄎᆜㅜ, cı ᄌᆜㅜ, jı ᅀᆜㅜ)
        } else if hush && first == Some('ø') {
            'ᅬ' // şö 쇠, çö 최, cö 죄, jö ᅀᅬ
        } else if hush && first == Some('y') {
            '\u{d7c3}' // şü ᄉퟃ, çü ᄎퟃ, cü ᄌퟃ, jü ᅀퟃ (ㅣ+ㅠ)
        } else {
            vowel(&s.nucleus.ipa, row, low)
        };
        text.push_str(&block(l, v, None));
        if hush && first == Some('ɯ') {
            text.push('ᅮ'); // ᆜ 아래의 ㅜ
        }
        // 받침
        let next_l = word.get(k + 1).is_some_and(|x| x.onset.len() == 1 && is_l(&x.onset[0].ipa));
        let m = s.coda.len();
        let jongable = |c: &str| matches!(c, "m" | "n" | "l" | "ɫ" | "p" | "t" | "k" | "c");
        // r + 받침 자음 (korktum 코ᄛᅳᆿ툼): r 은 ᄛᅳ 블록의 초성, 뒤 자음이 그 받침
        let r_block = m >= 2 && s.coda[0].ipa == "ɾ" && jongable(&s.coda[1].ipa);
        if r_block {
            text.push_str("\u{111b}\u{1173}");
        }
        for (i, c) in s.coda.iter().enumerate() {
            let c = c.ipa.as_str();
            if (r_block || oy || uy) && i == 0 {
                continue;
            }
            let final_one = i + 1 == m;
            let open = i == 0 || (r_block && i == 1);
            let jong = match c {
                "ɾ" => Some(LIGHT_RIEUL),
                "m" => Some('ᆷ'),
                "n" => Some('ᆫ'),
                "l" | "ɫ" => Some(RIEUL),
                "p" => Some('ᇁ'),
                "t" => Some('ᇀ'),
                "k" | "c" => Some('ᆿ'),
                _ => None,
            };
            let stop = matches!(c, "p" | "t" | "k" | "c");
            if stop && final_one && next_l {
                text.push_str(&bare(c)); // saklan 싸클ᅙᅡᆫ: ㄹ 받침을 받을 블록
                continue;
            }
            // 느린 꼴: 음절의 하나뿐인 받침 r 은 받침이 아니라 같은 칸 안의 제 블록 ᄛᅠ (şoför 쇼ᅗᆚᄛᅠ)
            if c == "ɾ" && m == 1 && !quick {
                text.push_str("\u{111b}\u{1160}");
                continue;
            }
            if let Some(j) = jong {
                if open && add_jong(&mut text, j) {
                    continue;
                }
                // 받침 자리가 찼다: 낱글자로
                text.push_str(match c {
                    "ɾ" => "\u{111b}\u{1160}", // ᄛᅠ
                    "m" => "ㅁ",
                    "n" => "ㄴ",
                    "l" | "ɫ" => "ㄹ",
                    "p" => "ㅍ",
                    "t" => "ㅌ",
                    _ => "ㅋ",
                });
                continue;
            }
            match c {
                // 받침 h: 빠른 꼴은 받침 ㅎ (쌓네), 느린 꼴은 낱글자 ㅎ (싸ㅎ네)
                "h" if quick && m == 1 && add_jong(&mut text, 'ᇂ') => {}
                "h" => text.push('ㅎ'),
                "f" => text.push('\u{3184}'), // ㆄ
                "v" => text.push('\u{3178}'), // ㅸ
                // 낱말 끝의 z 는 낱글자 ㅿ (kız 크ㅿ: kızı 크ᅀᅳ 와 갈린다), 자음 앞의 z 는 ᅀᅳ (özlem ᄋᆚᅀᅳᆯ램). 사용자 지정 2026-12-02
                "z" if final_one && k + 1 == n => text.push('\u{317f}'),
                _ => text.push_str(&bare(c)),
            }
        }
        if g_last {
            // 뒤에 모음이 없는 ğ: e i 뒤에서는 짧게 끊기는 [j] 라 ᅙᅵ 블록 (eğri 에ᅙᅵ리), 그 밖에는 낱글자 ㆁ (dağ 다ㆁ)
            if matches!(s.nucleus.ipa.chars().next(), Some('e' | 'i')) {
                text.push_str("\u{1159}\u{1175}");
            } else {
                text.push(YESIEUNG_LETTER);
            }
        }
        if n == 1 && typed == "oh" {
            text = "오".to_string();
        }
        sealed.push((oy || uy) && m == 1);
        out.push(text);
    }
    out
}
