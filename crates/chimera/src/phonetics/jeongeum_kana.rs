//! 일본어 가나 → 正音 (《正音으로 듣고쓰다》 243–246쪽, hun-min.com/?p=1335 「雪の華」 표기).
//!
//! 가나 한 박(모라)이 노래 한 음절이다. 음절 글자는 책의 正音 표기로 보이고, 소리는 일본어 음가로 낸다
//! (책의 일본어 표기 ᄀힹ ᄃힹ ᄉᆜ 츻 은 正音 글자를 그대로 읽는 규칙 — ᄀ+ㅡ결합 = 목젖음 등 — 과 다른 뜻으로
//! 쓰였으므로, 正音 처리기에 넘기지 않고 여기서 바로 음가를 매긴다).
//!
//! 표기 규칙 (책):
//! - 청음 k t p ch 는 단어 첫머리 ㅋ ㅌ ㅍ ㅊ, 그 밖 ㄲ ㄸ ㅃ ㅉ (카·까, 타·따; 일본어 귀에는 같은 소리).
//! - 탁음: が행·だ행은 책의 표기대로 붙은 ㅡ결합 모음 (ㅡ = 유성 표지): ᄀힹ 긔 ᄀᆕ ᄀힻ ᄀힼ / ᄃힹ ᄃힻ ᄃힼ.
//!   (2026-11-22 에는 ᄀ+붙은 결합모음이 목젖음이라 ㅡ 를 떼어 썼으나, 2026-11-24 에 사용자 지정으로 맞바꿨다:
//!   붙은 ᄀힹ = [ga], 떨어진 그ㅏ = [ɢa].)
//!   ぐ 는 ᄀᆕ, ぢ 지, づ ᅀᅴ, ざ행 ᅀᅡ 지 ᅀᅴ ᅀᅦ ᅀᅩ, ば행 바 비 ᄇᆕ 베 보.
//! - う단은 ㅜ 대신 ᅟᆕ [ʉ] (ᄏᆕ ᄉᆕ ᄂᆕ ᄆᆕ ᄅᆕ ᄒᆕ ᄇᆕ ᄑᆕ, う 단독 ᄋᆕ); し ᄉᆜ, つ 츻 (ᄎᆕᇹ 의 줄인 꼴).
//! - 촉음 っ = 받침 ㆆ [ʔ] (나ᅙᅡ떼 처럼 다음 음절 첫소리로 적은 곳도 있지만 받침으로 통일), 발음 ん = 받침 ㄶ [ɴ].
//! - 장음 ー 와 おう 의 う 는 모음을 한 박 더 (호도오).
//! 소리: a i ʉ e̞ o̞, 청음은 첫머리만 가볍게 기식, 탁음은 유성 g d b z dʑ, し ɕ ち tɕ つ ts ひ ç ふ ɸ.
//! 아직: 조사 は·へ 를 wa·e 로 읽는 일(형태소 분석이 필요), 문장 속 한자의 일본어 독음(사전이 필요).
//!
//! 로마자 층 (`Syllable::roman`, 사용자 지정 2026-12-10): 박마다 헵번식 로마자 (`hepburn`). 북쪽 조각이 꺼지고 다른
//! 조각이 켜지면 화면이 이 층을 보인다 (roman.rs). 소리를 적는다: し shi, ち chi, つ tsu, ふ fu, じ·ぢ ji, ず·づ zu,
//! を o, 요음 kya sha cha ja. 촉음은 뒤 자음의 첫 글자를 앞 박 끝에 (きって kit·te, まっちゃ mat·cha), ん 은 앞 박
//! 끝에 n. 장음(ー, おう 의 う)은 제 박이 모음 한 글자다 (とう to·o): 박마다 칸이 하나라 ō 한 글자로 묶지 않는다.
//!
//! 가나 사이의 한자 (`JeongeumKanji`, 사용자 지정 2026-12-10): 일본어 독음 사전이 아직 없다. 건너뛰어 화면에서
//! 사라지게 하지 않고, 글자마다 소리 없는 제 칸을 주어 음표 하나를 차지하게 하고 한자를 그대로 보인다.

use super::syllables::FrontEnd;
use super::{Segment, Syllable};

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

fn small_y(c: char) -> Option<char> {
    match c {
        'ゃ' => Some('a'),
        'ゅ' => Some('u'),
        'ょ' => Some('o'),
        _ => None,
    }
}

