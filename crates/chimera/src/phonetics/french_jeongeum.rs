//! 프랑스어 正音 표기 (fork): 프랑스어 처리기 (french.rs) 가 낸 소리를 정간보의 正音 글자로 적는다.
//! 화면은 북쪽 조각 (⊙) 이 켜졌을 때 이 표기를 보이고, 꺼져 있으면 적은 철자를 보인다. 소리는 바꾸지 않는다.
//!
//! 근거: 사용자의 프랑스어 正音 표기 (프로젝트 파일 french.hwpx, 2026-12-12): 글자표와 샹송 네 곡의 표기.
//! 그 글의 결론대로 사전 기호와 1:1 로 맞추지 않고 실제 소리의 갈래로 적는다. 표기가 곡마다 흔들리는 곳은
//! 한 가지로 정했다 (아래 "정한 것").
//!
//! 모음: a ɑ ㅏ · e ㅔ (é) · ɛ ㅐ (è) · i ㅣ · o ㅗ · ɔ ᆟ · u ㅜ · y ᆛ · ø ᆚ · œ ᆈ (ㆉ) ·
//!   schwa ㅢ (ɵ→ø̞), ᅟᆜ (ɨ→ɵ).
//!   비모음은 받침 ㆁ: an en ᅟힺᇰ · in ain un ᅟᅡᇰ · on ᅟᅩᇰ (파리에서 un 은 in 과 같은 소리).
//! 자음: p t k ㅃ ㄸ ㄲ (숨 없는 소리) · b d g ㅂ ㄷ ㄱ · f ㆄ · v ㅸ · s ㅆ · z ㅿ · m ㅁ · n ㄴ · l ㄹ.
//!   ch [ʃ] ᄉᆞ · j [ʒ] ᅀᆞ · gn [ɲ] ㄴㆆ: 이 셋은 y계 중성으로 (샤 ᅀᅣ 냐, chemin 싀마ᇰ, je ᅀᅴ).
//! r [ʁ]: ㅎ-ㄹ. 낱말 안에서 모음 뒤면 앞 음절 받침 ㅎ + 초성 ㄹ (paris 빻리), 자음 뒤면 그 자음의 ㅡ 블록에
//!   받침 ㅎ (prie 픟리), 낱말 첫머리는 ㅎ + 초성 ㄹ (rien ㅎ리야ᇰ), 받침은 ㅎㄹ 겹받침 ᇶ (sur ᄉᆛᇶ).
//! l: 낱말 안 모음 사이에서는 앞 음절 받침 ㄹ + 초성 ㄹ (Hélène 엘렌), 자음 뒤면 그 자음의 ㅡ 블록에 받침 ㄹ
//!   (plus 쁠ᄅᆛ).
//! 반모음: 자음 + [j] 는 그 자음의 ㅣ 블록 + y계 (bien 비야ᇰ, premier ㅍ희미예), 자음 + [w] 는 그 자음의
//!   ㅡ 블록 + w계 (moi 므와, fois ㆄ와), [ɥi] 는 ㆌ (suis ᄉᆔ, nuit ᄂᆔ). 모음 뒤 [j] (-eil -ail -euil) 는 ᄋᆜ 블록 (soleil ᄊᆟᆯ래ᄋᆜ).
//! 받침이 될 글자가 없거나 받침이 둘째인 자음은 ㅡ 블록으로 (rose 로ᅀᅳ). 낱말 끝 -re 는 ㄹㅎ (autre 오틀흐; 2026-12-25).
//!
//! 정한 것 (곡마다 흔들리던 곳): 모음 앞 p t k 는 ㅃ ㄸ ㄲ, 자음 앞은 ㅍ ㅌ ㅋ (빠, 프). 모음 앞 s 는 ㅆ.
//! é ㅔ 와 è ㅐ 는 가른다. ɔ 는 ᆟ (ㅓ 로 적은 곳도 있으나 하나로). 모음으로 시작하는 음절은 ㅇ.
//! 낱말 끝 유성 자음 뒤에 [으] 를 붙여 읽는 것 (femme ᅗᅡᆷ므) 은 적지 않았다: 소리에 없는 음절이라서다.

use super::{Segment, Syllable};

const SCHWA: &str = "ɵø\u{31e}";

