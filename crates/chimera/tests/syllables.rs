//! Port of tests/syllables.test.ts.
use chimera::phonetics::Segment;
use chimera::phonetics::english::arpabet_to_segments;
use chimera::phonetics::syllables::{lyrics_to_syllables, split_spelling, syllabify_segments};

// a few CMUdict entries, enough to test without loading the dictionary
fn dict(w: &str) -> Option<&'static str> {
    Some(match w {
        "twinkle" => "T W IH1 NG K AH0 L",
        "little" => "L IH1 T AH0 L",
        "star" => "S T AA1 R",
        "how" => "HH AW1",
        "i" => "AY1",
        "wonder" => "W AH1 N D ER0",
        "what" => "W AH1 T",
        "you" => "Y UW1",
        "are" => "AA1 R",
        "extra" => "EH1 K S T R AH0",
        "of" => "AH1 V",
        _ => return None,
    })
}
fn word(w: &str, _reduce: bool) -> Vec<Segment> {
    dict(w).map(arpabet_to_segments).unwrap_or_default()
}
fn ipa(xs: &[Segment]) -> String {
    xs.iter().map(|x| x.ipa.as_str()).collect()
}

#[test]
fn maximal_onset_with_legal_english_clusters() {
    let tw = syllabify_segments(&word("twinkle", false));
    let got: Vec<[String; 3]> = tw.iter().map(|s| [ipa(&s.onset), s.nucleus.ipa.clone(), ipa(&s.coda)]).collect();
    assert_eq!(got, [["tw", "ɪ", "ŋ"].map(String::from), ["k", "ə", "l"].map(String::from)]);
    // "extra": k + str → ek-stra (str is a legal onset)
    let ex = syllabify_segments(&word("extra", false));
    assert_eq!(ex.iter().map(|s| ipa(&s.onset)).collect::<Vec<_>>(), ["", "stɹ"]);
    assert_eq!(ipa(&ex[0].coda), "k");
}

#[test]
fn spelling_splits_to_match() {
    assert_eq!(split_spelling("twinkle", 2), ["twin", "kle"]);
    assert_eq!(split_spelling("little", 2), ["lit", "tle"]);
    assert_eq!(split_spelling("wonder", 2), ["won", "der"]);
    assert_eq!(split_spelling("are", 1), ["are"]);
}

#[test]
fn lyrics_words_melisma_phrase_ends_unreduced_function_words() {
    let syl = lyrics_to_syllables("Twinkle little star, how I - wonder", &word);
    assert_eq!(syl.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["Twin", "kle", "lit", "tle", "star", "how", "I", "~", "won", "der"]);
    assert!(syl[4].phrase_end);
    assert_eq!(syl[7].melisma, Some(true));
    assert_eq!(syl[7].nucleus.ipa, "aɪ");
    assert!(syl[1].word_end && !syl[0].word_end);
}

/// Each syllable as onset+nucleus+coda IPA, joined with "."; a stop's aspiration, when its front end
/// decides it, as ʰ (aspirated) or ˭ (unaspirated)
fn sung(text: &str) -> String {
    // aspiration with its length when the front end gives one: ʰ45 (45 ms), ʰ90
    let marked = |segs: &[Segment]| {
        segs.iter()
            .map(|s| {
                let asp = match (s.aspirated, s.vot) {
                    (Some(true), Some(v)) => format!("ʰ{}", (v * 1000.0).round()),
                    (Some(true), None) => "ʰ".into(),
                    (Some(false), _) => "˭".into(),
                    (None, _) => String::new(),
                };
                format!("{}{asp}", s.ipa)
            })
            .collect::<String>()
    };
    lyrics_to_syllables(text, &word).iter().map(|s| format!("{}{}{}", marked(&s.onset), s.nucleus.ipa, marked(&s.coda))).collect::<Vec<_>>().join(".")
}

#[test]
fn korean_step_stem_keeps_p_before_consonants_and_l_before_h() {
    for (text, expected) in [("밟다", "pʰ45ap.t˭a"), ("밟고", "pʰ45ap.k˭o"), ("밟는", "pʰ45am.nɯn"), ("밟히다", "pʰ45al.pʰ90i.da")] {
        assert_eq!(sung(text), expected, "{text}");
    }
}

