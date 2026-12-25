//! 正音 키보드: 메신저 입력창의 글 → 그 글의 소리를 적은 글 (사용자 지정 2026-12-17 ~ 18,
//! DECISIONS_keyboard_2026-12-18.md). 키보드는 원문 뒤에 이 글을 붙인다 (`hat` → `hat ᄒᆞᅟᅢᇀ`).
//!
//! 노래 가사용 `lyrics_in` 은 글을 음절로 쪼개면서 띄어쓰기·문장부호·숫자를 버린다. 그래서 글을 조각(run)으로 나눠
//! 외국어 조각만 정키의 처리기로 읽고 그 조각 자리에 소리를 넣는다. 띄어쓰기·문장부호·숫자·한글은 그대로 둔다.
//!
//! 무엇으로 적나는 정키의 네 조각과 Tone 셀렉터를 따르되 키보드의 결정대로 (소리 없는 키보드라 표기만):
//! - 북쪽(⊙) 켬: 正音. 영어는 영국식.
//! - 북쪽 끔: 로마자 아닌 문자는 로마자 (한자 병음·윳핑·臺羅·한자+(IPA), 가나 헵번 = 정키 화면의 칸 그대로: 가나는 박마다
//!   (긴소리 koohii, 촉음 futte), 한자 낱말은 정키가 옆에 적는 읽기 (東京 tōkyō); 데바나가리 IAST, 아랍 문자
//!   ALA-LC; 모두 꺼져 있어도 아랍 문자는 읽는다), 로마자 글은 IPA (영어는 미국식, `/…/` 로 감싼다). 단 서쪽이나 남쪽이 켜졌으면
//!   (동+서 프랑스어 말고) 로마자 글은 그대로 (Hinglish·아랍식 영어에 IPA 는 뜻이 없다, 사용자 지정 2026-12-18).
//! - 언어는 글자로 가린다 (낱말마다 가리지 않고 글 전체로): 가나가 한 자라도 있으면 가나·한자는 일본어, 가나가
//!   없으면 한자는 셀렉터의 지역 말. 로마자는 동+서면 프랑스어, 터키어 글자(ğ ı ş İ)가 있으면 터키어, 폴란드어
//!   글자가 있거나 동쪽이 켜졌으면 폴란드어 (정키의 자동 인식), 그 밖에는 영어. 데바나가리는 서(+북 = 힌디어),
//!   아랍 문자는 북·남 대로.
//!
//! 띄어쓰기·문장부호로만 떨어진 로마자 낱말들은 한 번에 읽어 정키 가사 경로와 같이 낱말 사이의 소리 이음
//! (프랑스어 리에종 les‿amis) 이 난다 (사용자 지정 2026-12-18).

use super::Syllable;
use super::english::EnglishG2P;
use super::jeongeum::{MARK_AIN, MARK_ARAE, MARK_EU, MARK_FR, MARK_I, marks, set_han_tones, set_marks, han_tones};
use super::jeongeum_hu::JeongeumHungarian;
use super::jeongeum_kana::{KanaReader, is_kana, is_kanji, mark_ruby};
use super::jeongeum_pl::is_polish_signal;
use super::mandarin::MandarinLexicon;
use super::jeongeum_vi::{JeongeumViet, is_vietnamese_signal};
use super::syllables::{FrontEnd, Lang, lyrics_in, read_lyrics};
use std::cell::Cell;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static HU: Cell<bool> = const { Cell::new(false) };
    static FORCE: Cell<Option<Flag>> = const { Cell::new(None) };
}

