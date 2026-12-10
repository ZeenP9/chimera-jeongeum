//! 正音: Han characters read in Cantonese (the Tone page's Select knob, 越 Cantonese; 사용자 지정
//! 2026-11-30).
//!
//! - Readings come from a lexicon (`public/data/cantonese.txt.gz`, built by tools/build-cantonese.py
//!   from rime-cantonese): each character's most common reading in Jyutping, and the words that read
//!   otherwise (銀行 ngan4 hong4), longest match first.
//! - A Jyutping syllable becomes the engine's sounds: [`jyutping_syllable`]. The stops and affricates
//!   contrast in aspiration alone (b d g z [p t k ts], p t k c aspirated), the stop codas -p -t -k
//!   are unreleased, short i and u before a velar are [ɪ ʊ] (ik ing, uk ung), and m and ng alone are
//!   syllabic nasals, sung as a short [ə] closing into the nasal as the Mandarin front end sings its
//!   own.
//! - The tones are sung as pitch bends, two semitones a level around the note: 漢字音典's values for
//!   香港, 1 55 · 2 35 · 3 33 · 4 11 · 5 23 · 6 22 (the checked tones, on -p -t -k, are 1 3 6 at the
//!   same heights). Tone-mute sings the same sounds without them.
//! - The syllable is shown in 正音 ([`spell`]), the user's spelling of Cantonese (2026-12-02); the
//!   character stays as the syllable's text beside it.

use std::collections::HashMap;

use super::jeongeum::chao_bends;
use super::mandarin::{CLOSING, NASAL_LEAD, ONSET_SHARE, coda_dur, onset_dur, voice_lag as onset_voice_lag};
use super::{Segment, Syllable};

/// Cantonese readings: each character's most common, and the words that read otherwise.
#[derive(Default)]
pub struct CantoneseLexicon {
    chars: HashMap<char, String>,
    words: HashMap<String, Vec<String>>,
    longest: usize,
}

impl CantoneseLexicon {
    /// Load "國<TAB>gwok3" and "銀行<TAB>ngan4 hong4" lines (later lines win).
    pub fn load(&mut self, text: &str) {
        for line in text.lines() {
            let Some((w, jp)) = line.split_once('\t') else { continue };
            let syls: Vec<String> = jp.split(' ').filter(|s| !s.is_empty()).map(str::to_string).collect();
            let n = w.chars().count();
            if n == 1 && syls.len() == 1 {
                self.chars.insert(w.chars().next().unwrap(), syls[0].clone());
            } else if n == syls.len() && n > 1 {
                self.longest = self.longest.max(n);
                self.words.insert(w.to_string(), syls);
            }
        }
    }

    pub fn is_loaded(&self) -> bool {
        !self.chars.is_empty()
    }

    /// A run of Han characters → one Jyutping syllable per character ("" where unknown), by
    /// longest word match.
    pub fn read(&self, run: &str) -> Vec<String> {
        let cs: Vec<char> = run.chars().collect();
        let mut out = Vec::with_capacity(cs.len());
        let mut i = 0;
        'chars: while i < cs.len() {
            for n in (2..=self.longest.min(cs.len() - i)).rev() {
                let w: String = cs[i..i + n].iter().collect();
                if let Some(syls) = self.words.get(&w) {
                    out.extend(syls.iter().cloned());
                    i += n;
                    continue 'chars;
                }
            }
            out.push(self.chars.get(&cs[i]).cloned().unwrap_or_default());
            i += 1;
        }
        out
    }

    /// A character's own reading, if the lexicon has it.
    pub fn reading(&self, c: char) -> Option<&str> {
        self.chars.get(&c).map(String::as_str)
    }

    /// A run of Han characters → sung syllables, each spelled in 正音; with `tones`, each
    /// carries its tone's bends. A character without a reading is skipped.
    pub fn word(&self, run: &str, tones: bool) -> Vec<Syllable> {
        let mut out = Vec::new();
        for (c, jp) in run.chars().zip(self.read(run)) {
            // shown in 正音 (`spell`); the page puts the character back beside it (`as_written`)
            let shown = spell(&jp).unwrap_or_else(|| c.to_string());
            let Some(mut s) = jyutping_syllable(&jp, &shown) else { continue };
            if tones {
                s.pitch = tone_bends(&jp);
            }
            // in Latin letters (`Syllable::roman`, 사용자 지정 2026-12-10): Jyutping, the lexicon's own
            // spelling, with its tone number while tones are sung
            s.roman = Some(if tones { jp.clone() } else { jp.trim_end_matches(|c: char| c.is_ascii_digit()).to_string() });
            out.push(s);
        }
        out
    }
}

