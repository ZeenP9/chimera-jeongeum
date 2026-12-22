//! Lyrics → sung syllables, through language front ends (docs/language-front-ends.md). A front
//! end claims the words written in its script and turns each into syllables in IPA; the router
//! here walks the lyrics, sends each word to the front end that claims it, and handles what every
//! language shares: melisma marks, phrase punctuation and word ends.
//!
//! English words come from the pronouncing dictionary (unreduced: sung function words keep full
//! vowels), are split into syllables by the maximal-onset principle with English onset clusters,
//! and the spelling is split to match for display ("twin-kle"). Hangul words go to
//! [`super::korean`], one syllable per block, Cyrillic words to [`super::russian`]. Latin script
//! is English unless the player chooses Turkish ([`Lang`], [`super::turkish`]): the script can't
//! tell them apart. Typed hyphens force syllable breaks; a lone "-" (or
//! "~") holds the previous vowel onto the next note (melisma), as in vocaloid editors.

use crate::anatomy::human::BodyMix;
use super::english::js_is_space;
use super::jeongeum::{Jeongeum, JeongeumHan};
use super::jeongeum_deva::JeongeumDeva;
use super::jeongeum_kana::{KanaReader, is_kana};
use super::jeongeum_hu::JeongeumHungarian;
use super::jeongeum_pl::JeongeumPolish;
use super::korean::Korean;
use super::mandarin::{Mandarin, MandarinLexicon, Pinyin};
use super::russian::Russian;
use super::turkish::Turkish;
use super::planner::is_vowel;
use super::{Segment, Syllable};
use serde::{Deserialize, Serialize};

// English onsets (IPA), longest first matters only for the search below
#[rustfmt::skip]
const ONSETS: &[&str] = &[
    "p", "b", "t", "d", "k", "g", "f", "v", "θ", "ð", "s", "z", "ʃ", "ʒ", "h", "m", "n", "l", "ɹ", "w", "j", "tʃ", "dʒ",
    "pl", "bl", "kl", "gl", "fl", "sl", "pɹ", "bɹ", "tɹ", "dɹ", "kɹ", "gɹ", "fɹ", "θɹ", "ʃɹ",
    "sp", "st", "sk", "sm", "sn", "sw", "sf", "tw", "kw", "dw", "gw", "θw",
    "pj", "bj", "kj", "gj", "mj", "nj", "fj", "vj", "hj", "lj",
    "spl", "spɹ", "stɹ", "skɹ", "skw", "skj", "spj",
];

/// One syllable of a word, before it gets its text.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyllableParts {
    pub onset: Vec<Segment>,
    pub nucleus: Segment,
    pub coda: Vec<Segment>,
}

/// Split one word's segments into onset / nucleus / coda syllables, with English's onsets.
pub fn syllabify_segments(segs: &[Segment]) -> Vec<SyllableParts> {
    syllabify_with(segs, is_english_onset)
}

/// A consonant cluster that can start an English syllable.
pub fn is_english_onset(cluster: &[Segment]) -> bool {
    let cluster: String = cluster.iter().map(|s| s.ipa.as_str()).collect();
    ONSETS.contains(&cluster.as_str())
}

/// Split one word's segments into syllables: of the consonants between two vowels, the longest
/// run that `is_onset` accepts starts the second syllable.
pub fn syllabify_with(segs: &[Segment], is_onset: impl Fn(&[Segment]) -> bool) -> Vec<SyllableParts> {
    let vi: Vec<usize> = segs.iter().enumerate().filter(|(_, s)| is_vowel(&s.ipa, BodyMix::MALE)).map(|(i, _)| i).collect();
    if vi.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut start = 0;
    for (n, &v) in vi.iter().enumerate() {
        let mut end = segs.len(); // exclusive end of this syllable
        if let Some(&next) = vi.get(n + 1) {
            // consonants between this vowel and the next: the longest legal onset goes right
            let between = &segs[v + 1..next];
            let mut k = 0;
            for len in (1..=between.len()).rev() {
                if is_onset(&between[between.len() - len..]) {
                    k = len;
                    break;
                }
            }
            end = next - k;
        }
        out.push(SyllableParts { onset: segs[start..v].to_vec(), nucleus: segs[v].clone(), coda: segs[v + 1..end].to_vec() });
        start = end;
    }
    out
}

