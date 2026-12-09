//! 영어 → 正音 표기 (화면 글자만; 소리는 영어 처리기의 IPA 그대로).
//!
//! 영어 처리기(CMUdict 의 미국식 음소 표기)가 낸 음절(초성·모음·종성)을 사용자의 영어 正音 표기법으로
//! 적는다 (hun-min.com/?p=2416 「Somewhere Only We Know」, ?p=2137 자음표, 2026-11-29 대화에서 정한 규칙).
//! 낱말 단위로 적는다: 이어 읽기(and it → 앤 딭)와 음표 길이에 따른 늘임(ᅗᅵ잍, 두우우)은 아직 없다.
//!
//! 규칙:
//! - 자음: r ᄛ, f v ㆄ ㅸ, θ ð 트ᇫ 드ᇫ (모음 뒤 θ 는 ㅌ스), ʃ ʒ 는 ㅅ ㅿ + y 계 모음 (낱말 끝 ʃ 는 ᄉᆛ),
//!   tʃ dʒ ㅊ ㅈ, s 는 낱말 첫머리에서 ㅆ.
//! - 모음 없이 닫는 자음: 무성 p t k 는 받침 (자리가 찼으면 낱자 ㅍ ㅌ ㅋ), 유성 b d g 는 브 드 그
//!   (ㅡ 가 유성의 표지), ɫ 은 ㅭ.
//! - 음절 끝 ts 는 ㅊ 한 자음: 받침 자리가 비면 받침 ᆾ (cats ᄏᆞᅢᆾ, its ᅙᅵᆾ), 차 있으면 츠 (hearts ᄒퟅᇫ츠),
//!   바로 앞 s 는 ㅅ (texts 텤ㅅ츠).
//! - 음절 끝 s + 무성 파열음은 스 + 낱자 (first ᅗᅥ스ㅌ, desk 데스ㅋ), sp 만 슾 (clasp 클래슾). 초성에 자음 둘
//!   (ᄹ ᄸ ᄺ) 은 쓰지 않는다: 겹자음은 종성에만 (user 2026-11-29). 빠르거나 짧은 음표의 슽 슼 은 아직 없다.
//! - 모음: ɔ ᅟᆟ, ɑ ᅟퟅ, ʊ ᅟᆗ, æ ㆍㅐ (ᄋᆞᅢ: 글꼴이 조합하지 못해 화면이 그려 붙인다, src/ui/jeongeumDraw.ts; wæ jæ 는 ㅙ ㅒ, th 뒤 드ᇫᅟᅢ 는 그대로), ɛ ㅔ, ʌ ㅓ.
//! - ɪ = ᅙᅵ = ᅟᅵᇹ: 초성에 자음이 없으면 ᅙᅵ, 강세가 있고 뒤가 무성 자음이며 받침이 비면 ᇹ. 한 음절에 ㆆ 은 하나.
//! - ə: 낱말 첫머리 ᅙᆞ; 가획자(ㄱ ㄷ ㅂ ㅈ ㅋ ㅌ ㅍ ㅊ ㅎ) 뒤 열린 음절은 ㆍ; 받침이 있거나 ㅅ ㆄ ㅸ 뒤면 ᅟힺ (ɘ);
//!   자음 + əl / ən 은 ㅡ (블, 슨); sonorant(ㄴ ㄹ ㅁ ㆁ ㅿ ᄛ) 뒤는 ᅟᆞᇹ, 받침이 있으면 그 자음을 앞 덩이의
//!   받침으로 보내고 ᅙᆞ. 앞 덩이의 받침 자리가 이미 찼으면 (ɚ 의 ᇫ) 보내지 않고 제 초성에
//!   둔다 (measurement 메 ᅀᅧᇫ ᄆᆞᆫㅌ, user 2026-12-09).
//! - 모음 + tton (button, cotton): [ˈbʌʔn̩] 은 버ᇹᄐᆞᆫ, ᄏᆟᇹᄐᆞᆫ. 앞 덩이에 받침 ᇹ, 뒤는 ㅌ + ㆍ + ㄴ (user 2026-12-01).
//!   철자가 tton 인 낱말만: kitten, written, certain 은 같은 소리지만 그대로 둔다.
//! - r 음색: ɝ ɚ 는 ᅟᅥᇫ; ɑ ɔ 뒤의 r 은 받침 ㅿ; i ɪ ʊ ɛ 뒤의 r 은 어ᇫ 한 덩이 (year 이ᅙᅵ어ᇫ, where 웨어ᇫ).