/// 漢字音典's tone values for 香港, by Jyutping's tone number.
const TONES: [&str; 6] = ["55", "35", "33", "11", "23", "22"];

fn tone_bends(jp: &str) -> Vec<super::Bend> {
    match jp.chars().last().and_then(|c| c.to_digit(10)) {
        // a rise or a fall is sung whole wherever the syllable stands
        Some(t @ 1..=6) => chao_bends(TONES[t as usize - 1], true),
        _ => vec![],
    }
}

/// Aspiration length of Cantonese's aspirated stops and affricates (s), as Mandarin's.
const VOT: f64 = 0.09;

/// An initial → its sounds and, for stops and affricates, the aspiration.
fn initial(i: &str) -> Option<(&'static [&'static str], Option<bool>)> {
    Some(match i {
        "b" => (&["p"], Some(false)),
        "p" => (&["p"], Some(true)),
        "m" => (&["m"], None),
        "f" => (&["f"], None),
        "d" => (&["t"], Some(false)),
        "t" => (&["t"], Some(true)),
        "n" => (&["n"], None),
        "l" => (&["l"], None),
        "g" => (&["k"], Some(false)),
        "k" => (&["k"], Some(true)),
        "ng" => (&["ŋ"], None),
        "h" => (&["h"], None),
        // the labialised velars: the stop, then the glide
        "gw" => (&["k", "w"], Some(false)),
        "kw" => (&["k", "w"], Some(true)),
        "w" => (&["w"], None),
        "z" => (&["ts"], Some(false)),
        "c" => (&["ts"], Some(true)),
        "s" => (&["s"], None),
        "j" => (&["j"], None),
        _ => return None,
    })
}

/// A final → its nucleus and coda.
fn final_parts(f: &str) -> Option<(&'static str, &'static str)> {
    // the coda: a nasal, an unreleased stop, or none (an i / u off-glide is part of the nucleus)
    let (body, coda) = match f {
        f if f.ends_with("ng") => (&f[..f.len() - 2], "ŋ"),
        f if f.ends_with('m') => (&f[..f.len() - 1], "m"),
        f if f.ends_with('n') => (&f[..f.len() - 1], "n"),
        f if f.ends_with('p') => (&f[..f.len() - 1], "p"),
        f if f.ends_with('t') => (&f[..f.len() - 1], "t"),
        f if f.ends_with('k') => (&f[..f.len() - 1], "k"),
        f => (f, ""),
    };
    let velar = matches!(coda, "ŋ" | "k");
    let nucleus = match body {
        "aa" => "a",
        "aai" => "aɪ",
        "aau" => "aʊ",
        "a" => "ɐ",
        "ai" => "ɐɪ",
        "au" => "ɐʊ",
        "e" => "ɛ",
        "ei" => "eɪ",
        "eu" => "ɛʊ",
        "i" if velar => "ɪ",
        "i" => "i",
        "iu" => "iu",
        "o" => "ɔ",
        "oi" => "ɔɪ",
        "ou" => "oʊ",
        "u" if velar => "ʊ",
        "u" => "u",
        "ui" => "ui",
        "oe" => "œ",
        "eo" => "ɵ",
        "eoi" => "ɵy",
        "yu" => "y",
        _ => return None,
    };
    // an off-glide and a coda don't go together
    (coda.is_empty() || !matches!(body, "aai" | "aau" | "ai" | "au" | "ei" | "eu" | "iu" | "oi" | "ou" | "ui" | "eoi")).then_some((nucleus, coda))
}