#[test]
fn korean_stem_exceptions_preserve_liaison_and_unrelated_clusters() {
    for (text, expected) in [("읽다", "ik.t˭a"), ("읽어", "il.gʌ"), ("닭고기", "tʰ45ak.k˭o.gi"), ("밟아", "pʰ45al.ba"), ("넓어", "nʌl.bʌ"), ("여덟", "jʌ.dʌl")] {
        assert_eq!(sung(text), expected, "{text}");
    }
    let syllables = lyrics_to_syllables("읽고 밟히다", &word);
    assert_eq!(syllables.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["읽", "고", "밟", "히", "다"]);
    assert_eq!(syllables.iter().filter(|s| s.word_end).count(), 2);
    assert!(syllables.iter().all(|s| s.nucleus.dur.is_none()));
}

#[test]
fn hangul_sings_one_syllable_per_block_with_korean_sound_rules() {
    assert_eq!(sung("빵야"), "p˭aŋ.ja"); // ㅇ coda stays; tense ㅃ is voiceless and unaspirated
    assert_eq!(sung("먹어"), "mʌ.gʌ"); // a coda moves onto a silent ㅇ, voiced between vowels
    assert_eq!(sung("좋아"), "tɕo.a"); // ㅎ drops before a vowel; ㅈ is alveolo-palatal (fork: no aspiration of its own, tests/korean_jieut.rs)
    assert_eq!(sung("좋다"), "tɕo.tʰ90a"); // ㅎ + ㄷ aspirates
    assert_eq!(sung("국물"), "kʰ45uŋ.mul"); // nasalisation
    assert_eq!(sung("신라"), "ɕil.la"); // ㄴ + ㄹ is [ll]; ㅅ before i is [ɕ]
    assert_eq!(sung("없는"), "ʌm.nɯn"); // a two-letter coda simplifies, then nasalises
    assert_eq!(sung("학교"), "hak.k˭jo"); // tensing after an obstruent coda
    assert_eq!(sung("사랑해"), "sa.ɾaŋ.ɦɛ");
    assert_eq!(sung("닭"), "tʰ45ak");
    assert_eq!(sung("의사"), "ɰi.sa");
    // after a dropped ㅎ the consonant before it moves onto the silent ㅇ
    assert_eq!(sung("싫어"), "ɕi.ɾʌ"); // [시러]
    assert_eq!(sung("많아"), "ma.na"); // [마나]
    assert_eq!(sung("괜찮아"), "kʰ45wɛn.tɕʰ90a.na"); // [괜차나]
    assert_eq!(sung("싫니"), "ɕil.li"); // ㅀ before ㄴ: [실리]
    assert_eq!(sung("않는"), "an.nɯn"); // ㄶ before ㄴ: [안는]
    // ㄷ ㅌ before 이 palatalise
    assert_eq!(sung("같이"), "kʰ45a.tɕʰ90i"); // [가치]
    assert_eq!(sung("굳이"), "kʰ45u.dʑ˭i"); // [구지] (˭ on a voiced affricate, fork: the voice goes on through it)
}

#[test]
fn hangul_typed_as_jamo_sings_like_its_blocks() {
    // decomposed text (NFD: each block as its letters, conjoining jamo) used to be skipped whole,
    // so "한국 노래" sang nothing (#132)
    let nfd = "\u{1112}\u{1161}\u{11AB}\u{1100}\u{116E}\u{11A8} \u{1102}\u{1169}\u{1105}\u{1162}";
    assert_eq!(sung(nfd), sung("한국 노래"));
    let texts: Vec<String> = lyrics_to_syllables(nfd, &word).into_iter().map(|s| s.text).collect();
    assert_eq!(texts, ["한", "국", "노", "래"]);
    // a block with its final typed as a letter, and the sound rules across jamo blocks
    assert_eq!(sung("머\u{11A8}어"), sung("먹어"));
    // a block with a letter modern Korean dropped (here ㆍ) has no block and isn't read; the
    // blocks around it still are
    assert_eq!(sung("사\u{1105}\u{119E}\u{11B7} 노래"), sung("사 노래"));
}

