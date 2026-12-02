//! 正音: Han characters read with a Mandarin region's own sounds (the Tone page's Select knob: 西南
//! 成都, 中原 西安, 東北 哈爾濱; 사용자 지정 2026-12-01: 성조뿐 아니라 독음도 그 지역 것으로).
//!
//! - Readings come from a lexicon a region (`public/data/guan-*.txt.gz`, tools/build-guanhua.py): a
//!   character's readings there in 漢字音典's IPA, each with its tone class at the end (山 saⁿ1,
//!   長 tʂʰaŋ2/tʂaŋ3).
//! - Which reading: 北京's lexicon still reads the phrase (it knows 银行 from 行走), and the region's
//!   reading nearest to that one is taken: [`nearest`].
//! - A reading becomes the engine's sounds: [`guan_syllable`], spelled as the Mandarin front end
//!   spells the same rhyme (so 東北's 山 ʂan is 北京's 山, sound for sound), with what 北京 doesn't
//!   have added: the initials ŋ v z ȵ pf, the rhymes of 成都's old checked-tone characters (國 kue,
//!   學 ɕio, 白 pe), 西安's nasal vowels (山 sã: the vowel with the velum lowered and no -n).
//! - The tone is the region's tone class and value, as before (jeongeum.rs `apply_tone`); a
//!   syllable whose sounds are 北京's own is left as 北京's, 正音 spelling and all, and one whose
//!   sounds differ is shown as its character with the region's reading in IPA after it, 念(niã),
//!   so that turning the knob shows where the regions really differ (사용자 지정 2026-12-02: 병음의
//!   正音 으로도, 지역 소리의 正音 으로도 적지 않는다. IPA 가 이런 세밀한 차이에는 더 낫다).

use super::jeongeum_yue::sung_syllable;
use super::Syllable;

/// A reading's tone as the Mandarin lexicon numbers it (去 is the table's 5, the lexicon's 4).
pub fn tone(reading: &str) -> Option<u8> {
    match reading.chars().last()?.to_digit(10)? {
        5 => Some(4),
        t @ 1..=3 => Some(t as u8),
        _ => None,
    }
}

/// The initials, longest first: its sounds and, for a stop or affricate, the aspiration.
const INITIALS: [(&str, &[&str], Option<bool>); 28] = [
    ("pfʰ", &["p", "f"], Some(true)),
    ("pf", &["p", "f"], Some(false)),
    ("tsʰ", &["ts"], Some(true)),
    ("ts", &["ts"], Some(false)),
    ("tʂʰ", &["tʂ"], Some(true)),
    ("tʂ", &["tʂ"], Some(false)),
    ("tɕʰ", &["tɕ"], Some(true)),
    ("tɕ", &["tɕ"], Some(false)),
    ("pʰ", &["p"], Some(true)),
    ("tʰ", &["t"], Some(true)),
    ("kʰ", &["k"], Some(true)),
    ("p", &["p"], Some(false)),
    ("t", &["t"], Some(false)),
    ("k", &["k"], Some(false)),
    ("m", &["m"], None),
    ("n", &["n"], None),
    // 成都's palatal nasal (牛 ȵiəu): n before the i that follows it
    ("ȵ", &["n"], None),
    ("ŋ", &["ŋ"], None),
    ("l", &["l"], None),
    ("f", &["f"], None),
    ("v", &["v"], None),
    ("s", &["s"], None),
    ("z", &["z"], None),
    ("ʂ", &["ʂ"], None),
    // as the Mandarin front end says r
    ("ʐ", &["ɻ"], None),
    ("ɕ", &["ɕ"], None),
    ("x", &["x"], None),
    ("ɣ", &["ɣ"], None),
];

