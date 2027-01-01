//! 일본어 가나 → 正音 (《正音으로 듣고쓰다》 243–246쪽, hun-min.com/?p=1335 「雪の華」 표기).
//!
//! 가나 한 박(모라)이 노래 한 음절이다. 음절 글자는 책의 正音 표기로 보이고, 소리는 일본어 음가로 낸다
//! (책의 일본어 표기 ᄀힹ ᄃힹ ᄉᆜ 츻 은 正音 글자를 그대로 읽는 규칙 — ᄀ+ㅡ결합 = 목젖음 등 — 과 다른 뜻으로
//! 쓰였으므로, 正音 처리기에 넘기지 않고 여기서 바로 음가를 매긴다).
//!
//! 표기 규칙 (책):
//! - 청음 k t p ch 는 기음 ㅋ ㅌ ㅍ ㅊ 과 경음 ㄲ ㄸ ㅃ ㅉ 의 사이에 있는 소리다 (사용자 지정 2026-12-26).
//!   1) 어두는 ㅋ ㅌ ㅍ ㅊ (かさ 카사)
//!   2) 종성 ㆆ (촉음 っ 의 ᇹ, ん [ɲ] 의 ㄴㆆ) 뒤도 ㅋ ㅌ ㅍ ㅊ (きって 키ᇹ테, ばんち 반ᇹ치): ㆆ 이 이미 경음 쪽이다
//!   3) 그 밖의 어중·어말은 모두 ㄲ ㄸ ㅃ ㅉ (さくら 사ᄁᆕ라, つき 츻끼, した ᄉᆜ따, さんぽ 삼뽀). 조사와 합성어 뒷부분도 어중이다
//!      (私と 와따ᄉᆜ또, 足首 아ᄉᆜᄁᆕ비).
//!   소리의 가벼운 기식은 1) 에만 있다: 2) 는 표기만 ㅋ 이고 숨 없이 낸다 (ㆆ + 가획자 = 경음, 베트남어와 같은 원리).
//!   이 규정이 2026-12-14 의 것 (ㅋ 기본, っ·무성화 모음 뒤만 ㄲ, つ 뒤 ㅋ, 한자 낱말의 첫 박은 늘 ㅋ) 을 대신한다.
//! - 탁음: が행·だ행은 책의 표기대로 붙은 ㅡ결합 모음 (ㅡ = 유성 표지): ᄀힹ 긔 ᄀᆕ ᄀힻ ᄀힼ / ᄃힹ ᄃힻ ᄃힼ.
//!   (2026-11-22 에는 ᄀ+붙은 결합모음이 목젖음이라 ㅡ 를 떼어 썼으나, 2026-11-24 에 사용자 지정으로 맞바꿨다:
//!   붙은 ᄀힹ = [ga], 떨어진 그ㅏ = [ɢa].)
//!   ぐ 는 ᄀᆕ, ぢ 지, づ ᅀᅴ, ざ행 ᅀᅡ 지 ᅀᅴ ᅀᅦ ᅀᅩ, ば행 바 비 ᄇᆕ 베 보.
//! - う단은 ㅜ 대신 ᅟᆕ [ʉ] (ᄏᆕ ᄉᆕ ᄂᆕ ᄆᆕ ᄅᆕ ᄒᆕ ᄇᆕ ᄑᆕ, う 단독 ᄋᆕ); し ᄉᆜ, つ 츻 (ᄎᆕᇹ 의 줄인 꼴).
//! - 촉음 っ = 받침 ㆆ [ʔ] (나ᅙᅡ떼 처럼 다음 음절 첫소리로 적은 곳도 있지만 받침으로 통일), 발음 ん = 받침: 낱말 안에서는
//!   뒤 박을 따라 ㅁ ㄴ ㄴㆆ ㅇ 종성ㆁ(비모음), 낱말 끝은 ㄶ [ɴ] (사용자 지정 2026-12-14).
//!   つっ 는 츻ᇹ 이 아니라 츻: ㅎ 받침이 이미 있어 ㆆ 을 더하지 않고, 뒤 청음의 ㅋㅌㅍㅊ 가 っ 를 알린다 (つった 츻타, つた 츻따;
//!   사용자 지정 2027-01-01). 겹쳐 쓴 っ (ゥッッッ) 는 몇 개든 ㆆ 하나 (ᄋᆕᇹ; 같은 날). 둘 다 표기만의 규칙이라 つっ 도 소리는 [ʔ] 로 막는다.
//! - 장음 ー 와 おう 의 う 는 모음을 한 박 더 (호도오).
//! 소리: a i ʉ e̞ o̞, 청음은 첫머리만 가볍게 기식, 탁음은 유성 g d b z dʑ, し ɕ ち tɕ つ ts ひ ç ふ ɸ.
//! 아직: 조사 は·へ 를 wa·e 로 읽는 일(형태소 분석이 필요), 문장 속 한자의 일본어 독음(사전이 필요).
//!
//! 로마자 층 (`Syllable::roman`, 사용자 지정 2026-12-10): 박마다 헵번식 로마자 (`hepburn`). 북쪽 조각이 꺼지고 다른
//! 조각이 켜지면 화면이 이 층을 보인다 (roman.rs). 소리를 적는다: し shi, ち chi, つ tsu, ふ fu, じ·ぢ ji, ず·づ zu,
//! を o, 요음 kya sha cha ja. 촉음은 뒤 자음의 첫 글자를 앞 박 끝에 (きって kit·te, まっちゃ mat·cha), ん 은 앞 박
//! 끝에 n. 장음(ー, おう 의 う)은 제 박이 모음 한 글자다 (とう to·o): 박마다 칸이 하나라 ō 한 글자로 묶지 않는다.
//!
//! 가나 사이의 한자 (사용자 지정 2026-12-13, 그 전 2026-12-10 의 소리 없는 칸을 대신함): 가사에 적힌 후리가나, 그다음
//! 사전 하나 (JMdict), 둘 다 없으면 소리 없는 칸. 화면에는 낱말째 `今日(kyō)` — [`KanaReader`] 앞의 설명.

use super::syllables::FrontEnd;
use super::{Segment, Syllable};
use std::collections::{HashMap, HashSet};

pub fn is_kana(c: char) -> bool {
    matches!(c, '\u{3041}'..='\u{3096}' | '\u{30A1}'..='\u{30FA}' | 'ー')
}

/// 가타카나 → 히라가나 (ー 는 그대로).
fn hira(c: char) -> char {
    match c {
        '\u{30A1}'..='\u{30F6}' => char::from_u32(c as u32 - 0x60).unwrap_or(c),
        _ => c,
    }
}

/// 한 박: 자음 행(romaji 자음), 모음(a i u e o), 요음 여부.
struct Mora {
    cons: &'static str,
    vowel: char,
    yoon: bool,
}

/// 히라가나 한 글자 → (자음 행, 모음). 촉음·발음·장음·작은 요음은 따로 다룬다.
fn base(c: char) -> Option<(&'static str, char)> {
    const ROWS: [(&str, &str); 15] = [
        ("", "あいうえお"),
        ("k", "かきくけこ"),
        ("g", "がぎぐげご"),
        ("s", "さしすせそ"),
        ("z", "ざじずぜぞ"),
        ("t", "たちつてと"),
        ("d", "だぢづでど"),
        ("n", "なにぬねの"),
        ("h", "はひふへほ"),
        ("b", "ばびぶべぼ"),
        ("p", "ぱぴぷぺぽ"),
        ("m", "まみむめも"),
        ("y", "や\0ゆ\0よ"),
        ("r", "らりるれろ"),
        ("w", "わ\0\0\0を"),
    ];
    const V: [char; 5] = ['a', 'i', 'u', 'e', 'o'];
    for (cons, row) in ROWS {
        if let Some(k) = row.chars().position(|x| x == c && x != '\0') {
            // を is o
            return Some(if c == 'を' { ("", 'o') } else { (cons, V[k]) });
        }
    }
    // small vowels (ファ フィ ティ …) ride on the consonant before: handled as plain vowels here
    match c {
        'ぁ' => Some(("", 'a')),
        'ぃ' => Some(("", 'i')),
        'ぅ' => Some(("", 'u')),
        'ぇ' => Some(("", 'e')),
        'ぉ' => Some(("", 'o')),
        _ => None,
    }
}

