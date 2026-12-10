//! 正音: Han characters read in Southern Min (the Tone page's Select knob, 閩 Min-Nan; 사용자 지정
//! 2026-12-01: 문독(文讀)만, 漢字音典의 臺北 표를 바탕으로).
//!
//! - Readings come from a lexicon (`public/data/minnan.txt.gz`, tools/build-minnan.py): one reading
//!   a character, its literary one, in the table's IPA with its tone class at the end (國 kok7).
//! - A reading becomes the engine's sounds: [`min_syllable`]. An i or u before the main vowel is a
//!   glide after the initial (ɡuat [g w a t], tʰien [t j ɛ n]); o before a coda is [ɔ] (kok, toŋ);
//!   the stop codas -p -t -k and the glottal stop are unreleased; a nasal vowel (五 ɡɔ̃) is said
//!   with the velum lowered; a syllabic nasal is a short [ə] closing into it. The sung timing is
//!   that of the Cantonese front end (`jeongeum_yue::sung_syllable`).
//! - The tones are sung as pitch bends, two semitones a level around the note: the table's values
//!   for 臺北, 陰平 44 · 陽平 24 · 上 53 · 陰去 11 · 陽去 33 · 陰入 32 · 陽入 4.
//! - Tone sandhi (2차, 사용자 지정 2026-12-01): only the last character of a run of Han characters
//!   keeps its own tone; each one before it is sung with its sandhi tone ([`sandhi`]). A space or a
//!   punctuation mark ends the run, so that is how a line is cut into its tone groups (which in
//!   speech follow the grammar: not worked out here). Tone-mute sings without tones.
//! - The syllable is shown as its character: 正音 has no spelling for Southern Min.
//! - A character the tables lack is not read here (the caller reads it as 北京 does).

use super::jeongeum::chao_bends;
use super::jeongeum_yue::sung_syllable;
use super::{Bend, Syllable};

/// 臺北's tone values, by the table's tone class (陽上 4 is 陽去 6 in the lexicon).
fn tone_value(class: u32) -> Option<&'static str> {
    Some(match class {
        1 => "44",
        2 => "24",
        3 => "53",
        5 => "11",
        6 => "33",
        7 => "32",
        8 => "4",
        _ => return None,
    })
}

/// The tone bends of a reading ("kok7"); a fall is sung whole wherever the syllable stands.
pub fn tone_bends(reading: &str) -> Vec<Bend> {
    reading.chars().last().and_then(|c| c.to_digit(10)).and_then(tone_value).map_or(vec![], |v| chao_bends(v, true))
}

/// A reading as it is said before another syllable of its tone group: its sandhi tone, as another
/// class of the same table. 陰平 → 陽去 (44 → 33), 上 → 陰平 (53 → 44), 陰去 → 上 (11 → 53),
/// 陽去 → 陰去 (33 → 11); 陽平 → 陰去 (24 → 11) as in the north of Taiwan, whose kind of Southern
/// Min the 臺北 table is (人 lin, not dzin; the south says 陽去 33 there). The checked tones change
/// places, 陰入 → 陽入 and 陽入 → 陰入 (kok7 → kok8), and one ending in the glottal stop loses it
/// and is sung long: 陰入 → 上, 陽入 → 陰去 (hoʔ7 → ho3).
pub fn sandhi(reading: &str) -> String {
    let body = reading.trim_end_matches(|c: char| c.is_ascii_digit());
    let glottal = body.ends_with('ʔ');
    let class = match (&reading[body.len()..], glottal) {
        ("1", _) => "6",
        ("2", _) => "5",
        ("3", _) => "1",
        ("5", _) => "3",
        ("6", _) => "5",
        ("7", false) => "8",
        ("7", true) => "3",
        ("8", false) => "7",
        ("8", true) => "5",
        _ => return reading.to_string(),
    };
    format!("{}{class}", body.trim_end_matches('ʔ'))
}

/// In Latin letters (`Syllable::roman`, 사용자 지정 2026-12-10): Tâi-lô with tone numbers (roman.rs
/// `tailo`); the character itself for a reading Tâi-lô has no spelling for.
pub fn roman(c: char, reading: &str, tones: bool) -> String {
    super::roman::tailo(reading, tones).unwrap_or_else(|| c.to_string())
}

/// The initials, longest first: its sound and, for a voiceless stop or affricate, the aspiration.
const INITIALS: [(&str, &str, Option<bool>); 18] = [
    ("tsʰ", "ts", Some(true)),
    ("ts", "ts", Some(false)),
    ("dz", "dz", None),
    ("pʰ", "p", Some(true)),
    ("tʰ", "t", Some(true)),
    ("kʰ", "k", Some(true)),
    ("p", "p", Some(false)),
    ("t", "t", Some(false)),
    ("k", "k", Some(false)),
    ("b", "b", None),
    ("ɡ", "g", None),
    ("m", "m", None),
    ("n", "n", None),
    ("ŋ", "ŋ", None),
    ("l", "l", None),
    ("s", "s", None),
    ("h", "h", None),
    ("z", "z", None),
];