/// 음절 머리 자음의 초성 글자. `tense`: 모음 바로 앞의 p t k (ㅃ ㄸ ㄲ).
fn lead(k: &str, tense: bool) -> char {
    match k {
        "p" if tense => 'ᄈ',
        "t" if tense => 'ᄄ',
        "k" if tense => 'ᄁ',
        "p" => 'ᄑ',
        "t" => 'ᄐ',
        "k" => 'ᄏ',
        "b" => 'ᄇ',
        "d" => 'ᄃ',
        "g" => 'ᄀ',
        "f" => 'ᅗ',
        "v" => 'ᄫ',
        "s" if tense => 'ᄊ',
        "s" | "ʃ" => 'ᄉ',
        "z" | "ʒ" => 'ᅀ',
        "m" => 'ᄆ',
        "n" | "ɲ" => 'ᄂ',
        "l" | "ʁ" => 'ᄅ',
        "tʃ" => 'ᄎ',
        "dʒ" => 'ᄌ',
        _ => 'ᄋ',
    }
}

/// 모음 없이 선 자음의 블록 (자음 무리의 앞 자음, 둘째 받침).
fn alone(k: &str) -> String {
    match k {
        "f" => "ㆄ".into(),
        "v" => "ㅸ".into(),
        "ʁ" => "흐".into(),
        "ʃ" => "쉬".into(),
        "ʒ" => "ᅀᅴ".into(),
        // 홀로 선 gn [ɲ] 은 nu [ny] (ᄂᆛ) 와 다른 중성으로 (cogne ᄁᆟᄂퟃ, connu ᄁᆟᄂᆛ; 사용자 지정 2026-12-25)
        "ɲ" => "ᄂퟃ".into(),
        "j" => "이".into(),
        "w" => "우".into(),
        "ɥ" => "위".into(),
        "tʃ" => "치".into(),
        "dʒ" => "지".into(),
        "ŋ" => "응".into(),
        _ => format!("{}ᅳ", lead(k, false)),
    }
}

/// 받침 글자. 받침으로 적지 않는 자음은 None (ㅡ 블록으로).
fn tail(k: &str) -> Option<char> {
    Some(match k {
        "m" => 'ᆷ',
        "n" => 'ᆫ',
        "l" => 'ᆯ',
        "ʁ" => 'ᇶ',
        "k" => 'ᆿ',
        "t" => 'ᇀ',
        "p" => 'ᇁ',
        "b" => 'ᆸ',
        "d" => 'ᆮ',
        "g" => 'ᆨ',
        "s" => 'ᆺ',
        "f" => 'ᇴ',
        "v" => 'ᇦ',
        "j" => 'ᇙ',
        "ŋ" => 'ᆼ',
        _ => return None,
    })
}

/// 핵 모음의 중성 글자와 비모음 여부.
fn vowel(n: &Segment) -> (char, bool) {
    let nasal = n.nasalized == Some(true);
    let v = match n.ipa.as_str() {
        "iᶠ" => 'ᅵ',
        "eᶠ" => 'ᅦ',
        "ɛᶠ" => 'ᅢ',
        "aᶠ" => 'ᅡ',
        "ɔᶠ" => 'ᆟ',
        "oᶠ" => 'ᅩ',
        "uᶠ" => 'ᅮ',
        "yᶠ" => 'ᆛ',
        "øᶠ" => 'ᆚ',
        "œᶠ" => 'ᆈ',
        "ɒᶠ" => 'ힺ',
        "ɛᶠⁿ" => 'ᅡ',
        "ɔᶠⁿ" => 'ᅩ',
        "œᶠⁿ" => 'ᆟ',
        SCHWA => 'ᅴ',
        "ɨɵ" => 'ᆜ',
        _ => 'ᅳ',
    };
    (v, nasal)
}

/// ch j gn 와 반모음 [j] 뒤의 y계 중성.
fn with_j(v: char) -> char {
    match v {
        'ᅡ' => 'ᅣ',
        'ᅦ' => 'ᅨ',
        'ᅢ' => 'ᅤ',
        'ᆟ' | 'ᅩ' => 'ᅭ',
        'ᅮ' => 'ᅲ',
        'ᆚ' => 'ퟂ',
        'ힺ' => 'ᅧ',
        other => other,
    }
}

/// 반모음 [w] 뒤의 w계 중성. w계가 없는 모음은 None (우 블록을 따로 둔다).
fn with_w(v: char) -> Option<char> {
    Some(match v {
        'ᅡ' => 'ᅪ',
        'ᅦ' => 'ᅰ',
        'ᅢ' => 'ᅫ',
        'ᅵ' => 'ᅱ',
        'ힺ' | 'ᆟ' => 'ᅯ',
        _ => return None,
    })
}