/// ん 의 받침 글자와 소리, 뒤의 가나 `rest` 로 (사용자 지정 2026-12-14): 낱말 끝 ㄶ [ɴ], p b m 앞 ㅁ [m],
/// t d n ts z r 앞 ㄴ [n], ch j ni ny 앞 ㄴㆆ [ɲ] (폴란드어의 앤ᇹ 와 같은 겹받침), k g 앞 ㅇ [ŋ], 모음 y w s sh h f 앞
/// 종성 ㆁ (소리는 None: 앞 모음을 비음으로).
fn n_before(rest: &[char]) -> (&'static str, Option<&'static str>) {
    // the kanji reader's hyphen before a piece's vowel: a vowel follows
    let rest = if matches!(rest.first(), Some(&'-' | &WORD_START)) { &rest[1..] } else { rest };
    let Some(&next) = rest.first() else { return ("ᆭ", Some("ɴ")) };
    let Some((cons, vowel)) = base(next) else { return ("ᆭ", Some("ɴ")) };
    match cons {
        "p" | "b" | "m" => ("ᆷ", Some("m")),
        // ち ぢ じ に (and their ゃ ゅ ょ) begin [tɕ dʑ ɲ]
        "t" | "d" | "z" | "n" if vowel == 'i' => ("ᆫᇹ", Some("ɲ")),
        "t" | "d" | "n" | "z" | "r" => ("ᆫ", Some("n")),
        "k" | "g" => ("ᆼ", Some("ŋ")),
        _ => ("ᇰ", None),
    }
}

fn small_y(c: char) -> Option<char> {
    match c {
        'ゃ' => Some('a'),
        'ゅ' => Some('u'),
        'ょ' => Some('o'),
        _ => None,
    }
}

/// 한 박의 正音 표기 (초성 + 중성 블록). `first`: 청음이 ㅋㅌㅍㅊ 인 자리 (어두, 종성 ㆆ 뒤; false 는 그 밖의 어중: ㄲㄸㅃㅉ).
fn spell(m: &Mora, first: bool) -> String {
    let (c, v, y) = (m.cons, m.vowel, m.yoon);
    // 모음 자모: 요음이면 ㅑ ㅠ ㅛ
    let vj = |v: char| match (v, y) {
        ('a', false) => 'ᅡ',
        ('i', _) => 'ᅵ',
        ('u', false) => 'ᆕ',
        ('e', false) => 'ᅦ',
        ('o', false) => 'ᅩ',
        ('a', true) => 'ᅣ',
        ('u', true) => 'ᅲ',
        ('o', true) => 'ᅭ',
        _ => 'ᅦ',
    };
    let lead = |plain: char, medial: char| if first { plain } else { medial };
    let whole = |s: &str| s.to_string();
    let block = |l: char, v: char| format!("{l}{v}");
    let s = match (c, v, y) {
        // 모음 단독: う ᄋᆕ
        ("", v, _) => block('ᄋ', vj(v)),
        ("k", v, _) => block(lead('ᄏ', 'ᄁ'), vj(v)),
        // 탁음 が행: ᄀ + ㅡ결합 (ᄀힹ 긔 ᄀᆕ ᄀힻ ᄀힼ); 요음은 ᄀ + ㅑㅠㅛ
        // 책의 표기 그대로 붙은 결합모음 (사용자 지정 2026-11-24: ᄀힹ = ga; 목젖음은 떨어진 그ㅏ 로 옮겼다)
        ("g", 'a', false) => whole("ᄀힹ"),
        ("g", 'i', _) => whole("긔"),
        ("g", 'u', false) => whole("ᄀᆕ"),
        ("g", 'e', _) => whole("ᄀힻ"),
        ("g", 'o', false) => whole("ᄀힼ"),
        ("g", v, true) => block('ᄀ', vj(v)),
        ("s", 'i', false) => whole("ᄉᆜ"),
        ("s", v, true) => block('ᄉ', vj(v)),
        ("s", v, _) => block('ᄉ', vj(v)),
        ("z" | "d", 'i', _) if !y => whole("지"),
        ("z" | "d", v, true) => block('ᄌ', vj(v)),
        ("z" | "d", 'u', _) => whole("ᅀᅴ"),
        ("z", v, _) => block('ᅀ', vj(v)),
        ("d", 'a', _) => whole("ᄃힹ"),
        ("d", 'e', _) => whole("ᄃힻ"),
        ("d", 'o', _) => whole("ᄃힼ"),
        ("t", 'i', false) => block(lead('ᄎ', 'ᄍ'), 'ᅵ'),
        ("t", v, true) => block(lead('ᄎ', 'ᄍ'), vj(v)),
        ("t", 'u', _) => whole("츻"),
        ("t", v, _) => block(lead('ᄐ', 'ᄄ'), vj(v)),
        ("n", v, _) => block('ᄂ', vj(v)),
        ("h", v, _) => block('ᄒ', vj(v)),
        ("b", v, _) => block('ᄇ', vj(v)),
        ("p", v, _) => block(lead('ᄑ', 'ᄈ'), vj(v)),
        ("m", v, _) => block('ᄆ', vj(v)),
        ("y", 'a', _) => whole("야"),
        ("y", 'u', _) => whole("유"),
        ("y", _, _) => whole("요"),
        ("r", v, _) => block('ᄅ', vj(v)),
        ("w", _, _) => whole("와"),
        (_, v, _) => block('ᄋ', vj(v)),
    };
    // う단의 ㅠ (요음 ゅ) 는 ᅲ 그대로, 단독 ㅜ 자리는 ᅟᆕ: 위에서 처리
    compose(&s)
}

/// 한 박의 헵번식 로마자 (소리대로: shi chi tsu fu ji zu, 요음 kya sha cha ja).
fn hepburn(m: &Mora) -> String {
    let (c, v, y) = (m.cons, m.vowel, m.yoon);
    let head = match (c, v, y) {
        ("s", 'i', false) | ("s", _, true) => "sh",
        ("t", 'i', false) | ("t", _, true) => "ch",
        ("t", 'u', false) => "ts",
        ("z" | "d", 'i', false) | ("z" | "d", _, true) => "j",
        ("d", 'u', false) => "z",
        ("h", 'u', false) => "f",
        (c, _, _) => c,
    };
    // a palatal (sh ch j) holds the glide; the rest write y (kya)
    let glide = if y && !matches!(head, "sh" | "ch" | "j" | "y") { "y" } else { "" };
    format!("{head}{glide}{v}")
}

/// 촉음 뒤 박의 로마자에서 겹쳐 적을 글자: 자음의 첫 글자 (ch 는 t: まっちゃ matcha). 모음으로 시작하면 없다.
fn doubled(next: &str) -> Option<char> {
    match next.chars().next()? {
        'a' | 'i' | 'u' | 'e' | 'o' => None,
        'c' => Some('t'),
        c => Some(c),
    }
}

/// 현대 자모 초성+중성 두 글자는 완성형 한 글자로 (카), 옛 자모가 든 것은 그대로 (ᄀힹ ᄏᆕ).
fn compose(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    if let [l, v] = cs[..]
        && ('\u{1100}'..='\u{1112}').contains(&l)
        && ('\u{1161}'..='\u{1175}').contains(&v)
    {
        let code = 0xAC00 + (l as u32 - 0x1100) * 588 + (v as u32 - 0x1161) * 28;
        return char::from_u32(code).map(String::from).unwrap_or_else(|| s.to_string());
    }
    s.to_string()
}

