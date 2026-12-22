//! Fork (正音): "바람이 자고" was heard as "바람이 차고" (user, 2026-12-22), with the 正音 reader on and off. ㅈ at the
//! start of a word was always the voiceless one, and its aspiration came on top of the frication: the
//! voice began 120 ms after the release, ㅊ's 165.
use chimera::anatomy::human::BODY_MALE;
use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
use chimera::phonetics::sing::{SongOptions, SungNote, midi_to_hz, plan_song};
use chimera::phonetics::syllables::lyrics_to_syllables;
use chimera::phonetics::{Segment, Syllable};
use chimera::voice::human_voice::{HumanVoice, SourcePatch};

const FS: f64 = 48000.0;
const BEAT: f64 = 0.6;
const T0: f64 = 0.4;

fn read(text: &str, north: bool) -> Vec<Syllable> {
    set_marks(if north { MARK_ARAE } else { 0 });
    let out = lyrics_to_syllables(text, &|_: &str, _: bool| Vec::<Segment>::new());
    set_marks(0);
    out
}

fn first(text: &str, north: bool, k: usize) -> (String, Option<bool>, Option<f64>) {
    let s = &read(text, north)[k].onset[0];
    (s.ipa.clone(), s.aspirated, s.vot)
}

const VOICED: (&str, Option<bool>, Option<f64>) = ("dʑ", Some(false), None);
const VOICELESS: (&str, Option<bool>, Option<f64>) = ("tɕ", None, None);

#[test]
fn a_lax_affricate_is_voiced_across_words_but_not_across_a_pause_or_an_obstruent() {
    for north in [false, true] {
        for (text, k, want) in [
            ("가자", 1, VOICED),
            ("바람이 자고", 3, VOICED),
            ("바람 자고", 2, VOICED),
            ("가 ~ 자고", 2, VOICED),
            ("자고", 0, VOICELESS),
            ("바람이, 자고", 3, VOICELESS),
            ("바람이\n자고", 3, VOICELESS),
            ("밥 자고", 1, VOICELESS),
            ("밥 ~ 자고", 2, VOICELESS),
        ] {
            let got = first(text, north, k);
            assert_eq!((got.0.as_str(), got.1, got.2), want, "{text}, north {north}");
        }
        // ㅊ ㅉ and the stops keep theirs
        assert_eq!(first("바람이 차고", north, 3).1, Some(true));
        assert_eq!(first("바람이 짜고", north, 3).1, Some(false));
        assert_eq!(first("바람이 가고", north, 3).0, "k");
    }
    // the 正音 spellings that say another sound with ㅈ keep it: ᄌힹ (ja), 즤 (zhi), 자ᇫ (dża)
    for (text, ipa) in [("ᄌힹ", "dʑ"), ("즤", "tʂ"), ("자ᇫ", "dʐ")] {
        let got = first(text, true, 0);
        assert_eq!(got.0, ipa, "{text}");
        assert_ne!(got.1, Some(false), "{text}");
    }
}

/// How long the voice is off before syllable `k`'s vowel (ms): the 5 ms frames whose energy below
/// 500 Hz is more than 25 dB under the vowel's, from the vowel before to this one; and how long after the
/// release (the first loud frication) the last of them is.
fn voiceless(syls: &[Syllable], k: usize) -> (usize, usize) {
    let notes: Vec<SungNote> = syls.iter().map(|s| SungNote { midi: 48.0, beats: 1.0, syl: s.clone() }).collect();
    let plan = plan_song(&notes, &SongOptions { bpm: 60.0 / BEAT, t0: T0, ..Default::default() });
    let mut v = HumanVoice::new(FS, BODY_MALE, 2);
    v.set_source(&SourcePatch::f0(midi_to_hz(48.0)));
    v.schedule(&plan.gestures);
    let mut x = vec![0.0f32; (FS * (plan.end + 0.2)) as usize];
    for b in x.chunks_mut(128) {
        v.render(b);
    }
    let a = 1.0 - (-2.0 * std::f64::consts::PI * 500.0 / FS).exp();
    let mut y = [0.0f64; 4];
    let frames: Vec<(f64, f64)> = x
        .chunks_exact(240)
        .map(|f| {
            let (mut low, mut high) = (1e-20, 1e-20);
            for s in f {
                let mut s = f64::from(*s);
                let whole = s;
                for y in y.iter_mut() {
                    *y += a * (s - *y);
                    s = *y;
                }
                low += s * s;
                high += (whole - y[0]).powi(2);
            }
            (10.0 * f64::log10(low), 10.0 * f64::log10(high))
        })
        .collect();
    let at = |t: f64| (t * 200.0) as usize;
    let beat = T0 + k as f64 * BEAT;
    let vowel = frames[at(beat + 0.12)..at(beat + 0.25)].iter().map(|f| f.0).fold(f64::MIN, f64::max);
    let loud = frames[at(beat + 0.12)..at(beat + 0.25)].iter().map(|f| f.1).fold(f64::MIN, f64::max);
    let off: Vec<usize> = (at(beat - 0.25)..at(beat + 0.12)).filter(|&i| frames[i].0 < vowel - 25.0).collect();
    let back = off.last().map_or(0, |i| i + 1);
    let release = (at(beat - 0.09)..at(beat)).find(|&i| frames[i].1 > loud - 15.0).unwrap();
    (off.len() * 5, back.saturating_sub(release) * 5)
}

#[test]
fn a_lax_affricate_is_told_from_the_aspirated_one_by_its_voice() {
    for north in [false, true] {
        let m = |text: &str, k| voiceless(&read(text, north), k);
        let (link, ch) = (m("바람이 자고", 3), m("바람이 차고", 3));
        let (start, start_ch) = (m("자고", 0), m("차고", 0));
        println!("north {north}: (off, after the release) ms: 이 자 {link:?}, 이 차 {ch:?}; 자 {start:?}, 차 {start_ch:?}");
        assert!(link.0 <= 90 && link.0 + 50 <= ch.0, "바람이 자고: voice off {} ms, 차 {}", link.0, ch.0);
        assert!(start.1 <= 85 && start.1 + 60 <= start_ch.1, "자고: voice {} ms after the release, 차 {}", start.1, start_ch.1);
    }
}

/// Sing cuts long lines at word ends once the words are read: the ㅈ that then starts a phrase is the voiceless one.
#[test]
fn a_linked_affricate_at_a_phrase_start_is_sung_voiceless() {
    let mut cut = read("바람이 자고", false);
    assert_eq!(cut[3].onset[0].ipa, "dʑ");
    cut[2].phrase_end = true;
    let paused = read("바람이, 자고", false);
    let plan = |s: &[Syllable]| {
        let notes: Vec<SungNote> = s.iter().map(|s| SungNote { midi: 48.0, beats: 1.0, syl: s.clone() }).collect();
        plan_song(&notes, &SongOptions { bpm: 100.0, t0: T0, ..Default::default() })
    };
    // (not the gestures: an unset target is NaN, which equals nothing)
    assert_eq!(plan(&cut).segments, plan(&paused).segments);
}