/// 초성 + 중성 (+ 받침) 한 블록. 현대 한글 자모만이면 완성형으로 묶는다.
fn block(l: char, v: char, t: Option<char>) -> String {
    let modern_l = ('\u{1100}'..='\u{1112}').contains(&l);
    let modern_v = ('\u{1161}'..='\u{1175}').contains(&v);
    let modern_t = t.is_none_or(|t| ('\u{11A8}'..='\u{11C2}').contains(&t));
    if modern_l && modern_v && modern_t {
        let base = 0xAC00 + (l as u32 - 0x1100) * 588 + (v as u32 - 0x1161) * 28 + t.map_or(0, |t| t as u32 - 0x11A7);
        if let Some(c) = char::from_u32(base) {
            return c.to_string();
        }
    }
    let mut s = String::new();
    s.push(l);
    s.push(v);
    if let Some(t) = t {
        s.push(t);
    }
    s
}

/// 블록 끝에 받침 하나를 더한다 (완성형이면 풀어서). 받침이 이미 있거나 블록이 아니면 None.
fn add_tail(text: &str, t: char) -> Option<String> {
    let mut cs: Vec<char> = text.chars().collect();
    let last = *cs.last()?;
    let u = last as u32;
    if (0xAC00..=0xD7A3).contains(&u) {
        if (u - 0xAC00) % 28 != 0 {
            return None;
        }
        let i = u - 0xAC00;
        let (l, v) = (char::from_u32(0x1100 + i / 588)?, char::from_u32(0x1161 + (i % 588) / 28)?);
        cs.pop();
        return Some(cs.into_iter().collect::<String>() + &block(l, v, Some(t)));
    }
    if ('\u{1161}'..='\u{11A7}').contains(&last) || ('\u{D7B0}'..='\u{D7C6}').contains(&last) {
        cs.push(t);
        return Some(cs.into_iter().collect());
    }
    None
}

/// 이 음절의 머리가 앞 음절에 줄 받침: 낱말 안에서 머리 자음이 r 이나 l 하나뿐이면 ㅎ, ㄹ.
fn gives_tail(s: &Syllable) -> Option<char> {
    let ons: Vec<&str> = s.onset.iter().map(|x| x.ipa.as_str()).filter(|k| !matches!(*k, "j" | "w" | "ɥ")).collect();
    match ons[..] {
        ["ʁ"] => Some('ᇂ'),
        ["l"] => Some('ᆯ'),
        _ => None,
    }
}