/// 줄 맨 앞의 국기: 그 줄을 그 나라 말로 읽는다 (사용자 지정 2026-12-20: 글자만으로 언어를 알 수 없는 낱말, 예를 들어
/// 베트남어 전용 글자가 없는 베트남어 낱말 앞에 🇻🇳). 국기는 글에 그대로 남는다. 모르는 국기 (아직 지원하지 않는 🇬🇷 🇳🇱 …,
/// 잉글랜드 🏴 같은 깃발) 는 없는 것과 같다: 오류 없이 지금처럼 글자로 가린다.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Flag {
    /// 🇻🇳 베트남어
    Vi,
    /// 🇭🇺 헝가리어
    Hu,
    /// 🇵🇱 폴란드어
    Pl,
    /// 🇹🇷 터키어
    Tr,
    /// 🇫🇷 프랑스어
    Fr,
    /// 🇯🇵 일본어 (한자도 일본어로)
    Ja,
    /// 🇨🇳 중국어 (한자는 다이얼이 고른 말)
    Cn,
    /// 🇹🇼 민난어 (한자는 閩)
    Tw,
    /// 🇺🇸 미국 영어 (북쪽 켬이어도 미국식 正音)
    Us,
    /// 🇬🇧 영국 영어 (북쪽 끔이어도 영국식 IPA)
    Gb,
    /// 🇮🇳 힌디어 (데바나가리를 서쪽 없이도 힌디어로)
    In,
}

/// 줄 (앞 띄어쓰기는 건너뛴다) 이 지원하는 국기로 시작하면 그 국기
pub fn flag_of(line: &str) -> Option<Flag> {
    let mut c = line.trim_start().chars();
    let ri = |x: char| ('\u{1F1E6}'..='\u{1F1FF}').contains(&x).then(|| (b'A' + (x as u32 - 0x1F1E6) as u8) as char);
    let code = [ri(c.next()?)?, ri(c.next()?)?];
    Some(match code {
        ['V', 'N'] => Flag::Vi,
        ['H', 'U'] => Flag::Hu,
        ['P', 'L'] => Flag::Pl,
        ['T', 'R'] => Flag::Tr,
        ['F', 'R'] => Flag::Fr,
        ['J', 'P'] => Flag::Ja,
        ['C', 'N'] => Flag::Cn,
        ['T', 'W'] => Flag::Tw,
        ['U', 'S'] => Flag::Us,
        ['G', 'B'] => Flag::Gb,
        ['I', 'N'] => Flag::In,
        _ => return None,
    })
}

/// 지금 읽는 키보드 줄의 국기 (로마자 처리기를 고정한다: `lyrics_in` 이 본다)
pub fn forced() -> Option<Flag> {
    if ON.with(|c| c.get()) { FORCE.with(|c| c.get()) } else { None }
}
/// 지금 키보드의 글을 읽는 중인가: 가나 처리기가 한자의 正音 을 로마자 대신 남긴다 (jeongeum_kana.rs).
pub fn on() -> bool {
    ON.with(|c| c.get())
}
/// 글 전체가 헝가리어인가 (정키 jeongeum_hu.rs 의 자동 인식을 낱말 조각이 아니라 글 전체로): 한글·숫자로 떨어진 로마자
/// 조각 (Szép 날 napot 의 napot) 도 헝가리어로 읽는다. `lyrics_in` 이 본다.
pub fn hungarian() -> bool {
    ON.with(|c| c.get()) && HU.with(|c| c.get())
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Latin,
    Kana,
    Han,
    Deva,
    Arabic,
    Other,
}

/// 로마자: 라틴 기본·확장 (U+0250 앞) 과 라틴 확장 추가 (U+1E00–1EFF: 베트남어 성조 모음 ồ ạ 따위)
fn latin(c: char) -> bool {
    c.is_alphabetic() && ((c as u32) < 0x250 || ('\u{1E00}'..='\u{1EFF}').contains(&c))
}
fn deva(c: char) -> bool {
    ('\u{0900}'..='\u{097F}').contains(&c) || ('\u{A8E0}'..='\u{A8FF}').contains(&c)
}
fn arabic(c: char) -> bool {
    matches!(c as u32, 0x0600..=0x06FF | 0x0750..=0x077F | 0x08A0..=0x08FF | 0xFB50..=0xFDFF | 0xFE70..=0xFEFF)
        && !matches!(c, '،' | '؛' | '؟' | '٪')
}
/// 터키어에만 쓰는 글자 (사용자 지정 2026-12-18: 터키어는 자동 인식)
fn turkish(c: char) -> bool {
    matches!(c, 'ğ' | 'Ğ' | 'ı' | 'İ' | 'ş' | 'Ş')
}