#[test]
fn korean_stops_stay_three_ways_apart_word_initially() {
    // word-initially all three are voiceless: aspirated long, lax briefly, tense not at all
    // (불 fire, 풀 grass, 뿔 horn); they used to sing as pul, pul and bul
    assert_eq!(sung("불 풀 뿔"), "pʰ45ul.pʰ90ul.p˭ul");
    assert_eq!(sung("달 탈 딸"), "tʰ45al.tʰ90al.t˭al");
    assert_eq!(sung("가 카 까"), "kʰ45a.kʰ90a.k˭a");
    // inside a word: lax voiced between vowels, the other two as word-initially
    assert_eq!(sung("아기 아키 아끼"), "a.gi.a.kʰ90i.a.k˭i");
}

#[test]
fn lax_and_aspirated_stops_plan_different_aspiration() {
    use chimera::phonetics::planner::{PlanOptions, plan_utterance};
    // how long the folds stay apart after the release: the aspiration gesture's end
    let aspiration_end = |text: &str| {
        let s = &lyrics_to_syllables(text, &word)[0];
        let segs: Vec<Segment> = s.onset.iter().cloned().chain([Segment::new(&s.nucleus.ipa)]).chain(s.coda.iter().cloned()).collect();
        let plan = plan_utterance(&segs, &PlanOptions::default());
        plan.gestures.iter().find(|g| g.label.as_ref().map(|l| l.as_str()) == Some("aspiration")).map(|g| g.t1).unwrap()
    };
    let (lax, aspirated) = (aspiration_end("불"), aspiration_end("풀"));
    // the folds stay apart 45 ms longer for 풀: the difference its front end asked for
    assert!((aspirated - lax - 0.045).abs() < 1e-9, "lax {lax}, aspirated {aspirated}");
}

#[test]
fn text_after_a_letter_no_front_end_reads_is_kept() {
    // accented Latin letters aren't English's: they are skipped, the rest of the word still sings
    // (as before the router). A front end must never swallow what follows.
    let g2p = chimera::phonetics::english::EnglishG2P::new(); // letter-to-sound: reads any word
    let texts: Vec<String> = lyrics_to_syllables("Zürich über", &g2p).into_iter().map(|s| s.text).collect();
    assert!(texts.iter().any(|t| t == "rich") && texts.iter().any(|t| t == "ber"), "{texts:?}");
}

#[test]
fn hangul_keeps_its_spelling_and_mixes_with_english() {
    let syls = lyrics_to_syllables("twinkle 빵야 빵야, star", &word);
    let shown: Vec<(&str, bool, bool)> = syls.iter().map(|s| (s.text.as_str(), s.word_end, s.phrase_end)).collect();
    assert_eq!(
        shown,
        [("twin", false, false), ("kle", true, false), ("빵", false, false), ("야", true, false), ("빵", false, false), ("야", true, true), ("star", true, false)]
    );
}