/// One Jyutping syllable ("gwok3") → a sung syllable shown as `text`; None when it isn't Jyutping.
pub fn jyutping_syllable(jp: &str, text: &str) -> Option<Syllable> {
    let body = jp.trim_end_matches(|c: char| c.is_ascii_digit());
    if body.is_empty() || body.len() == jp.len() {
        return None;
    }
    // the syllabic nasals (唔 m4, 五 ng5; hm, hng): a short [ə] closing into the nasal
    if let Some(nasal) = match body {
        "m" | "hm" => Some("m"),
        "ng" | "hng" => Some("ŋ"),
        _ => None,
    } {
        let onset = if body.starts_with('h') { vec![Segment::new("h")] } else { vec![] };
        return Some(Syllable { text: text.to_string(), onset, nucleus: Segment::new("ə"), coda: vec![Segment::new(nasal)], ..Default::default() });
    }
    let ini = ["gw", "kw", "ng"].into_iter().find(|i| body.starts_with(i) && body.len() > i.len()).or_else(|| {
        let c = &body[..1];
        (initial(c).is_some() && body.len() > 1).then_some(c)
    });
    // "ng" before nothing that is a final (ngo yes; n + g… no such) and "gw"/"kw" before a vowel
    let (ini, fin) = match ini {
        Some(i) if final_parts(&body[i.len()..]).is_some() => (i, &body[i.len()..]),
        Some(i) if i.len() == 2 && final_parts(&body[1..]).is_some() => (&body[..1], &body[1..]),
        _ => ("", body),
    };
    let (nucleus, coda) = final_parts(fin)?;
    let ini = match initial(ini) {
        Some(i) => Some(i),
        None if ini.is_empty() => None,
        None => return None,
    };
    Some(sung_syllable(text, ini, nucleus, coda))
}

/// A sung syllable of a southern reading (Cantonese here, Hakka in jeongeum_hak.rs) from its
/// sounds: an initial (its sounds, the first a consonant and any others glides, and for a stop or
/// an affricate its aspiration), a nucleus and a coda ("" for none).
/// The sung timing is the Mandarin front end's, whose initials these are: without it a fricative
/// or an aspirated affricate took the note (笑 siu3 was voiced for 15 ms of its 286, 癡 ci1 for 60:
/// the user's recording, 2026-11-30). A syllable with no initial (愛 oi3, 屋 uk1) starts with a
/// soft glottal catch, as Mandarin's. A stop coda is unreleased: closed and held, no burst.
pub(crate) fn sung_syllable(text: &str, initial: Option<(&[&str], Option<bool>)>, nucleus: &str, coda: &str) -> Syllable {
    let mut onset: Vec<Segment> = Vec::new();
    let mut voice_lag = None;
    match initial {
        Some((sounds, aspirated)) => {
            let vot = (aspirated == Some(true)).then_some(VOT);
            onset.push(Segment { aspirated, vot, dur: onset_dur(sounds[0], aspirated), ..Segment::new(sounds[0]) });
            onset.extend(sounds[1..].iter().map(|g| Segment::new(g)));
            voice_lag = onset_voice_lag(if sounds[0] == "h" { "x" } else { sounds[0] }, aspirated);
        }
        None => onset.push(Segment::new("ʔ")),
    }
    let coda: Vec<Segment> = match coda {
        "" => vec![],
        "p" | "t" | "k" => vec![Segment { aspirated: Some(false), ..Segment::new(coda) }],
        c => vec![Segment { dur: coda_dur(c), ..Segment::new(c) }],
    };
    let nasal = coda.first().is_some_and(|c| matches!(c.ipa.as_str(), "m" | "n" | "ŋ"));
    Syllable {
        text: text.to_string(),
        onset,
        nucleus: Segment::new(nucleus),
        coda,
        voice_lag,
        nasal_lead: nasal.then_some(NASAL_LEAD),
        closing: Some(CLOSING),
        onset_share: Some(ONSET_SHARE),
        ..Default::default()
    }
}

// ── 正音 spelling (사용자 지정 2026-12-02) ─────────────────────────────────────────────────────────
//
// A Jyutping syllable written in 正音, the way the user wrote four Hong Kong film songs (hun-min.com
// ?p=261 路隨人茫茫, ?p=272 當年情; 《正音으로 듣고쓰다》 pp. 80–81, 86): Jyutping read as IPA by the
// book's table (omniglot's), the IPA written in 正音, then the nine tones as the user's rules:
//   1 one block, no mark (씨 si1) · 2 two blocks, the second's initial ㆁ (씨ᅌᅵ) · 3 two blocks, ㅇ
//   (씨이) · 4 two blocks, ㆆ (씨ᅙᅵ; 忘記他's note: "원칙은 2음절, ㆆ이 초성에") · 5 a vowel with ㅡ
//   before it, then ㆁ (ᄆힻᅌᅵ mei5) · 6 a vowel crossed by ㅡ (ᄆᆜᆫ min6, ᄅᅼ우 lou6) · 7 one block
//   and a twice-stroked final ㅋ ㅌ ㅍ (얕 jat1) · 8 a once-stroked final ㄱ ㄷ ㅂ (칟 cit3) · 9 a
//   crossed vowel and ㄱ ㄷ ㅂ (ᄆᆜᆨ mik6).
// Where the user's songs agree on a form it is taken (a syllable with no initial carries tone 4's ㆆ
// as its own initial: 人 ᅙᅣᆫ; gw is ㄱ: 光 궝; yu echoes as ㅜ: 注 쮸우); where they don't, the rules
// decide and the song's form is the singer's (a short note's) variant. The ㅡ-joined vowels the old
// fonts lacked (ㅔ+ㅡ, ㅐ+ㅡ, ㅡ+ㅐ, ᆜ+ㅜ) are in the 正音 font since 2026-12-01.