fn kind(c: char, japanese: bool) -> Kind {
    if latin(c) {
        Kind::Latin
    } else if is_kana(c) || (japanese && is_kanji(c)) {
        Kind::Kana
    } else if is_kanji(c) {
        Kind::Han
    } else if deva(c) {
        Kind::Deva
    } else if arabic(c) {
        Kind::Arabic
    } else {
        Kind::Other
    }
}

/// 글을 조각으로: 로마자 낱말 (안의 ' - 포함), 가나(+한자) 조각, 한자 조각, 데바나가리·아랍 낱말, 나머지.
fn runs(text: &str, japanese: bool) -> Vec<(Kind, String)> {
    let s: Vec<char> = text.chars().collect();
    let mut out: Vec<(Kind, String)> = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let k = kind(s[i], japanese);
        let mut j = i + 1;
        while j < s.len() {
            let d = s[j];
            let same = kind(d, japanese) == k
                // 데바나가리·아랍 낱말 안의 결합 부호 (ZWJ·ZWNJ 등)
                || (matches!(k, Kind::Deva | Kind::Arabic) && matches!(d, '\u{200C}' | '\u{200D}'))
                || (k == Kind::Latin && matches!(d, '\'' | '’' | '-') && s.get(j + 1).is_some_and(|x| latin(*x)));
            if !same {
                break;
            }
            j += 1;
        }
        out.push((k, s[i..j].iter().collect()));
        i = j;
    }
    out
}

/// 로마자 낱말 사이에 와도 한 번에 읽을 조각: 띄어쓰기 (줄바꿈 말고) 와 문장부호만.
fn separator(s: &str) -> bool {
    s.chars().all(|c| (c.is_whitespace() && c != '\n' && c != '\r') || c.is_ascii_punctuation() || matches!(c, '«' | '»' | '…' | '’' | '‘' | '“' | '”' | '–' | '—' | '\u{a0}' | '\u{202f}'))
}

/// 음절들을 낱말마다 (`word_end` 로) 나눈다.
fn by_word(syls: Vec<Syllable>) -> Vec<Vec<Syllable>> {
    let mut out = Vec::new();
    let mut cur = Vec::new();
    for x in syls {
        let end = x.word_end;
        cur.push(x);
        if end {
            out.push(std::mem::take(&mut cur));
        }
    }
    if !cur.is_empty() {
        out.push(cur);
    }
    out
}