/// 음절 하나의 正音. `extra`: 뒤 음절이 준 받침 (이 음절에 받침이 없을 때만 붙는다), `took`: 이 음절의
/// 머리 r·l 이 앞 음절의 받침으로 이미 적혔다. `before_consonant`: 같은 낱말의 뒤 음절이 자음으로 시작한다.
/// `first`·`last`: 낱말의 첫·끝 음절.
fn syllable(s: &Syllable, extra: Option<char>, took: bool, before_consonant: bool, ill: bool, first: bool, last: bool, squeeze: bool) -> String {
    let mut out = String::new();
    let mut ons: Vec<&str> = s.onset.iter().map(|x| x.ipa.as_str()).collect();
    let glide = ons.last().copied().filter(|k| matches!(*k, "j" | "w" | "ɥ"));
    if glide.is_some() {
        ons.pop();
    }
    let head = ons.pop();
    let palatal = palatal(s);
    // 자음 뒤의 r (IPA 의 자음 무리로 판정). 사용자 지정 2026-12-22 저녁 (20:35, 21:31; 그날 아침·오전의 규칙과 french.rs 의
    // 옛 규칙보다 이것이 먼저다: 「과거 일부 파편적인 규칙설정이 있었다면 지금 규정을 우선」):
    // - 낱말 첫머리의 무성 폐쇄음 p t k 뒤 (철자 pr- tr- cr-): 앞 자음 블록의 받침 ㅎ + 초성 ㅎ (prix 픟히, premier 픟희, trou 틓후).
    //   낱말 첫머리 fr 도 같다 (fruit ᅗᅳᇂᄒᆔ, frère ᅗᅳᇂ해ᇶ). 다만 fr + 비모음은 울림이 강해 초성 ㄹ (France ᅗᅳᇂᄅힺᇰ스)
    // - 낱말 안 (écrire 에킇리ᇶ, autres 오틓릐) 과 유성 자음 뒤 (gratuit 긓라, voudrais 듷래): 받침 ㅎ + 초성 ㄹ
    // - spr- str- scr-: s 뒤의 무리는 첫머리로 보지 않는다, 정키와 같이 ㄹ (stress 스틓랫; 사용자 지정 2026-12-25)
    // - 낱말 안의 p t k + r + [ɥi]: 앞 자음은 받침 ㄹ, r 은 초성 ㅎ (construire 꼬ᇰ스틀ᄒᆔᇶ; 낱말 끝 -tre 의 틀흐 와 이어지는 꼴,
    //   사용자 지정 2026-12-25). 첫머리는 틓ᄒᆔ 그대로 (truite 틓ᄒᆔᇀ)
    // - r + [wa]: p t k 뒤는 받침 없이 ㆅ [x] + w계 한 블록 (croissant 크ᅘᅪᄊힺᇰ, trois 트ᅘᅪ: ᄒ+ㅡ결합 w계 블록은 조합이 안
    //   되어 ㆅ 으로 적는다), f 뒤는 받침 ㅎ + 초성 ㅎ + w계 (froid ᅗᅳᇂ화), 유성 자음 뒤는 받침 ㅎ + ㅇ + w계 (droit 듷와).
    //   반모음이 모음과 한 블록이 될 때만이다
    let cluster_r = head == Some("ʁ") && !ons.is_empty();
    let after_stop = cluster_r && ons.last().is_some_and(|k| matches!(*k, "p" | "t" | "k"));
    let after_f = cluster_r && ons.last() == Some(&"f");
    let (v, nasal) = vowel(&s.nucleus);
    let w_block = cluster_r && glide == Some("w") && with_w(v).is_some();
    let x_block = w_block && after_stop;
    let rieul_hieut = !first && after_stop && glide == Some("ɥ") && v == 'ᅵ';
    let hieut_r = if w_block { after_f } else { rieul_hieut || first && ons.len() == 1 && (after_stop || after_f && !nasal) };
    let lead = |k: &str, tense: bool| if hieut_r && k == "ʁ" { 'ᄒ' } else { lead(k, tense) };
    // 자음 무리의 앞 자음들: ㅡ 블록. 바로 뒤가 r 이면 받침 ㅎ, l 이면 받침 ㄹ
    for (i, k) in ons.iter().enumerate() {
        let next = ons.get(i + 1).copied().or(head);
        let mark = match next {
            Some("ʁ") if x_block && i + 1 == ons.len() => None,
            Some("ʁ") if rieul_hieut && i + 1 == ons.len() => Some('ᆯ'),
            Some("ʁ") => Some('ᇂ'),
            Some("l") => Some('ᆯ'),
            _ => None,
        };
        let b = match (*k, mark) {
            ("f", Some(_)) => "ᅗᅳ".to_string(),
            ("v", Some(_)) => "ᄫᅳ".to_string(),
            _ => alone(k),
        };
        out.push_str(&mark.and_then(|m| add_tail(&b, m)).unwrap_or(b));
    }
    let after_consonant = !ons.is_empty();
    // 낱말 첫머리, 또는 받침 뒤의 r: ㅎ + 초성 ㄹ (모음 뒤의 r 은 앞 음절이 받침 ㅎ 으로 가져갔다)
    if head == Some("ʁ") && !after_consonant && !took {
        out.push('ㅎ');
    }
    let tense = glide.is_none();
    let mut l = head.map_or('ᄋ', |k| lead(k, tense));
    let mut v2 = v;
    match (head, glide) {
        (Some(k @ ("ʃ" | "ʒ" | "ɲ")), None) => {
            l = lead(k, false);
            // ch j + [i] 는 ᆜ: s z + [i] 와 갈린다 (agile 아ᅀᆜᆯ, asile 아ᅀᅵᆯ, bougie 부ᅀᆜ; 사용자 지정 2026-12-25)
            v2 = if v == 'ᅵ' && k != "ɲ" { 'ᆜ' } else { with_j(v) };
        }
        (None, Some("j")) | (Some("ʃ" | "ʒ" | "ɲ"), Some("j")) => v2 = with_j(v),
        // 정음키의 IPA 자음표에서 [c] = 끼, [ɟ] = 기 이므로 끼 기 + 모음 한 블록: quel qu'elle [cɛl] 꺨, raquette ㅎ라꺹, guerre [ɟɛʁ] 걔ᇶ
        // (사용자 지정 2026-12-25 09:53·09:58. 2026-12-13 의 qu + [ɛ] = 퀘 를 대신한다). 적는 법만이고 소리는 k g 그대로
        (Some("k" | "g"), None) if palatal => v2 = with_j(v),
        // t + j 는 ㅊ 한 글자 + y계 중성 (question 꺠스춍, tiens 챠ᇰ; 사용자 지정 2026-12-13)
        (Some("t"), Some("j")) => {
            l = 'ᄎ';
            v2 = with_j(v);
        }
        // z + j 는 ㅿ + y계 중성 한 블록 (les yeux 레ᅀퟂ; 사용자 지정 2026-12-13)
        (Some("z"), Some("j")) => {
            l = lead("z", false);
            v2 = with_j(v);
        }
        // 리에종으로 뒤 낱말과 이어진 낱말은 자음 + y계 한 블록으로 줄인다 (premier amour 먜; 사용자 지정 2026-12-22).
        // 홀로 선 낱말은 자음 ㅣ 블록 + y계 (premier 미예, bien 비야ᇰ)
        (Some(k), Some("j")) if squeeze => {
            l = lead(k, true);
            v2 = with_j(v);
        }
        (Some(k), Some("j")) => {
            out.push_str(&block(lead(k, true), 'ᅵ', None));
            l = 'ᄋ';
            v2 = with_j(v);
        }
        (h, Some("w")) => match with_w(v) {
            Some(w) => {
                // r + w: 자음 뒤는 위의 세 갈래 (크ᅘᅪ, ᅗᅳᇂ화, 듷와). 모음 뒤·첫머리는 r 이 이미 받침 ㅎ 이나 첫머리 ㅎ 으로 적혔으니
                // 초성 ㄹ + w계 (roi ㅎ롸, terroir 땧롸ᇶ). 전에는 흐 블록이 더 붙어 r 이 두 번 적혔다 (킇흐와; 2026-12-22)
                if h == Some("ʁ") {
                    l = if x_block {
                        'ᅘ'
                    } else if hieut_r {
                        'ᄒ'
                    } else if cluster_r {
                        'ᄋ'
                    } else {
                        'ᄅ'
                    };
                } else if let Some(k) = h {
                    out.push_str(&alone(k));
                    l = 'ᄋ';
                }
                v2 = w;
            }
            None => {
                out.push_str(&h.map_or("우".to_string(), |k| block(lead(k, false), 'ᅮ', None)));
                l = 'ᄋ';
            }
        },
        (h, Some("ɥ")) => {
            if v == 'ᅵ' {
                v2 = 'ᆔ';
            } else {
                out.push_str(&block(h.map_or('ᄋ', |k| lead(k, false)), 'ᆛ', None));
                l = 'ᄋ';
            }
        }
        _ => {}
    }
    // 받침
    let mut rest: Vec<&str> = s.coda.iter().map(|x| x.ipa.as_str()).collect();
    // 자음 앞의 s 는 받침이 아니라 스 블록: 뒤 음절의 자음 앞 (question 꺠스춍) 이든 같은 음절의 받침 자음 앞
    // (reste ㅎ래스트) 이든 (사용자 지정 2026-12-13)
    let s_block = rest.first() == Some(&"s") && (before_consonant || rest.len() > 1);
    // 철자 -il -ill 의 [ij] 는 중성 ᆜ 하나 (fille ᅗᆜ, famille ᅗᅡ믜; 사용자 지정 2026-12-13). 받침 [j] 는 적지 않는다.
    if ill && v == 'ᅵ' && matches!(v2, 'ᅵ' | 'ᆜ') && rest.first() == Some(&"j") {
        v2 = 'ᆜ';
        rest.remove(0);
    }
    // 다른 모음 뒤의 [j] (-eil -ail -euil: [ɛj] [aj] [œj]) 는 받침 ㅭ 대신 뒤에 ᄋᆜ 블록 (soleil ᄊᆟᆯ래ᄋᆜ,
    // bataille 바따ᄋᆜ, feuille ᅗᆈᄋᆜ; 사용자 지정 2026-12-14). 적는 법만이고 소리는 [j] 그대로.
    let yod = rest.first() == Some(&"j");
    if yod {
        rest.remove(0);
    }
    // 낱말 끝의 v 는 받침 ᇦ 이 아니라 낱자 ㅸ (rêve ㅎ래ㅸ, arrive 앟리ㅸ; 사용자 지정 2026-12-22: 「래ᇦ 보다는 '래ㅸ'가 나을꺼
    // 같아」). 낱말 끝 z 의 작은 스처럼 낱말의 마지막 소리일 때만: 낱말 안 (souvenir 쑤ᇦ니ᇶ) 은 그대로 받침
    let v_letter = last && rest.len() == 1 && rest[0] == "v";
    let t = if nasal {
        Some('ᇰ')
    } else if s_block || v_letter {
        None
    } else if let Some(t) = rest.first().and_then(|k| tail(k)) {
        rest.remove(0);
        Some(t)
    } else if rest.is_empty() {
        extra
    } else {
        None
    };
    out.push_str(&block(l, v2, t));
    if yod {
        out.push_str("\u{110B}\u{119C}");
    }
    let n = rest.len();
    for (i, k) in rest.into_iter().enumerate() {
        // 낱말 끝의 z 는 z 낱글자 ᅀ + 중성 채움 (rose ㅎ로ᅀᅠ): 끝 z 가 무성화되는 경향을 터키어 (kız 크ᅀᅠ) 와 같은
        // 꼴로 적는다. 자음 앞이나 낱말 안은 ᅀᅳ 그대로 (사용자 지정 2026-12-22)
        if last && i + 1 == n && k == "z" {
            out.push_str("\u{1140}\u{1160}");
        } else {
            out.push_str(&alone(k));
        }
    }
    out
}

