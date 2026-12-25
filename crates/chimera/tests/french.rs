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
    // 正音 은 따로 실려 있다: 화면은 북쪽 조각이 켜졌을 때 이것을 보인다
    assert!(s.iter().all(|s| s.jeongeum.is_some()));
}

/// 완성형 한글을 자모로 푼다: 옛 받침이 붙은 블록 (리ᇦ) 은 자모로만 적히므로, 견줄 때 둘을 같은 꼴로 한다.
fn jamo(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let u = c as u32;
        if (0xAC00..=0xD7A3).contains(&u) {
            let i = u - 0xAC00;
            out.extend(char::from_u32(0x1100 + i / 588));
            out.extend(char::from_u32(0x1161 + (i % 588) / 28));
            if i % 28 != 0 {
                out.extend(char::from_u32(0x11A7 + i % 28));
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// 가사의 正音 을 낱말마다 이어 보인다 (음절은 ·, 낱말은 빈칸), 자모로 풀어서.
fn jeongeum(text: &str) -> String {
    let mut out = String::new();
    for s in syllables(text, MARK_FR) {
        out.push_str(s.jeongeum.as_deref().unwrap_or("?"));
        out.push(if s.word_end { ' ' } else { '·' });
    }
    jamo(out.trim_end())
}

#[test]
fn jeongeum_follows_the_users_french_table() {
    // french.hwpx: 모음 ㅏ ㅔ ㅐ ㅣ ㅗ ᆟ ㅜ ᆛ ᆚ ᆈ, schwa ㅢ, 비모음 받침 ㆁ, ch j gn 은 y계, p t k 는 ㅃ ㄸ ㄲ
    assert_eq!(jeongeum("Je n'sais pas ce qui m'arrive ce soir"), jamo("ᅀᅴᆫ 쌔 빠 씌 끼 맣·리ᇦ 씌 스와ᇶ"));
    assert_eq!(jeongeum("Tu es comme le vent qui fait chanter"), jamo("ᄄᆛ 애 ᄁᆟᆷ 릐 ᄫힺᇰ 끼 ᅗᅢ 셔ᇰ·떼"));
    // r: 낱말 안 모음 뒤는 받침 ㅎ + ㄹ, 자음 뒤는 그 자음 블록의 받침 ㅎ (+ 무성 자음 뒤면 초성 ㅎ: 틓후,
    // 2026-12-22), 첫머리는 ㅎ + ㄹ, 받침은 ᇶ
    assert_eq!(jeongeum("Je voudrais trouver l'amour"), jamo("ᅀᅴ ᄫᅮ·듷래 틓후·ᄫᅦ 라·무ᇶ"));
    assert_eq!(jeongeum("Car rien n'est gratuit"), jamo("까ᇶ ㅎ리야ᇰ 내 긓라·ᄐᆔ"));
    // l: 낱말 안 모음 사이는 받침 ㄹ + ㄹ, 모음 뒤 [j] 는 ᄋᆜ 블록
    assert_eq!(jeongeum("Caramels, bonbons et chocolats"), jamo("깧·라·맬 보ᇰ·보ᇰ 에 쇼·ᄁᆟᆯ·라"));
    assert_eq!(jeongeum("le soleil, la fille"), jamo("릐 ᄊᆟᆯ·래ᄋᆜ 라 ᅗᆜ"));
    // 반모음: 자음 + w 는 ㅡ 블록 + w계, ɥi 는 ㆌ
    assert_eq!(jeongeum("la première fois"), jamo("라 픟희·미얘ᇶ ㆄ와"));
    assert_eq!(jeongeum("Je suis une femme"), jamo("ᅀᅴ ᄉᆔ ᅀᆛᆫ ᅗᅡᆷ"));
    // 리에종으로 살아난 자음도 적는다
    assert_eq!(jeongeum("les étoiles"), jamo("레 ᅀᅦ·트왈"));
    // 귀로 들은 표기: Hélène 은 강세 있는 [i] 로 들려 ᅙᅵᆯ렌
    assert_eq!(jeongeum("Hélène"), jamo("ᅙᅵᆯ·렌"));
    // ㆆ 이 첫소리를 막으므로 앞 낱말의 l 이 넘어가지 않는다
    assert_eq!(jeongeum("Hélène, je m'appelle Hélène"), jamo("ᅙᅵᆯ·렌 ᅀᅴ 마·뺄 ᅙᅵᆯ·렌"));
}

#[test]
fn a_sentence_with_its_schwas_and_no_liaison() {
    // n'sais 의 n 은 je 의 받침, m'arrive 는 [ma.ʁiv]
    assert_eq!(read("Je n'sais pas ce qui m'arrive ce soir"), "ʒən.sɛ.pa.sə.ki.ma.ʁiv.sə.swaʁ");
}

#[test]
fn a_sung_e_muet_is_offered_before_a_consonant_only() {
    // 사용자 지정 2026-12-13: 작시법의 e caduc. 자음 앞의 끝 e 만 후보 (곡조에 음표가 남으면 화면이 넣는다)
    let e = |text: &str| -> Vec<Option<(String, String)>> {
        syllables(text, MARK_FR).iter().map(|s| s.mute_e.as_ref().map(|e| (e.onset.iter().map(|o| o.ipa.as_str()).collect::<String>(), e.jeongeum.clone().unwrap_or_default()))).collect()
    };
    let some = |o: &str, j: &str| Some((o.to_string(), j.to_string()));
    // comme les: m + ə, 正音 믜 (앞 음절은 ᄁᆟᆷ 그대로); autres 는 줄 끝이라 없다
    assert_eq!(e("comme les autres"), vec![some("m", "믜"), None, None, None]);
    // 모음 앞 (comme un) 은 앙셰느망, 줄 끝은 셈하지 않는다
    assert!(e("comme un").iter().all(Option::is_none));
    assert!(e("comme").iter().all(Option::is_none));
    // 자음 무리: reste là 는 t 만 넘어가고 앞 음절은 ㅎ래스 로 다시 적는다
    let s = syllables("reste là", MARK_FR);
    let r = s[0].mute_e.as_ref().unwrap();
    assert_eq!(r.onset.iter().map(|o| o.ipa.as_str()).collect::<String>(), "t");
    assert_eq!(r.mute_host.as_deref().map(jamo), Some(jamo("ㅎ래스")));
    // 동사 -ent (chantent [ʃɑ̃t]) 도 e muet
    assert!(syllables("elles chantent toujours", MARK_FR).iter().filter(|s| s.mute_e.is_some()).count() == 2);
}

#[test]
fn jeongeum_word_final_z_is_the_bare_letter() {
    // 사용자 지정 2026-12-22: 낱말 끝 z 는 터키어처럼 z 낱글자 ᅀ + 채움 (무성화 경향). 리에종으로 넘어가거나
    // 뒤에 schwa 가 붙으면 낱말 끝이 아니다
    assert_eq!(jeongeum("la rose"), jamo("라 ㅎ로ᅀᅠ"));
    assert_eq!(jeongeum("amoureuse"), jamo("아·뭏·ᄅᆚᅀᅠ"));
    assert_eq!(jeongeum("les étoiles"), jamo("레 ᅀᅦ·트왈"));
}

#[test]
fn jeongeum_r_before_w_is_written_once() {
    // 사용자 지정 2026-12-22: 전에는 r + w 에 흐 블록이 더 붙어 r 이 두 번 적혔다 (croissant 킇흐와ᄊힺᇰ).
    // 2026-12-22 21:32 갱신: p t k + r + [wa] 는 ㆅ + w계 한 블록, 유성 자음 + r + [wa] 는 받침 ㅎ + 초성 ㅇ (듷와),
    // 첫머리 fr + [wa] 는 받침 ㅎ + 초성 ㅎ (ᅗᅳᇂ화), 첫머리 r + w 는 ㅎ + 초성 ㄹ + w계
    assert_eq!(jeongeum("croissant"), jamo("크ᅘᅪ·ᄊힺᇰ"));
    assert_eq!(jeongeum("trois"), jamo("트ᅘᅪ"));
    assert_eq!(jeongeum("froid"), jamo("ᅗᅳᇂ화"));
    assert_eq!(jeongeum("droit"), jamo("듷와"));
    assert_eq!(jeongeum("roi"), jamo("ㅎ롸"));
}

#[test]
fn jeongeum_r_after_a_voiceless_consonant_is_initial_hieut() {
    // 사용자 지정 2026-12-22 저녁: 낱말 첫머리의 무성 파열음 p t k + r (pr- tr- cr-) 은 앞 자음 블록의 받침 ㅎ +
    // 초성 ㅎ. 첫머리 fr- 도 초성 ㅎ (fruit ᅗᅳᇂᄒᆔ), 다만 비모음 앞은 ㄹ (france ᅗᅳᇂᄅힺᇰ스; 21:32 갱신).
    // 낱말 안 (écrire 에킇리ᇶ), 유성 자음 뒤 (gratuit), 모음 사이 (Paris) 는 받침 ㅎ + 초성 ㄹ
    assert_eq!(jeongeum("prie"), jamo("픟히"));
    assert_eq!(jeongeum("trou"), jamo("틓후"));
    assert_eq!(jeongeum("écrire"), jamo("에·킇리ᇶ"));
    assert_eq!(jeongeum("fruit"), jamo("ᅗᅳᇂᄒᆔ"));
    assert_eq!(jeongeum("france"), jamo("ᅗᅳᇂᄅힺᇰ스"));
    assert_eq!(jeongeum("gratuit"), jamo("긓라·ᄐᆔ"));
    assert_eq!(jeongeum("Paris"), jamo("빻·리"));
}

#[test]
fn jeongeum_consonant_j_squeezes_across_a_liaison() {
    // 사용자 지정 2026-12-22: 홀로 선 낱말은 자음 ㅣ 블록 + y계, 리에종으로 이어지면 한 블록 (premier amour 먜)
    assert_eq!(jeongeum("premier"), jamo("픟희·미예"));
    assert_eq!(jeongeum("bien"), jamo("비야ᇰ"));
    assert!(jeongeum("premier amour").starts_with(&jamo("픟희·먜 ")));
}

#[test]
fn jeongeum_tj_s_qu_and_zj() {
    // 사용자 지정 2026-12-13: t+j = ㅊ + y계 (춍), 자음 앞 s = 스 블록, qu + ɛ = 꺠 (2026-12-25 전에는 퀘), z+j = ㅿ + y계 한 블록
    assert_eq!(jeongeum("question"), jamo("꺠스·쵸ᇰ"));
    assert_eq!(jeongeum("quel"), jamo("꺨"));
    assert_eq!(jeongeum("tiens"), jamo("챠ᇰ"));
    assert_eq!(jeongeum("reste"), jamo("ㅎ래스트"));
    assert_eq!(jeongeum("les yeux bleus"), jamo("레 ᅀퟂ 블ᄅᆚ"));
    // 철자 -il -ill 의 [ij] 는 ᆜ (사용자 지정 2026-12-13); -eil -ail -euil 의 [ɛj] [aj] [œj] 는 뒤에 ᄋᆜ
    // 블록 (사용자 지정 2026-12-14)
    assert_eq!(jeongeum("la fille"), jamo("라 ᅗᆜ"));
    assert_eq!(jeongeum("famille"), jamo("ᅗᅡ·ᄆᆜ"));
    assert_eq!(jeongeum("bataille"), jamo("바·따ᄋᆜ"));
    assert_eq!(jeongeum("feuille"), jamo("ᅗᆈᄋᆜ"));
    assert_eq!(jeongeum("fauteuil"), jamo("ᅗᅩ·ᄄᆈᄋᆜ"));
    assert_eq!(jeongeum("travail"), jamo("틓하·ᄫᅡᄋᆜ"));
    // font 은 t 로 잇는다
    assert_eq!(read("font un"), "fɔ\u{303}.tœ\u{303}");
}

#[test]
fn un_um_eun_are_oe_nasal() {
    // 사용자 지정 2026-12-12: un um eun 으로 적은 비모음은 [œ̃] (사전은 [ɛ̃] 으로만 적는다), in ain 은 [ɛ̃] 그대로
    assert_eq!(read("un parfum brun"), "œ\u{303}.paʁ.fœ\u{303}.bʁœ\u{303}");
    assert_eq!(read("vin"), "vɛ\u{303}");
}

#[test]
fn liaison_puts_the_consonant_at_the_start_of_the_next_word() {
    assert_eq!(read("Les enfants ont un ami chez eux"), "le.zɒ\u{303}.fɒ\u{303}.ɔ\u{303}.œ\u{303}.na.mi.ʃe.zø");
    assert_eq!(read("c'est un grand homme"), "sɛ.tœ\u{303}.gʁɒ\u{303}.tɔm");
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
fn helene_is_heard_with_a_glottal_onset_and_i() {
    // 사용자 지정 2026-12-12: [ʔi.lɛn], 앞 낱말의 자음이 넘어오지 않고 리에종도 하지 않는다
    assert_eq!(read("je m'appelle Hélène"), "ʒə.ma.pɛl.ʔi.lɛn");
    assert_eq!(read("les Hélène"), "le.ʔi.lɛn");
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
    // 모음 글자 하나 + 소리 없는 끝 자음: 그 앞 e 는 [e] (les 가 릐 로 나오던 것), est es 는 [ɛ], le de 는 schwa
    for (w, want) in [("les", "l e"), ("des", "d e"), ("ces", "s e"), ("chez", "ʃ e"), ("nez", "n e"), ("et", "e"), ("est", "ɛ"), ("es", "ɛ"), ("le", "l ə"), ("de", "d ə")] {
        assert_eq!(p(w), want, "{w}");
    }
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





/// 여러 낱말의 正音 을 한꺼번에 견준다.
fn spells(cases: &[(&str, &str)]) {
    for (text, want) in cases {
        assert_eq!(jeongeum(text), jamo(want), "{text}");
    }
}

#[test]
fn jeongeum_a_final_re_is_rieul_hieut() {
    // 사용자 지정 2026-12-25: 낱말 끝 자음 + re 는 [ʀ] 의 표기 ㄹㅎ. 철자가 -re 면 사전의 끝 schwa 와 상관없고 (mètre),
    // -res 는 사전에 schwa 가 없을 때만 (mètres), 있으면 릐 (livres). 자음 + r 이 아니면 그대로 (genre terre)
    spells(&[
        ("livre", "리ᄫᅳᆯ흐"),
        ("mètre", "매·틀흐"),
        ("mètres", "매틀흐"),
        ("ombre", "오ᇰ블흐"),
        ("nombre", "노ᇰ·블흐"),
        ("prendre", "픟ᄒힺᇰ들흐"),
        ("vendre", "ᄫힺᇰ·들흐"),
        ("notre", "ᄂᆟ·틀흐"),
        ("livres", "리·ᄫᅳᇂ릐"),
        ("genre", "ᅀᅧᇰ흐"),
        ("terre", "때ᇶ"),
    ]);
    // 모음으로 시작하는 낱말 앞: 틀 은 앞 낱말에 남고 r 은 뒤 모음의 초성 ㅎ. 소리는 그대로 뒤 음절에 넘어간다
    spells(&[("quatre amis", "까틀 하·미"), ("entre eux", "ᄋힺᇰ틀 ᄒᆚ"), ("livre ouvert", "리ᄫᅳᆯ 후·ᄫᅢᇶ")]);
    assert_eq!(read("quatre amis"), "ka.tʁa.mi");
    // 노래에서 끝 e 를 음표로 부르는 칸도 ㄹ흐 (사용자 지정 2026-12-25 16:35)
    let s = syllables("livre rouge", MARK_FR);
    assert_eq!(s[0].jeongeum.as_deref().map(jamo), Some(jamo("리ᄫᅳᆯ흐")));
    let e = s[0].mute_e.as_ref().unwrap();
    assert_eq!((e.mute_host.as_deref().map(jamo), e.jeongeum.as_deref().map(jamo)), (Some(jamo("리")), Some(jamo("ᄫᅳᆯ흐"))));
}

#[test]
fn jeongeum_r_and_glides_as_in_the_keyboard() {
    // 사용자 지정 2026-12-25: fr + w계 는 낱말 안에서도 ㅎ + ㅎ, p t k + r 은 [wa] 만이 아니라 w계 모두 ㆅ 한 블록.
    // 유성 자음 뒤는 w계 모두 받침 ㅎ + ㅇ (groin, droit)
    spells(&[("effroi", "에·ᅗᅳᇂ화"), ("trouait", "트ᅘᅫ"), ("groin", "긓와ᇰ")]);
    // 낱말 안 p t k + r + [ɥi] 는 받침 ㄹ + ㅎ, 첫머리와 s 뒤는 그대로
    spells(&[("construire", "꼬ᇰ스·틀ᄒᆔᇶ"), ("truite", "틓ᄒᆔᇀ"), ("stress", "스틓랫")]);
}

#[test]
fn jeongeum_ch_j_i_final_gn_and_que() {
    // 사용자 지정 2026-12-25: [ʃ] [ʒ] + [i] 는 ᆜ ([s] [z] 는 ㅣ), 낱말 끝 [ɲ] 은 ᄂퟃ, que 는 t d 앞에서 ᄁᆜ
    spells(&[("agile", "아·ᅀᆜᆯ"), ("bougie", "부·ᅀᆜ"), ("asile", "아·ᅀᅵᆯ"), ("cogne", "ᄁᆟᄂퟃ"), ("connu", "ᄁᆟ·ᄂᆛ")]);
    spells(&[("que tu", "ᄁᆜ ᄄᆛ"), ("que des", "ᄁᆜ 데"), ("que je", "끠 ᅀᅴ"), ("que", "끠")]);
    // 낱말 끝 v 는 정키에서는 받침 그대로 (정음키는 낱자 ㅸ)
    spells(&[("rêve", "ㅎ래ᇦ")]);
}

#[test]
fn a_consonant_the_dictionary_gives_only_the_plural_is_silent() {
    // 사용자 지정 2026-12-25: bancs [bɑ̃k] laits [lɛt] 는 사전의 잘못, 단수의 소리로. 표기만이 아니라 소리도 바뀐다
    for (one, many) in [("banc", "bancs"), ("tabac", "tabacs"), ("lait", "laits"), ("fusil", "fusils")] {
        assert_eq!(read(many), read(one));
        assert_eq!(jeongeum(many), jeongeum(one));
    }
    // 복수 -s 를 [z] 로 잇지도 않는다. 단수에도 있는 끝소리는 그대로 (parcs)
    assert_eq!(read("laits et"), "lɛ.e");
    assert_eq!(read("parcs"), "paʁk");
}

#[test]
fn jeongeum_k_g_before_a_front_vowel_are_palatal() {
    // 사용자 지정 2026-12-25 (정음키 1c1e151 과 같게): 사전의 [c] [ɟ], 그리고 [i e ɛ ɛ̃] 앞의 k g 는 끼 기 + 모음 한 블록.
    // 전의 퀘 (quel question) 를 대신한다. 앞 낱말의 k 가 넘어온 자리 (avec elle) 도 같다
    spells(&[("raquette", "ㅎ라·꺹"), ("qu'elle", "꺨"), ("quai", "꼐"), ("qui", "끼"), ("guerre", "걔ᇶ"), ("avec elle", "아·ᄫᅢ 꺨")]);
    // 뒷모음과 un 앞은 그대로
    spells(&[("qu'un", "ᄁᆟᇰ"), ("que", "끠")]);
    // 낱말로 정한 것: dominicain- 의 ni 는 ᄂᆜ, quinze 의 끝 z 는 ᅀᅳ (뒤로 넘어가면 규칙대로)
    spells(&[("dominicain", "ᄃᆟ·미·ᄂᆜ·꺄ᇰ"), ("dominicaine", "ᄃᆟ·미·ᄂᆜ·꺤"), ("quinze", "꺄ᇰᅀᅳ"), ("quinze ans", "꺄ᇰ ᅀힺᇰ")]);
    // 소리는 k g 그대로, bouquets 는 사전의 잘못 ([bukt]) 이라 단수의 소리
    assert_eq!(read("quel"), "kɛl");
    assert_eq!(read("bouquets"), "bu.kɛ");
}
