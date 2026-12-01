//! 正音: Han characters read in Southern Min (the Select knob's 閩 Min-Nan, jeongeum_min.rs).
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::Syllable;
use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_MINNAN, HAN_TONES_MUTED, JeongeumHan, set_han_tones};
use chimera::phonetics::jeongeum_min::{min_syllable, sandhi};
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::planner::is_vowel;
use chimera::phonetics::syllables::read_lyrics;

fn sounds(s: &Syllable) -> String {
    let seg = |v: &[chimera::phonetics::Segment]| v.iter().map(|x| x.ipa.clone()).collect::<Vec<_>>().join("");
    format!("{}.{}.{}", seg(&s.onset), s.nucleus.ipa, seg(&s.coda))
}

#[test]
fn a_taipei_reading_becomes_the_engines_sounds() {
    let say = |r: &str| sounds(&min_syllable(r, "").unwrap());
    assert_eq!(say("kok7"), "k.ɔ.k"); // 國: o is open before a coda, an unreleased -k
    assert_eq!(say("to1"), "t.o."); // 多: and close before nothing
    assert_eq!(say("toŋ1"), "t.ɔ.ŋ"); // 東
    assert_eq!(say("ɡuat8"), "gw.a.t"); // 月: a voiced stop, a u glide
    assert_eq!(say("tʰien1"), "tj.ɛ.n"); // 天: an i glide
    assert_eq!(say("bu2"), "b.u."); // 無
    assert_eq!(say("lit8"), "l.i.t"); // 日
    assert_eq!(say("siau5"), "sj.aʊ."); // 笑: a glide before a vowel with an off-glide
    assert_eq!(say("ai5"), "ʔ.aɪ."); // 愛: no initial
    assert_eq!(say("iu3"), "ʔ.iu."); // 有: a vowel and its off-glide
    assert_eq!(say("ioŋ6"), "j.ɔ.ŋ"); // 用: a glide alone is the initial
    assert_eq!(say("dzin2"), "dz.i.n"); // 人 in the 漳州 table
    assert_eq!(say("hoʔ7"), "h.o.ʔ"); // a glottal-stop ending
    assert_eq!(say("ŋ\u{30d}2"), "ʔ.ə.ŋ"); // 黃: a syllabic nasal
    assert_eq!(say("m\u{329}6"), "ʔ.ə.m"); // 伓
    assert_eq!(say("kʰŋ\u{30d}5"), "k.ə.ŋ"); // 囥: and after an initial
    let five = min_syllable("ɡɔ\u{303}3", "").unwrap(); // 五: a nasal vowel
    assert_eq!((sounds(&five), five.nucleus.nasalized), ("g.ɔ.".to_string(), Some(true)));
    assert_eq!(min_syllable("ɡɔ3", "").unwrap().nucleus.nasalized, None);
    let (ts, tsh) = (min_syllable("tsiŋ2", "").unwrap(), min_syllable("tsʰiŋ2", "").unwrap());
    assert_eq!((ts.onset[0].aspirated, tsh.onset[0].aspirated), (Some(false), Some(true)));
    assert!(min_syllable("kok", "").is_none() && min_syllable("xyz1", "").is_none());
}

#[test]
fn the_knob_on_min_nan_reads_the_tables_characters_in_min_nan_and_the_others_as_beijing() {
    let mut l = MandarinLexicon::new();
    l.load("国\tguo2\n人\tren2\n学\txue2\n天\ttian1\n");
    l.minnan.load("国\tkok7\n学\thak8\n天\ttʰien1\n");
    let read = || read_lyrics("国人学天", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_MINNAN);
    let min = read();
    let cut = read_lyrics("国 学天", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_MINNAN + HAN_TONES_MUTED);
    let muted = read();
    set_han_tones(HAN_TONES_BEIJING);
    let beijing = read();
    assert_eq!(min.len(), 4, "a character the table lacks is still sung");
    assert_eq!([sounds(&min[0]), sounds(&min[2]), sounds(&min[3])], ["k.ɔ.k", "h.a.k", "tj.ɛ.n"]);
    assert_eq!(sounds(&min[1]), sounds(&beijing[1]), "人 isn't in the table: 北京's sounds");
    assert!(min[1].pitch.is_empty() && min[1].tone.is_none(), "and no tone");
    // only the run's last character has its own tone (天 陰平 44: two semitones over the note);
    // before it 國 陰入 is sung as 陽入 4 (two over) and 學 陽入 as 陰入 32 (the note, then two under)
    assert_eq!(min[0].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [2.0]);
    assert_eq!(min[2].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [0.0, -2.0]);
    assert_eq!(min[3].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [2.0]);
    // a space ends the run: 國 alone keeps 陰入 32
    assert_eq!(cut[0].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [0.0, -2.0]);
    assert!(min.iter().all(|s| s.tone.is_none()), "bends, not 北京's targets");
    assert_eq!(muted.iter().map(sounds).collect::<Vec<_>>(), min.iter().map(sounds).collect::<Vec<_>>(), "tone-mute keeps Min-Nan's sounds");
    assert!(muted.iter().all(|s| s.pitch.is_empty()));
}

#[test]
fn every_reading_in_the_min_nan_lexicon_is_a_syllable_with_a_vowel_the_bodies_have() {
    use std::io::Read;
    let path = format!("{}/../../public/data/minnan.txt.gz", env!("CARGO_MANIFEST_DIR"));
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
        match min_syllable(r, c) {
            Some(s) if [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD].into_iter().all(|b| is_vowel(&s.nucleus.ipa, b)) => {}
            _ => bad.push(format!("{c} {r}")),
        }
    }
    assert!(n > 8_000, "{n} characters");
    assert!(bad.is_empty(), "{} of {} readings aren't sung: {:?}", bad.len(), seen.len(), &bad[..bad.len().min(40)]);
}

#[test]
fn before_another_syllable_a_reading_has_its_sandhi_tone() {
    for (own, changed) in [("to1", "to6"), ("hoŋ2", "hoŋ5"), ("sui3", "sui1"), ("siau5", "siau3"), ("ti6", "ti5"), ("kok7", "kok8"), ("hak8", "hak7")] {
        assert_eq!(sandhi(own), changed);
    }
    // an ending in the glottal stop loses it
    assert_eq!([sandhi("hoʔ7"), sandhi("tsioʔ8")], ["ho3", "tsio5"]);
    assert_eq!(sandhi("kok"), "kok", "no tone class: left as it is");
}
