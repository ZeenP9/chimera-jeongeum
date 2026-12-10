//! 正音: Han characters read in Hakka (the Tone page's Select knob, 客家 Hakka; 사용자 지정
//! 2026-12-01: the 梅縣 table of 漢字音典, and the 臺灣四縣腔 table for the characters it lacks).
//!
//! - Readings come from a lexicon (`public/data/hakka.txt.gz`, tools/build-hakka.py): one reading
//!   a character, in the table's IPA with its tone class at the end (國 kuet7).
//! - A reading becomes the engine's sounds: [`hakka_syllable`]. An i or u before the main vowel is
//!   a glide after the initial (kuet [k w ɛ t], ŋiat [ŋ j a t]); the stop codas are unreleased;
//!   n̩ and m̩ alone are a short [ə] closing into the nasal. The sung timing is that of the
//!   Cantonese front end (`jeongeum_yue::sung_syllable`).
//! - The tones are sung as pitch bends, two semitones a level around the note: the table's values
//!   for 梅縣, 陰平 44 · 陽平 11 · 上 31 · 去 53 · 陰入 1 · 陽入 5. Tone-mute sings without them.
//! - The syllable is shown as its character: 正音 has no spelling for Hakka.
//! - A character neither table has is not read here (the caller reads it as 北京 does).

use super::jeongeum::chao_bends;
use super::jeongeum_yue::sung_syllable;
use super::{Bend, Syllable};

/// 梅縣's tone values, by the table's tone class.
fn tone_value(class: u32) -> Option<&'static str> {
    Some(match class {
        1 => "44",
        2 => "11",
        3 => "31",
        5 => "53",
        7 => "1",
        8 => "5",
        _ => return None,
    })
}

/// The tone bends of a reading ("kuet7"); a fall is sung whole wherever the syllable stands.
pub fn tone_bends(reading: &str) -> Vec<Bend> {
    reading.chars().last().and_then(|c| c.to_digit(10)).and_then(tone_value).map_or(vec![], |v| chao_bends(v, true))
}

/// In Latin letters (`Syllable::roman`, 사용자 지정 2026-12-10): the character with its reading after
/// it in the table's IPA, 國(kuet), as a Mandarin region's own sound is shown (念(niã), jeongeum_guan.rs).
/// The lexicon reads 梅縣 and borrows from 四縣, and no Hakka romanization in use covers both.
pub fn roman(c: char, reading: &str, _tones: bool) -> String {
    format!("{c}({})", reading.trim_end_matches(|d: char| d.is_ascii_digit()))
}

/// The initials, longest first: its sounds and, for a stop or an affricate, the aspiration.
const INITIALS: [(&str, &str, Option<bool>); 16] = [
    ("tsʰ", "ts", Some(true)),
    ("ts", "ts", Some(false)),
    ("pʰ", "p", Some(true)),
    ("tʰ", "t", Some(true)),
    ("kʰ", "k", Some(true)),
    ("p", "p", Some(false)),
    ("t", "t", Some(false)),
    ("k", "k", Some(false)),
    ("m", "m", None),
    ("n", "n", None),
    ("ŋ", "ŋ", None),
    ("l", "l", None),
    ("f", "f", None),
    ("v", "v", None),
    ("s", "s", None),
    ("h", "h", None),
];

/// One Meixian reading ("kuet7") → a sung syllable shown as `text`; None when it isn't one.
pub fn hakka_syllable(reading: &str, text: &str) -> Option<Syllable> {
    let body = reading.trim_end_matches(|c: char| c.is_ascii_digit());
    if body.is_empty() || body.len() == reading.len() {
        return None;
    }
    // the syllabic nasals (魚 n̩2, 唔 m̩2): a short [ə] closing into the nasal, as Cantonese's
    if let Some(nasal) = match body {
        "n\u{329}" | "ŋ\u{329}" | "ŋ\u{30d}" => Some("ŋ"),
        "m\u{329}" => Some("m"),
        _ => None,
    } {
        return Some(Syllable { text: text.to_string(), nucleus: super::Segment::new("ə"), coda: vec![super::Segment::new(nasal)], ..Default::default() });
    }
    let (ini, rest) = match INITIALS.iter().find(|(s, ..)| body.starts_with(s)) {
        Some(&(s, sound, asp)) => (Some((sound, asp)), &body[s.len()..]),
        None => (None, body),
    };
    // the coda: a nasal or an unreleased stop
    let (rest, coda) = match rest.chars().last()? {
        'm' => (&rest[..rest.len() - 1], "m"),
        'n' => (&rest[..rest.len() - 1], "n"),
        'ŋ' => (&rest[..rest.len() - 'ŋ'.len_utf8()], "ŋ"),
        'p' => (&rest[..rest.len() - 1], "p"),
        't' => (&rest[..rest.len() - 1], "t"),
        'k' => (&rest[..rest.len() - 1], "k"),
        _ => (rest, ""),
    };
    // a glide, then the vowel (and its off-glide)
    let vowel = |v: &str| -> Option<&'static str> {
        Some(match v {
            "a" => "a",
            "e" => "ɛ",
            "i" => "i",
            "o" => "ɔ",
            "u" => "u",
            "ə" => "ə",
            "ɿ" => "ɿ",
            "ai" => "aɪ",
            "au" => "aʊ",
            "oi" => "ɔɪ",
            "eu" => "ɛʊ",
            "iu" => "iu",
            "ui" => "ui",
            _ => return None,
        })
    };
    let (glide, nucleus) = match vowel(rest) {
        // iu and ui are a vowel and its off-glide when nothing follows them, a glide and a vowel before a coda (iuŋ, iuk, iun, iut)
        Some(v) if coda.is_empty() || !matches!(rest, "iu" | "ui") => (None, v),
        _ => {
            let (g, v) = match rest.chars().next()? {
                'i' => ("j", &rest[1..]),
                'u' => ("w", &rest[1..]),
                _ => return None,
            };
            (Some(g), vowel(v)?)
        }
    };
    if !coda.is_empty() && !matches!(nucleus, "a" | "ɛ" | "i" | "ɔ" | "u" | "ə" | "ɿ") {
        return None;
    }
    let sounds: Vec<&str> = ini.iter().map(|&(s, _)| s).chain(glide).collect();
    let initial = (!sounds.is_empty()).then(|| (&sounds[..], ini.and_then(|(_, a)| a)));
    // a glide with no consonant before it (夜 ia5, 王 uoŋ2... ) is the initial itself: no glottal catch
    Some(sung_syllable(text, initial, nucleus, coda))
}