/// 정키가 읽은 낱말들을 로마자 조각 (`idx`) 에 맞춘다: 낱말마다 (첫 조각, 끝 조각) 의 `idx` 안 자리. 낱말의 철자 (음절
/// `text` 의 글자) 가 조각들의 글자와 차례로 맞아야 한다 (대소문자·' - 는 보지 않는다). 한 글자 조각은 낱말의 글자로 맞출
/// 수도, 철자에 없이 그 낱말에 붙은 것으로 넘길 수도 있다 (정키는 폴란드어 w z 를 뒤 낱말의 첫소리로 읽고 철자에는 적지
/// 않는다). 앞의 것으로 막히면 뒤의 것으로 다시 본다: `w Warszawie` 의 w 를 Warszawie 의 첫 글자로 맞추면 다음 조각이
/// 맞지 않아, 전에는 줄 전체를 낱말마다 따로 읽었고 홀로 선 w 가 로마자로 남았다 (2026-12-18). 안 맞으면 None.
fn align(words: &[Vec<Syllable>], idx: &[usize], pieces: &[(Kind, String)]) -> Option<Vec<(usize, usize)>> {
    let letters = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let want: Vec<String> = words.iter().map(|w| letters(&w.iter().map(|x| x.text.as_str()).collect::<String>())).collect();
    let have: Vec<String> = idx.iter().map(|i| letters(&pieces[*i].1)).collect();
    if want.iter().any(String::is_empty) {
        return None;
    }
    // 낱말 `w` 의 `got` 바이트까지 맞춘 채 조각 `k` 를 본다. `start`: 이 낱말의 첫 조각
    fn go(w: usize, k: usize, got: usize, start: usize, want: &[String], have: &[String], spans: &mut Vec<(usize, usize)>) -> bool {
        if w == want.len() {
            return k == have.len();
        }
        if got == want[w].len() {
            spans.push((start, k - 1));
            if go(w + 1, k, 0, k, want, have, spans) {
                return true;
            }
            spans.pop();
            return false;
        }
        let Some(r) = have.get(k) else { return false };
        (!r.is_empty() && want[w][got..].starts_with(r.as_str()) && go(w, k + 1, got + r.len(), start, want, have, spans))
            || (r.chars().count() == 1 && go(w, k + 1, got, start, want, have, spans))
    }
    let mut spans = Vec::new();
    go(0, 0, 0, 0, &want, &have, &mut spans).then_some(spans)
}

fn sung(syls: &[Syllable]) -> impl Iterator<Item = &Syllable> {
    syls.iter().filter(|x| x.melisma != Some(true))
}

/// 음절들의 IPA: 낱말 안 음절은 붙이고, 둘 이상 음절 낱말의 제1 강세 앞에 ˈ.
fn ipa(syls: &[Syllable]) -> Option<String> {
    let syls: Vec<&Syllable> = sung(syls).collect();
    if syls.is_empty() {
        return None;
    }
    let many = syls.len() > 1;
    let mut s = String::new();
    for x in &syls {
        if many && x.nucleus.stress == Some(1) {
            s.push('ˈ');
        }
        for seg in x.onset.iter().chain(std::iter::once(&x.nucleus)).chain(x.coda.iter()) {
            // 프랑스어 처리기의 소리 이름 (french.rs `sounds`) → IPA
            // 폴란드어 ɨˢ ɨᶴ 는 소리 합성의 혀끝 표시 (jeongeum_pl.rs): IPA 로는 ɨ
            let p = seg.ipa.replace("ɨˢ", "ɨ").replace("ɨᶴ", "ɨ").replace("ɵø\u{31e}", "ə").replace("ɒᶠ", "ɑ\u{303}").replace("ᶠⁿ", "\u{303}").replace('ᶠ', "");
            s.push_str(&p);
            // 헝가리어는 긴 소리 (장모음 í ó ő ú ű á é, 낱말 끝 겹자음) 가 뜻을 가른다: ː (정키 examples.tsv 의 IPA 처럼)
            if seg.length.is_some() && hungarian() {
                s.push('ː');
            }
        }
    }
    Some(s)
}

/// 한 조각의 소리: 正音 층 또는 로마자 층 (한자 낱자 사이는 띄어 쓴다: nǐ hǎo). 正音 은 받침에 넣는 짧은 꼴이 있으면
/// 그것 (터키어 sahne 쌓네·받침 r ퟝ: 키보드에는 박자가 없어 받침 수납 꼴 하나, 사용자 지정 2026-12-18).
fn layer(syls: &[Syllable], north: bool, sep: &str) -> Option<String> {
    layer_of(sung(syls), north, sep)
}

/// 가나의 로마자 층: 정키 화면이 칸마다 보이는 그대로, 긴소리의 둘째 박(コーヒー ko·o·hi·i)과 촉음(降って fu·t·te)의 칸도
/// 적는다. 이 칸들은 앞 음절을 끄는 음(melisma)이라 `layer` 가 버렸고 kohi·fute 가 됐다 (2026-12-18 정키와 대조하다 찾음).
fn kana_roman(syls: &[Syllable]) -> Option<String> {
    layer_of(syls.iter(), false, "")
}