/// 귀로 들은 대로 적는 낱말: 사용자가 실제 노래를 듣고 적은 표기 (french.hwpx). 음절 수가 맞을 때만 쓴다.
/// Hélène 은 [e] 가 아니라 [i] 로 들리고 첫 음절에 강세가 있어 ㆆ 을 넣는다 (사용자 지정 2026-12-12).
const HEARD: &[(&str, &[&str])] = &[("hélène", &["ᅙᅵᆯ", "렌"])];

/// 들어 보고 한 자리만 다르게 정한 낱말 (사용자 지정 2026-12-25 10:24): dominicain dominicaine (복수도) 의 ni 는 ᄂᆜ (ᄃᆟ미ᄂᆜ꺄ᇰ,
/// ᄃᆟ미ᄂᆜ꺤), quinze 의 끝 z 는 작은 스가 아니라 ᅀᅳ (꺄ᇰᅀᅳ). 나머지 글자는 규칙이 적는다.
fn by_word(lower: &str, texts: &mut [String]) {
    if lower.starts_with("dominicain")
        && let Some(ni) = texts.get_mut(2)
        && ni == "니"
    {
        *ni = "\u{1102}\u{119C}".into();
    }
    if lower == "quinze"
        && let Some(z) = texts.last_mut()
        && let Some(head) = z.strip_suffix("\u{1140}\u{1160}")
    {
        *z = format!("{head}\u{1140}\u{1173}");
    }
}