/// A nucleus in 正音: (the vowel, its echo in a second block, crossed by ㅡ for tones 6 and 9, with
/// ㅡ before it for tone 5). "" where 正音 has no such letter.
fn spell_nucleus(n: &str) -> Option<(&'static str, &'static str, &'static str, &'static str)> {
    Some(match n {
        "aa" | "a" => ("ᅡ", "ᅡ", "ᆣ", "ힹ"),
        "e" => ("ᅢ", "ᅢ", "ᅢᅳ", "ᅳᅢ"), // [ɛː]: 행 생 챙
        "ei" => ("ᅦ", "ᅦ", "ᅦᅳ", "ힻ"), // [e]: 께이; mei6 ㅁ+ㅔ+ㅡ (p. 86's picture)
        "i" => ("ᅵ", "ᅵ", "ᆜ", "ᅴ"),
        "o" => ("ᆟ", "ᅥ", "ᅼ", "ힺ"), // ᅟᆟ = [ɔ]
        "u" => ("ᅮ", "ᅮ", "ᆜᅮ", "ᆕ"), // tone 6 as ung's ᆜ+ㅜ (u never meets ng k, ʊ only does)
        "U" => ("ᆗ", "ᅮ", "ᆜᅮ", "ᅴ"), // ung uk [ʊ]: ᅟᆗ; tone 6 ᆜ+ㅜ (當年情's note)
        "oe" => ("ᆈ", "ᅥ", "ퟂ", ""), // 香 ᄒᆈ엉
        "eo" => ("ᅥ", "ᅥ", "ᅼ", "ힺ"), // 去 허이
        "yu" => ("ᅲ", "ᅮ", "ᆛ", ""),
        "M" | "N" => ("ᅳ", "ᅳ", "ᅳ", ""), // 唔 m4, 五 ng5; tone 6 one block 응 (誤 ng6)
        _ => return None,
    })
}

/// j or w before a vowel: the glided vowel.
fn spell_glide(ini: &str, v: &'static str) -> &'static str {
    match ini {
        "j" => match v {
            "ᅡ" => "ᅣ",
            "ᅢ" => "ᅤ",
            "ᅦ" => "ᅨ",
            "ᆟ" | "ᆗ" => "ᅭ",
            "ᅮ" => "ᅲ",
            "ᆈ" | "ᅥ" => "ᅧ",
            "ᅳ" => "ᅵ",
            v => v,
        },
        "w" | "gw" | "kw" => match v {
            "ᅡ" => "ᅪ",
            "ᅢ" => "ᅫ",
            "ᅦ" => "ᅰ",
            "ᅵ" | "ᅲ" => "ᅱ",
            "ᆟ" | "ᅥ" | "ᆈ" => "ᅯ",
            "ᆗ" | "ᅳ" => "ᅮ",
            v => v,
        },
        _ => v,
    }
}

fn spell_initial(i: &str) -> Option<&'static str> {
    Some(match i {
        "b" => "ᄇ",
        "p" => "ᄑ",
        "m" => "ᄆ",
        "f" => "ᅗ",
        "d" => "ᄄ",
        "t" => "ᄐ",
        "n" => "ᄂ",
        "l" => "ᄅ",
        "g" => "ᄁ",
        "k" => "ᄏ",
        "h" => "ᄒ",
        "gw" => "ᄀ",
        "kw" => "ᄏ",
        "z" => "ᄍ",
        "c" => "ᄎ",
        "s" => "ᄉ", // ㅅ (사용자 지정 2026-12-03; 처음엔 ㅆ)
        "j" | "w" | "ng" | "" => "ᄋ",
        _ => return None,
    })
}

const O_NULL: &str = "ᄋ";
const O_RISE: &str = "ᅌ";
const O_FALL: &str = "ᅙ";