/// 한 박의 소리: (첫소리, 모음).
fn sound(m: &Mora, first: bool) -> (Vec<Segment>, &'static str) {
    let vowel = match m.vowel {
        'a' => "a",
        'i' => "i",
        'u' => "ʉ",
        'e' => "e̞",
        _ => "o̞",
    };
    // 청음 파열·파찰음: 첫머리만 가볍게 기식, 그 밖은 무기
    let stop = |ipa: &str| {
        let (a, v) = if first { (Some(true), Some(0.03)) } else { (Some(false), None) };
        Segment { aspirated: a, vot: v, ..Segment::new(ipa) }
    };
    let i = m.vowel == 'i' && !m.yoon;
    let u = m.vowel == 'u' && !m.yoon;
    let mut on: Vec<Segment> = match m.cons {
        "" => vec![],
        "k" => vec![stop("k")],
        "g" => vec![Segment::new("g")],
        "s" if i || m.yoon => vec![Segment::new("ɕ")],
        "s" => vec![Segment::new("s")],
        "z" | "d" if i || m.yoon => vec![Segment::new("dʑ")],
        "z" | "d" if u => vec![Segment::new("z")],
        "z" => vec![Segment::new("z")],
        "d" => vec![Segment::new("d")],
        "t" if i || m.yoon => vec![stop("tɕ")],
        "t" if u => vec![stop("ts")],
        "t" => vec![stop("t")],
        "n" => vec![Segment::new("n")],
        "h" if i => vec![Segment::new("ç")],
        "h" if u => vec![Segment::new("ɸ")],
        "h" => vec![Segment::new("h")],
        "b" => vec![Segment::new("b")],
        "p" => vec![stop("p")],
        "m" => vec![Segment::new("m")],
        "y" => vec![Segment::new("j")],
        "r" => vec![Segment::new("ɾ")],
        "w" => vec![Segment::new("ɰ")],
        _ => vec![],
    };
    // 요음: 구개음(ɕ tɕ dʑ)은 활음을 품고, 나머지는 j 를 덧붙인다 (きゃ kja)
    if m.yoon && !matches!(m.cons, "s" | "z" | "d" | "t" | "y") {
        on.push(Segment::new("j"));
    }
    (on, vowel)
}

pub struct JeongeumKana;

impl FrontEnd for JeongeumKana {
    fn writes_jeongeum(&self) -> bool {
        true
    }
    fn starts(&self, c: char) -> bool {
        is_kana(c)
    }
    fn word(&self, run: &str) -> Vec<Syllable> {
        self.word_spans(run, true).into_iter().map(|(s, _)| s).collect()
    }
}

impl JeongeumKana {
    /// [`FrontEnd::word`], each syllable with where its mora starts in `run` (a char index). `at_start`: the
    /// run begins a word, so its first mora is the word's first (청음 ㅋㅌㅍㅊ and a light breath); false for
    /// kana that go on after a kanji (사용자 지정 2026-12-13: 한자 칸 뒤의 가나는 첫머리가 아니다).
    pub fn word_spans(&self, run: &str, at_start: bool) -> Vec<(Syllable, usize)> {
        let cs: Vec<char> = run.chars().map(hira).collect();
        let mut out: Vec<Syllable> = Vec::new();
        let mut starts: Vec<usize> = Vec::new();
        // 장음 ー 와 おう 의 う 가 이어 낼 앞 모음
        let mut last_vowel: Option<char> = None;
        // 촉음을 받침으로 받은 음절: 뒤 박의 자음 글자를 로마자 끝에 받는다
        let mut geminate: Option<usize> = None;
        // the next mora is a word's first
        let mut word_first = at_start;
        // a っ came just before, though there is no syllable to close (after a kanji nothing reads: 鬱って)
        let mut after_sokuon = false;
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            // a hyphen (the kanji reader's, between a word's pieces): the vowel after it is not a long one
            if c == '-' || c == WORD_START {
                last_vowel = None;
                word_first |= c == WORD_START;
                i += 1;
                continue;
            }
            // 촉음 っ: 앞 음절의 받침 ㆆ [ʔ]
            if c == 'っ' {
                after_sokuon = true;
                if let Some(prev) = out.last_mut() {
                    // 츻 has its final already (つった 츻타), and a っ again after a っ is one ㆆ (ゥッッッ ᄋᆕᇹ)
                    if prev.text != "츻" && !prev.text.ends_with('ᇹ') {
                        prev.text.push('ᇹ');
                    }
                    if prev.coda.last().is_none_or(|c| c.ipa != "ʔ") {
                        prev.coda.push(Segment::new("ʔ"));
                    }
                    geminate = Some(out.len() - 1);
                }
                i += 1;
                continue;
            }
            // 발음 ん: 앞 음절의 받침. 낱말 안에서 뒤 박이 정해지면 그 자리의 소리 (사용자 지정 2026-12-14: 新聞
            // ᄉᆜᆷᄇᆕᆭ): p b m 앞 ㅁ [m], t d n ts z r 앞 ㄴ [n], ch j ny 앞 겹받침 ㄴㆆ [ɲ], k g 앞 ㅇ [ŋ], 모음
            // y w s sh h f 앞 종성 ㆁ (비모음: 앞 모음이 콧소리, IPA 의 임시 기호 [ɰ̃] 자리). 낱말 끝은 가나의 ん 처럼
            // 자리가 정해지지 않은 ㄶ [ɴ] (홀로면 ᅙᆞᆭ 처럼 한 박)
            if c == 'ん' {
                word_first = false;
                let (tail, coda) = n_before(&cs[i + 1..]);
                if let Some(prev) = out.last_mut() {
                    // つん 은 츻 의 받침 ㅎ 에 ㄴ 을 얹어 츠ᇵ (책: tsundere 츠ᇵ데레), p b m 앞은 ㅎ 에 ㅁ: 츠ᇷ
                    if prev.text == "츻" {
                        prev.text = if tail == "ᆷ" { "츠ᇷ" } else { "츠ᇵ" }.into();
                    } else {
                        prev.text.push_str(tail);
                    }
                    match coda {
                        Some(k) => prev.coda.push(Segment::new(k)),
                        None => prev.nucleus.nasalized = Some(true),
                    }
                    if let Some(r) = prev.roman.as_mut() {
                        r.push('n');
                    }
                } else {
                    out.push(Syllable { text: "ᅙᆞᆭ".into(), roman: Some("n".into()), nucleus: Segment::new("ɴ"), ..Default::default() });
                    starts.push(i);
                }
                i += 1;
                continue;
            }
            let start = i;
            let long = c == 'ー' || (c == 'う' && last_vowel == Some('o'));
            let m = if long {
                let Some(v) = last_vowel else {
                    i += 1;
                    continue;
                };
                Mora { cons: "", vowel: v, yoon: false }
            } else if let Some((cons, vowel)) = base(c) {
                // 작은 ゃゅょ 가 뒤따르면 요음 (きゃ)
                match cs.get(i + 1).copied().and_then(small_y) {
                    Some(v) if vowel == 'i' && !cons.is_empty() => {
                        i += 1;
                        Mora { cons, vowel: v, yoon: true }
                    }
                    _ => Mora { cons, vowel, yoon: false },
                }
            } else {
                i += 1;
                continue;
            };
            // 청음 (사용자 지정 2026-12-26): ㅋㅌㅍㅊ as a word's first and after a final ㆆ (っ, ん [ɲ]), else ㄲㄸㅃㅉ. The
            // light breath is only the word's first: after ㆆ the ㅋ is how the tense sound is written
            let after_hieuh = after_sokuon || out.last().is_some_and(|s| s.text.ends_with('ᇹ'));
            let (onset, nucleus) = sound(&m, word_first);
            // し 는 ᄉᆜ: ㅅ 뒤 짧은 숨 [ɕʰi] — 正音 처리기의 ᄉᆜ 와 같은 소리 (책; 일본어 고모음 무성화)
            let mut onset = onset;
            if m.cons == "s" && m.vowel == 'i' && !m.yoon {
                onset.push(Segment { dur: Some(0.03), ..Segment::new("h") });
            }
            let latin = hepburn(&m);
            if let Some(r) = geminate.take().and_then(|k| out[k].roman.as_mut())
                && let Some(d) = doubled(&latin)
            {
                r.push(d);
            }
            out.push(Syllable { text: spell(&m, word_first || after_hieuh), roman: Some(latin), onset, nucleus: Segment::new(nucleus), ..Default::default() });
            starts.push(start);
            last_vowel = Some(m.vowel);
            word_first = false;
            after_sokuon = false;
            i += 1;
        }
        out.into_iter().zip(starts).collect()
    }
}