#[test]
fn hand_written_syllables_may_leave_out_word_and_phrase_ends() {
    let s: chimera::phonetics::Syllable = serde_json::from_str(r#"{"text": "풀", "onset": [{"ipa": "p", "aspirated": true, "vot": 0.09}], "nucleus": {"ipa": "u"}, "coda": [{"ipa": "l"}]}"#).unwrap();
    assert!(!s.word_end && !s.phrase_end);
    assert_eq!(s.onset[0].vot, Some(0.09));
}

/// A front end that shares English's letters but reads only words in capitals (as pinyin reads
/// only words with tones).
struct Shouting;
impl chimera::phonetics::syllables::FrontEnd for Shouting {
    fn starts(&self, c: char) -> bool {
        c.is_ascii_alphabetic()
    }
    fn claims(&self, word: &str) -> bool {
        word.chars().all(|c| c.is_ascii_uppercase())
    }
    fn word(&self, word: &str) -> Vec<chimera::phonetics::Syllable> {
        vec![chimera::phonetics::Syllable { text: format!("!{word}"), nucleus: Segment::new("a"), ..Default::default() }]
    }
}

#[test]
fn a_declined_word_goes_to_the_next_front_end_and_nothing_is_lost() {
    use chimera::phonetics::syllables::{English, read_lyrics};
    let g2p = chimera::phonetics::english::EnglishG2P::new();
    let texts: Vec<String> = read_lyrics("HEY there LOUD", &[&Shouting, &English(&g2p)]).into_iter().map(|s| s.text).collect();
    assert_eq!(texts, ["!HEY", "there", "!LOUD"]);
    // the front end that declined a word can't claim a piece of it: "MIXed" is English's, not a
    // shouted "MIX" and "ed"
    let texts: Vec<String> = read_lyrics("MIXed", &[&Shouting, &English(&g2p)]).into_iter().map(|s| s.text).collect();
    assert!(texts.iter().all(|t| !t.starts_with('!')), "{texts:?}");
}

#[test]
fn th_joins_its_vowel_through_a_final_bansios_or_an_off_glide() {
    // fork (正音), user 2026-11-29: th + ɚ is one block (mother 머ᄃힺᇫ, as the ᄃힺᇫ), and they is
    // ᄃힻᇫ이, thigh ᄐힹᇫ이 (the off-glide follows as 이, not ᅙᅵ); before, both were 드ᇫ + a block with no consonant.
    // three keeps its own onset ᄛ (트ᇫᄛᅵ); that, think keep the pair (a final other than ㅿ).
    let path = format!("{}/../../public/data/cmudict.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let mut dict = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut dict).unwrap();
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&dict);
    let texts: Vec<String> = lyrics_to_syllables("mother author they thigh three that think", &g2p).into_iter().map(|s| s.jeongeum.unwrap_or(s.text)).collect();
    assert_eq!(
        texts,
        [
            "\u{BA38}",
            "\u{1103}\u{D7BA}\u{11EB}",
            "\u{110B}\u{119F}",
            "\u{1110}\u{D7BA}\u{11EB}",
            "\u{1103}\u{D7BB}\u{11EB}\u{C774}",
            "\u{1110}\u{D7B9}\u{11EB}\u{C774}",
            "\u{D2B8}\u{11EB}\u{111B}\u{1175}",
            "\u{B4DC}\u{11EB}\u{115F}\u{1162}\u{11C0}",
            "\u{D2B8}\u{11EB}\u{115F}\u{1175}\u{11BC}\u{314B}",
        ]
    );
}

#[test]
fn s_and_a_stop_closing_a_syllable_stay_loose_but_sp_is_one_block() {
    // fork (正音), user 2026-11-29: st sk stay 스ㅌ 스ㅋ (no two-consonant onsets like ᄹ); sp is 슾 (clasp 클ᄅᆞᅢ슾); a closing ts is ㅊ: under the block when that place is free (cats ᄏᆞᅢᆾ), else 츠 (hearts ᄒퟅᇫ츠), an s before it ㅅ (texts 텤ㅅ츠)
    let path = format!("{}/../../public/data/cmudict.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let mut dict = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut dict).unwrap();
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&dict);
    let texts: Vec<String> = lyrics_to_syllables("first desk clasp texts cats hearts", &g2p).into_iter().map(|s| s.jeongeum.unwrap_or(s.text)).collect();
    assert_eq!(
        texts,
        [
            "\u{1157}\u{1165}\u{11EB}\u{C2A4}\u{314C}",
            "\u{B370}\u{C2A4}\u{314B}",
            "\u{D074}\u{1105}\u{119E}\u{1162}\u{C2BE}",
            "\u{D164}\u{3145}\u{CE20}",
            "\u{110F}\u{119E}\u{1162}\u{11BE}",
            "\u{1112}\u{D7C5}\u{11EB}\u{CE20}",
        ]
    );
}

#[test]
fn english_stops_after_a_stress_and_the_american_tap() {
    // fork (正音), user 2026-11-29: p t k opening an unstressed syllable after a stressed one are
    // unaspirated, ㅃ ㄸ ㄲ (apple ᄋᆞᅢ쁠), after a final only when it holds ㆆ (pickle 피ᇹ끌; twinkle
    // 트윙클, napkin ᄂᆞᅢᇁ킨, doctor ᄃퟅᆿ터ᇫ stay); American t d there after a vowel are a tap, 초성 ㄹ
    // (city 씨리), with ᇹ before it after a stressed lax vowel (little 리ᇹ를, middle 미ᇹ를); no ᇹ under
    // a word-initial ㅆ, which holds ㆆ already (city 씨, system 씨).
    let path = format!("{}/../../public/data/cmudict.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let mut dict = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut dict).unwrap();
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&dict);
    let texts: Vec<String> = lyrics_to_syllables("apple happy pickle twinkle napkin doctor city little middle system", &g2p).into_iter().map(|s| s.jeongeum.unwrap_or(s.text)).collect();
    assert_eq!(
        texts,
        ["\u{110b}\u{119e}\u{1162}", "\u{c060}", "\u{1112}\u{119e}\u{1162}", "\u{c090}", "\u{1111}\u{1175}\u{11f9}", "\u{b04c}", "\u{d2b8}\u{c719}", "\u{d074}", "\u{1102}\u{119e}\u{1162}\u{11c1}", "\u{d0a8}", "\u{1103}\u{d7c5}\u{11bf}", "\u{1110}\u{1165}\u{11eb}", "\u{c528}", "\u{b9ac}", "\u{1105}\u{1175}\u{11f9}", "\u{b97c}", "\u{1106}\u{1175}\u{11f9}", "\u{b97c}", "\u{c528}", "\u{c2a4}\u{1110}\u{d7ba}\u{11b7}"]
    );
}

#[test]
fn british_english_under_the_top_slice() {
    // fork (正音), user 2026-11-29: ⊙ on reads English the British way and sings it so: no r after a
    // vowel (car, her; answer keeps its written ᇫ), near ends in ə, a written o said [ɑ] is [ɒ] (hot),
    // the bath words' æ is ɑ (bath, answer), and t stays t (water, city), no tap
    use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
    let path = format!("{}/../../public/data/cmudict.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let mut dict = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut dict).unwrap();
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&dict);
    set_marks(MARK_ARAE);
    let syl = lyrics_to_syllables("car near hot bath water city answer", &g2p);
    set_marks(0);
    let got: Vec<(String, String)> = syl.into_iter().map(|s| (s.jeongeum.unwrap_or(s.text), s.nucleus.ipa)).collect();
    let want = [("\u{110f}\u{d7c5}", "ɑ"), ("\u{b2c8}\u{c5b4}\u{11eb}", "ɪə"), ("\u{1112}\u{119f}\u{11c0}", "ɒ"), ("\u{1107}\u{d7c5}\u{11c0}\u{c2a4}", "ɑ"), ("\u{c6cc}", "ɔ"), ("\u{1110}\u{1165}\u{11eb}", "ə"), ("\u{c528}", "ɪ"), ("\u{d2f0}", "i"), ("\u{110b}\u{d7c5}\u{11ab}", "ɑ"), ("\u{1109}\u{1165}\u{11eb}", "ə")]; // ᄏퟅ 니어ᇫ ᄒᆟᇀ ᄇퟅᇀ스 워 터ᇫ 씨 티 ᄋퟅᆫ 서ᇫ
    assert_eq!(got, want.map(|(a, b)| (a.to_string(), b.to_string())));
}

#[test]
fn the_jeongeum_layer_rides_beside_the_spelling_and_only_to_the_page() {
    // fork (正音), user 2026-11-30: an English syllable keeps upstream's `text` (a piece of the
    // spelling, which upstream's tests and its TypeScript golden read) and carries its sound in 正音
    // in a second layer. Before, the 正音 replaced `text`, and the plugin's
    // an_edit_during_a_rebuild_reaches_the_rebuilt_core ("no") and syllables_match_typescript failed.
    let path = format!("{}/../../public/data/cmudict.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let mut dict = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut dict).unwrap();
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&dict);
    let syl = lyrics_to_syllables("no", &g2p);
    assert_eq!((syl[0].text.as_str(), syl[0].jeongeum.as_deref()), ("no", Some("노")));
    // a syllable's own JSON is upstream's, key for key; the page's copy has the layer
    let own = serde_json::to_value(&syl).unwrap();
    assert!(own[0].get("jeongeum").is_none(), "{own}");
    let page = serde_json::to_value(chimera::phonetics::ForPage(&syl)).unwrap();
    assert_eq!((page[0]["text"].as_str(), page[0]["jeongeum"].as_str()), (Some("no"), Some("노")));
    // and comes back from the page with it (the page hands syllables to the planner)
    let back: Vec<chimera::phonetics::Syllable> = serde_json::from_value(page).unwrap();
    assert_eq!(back, syl);
    // Hangul is typed in 正音 already: no second layer
    assert_eq!(lyrics_to_syllables("강", &g2p)[0].jeongeum, None);
}

#[test]
fn english_tton_holds_the_t_in_the_throat() {
    // fork (正音), user 2026-12-01: a vowel + tton is [ˈbʌʔn̩]: ᇹ under the vowel's block, then ㅌ + ㆍ + ㄴ
    // (button 버ᇹᄐᆞᆫ, cotton ᄏᆟᇹᄐᆞᆫ the British way, ᄏퟅᇹᄐᆞᆫ the American); told by the spelling, so
    // kitten and certain stay as they were
    use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
    let path = format!("{}/../../public/data/cmudict.txt.gz", env!("CARGO_MANIFEST_DIR"));
    let mut dict = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut dict).unwrap();
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&dict);
    let spell = |text: &str| -> Vec<String> { lyrics_to_syllables(text, &g2p).into_iter().map(|s| s.jeongeum.unwrap_or(s.text)).collect() };
    let us = spell("button cotton mutton buttons kitten certain");
    set_marks(MARK_ARAE);
    let uk = spell("button cotton");
    set_marks(0);
    let tn = "\u{1110}\u{119e}\u{11ab}"; // ᄐᆞᆫ
    assert_eq!(
        us,
        ["\u{1107}\u{1165}\u{11f9}", tn, "\u{110f}\u{d7c5}\u{11f9}", tn, "\u{1106}\u{1165}\u{11f9}", tn, "\u{1107}\u{1165}\u{11f9}", "\u{1110}\u{119e}\u{11ab}\u{1140}\u{1173}", "\u{110f}\u{1175}\u{11f9}", "\u{b978}", "\u{110a}\u{1165}\u{11eb}", "\u{b978}"]
    );
    assert_eq!(uk, ["\u{1107}\u{1165}\u{11f9}", tn, "\u{110f}\u{119f}\u{11f9}", tn]);
}