// The spelling is indexed in UTF-16 code units, as the JS string was.
fn is_spell_vowel(c: u16) -> bool {
    "aeiouy".bytes().any(|v| v as u16 == c)
}
fn is_spell_vowel_ci(c: u16) -> bool {
    "aeiouyAEIOUY".bytes().any(|v| v as u16 == c)
}
fn eq_ci(c: u16, lower: u8) -> bool {
    c == lower as u16 || c == lower.to_ascii_uppercase() as u16
}
/// `word.slice(a, b)` (indices clamped to the word)
fn slice(w: &[u16], a: usize, b: usize) -> String {
    let (a, b) = (a.min(w.len()), b.min(w.len()));
    if a >= b { String::new() } else { String::from_utf16_lossy(&w[a..b]) }
}

/// Split a written word into n chunks at its vowel groups (approximate hyphenation).
pub fn split_spelling(word: &str, n: usize) -> Vec<String> {
    if n <= 1 {
        return vec![word.to_string()];
    }
    let w: Vec<u16> = word.encode_utf16().collect();
    let lower: Vec<u16> = word.to_lowercase().encode_utf16().collect();
    // /[aeiouy]+/g on the lowercased word
    let mut groups: Vec<[usize; 2]> = Vec::new();
    let mut i = 0;
    while i < lower.len() {
        if is_spell_vowel(lower[i]) {
            let s = i;
            while i < lower.len() && is_spell_vowel(lower[i]) {
                i += 1;
            }
            groups.push([s, i]);
        } else {
            i += 1;
        }
    }
    let len = w.len();
    // /[^aeiouy]e$/i and /[^aeiouyl]le$/i
    let silent_e = len >= 2 && eq_ci(w[len - 1], b'e') && !is_spell_vowel_ci(w[len - 2]);
    let le = len >= 3 && eq_ci(w[len - 1], b'e') && eq_ci(w[len - 2], b'l') && !is_spell_vowel_ci(w[len - 3]) && !eq_ci(w[len - 3], b'l');
    // a final silent e ("like") is not a syllable, but consonant + "le" is ("twin-kle", "lit-tle")
    if groups.len() > 1 && silent_e && !le && groups[groups.len() - 1][0] + 1 == len {
        groups.pop();
    }
    if groups.len() < n {
        // fewer written vowels than sung syllables (e.g. "fire"): hold the word, then continue marks
        let mut out = vec![word.to_string()];
        out.extend(std::iter::repeat_n("~".to_string(), n - 1));
        return out;
    }
    while groups.len() > n {
        let last = groups.pop().unwrap();
        let k = groups.len() - 1;
        groups[k][1] = last[1];
    }
    let mut cuts: Vec<usize> = vec![0];
    for i in 0..groups.len() - 1 {
        let (a, b) = (groups[i][1], groups[i + 1][0]); // consonant letters a..b between vowel groups
        // a digraph stays together on the right ("any-where", "fa-ther"); otherwise one consonant
        // goes right and longer runs split in the middle ("lit-tle", "won-der")
        let gap = b - a;
        let dig = gap >= 2 && {
            let d = [w.get(b - 2).copied(), w.get(b - 1).copied()];
            ["th", "sh", "ch", "ph", "wh", "ck", "gh"].iter().any(|p| {
                let p = p.as_bytes();
                d[0].is_some_and(|c| eq_ci(c, p[0])) && d[1].is_some_and(|c| eq_ci(c, p[1]))
            })
        };
        cuts.push(if dig { b - 2 } else { a + if gap <= 1 { 0 } else { gap / 2 } });
    }
    cuts.push(len);
    (0..cuts.len() - 1).map(|i| slice(&w, cuts[i], cuts[i + 1])).collect()
}

/// Where lyrics get their pronunciations: `EnglishG2P`, or any `Fn(&str, bool) -> Vec<Segment>`.
pub trait WordSource {
    fn word(&self, w: &str, reduce: bool) -> Vec<Segment>;
    /// fork (正音): the word as a British dictionary has it, when the source keeps one (Britfone).
    fn british(&self, _w: &str) -> Option<Vec<Segment>> {
        None
    }
}

