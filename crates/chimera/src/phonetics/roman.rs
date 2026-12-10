//! fork (正音): a syllable's sound in the Latin letters an English reader knows for its script
//! (`Syllable::roman`; 사용자 지정 2026-12-10). With the 正音 switch's top slice (⊙) off and another
//! slice on, the page shows this layer instead of the script as typed: Han characters, kana and
//! Devanagari are not Latin's descendants, and a reader who does not know them is shown the
//! romanization made for each. 正音 itself is the top slice's.
//!
//! - Han characters, by the Tone page's Select knob: pinyin for 北京 and the other Mandarin regions
//!   ([`pinyin`]: tone marks while a region's tones are sung, none in tone-mute, so the marks say
//!   whether the melody carries tones), Jyutping for 越 (the lexicon's own spelling; jeongeum_yue.rs),
//!   Tâi-lô with tone numbers for 閩 ([`tailo`]), and the character with its IPA for 客家 (jeongeum_hak.rs:
//!   the lexicon reads 梅縣 and borrows from 四縣, and no romanization in use covers both).
//! - Kana: Hepburn (jeongeum_kana.rs). Devanagari: IAST (jeongeum_deva.rs).
//! - Arabic script has its ALA-LC romanization in `text` itself under the bottom slice (jeongeum_ar.rs).
//! - Latin-script lyrics (English, Polish, Turkish, Vietnamese …) have no such layer: they stay as spelled.

/// Numbered pinyin as the lexicon has it (`zhong1`, `nv3`, `lve4`; 5 or no number: neutral) → pinyin
/// as it is written: `zhōng`, `nǚ`, `lüè`. Without `tones`, the letters alone (`zhong`, `nü`).
/// The mark goes on a or e, on the o of ou, else on the last vowel; a syllable without a vowel
/// (嗯 ng, 呣 m) carries it on its first letter.
pub fn pinyin(py: &str, tones: bool) -> String {
    let body = py.trim_end_matches(|c: char| c.is_ascii_digit());
    let tone = py[body.len()..].parse::<usize>().unwrap_or(5);
    let cs: Vec<char> = body.chars().map(|c| if c == 'v' { 'ü' } else { c }).collect();
    if !tones || !(1..=4).contains(&tone) {
        return cs.into_iter().collect();
    }
    let at = |x: char| cs.iter().position(|c| *c == x);
    let ou = cs.windows(2).position(|w| w == ['o', 'u']);
    let vowel = at('a').or(at('e')).or(ou).or(cs.iter().rposition(|c| matches!(c, 'i' | 'o' | 'u' | 'ü')));
    const MARKED: [(char, &str); 6] = [('a', "āáǎà"), ('e', "ēéěè"), ('i', "īíǐì"), ('o', "ōóǒò"), ('u', "ūúǔù"), ('ü', "ǖǘǚǜ")];
    let mut out = String::new();
    for (k, c) in cs.iter().enumerate() {
        match vowel {
            Some(v) if v == k => out.push(MARKED.iter().find(|(b, _)| b == c).and_then(|(_, m)| m.chars().nth(tone - 1)).unwrap_or(*c)),
            None if k == 0 => {
                out.push(*c);
                out.push(['\u{304}', '\u{301}', '\u{30c}', '\u{300}'][tone - 1]);
            }
            _ => out.push(*c),
        }
    }
    out
}