/// One reading ("kok7") → a sung syllable shown as `text`; None when it isn't one.
pub fn min_syllable(reading: &str, text: &str) -> Option<Syllable> {
    let body = reading.trim_end_matches(|c: char| c.is_ascii_digit());
    if body.is_empty() || body.len() == reading.len() {
        return None;
    }
    // a nasal vowel's tilde and a syllabic nasal's stroke are marks on a letter: taken off here
    // (the tilde comes as its own mark on ɔ ɛ, and in one letter with a i u e)
    let plain = |c: char| match c {
        'ã' => 'a',
        'ĩ' => 'i',
        'ũ' => 'u',
        'ẽ' => 'e',
        'õ' => 'o',
        c => c,
    };
    let nasalized = body.chars().any(|c| c == '\u{303}' || plain(c) != c);
    let syllabic = body.contains('\u{30d}') || body.contains('\u{329}');
    let body: String = body.chars().filter(|c| !matches!(c, '\u{303}' | '\u{30d}' | '\u{329}')).map(plain).collect();
    let (ini, rest) = match INITIALS.iter().find(|(s, ..)| body.starts_with(s)) {
        Some(&(s, sound, asp)) => (Some((sound, asp)), &body[s.len()..]),
        None => (None, &body[..]),
    };
    // (蹭 tsʰŋʔ is written without the stroke: a nasal with no vowel is syllabic all the same)
    if syllabic || matches!(rest.trim_end_matches('ʔ'), "ŋ" | "m") {
        // 黃 ŋ̍, 伓 m̩, 囥 kʰŋ̍: a short [ə] closing into the nasal (which the initial is, when it stands alone)
        let (ini, nasal) = match (ini, rest.trim_end_matches('ʔ')) {
            (Some((n @ ("m" | "ŋ"), _)), "") => (None, n),
            (i, "ŋ") => (i, "ŋ"),
            (i, "m") => (i, "m"),
            _ => return None,
        };
        let sounds: Vec<&str> = ini.iter().map(|&(s, _)| s).collect();
        return Some(sung_syllable(text, (!sounds.is_empty()).then(|| (&sounds[..], ini.and_then(|(_, a)| a))), "ə", nasal));
    }
    // the coda: a nasal, an unreleased stop or the glottal stop
    let (rest, coda) = match rest.chars().last()? {
        c @ ('m' | 'n' | 'p' | 't' | 'k') => (&rest[..rest.len() - 1], match c {
            'm' => "m",
            'n' => "n",
            'p' => "p",
            't' => "t",
            _ => "k",
        }),
        'ŋ' => (&rest[..rest.len() - 'ŋ'.len_utf8()], "ŋ"),
        'ʔ' => (&rest[..rest.len() - 'ʔ'.len_utf8()], "ʔ"),
        _ => (rest, ""),
    };
    // a glide, then the vowel (and its off-glide)
    let vowel = |v: &str| -> Option<&'static str> {
        Some(match v {
            "a" => "a",
            // open between the i glide and -n -t (天 tʰien, 切 tsʰiet)
            "e" if matches!(coda, "n" | "t") => "ɛ",
            "e" => "e",
            "ɛ" => "ɛ",
            "i" => "i",
            // 臺北's o is close before nothing (多 to) and open before a coda (國 kok, 東 toŋ)
            "o" if matches!(coda, "" | "ʔ") => "o",
            "o" | "ɔ" => "ɔ",
            "u" => "u",
            "ɯ" => "ɯ",
            "ə" => "ə",
            "ai" => "aɪ",
            "au" => "aʊ",
            "iu" => "iu",
            "ui" => "ui",
            _ => return None,
        })
    };
    let (glide, nucleus) = match vowel(rest) {
        Some(v) => (None, v),
        None => {
            let (g, v) = match rest.chars().next()? {
                'i' => ("j", &rest[1..]),
                'u' => ("w", &rest[1..]),
                _ => return None,
            };
            (Some(g), vowel(v)?)
        }
    };
    // a vowel with an off-glide closes into nothing but the glottal stop (鞄 pʰauʔ)
    if !matches!(coda, "" | "ʔ") && matches!(nucleus, "aɪ" | "aʊ" | "iu" | "ui") {
        return None;
    }
    let sounds: Vec<&str> = ini.iter().map(|&(s, _)| s).chain(glide).collect();
    let initial = (!sounds.is_empty()).then(|| (&sounds[..], ini.and_then(|(_, a)| a)));
    let mut s = sung_syllable(text, initial, nucleus, coda);
    if nasalized {
        s.nucleus.nasalized = Some(true);
    }
    Some(s)
}