#[test]
fn british_dictionary_first_under_the_top_slice() {
    // fork (正音), user 2026-12-01: ⊙ on, a word is looked up in Britfone first (heritage [ˈherɪtɪdʒ], which the
    // American dictionary flattens to hɛɹətədʒ; tune and new keep their j), and a word it lacks is the American
    // dictionary's read the British way, as before (ontology). ⊙ off, nothing changes. Water keeps its ᇫ.
    use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
    let gz = |name: &str| {
        let path = format!("{}/../../public/data/{}", env!("CARGO_MANIFEST_DIR"), name);
        let mut s = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut s).unwrap();
        s
    };
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&gz("cmudict.txt.gz"));
    g2p.load_british(&gz("britfone.txt.gz"));
    let read = |text: &str| -> Vec<(String, String)> { lyrics_to_syllables(text, &g2p).into_iter().map(|s| (s.jeongeum.unwrap_or(s.text), s.nucleus.ipa)).collect() };
    let pairs = |want: &[(&str, &str)]| -> Vec<(String, String)> { want.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect() };
    set_marks(MARK_ARAE);
    let uk = read("heritage tune water ontology the");
    set_marks(0);
    let us = read("heritage");
    assert_eq!(
        uk,
        pairs(&[
            ("\u{d5e4}", "ɛ"),
            ("\u{111b}\u{1175}", "ɪ"),
            ("\u{d2f0}\u{110c}\u{119b}", "ɪ"), // 헤 ᄛᅵ 티ᄌᆛ (모음 없는 끝 dʒ 는 ᄌᆛ)
            ("\u{d2a0}", "u"),         // 튠
            ("\u{c6cc}", "ɔ"),
            ("\u{1110}\u{1165}\u{11eb}", "ə"), // 워 터ᇫ
            ("\u{110b}\u{119f}\u{11ab}", "ɒ"),
            ("\u{1110}\u{119f}\u{11af}", "ɒ"),
            ("\u{1105}\u{119e}\u{11f9}", "ə"),
            ("\u{c9c0}", "i"),                 // ᄋᆟᆫ ᄐᆟᆯ ᄅᆞᇹ 지
            ("\u{1103}\u{d7ba}\u{11eb}", "ə"), // ᄃힺᇫ
        ])
    );
    assert_eq!(us, pairs(&[("\u{d5e4}", "ɛ"), ("\u{111b}\u{119e}\u{11f9}", "ə"), ("\u{1105}\u{d7ba}\u{110c}\u{119b}", "ə")])); // 헤 ᄛᆞᇹ ᄅힺᄌᆛ (the American tap)
}