/// fork (正音): a British dictionary word's syllables. The vowels only British has (ɪə ɛə ʊə ɜ ɒ) stand as
/// their plain neighbours while the consonants are dealt out, then take their places back.
fn syllabify_british(segs: &[Segment]) -> Vec<SyllableParts> {
    let plain = |ipa: &str| -> String {
        match ipa {
            "ɪə" => "ɪ",
            "ɛə" => "ɛ",
            "ʊə" => "ʊ",
            "ɜ" => "ɝ",
            "ɒ" => "ɑ",
            x => x,
        }
        .to_string()
    };
    let stand_in: Vec<Segment> = segs.iter().map(|s| Segment { ipa: plain(&s.ipa), ..s.clone() }).collect();
    let mut sy = syllabify_segments(&stand_in);
    let vowels: Vec<&Segment> = segs.iter().zip(&stand_in).filter(|(_, p)| is_vowel(&p.ipa, BodyMix::MALE)).map(|(s, _)| s).collect();
    for (s, v) in sy.iter_mut().zip(vowels) {
        s.nucleus.ipa = v.ipa.clone();
    }
    sy
}

impl<F: Fn(&str, bool) -> Vec<Segment>> WordSource for F {
    fn word(&self, w: &str, reduce: bool) -> Vec<Segment> {
        self(w, reduce)
    }
}

fn is_lyric_punct(c: char) -> bool {
    // ASCII, and the full-width forms Chinese and Japanese lyrics use
    // (fork: upstream's half-width ､ ｡ came in with its Japanese front end, 2026-12-12)
    matches!(c, '.' | ',' | ';' | ':' | '!' | '?' | '\n' | '，' | '。' | '！' | '？' | '；' | '：' | '、' | '\u{FF64}' | '\u{FF61}')
}

/// A language front end: claims the words written in its script and turns each into sung syllables
/// (IPA onset, nucleus and coda; each syllable's text is its part of the word's spelling).
/// 正音: a word a 正音-spelling front end read (`FrontEnd::writes_jeongeum`): each syllable's spelling
/// becomes its 正音 layer, and `text` gets the word as written, cut into as many pieces as there are
/// syllables: one written unit each when the counts match (a Han character, a kana with its small
/// kana, an akshara with its signs and conjuncts), else the units shared out in order as evenly as
/// they go (玩儿 is one syllable; a Polish word is cut by count, not by its syllables).
fn as_written(word: &str, syls: &mut [Syllable]) {
    let mut units: Vec<String> = Vec::new();
    let mut joined = false;
    for c in word.chars() {
        let small_kana = "ぁぃぅぇぉゃゅょゎっァィゥェォャュョヮッ".contains(c);
        let deva_sign = matches!(c, '\u{0900}'..='\u{0903}' | '\u{093A}'..='\u{094F}' | '\u{0951}'..='\u{0957}' | '\u{0962}'..='\u{0963}');
        // 正音: an Arabic vowel mark stays with its letter
        let mark = matches!(c, '\u{0300}'..='\u{036F}' | '\u{064B}'..='\u{0655}' | '\u{0670}');
        match units.last_mut() {
            Some(u) if small_kana || deva_sign || mark || joined => u.push(c),
            _ => units.push(c.to_string()),
        }
        // a virama joins the next consonant to its akshara
        joined = c == '\u{094D}';
    }
    let n = syls.len();
    if n == 0 {
        return;
    }
    let m = units.len();
    let mut at = 0;
    for (i, s) in syls.iter_mut().enumerate() {
        // syllable i takes units [m*i/n, m*(i+1)/n)
        let end = m * (i + 1) / n;
        let piece: String = units[at.min(m)..end.min(m)].concat();
        at = end;
        if s.jeongeum.is_none() {
            s.jeongeum = Some(std::mem::take(&mut s.text));
        }
        s.text = piece;
    }
}