/// 한 박의 正音 표기 (초성 + 중성 블록). `first`: 단어 첫머리 (청음 ㅋㅌㅍㅊ / 그 밖 ㄲㄸㅃㅉ).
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
        let cs: Vec<char> = run.chars().map(hira).collect();
        let mut out: Vec<Syllable> = Vec::new();
        // 장음 ー 와 おう 의 う 가 이어 낼 앞 모음
        let mut last_vowel: Option<char> = None;
        // 촉음을 받침으로 받은 음절: 뒤 박의 자음 글자를 로마자 끝에 받는다
        let mut geminate: Option<usize> = None;
        let mut i = 0;
        while i < cs.len() {
            let c = cs[i];
            // 촉음 っ: 앞 음절의 받침 ㆆ [ʔ]
            if c == 'っ' {
                if let Some(prev) = out.last_mut() {
                    prev.text.push('ᇹ');
                    prev.coda.push(Segment::new("ʔ"));
                    geminate = Some(out.len() - 1);
                }
                i += 1;
                continue;
            }
            // 발음 ん: 앞 음절의 받침 ㄶ [ɴ] (홀로면 ᅙᆞᆭ 처럼 한 박)
            if c == 'ん' {
                if let Some(prev) = out.last_mut() {
                    // つん 은 츻 의 받침 ㅎ 에 ㄴ 을 얹어 츠ᇵ (책: tsundere 츠ᇵ데레)
                    if prev.text == "츻" {
                        prev.text = "츠ᇵ".into();
                    } else {
                        prev.text.push('ᆭ');
                    }
                    prev.coda.push(Segment::new("ɴ"));
                    if let Some(r) = prev.roman.as_mut() {
                        r.push('n');
                    }
                } else {
                    out.push(Syllable { text: "ᅙᆞᆭ".into(), roman: Some("n".into()), nucleus: Segment::new("ɴ"), ..Default::default() });
                }
                i += 1;
                continue;
            }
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
            let first = out.is_empty();
            let (onset, nucleus) = sound(&m, first);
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
            out.push(Syllable { text: spell(&m, first), roman: Some(latin), onset, nucleus: Segment::new(nucleus), ..Default::default() });
            last_vowel = Some(m.vowel);
            i += 1;
        }
        out
    }
}

/// 가나가 섞인 가사 속의 한자 (사용자 지정 2026-12-10). 일본어 독음 사전이 아직 없으므로 글자마다 소리 없는 음절
/// 하나를 낸다: 음표 하나를 차지하고 (`sing::silent`: 그 음표 동안 목소리가 쉰다), 화면의 세 층(원문·로마자·正音)
/// 모두 한자를 그대로 보인다. 건너뛰면 한자가 화면에서도 사라지고 뒤 가사가 앞 음표로 당겨진다.
///
/// 독음 사전이 생기면 고칠 곳은 [`kanji_reading`] 하나다: 읽을 수 있는 한자 묶음에 음절을 돌려주면 그 음절이
/// 소리 없는 칸을 대신한다.
pub struct JeongeumKanji {
    /// 가사에 가나가 있다: 그 가사의 한자는 일본어의 한자다
    pub japanese: bool,
}

impl JeongeumKanji {
    pub fn for_lyrics(text: &str) -> JeongeumKanji {
        JeongeumKanji { japanese: text.chars().any(is_kana) }
    }
}

/// 한자 묶음의 일본어 독음 (가나 처리기의 음절로). 사전이 없는 지금은 언제나 None.
fn kanji_reading(_run: &str) -> Option<Vec<Syllable>> {
    None
}

impl FrontEnd for JeongeumKanji {
    fn starts(&self, c: char) -> bool {
        self.japanese && super::mandarin::is_han(c)
    }
    fn word(&self, run: &str) -> Vec<Syllable> {
        if let Some(read) = kanji_reading(run) {
            return read;
        }
        // 소리 없는 음절: 모음이 비어 있다
        run.chars().map(|c| Syllable { text: c.to_string(), ..Default::default() }).collect()
    }
}

/// 가나를 正音 스위치의 북쪽 조각(⊙)대로 읽는다 (사용자 지정 2026-12-12).
///
/// - ⊙ 켜짐: 이 파일의 [`JeongeumKana`] — 책의 正音 표기와 그 소리.
/// - ⊙ 꺼짐: 원본 키메라의 일본어 처리기 [`super::japanese::Japanese`] (Sayo, upstream #99) — 소리도 원본 그대로라
///   스위치가 모두 꺼지면 원본 키메라와 같다. ん 과 っ 는 원본대로 제 음표를 갖는다. 다른 조각이 켜져 로마자 층을
///   보일 때를 위해 원본 음절마다 헵번식 로마자를 소리에서 적어 붙인다 ([`roman_of`]).
pub struct KanaReader {
    pub north: bool,
}

impl KanaReader {
    pub fn for_marks() -> KanaReader {
        use super::jeongeum::{MARK_ARAE, mark};
        KanaReader { north: mark(MARK_ARAE) }
    }
}

impl FrontEnd for KanaReader {
    fn writes_jeongeum(&self) -> bool {
        self.north
    }
    fn starts(&self, c: char) -> bool {
        if self.north { JeongeumKana.starts(c) } else { super::japanese::Japanese.starts(c) }
    }
    fn continues(&self, c: char) -> bool {
        if self.north { JeongeumKana.continues(c) } else { super::japanese::Japanese.continues(c) }
    }
    fn word(&self, run: &str) -> Vec<Syllable> {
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
    if palatal && !c.is_empty() { format!("{c}y{v}") } else { format!("{c}{v}") }
}
