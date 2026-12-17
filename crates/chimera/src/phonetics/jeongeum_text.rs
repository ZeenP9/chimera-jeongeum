//! 正音 키보드: 메신저 입력창의 글 → 원문 조각마다 그 소리의 正音 (사용자 지정 2026-12-17).
//!
//! 노래 가사용 `lyrics_in` 은 글을 음절로 쪼개면서 띄어쓰기·문장부호·숫자를 버린다. 키보드는 입력창 글을 그대로 두고
//! 외국어 낱말 옆에 正音 만 붙여야 하므로, 글을 조각(run)으로 나눠 외국어 조각만 읽고 나머지는 손대지 않는다.
//!
//! - 로마자 낱말: 영어 또는 프랑스어 (키보드가 받는 언어는 이 셋뿐, 사용자 지정 2026-12-17). 한글·가나·한자가
//!   끼지 않고 . ! ? 줄바꿈으로 끊기지 않은 로마자 낱말들(한 문장)을 함께 가른다: 악센트 글자가 있거나, 프랑스어 사전에만 있는 낱말이
//!   영어 사전에만 있는 낱말보다 많으면 그 문장은 프랑스어 (je t'aime 의 je 처럼 영어 사전에도 있는 낱말이 혼자
//!   영어로 읽히지 않게). 그 밖에는 영어 (양쪽에 다 있는 table message croissant 만 있으면 영어).
//!   영어는 ⊙ 를 켠 정키처럼 영국식 사전 (Britfone) 먼저.
//! - 가나·한자 조각: 일본어. 가나 없이 한자만 있어도 일본어로 읽는다 (중국어는 키보드에서 뺐다). 한자는 사전 독음의 正音.
//! - 한글, 숫자, 기호, 띄어쓰기: 그대로.
//!
//! 낱말마다 따로 읽으므로 프랑스어 리에종 같은 낱말 사이의 소리 이음은 없다.

use super::english::EnglishG2P;
use super::jeongeum::{MARK_ARAE, MARK_FR, marks, set_marks};
use super::jeongeum_kana::{KanaReader, is_kana, is_kanji, mark_ruby};
use super::mandarin::MandarinLexicon;
use super::syllables::{Lang, lyrics_in, read_lyrics};
use serde::Serialize;
use std::cell::Cell;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
}
/// 지금 키보드의 글을 읽는 중인가: 가나 처리기가 한자의 正音 을 로마자 대신 남긴다 (jeongeum_kana.rs).
pub fn on() -> bool {
    ON.with(|c| c.get())
}

/// 원문 한 조각과, 외국어 조각이면 그 正音.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Piece {
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jeongeum: Option<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Latin,
    Japanese,
    Other,
}

fn latin(c: char) -> bool {
    c.is_alphabetic() && (c as u32) < 0x250
}
fn japanese(c: char) -> bool {
    is_kana(c) || is_kanji(c)
}
/// 프랑스어에만 쓰는 악센트 글자 (영어 사전 낱말에는 없다)
fn french_mark(c: char) -> bool {
    matches!(c.to_lowercase().next().unwrap_or(c), 'à' | 'â' | 'ç' | 'é' | 'è' | 'ê' | 'ë' | 'î' | 'ï' | 'ô' | 'ù' | 'û' | 'ü' | 'ÿ' | 'œ' | 'æ')
}

/// 글을 조각으로: 로마자 낱말 (안의 ' - 포함), 가나·한자 조각, 나머지 한 글자씩 이어 붙인 것.
fn runs(text: &str) -> Vec<(Kind, String)> {
    let s: Vec<char> = text.chars().collect();
    let mut out: Vec<(Kind, String)> = Vec::new();
    let mut i = 0;
    while i < s.len() {
        let c = s[i];
        let kind = if latin(c) {
            Kind::Latin
        } else if japanese(c) {
            Kind::Japanese
        } else {
            Kind::Other
        };
        let mut j = i + 1;
        while j < s.len() {
            let d = s[j];
            let keep = match kind {
                Kind::Latin => latin(d) || (matches!(d, '\'' | '’' | '-') && s.get(j + 1).is_some_and(|x| latin(*x))),
                Kind::Japanese => japanese(d),
                Kind::Other => !latin(d) && !japanese(d),
            };
            if !keep {
                break;
            }
            j += 1;
        }
        out.push((kind, s[i..j].iter().collect()));
        i = j;
    }
    out
}