/// A Jyutping syllable → (initial, nucleus, off-glide, coda, tone).
fn spell_parts(jp: &str) -> Option<(&str, &'static str, &'static str, &str, u8)> {
    let tone = jp.chars().last()?.to_digit(10).filter(|t| (1..=6).contains(t))? as u8;
    let body = &jp[..jp.len() - 1];
    match body {
        "m" => return Some(("", "M", "", "m", tone)),
        "ng" => return Some(("", "N", "", "ng", tone)),
        _ => {}
    }
    let ini = ["ng", "gw", "kw", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "w", "z", "c", "s", "j"]
        .into_iter()
        .find(|i| body.starts_with(i) && body.len() > i.len())
        .unwrap_or("");
    let fin = &body[ini.len()..];
    let (nuc, off, coda): (&'static str, &'static str, &str) = match fin {
        "eoi" => ("eo", "y", ""),
        "ei" => ("ei", "i", ""),
        "ui" => ("u", "y", ""),
        "oi" => ("o", "y", ""),
        "ung" | "uk" => ("U", "", &fin[1..]),
        "ing" | "ik" => ("i", "", &fin[1..]),
        _ => {
            let nuc = ["aa", "a", "eo", "oe", "e", "i", "o", "u", "yu"].into_iter().find(|n| fin.starts_with(n))?;
            let rest = &fin[nuc.len()..];
            let (off, coda) = match rest.chars().next() {
                Some('i') => ("i", &rest[1..]),
                Some('u') => ("u", &rest[1..]),
                _ => ("", rest),
            };
            if !matches!(coda, "" | "m" | "n" | "ng" | "p" | "t" | "k") || (!off.is_empty() && !coda.is_empty()) {
                return None;
            }
            (nuc, off, coda)
        }
    };
    Some((ini, nuc, off, coda, tone))
}

/// Compose the modern initial + vowel (+ final) runs into syllable blocks, as NFC does (씨 not 씨),
/// leaving old jamo as they are for the 正音 font.
fn spell_compose(s: &str) -> String {
    let cs: Vec<char> = s.chars().collect();
    let l = |c: char| ('\u{1100}'..='\u{1112}').contains(&c);
    let v = |c: char| ('\u{1161}'..='\u{1175}').contains(&c);
    let t = |c: char| ('\u{11A8}'..='\u{11C2}').contains(&c);
    let mut out = String::new();
    let mut i = 0;
    while i < cs.len() {
        if l(cs[i]) && i + 1 < cs.len() && v(cs[i + 1]) {
            let mut code = 0xAC00 + (cs[i] as u32 - 0x1100) * 588 + (cs[i + 1] as u32 - 0x1161) * 28;
            i += 2;
            if i < cs.len() && t(cs[i]) {
                code += cs[i] as u32 - 0x11A7;
                i += 1;
            }
            out.push(char::from_u32(code).unwrap_or('?'));
        } else {
            out.push(cs[i]);
            i += 1;
        }
    }
    out
}

