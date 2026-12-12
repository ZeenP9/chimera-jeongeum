//! 프랑스어 처리기: 동쪽·서쪽 조각이 함께 켜졌을 때만 (MARK_FR) 로마자를 프랑스어로 읽는다, 사전과 철자 규칙, 프랑스어 모음표,
//! 리에종 (french_liaison.rs 의 판정을 소리로), 앙셰느망, 낱말 끝 schwa, 그리고 부를 수 있는 계획이 나오는지.
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::french::spell;
use chimera::phonetics::jeongeum::{MARK_ARAE, MARK_EU, MARK_FR, MARK_I, set_marks};
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::planner::{expand, is_vowel};
use chimera::phonetics::sing::{SongOptions, SungNote, plan_song};
use chimera::phonetics::syllables::{Lang, lyrics_in};
use chimera::phonetics::{Segment, Syllable};

/// 사전에서 이 시험에 쓰는 낱말만 뽑은 것 (public/data/french.txt.gz 의 줄 그대로).
const WORDS: &str = include_str!("french_words.tsv");

fn lexicon() -> MandarinLexicon {
    let mut l = MandarinLexicon::new();
    l.french.load(WORDS);
    l
}

fn syllables(text: &str, marks: u8) -> Vec<Syllable> {
    set_marks(marks);
    let out = lyrics_in(text, &EnglishG2P::new(), &lexicon(), Lang::En);
    set_marks(0);
    out
}

/// 음절마다 소리를 보통의 IPA 로: 프랑스어 모음표 표시 (ᶠ) 는 떼고, 비모음은 물결표, schwa 는 ə.
fn ipa(s: &Syllable) -> String {
    let one = |x: &Segment| {
        let base = match x.ipa.as_str() {
            "ɵø\u{31e}" => "ə".to_string(),
            "ɒᶠ" => "ɒ".to_string(),
            other => other.replace(['ᶠ', 'ⁿ'], ""),
        };
        if x.nasalized == Some(true) { format!("{base}\u{303}") } else { base }
    };
    s.onset.iter().chain([&s.nucleus]).chain(&s.coda).map(one).collect()
}

/// 가사를 프랑스어로 읽어 (MARK_FR) 음절을 점으로, 구절을 | 로 이어 보인다.
fn read(text: &str) -> String {
    let mut out = String::new();
    for s in syllables(text, MARK_FR) {
        out.push_str(&ipa(&s));
        out.push_str(if s.phrase_end { " | " } else { "." });
    }
    out.trim_end_matches([' ', '|', '.']).to_string()
}

#[test]
fn latin_script_is_french_only_with_the_french_bit() {
    // 화면은 동쪽·서쪽 조각이 함께 켜졌을 때 MARK_FR 하나를 보낸다 (두 조각의 읽기 MARK_I · MARK_EU 는 보내지 않는다)
    let french = |marks| syllables("les amis", marks).iter().any(|s| s.nucleus.ipa.contains('ᶠ'));
    assert!(french(MARK_FR));
    assert!(french(MARK_FR | MARK_ARAE));
    assert!(!french(0));
    assert!(!french(MARK_I));
    assert!(!french(MARK_EU));
    assert!(!french(MARK_ARAE));
}

#[test]
fn accented_words_are_french_and_not_pinyin() {
    assert_eq!(read("mère, été, où"), "mɛʁ | e.te | u");
}

#[test]
fn other_scripts_keep_their_own_front_ends() {
    let s = syllables("les 빵 amis", MARK_FR);
    assert_eq!(s.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["les", "빵", "a", "mis"]);
    assert!(!s[1].nucleus.ipa.contains('ᶠ'));
}

#[test]
fn the_page_shows_the_spelling() {
    let s = syllables("Aujourd'hui l'hôtel est petit", MARK_FR);
    assert_eq!(s.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["Au", "jourd'", "hui", "l'hô", "tel", "est", "pe", "tit"]);
    assert!(s.iter().all(|s| s.jeongeum.is_none()));
}

#[test]
fn a_sentence_with_its_schwas_and_no_liaison() {
    // n'sais 의 n 은 je 의 받침, m'arrive 는 [ma.ʁiv]
    assert_eq!(read("Je n'sais pas ce qui m'arrive ce soir"), "ʒən.sɛ.pa.sə.ki.ma.ʁiv.sə.swaʁ");
}

#[test]
fn liaison_puts_the_consonant_at_the_start_of_the_next_word() {
    assert_eq!(read("Les enfants ont un ami chez eux"), "le.zɒ\u{303}.fɒ\u{303}.ɔ\u{303}.ɛ\u{303}.na.mi.ʃe.zø");
    assert_eq!(read("c'est un grand homme"), "sɛ.ɛ\u{303}.gʁɒ\u{303}.tɔm");
    assert_eq!(read("les héros"), "le.e.ʁo");
    assert_eq!(read("les yeux bleus"), "le.zjø.blø");
    // 비모음은 그대로 잇는다 (ton âme), bon 은 풀린다
    assert_eq!(read("ton âme"), "tɔ\u{303}.nam");
    assert_eq!(read("bon appétit"), "bɔ.na.pe.ti");
    // premier 의 e 는 ɛ, dix 의 [s] 는 살아난 [z] 가 대신한다
    assert_eq!(read("mon premier ami"), "mɔ\u{303}.pʁə.mjɛ.ʁa.mi");
    assert_eq!(read("dix enfants"), "di.zɒ\u{303}.fɒ\u{303}");
    assert_eq!(read("de temps en temps"), "də.tɒ\u{303}.zɒ\u{303}.tɒ\u{303}");
    // ne 하나는 plus 하나에: 뒤의 plus 는 비교급
    assert_eq!(read("ils ne sont plus ici, mais on est plus heureux"), "il.nə.sɔ\u{303}.ply.i.si | mɛ.ɔ\u{303}.nɛ.ply.zø.ʁø");
}