/// 끼 기 로 적는 k g 인가: 사전이 [c] [ɟ] 로 적었거나 (kiosque [cɔsk]), [i] [e] [ɛ] [ɛ̃] 앞이다. 사전은 앞모음 앞을 거의 [c] [ɟ] 로
/// 적고 드물게 [k] [ɡ] 로 남기는데 (dominicain [kɛ̃]), 앞 낱말의 k 가 넘어온 avec elle [avɛk ɛl] 까지 모두 끼 로 정했다
/// (사용자 지정 2026-12-25 10:24: dominicain ~꺄ᇰ, dominicaine ~꺤, avec elle 아ᄫᅢ꺨).
fn palatal(s: &Syllable) -> bool {
    let front = matches!(s.nucleus.ipa.as_str(), "iᶠ" | "eᶠ" | "ɛᶠ" | "ɛᶠⁿ");
    s.onset.last().is_some_and(|x| matches!(x.ipa.as_str(), "k" | "g") && (front || x.written_palatal))
}

/// 모음 글자 (또는 h) 로 시작하는 낱말인가: 그 첫소리의 자음은 앞 낱말에서 넘어온 것이다.
fn starts_with_vowel_letter(first: &Syllable) -> bool {
    let mut letters = first.text.chars().flat_map(char::to_lowercase);
    let c = match letters.next() {
        Some('h') => letters.next(),
        c => c,
    };
    c.is_some_and(|c| "aàâäeéèêëiîïoôöuùûüyœæ".contains(c))
}