fn spelt(syls: &[super::Syllable]) -> Option<String> {
    let s: String = syls.iter().filter(|x| x.melisma != Some(true)).filter_map(|x| x.jeongeum.as_deref()).collect();
    (!s.is_empty()).then_some(s)
}

/// 낱말 하나가 어느 쪽 사전에만 있나: 프랑스어만 1, 영어만 -1, 둘 다·둘 다 아님 0. 악센트 글자는 프랑스어로 친다.
fn leaning(word: &str, en: &EnglishG2P, zh: &MandarinLexicon) -> i32 {
    if word.chars().any(french_mark) {
        return 1;
    }
    let lower = word.to_lowercase().replace('’', "'");
    // c' d' j' l' m' n' qu' s' t' 로 줄어든 낱말 (c'est l'amour) 은 프랑스어에만 있다
    if let Some((h, t)) = lower.split_once('\'')
        && ["c", "d", "j", "l", "m", "n", "qu", "s", "t"].contains(&h)
        && !t.is_empty()
    {
        return 1;
    }
    let (f, e) = (zh.french.knows(&lower), en.knows(&lower));
    match (f, e) {
        (true, false) => 1,
        (false, true) => -1,
        _ => 0,
    }
}

/// 이어진 로마자 낱말들(한 문장)을 프랑스어로 읽을까: 악센트가 있거나, 프랑스어에만 있는 낱말이 더 많으면.
pub fn is_french(words: &[&str], en: &EnglishG2P, zh: &MandarinLexicon) -> bool {
    words.iter().any(|w| w.chars().any(french_mark)) || words.iter().map(|w| leaning(w, en, zh)).sum::<i32>() > 0
}

/// 입력창의 글 → 조각들. 이어 붙이면 원문 그대로다.
pub fn annotate(text: &str, en: &EnglishG2P, zh: &MandarinLexicon) -> Vec<Piece> {
    let was_marks = marks();
    ON.with(|c| c.set(true));
    let runs = runs(text);
    // 로마자 낱말마다 그 문장이 프랑스어인가: 한글·가나·한자 조각과 . ! ? 줄바꿈이 문장을 끊는다 (띄어쓰기·쉼표·숫자는 안 끊음)
    let mut french = vec![false; runs.len()];
    let mut i = 0;
    while i < runs.len() {
        if runs[i].0 != Kind::Latin {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < runs.len() && (runs[j].0 == Kind::Latin || (runs[j].0 == Kind::Other && !runs[j].1.chars().any(|c| c.is_alphabetic() || matches!(c, '.' | '!' | '?' | '\n' | '。' | '！' | '？')))) {
            j += 1;
        }
        let words: Vec<&str> = runs[i..j].iter().filter(|r| r.0 == Kind::Latin).map(|r| r.1.as_str()).collect();
        let fr = is_french(&words, en, zh);
        for f in &mut french[i..j] {
            *f = fr;
        }
        i = j;
    }
    let out = runs
        .into_iter()
        .zip(french)
        .map(|((kind, run), fr)| {
            let jeongeum = match kind {
                Kind::Other => None,
                Kind::Latin => {
                    set_marks(MARK_ARAE | if fr { MARK_FR } else { 0 });
                    spelt(&lyrics_in(&run, en, zh, Lang::En))
                }
                Kind::Japanese => {
                    set_marks(MARK_ARAE);
                    let kana = KanaReader { north: true, japanese: true, lexicon: &zh.japanese };
                    spelt(&read_lyrics(&mark_ruby(&run), &[&kana]))
                }
            };
            Piece { text: run, jeongeum }
        })
        .collect();
    ON.with(|c| c.set(false));
    set_marks(was_marks);
    out
}