/// A rhyme → a glide that goes with the initial (None: the rhyme's own, as 北京's rising
/// diphthongs are), the vowel, the coda, and whether the vowel is nasal with no coda.
fn rhyme(r: &str) -> Option<(Option<&'static str>, &'static str, &'static str, bool)> {
    const N: Option<&str> = None;
    Some(match r {
        // 北京's rhymes, as mandarin.rs spells them
        "a" => (N, "a", "", false),
        "ɤ" => (N, "ɤ", "", false),
        "i" => (N, "i", "", false),
        "u" | "uᶹ" => (N, "u̠", "", false),
        "y" => (N, "y", "", false),
        "ɿ" => (N, "ɿ", "", false),
        "ʅ" => (N, "ʅ", "", false),
        "ɚ" => (N, "əɝ", "", false),
        "ai" => (N, "aɪ", "", false),
        "ei" => (N, "eɪ", "", false),
        "au" => (N, "aʊ̠", "", false),
        "ou" | "əu" | "ɤu" => (N, "əʊ̠", "", false),
        "an" | "aⁿ" => (N, "a", "n", false),
        "ən" => (N, "ə", "n", false),
        "aŋ" | "ɑɣ̃" => (N, "ɑ", "ŋ", false),
        "əŋ" | "əɣ̃" => (N, "ɤ", "ŋ", false),
        "uŋ" | "oŋ" | "uoɣ̃" => (N, "ʊ̠", "ŋ", false),
        "ia" => (N, "ia", "", false),
        "iɛ" | "ie" => (N, "iɛ", "", false),
        "iau" => (N, "iaʊ̠", "", false),
        "iou" | "iəu" | "iɤu" => (N, "iəʊ̠", "", false),
        "ian" | "iɛⁿ" => (N, "iɛ", "n", false),
        "in" => (N, "i", "n", false),
        "iaŋ" | "iɑɣ̃" => (N, "iɑ", "ŋ", false),
        "iŋ" | "iɣ̃" => (N, "i", "ŋ", false),
        "yŋ" | "ioŋ" | "yoɣ̃" => (N, "iʊ̠", "ŋ", false),
        "ua" => (N, "u̠a", "", false),
        "uo" => (N, "u̠ɔ", "", false),
        "uai" => (N, "u̠aɪ", "", false),
        "uei" => (N, "u̠eɪ", "", false),
        "uan" | "uaⁿ" => (N, "u̠a", "n", false),
        "uən" => (N, "u̠ə", "n", false),
        "uaŋ" | "uɑɣ̃" => (N, "u̠ɑ", "ŋ", false),
        "uəŋ" => (N, "u̠ə", "ŋ", false),
        "yɛ" | "ye" => (N, "yɛ", "", false),
        "yan" | "yɛⁿ" => (N, "yɛ", "n", false),
        "yn" => (N, "y", "n", false),
        // what 北京 doesn't have. 成都: o e are plain vowels, and the old checked-tone rhymes
        "o" => (N, "o", "", false),
        "e" => (N, "e", "", false),
        "ɛ" => (N, "ɛ", "", false),
        "ɯ" => (N, "ɯ", "", false),
        "io" => (Some("j"), "ɔ", "", false),
        "ue" => (Some("w"), "e", "", false),
        "iai" => (Some("j"), "aɪ", "", false),
        // 西安: ɤ after a glide, and the nasal vowels (no -n: the vowel itself is nasal)
        "uɤ" => (Some("w"), "ɤ", "", false),
        "yɤ" => (Some("ɥ"), "ɤ", "", false),
        "ã" => (N, "a", "", true),
        "iã" => (N, "ia", "", true),
        "uã" => (N, "u̠a", "", true),
        "yã" => (Some("ɥ"), "a", "", true),
        "ẽ" => (N, "e", "", true),
        "iẽ" => (Some("j"), "e", "", true),
        "uẽ" => (Some("w"), "e", "", true),
        "yẽ" => (Some("ɥ"), "e", "", true),
        _ => return None,
    })
}