pub trait FrontEnd {
    /// A word this front end reads starts with `c`.
    fn starts(&self, c: char) -> bool;
    /// `c` continues a word this front end started.
    fn continues(&self, c: char) -> bool {
        self.starts(c)
    }
    /// Whether this front end reads the whole `word` it scanned (default: yes). A front end that
    /// shares a script with another says no to what isn't its own, and the next one gets the word
    /// (pinyin and English share the Latin alphabet).
    fn claims(&self, _word: &str) -> bool {
        true
    }
    /// 正音: this front end spells its syllables in 正音 (the fork's kana, Han, Devanagari and Polish
    /// readers). The router then keeps that spelling as the syllable's 正音 layer and puts the word as
    /// written back into `text` (원간보), so the page shows what was typed unless a 正音 slice is on.
    fn writes_jeongeum(&self) -> bool {
        false
    }
    /// 正音: this word's syllables already say how each is written (`text`, and the 正音 and Latin layers):
    /// the router leaves them as they are (Japanese with kanji, jeongeum_kana.rs `KanaReader`).
    fn keeps_written(&self, _word: &str) -> bool {
        false
    }
    /// One word → its syllables (the router marks the last as the word's end).
    fn word(&self, word: &str) -> Vec<Syllable>;
    /// The same, knowing the word of this front end just before it in the phrase, for a language
    /// whose words lean on each other (a Russian preposition with no vowel has no note of its
    /// own: it returns no syllables and starts the next word's first one).
    fn word_after(&self, word: &str, _prev: Option<&str>) -> Vec<Syllable> {
        self.word(word)
    }
    /// fork (正音): a word may be read differently for the word that follows it in the phrase
    /// (English "the" before a vowel). `prev` is that earlier word, `word` its syllables, `next`
    /// the following word's. A front end may also change `next` (Hungarian links a final consonant
    /// into the next word's vowel: az idő → ᄋᆟ ᅀᅵᄃᆚː).
    fn leans_on(&self, _prev: &str, _word: &mut [Syllable], _next: &mut [Syllable]) {}
    /// fork (正音): how a word's last sound is written may depend on what comes right after it in
    /// the phrase: `next` is the following word's first syllable (any front end), `None` at the end
    /// of a phrase (punctuation, line end, the end of the lyrics).
    fn before(&self, _word: &mut [Syllable], _next: Option<&Syllable>) {}
}

/// English, through a [`WordSource`] (the pronouncing dictionary, or letter-to-sound rules).
pub struct English<'a, W: WordSource>(pub &'a W);