/// 일본어 가사 속의 한자 (사용자 지정 2026-12-13). 한자는 소리가 없는 글자라 (얼굴만 보고 이름을 알 수 없듯) 읽기를
/// 다음 차례로 얻는다. 글자 하나하나의 읽기를 짐작해 맞추는 일은 하지 않는다.
///
/// 1. 가사에 적힌 후리가나: `舗道(ほどう)`, `舗道(hodō)`, `｜舗道《ほどう》`, `舗道《ほどう》` (가사 사이트가 의훈에
///    다는 괄호 그대로. 宇宙(sora) 같은 의훈과 인명은 여기서만 풀린다). [`mark_ruby`] 가 가사를 읽기 전에 표시해 둔다.
/// 2. 사전 하나 ([`JapaneseLexicon`], public/data/japanese.txt.gz, tools/build-japanese.py, JMdict): 가장 긴 표기,
///    동사·형용사는 한자 어간 (歩いて = 歩 ある + いて).
/// 3. 둘 다 없으면 지금처럼 글자마다 소리 없는 칸, 화면에는 `舗(?)` — 여기에 읽기를 적어 달라는 표시.
///
/// 화면: 북쪽 조각이 켜지면 가나는 正音, 한자 낱말은 `今日(kyō)` (낱말 단위: 숙자훈은 글자로 나눌 수 없다). 첫 음표
/// 칸에 한자와 헵번식 로마자 (장음은 ō), 나머지 박의 칸은 채움 점 [`FILL`] `•`. 다른 조각만 켜지면 가나는 헵번식,
/// 한자는 같은 `今日(kyō)`. 모두 꺼지면 원문 그대로 (`今日`, `•`). 사전이 고른 읽기에 다른 읽기도 있으면 (明日 ashita / asu)
/// 그 칸을 흐리게 보인다 ([`Syllable::reading_guess`]). 소리는 그 읽기의 가나를 가나 처리기가 낸다.

/// The chip of a kanji word's note after its first (사용자 지정 2026-12-14): a filled dot in the middle of the
/// chip, `鋪道(hodō)` `•` `•`. Not `~`, which upstream writes for a held vowel (a melisma) and lyrics type
/// for one.
pub const FILL: &str = "•";

/// Where a new word starts inside a run of kana (the kanji reader's, north on): 私の心 watashi·no·kokoro, the ko
/// of 心 a word's first mora, 청음 ㅋ. Not the later part of a compound (足首, 繰り返す, お金), which is medial
/// (사용자 지정 2026-12-26; [`KanaReader::starts_word`]).
pub const WORD_START: char = '\u{E002}';

/// The kanji that begin a compound's later part after a verb's continuative form, of those read with a 청음 first
/// (繰り返す, 立ち止まる, 溶け込む, 食べ方, 歌い手). Any other kanji there is a new word: 願い叶え, 想い届け, 降り傘.
const COMPOUND_LATER: &str = "返切掛懸止留立建取捕採消越超込交替換変代違通散飛組殺倒溶解絡崩砕暮固食喰溜貯垂耐堪続着付尽継詰積突繋方手子";

/// The particles は and へ, read wa and e (사용자 지정 2026-12-14): with the north slice on, [`KanaReader`] marks
/// them in a run, and sings わ え while the page shows は へ (north off, upstream reads them as written). A は or へ right after a kanji
/// word (幸せは, 空へ), right before one (悲しみは星), or ending the run (ぼくは, こんにちは) — not in ははは, へへ.
const PARTICLE_WA: char = '\u{E003}';
const PARTICLE_E: char = '\u{E004}';

fn particle_read(c: char) -> char {
    match c {
        PARTICLE_WA => 'わ',
        PARTICLE_E => 'え',
        c => c,
    }
}

fn particle_shown(c: char) -> char {
    match c {
        PARTICLE_WA => 'は',
        PARTICLE_E => 'へ',
        c => c,
    }
}

fn particle_mark(c: char) -> char {
    match c {
        'は' => PARTICLE_WA,
        'へ' => PARTICLE_E,
        c => c,
    }
}

/// Whether a run's kana end in the particle は or へ (ぼくは, そらへ, は alone), not a laugh (ははは, へへ).
fn ends_in_particle(w: &[char]) -> bool {
    match w {
        [.., a, b] => matches!(b, 'は' | 'へ') && a != b,
        [b] => matches!(b, 'は' | 'へ'),
        [] => false,
    }
}

/// The private-use marks [`mark_ruby`] puts around a reading written in the lyrics.
pub const RUBY_OPEN: char = '\u{E000}';
pub const RUBY_CLOSE: char = '\u{E001}';

/// A kanji, or a mark that stands for one (々 repeats the kanji before it; 〆 and ヶ are read as kanji are).
pub fn is_kanji(c: char) -> bool {
    matches!(c, '\u{3400}'..='\u{4DBF}' | '\u{4E00}'..='\u{9FFF}' | '\u{F900}'..='\u{FAFF}' | '々' | '〆' | 'ヶ')
}

/// The Japanese reading dictionary: written forms with a kanji and the reading each is sung with, and the
/// kanji stems of verbs and adjectives (tools/build-japanese.py writes it, from JMdict). Empty until
/// public/data/japanese.txt.gz is loaded into it: then every kanji is [`mark_ruby`]'s or silent.
#[derive(Clone, Debug, Default)]
pub struct JapaneseLexicon {
    /// written form → (reading, another reading fits it too)
    words: HashMap<String, (String, bool)>,
    /// kanji stem → (its reading, the kana its dictionary form ends in, class: 1 ichidan, 5 godan, a adjective,
    /// k 来る, another reading fits it too: 行く iku / yuku), in the order they are tried
    stems: HashMap<String, Vec<(String, String, char, bool)>>,
    /// a character lyrics copied from a Chinese site may carry → the Japanese kanji it is read as (氣 気, 步 歩,
    /// 來 来, 见 見: OpenCC's tables, only for characters the dictionary itself lacks)
    variants: HashMap<char, char>,
    /// words of kanji only the table reads from their parts (夕闇 = 夕 + 闇): only to show them as one word
    joined: HashSet<String>,
    longest: usize,
}