/// One reading ("saⁿ1") → a sung syllable shown as `text`; None when it isn't one.
pub fn guan_syllable(reading: &str, text: &str) -> Option<Syllable> {
    let body = reading.trim_end_matches(|c: char| c.is_ascii_digit());
    if body.is_empty() || body.len() == reading.len() {
        return None;
    }
    let (ini, rest) = match INITIALS.iter().find(|(s, ..)| body.starts_with(s)) {
        Some(&(s, sounds, asp)) => (Some((sounds, asp)), &body[s.len()..]),
        None => (None, body),
    };
    let (glide, nucleus, coda, nasal) = rhyme(rest)?;
    let sounds: Vec<&str> = ini.iter().flat_map(|&(s, _)| s.iter().copied()).chain(glide).collect();
    let initial = (!sounds.is_empty()).then(|| (&sounds[..], ini.and_then(|(_, a)| a)));
    let mut s = sung_syllable(text, initial, nucleus, coda);
    // as the Mandarin front end has it: a syllable that begins with i u y has no glottal catch
    if s.onset.first().is_some_and(|o| o.ipa == "ʔ") && (nucleus.starts_with(['i', 'u', 'y'])) {
        s.onset.remove(0);
    }
    if nasal {
        s.nucleus.nasalized = Some(true);
    }
    Some(s)
}

/// Of a character's readings in the region ("tʂʰaŋ2/tʂaŋ3"), the one nearest to 北京's reading of it
/// in this phrase (`beijing`, a syllable of the Mandarin front end, with the region's tone class
/// for it, `class`): the same tone class counts most, then the same kind of initial, the same coda
/// and the same first vowel. The first listed wins a tie. With the
/// syllable comes the reading it was made from.
pub fn nearest<'a>(readings: &'a str, beijing: &Syllable, class: u8) -> Option<(Syllable, &'a str)> {
    // an initial's kind: the regions say 北京's retroflexes as dentals and n as l
    let kind = |s: &Syllable| match s.onset.iter().map(|o| o.ipa.as_str()).find(|o| !matches!(*o, "ʔ" | "j" | "w" | "ɥ")) {
        Some("tʂ") => "ts",
        Some("ʂ") => "s",
        Some("ɻ") => "z",
        Some("l") => "n",
        Some(o) => ["p", "t", "k", "ts", "tɕ", "m", "n", "ŋ", "f", "v", "s", "z", "ɕ", "x", "ɣ"].into_iter().find(|k| *k == o).unwrap_or(""),
        None => "",
    };
    let coda = |s: &Syllable| s.coda.first().map(|c| c.ipa.clone());
    let vowel = |s: &Syllable| s.nucleus.ipa.chars().next();
    let mut best: Option<(u32, Syllable, &str)> = None;
    for r in readings.split('/') {
        let Some(s) = guan_syllable(r, &beijing.text) else { continue };
        let asp = |s: &Syllable| s.onset.iter().find_map(|o| o.aspirated);
        let score = 4 * u32::from(tone(r) == Some(class))
            + 2 * u32::from(kind(&s) == kind(beijing) && asp(&s) == asp(beijing))
            + u32::from(coda(&s) == coda(beijing))
            + u32::from(vowel(&s) == vowel(beijing));
        if best.as_ref().is_none_or(|(b, ..)| score > *b) {
            best = Some((score, s, r));
        }
    }
    best.map(|(_, s, r)| (s, r))
}

/// Whether two syllables are the same sounds (a glottal catch aside).
pub fn same_sounds(a: &Syllable, b: &Syllable) -> bool {
    let onset = |s: &Syllable| s.onset.iter().filter(|o| o.ipa != "ʔ").map(|o| (o.ipa.clone(), o.aspirated)).collect::<Vec<_>>();
    let coda = |s: &Syllable| s.coda.iter().map(|c| c.ipa.clone()).collect::<Vec<_>>();
    onset(a) == onset(b) && a.nucleus.ipa == b.nucleus.ipa && a.nucleus.nasalized == b.nucleus.nasalized && coda(a) == coda(b)
}