impl<W: WordSource> FrontEnd for English<'_, W> {
    fn starts(&self, c: char) -> bool {
        c.is_ascii_alphabetic() || c == '\''
    }
    fn continues(&self, c: char) -> bool {
        self.starts(c) || c == '-'
    }
    fn word(&self, tok: &str) -> Vec<Syllable> {
        // typed hyphens split syllables explicitly ("ti-ger"); otherwise the dictionary decides
        let parts: Vec<&str> = tok.split('-').filter(|p| !p.is_empty()).collect();
        let mut syls: Vec<Syllable> = Vec::new();
        for part in &parts {
            let lower = part.to_lowercase();
            let sy = syllabify_segments(&self.0.word(&lower, false));
            let mut sy = sy;
            // fork (正音) ⊙ on: the word is read the British way, and that is what sounds
            let arae = super::jeongeum::mark(super::jeongeum::MARK_ARAE);
            let mut er = if arae { super::jeongeum_en::british(&mut sy, part) } else { Vec::new() };
            // a British dictionary (Britfone) first, where it has the word; the American dictionary
            // read the British way (just above) for the rest (user 2026-12-01: heritage is [ˈherɪtɪdʒ],
            // which the American dictionary flattens to ə). Whether a ə was an "er" (water, which
            // keeps its written ᇫ) is still told by the American one, syllable for syllable
            if arae && let Some(b) = self.0.british(&lower).map(|segs| syllabify_british(&segs)).filter(|b| !b.is_empty()) {
                er = if b.len() == sy.len() { er.iter().zip(&b).map(|(e, s)| *e && s.nucleus.ipa == "ə").collect() } else { vec![false; b.len()] };
                sy = b;
            }
            let spell: Vec<String> = if parts.len() > 1 {
                let mut v = vec![part.to_string()];
                v.extend(std::iter::repeat_n("~".to_string(), sy.len().saturating_sub(1)));
                v
            } else {
                split_spelling(part, sy.len())
            };
            // fork (正音): beside the spelling, each syllable carries its sound written in 正音
            // (jeongeum_en.rs), which the page shows instead; `text` and the sound are upstream's
            let sound: Vec<String> = super::jeongeum_en::spell_word(&sy, &er, part);
            for (i, s) in sy.into_iter().enumerate() {
                syls.push(Syllable { text: spell.get(i).cloned().unwrap_or_else(|| "~".into()), jeongeum: sound.get(i).cloned(), onset: s.onset, nucleus: s.nucleus, coda: s.coda, melisma: None, word_end: false, phrase_end: false, ..Default::default() });
            }
        }
        syls
    }
    /// Five small words are read by the sound the next word begins with, as people say them (user
    /// 2026-12-01). Before a consonant the weak form, before a vowel the form that links:
    ///   the   ðə   | ði        to   tə | tu        into  ɪntə | ɪntu
    ///   do    də   | du        for  fə | fəɹ (the r comes back)
    /// The next word's sound decides, not its letter (the hour ði, the university ðə). The last word
    /// of a phrase has no next word and keeps the dictionary's strong form (what to do. who is it
    /// for?). The glide the table adds before the vowel (ði j-, tu w-) is not written in: it is the
    /// passage from i or u to the vowel, which the tract makes by itself.
    /// With the top slice (⊙) on only, sound and 正音 both: with it off the engine is upstream's,
    /// which sings every word as the dictionary has it.
    /// A word-final z is written ᅀᅳ only where it stays voiced: before a vowel or a voiced sound
    /// (is it ᅙᅵᅀᅳ ᅙᅵᇀ, was a). At the end of a phrase or before a voiceless sound it devoices and
    /// sounds like s (and before th: is that, as the user's rule has it), and is written as Turkish writes its word-final z: the z letter on its own,
    /// ᅀ + the vowel filler, which the 正音 font draws as a small ᅀᅳ with its base apart
    /// (themselves …셀ㅸᅀᅠ, is that, was quite; user 2026-12-19, hun-min.com ?p=460 kız 크ᅀᅠ).
    fn before(&self, word: &mut [Syllable], next: Option<&Syllable>) {
        let Some(last) = word.last_mut() else { return };
        if last.melisma.is_some() || last.coda.last().is_none_or(|c| c.ipa != "z") {
            return;
        }
        let Some(j) = last.jeongeum.as_mut() else { return };
        let Some(stem) = j.strip_suffix("\u{1140}\u{1173}") else { return };
        let voiced = next.is_some_and(|n| n.onset.first().is_none_or(|c| !matches!(c.ipa.as_str(), "p" | "t" | "k" | "s" | "ʃ" | "f" | "tʃ" | "θ" | "ð" | "h" | "ts")));
        if !voiced {
            *j = format!("{stem}\u{1140}\u{1160}");
        }
    }
    fn leans_on(&self, prev: &str, word: &mut [Syllable], next: &mut [Syllable]) {
        if !super::jeongeum::mark(super::jeongeum::MARK_ARAE) {
            return;
        }
        let Some(first) = next.first() else { return };
        if first.melisma.is_some() || word.iter().any(|s| s.melisma.is_some()) {
            return;
        }
        let vowel_next = first.onset.is_empty();
        let n = word.len();
        let Some(last) = word.last_mut() else { return };
        let mut er = vec![false; n];
        let now = last.nucleus.ipa.clone();
        match prev.to_ascii_lowercase().as_str() {
            "the" if vowel_next && now == "ə" && last.coda.is_empty() => last.nucleus.ipa = "i".into(),
            "to" | "into" | "do" if last.coda.is_empty() && matches!(now.as_str(), "u" | "ə") => {
                let want = if vowel_next { "u" } else { "ə" };
                if now == want {
                    return;
                }
                last.nucleus.ipa = want.into();
                if !vowel_next {
                    last.nucleus.stress = Some(0);
                }
            }
            "for" if matches!(now.as_str(), "ɔ" | "ə") => {
                last.nucleus.ipa = "ə".into();
                last.nucleus.stress = Some(0);
                last.coda = if vowel_next { vec![Segment { ipa: "ɹ".into(), stress: Some(0), ..Default::default() }] } else { Vec::new() };
                er[n - 1] = true; // ə(r): written ᅟᅥᇫ, as water's
            }
            _ => return,
        }
        if word.iter().all(|s| s.jeongeum.is_some()) {
            let parts: Vec<SyllableParts> = word.iter().map(|s| SyllableParts { onset: s.onset.clone(), nucleus: s.nucleus.clone(), coda: s.coda.clone() }).collect();
            for (s, j) in word.iter_mut().zip(super::jeongeum_en::spell_word(&parts, &er, prev)) {
                s.jeongeum = Some(j);
            }
        }
    }
}