impl JapaneseLexicon {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lines `W<TAB>form<TAB>reading[<TAB>?]`, `S<TAB>stem<TAB>reading<TAB>tail<TAB>class[<TAB>?]`, `V<TAB>氣<TAB>気` and
    /// `J<TAB>夕闇`.
    pub fn load(&mut self, text: &str) {
        for line in text.lines() {
            let p: Vec<&str> = line.split('\t').collect();
            match p.as_slice() {
                ["W", form, reading, rest @ ..] => {
                    self.longest = self.longest.max(form.chars().count());
                    self.words.insert((*form).to_string(), ((*reading).to_string(), rest.first() == Some(&"?")));
                }
                ["J", form] => {
                    self.joined.insert((*form).to_string());
                }
                ["V", from, to] => {
                    if let (Some(f), Some(t)) = (from.chars().next(), to.chars().next()) {
                        self.variants.insert(f, t);
                    }
                }
                ["S", han, stem, tail, cls, rest @ ..] => {
                    let cls = cls.chars().next().unwrap_or('5');
                    let guess = rest.first() == Some(&"?");
                    self.stems.entry((*han).to_string()).or_default().push(((*stem).to_string(), (*tail).to_string(), cls, guess));
                }
                _ => {}
            }
        }
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Whether kanji written side by side are one word of the dictionary (夕闇 yes, 今年最初 no: 今年 + 最初).
    pub fn is_word(&self, written: &str) -> bool {
        let w: String = written.chars().map(|c| *self.variants.get(&c).unwrap_or(&c)).collect();
        self.joined.contains(&w) || self.words.contains_key(&w)
    }

    /// Whether `kana` after the kanji `han`, read `reading` together, is a verb's continuative form: 繰り of 繰る,
    /// 食べ of 食べる. The reading tells 強い tsuyo·i, an adjective, from 強いる shi·iru.
    fn is_continuative(&self, han: &str, kana: &str, reading: &str) -> bool {
        let han: String = han.chars().map(|c| *self.variants.get(&c).unwrap_or(&c)).collect();
        self.stems.get(&han).into_iter().flatten().any(|(stem, tail, cls, _)| {
            let mut t: Vec<char> = tail.chars().collect();
            let Some(last) = t.pop() else { return false };
            if *cls == '5' {
                let Some(k) = "うくぐすつぬぶむる".chars().position(|c| c == last) else { return false };
                t.extend("いきぎしちにびみり".chars().nth(k));
            } else if *cls != '1' {
                return false;
            }
            !t.is_empty() && kana.chars().eq(t) && reading.ends_with(&format!("{stem}{kana}"))
        })
    }

    /// The reading of the kanji at `w[i]`: (how many characters it reads, the reading, whether another reading
    /// fits too), or None. The longest written form there, unless it is kanji only and the kana after those
    /// kanji go on as a verb or adjective of the same stem (歩いて: 歩 alone is ほ, 歩 + いて is ある + いて).
    /// tools/build-japanese.py `choose` is the same rule (it leaves out the forms this reads from their parts).
    pub fn at(&self, w: &[char], i: usize) -> Option<(usize, String, bool)> {
        // read as the Japanese kanji a Chinese form stands for (氣 as 気); the page still shows 氣
        let w: Vec<char> = w[i..].iter().map(|c| *self.variants.get(c).unwrap_or(c)).collect();
        let (w, i) = (&w[..], 0);
        let h = w[i..].iter().take_while(|c| is_kanji(**c)).count();
        let mut form = None;
        for n in (1..=self.longest.min(w.len() - i)).rev() {
            let s: String = w[i..i + n].iter().collect();
            if let Some((r, g)) = self.words.get(&s) {
                form = Some((n, r.clone(), *g));
                break;
            }
        }
        // a form with kana that ends where て た で だ follow is a verb's, not a noun's (사용자 지정 2026-12-14:
        // 上を向いて is mui·te, though 向い is むかい "the opposite side", from another verb, 向かう)
        let te = form.as_ref().is_some_and(|f| f.0 > h && matches!(w.get(i + f.0), Some('て' | 'た' | 'で' | 'だ')));
        if form.as_ref().is_some_and(|f| f.0 > h) && !te {
            return form;
        }
        let rest: String = w[i + h..].iter().take_while(|c| !is_kanji(**c)).collect();
        if h > 0 && !rest.is_empty() && (te || form.as_ref().is_none_or(|f| h >= f.0)) {
            let han: String = w[i..i + h].iter().collect();
            for (stem, tail, cls, guess) in self.stems.get(&han).into_iter().flatten() {
                if conjugates(&han, tail, *cls, &rest) {
                    let reading = if *cls == 'k' { kuru(&rest).to_string() } else { stem.clone() };
                    return Some((h, reading, *guess));
                }
            }
        }
        form
    }
}

/// Whether `rest`, the kana after a kanji stem, goes on as the verb or adjective whose dictionary form ends
/// in `tail`: an ichidan verb anything after its kana (生き·る, 生き·て; 見る's bare stem only before
/// る れ ろ よ た て な ま ず さ ら ぬ), an adjective い く か け さ そ す み げ, a godan verb its row (書か き く
/// け こ, and い for 書いて), っ for 行って.
fn conjugates(han: &str, tail: &str, cls: char, rest: &str) -> bool {
    let tail: Vec<char> = tail.chars().collect();
    let Some((&last, prefix)) = tail.split_last() else { return false };
    let prefix: String = prefix.iter().collect();
    let Some(after) = rest.strip_prefix(prefix.as_str()) else { return false };
    // an ichidan verb's kana may end its word's kana before another kanji (溢れ出す: 溢 + れ, then 出)
    if cls == '1' && !prefix.is_empty() {
        return true;
    }
    let Some(next) = after.chars().next() else { return false };
    match cls {
        '1' => "るれろよたてなまずさらぬ".contains(next),
        'a' => "いくかけさそすみげ".contains(next),
        'k' => true,
        _ => {
            let row = match last {
                'う' => "わいうえおっ",
                'く' => "かきくけこい",
                'ぐ' => "がぎぐげごい",
                'す' => "さしすせそ",
                'つ' => "たちつてとっ",
                'ぬ' => "なにぬねのん",
                'ぶ' => "ばびぶべぼん",
                'む' => "まみむめもん",
                'る' => "らりるれろっ",
                _ => "",
            };
            row.contains(next) || (han == "行" && last == 'く' && next == 'っ')
        }
    }
}

/// 来る's stem before its kana: き before た て ま ち (来た, 来て, 来ます), こ before な よ い さ ら (来ない, 来よう,
/// 来い), else く (来る, 来れば).
fn kuru(rest: &str) -> &'static str {
    match rest.chars().next() {
        Some('た' | 'て' | 'ま' | 'ち') => "き",
        Some('な' | 'よ' | 'い' | 'さ' | 'ら') => "こ",
        _ => "く",
    }
}

/// Readings written in Japanese lyrics after their kanji, as lyric sites write them: `舗道(ほどう)` (or
/// full-width brackets, or Hepburn: `舗道(hodō)`), `舗道《ほどう》` and `｜舗道《ほどう》` (青空文庫's ruby). Each
/// becomes the kanji, [`RUBY_OPEN`], the reading in kana and [`RUBY_CLOSE`], which the kana reader takes as
/// one word with them. A bracket after anything but a kanji, or holding anything but a reading, stays as
/// it was (it is not read).
pub fn mark_ruby(text: &str) -> String {
    let w: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < w.len() {
        let c = w[i];
        // 青空文庫's ｜ before a ruby's base
        if c == '｜' && w.get(i + 1).copied().is_some_and(is_kanji) {
            i += 1;
            continue;
        }
        out.push(c);
        i += 1;
        if !is_kanji(c) || w.get(i).copied().is_some_and(is_kanji) {
            continue;
        }
        let close = match w.get(i) {
            Some('(') => ')',
            Some('（') => '）',
            Some('《') => '》',
            _ => continue,
        };
        let Some(len) = w[i + 1..].iter().take(40).position(|x| *x == close || *x == '\n') else { continue };
        if w[i + 1 + len] != close {
            continue;
        }
        let inside: String = w[i + 1..i + 1 + len].iter().collect();
        let reading = if !inside.is_empty() && inside.chars().all(|x| is_kana(x) || x == 'ー') {
            Some(inside.chars().map(hira).collect::<String>())
        } else {
            kana_of_romaji(&inside)
        };
        if let Some(r) = reading {
            out.push(RUBY_OPEN);
            out.push_str(&r);
            out.push(RUBY_CLOSE);
            i += len + 2;
        }
    }
    out
}