/// One Jyutping syllable ("hoeng3") written in 正音 ("ᄒᆈ엉"); None when it isn't Jyutping.
pub fn spell(jp: &str) -> Option<String> {
    let (ini, nuc, off, cod, tone) = spell_parts(jp)?;
    let (v, echo, crossed, eu_first) = spell_nucleus(nuc)?;
    let c = spell_initial(ini)?;
    let vg = spell_glide(ini, v);
    let tail = match off {
        "i" | "y" => "ᅵ",
        "u" => "ᅮ",
        _ => "",
    };
    let after = |t: &str| if t.is_empty() { String::new() } else { format!("{O_NULL}{t}") };
    let coda = |high: bool| -> &'static str {
        match (cod, high) {
            ("m", _) => "ᆷ",
            ("n", _) => "ᆫ",
            ("ng", _) => "ᆼ",
            ("p", true) => "ᇁ",
            ("t", true) => "ᇀ",
            ("k", true) => "ᆿ",
            ("p", false) => "ᆸ",
            ("t", false) => "ᆮ",
            ("k", false) => "ᆨ",
            _ => "",
        }
    };
    let checked = matches!(cod, "p" | "t" | "k");
    // ng: '응' first, the rest as a syllable with no initial (我 응ᅌᅩ, 眼 응ᅌᅡᆫ, 愛 ngoi3 응ᄋᆟ이)
    if ini == "ng" {
        let k = coda(false);
        return Some(spell_compose(&match tone {
            5 => format!("응{O_RISE}{vg}{k}{}", after(tail)),
            4 if !checked => format!("응{O_FALL}{vg}{k}{}", after(tail)),
            _ => format!("응{}", spell(&jp[2..])?),
        }));
    }
    let null = matches!(ini, "" | "j" | "w");
    // tones 6 and 9: the vowel crossed by ㅡ
    let sixth = |k: &str| -> String {
        if matches!(ini, "w" | "gw" | "kw") && !crossed.is_empty() && vg != v {
            // 幻 waan6 우ᄋᆣᆫ: w as its own 우, then the crossed vowel
            let head = if ini == "w" { "ᄋ" } else { c };
            return format!("{head}ᅮ{O_NULL}{crossed}{k}{}", after(tail));
        }
        if ini == "j" && !crossed.is_empty() {
            // 現 jin6 ᄋᆜᆫ, 如 jyu4.. 住 ᄋᆛ, 用 jung6 ᄋᆜᅮᆼ, 讓 joeng6 ᄋퟂᆼ: the crossed letter holds the y;
            // else j as its own 이, as w is 우 (日 jat6 이ᄋᆣᆮ, 夜 je6, 潤 jeon6) — 正音 has no crossed y-vowel
            return if matches!(nuc, "i" | "yu" | "U" | "oe") {
                format!("{c}{crossed}{k}{}", after(tail))
            } else {
                format!("이{O_NULL}{crossed}{k}{}", after(tail))
            };
        }
        if !crossed.is_empty() {
            return format!("{c}{crossed}{k}{}", after(tail));
        }
        // no crossed letter (ㅜ, the syllabic nasals): the initial with ㅡ, then ㆆ and the vowel (伴 bun6 브ᅙᅮᆫ)
        format!("{c}ᅳ{O_FALL}{vg}{k}{}", after(tail))
    };
    let s = if checked {
        match tone {
            1 => format!("{c}{vg}{}", coda(true)),
            3 => format!("{c}{vg}{}", coda(false)),
            6 => sixth(coda(false)),
            _ => return None,
        }
    } else {
        let k = coda(false);
        match tone {
            1 => format!("{c}{vg}{k}{}", after(tail)),
            // a syllable with no initial carries tone 4's ㆆ as its initial (人 ᅙᅣᆫ, 陽 ᅙᅧᆼ, 和 ᅙᅯ; a diphthong keeps its second block: 為 wai4 와ᅙᅵ)
            4 if null && tail.is_empty() => format!("{O_FALL}{vg}{k}"),
            2..=4 => {
                let mark = [O_RISE, O_NULL, O_FALL][tone as usize - 2];
                // ung4 틔ᅙᅮᆼ: ᆗ (ㅢ+ㅜ) parted, ㅢ | ㅜ
                let first = if nuc == "U" && tone == 4 && ini != "j" { "ᅴ" } else { vg };
                if tail.is_empty() { format!("{c}{first}{mark}{echo}{k}") } else { format!("{c}{first}{mark}{tail}") }
            }
            5 if null => {
                // 有 jau5 ᅙᅣᅌᅮ, 以 ji5 ᅙᅵᅌᅵ, 永 wing5 ᅙᅱᅌᅵᆼ
                if tail.is_empty() { format!("{O_FALL}{vg}{O_RISE}{echo}{k}") } else { format!("{O_FALL}{vg}{O_RISE}{tail}") }
            }
            5 => {
                if !eu_first.is_empty() && !matches!(ini, "gw" | "kw") {
                    if tail.is_empty() { format!("{c}{eu_first}{O_RISE}{echo}{k}") } else { format!("{c}{eu_first}{O_RISE}{tail}") }
                } else {
                    // no ㅡ-first letter (oe, yu, a w-glide): ㅡ stands before the vowel as its own block,
                    // the vowel rises after it (暖 nyun5 느ᅌᅲᆫ, 上 soeng5 쓰ᅌᆈᆼ)
                    format!("{c}ᅳ{O_RISE}{vg}{k}{}", after(tail))
                }
            }
            _ => sixth(k),
        }
    };
    // a diphthong reads alike in tones 1 and 3 (싸이 sai1, saai3): the tone's number follows it
    // (사용자 지정 2026-12-03: 구분할 방도가 없으니 숫자를 병기)
    let number = if !tail.is_empty() && !checked && matches!(tone, 1 | 3) { tone.to_string() } else { String::new() };
    Some(spell_compose(&s) + &number)
}