/// 앞 낱말의 k g 를 받아 끼 기 로 적힌 첫 음절인가 (avec elle 아ᄫᅢ꺨).
pub fn took_palatal(first: &Syllable) -> bool {
    starts_with_vowel_letter(first) && palatal(first)
}

/// 낱말의 끝에 대해 소리만으로는 모르는 것.
#[derive(Clone, Copy, Default)]
pub struct End {
    /// 리에종으로 뒤 낱말과 이어졌다 (premier amour)
    pub linked: bool,
    /// 끝의 자음 + r 이 모음으로 시작하는 뒤 낱말에 넘어갔다: 그 자음 (quatre amis 의 "t")
    pub gave_r: Option<&'static str>,
    /// 끝 schwa 를 음표로 부른다 (e muet): -re 를 ㄹ흐 로 줄이지 않는다
    pub sung_e: bool,
}

/// 자음 + r 의 그 자음: 낱말 끝 -re 에서 ㄹ흐 로 적는 무리 (tr dr pr br cr gr fr vr).
fn before_r(cluster: &[Segment]) -> Option<&'static str> {
    let [.., k, r] = cluster else { return None };
    if r.ipa != "ʁ" {
        return None;
    }
    ["p", "t", "k", "b", "d", "g", "f", "v"].into_iter().find(|x| *x == k.ipa)
}

/// 낱말 끝 -re 앞 자음의 블록: 받침 ㄹ (틀 들 플 블 클 글 ᅗᅳᆯ ᄫᅳᆯ).
fn rieul_block(k: &str) -> String {
    block(lead(k, false), 'ᅳ', Some('ᆯ'))
}

/// 모음으로 시작하는 낱말의 첫 음절이 앞 낱말 끝의 자음 + r 을 받았으면 그 자음 (quatre amis 의 amis: "t"). 낱말의 첫 글자로
/// 판정한다: 모음 글자 (또는 h) 로 시작하는 낱말의 첫소리가 자음 + r 인 것은 앞 낱말에서 넘어왔을 때뿐이다.
pub fn took_r(first: &Syllable) -> Option<&'static str> {
    if !starts_with_vowel_letter(first) {
        return None;
    }
    let n = first.onset.iter().rposition(|x| !matches!(x.ipa.as_str(), "j" | "w" | "ɥ"))?;
    before_r(&first.onset[..=n])
}

/// 끝이 -re -res -rent 인 낱말 (철자).
fn ends_in_re(lower: &str) -> bool {
    ["re", "res", "rent"].iter().any(|e| lower.ends_with(e))
}

/// 한 낱말 (`word`, 적은 그대로) 의 음절들에 正音을 적는다 (`Syllable::jeongeum`).
pub fn spell_word(word: &str, syls: &mut [Syllable]) {
    spell_word_end(word, syls, End::default());
}