/// Hepburn (as typed in a lyric's brackets: hodō, hodou, toukyou, kon'nichi) → hiragana, or None when it is
/// not one word of it. ō → おう, ū ā ē ī → the vowel twice.
pub fn kana_of_romaji(s: &str) -> Option<String> {
    const TABLE: &[(&str, &str)] = &[
        ("kya", "きゃ"), ("kyu", "きゅ"), ("kyo", "きょ"), ("sha", "しゃ"), ("shu", "しゅ"), ("sho", "しょ"), ("cha", "ちゃ"),
        ("chu", "ちゅ"), ("cho", "ちょ"), ("nya", "にゃ"), ("nyu", "にゅ"), ("nyo", "にょ"), ("hya", "ひゃ"), ("hyu", "ひゅ"),
        ("hyo", "ひょ"), ("mya", "みゃ"), ("myu", "みゅ"), ("myo", "みょ"), ("rya", "りゃ"), ("ryu", "りゅ"), ("ryo", "りょ"),
        ("gya", "ぎゃ"), ("gyu", "ぎゅ"), ("gyo", "ぎょ"), ("bya", "びゃ"), ("byu", "びゅ"), ("byo", "びょ"), ("pya", "ぴゃ"),
        ("pyu", "ぴゅ"), ("pyo", "ぴょ"), ("shi", "し"), ("chi", "ち"), ("tsu", "つ"), ("ja", "じゃ"), ("ju", "じゅ"),
        ("jo", "じょ"), ("ji", "じ"), ("fu", "ふ"), ("ka", "か"), ("ki", "き"), ("ku", "く"), ("ke", "け"), ("ko", "こ"),
        ("sa", "さ"), ("si", "し"), ("su", "す"), ("se", "せ"), ("so", "そ"), ("ta", "た"), ("ti", "ち"), ("tu", "つ"),
        ("te", "て"), ("to", "と"), ("na", "な"), ("ni", "に"), ("nu", "ぬ"), ("ne", "ね"), ("no", "の"), ("ha", "は"),
        ("hi", "ひ"), ("hu", "ふ"), ("he", "へ"), ("ho", "ほ"), ("ma", "ま"), ("mi", "み"), ("mu", "む"), ("me", "め"),
        ("mo", "も"), ("ya", "や"), ("yu", "ゆ"), ("yo", "よ"), ("ra", "ら"), ("ri", "り"), ("ru", "る"), ("re", "れ"),
        ("ro", "ろ"), ("wa", "わ"), ("wo", "を"), ("ga", "が"), ("gi", "ぎ"), ("gu", "ぐ"), ("ge", "げ"), ("go", "ご"),
        ("za", "ざ"), ("zi", "じ"), ("zu", "ず"), ("ze", "ぜ"), ("zo", "ぞ"), ("da", "だ"), ("di", "ぢ"), ("du", "づ"),
        ("de", "で"), ("do", "ど"), ("ba", "ば"), ("bi", "び"), ("bu", "ぶ"), ("be", "べ"), ("bo", "ぼ"), ("pa", "ぱ"),
        ("pi", "ぴ"), ("pu", "ぷ"), ("pe", "ぺ"), ("po", "ぽ"), ("a", "あ"), ("i", "い"), ("u", "う"), ("e", "え"), ("o", "お"),
    ];
    let mut plain = String::new();
    for c in s.trim().chars() {
        match c {
            'ā' | 'â' | 'Ā' | 'Â' => plain.push_str("aa"),
            'ī' | 'î' | 'Ī' | 'Î' => plain.push_str("ii"),
            'ū' | 'û' | 'Ū' | 'Û' => plain.push_str("uu"),
            'ē' | 'ê' | 'Ē' | 'Ê' => plain.push_str("ee"),
            'ō' | 'ô' | 'Ō' | 'Ô' => plain.push_str("ou"),
            c if c.is_ascii_alphabetic() => plain.push(c.to_ascii_lowercase()),
            '\'' | '-' | ' ' => plain.push(c),
            _ => return None,
        }
    }
    let b = plain.as_bytes();
    let mut out = String::new();
    let mut i = 0;
    while i < b.len() {
        let rest = &plain[i..];
        if matches!(b[i], b'\'' | b'-' | b' ') {
            i += 1;
            continue;
        }
        // ん: n before a consonant (not y), an apostrophe or the end; nn before a vowel is ん + n…
        if b[i] == b'n' {
            let next = b.get(i + 1).copied();
            if next.is_none_or(|x| !b"aiueoy".contains(&x)) {
                out.push('ん');
                i += if next == Some(b'n') && b.get(i + 2).is_some_and(|x| !b"aiueoy".contains(x)) { 2 } else { 1 };
                continue;
            }
        }
        // a doubled consonant (and tch) is っ
        if i + 1 < b.len() && b[i].is_ascii_alphabetic() && !b"aiueon".contains(&b[i]) && (b[i + 1] == b[i] || rest.starts_with("tch")) {
            out.push('っ');
            i += 1;
            continue;
        }
        let (latin, kana) = TABLE.iter().find(|(l, _)| rest.starts_with(l))?;
        out.push_str(kana);
        i += latin.len();
    }
    (!out.is_empty()).then_some(out)
}

/// A kanji word's reading in Hepburn, as one word (the brackets of `今日(kyō)`): long vowels with a macron
/// (おう, おお ō; うう ū; ああ ā; ええ ē; ー the vowel's), ん n (n' before a vowel or y), っ the next consonant's
/// first letter (ch's t).
pub fn romaji(reading: &str) -> String {
    let cs: Vec<char> = reading.chars().map(hira).collect();
    let mut moras: Vec<String> = Vec::new();
    // a mora that only lengthens the vowel before it
    let mut longs: Vec<bool> = Vec::new();
    let mut doubled_next = false;
    let mut i = 0;
    while i < cs.len() {
        let c = cs[i];
        i += 1;
        if c == 'っ' {
            doubled_next = true;
            continue;
        }
        if c == 'ん' {
            moras.push("n".into());
            longs.push(false);
            continue;
        }
        let prev_vowel = moras.last().and_then(|m| m.chars().last());
        let (cons, vowel, yoon) = if c == 'ー' {
            match prev_vowel {
                Some(v @ ('a' | 'i' | 'u' | 'e' | 'o')) => ("", v, false),
                _ => continue,
            }
        } else if let Some((cons, vowel)) = base(c) {
            match cs.get(i).copied().and_then(small_y) {
                Some(v) if vowel == 'i' && !cons.is_empty() => {
                    i += 1;
                    (cons, v, true)
                }
                _ => (cons, vowel, false),
            }
        } else {
            continue;
        };
        let mut latin = hepburn(&Mora { cons, vowel, yoon });
        let long = cons.is_empty() && !yoon && prev_vowel.is_some_and(|p| (p == vowel && vowel != 'i') || (p == 'o' && vowel == 'u'));
        if c == 'ー' || long {
            if let Some(last) = moras.last_mut() {
                let v = last.pop().unwrap_or(vowel);
                last.push(match v {
                    'a' => 'ā',
                    'i' => 'ī',
                    'u' => 'ū',
                    'e' => 'ē',
                    _ => 'ō',
                });
                continue;
            }
        }
        if doubled_next {
            if let Some(d) = doubled(&latin) {
                latin.insert(0, d);
            }
            doubled_next = false;
        }
        if moras.last().is_some_and(|m| m == "n") && latin.starts_with(['a', 'i', 'u', 'e', 'o', 'y']) {
            moras.last_mut().unwrap().push('\'');
        }
        moras.push(latin);
        longs.push(false);
    }
    moras.concat()
}

/// A piece of a Japanese word: kana as written, or a kanji word with its reading.
enum Piece {
    Kana(String),
    Kanji { written: String, reading: String, guess: bool },
    /// a kanji nothing reads: a silent note
    Unknown(char),
}

/// Kana lyrics, and the kanji among them, read as the 正音 switch's top slice (⊙) says (사용자 지정
/// 2026-12-12, 2026-12-13).
///
/// - ⊙ on: this file's [`JeongeumKana`] (the book's 正音 spelling and its sounds).
/// - ⊙ off: upstream's Japanese front end [`super::japanese::Japanese`] (Sayo, upstream #99), its sounds
///   as upstream sings them: with every slice off, kana lyrics are upstream's. ん and っ get notes of their
///   own as upstream gives them. Each syllable also gets its Hepburn ([`roman_of`]), for the Latin layer.
/// - Kanji among kana (the lyrics have kana: they are Japanese) are this reader's too, read by the steps
///   above ([`mark_ruby`], [`JapaneseLexicon`]).
pub struct KanaReader<'a> {
    pub north: bool,
    /// the lyrics have kana: their kanji are Japanese
    pub japanese: bool,
    pub lexicon: &'a JapaneseLexicon,
}