use super::syllables::SyllableParts;

const FILL: char = '\u{115f}';
const IEUNG: char = '\u{110b}';
const YEORIN: char = '\u{1159}';
const J_YEORIN: char = '\u{11f9}';
const J_BANSIOS: char = '\u{11eb}';

fn cho(c: &str) -> char {
    match c {
        "p" => 'ᄑ', "b" => 'ᄇ', "t" => 'ᄐ', "d" | "ɾ" => 'ᄃ', "k" => 'ᄏ', "g" => 'ᄀ', "f" => '\u{1157}', "v" => '\u{112b}',
        "s" | "ʃ" => 'ᄉ', "z" | "ʒ" => '\u{1140}', "h" => 'ᄒ', "m" => 'ᄆ', "n" => 'ᄂ', "l" | "ɫ" => 'ᄅ', "ɹ" => '\u{111b}',
        "tʃ" => 'ᄎ', "dʒ" => 'ᄌ', "ŋ" => '\u{114c}',
        _ => IEUNG,
    }
}
/// A consonant under a block (p t k and the sonorants; b d g and the fricatives never sit there).
fn jong(c: &str) -> Option<char> {
    Some(match c {
        "ts" => 'ᆾ', "p" => 'ᇁ', "t" => 'ᇀ', "k" => 'ᆿ', "m" => 'ᆷ', "n" => 'ᆫ', "ŋ" => 'ᆼ', "l" => 'ᆯ', "ɫ" => '\u{11d9}',
        _ => return None,
    })
}
/// A closing consonant written after the block.
fn loose(c: &str) -> &'static str {
    match c {
        "p" => "ㅍ", "t" => "ㅌ", "k" => "ㅋ", "ts" => "츠", "f" => "ㆄ", "v" => "ㅸ", "s" | "θ" => "스", "z" => "\u{1140}\u{1173}",
        "d" | "ɾ" => "드", "b" => "브", "g" => "그", // 모음 없는 치찰·파찰음은 모두 ᆛ 꼴 (ᄉᆛ ᄎᆛ ᄌᆛ ᅀᆛ): 「치」 는 모음이 있는 음절 (itchy) 의 것
        "tʃ" => "\u{110e}\u{119b}", "dʒ" => "\u{110c}\u{119b}", "ʃ" => "\u{1109}\u{119b}", "ʒ" => "\u{1140}\u{119b}",
        "ð" => "드ᇫ", "m" => "ㅁ", "n" => "ㄴ", "l" => "ㄹ", "ɫ" => "ㅭ", "ŋ" => "ㆁ",
        _ => "",
    }
}
fn is_sonorant(c: &str) -> bool {
    matches!(c, "n" | "m" | "l" | "ɫ" | "ɹ" | "ŋ" | "z")
}
fn is_voiceless(c: &str) -> bool {
    matches!(c, "p" | "t" | "k" | "s" | "ʃ" | "f" | "tʃ")
}

