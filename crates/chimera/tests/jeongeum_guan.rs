//! 正音: Han characters read with a Mandarin region's own sounds (西南 成都, 中原 西安, 東北 哈爾濱;
//! jeongeum_guan.rs).
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::Syllable;
use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_DONGBEI, HAN_TONES_MUTED, HAN_TONES_XINAN, HAN_TONES_ZHONGYUAN, JeongeumHan, set_han_tones};
use chimera::phonetics::jeongeum_guan::guan_syllable;
use chimera::phonetics::mandarin::{MandarinLexicon, pinyin_syllable};
use chimera::phonetics::planner::is_vowel;
use chimera::phonetics::syllables::read_lyrics;

fn sounds(s: &Syllable) -> String {
    let seg = |v: &[chimera::phonetics::Segment]| v.iter().map(|x| x.ipa.clone()).collect::<Vec<_>>().join("");
    format!("{}.{}{}.{}", seg(&s.onset), s.nucleus.ipa, if s.nucleus.nasalized == Some(true) { "~" } else { "" }, seg(&s.coda))
}

#[test]
fn a_regions_reading_becomes_the_engines_sounds() {
    let say = |r: &str| sounds(&guan_syllable(r, "").unwrap());
    // what 北京 has is spelled as the Mandarin front end spells it
    for (reading, pinyin) in [("ʂan1", "shan1"), ("kuo2", "guo2"), ("tɕia1", "jia1"), ("ɕyɛ2", "xue2"), ("liou5", "liu4"), ("ʐən2", "ren2"), ("yan2", "yuan2"), ("uo3", "wo3"), ("ai5", "ai4")] {
        assert_eq!(say(reading), sounds(&pinyin_syllable(pinyin, "").unwrap()), "{reading}");
    }
    // 成都
    assert_eq!(say("saⁿ1"), "s.a.n"); // 山: no retroflex
    assert_eq!(say("kue2"), "kw.e."); // 國
    assert_eq!(say("ɕio2"), "ɕj.ɔ."); // 學
    assert_eq!(say("ŋo3"), "ŋ.o."); // 我
    assert_eq!(say("xai2"), "x.aɪ."); // 鞋
    assert_eq!(say("zɿ2"), "z.ɿ."); // 日
    assert_eq!(say("ȵiəu2"), "n.iəʊ̠."); // 牛
    // 西安
    assert_eq!(say("sã1"), "s.a~."); // 山: a nasal vowel, no -n
    assert_eq!(say("fei3"), "f.eɪ."); // 水
    assert_eq!(say("pfu1"), "pf.u̠."); // 豬
    assert_eq!(say("ŋɤ3"), "ŋ.ɤ."); // 我
    assert_eq!(say("ɕiɣ̃1"), "ɕ.i.ŋ"); // 星
    assert!(guan_syllable("san", "").is_none() && guan_syllable("qqq1", "").is_none());
}

#[test]
fn the_region_reads_its_own_sound_where_it_differs_and_beijings_reading_of_the_phrase_picks_which() {
    let mut l = MandarinLexicon::new();
    l.load("山\tshan1\n国\tguo2\n长\tzhang3\n大\tda4\n很\then3\n的\tde5\n猫\tmao1\n");
    l.guan.entry(HAN_TONES_XINAN).or_default().load("山\tsaⁿ1\n国\tkue2\n长\ttsʰaŋ2/tsaŋ3\n大\tta5\n的\tti2\n");
    let read = |text: &str, region: u8| {
        set_han_tones(region);
        let s = read_lyrics(text, &[&JeongeumHan(&l)]);
        set_han_tones(HAN_TONES_BEIJING);
        s
    };
    let x = read("山国大猫的", HAN_TONES_XINAN);
    let b = read("山国大猫的", HAN_TONES_BEIJING);
    assert_eq!([sounds(&x[0]), sounds(&x[1])], ["s.a.n", "kw.e."]);
    // shown (the 正音 layer; `text` stays the character) as its character and the region's reading in IPA
    assert_eq!([x[0].jeongeum.as_deref(), x[1].jeongeum.as_deref()], [Some("山(saⁿ)"), Some("国(kue)")]);
    assert_eq!([x[0].text.as_str(), x[1].text.as_str()], ["山", "国"]);
    // 大 ta is 北京's da: left as 北京's, 正音 spelling and all; 猫 isn't in the region's table
    assert_eq!((sounds(&x[2]), &x[2].text), (sounds(&b[2]), &b[2].text));
    assert_eq!((sounds(&x[3]), &x[3].text), (sounds(&b[3]), &b[3].text));
    // 的 is neutral in 北京: sung as 北京's, whatever the region's table has
    assert_eq!(sounds(&x[4]), sounds(&b[4]));
    assert!(!x[0].pitch.is_empty() && x[0].tone.is_none(), "with the region's tone");
    // 长: 北京's lexicon reads 很长 as cháng and the bare character as zhǎng; the region's reading follows
    assert_eq!(sounds(&read("很长", HAN_TONES_XINAN)[1]), "ts.ɑ.ŋ");
    assert_eq!(read("很长", HAN_TONES_XINAN)[1].onset[0].aspirated, Some(true));
    assert_eq!(read("长", HAN_TONES_XINAN)[0].onset[0].aspirated, Some(false));
    // tone-mute keeps the region's sounds
    let m = read("山国", HAN_TONES_XINAN + HAN_TONES_MUTED);
    assert_eq!([sounds(&m[0]), sounds(&m[1])], ["s.a.n", "kw.e."]);
    assert!(m.iter().all(|s| s.pitch.is_empty() && s.tone.is_none()));
    // a region whose lexicon isn't loaded reads 北京's sounds
    assert_eq!(sounds(&read("山", HAN_TONES_ZHONGYUAN)[0]), sounds(&b[0]));
    assert_eq!(sounds(&read("山", HAN_TONES_DONGBEI)[0]), sounds(&b[0]));
}

#[test]
fn every_reading_in_the_regions_lexicons_is_a_syllable_with_a_vowel_the_bodies_have() {
    use std::io::Read;
    for name in ["xinan", "zhongyuan", "dongbei"] {
        let path = format!("{}/../../public/data/guan-{name}.txt.gz", env!("CARGO_MANIFEST_DIR"));
        let gz = std::fs::read(&path).unwrap();
        let mut text = String::new();
        flate2::read::GzDecoder::new(&gz[..]).read_to_string(&mut text).unwrap();
        let (mut bad, mut n) = (Vec::new(), 0);
        let mut seen = std::collections::HashSet::new();
        for line in text.lines() {
            let (c, rs) = line.split_once('\t').unwrap();
            n += 1;
            for r in rs.split('/') {
                if !seen.insert(r.to_string()) {
                    continue;
                }
                match guan_syllable(r, c) {
                    Some(s) if [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD].into_iter().all(|b| is_vowel(&s.nucleus.ipa, b)) => {}
                    _ => bad.push(format!("{c} {r}")),
                }
            }
        }
        assert!(n > 4_000, "{name}: {n} characters");
        assert!(bad.is_empty(), "{name}: {} of {} readings aren't sung: {:?}", bad.len(), seen.len(), &bad[..bad.len().min(40)]);
    }
}