impl<'a> KanaReader<'a> {
    pub fn for_lyrics(text: &str, lexicon: &'a JapaneseLexicon) -> KanaReader<'a> {
        use super::jeongeum::{MARK_ARAE, mark};
        KanaReader { north: mark(MARK_ARAE), japanese: text.chars().any(is_kana), lexicon }
    }

    /// A word with kanji (or a written reading) in it: the kanji become their readings, and the kana of
    /// the whole word are sung as one (a っ after a kanji closes the kanji's last note: 行って).
    fn with_kanji(&self, run: &str) -> Vec<Syllable> {
        let w: Vec<char> = run.chars().collect();
        let mut pieces: Vec<Piece> = Vec::new();
        let mut i = 0;
        while i < w.len() {
            let c = w[i];
            if is_kanji(c) {
                let h = w[i..].iter().take_while(|x| is_kanji(**x)).count();
                if w.get(i + h) == Some(&RUBY_OPEN)
                    && let Some(len) = w[i + h + 1..].iter().position(|x| *x == RUBY_CLOSE)
                {
                    let reading: String = w[i + h + 1..i + h + 1 + len].iter().collect();
                    pieces.push(Piece::Kanji { written: w[i..i + h].iter().collect(), reading, guess: false });
                    i += h + len + 2;
                } else if let Some((n, reading, guess)) = self.lexicon.at(&w, i) {
                    pieces.push(Piece::Kanji { written: w[i..i + n].iter().collect(), reading, guess });
                    i += n;
                } else {
                    pieces.push(Piece::Unknown(c));
                    i += 1;
                }
                continue;
            }
            i += 1;
            if c == RUBY_OPEN || c == RUBY_CLOSE {
                continue;
            }
            match pieces.last_mut() {
                Some(Piece::Kana(k)) => k.push(c),
                _ => pieces.push(Piece::Kana(c.to_string())),
            }
        }
        // the particles は へ: right after a kanji word, right before one, or ending the run. North on only: with every slice
        // off the reading is upstream's, which reads は へ as written ([`PARTICLE_WA`])
        let last = pieces.len().saturating_sub(1);
        for k in (0..pieces.len()).filter(|_| self.north) {
            let after_kanji = k > 0 && matches!(pieces[k - 1], Piece::Kanji { .. });
            let before_kanji = matches!(pieces.get(k + 1), Some(Piece::Kanji { .. }));
            if let Piece::Kana(text) = &mut pieces[k] {
                let mut cs: Vec<char> = text.chars().collect();
                if after_kanji && matches!(cs.first(), Some('は' | 'へ')) {
                    cs[0] = particle_mark(cs[0]);
                }
                if (k == last || before_kanji) && ends_in_particle(&cs) {
                    let e = cs.len() - 1;
                    cs[e] = particle_mark(cs[e]);
                }
                *text = cs.into_iter().collect();
            }
        }
        let mut out = Vec::new();
        // the pieces between silent kanji are sung as one: the kana of the readings and as written
        let mut at_start = true;
        let mut group: Vec<&Piece> = Vec::new();
        for p in &pieces {
            if let Piece::Unknown(c) = p {
                out.extend(self.sing(&group, at_start));
                group.clear();
                at_start = false;
                let shown = format!("{c}(?)");
                out.push(Syllable { text: c.to_string(), jeongeum: Some(shown.clone()), roman: Some(shown), ..Default::default() });
            } else {
                group.push(p);
            }
        }
        out.extend(self.sing(&group, at_start));
        out
    }

    /// Whether the kanji piece `k` begins a word, by `word_of` (kanji side by side that are one word of the
    /// dictionary): not the later part of a compound (足首, 繰り返す, 食べ方: [`COMPOUND_LATER`]), nor after the
    /// prefix お ご (お金, 大切なお金, 今日のご家族; not なお悲しい, りんご買う).
    fn starts_word(&self, pieces: &[&Piece], word_of: &[usize], k: usize) -> bool {
        if word_of[k] != k {
            return false;
        }
        // what is written before it, kanji then kana, and how that is read
        let (mut before, mut reading_before): (Vec<char>, String) = Default::default();
        for p in pieces[..k].iter().rev().take(2).rev() {
            match p {
                Piece::Kana(t) => {
                    before.extend(t.chars().map(particle_shown));
                    reading_before.push_str(t);
                }
                Piece::Kanji { written, reading, .. } => {
                    before.extend(written.chars());
                    reading_before.push_str(reading);
                }
                Piece::Unknown(_) => {}
            }
        }
        let kana_at = before.iter().rposition(|c| is_kanji(*c)).map_or(0, |i| i + 1);
        let (head, kana) = before.split_at(kana_at);
        let kana_text: String = kana.iter().collect();
        // お is a prefix but in the few words it ends; ご ends more of them (りんご いちご), so only after a particle or な
        let prefixed = match kana {
            [.., 'お'] => !(kana_text.ends_with("ほのお") || (head.is_empty() && matches!(kana_text.as_str(), "なお" | "かお" | "しお" | "あお"))),
            [rest @ .., 'ご'] => rest.last().is_none_or(|c| "はがをにのもとでへな".contains(*c)),
            _ => false,
        };
        if prefixed {
            return false;
        }
        let next = match pieces[k] {
            Piece::Kanji { written, .. } => written.chars().next(),
            _ => None,
        };
        let han_at = head.iter().rposition(|c| !is_kanji(*c)).map_or(0, |i| i + 1);
        let han: String = head[han_at..].iter().collect();
        !(next.is_some_and(|c| COMPOUND_LATER.contains(c)) && self.lexicon.is_continuative(&han, &kana_text, &reading_before))
    }

    /// Pieces as one run of kana; each syllable then shown as its piece is written.
    fn sing(&self, pieces: &[&Piece], at_start: bool) -> Vec<Syllable> {
        if pieces.is_empty() {
            return Vec::new();
        }
        // kanji pieces side by side are shown as one word when the dictionary has it as one: it keeps 夕闇 as
        // 夕 + 闇 (its parts read it), and the page shows 夕闇(yūyami), not 夕(yū) 闇(yami); but 今年最初 is
        // 今年(kotoshi) 最初(saisho) (사용자 지정 2026-12-14: six notes in one chip is too many). The longest
        // word first. Each piece is still sung as its own
        let written_of = |q: usize| match pieces[q] {
            Piece::Kanji { written, .. } => Some(written.as_str()),
            _ => None,
        };
        let mut word_of: Vec<usize> = (0..pieces.len()).collect();
        let mut p = 0;
        while p < pieces.len() {
            let run = (p..pieces.len()).take_while(|q| written_of(*q).is_some()).count();
            let mut take = 1;
            for k in (2..=run).rev() {
                let joined: String = (p..p + k).filter_map(written_of).collect();
                if self.lexicon.is_word(&joined) {
                    take = k;
                    break;
                }
            }
            for q in p..p + take {
                word_of[q] = p;
            }
            p += take;
        }
        let mut kana = String::new();
        // the same kana as written: the particles' は へ where わ え are sung, one char for one
        let mut shown = String::new();
        // each piece's first char index in `kana`
        let mut bounds: Vec<usize> = Vec::new();
        for (k, p) in pieces.iter().enumerate() {
            bounds.push(kana.chars().count());
            // the particles は へ are sung わ え ([`PARTICLE_WA`]); the page's text puts は へ back
            let read: String;
            let piece = match p {
                Piece::Kana(k) => {
                    read = k.chars().map(particle_read).collect();
                    read.as_str()
                }
                Piece::Kanji { reading, .. } => reading.as_str(),
                Piece::Unknown(_) => "",
            };
            // a vowel at a piece's start is its own: not the long vowel of the kana before it (この歌 no·u·ta,
            // 思う omo·u, は明日 ha·a·shi·ta). A hyphen breaks it, as a typed one does for both readers
            if k > 0 && piece.starts_with(['あ', 'い', 'う', 'え', 'お', 'ア', 'イ', 'ウ', 'エ', 'オ']) {
                kana.push('-');
                shown.push('-');
            } else if k > 0 && self.north && matches!(p, Piece::Kanji { .. }) && self.starts_word(pieces, &word_of, k) {
                // a new word starts here: its 청음 is a word's first (ㅋ), not the medial ㄲ
                kana.push(WORD_START);
                shown.push(WORD_START);
            }
            kana.push_str(piece);
            match p {
                Piece::Kana(k) => shown.extend(k.chars().map(particle_shown)),
                _ => shown.push_str(piece),
            }
        }
        let n = kana.chars().count();
        let kana_chars: Vec<char> = kana.chars().collect();
        let shown_chars: Vec<char> = shown.chars().collect();
        let mut spans: Vec<(Syllable, usize)> = if self.north {
            JeongeumKana.word_spans(&kana, at_start)
        } else {
            let syls = super::japanese::Japanese.word(&kana);
            let romans: Vec<String> = (0..syls.len()).map(|k| roman_of(&syls, k)).collect();
            // where each syllable's kana start: upstream writes each syllable's kana as its text
            let mut at = 0;
            syls.into_iter()
                .zip(romans)
                .map(|(mut s, r)| {
                    s.roman = Some(r);
                    let t: Vec<char> = s.text.chars().collect();
                    let found = (at..n).find(|&k| kana_chars[k..].starts_with(&t)).unwrap_or(at.min(n));
                    at = (found + t.len()).min(n);
                    // the kana as written (は, not the わ sung)
                    if found + t.len() <= n {
                        s.text = shown_chars[found..found + t.len()].iter().collect();
                    }
                    (s, found)
                })
                .collect()
        };
        let piece_of = |start: usize| bounds.iter().rposition(|b| *b <= start).unwrap_or(0);
        let ends: Vec<usize> = spans.iter().skip(1).map(|(_, st)| *st).chain(std::iter::once(n)).collect();
        let shown_word = |w: usize| {
            let (mut written_all, mut reading_all, mut guess_all) = (String::new(), String::new(), false);
            for q in (w..pieces.len()).take_while(|q| word_of[*q] == w) {
                if let Piece::Kanji { written, reading, guess } = pieces[q] {
                    written_all.push_str(written);
                    reading_all.push_str(reading);
                    guess_all |= *guess;
                }
            }
            (written_all, format!("({})", romaji(&reading_all)), guess_all)
        };
        let mut seen: Vec<bool> = vec![false; pieces.len()];
        for (k, (s, start)) in spans.iter_mut().enumerate() {
            let p = piece_of(*start);
            match pieces[p] {
                Piece::Kanji { .. } => {
                    let w = word_of[p];
                    let (written, latin, guess) = shown_word(w);
                    s.reading_guess = guess;
                    if super::jeongeum_text::on() {
                        // 正音 키보드 (jeongeum_text.rs): 한자도 제 독음의 正音 으로. 원문은 키보드가 따로 둔다
                        s.jeongeum = Some(std::mem::take(&mut s.text));
                        // 로마자 층은 정키가 한자 옆에 적는 읽기 그대로 (東京 tōkyō), 낱말의 첫 음절에 한 번
                        s.roman = Some(if seen[w] { String::new() } else { latin.trim_matches(|c| c == '(' || c == ')').to_string() });
                        s.text = if seen[w] { String::new() } else { written };
                        seen[w] = true;
                        continue;
                    }
                    if seen[w] {
                        s.text = FILL.into();
                        s.jeongeum = Some(FILL.into());
                        s.roman = Some(FILL.into());
                    } else {
                        let shown = format!("{written}{latin}");
                        s.text = written;
                        s.jeongeum = Some(shown.clone());
                        s.roman = Some(shown);
                    }
                    seen[w] = true;
                    continue;
                }
                _ => {
                    if self.north {
                        // the 正音 spelling is the 正音 layer, the kana as written the text
                        let end = ends[k].min(bounds.get(p + 1).copied().unwrap_or(n)).max(*start);
                        s.jeongeum = Some(std::mem::take(&mut s.text));
                        s.text = shown_chars[*start..end].iter().collect();
                    }
                }
            }
            seen[p] = true;
        }
        spans.into_iter().map(|(s, _)| s).collect()
    }
}

impl FrontEnd for KanaReader<'_> {
    fn writes_jeongeum(&self) -> bool {
        self.north
    }
    fn keeps_written(&self, word: &str) -> bool {
        word.chars().any(|c| is_kanji(c) || c == RUBY_OPEN)
            || (self.north && ends_in_particle(&word.chars().collect::<Vec<_>>()))
    }
    fn starts(&self, c: char) -> bool {
        (self.japanese && is_kanji(c)) || if self.north { JeongeumKana.starts(c) } else { super::japanese::Japanese.starts(c) }
    }
    fn continues(&self, c: char) -> bool {
        (self.japanese && (is_kanji(c) || c == RUBY_OPEN || c == RUBY_CLOSE))
            || if self.north { JeongeumKana.continues(c) } else { super::japanese::Japanese.continues(c) }
    }
    fn word(&self, run: &str) -> Vec<Syllable> {
        if self.keeps_written(run) {
            return self.with_kanji(run);
        }
        if self.north {
            return JeongeumKana.word(run);
        }
        let mut out = super::japanese::Japanese.word(run);
        let romans: Vec<String> = (0..out.len()).map(|i| roman_of(&out, i)).collect();
        for (s, r) in out.iter_mut().zip(romans) {
            s.roman = Some(r);
        }
        out
    }
}