/// `spell_word`, 낱말의 끝 (`End`) 을 알 때. 낱말 끝의 -re (사용자 지정 2026-12-25): 앞 자음 블록에 받침 ㄹ + 흐 (livre 리ᄫᅳᆯ흐,
/// mètre 매틀흐, prendre 픟ᄒힺᇰ들흐, notre ᄂᆟ틀흐). r 이 [ʀ] [ʁ] [χ] 가운데 무엇이든 뜻을 가르지 않으므로 [ʀ] 의 표기 ㄹㅎ 을 쓴다.
/// - 철자가 -re 로 끝나면 사전에 끝 schwa 가 있든 없든 (사전은 mètre 에는 적고 mètres 에는 안 적는다)
/// - -res -rent 는 사전에 schwa 가 없을 때만. 있으면 받침 ㅎ + 릐 (livres 리ᄫᅳᇂ릐)
/// - 모음으로 시작하는 뒤 낱말이 오면 흐 의 ㅎ 이 그 모음의 초성이 된다 (quatre amis 까틀하미, livre ouvert 리ᄫᅳᆯ후ᄫᅢᇶ)
pub fn spell_word_end(word: &str, syls: &mut [Syllable], end: End) {
    let lower = word.to_lowercase();
    // 앞 낱말의 자음 + r 을 받은 첫 음절: 자음은 앞 낱말에 틀 로 적혔으니 모음만 적고 초성 ㅇ 을 ㅎ 으로
    if let Some(k) = syls.first().and_then(took_r) {
        let mut bare = syls.to_vec();
        if let Some(i) = bare[0].onset.iter().rposition(|x| x.ipa == "ʁ")
            && i > 0
            && bare[0].onset[i - 1].ipa == k
        {
            bare[0].onset.drain(..=i);
        }
        spell_word_end(word, &mut bare, end);
        for (s, b) in syls.iter_mut().zip(bare) {
            s.jeongeum = b.jeongeum;
        }
        if let Some(j) = &mut syls[0].jeongeum {
            *j = hieut_head(j);
        }
        return;
    }
    let Some(last) = syls.last() else { return };
    // 이 음절까지만 앞의 규칙대로 적고 뒤에 `tail` 을 잇는다: (남기는 받침 수, 덧붙일 글자)
    let coda = last.coda.len();
    let cluster = before_r(&last.coda).filter(|_| ends_in_re(&lower));
    let schwa = last.nucleus.ipa == SCHWA && last.coda.is_empty() && lower.ends_with("re") && syls.len() > 1 && !end.sung_e;
    if schwa && let Some(k) = before_r(&last.onset) {
        // 사전이 끝 schwa 를 적은 -re (mètre [mɛtʁə]): 끝 음절이 자음 블록들 + 흐
        let front: String = last.onset[..last.onset.len() - 2].iter().map(|x| alone(&x.ipa)).collect();
        let tail = front + &rieul_block(k) + "흐";
        spell(word, syls, end.linked, false);
        if let Some(s) = syls.last_mut() {
            s.jeongeum = Some(tail);
        }
        return;
    }
    let (keep, tail) = if let Some(k) = end.gave_r {
        (coda, rieul_block(k))
    } else if let Some(k) = cluster {
        (coda - 2, rieul_block(k) + "흐")
    } else {
        return spell(word, syls, end.linked, false);
    };
    let mut short = syls.to_vec();
    if let Some(s) = short.last_mut() {
        s.coda.truncate(keep);
    }
    spell(word, &mut short, end.linked, true);
    let n = syls.len();
    for (i, (s, b)) in syls.iter_mut().zip(short).enumerate() {
        s.jeongeum = b.jeongeum.map(|j| if i + 1 == n { j + &tail } else { j });
    }
}

/// 첫 블록의 초성 ㅇ 을 ㅎ 으로 (아미 하미, ᄋᆚ ᄒᆚ).
fn hieut_head(text: &str) -> String {
    let mut cs = text.chars();
    match cs.next() {
        Some(c @ '아'..='잏') => char::from_u32(c as u32 + ('하' as u32 - '아' as u32)).into_iter().chain(cs).collect(),
        Some('ᄋ') => std::iter::once('ᄒ').chain(cs).collect(),
        _ => text.to_string(),
    }
}

/// `more`: 이 음절들 뒤에 같은 낱말의 자음이 더 적힌다 (끝 음절을 낱말 끝으로 보지 않는다).
fn spell(word: &str, syls: &mut [Syllable], linked: bool, more: bool) {
    let lower = word.to_lowercase();
    if let Some((_, heard)) = HEARD.iter().find(|(w, h)| *w == lower && h.len() == syls.len()) {
        for (s, t) in syls.iter_mut().zip(heard.iter()) {
            s.jeongeum = Some(t.to_string());
        }
        return;
    }
    let n = syls.len();
    let gives: Vec<Option<char>> = syls.iter().map(gives_tail).collect();
    // 철자 -il -ill (fille famille gentille): [ij] 를 ᆜ 로 적는다
    let has_ill = lower.contains("ill") || lower.ends_with("il");
    let mut texts = Vec::with_capacity(n);
    for i in 0..n {
        let open = |j: usize| syls[j].coda.is_empty() && syls[j].nucleus.nasalized != Some(true);
        let extra = if i + 1 < n && open(i) { gives[i + 1] } else { None };
        let took = i > 0 && open(i - 1) && gives[i].is_some();
        let before_consonant = more && i + 1 == n || syls.get(i + 1).is_some_and(|x| x.onset.first().is_some_and(|o| !matches!(o.ipa.as_str(), "j" | "w" | "ɥ")));
        texts.push(syllable(&syls[i], extra, took, before_consonant, has_ill, i == 0, i + 1 == n && !more, linked));
    }
    by_word(&lower, &mut texts);
    for (s, t) in syls.iter_mut().zip(texts) {
        s.jeongeum = Some(t);
    }
}