#[test]
fn hyphenated_words_link_inside() {
    assert_eq!(read("est-il"), "ɛ.til");
    assert_eq!(read("a-t-il mangé"), "a.til.mɒ\u{303}.ʒe");
    assert_eq!(read("vas-y"), "va.zi");
    assert_eq!(read("peut-être"), "pø.tɛ.tʁə");
}

#[test]
fn a_final_consonant_moves_onto_the_next_vowel() {
    assert_eq!(read("il arrive avec elle"), "i.la.ʁi.va.vɛ.kɛl");
    assert_eq!(read("l'hôtel est petit"), "lɔ.tɛ.lɛ.pə.ti");
    // h aspiré 앞에서는 넘어가지 않는다
    assert_eq!(read("quatre héros"), "ka.tʁə.e.ʁo");
    // 구두점을 건너서도 넘어가지 않는다
    assert_eq!(read("il, elle"), "il | ɛl");
}

#[test]
fn a_final_schwa_goes_before_a_vowel_and_stays_otherwise() {
    assert_eq!(read("quatre amis"), "ka.tʁa.mi");
    assert_eq!(read("une autre idée"), "y.no.tʁi.de");
    assert_eq!(read("quatre garçons"), "ka.tʁə.gaʁ.sɔ\u{303}");
    // 리에종으로 이을 때는 남는다
    assert_eq!(read("les autres oiseaux"), "le.zo.tʁə.zwa.zo");
    let s = syllables("quatre amis", MARK_FR);
    assert_eq!(s.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["quatre", "a", "mis"]);
}

#[test]
fn words_the_dictionary_lacks_are_read_by_spelling() {
    let p = |w: &str| spell(w).join(" ");
    assert_eq!(p("avancez"), "a v ɑ\u{303} s e");
    assert_eq!(p("rêvais"), "ʁ ɛ v ɛ");
    assert_eq!(p("chantaient"), "ʃ ɑ\u{303} t ɛ");
    assert_eq!(p("dormons"), "d ɔ ʁ m ɔ\u{303}");
    assert_eq!(p("mangent"), "m ɑ\u{303} ʒ");
    assert_eq!(p("doucement"), "d u s ə m ɑ\u{303}");
    assert_eq!(p("ils"), "i l");
    assert_eq!(p("travaille"), "t ʁ a v a j");
    assert_eq!(p("chanson"), "ʃ ɑ\u{303} s ɔ\u{303}");
    assert_eq!(p("guitare"), "ɡ i t a ʁ");
    assert_eq!(p("question"), "k ɛ s t j ɔ\u{303}");
    // 사전이 없어도 문장이 읽힌다
    set_marks(MARK_FR);
    let s = lyrics_in("vous avancez", &EnglishG2P::new(), &MandarinLexicon::new(), Lang::En);
    set_marks(0);
    assert_eq!(s.iter().map(ipa).collect::<Vec<_>>().join("."), "vu.za.vɒ\u{303}.se");
}

#[test]
fn every_french_vowel_is_in_the_french_chart_for_every_body() {
    for body in [BodyMix::MALE, BodyMix::FEMALE, BodyMix::CHILD] {
        for v in ["iᶠ", "eᶠ", "ɛᶠ", "aᶠ", "ɔᶠ", "oᶠ", "uᶠ", "yᶠ", "øᶠ", "œᶠ", "ɒᶠ", "ɛᶠⁿ", "ɔᶠⁿ", "ɵø\u{31e}", "ɨɵ"] {
            assert!(is_vowel(v, body), "{v}");
        }
    }
    // schwa 는 ɵ 에서 ø̞ 로 미끄러지는 한 모음이고, 두 끝 모두 모음표에 있다
    let parts = expand("ɵø\u{31e}").unwrap();
    assert!(parts.iter().all(|p| is_vowel(p, BodyMix::FEMALE)));
    let s = syllables("je", MARK_FR);
    assert_eq!(s[0].closing, Some(1.0));
}

#[test]
fn a_french_line_plans_into_a_song() {
    set_marks(MARK_FR);
    let syls = lyrics_in("Les enfants ont un ami chez eux", &EnglishG2P::new(), &lexicon(), Lang::En);
    let notes: Vec<SungNote> = syls.into_iter().enumerate().map(|(i, syl)| SungNote { midi: 60.0 + (i % 5) as f64, beats: 1.0, syl }).collect();
    let plan = plan_song(&notes, &SongOptions { bpm: 120.0, ..Default::default() });
    set_marks(0);
    assert!(plan.end > 3.0);
    assert!(plan.gestures.len() > 20);
}