enum Token {
    Word(usize, String),
    Mark(char),
}

/// Words (with the index of the front end that claims them), melisma marks and phrase punctuation,
/// in order. For English and precomposed Hangul this is
/// `text.match(/[A-Za-z'][A-Za-z'\-]*|[가-힣]+|(?<=\s|^)[~-](?=\s|$)|[.,;:!?\n]/g)`.
fn lyric_tokens(text: &str, front_ends: &[&dyn FrontEnd]) -> Vec<Token> {
    let s: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    // where each front end may claim again after declining a word (the end of that word)
    let mut barred = vec![0usize; front_ends.len()];
    while i < s.len() {
        let c = s[i];
        // the first front end that starts here and claims the word it scans. A front end that
        // declines a word (pinyin and English share the Latin alphabet) can't claim a piece of it
        // either: the others read that span as they would without it ("café" stays English's "caf",
        // not "caf" and a pinyin "é"), and nothing in it is lost ("Zürich" is "Z" "rich", as on main)
        let mut word = None;
        for (k, f) in front_ends.iter().enumerate() {
            if !f.starts(c) || barred[k] > i {
                continue;
            }
            let mut j = i + 1;
            while j < s.len() && f.continues(s[j]) {
                j += 1;
            }
            let w: String = s[i..j].iter().collect();
            if f.claims(&w) {
                word = Some((k, j, w));
                break;
            }
            barred[k] = j;
        }
        if let Some((k, j, w)) = word {
            out.push(Token::Word(k, w));
            i = j;
            continue;
        }
        let melisma = (c == '~' || c == '-') && (i == 0 || js_is_space(s[i - 1])) && (i + 1 == s.len() || js_is_space(s[i + 1]));
        if melisma || is_lyric_punct(c) {
            out.push(Token::Mark(c));
        }
        i += 1;
    }
    out
}

/// Lyrics text → syllables, each word read by the first front end that claims it. Characters no
/// front end claims (other scripts, symbols) are skipped.
pub fn read_lyrics(text: &str, front_ends: &[&dyn FrontEnd]) -> Vec<Syllable> {
    // 正音: kana in the lyrics → Japanese: the Tone page's selector is set aside while they're read
    let selector = super::jeongeum::han_tones_for_lyrics(text);
    let out = read_lyrics_inner(text, front_ends);
    if let Some(was) = selector {
        super::jeongeum::set_han_tones(was);
    }
    out
}

fn read_lyrics_inner(text: &str, front_ends: &[&dyn FrontEnd]) -> Vec<Syllable> {
    let mut out: Vec<Syllable> = Vec::new();
    // the word before this one and its front end, within a phrase
    let mut prev: Option<(usize, String, usize)> = None; // … and where its syllables begin in `out`
    for tok in lyric_tokens(&text.replace('’', "'"), front_ends) {
        match tok {
            Token::Mark(c) if is_lyric_punct(c) => {
                if let Some((k, _, at)) = prev.as_ref() {
                    front_ends[*k].before(&mut out[*at..], None);
                }
                prev = None;
                if let Some(last) = out.last_mut() {
                    last.phrase_end = true;
                }
            }
            Token::Mark(_) => {
                if let Some(prev) = out.last() {
                    let s = Syllable { text: "~".into(), onset: vec![], nucleus: prev.nucleus.clone(), coda: vec![], melisma: Some(true), word_end: prev.word_end, phrase_end: false, ..Default::default() };
                    out.push(s);
                }
            }
            Token::Word(k, w) => {
                let before = prev.as_ref().filter(|(pk, _, _)| *pk == k).map(|(_, p, _)| p.as_str());
                let mut syls = front_ends[k].word_after(&w, before);
                if front_ends[k].writes_jeongeum() && !front_ends[k].keeps_written(&w) {
                    as_written(&w, &mut syls);
                }
                if let Some(last) = syls.last_mut() {
                    last.word_end = true;
                }
                if let Some((_, p, at)) = prev.as_ref().filter(|(pk, _, _)| *pk == k) {
                    front_ends[k].leans_on(p, &mut out[*at..], &mut syls);
                }
                if let Some((pk, _, at)) = prev.as_ref() {
                    if let Some(first) = syls.first() {
                        front_ends[*pk].before(&mut out[*at..], Some(first));
                    }
                }
                let at = out.len();
                out.append(&mut syls);
                prev = Some((k, w, at));
            }
        }
    }
    if let Some((k, _, at)) = prev.as_ref() {
        front_ends[*k].before(&mut out[*at..], None);
    }
    out
}