fn layer_of<'a>(syls: impl Iterator<Item = &'a Syllable>, north: bool, sep: &str) -> Option<String> {
    let parts: Vec<String> = syls
        .filter_map(|x| if north { x.jeongeum_quick.clone().or_else(|| x.jeongeum.clone()) } else { x.roman.clone().or_else(|| Some(x.text.clone())) })
        .filter(|p| !p.is_empty())
        .collect();
    (!parts.is_empty()).then(|| parts.join(sep))
}

/// 프랑스어 正音 낱말의 두 끝 (`french_ends`): 옆 낱말과 붙여 적는지 정한다.
#[derive(Clone, Copy, Default)]
struct FrenchEnds {
    r_head: bool,
    took_r: bool,
    took_palatal: bool,
    vowel_end: bool,
}

/// 프랑스어 正音 낱말의 두 끝 (사전 IPA 의 소리로 본다): 첫소리가 r 하나 (+ 반모음) 이고 ㅎ + 초성 ㄹ 로 적혔는가 (rêve
/// ㅎ래ᇦ, roi ㅎ롸), 앞 낱말의 자음 + r 을 받아 초성이 ㅎ 이 되었는가 (quatre amis 까틀하미; 사용자 지정 2026-12-25), 앞 낱말의 k g 를 받아 끼 기 가 되었는가 (avec elle 아ᄫᅢ꺨; 같은 날), 끝 음절이 모음 (비모음 포함) 으로 끝나는가 (le 릐, mon 모ᇰ, 리에종으로 r 을 넘긴 premier 픟희먜).
fn french_ends(syls: &[Syllable]) -> FrenchEnds {
    let (first, last) = (sung(syls).next(), sung(syls).last());
    let r_head = first.is_some_and(|x| {
        let mut ons = x.onset.iter().map(|o| o.ipa.as_str()).filter(|k| !matches!(*k, "j" | "w" | "ɥ"));
        ons.next() == Some("ʁ") && ons.next().is_none() && x.jeongeum.as_deref().is_some_and(|j| j.starts_with('ㅎ'))
    });
    // -re 의 흐 는 모음이 아니다 (notre rêve ᄂᆟ틀흐 ㅎ래ㅸ: 사전의 끝 schwa 를 적지 않았다)
    let vowel_end = last.is_some_and(|x| x.coda.is_empty() && !x.jeongeum.as_deref().is_some_and(|j| j.ends_with('흐')));
    FrenchEnds { r_head, took_r: first.and_then(super::french_jeongeum::took_r).is_some(), took_palatal: first.is_some_and(super::french_jeongeum::took_palatal), vowel_end }
}

/// 입력창의 글 → 소리를 적은 글. `bits`: 네 조각 (jeongeum::MARK_I | MARK_EU | MARK_ARAE | MARK_AIN),
/// `region`: Tone 셀렉터 (jeongeum::HAN_TONES_*, 키보드에는 mute 가 없다). 바꿀 것이 없으면 원문 그대로.
/// 줄 맨 앞에 국기 (`flag_of`) 가 있으면 그 줄은 그 말로, 국기 없는 줄들은 지금처럼 함께 읽는다.
pub fn convert(text: &str, en: &EnglishG2P, zh: &MandarinLexicon, bits: u8, region: u8) -> String {
    if !text.split('\n').any(|l| flag_of(l).is_some()) {
        return convert_part(text, en, zh, bits, region, None);
    }
    let mut parts: Vec<(Option<Flag>, String)> = Vec::new();
    for line in text.split('\n') {
        let f = flag_of(line);
        match parts.last_mut() {
            Some((None, s)) if f.is_none() => {
                s.push('\n');
                s.push_str(line);
            }
            _ => parts.push((f, line.to_string())),
        }
    }
    parts.iter().map(|(f, s)| convert_part(s, en, zh, bits, region, *f)).collect::<Vec<_>>().join("\n")
}

