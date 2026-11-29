//! 正音: Han characters read in Cantonese (the Select knob's 越 Cantonese, jeongeum_yue.rs).
use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_CANTONESE, HAN_TONES_MUTED, JeongeumHan, set_han_tones};
use chimera::phonetics::jeongeum_yue::jyutping_syllable;
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::planner::is_vowel;
use chimera::phonetics::syllables::read_lyrics;
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::Syllable;

fn sounds(s: &Syllable) -> String {
    let seg = |v: &[chimera::phonetics::Segment]| v.iter().map(|x| x.ipa.clone()).collect::<Vec<_>>().join("");
    format!("{}.{}.{}", seg(&s.onset), s.nucleus.ipa, seg(&s.coda))
}

#[test]
fn jyutping_becomes_the_engines_sounds() {
    let say = |jp: &str| sounds(&jyutping_syllable(jp, "").unwrap());
    assert_eq!(say("gwok3"), "kw.ɔ.k"); // 國: the labialised velar, an unreleased -k
    assert_eq!(say("sap6"), "s.ɐ.p"); // 十: short a
    assert_eq!(say("hok6"), "h.ɔ.k"); // 學
    assert_eq!(say("ngo5"), "ŋ.ɔ."); // 我: ng as an initial
    assert_eq!(say("sik6"), "s.ɪ.k"); // 食: i before a velar
    assert_eq!(say("zung1"), "ts.ʊ.ŋ"); // 中: u before a velar
    assert_eq!(say("hoeng1"), "h.œ.ŋ"); // 香
    assert_eq!(say("heoi3"), "h.ɵy."); // 去
    assert_eq!(say("jyut6"), "j.y.t"); // 月
    assert_eq!(say("sai1"), "s.ɐɪ."); // 西: short a + i, not 嘥 saai1
    assert_eq!(say("saai1"), "s.aɪ.");
    assert_eq!(say("oi3"), "ʔ.ɔɪ."); // 愛: no initial
    assert_eq!(say("m4"), ".ə.m"); // 唔: a syllabic nasal
    assert_eq!(say("ng5"), ".ə.ŋ"); // 五
    let b = jyutping_syllable("baa1", "").unwrap();
    let p = jyutping_syllable("paa1", "").unwrap();
    assert_eq!((b.onset[0].aspirated, p.onset[0].aspirated), (Some(false), Some(true)), "b and p differ in aspiration alone");
    assert_eq!(jyutping_syllable("sap6", "").unwrap().coda[0].aspirated, Some(false), "an unreleased stop");
    assert!(jyutping_syllable("xyz1", "").is_none() && jyutping_syllable("gwok", "").is_none());
}

#[test]
fn the_knob_on_cantonese_reads_han_characters_in_cantonese_with_its_tones() {
    let mut l = MandarinLexicon::new();
    l.load("银\tyin2\n行\txing2\n国\tguo2\n");
    l.cantonese.load("银\tngan4\n行\thang4\n国\tgwok3\n银行\tngan4 hong4\n");
    let read = || read_lyrics("银行国", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_CANTONESE);
    let yue = read();
    set_han_tones(HAN_TONES_CANTONESE + HAN_TONES_MUTED);
    let muted = read();
    set_han_tones(HAN_TONES_BEIJING);
    let beijing = read();
    assert_eq!(yue.iter().map(sounds).collect::<Vec<_>>(), ["ŋ.ɐ.n", "h.ɔ.ŋ", "kw.ɔ.k"], "the word decides 行");
    assert_eq!(yue.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["银", "行", "国"], "shown as the characters");
    // 11 is four semitones under the note, 33 on it
    assert_eq!(yue[0].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [-4.0]);
    assert_eq!(yue[2].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [0.0]);
    assert_eq!(muted.iter().map(sounds).collect::<Vec<_>>(), yue.iter().map(sounds).collect::<Vec<_>>(), "tone-mute keeps Cantonese's sounds");
    assert!(muted.iter().all(|s| s.pitch.is_empty()));
    assert_eq!(sounds(&beijing[2]), "k.u\u{320}ɔ.", "北京 reads 国 guo2 as before");
}

#[test]
fn every_reading_in_the_cantonese_lexicon_is_a_syllable_with_a_vowel_the_bodies_have() {
    use std::io::Read;
    let path = format!("{}/../../public/data/cantonese.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let gz = std::fs::read(&path).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(&gz[..]).read_to_string(&mut text).unwrap();
    let (mut bad, mut n) = (Vec::new(), 0);
    let mut seen = std::collections::HashSet::new();
    for line in text.lines() {
        let (word, readings) = line.split_once('\t').unwrap();
        for jp in readings.split(' ') {
            n += 1;
            if !seen.insert(jp.to_string()) {
                continue;
            }
            match jyutping_syllable(jp, word) {
                Some(s) if [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD].into_iter().all(|b| is_vowel(&s.nucleus.ipa, b)) => {}
                _ => bad.push(format!("{word} {jp}")),
            }
        }
    }
    assert!(n > 60_000, "{n} readings");
    assert!(bad.is_empty(), "{} of {} syllables aren't sung: {:?}", bad.len(), seen.len(), &bad[..bad.len().min(30)]);
}