#[test]
fn small_words_lean_on_the_next_word() {
    // fork (正音), user 2026-12-01: with the top slice (⊙) on, the / to / into / do / for are read by the sound the
    // next word begins with: weak before a consonant (ðə tə ɪntə də fə), linking before a vowel (ði tu ɪntu du fəɹ).
    // The sound decides, not the letter (the hour, the university); the last word of a phrase keeps the
    // dictionary's form; ⊙ off, every word is the dictionary's, as upstream sings it
    use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
    let gz = |name: &str| {
        let path = format!("{}/../../public/data/{}", env!("CARGO_MANIFEST_DIR"), name);
        let mut s = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut s).unwrap();
        s
    };
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&gz("cmudict.txt.gz"));
    g2p.load_british(&gz("britfone.txt.gz"));
    let read = |marks: u8, text: &str| -> (String, String) {
        set_marks(marks);
        let s = lyrics_to_syllables(text, &g2p);
        set_marks(0);
        let ipa = |x: &chimera::phonetics::Syllable| format!("{}{}{}", x.onset.iter().map(|c| c.ipa.as_str()).collect::<String>(), x.nucleus.ipa, x.coda.iter().map(|c| c.ipa.as_str()).collect::<String>());
        (s.iter().map(ipa).collect::<Vec<_>>().join(" "), s.iter().map(|x| x.jeongeum.clone().unwrap_or_default()).collect::<Vec<_>>().join("|"))
    };
    let on = |text: &str| read(MARK_ARAE, text);
    for (text, ipa, jeongeum) in [
        ("the earth", "ði ɜθ", "\u{1103}\u{1174}\u{11eb}\u{7c}\u{c5cd}\u{c2a4}"), // 듸ᇫ 엍스
        ("the sun", "ðə sʌn", "\u{1103}\u{d7ba}\u{11eb}|\u{c36c}"),                           // ᄃힺᇫ 썬
        ("to eat", "tu it", "\u{d22c}\u{7c}\u{c78d}"),                              // 투 잍
        ("to go", "tə goʊ", "\u{1110}\u{119e}|\u{ace0}"),                                     // ᄐᆞ 고
        ("do you", "də ju", "\u{1103}\u{119e}|\u{c720}"),                                     // ᄃᆞ 유
        ("for a", "fəɹ ə", "\u{1157}\u{1165}\u{11eb}|\u{1159}\u{119e}"),                      // ᅗᅥᇫ ᅙᆞ
        ("for me", "fə mi", "\u{1157}\u{1165}\u{11eb}|\u{bbf8}"),                            // ᅗᅥᇫ 미
    ] {
        let got = on(text);
        assert_eq!((got.0.as_str(), got.1.as_str()), (ipa, jeongeum), "{text}: {}", got.1.escape_unicode());
    }
    assert_eq!(on("into a").0, "ɪn tu ə");
    assert_eq!(on("into the").0, "ɪn tə ðə");
    assert_eq!(on("do it").0, "du ɪt");
    assert_eq!(on("the hour").0, "ði aʊ ə");
    assert_eq!(on("the university").0.split(' ').next(), Some("ðə"));
    assert_eq!(on("what to do").0, "wɒt tə du"); // the last word of the phrase: strong
    assert_eq!(on("who is it for").0, "hu ɪz ɪt fɔ");
    assert_eq!(on("to, eat").0, "tu it"); // a comma between them: each as the dictionary has it
    assert_eq!(on("the, earth").0, "ðə ɜθ");
    assert_eq!(read(0, "the earth").0, "ðə ɝθ"); // ⊙ off: upstream's
    assert_eq!(read(0, "to go").0, "tu goʊ");
    assert_eq!(read(0, "for me").0, "fɔɹ mi");
}

