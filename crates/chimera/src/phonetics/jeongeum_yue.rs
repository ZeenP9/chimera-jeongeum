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
//! - The syllable is shown as its character: 正音 has no spelling table for Cantonese here yet.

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

    /// A run of Han characters → sung syllables, each shown as its character; with `tones`, each
    /// carries its tone's bends. A character without a reading is skipped.
    pub fn word(&self, run: &str, tones: bool) -> Vec<Syllable> {
        let mut out = Vec::new();
        for (c, jp) in run.chars().zip(self.read(run)) {
            let Some(mut s) = jyutping_syllable(&jp, &c.to_string()) else { continue };
            if tones {
                s.pitch = tone_bends(&jp);
            }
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