/// 원본 일본어 처리기가 낸 음절 하나의 헵번식 로마자: 소리(IPA)에서 적는다.
/// ん 은 n, っ 는 뒤 박의 첫 자음 글자(って t, っち t, っし s), 장음·이어 부르는 모음 박은 모음 한 글자.
fn roman_of(syls: &[Syllable], i: usize) -> String {
    let s = &syls[i];
    let onset: String = s.onset.iter().map(|o| o.ipa.as_str()).collect();
    let nuc = s.nucleus.ipa.as_str();
    if matches!(nuc, "m" | "n" | "ŋ" | "ɴ") && onset.is_empty() {
        return "n".into();
    }
    if s.text == "っ" || s.text == "ッ" || s.text == "ｯ" {
        let next = if i + 1 < syls.len() { roman_of(syls, i + 1) } else { String::new() };
        return match next.chars().next() {
            Some('c') => "t".into(),
            Some(c) if !"aiueo".contains(c) => c.to_string(),
            _ => String::new(),
        };
    }
    let v = match nuc {
        "a" => "a",
        "i" => "i",
        "ɯ" | "u" | "ʉ" => "u",
        "e" | "e̞" => "e",
        "o" | "o̞" => "o",
        _ => "",
    };
    let palatal = onset.contains('j') && v != "i";
    let base = onset.replace('ʲ', "").replace('j', "");
    let c = match base.as_str() {
        "" => {
            if onset.contains('j') {
                "y"
            } else {
                ""
            }
        }
        "ɕ" => return format!("sh{v}"),
        "tɕ" => return format!("ch{v}"),
        "dʑ" => return format!("j{v}"),
        "ts" => "ts",
        "dz" => "z",
        "ɸ" => "f",
        "ç" => "h",
        "ɲ" => {
            return if v == "i" { "ni".into() } else { format!("ny{v}") };
        }
        "ɾ" => "r",
        "ɰ" => "w",
        other => other,
    };
    // や ゆ よ: the y is the onset itself, not a palatal after one (でかけよう was ka·ke·yyo·o)
    if palatal && !base.is_empty() { format!("{c}y{v}") } else { format!("{c}{v}") }
}