/// Lyrics text → syllables through the built-in front ends that need no data beyond the English
/// dictionary: every built-in front end but Mandarin's characters (they need its lexicon; see
/// [`lyrics_to_syllables_with`]).
pub fn lyrics_to_syllables(text: &str, g2p: &impl WordSource) -> Vec<Syllable> {
    lyrics_to_syllables_with(text, g2p, &MandarinLexicon::new())
}

/// Lyrics → sung syllables through every built-in front end: pinyin (only words with tones; before
/// English, which shares its alphabet), English (`g2p`), Korean, Russian, and Mandarin with its
/// lexicon (empty: Han characters are skipped). The one list the app, the wasm engine and the CLI
/// all read lyrics through, so a new front end can't be missing from one of them.
pub fn lyrics_to_syllables_with(text: &str, g2p: &impl WordSource, zh: &MandarinLexicon) -> Vec<Syllable> {
    lyrics_in(text, g2p, zh, Lang::En)
}

/// The language Latin-script lyrics are in. The router tells languages apart by script, which
/// can't tell Turkish from English, so the player chooses; other scripts are routed as usual.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    #[default]
    En,
    Tr,
}

/// Lyrics → sung syllables through every built-in front end, with Latin script read as `lang`:
/// pinyin (only words with tones; before the Latin-script language, which shares its alphabet),
/// English (`g2p`) or Turkish, Korean, Russian, and Mandarin with its lexicon (empty: Han
/// characters are skipped). The one list the app, the wasm engine and the CLI all read lyrics
/// through, so a new front end can't be missing from one of them.
pub fn lyrics_in(text: &str, g2p: &impl WordSource, zh: &MandarinLexicon, lang: Lang) -> Vec<Syllable> {
    // 正音: 가나가 섞인 가사는 일본어로 읽는다. 가나는 북쪽 조각(⊙)대로 — 켜지면 책의 正音 소리, 꺼지면 원본
    // 키메라의 일본어 처리기 (사용자 지정 2026-12-12). 그 속의 한자도 가나 처리기가 받아 일본어 독음으로 읽는다:
    // 가사에 적힌 후리가나, 그다음 일본어 사전, 없으면 소리 없는 칸 (사용자 지정 2026-12-13). 중국어 처리기에는
    // 빈 사전을 준다
    let no_han = MandarinLexicon::new();
    let kana = KanaReader::for_lyrics(text, &zh.japanese);
    let marked;
    let text = if kana.japanese {
        marked = super::jeongeum_kana::mark_ruby(text);
        marked.as_str()
    } else {
        text
    };
    // 正音: Arabic script, read as the 正音 switch's top and bottom slices say (both off: not read)
    let ar = super::jeongeum_ar::JeongeumArab::for_marks(&zh.arabic);
    // 正音: 동쪽·서쪽 조각이 함께 켜지면 로마자 낱말은 모두 프랑스어 (french.rs; 사용자 지정 2026-12-11): 병음보다 먼저 읽는다
    let fr = super::french::French::for_lyrics(text, &zh.french);
    let french = super::french::french_on();
    // 正音: 방점이 든 15세기 훈민정음 문헌의 한자는 소리 내지 않고 건너뛴다 — 독음은 뒤에 정음으로 붙어 있다 (世솅〮,
    // 사용자 지정 2026-12-21). 빈 사전을 주면 중국어 처리기가 한자를 건너뛴다
    let zh = if text.chars().any(is_kana) || super::jeongeum::has_bangjeom(text) { &no_han } else { zh };
    // 正音: 폴란드어 글자(ą ć ę ł ń ś ź ż; ó 는 다른 언어에도 있어 빼고)가 든 가사는 로마자 낱말을 모두 폴란드어로 읽는다.
    // 동쪽 조각(ɨ ㅣ)은 그 글자가 없는 가사도 폴란드어로 고정한다 (사용자 지정 2026-12-06)
    let pl = JeongeumPolish::for_lyrics(text, super::jeongeum::mark(super::jeongeum::MARK_I));
    // 正音: ő ű 가 있거나 헝가리어 모음 글자와 겹글자 (sz cs gy …) 가 함께 든 가사는 로마자 낱말을 모두 헝가리어로
    // 읽는다 (jeongeum_hu.rs). 병음보다 먼저: én 같은 낱말이 성조 붙은 병음으로 읽히지 않게
    // 키보드 (jeongeum_text.rs) 는 글 전체로 가린다: 조각마다 다시 가리면 한글로 떨어진 낱말을 놓친다
    let hu = JeongeumHungarian { on: JeongeumHungarian::for_lyrics(text).on || super::jeongeum_text::hungarian() };
    // 正音: 베트남어 글자(ă đ ơ ư, 성조 부호 모음)가 든 가사는 베트남어로 자동 인식한다 (원본이 베트남어를 지원한다고
    // 가정; 사용자 지정 2026-12-19). 병음·헝가리어보다 먼저: là mà 는 병음으로, chia ly 의 ly 는 헝가리어 겹글자로도 읽히기 때문이다
    let vi = super::jeongeum_vi::JeongeumViet::for_lyrics(text);
    // 正音: 방점이 든 가사는 15세기 훈민정음 문헌이다 — 받침 ㆁ·ㅇ 을 15세기 음값으로 (jeongeum::set_bangjeom)
    let was_bangjeom = super::jeongeum::set_bangjeom(super::jeongeum::has_bangjeom(text));
    let mut out = match lang {
        Lang::En if french => read_lyrics(text, &[&fr, &Jeongeum, &kana, &JeongeumDeva, &ar, &Korean, &Russian, &JeongeumHan(zh), &Mandarin(zh)]),
        Lang::En => {
            // 정음 키보드 줄 앞의 국기 (jeongeum_text.rs `Flag`): 로마자는 그 말 하나로만 읽는다
            use super::jeongeum_text::Flag;
            let vi_all;
            let en = English(g2p);
            let first: Option<&dyn FrontEnd> = match super::jeongeum_text::forced() {
                Some(Flag::Vi) => {
                    vi_all = super::jeongeum_vi::JeongeumViet::every(text);
                    Some(&vi_all)
                }
                Some(Flag::Hu) => Some(&hu),
                Some(Flag::Pl) => Some(&pl),
                Some(Flag::Us | Flag::Gb) => Some(&en),
                _ => None,
            };
            match first {
                Some(f) => read_lyrics(text, &[f, &Jeongeum, &kana, &JeongeumDeva, &ar, &Korean, &Russian, &JeongeumHan(zh), &Mandarin(zh)]),
                None => read_lyrics(text, &[&vi, &hu, &Pinyin, &pl, &en, &Jeongeum, &kana, &JeongeumDeva, &ar, &Korean, &Russian, &JeongeumHan(zh), &Mandarin(zh)]),
            }
        }
        Lang::Tr => {
            // 正音: TR 입력창의 正音 은 터키어를 적은 것으로 읽는다 (jeongeum::set_turkish). TR 창은 터키어 전용이라
            // 폴란드어 처리기는 두지 않는다 (사용자 지정 2026-12-09)
            let was = super::jeongeum::set_turkish(true);
            let out = read_lyrics(text, &[&Pinyin, &Turkish, &Jeongeum, &kana, &JeongeumDeva, &ar, &Korean, &Russian, &JeongeumHan(zh), &Mandarin(zh)]);
            super::jeongeum::set_turkish(was);
            out
        }
    };
    super::jeongeum::set_bangjeom(was_bangjeom);
    super::jeongeum::phrase_final_breath(&mut out);
    out
}
