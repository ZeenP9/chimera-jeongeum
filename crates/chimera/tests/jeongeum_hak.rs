//! 正音: Han characters read in Hakka (the Select knob's 客家 Hakka, jeongeum_hak.rs).
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::Syllable;
use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_HAKKA, HAN_TONES_MUTED, JeongeumHan, set_han_tones};
use chimera::phonetics::jeongeum_hak::hakka_syllable;
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::planner::is_vowel;
use chimera::phonetics::syllables::read_lyrics;

fn sounds(s: &Syllable) -> String {
    let seg = |v: &[chimera::phonetics::Segment]| v.iter().map(|x| x.ipa.clone()).collect::<Vec<_>>().join("");
    format!("{}.{}.{}", seg(&s.onset), s.nucleus.ipa, seg(&s.coda))
}

#[test]
fn a_meixian_reading_becomes_the_engines_sounds() {
    let say = |r: &str| sounds(&hakka_syllable(r, "").unwrap());
    assert_eq!(say("kuet7"), "kw.ɛ.t"); // 國: a u glide, an unreleased -t
    assert_eq!(say("səp8"), "s.ə.p"); // 十
    assert_eq!(say("hok8"), "h.ɔ.k"); // 學
    assert_eq!(say("ŋiat8"), "ŋj.a.t"); // 月: ŋ, an i glide
    assert_eq!(say("tsʰoŋ2"), "ts.ɔ.ŋ"); // 長
    assert_eq!(say("va5"), "v.a."); // 話
    assert_eq!(say("oi5"), "ʔ.ɔɪ."); // 愛: no initial
    assert_eq!(say("iu1"), "ʔ.iu."); // a vowel and its off-glide
    assert_eq!(say("iuŋ2"), "j.u.ŋ"); // a glide and a vowel before a coda
    assert_eq!(say("ia5"), "j.a."); // a glide alone is the initial
    assert_eq!(say("tsɿ3"), "ts.ɿ."); // 子: the apical vowel
    assert_eq!(say("n\u{329}2"), ".ə.ŋ"); // 魚: a syllabic nasal
    assert_eq!(say("m\u{329}2"), ".ə.m"); // 唔
    let (ts, tsh) = (hakka_syllable("tsoŋ1", "").unwrap(), hakka_syllable("tsʰoŋ1", "").unwrap());
    assert_eq!((ts.onset[0].aspirated, tsh.onset[0].aspirated), (Some(false), Some(true)));
    assert!(hakka_syllable("kuet", "").is_none() && hakka_syllable("xyz1", "").is_none());
}

#[test]
fn the_knob_on_hakka_reads_the_tables_characters_in_hakka_and_the_others_as_beijing() {
    let mut l = MandarinLexicon::new();
    l.load("国\tguo2\n人\tren2\n学\txue2\n");
    l.hakka.load("国\tkuet7\n学\thok8\n");
    let read = || read_lyrics("国人学", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_HAKKA);
    let hak = read();
    set_han_tones(HAN_TONES_HAKKA + HAN_TONES_MUTED);
    let muted = read();
    set_han_tones(HAN_TONES_BEIJING);
    let beijing = read();
    assert_eq!(hak.len(), 3, "a character the table lacks is still sung");
    assert_eq!([sounds(&hak[0]), sounds(&hak[2])], ["kw.ɛ.t", "h.ɔ.k"]);
    assert_eq!(sounds(&hak[1]), sounds(&beijing[1]), "人 isn't in the table: 北京's sounds");
    assert!(hak[1].pitch.is_empty() && hak[1].tone.is_none(), "and no tone");
    // 陰入 1 is four semitones under the note, 陽入 5 four over
    assert_eq!(hak[0].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [-4.0]);
    assert_eq!(hak[2].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [4.0]);
    assert!(hak.iter().all(|s| s.tone.is_none()), "bends, not 北京's targets");
    assert_eq!(muted.iter().map(sounds).collect::<Vec<_>>(), hak.iter().map(sounds).collect::<Vec<_>>(), "tone-mute keeps Hakka's sounds");
    assert!(muted.iter().all(|s| s.pitch.is_empty()));
}

#[test]
fn every_reading_in_the_hakka_lexicon_is_a_syllable_with_a_vowel_the_bodies_have() {
    use std::io::Read;
    let path = format!("{}/../../public/data/hakka.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let gz = std::fs::read(&path).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(&gz[..]).read_to_string(&mut text).unwrap();
    let (mut bad, mut n) = (Vec::new(), 0);
    let mut seen = std::collections::HashSet::new();
    for line in text.lines() {
        let (c, r) = line.split_once('\t').unwrap();
        n += 1;
        if !seen.insert(r.to_string()) {
            continue;
        }
        match hakka_syllable(r, c) {
            Some(s) if [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD].into_iter().all(|b| is_vowel(&s.nucleus.ipa, b)) => {}
            _ => bad.push(format!("{c} {r}")),
        }
    }
    assert!(n > 5_000, "{n} characters");
    assert!(bad.is_empty(), "{} of {} readings aren't sung: {:?}", bad.len(), seen.len(), &bad[..bad.len().min(40)]);
}