#[test]
fn a_sonorant_before_schwa_keeps_its_own_block() {
    // fork (正音). A sonorant (ㄴ ㄹ ㅁ ㆁ ㅿ ᄛ) holds no ㆆ, so its ə is written with one only where there is room:
    // an open syllable takes ᇹ (gonna ᄀퟅ ᄂᆞᇹ). With a coda the sonorant is the block's onset and the coda sits under
    // it: moment 모ᄋᆗ ᄆᆞᆫㅌ. Until 2026-12-09 it was sent under the block before (모ᄋᆗᆷ ᄋᆞᆫㅌ), a rule the user had not
    // asked for, and after ɚ, whose block is full, it was dropped (measurement 메 ᅀᅧᇫ ᄋᆞᆫㅌ). ⊙ on, the same.
    use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
    let gz = |name: &str| {
        let path = format!("{}/../../public/data/{}", env!("CARGO_MANIFEST_DIR"), name);
        let mut s = String::new();
        std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&std::fs::read(&path).unwrap()[..]), &mut s).unwrap();
        s
    };
    let mut g2p = chimera::phonetics::english::EnglishG2P::new();
    g2p.load_dict(&gz("cmudict.txt.gz"));
    g2p.load_british(&gz("britfone.txt.gz"));
    let read = |marks: u8, text: &str| -> String {
        set_marks(marks);
        let s = lyrics_to_syllables(text, &g2p);
        set_marks(0);
        s.iter().map(|x| x.jeongeum.clone().unwrap_or_default()).collect::<Vec<_>>().join("|")
    };
    for (word, want) in [
        ("measurement", "\u{ba54}|\u{1140}\u{1167}\u{11eb}|\u{1106}\u{119e}\u{11ab}\u{314c}"), // 메 ᅀᅧᇫ ᄆᆞᆫㅌ
        ("government", "\u{ac70}|\u{112b}\u{1165}\u{11eb}|\u{1106}\u{119e}\u{11ab}\u{314c}"),  // 거 ᄫᅥᇫ ᄆᆞᆫㅌ
        ("moment", "\u{baa8}\u{110b}\u{1197}|\u{1106}\u{119e}\u{11ab}\u{314c}"),                 // 모ᄋᆗ ᄆᆞᆫㅌ
        ("woman", "\u{110b}\u{1197}|\u{1106}\u{119e}\u{11ab}"),                                    // ᄋᆗ ᄆᆞᆫ
        ("lemon", "\u{b808}|\u{1106}\u{119e}\u{11ab}"),                                             // 레 ᄆᆞᆫ
        ("pavement", "\u{d398}\u{c774}\u{3178}|\u{1106}\u{119e}\u{11ab}\u{314c}"),               // 페이ㅸ ᄆᆞᆫㅌ (as before)
    ] {
        assert_eq!(read(0, word), want, "{word}");
        assert_eq!(read(MARK_ARAE, word), want, "{word} (British)");
    }
    assert_eq!(read(0, "determine"), "\u{1103}\u{119e}|\u{1110}\u{1165}\u{11eb}|\u{1106}\u{119e}\u{11ab}"); // ᄃᆞ 터ᇫ ᄆᆞᆫ
    assert_eq!(read(0, "gonna"), "\u{1100}\u{d7c5}|\u{1102}\u{119e}\u{11f9}"); // ᄀퟅ ᄂᆞᇹ: the open syllable keeps its ᇹ
}