/// Vowel letters, by a short key.
fn jung(v: &str) -> char {
    match v {
        "a" => 'ᅡ', "ae" => 'ᅢ', "ya" => 'ᅣ', "yae" => 'ᅤ', "eo" => 'ᅥ', "e" => 'ᅦ', "yeo" => 'ᅧ', "ye" => 'ᅨ', "o" => 'ᅩ',
        "wa" => 'ᅪ', "wae" => 'ᅫ', "yo" => 'ᅭ', "u" => 'ᅮ', "wo" => 'ᅯ', "we" => 'ᅰ', "wi" => 'ᅱ', "yu" => 'ᅲ', "eu" => 'ᅳ',
        "A" => '\u{119e}', "Aeo" => '\u{119f}', "Aa" => '\u{d7c5}', "U" => '\u{1197}', "EUEO" => '\u{d7ba}',
        _ => 'ᅵ',
    }
}
/// nucleus → (the block's vowel, the off-glide's own block)
fn nucleus(ipa: &str) -> (&'static str, Option<&'static str>) {
    match ipa {
        "i" | "ɪ" | "ɪə" => ("i", None),
        "eɪ" => ("e", Some("i")),
        "ɛ" | "ɛə" => ("e", None),
        "æ" => ("ae", None),
        "ɑ" => ("Aa", None),
        "ɔ" | "ɒ" => ("Aeo", None),
        "oʊ" => ("o", Some("U")),
        "ʊ" | "ʊə" => ("U", None),
        "u" => ("u", None),
        "ə" => ("A", None),
        "aɪ" => ("a", Some("i")),
        "aʊ" => ("a", Some("U")),
        "ɔɪ" => ("o", Some("i")),
        _ => ("eo", None), // ʌ ɝ ɚ ɜ
    }
}
fn with_w(v: &'static str) -> &'static str {
    match v {
        "a" | "Aa" => "wa", "ae" => "wae", "e" => "we", "i" => "wi", "u" => "u", "U" => "U",
        _ => "wo",
    }
}
fn with_y(v: &'static str) -> &'static str {
    match v {
        "a" | "Aa" => "ya", "ae" => "yae", "e" => "ye", "o" => "yo", "u" | "U" => "yu", "i" => "i",
        _ => "yeo",
    }
}

/// One block: precomposed when it is a modern syllable, conjoining jamo otherwise.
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
/// Put a consonant under the last block of `s` (replacing a final ㆆ); false when it is taken.
fn add_jong(s: &mut String, j: char) -> bool {
    let Some(last) = s.chars().last() else { return false };
    let li = last as u32;
    if last == J_YEORIN {
        s.pop();
        s.push(j);
        return true;
    }
    if (0xac00..=0xd7a3).contains(&li) && (li - 0xac00) % 28 == 0 {
        let ji = j as u32;
        s.pop();
        if (0x11a8..=0x11c2).contains(&ji) {
            s.push(char::from_u32(li + ji - 0x11a7).unwrap_or(last));
        } else {
            // an old final under a modern block: back to conjoining jamo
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

/// 영국식으로 읽을 때 [æ] 가 [ɑː] 가 되는 낱말 (bath 류; 사전에 영국식 발음이 없어 목록으로 둔다).
const BATH: &[&str] = &[
    "half", "halves", "calf", "can't", "cant", "aunt", "dance", "dances", "dancing", "danced", "chance", "chances", "france", "glance", "advance",
    "answer", "answers", "ask", "asks", "asked", "asking", "task", "mask", "basket", "bath", "path", "paths", "pathway", "rather", "father", "laugh",
    "laughs", "laughed", "laughing", "laughter", "after", "afternoon", "last", "lasts", "past", "fast", "faster", "vast", "cast", "castle", "master",
    "pass", "passed", "passing", "class", "glass", "grass", "brass", "branch", "branches", "plant", "plants", "grant", "slant", "command", "demand",
    "example", "sample", "staff", "craft", "draft", "shaft", "raft", "disaster", "nasty", "clasp", "grasp", "gasp", "banana", "drama",
];
/// 미국식 사전이 [ʌ] 로 주지만 영국식으로는 [ɒ] 인 흔한 낱말.
const LOT_WORDS: &[&str] = &["of", "was", "wasn't", "what", "what's", "from", "want", "wants", "wanted", "because"];

/// ⊙: a word's syllables (the American dictionary's) read the British way, in place. Returns, per
/// syllable, whether its vowel was the unstressed er (answer, river): that keeps a final ㅿ when
/// written (ə(r) = ᅟᅥᇫ) though the r itself no longer sounds.
/// - no r after a vowel: ɝ → ɜ, ɚ → ə; near, square and cure end in ə (ɪə ɛə ʊə); car and for lose it
/// - a written o that America says [ɑ] is [ɒ] (hot, gone, rock)
/// - the bath words' [æ] is [ɑ]
pub fn british(sy: &mut [SyllableParts], word: &str) -> Vec<bool> {
    let w = word.to_lowercase();
    let letters: Vec<char> = w.chars().collect();
    // the written vowel groups, to tell an o from an a behind the same [ɑ]
    let mut groups: Vec<String> = Vec::new();
    let mut i = 0;
    while i < letters.len() {
        if "aeiouy".contains(letters[i]) {
            let s = i;
            while i < letters.len() && "aeiouy".contains(letters[i]) {
                i += 1;
            }
            groups.push(letters[s..i].iter().collect());
        } else {
            i += 1;
        }
    }
    if groups.len() > sy.len() && w.ends_with('e') {
        groups.pop(); // a silent final e
    }
    let aligned = groups.len() == sy.len();
    let bath = BATH.contains(&w.as_str());
    let lot_word = LOT_WORDS.contains(&w.as_str());
    let mut er = vec![false; sy.len()];
    for (k, s) in sy.iter_mut().enumerate() {
        let had_r = s.coda.iter().any(|c| c.ipa == "ɹ");
        s.coda.retain(|c| c.ipa != "ɹ");
        let after_w = s.onset.last().is_some_and(|c| c.ipa == "w");
        let written_o = if aligned { groups[k].contains('o') && !groups[k].contains('a') } else { w.contains('o') && !w.contains('a') };
        let nu = s.nucleus.ipa.clone();
        let new: String = match nu.as_str() {
            "ɚ" => {
                er[k] = true;
                "ə"
            }
            "ɝ" => "ɜ",
            "i" | "ɪ" if had_r => "ɪə",
            "ɛ" if had_r => "ɛə",
            "ʊ" | "u" if had_r => "ʊə",
            "ɑ" if !had_r && (written_o || after_w) => "ɒ",
            "ʌ" if lot_word => "ɒ",
            "æ" if bath && s.nucleus.stress.unwrap_or(1) > 0 => "ɑ",
            x => x,
        }
        .to_string();
        s.nucleus.ipa = new;
    }
    er
}

/// A word's syllables → their 正音 spelling, one string per syllable. `er`: from [`british`], or
/// empty. `word`: its spelling (the -tton words are told by it).
pub fn spell_word(sy: &[SyllableParts], er: &[bool], word: &str) -> Vec<String> {
    let mut out: Vec<String> = Vec::with_capacity(sy.len());
    // button, cotton: a vowel + tton is [ˈbʌʔn̩], the t held in the throat and the n its own syllable.
    // Written 버ᇹᄐᆞᆫ, ᄏᆟᇹᄐᆞᆫ: ᇹ under the vowel's block, then ㅌ + ㆍ + ㄴ; no tap ㄹ, no ㄸ, no 튼
    // (user 2026-12-01). Told by the spelling, as the user gave it; kitten, written, certain have
    // the same sound and are left as they were. Display only.
    let tton = word.to_lowercase().contains("tton");
    for (k, s) in sy.iter().enumerate() {
        let first = k == 0;
        let last_syl = k + 1 == sy.len();
        let prev_open = k > 0 && sy[k - 1].coda.is_empty();
        let mut on: Vec<&str> = s.onset.iter().map(|x| x.ipa.as_str()).collect();
        let nu = s.nucleus.ipa.as_str();
        let r_coda = s.coda.iter().any(|c| c.ipa == "ɹ");
        let co: Vec<&str> = s.coda.iter().map(|x| x.ipa.as_str()).filter(|c| *c != "ɹ").collect();
        let stressed = s.nucleus.stress.unwrap_or(if sy.len() == 1 { 1 } else { 0 }) > 0;
        let next_c: &str = co.first().copied().or_else(|| sy.get(k + 1).and_then(|n| n.onset.first()).map(|x| x.ipa.as_str())).unwrap_or("");

        let was_er = er.get(k).copied().unwrap_or(false);
        let centring = matches!(nu, "ɪə" | "ɛə" | "ʊə");
        let (mut v, off) = if was_er { ("eo", None) } else { nucleus(nu) };
        let glottal_n = tton
            && !first
            && nu == "ə"
            && !was_er
            && on.len() == 1
            && on[0] == "t"
            && co.first() == Some(&"n")
            && sy[k - 1].coda.is_empty()
            && sy[k - 1].nucleus.stress.is_some_and(|x| x > 0);
        let glide = match on.last() {
            Some(&g) if g == "w" || g == "j" => {
                on.pop();
                Some(g)
            }
            _ => None,
        };
        if nu == "ə" && glide.is_none() && !was_er && !glottal_n {
            if let Some(&c) = on.last() {
                if co.first().is_some_and(|x| matches!(*x, "l" | "ɫ" | "n")) && !is_sonorant(c) {
                    v = "eu"; // syllabic l n: 블 플 슨
                } else if matches!(c, "s" | "f" | "v") || (!co.is_empty() && !is_sonorant(c)) {
                    v = "EUEO"; // the precise ɘ: ᄉힺ ᅗힺ, ᄐힺᆷ
                }
            }
        }
        let y_i = glide == Some("j") && matches!(nu, "ɪ" | "ɪə") && on.is_empty();
        if glide == Some("w") {
            v = with_w(v);
        }
        if glide == Some("j") || on.last().is_some_and(|c| matches!(*c, "ʃ" | "ʒ")) {
            v = with_y(v);
        }

        let mut text = String::new();
        // s + w: 스 then the glide's block; θ + w: 트ᇫ then it
        if glide.is_some() {
            if let Some(&c) = on.last() {
                if matches!(c, "θ" | "ð") {
                    text.push_str(if c == "θ" { "트ᇫ" } else { "드ᇫ" });
                    on.pop();
                } else if glide == Some("w") {
                    for c in on.drain(..) {
                        text.push_str(&block(cho(c), jung("eu"), None));
                    }
                }
            }
        }
        // an onset cluster: every consonant but the last has its own ㅡ block (플ㄹ: the l doubles)
        let n_on = on.len();
        for i in 0..n_on.saturating_sub(1) {
            match on[i] {
                "θ" => text.push_str("트ᇫ"),
                "ð" => text.push_str("드ᇫ"),
                c => text.push_str(&block(cho(c), jung("eu"), if matches!(on[i + 1], "l" | "ɫ") { Some('ᆯ') } else { None })),
            }
        }
        let mut last: &str = on.last().copied().unwrap_or("");

        // ə after a sonorant, which holds no ㆆ of its own
        let mut schwa_final = false;
        let mut lead: Option<char> = None;
        if nu == "ə" && !was_er && is_sonorant(last) && glide.is_none() && n_on == 1 {
            if prev_open && !first && !co.is_empty() {
                // only when the block before has room for it. After ɚ that block already holds ᇫ though
                // its syllable has no coda: the consonant then stays here as the onset, as it does after
                // a closed syllable (pavement 페이ㅸ ᄆᆞᆫㅌ): measurement 메 ᅀᅧᇫ ᄆᆞᆫㅌ, government 거 ᄫᅥᇫ ᄆᆞᆫㅌ.
                // It used to be taken off this block and then dropped (메 ᅀᅧᇫ ᄋᆞᆫㅌ). User 2026-12-09
                let j = jong(last).unwrap_or(if last == "z" { J_BANSIOS } else { 'ᆯ' });
                if out.last_mut().is_some_and(|prev| add_jong(prev, j)) {
                    last = "";
                }
            } else if co.is_empty() {
                schwa_final = true;
            }
        }
        if lead.is_none() && matches!(last, "l" | "ɫ") && prev_open && !first {
            lead = Some('ᆯ');
        }
        if let (Some(j), Some(prev)) = (lead, out.last_mut()) {
            add_jong(prev, j);
        }
        if glottal_n {
            if let Some(prev) = out.last_mut() {
                add_jong(prev, J_YEORIN);
            }
        }

        // what sits under the block, and what follows it
        let open_final_o = nu == "oʊ" && co.is_empty() && !r_coda && last_syl;
        let tail: Option<&str> = if open_final_o { None } else { off };
        let mut j: Option<char> = None;
        let mut after = String::new();
        if matches!(nu, "ɝ" | "ɚ") || was_er || (r_coda && matches!(nu, "ɑ" | "ɔ" | "ʌ" | "ə" | "aɪ" | "aʊ" | "ɔɪ" | "oʊ" | "u" | "æ")) {
            j = Some(J_BANSIOS);
        }
        if schwa_final {
            j = Some(J_YEORIN);
        }
        let r_block = centring || (r_coda && matches!(nu, "i" | "ɪ" | "ʊ" | "ɛ" | "eɪ"));
        // s + p closing the syllable: 슾, ㅍ as 스's final (clasp 클래슾, not 클래스ㅍ). st sk stay 스ㅌ 스ㅋ;
        // no two-consonant onset (ᄹ ᄸ ᄺ): 正音 doubles consonants only in finals (user 2026-11-29)
        let s_stop = match co.as_slice() {
            [.., "s", "p"] => Some("\u{C2BE}"),
            _ => None,
        };
        let mut co_main: Vec<&str> = if s_stop.is_some() { co[..co.len() - 2].to_vec() } else { co.clone() };
        // t + s closing a syllable is one consonant, ㅊ: like p t k it goes under the block when that
        // place is free (cats ᄏᆞᅢᆾ, lets 렟, its ᅙᅵᆾ), else it is written 츠 after it (hearts ᄒퟅᇫ츠); an s
        // just before it is ㅅ, 츠 carrying the ㅡ (texts 텤ㅅ츠). User 2026-11-29
        if co_main.len() >= 2 && co_main[co_main.len() - 2..] == ["t", "s"] {
            co_main.truncate(co_main.len() - 2);
            co_main.push("ts");
        }
        if let Some(&c0) = co_main.first() {
            if c0 == "θ" {
                if j.is_none() && !r_block {
                    j = Some('ᇀ');
                    after.push_str("스");
                } else {
                    after.push_str("ㅌ스");
                }
            } else if j.is_none() && !r_block && jong(c0).is_some() {
                j = jong(c0);
            } else {
                after.push_str(if c0 == "s" && co_main.get(1) == Some(&"ts") { "ㅅ" } else { loose(c0) });
            }
            for (i, c) in co_main.iter().enumerate().skip(1) {
                after.push_str(if *c == "s" && co_main.get(i + 1) == Some(&"ts") { "ㅅ" } else { loose(c) });
            }
        }
        if let Some(x) = s_stop {
            after.push_str(x);
        }
        let lax = nu == "ɪ" || (nu == "eɪ" && !co.is_empty());
        let th = matches!(last, "θ" | "ð");
        // not under ㅆ: word-initial s is ㅅ + ㆆ already (city 씨리, British 씨티; not 씨ᇹ리; user 2026-11-29)
        // and before an American tap: its ᇹ and the tap's ㄹ make the r-like sound (little 리ᇹ를, middle 미ᇹ를)
        let tap_next = !super::jeongeum::mark(super::jeongeum::MARK_ARAE)
            && co.is_empty()
            && sy.get(k + 1).is_some_and(|n| n.onset.len() == 1 && matches!(n.onset[0].ipa.as_str(), "t" | "d") && n.nucleus.stress.is_some_and(|x| x == 0));
        if lax && stressed && (is_voiceless(next_c) || tap_next) && j.is_none() && !r_block && !last.is_empty() && !th && !(last == "s" && first && n_on == 1) {
            j = Some(J_YEORIN);
        }

        // the block itself
        let vj = jung(v);
        let head_jong = if tail.is_none() { j } else { None };
        if th {
            let eu = match v {
                "A" | "eo" | "EUEO" => Some('\u{d7ba}'),
                "e" => Some('\u{d7bb}'),
                "i" => Some('ᅴ'),
                "a" => Some('\u{d7b9}'),
                "o" => Some('\u{d7bc}'),
                _ => None,
            };
            match eu {
                // 듸ᇫ ᄃힺᇫ: the vowel inside the ㄷ + ㅿ block. A final ㅿ (ɚ: mother 머ᄃힺᇫ) is the
                // block's own, and an off-glide (eɪ: they ᄃힻᇫ이) follows it as 이, never ᅙᅵ (a diphthong's ɪ is not the lax vowel ɪ; user, 2026-11-29)
                Some(e) if matches!(head_jong, None | Some(J_BANSIOS)) && glide.is_none() => {
                    text.push_str(&block(if last == "θ" { 'ᄐ' } else { 'ᄃ' }, e, Some(J_BANSIOS)));
                }
                _ => {
                    text.push_str(if last == "θ" { "트ᇫ" } else { "드ᇫ" });
                    text.push(FILL);
                    text.push(vj);
                    if let Some(x) = head_jong {
                        text.push(x);
                    }
                }
            }
        } else {
            let mut c = if last == "s" && first && n_on == 1 { '\u{110a}' } else { cho(last) };
            // American t and d between a vowel and an unstressed vowel are a tap: 초성 ㄹ (city 씨리,
            // water 워러ᇫ, little 리ᇹ를, middle 미ᇹ를); British keeps 티 터 (user 2026-11-29)
            let british = super::jeongeum::mark(super::jeongeum::MARK_ARAE);
            let after_vowel = k > 0 && sy[k - 1].coda.iter().all(|c| c.ipa == "ɹ");
            if glottal_n {
                // ᄐᆞᆫ: the t stays ㅌ
            } else if matches!(last, "t" | "d") && !first && !stressed && n_on == 1 && after_vowel {
                if !british {
                    c = 'ᄅ';
                }
            }
            // p t k alone opening an unstressed syllable right after a stressed one are unaspirated
            // (the dictionary is broad; its stress digits say where): ㅃ ㄸ ㄲ, apple ᄋᆞᅢ쁠, happy ᄒᆞᅢ삐.
            // After a final only when it holds ㆆ (ㄱ ㄷ ㅂ ㅈ ㆆ; in English spelling, the lax vowel's ᇹ:
            // pickle 피ᇹ끌); after any other (ㅍ ㅌ ㅋ ㆁ ㅿ, a loose ㆄ) they stay ㅍ ㅌ ㅋ: twinkle
            // 트윙클, napkin ᄂᆞᅢᇁ킨, doctor ᄃퟅᆿ터ᇫ (user 2026-11-29). Display only: the planner still
            // aspirates them.
            else if !first
                && !stressed
                && n_on == 1
                && sy[k - 1].nucleus.stress.is_some_and(|x| x > 0)
                && (sy[k - 1].coda.is_empty() || out.last().is_some_and(|t| t.ends_with('\u{11f9}')))
            {
                c = match last {
                    "p" => '\u{1108}',
                    "t" => '\u{1104}',
                    "k" => '\u{1101}',
                    _ => c,
                };
            }
            let no_cons = last.is_empty() && s.onset.len() == usize::from(glide.is_some());
            if no_cons && !was_er && ((glide.is_none() && matches!(nu, "ə" | "ɪ")) || (glide.is_some() && nu == "ɪ") || y_i) {
                c = YEORIN; // ㆆ on top when no consonant leads: ᅙᅵᆫ ᅙᅱᆯ ᅙᆞ
            }
            if y_i {
                text.push('이');
            }
            if v == "ae" {
                // æ is ᄋᆞᅢ, ㆍ then ㅐ in one syllable, so it never reads as ɛ (ㅐ): cat ᄏᆞᅢᇀ, apple
                // ᄋᆞᅢ쁠. No font composes it; the UI draws it (src/ui/jeongeumDraw.ts) (user 2026-11-29)
                text.push(c);
                text.push('\u{119e}');
                text.push(vj);
                if let Some(x) = head_jong {
                    text.push(x);
                }
            } else {
                text.push_str(&block(c, vj, head_jong));
            }
        }
        if let Some(t) = tail {
            text.push_str(&block(IEUNG, jung(t), j));
        }
        if r_block {
            text.push_str("어ᇫ");
        }
        text.push_str(&after);
        out.push(text);
    }
    out
}