/// A Southern Min reading as the 閩 lexicon has it (the 臺北 table's IPA with its tone class at the
/// end: 國 kok7, 天 tʰien1, 五 ɡɔ̃6) → Tâi-lô, the romanization Taiwan's Ministry of Education set in
/// 2006 (國 kok4, 天 thian1, 五 ngoo2). Tones are Tâi-lô's numbers, not the table's classes
/// (陽平 is 5, 上 2, 陰去 3, 陽去 7, 陰入 4), and are the syllable's own: a tone group's sandhi is sung but,
/// as in written Tâi-lô, not spelled. Without `tones`, no number. None: not a reading this knows.
pub fn tailo(reading: &str, tones: bool) -> Option<String> {
    let body = reading.trim_end_matches(|c: char| c.is_ascii_digit());
    if body.is_empty() || body.len() == reading.len() {
        return None;
    }
    let class = &reading[body.len()..];
    // a nasal vowel's tilde and a syllabic nasal's stroke are marks on a letter (as jeongeum_min.rs reads them)
    let plain = |c: char| match c {
        'ã' => 'a',
        'ĩ' => 'i',
        'ũ' => 'u',
        'ẽ' => 'e',
        'õ' => 'o',
        c => c,
    };
    let nasal = body.chars().any(|c| c == '\u{303}' || plain(c) != c);
    let body: String = body.chars().filter(|c| !matches!(c, '\u{303}' | '\u{30d}' | '\u{329}')).map(plain).collect();
    const INITIALS: [(&str, &str); 18] = [
        ("tsʰ", "tsh"),
        ("ts", "ts"),
        ("dz", "j"),
        ("pʰ", "ph"),
        ("tʰ", "th"),
        ("kʰ", "kh"),
        ("p", "p"),
        ("t", "t"),
        ("k", "k"),
        ("b", "b"),
        ("ɡ", "g"),
        ("m", "m"),
        ("n", "n"),
        ("ŋ", "ng"),
        ("l", "l"),
        ("s", "s"),
        ("h", "h"),
        ("z", "j"),
    ];
    let (ini, rest) = match INITIALS.iter().find(|(s, _)| body.starts_with(s)) {
        Some(&(s, t)) => (t, &body[s.len()..]),
        None => ("", &body[..]),
    };
    // b g l before a nasal vowel are the nasals m ng n, and the nasal initial says the vowel is nasal:
    // the table's 五 ɡɔ̃, 買 baĩ, 籃 lã are ngoo, mai, na
    let ini = match (ini, nasal) {
        ("b", true) => "m",
        ("g", true) => "ng",
        ("l", true) => "n",
        (i, _) => i,
    };
    let nasal_initial = matches!(ini, "m" | "n" | "ng");
    // the glottal stop is written h
    let (rest, stop) = match rest.strip_suffix('ʔ') {
        Some(r) => (r, "h"),
        None => (rest, ""),
    };
    let mut out = String::new();
    if rest.is_empty() {
        // a nasal alone is the syllable (伓 m, 黃 ng)
        if !matches!(ini, "m" | "ng") {
            return None;
        }
        out.push_str(ini);
    } else if matches!(rest, "ŋ" | "m") {
        // a syllabic nasal after an initial (囥 khng)
        out.push_str(ini);
        out.push_str(if rest == "m" { "m" } else { "ng" });
    } else {
        let (vowels, coda) = match rest.chars().last()? {
            'm' => (&rest[..rest.len() - 1], "m"),
            'n' => (&rest[..rest.len() - 1], "n"),
            'ŋ' => (&rest[..rest.len() - 'ŋ'.len_utf8()], "ng"),
            'p' => (&rest[..rest.len() - 1], "p"),
            't' => (&rest[..rest.len() - 1], "t"),
            'k' => (&rest[..rest.len() - 1], "k"),
            _ => (rest, ""),
        };
        if vowels.is_empty() {
            return None;
        }
        out.push_str(ini);
        let vs: Vec<char> = vowels.chars().collect();
        for (k, v) in vs.iter().enumerate() {
            out.push_str(match v {
                'a' => "a",
                'i' => "i",
                'u' => "u",
                // [iɛn] [iɛt] are spelled ian, iat
                'e' if k > 0 && vs[k - 1] == 'i' && matches!(coda, "n" | "t") => "a",
                'e' => "e",
                'ɛ' => "ee",
                'o' => "o",
                // [ɔ] is oo when nothing closes it, o before a coda (ong, ok, om) and before nn (onn)
                'ɔ' if (nasal && !nasal_initial) || !coda.is_empty() => "o",
                'ɔ' => "oo",
                'ɯ' => "ir",
                'ə' => "er",
                _ => return None,
            });
        }
        // a nasal vowel is nn, unwritten after a nasal initial (which nasalizes it already)
        if nasal && !nasal_initial {
            out.push_str("nn");
        }
        out.push_str(coda);
    }
    out.push_str(stop);
    if tones {
        out.push_str(match class {
            "1" => "1",
            "2" => "5",
            "3" => "2",
            "4" => "6",
            "5" => "3",
            "6" => "7",
            "7" => "4",
            "8" => "8",
            _ => "",
        });
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pinyin_is_written_with_its_marks_or_without() {
        for (py, marked, bare) in [
            ("zhong1", "zhōng", "zhong"),
            ("guo2", "guó", "guo"),
            ("ni3", "nǐ", "ni"),
            ("hao3", "hǎo", "hao"),
            ("nv3", "nǚ", "nü"),
            ("lve4", "lüè", "lüe"),
            ("dou1", "dōu", "dou"),
            ("gui4", "guì", "gui"),
            ("liu2", "liú", "liu"),
            ("de5", "de", "de"),
            ("ng4", "n\u{300}g", "ng"),
        ] {
            assert_eq!(pinyin(py, true), marked, "{py}");
            assert_eq!(pinyin(py, false), bare, "{py}");
        }
    }

    #[test]
    fn tailo_spells_the_taipei_table() {
        for (reading, want) in [
            ("kok7", "kok4"),
            ("toŋ1", "tong1"),
            ("tʰien1", "thian1"),
            ("tsʰiet7", "tshiat4"),
            ("ɡɔ\u{303}3", "ngoo2"),
            ("baĩ3", "mai2"),
            ("lã2", "na5"),
            ("iɔ\u{303}2", "ionn5"),
            ("lin2", "lin5"),
            ("hoʔ7", "hoh4"),
            ("tɔ6", "too7"),
            ("sã1", "sann1"),
            ("ŋ\u{30d}2", "ng5"),
            ("kʰŋ\u{30d}5", "khng3"),
            ("dzit8", "jit8"),
            ("mã3", "ma2"),
        ] {
            assert_eq!(tailo(reading, true).as_deref(), Some(want), "{reading}");
        }
        assert_eq!(tailo("kok7", false).as_deref(), Some("kok"));
        assert_eq!(tailo("kok", true), None);
    }
}