fn convert_part(text: &str, en: &EnglishG2P, zh: &MandarinLexicon, bits: u8, region: u8, flag: Option<Flag>) -> String {
    let (was_marks, was_tones) = (marks(), han_tones());
    ON.with(|c| c.set(true));
    FORCE.with(|c| c.set(flag));
    // 로마자 말의 국기: 로마자 낱말은 모두 그 말 (다른 로마자 말의 자동 인식은 끈다)
    let latin_flag = matches!(flag, Some(Flag::Vi | Flag::Hu | Flag::Pl | Flag::Tr | Flag::Fr | Flag::Us | Flag::Gb));
    let north = bits & MARK_ARAE != 0;
    let french = if latin_flag { flag == Some(Flag::Fr) } else { bits & MARK_I != 0 && bits & MARK_EU != 0 };
    let japanese = match flag {
        Some(Flag::Ja) => true,
        Some(Flag::Cn | Flag::Tw) => false,
        _ => text.chars().any(is_kana),
    };
    let region = if flag == Some(Flag::Tw) { super::jeongeum::HAN_TONES_MINNAN } else { region };
    let tr = if latin_flag { flag == Some(Flag::Tr) } else { !french && text.chars().any(turkish) };
    // 폴란드어 글자(ą ć ę ł ń ś ź ż)가 한 자라도 있으면 글 전체의 로마자를 폴란드어로 (정키의 자동 인식을 낱말이 아니라 글 전체로)
    let polish = if latin_flag { flag == Some(Flag::Pl) } else { !french && !tr && text.chars().any(is_polish_signal) };
    let base = if french { (bits & !(MARK_I | MARK_EU)) | MARK_FR } else { bits };
    let latin_marks = if polish { base | MARK_I } else { base };
    // 🇺🇸 은 북쪽 켬이어도 미국 사전으로 읽어 미국식 正音 (탭 ㄹ: water 워러ᇫ), 🇬🇧 는 북쪽 끔이어도 영국 사전으로 읽어 영국식 IPA
    let latin_marks = match flag {
        Some(Flag::Us) => latin_marks & !MARK_ARAE,
        Some(Flag::Gb) => latin_marks | MARK_ARAE,
        _ => latin_marks,
    };
    // 🇮🇳: 데바나가리는 서쪽 조각이 꺼져 있어도 힌디어 (서+북 = 힌디어 正音, 북쪽 끔은 IAST)
    let deva_marks = if flag == Some(Flag::In) { base | MARK_EU } else { base };
    set_han_tones(region);
    let mut out = String::new();
    let mut latin_ipa: Vec<(usize, usize)> = Vec::new();
    let lang = if tr { Lang::Tr } else { Lang::En };
    let pieces = runs(text, japanese);
    let latin_as_is = !latin_flag && !north && !french && bits & (MARK_EU | MARK_AIN) != 0;
    // 베트남어 낱말 (정키 jeongeum_vi.rs 의 자동 인식: 베트남 글자가 든 낱말과 그 옆의 부호 없는 베트남어 음절). 북쪽 켬이면
    // 정키처럼 正音, 북쪽 끔이면 철자 그대로 (로마자 계열이라 로마자 층이 따로 없다: jeongeum_vi.rs 머리말)
    // 베트남어 글에 섞인 베트남어 아닌 로마자 낱말 (영어 But I just can't say) 은 쓴 그대로 둔다 (사용자 지정 2026-12-20:
    // README_vietnamese_jeongeum.md 의 앱용 to_jeongeum 처럼)
    let vi = match flag {
        Some(Flag::Vi) => Some(JeongeumViet::every(text)),
        _ if latin_flag || french || !text.chars().any(is_vietnamese_signal) => None,
        _ => Some(JeongeumViet::for_lyrics(text)),
    };
    // 헝가리어 (ő ű, 또는 한 낱말 안의 á é í ö ú ü + 겹글자 sz cs gy …; jeongeum_hu.rs): 글 전체의 로마자를 헝가리어로.
    // 북쪽 켬이면 正音, 끔이면 다른 로마자 글처럼 IPA. 정키처럼 섞인 영어 낱말도 헝가리어로 읽는다 (헝가리어 처리기는
    // 낱말마다 언어를 가리지 않는다)
    HU.with(|c| c.set(if latin_flag { flag == Some(Flag::Hu) } else { !french && !tr && JeongeumHungarian::for_lyrics(text).on }));
    // 띄어쓰기·문장부호로만 떨어진 로마자 낱말들은 한 번에 읽는다: 정키 가사 경로처럼 낱말 사이의 소리 이음
    // (프랑스어 리에종 les‿amis) 이 난다. 정키가 한 낱말로 읽은 조각들 (폴란드어 w dur ㅸ두ᄛᅳ: 홀로 선 전치사는 뒤
    // 낱말에 붙는다) 은 그 낱말 하나로 적는다. 철자가 맞지 않으면 낱말마다 따로 읽는다
    let mut words: Vec<Option<Vec<Syllable>>> = vec![None; pieces.len()];
    let mut absorbed = vec![false; pieces.len()];
    if !latin_as_is {
        let mut i = 0;
        while i < pieces.len() {
            if pieces[i].0 != Kind::Latin {
                i += 1;
                continue;
            }
            let mut idx = vec![i];
            let mut j = i;
            while j + 2 < pieces.len() && pieces[j + 1].0 == Kind::Other && separator(&pieces[j + 1].1) && pieces[j + 2].0 == Kind::Latin {
                j += 2;
                idx.push(j);
            }
            if idx.len() > 1 {
                let group: String = pieces[i..=j].iter().map(|p| p.1.as_str()).collect();
                set_marks(latin_marks);
                let split = by_word(lyrics_in(&group, en, zh, lang));
                if let Some(spans) = align(&split, &idx, &pieces) {
                    for (w, (a, b)) in split.into_iter().zip(spans) {
                        words[idx[a]] = Some(w);
                        absorbed[idx[a] + 1..=idx[b]].iter_mut().for_each(|x| *x = true);
                    }
                }
            }
            i = j + 1;
        }
    }
    // 프랑스어 正音: 낱말 경계나 리에종으로 모음 사이에 온 r (ㅎ + 초성 ㄹ) 은 띄어 쓰지 않고 앞 낱말에 붙여 적는다
    // (le rêve 릐ㅎ래ᇦ, premier amour 픟희먜ㅎ라무ᇶ; 사용자 지정 2026-12-22, HANDOFF_french_jeongeum_2026-12-22.md 4절).
    // 낱말 안의 모음 사이 r (Henri ᄋힺᇰㅎ리) 과 같은 꼴이 된다. 판정은 사전 IPA 로: 앞 낱말이 모음으로 끝나고, 사이에
    // 띄어쓰기뿐이고, 뒤 낱말이 r 로 시작할 때. 자음 뒤 (pour rien 뿌ᇶ ㅎ리야ᇰ), 문장부호·줄바꿈 뒤는 그대로 띄어 쓴다.
    // 정키 화면은 낱말 끝 표시가 곡조 맞추기에도 쓰여 붙이지 않는다: 키보드의 글에서만 한다.
    // 앞 낱말의 -re 를 받은 낱말도 붙인다 (quatre amis 까틀하미, arbre immense 아ᇶ블히…: 앞 낱말이 자음으로 끝나도).
    // `before`: 바로 앞에 적은 프랑스어 正音 낱말의 끝이 모음인가, `held`: 그 뒤에 온, 아직 적지 않은 띄어쓰기
    let mut before: Option<bool> = None;
    let mut held: Option<(String, bool)> = None;
    for (n, (kind, run)) in pieces.into_iter().enumerate() {
        if absorbed[n] {
            continue;
        }
        if let Some(vowel) = before
            && kind == Kind::Other
            && !run.is_empty() && run.chars().all(|c| c.is_whitespace() && c != '\n' && c != '\r') {
            held = Some((run, vowel));
            before = None;
            continue;
        }
        let mut ends = None;
        let read = |m: u8| {
            set_marks(m);
            lyrics_in(&run, en, zh, lang)
        };
        let said = match kind {
            Kind::Other => None,
            // 북쪽 끔 + 서쪽 또는 남쪽 켬 (프랑스어 아닌): 로마자는 Hinglish·아랍식 영어(Arabizi)일 테니 IPA 없이 그대로
            // (사용자 지정 2026-12-18)
            Kind::Latin if latin_as_is => None,
            Kind::Latin if vi.as_ref().is_some_and(|v| !north || !v.claims(&run)) => None,
            Kind::Latin => {
                let syls = words[n].take().unwrap_or_else(|| read(latin_marks));
                if north {
                    if french {
                        ends = Some(french_ends(&syls));
                    }
                    layer(&syls, true, "")
                } else {
                    let at = out.len();
                    let s = ipa(&syls);
                    if let Some(s) = &s {
                        latin_ipa.push((at, at + s.len()));
                    }
                    s
                }
            }
            Kind::Kana => {
                set_marks(base);
                let kana = KanaReader { north, japanese: true, lexicon: &zh.japanese };
                let syls = read_lyrics(&mark_ruby(&run), &[&kana]);
                if north { layer(&syls, true, "") } else { kana_roman(&syls) }
            }
            // 閩 (다이얼·🇹🇼) 은 正音 표기가 없어 북쪽을 켜도 사전 표기 (臺羅) 로 (사용자 지정 2026-12-20: 「민난어는 정음표기를
            // 지원할 계획이 애초에 없어」). 정키 화면은 북쪽 켬이면 한자를 그대로 보인다
            Kind::Han if region == super::jeongeum::HAN_TONES_MINNAN => layer(&read(base), false, " "),
            Kind::Han => layer(&read(base), north, if north { "" } else { " " }),
            Kind::Deva => layer(&read(deva_marks), north, ""),
            // 모두 꺼져 있어도 아랍 문자는 ALA-LC 로 (정키는 북·남이 다 꺼지면 읽지 않는다)
            Kind::Arabic => layer(&read(if north { base } else { base | MARK_AIN }), north, ""),
        };
        let ends = ends.filter(|_| said.is_some());
        if let Some((space, vowel)) = held.take()
            && !ends.is_some_and(|e| e.took_r || e.took_palatal || e.r_head && vowel)
        {
            out.push_str(&space);
        }
        out.push_str(said.as_deref().unwrap_or(&run));
        before = ends.map(|e| e.vowel_end);
    }
    if let Some((space, _)) = held {
        out.push_str(&space);
    }
    ON.with(|c| c.set(false));
    HU.with(|c| c.set(false));
    FORCE.with(|c| c.set(None));
    set_marks(was_marks);
    set_han_tones(was_tones);
    if latin_ipa.is_empty() {
        return out;
    }
    // 로마자 글의 IPA 는 이어진 것끼리 /…/ 로 감싼다: 사이에 띄어쓰기·쉼표만 있으면 한 묶음
    let mut wrapped = String::new();
    let mut k = 0;
    let mut last = 0;
    while k < latin_ipa.len() {
        let (a, mut b) = latin_ipa[k];
        let mut m = k + 1;
        while m < latin_ipa.len() && out[b..latin_ipa[m].0].chars().all(|c| c == ' ') {
            b = latin_ipa[m].1;
            m += 1;
        }
        wrapped.push_str(&out[last..a]);
        wrapped.push('/');
        wrapped.push_str(&out[a..b]);
        wrapped.push('/');
        last = b;
        k = m;
    }
    wrapped.push_str(&out[last..]);
    wrapped
}
