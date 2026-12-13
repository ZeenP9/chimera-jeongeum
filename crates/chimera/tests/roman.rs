//! fork (正音): the Latin-letter layer (`Syllable::roman`, roman.rs; 사용자 지정 2026-12-10). With the top
//! slice (⊙) off and another slice of the 正音 switch on, the page shows it: pinyin, Jyutping, Tâi-lô,
//! Hepburn, IAST. And the kanji among kana, which keep their place as silent syllables.
use chimera::anatomy::human::BodyMix;
use chimera::phonetics::Syllable;
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::jeongeum::{
    HAN_TONES_BEIJING, HAN_TONES_CANTONESE, HAN_TONES_DEFAULT, HAN_TONES_DONGBEI, HAN_TONES_HAKKA, HAN_TONES_MINNAN, HAN_TONES_MUTED, JeongeumHan, set_han_tones,
};
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::sing::{SongOptions, SungNote, plan_note_on, plan_song, silent, NoteOnOptions};
use chimera::phonetics::syllables::{lyrics_to_syllables, read_lyrics};

fn roman(syls: &[Syllable]) -> Vec<&str> {
    syls.iter().map(|s| s.roman.as_deref().unwrap_or("-")).collect()
}

/// Han characters: pinyin. The tone marks are there while a region's tones are sung and gone in
/// tone-mute (the page's default), so the spelling says whether the melody carries tones.
#[test]
fn han_characters_are_spelled_in_pinyin_marked_only_while_tones_are_sung() {
    let mut l = MandarinLexicon::new();
    l.load("你\tni3\n好\thao3\n女\tnv3\n玩\twan2\n儿\ter2\n中\tzhong1\n国\tguo2\n");
    let read = |text: &str| read_lyrics(text, &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_DEFAULT);
    assert_eq!(roman(&read("你好中国女")), ["ni", "hao", "zhong", "guo", "nü"], "tone-mute: no marks");
    set_han_tones(HAN_TONES_BEIJING);
    // 你好 is sung ní hǎo (the third-tone sandhi) and written nǐ hǎo, as pinyin is
    let toned = read("你好中国女");
    assert_eq!(roman(&toned), ["nǐ", "hǎo", "zhōng", "guó", "nǚ"]);
    assert_eq!(roman(&read("玩儿")), ["wánr"], "erhua is the r after its syllable");
    // the character and the 正音 stay where they were
    assert_eq!(toned.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["你", "好", "中", "国", "女"]);
    assert!(toned.iter().all(|s| s.jeongeum.is_some()));
    set_han_tones(HAN_TONES_DEFAULT);
}

/// A region with its own tone classes spells the class the character has there.
#[test]
fn a_mandarin_region_spells_its_own_tone_class() {
    let mut l = MandarinLexicon::new();
    l.load("国\tguo2\n");
    l.load_region(HAN_TONES_DONGBEI, "国\t23\n");
    set_han_tones(HAN_TONES_DONGBEI);
    let syls = read_lyrics("国", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_DEFAULT);
    assert_eq!(roman(&syls), ["guǒ"]);
}

/// 越: Jyutping, with its tone number while tones are sung. 閩: Tâi-lô with Tâi-lô's tone numbers,
/// the syllable's own tone (not the sandhi tone it is sung with). 客家: the character with its IPA.
#[test]
fn the_southern_regions_are_spelled_in_their_own_romanizations() {
    let mut l = MandarinLexicon::new();
    l.load("银\tyin2\n行\txing2\n国\tguo2\n天\ttian1\n我\two3\n");
    l.cantonese.load("银\tngan4\n行\thang4\n国\tgwok3\n银行\tngan4 hong4\n");
    l.minnan.load("国\tkok7\n天\ttʰien1\n");
    l.hakka.load("国\tkuet7\n天\ttʰian1\n");
    let read = |text: &str| read_lyrics(text, &[&JeongeumHan(&l)]);

    set_han_tones(HAN_TONES_CANTONESE);
    assert_eq!(roman(&read("银行国")), ["ngan4", "hong4", "gwok3"]);
    set_han_tones(HAN_TONES_CANTONESE + HAN_TONES_MUTED);
    assert_eq!(roman(&read("银行国")), ["ngan", "hong", "gwok"], "tone-mute: no tone numbers");

    set_han_tones(HAN_TONES_MINNAN);
    // 天 before 国 is sung with its sandhi tone and spelled with its own (陰平 1); 陰入 is Tâi-lô's 4
    assert_eq!(roman(&read("天国")), ["thian1", "kok4"]);
    // a character the 閩 table lacks is read as 北京 does, without tones: bare pinyin
    assert_eq!(roman(&read("我")), ["wo"]);
    set_han_tones(HAN_TONES_MINNAN + HAN_TONES_MUTED);
    assert_eq!(roman(&read("天国")), ["thian", "kok"]);

    set_han_tones(HAN_TONES_HAKKA);
    assert_eq!(roman(&read("天国")), ["天(tʰian)", "国(kuet)"]);
    set_han_tones(HAN_TONES_DEFAULT);
}

/// Kana: Hepburn, a cell a mora.
#[test]
fn kana_are_spelled_in_hepburn() {
    use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
    let g2p = EnglishG2P::new();
    let read = |text: &str| lyrics_to_syllables(text, &g2p);
    // ⊙ off (사용자 지정 2026-12-12): kana are upstream's (japanese.rs), one note a mora, ん and っ
    // notes of their own; the layer this switch state shows is Hepburn, a cell a note
    set_marks(0);
    assert_eq!(roman(&read("さくら")), ["sa", "ku", "ra"]);
    assert_eq!(roman(&read("しちつふじず")), ["shi", "chi", "tsu", "fu", "ji", "zu"]);
    assert_eq!(roman(&read("きょう")), ["kyo", "o"], "a long vowel's mora is its vowel again");
    assert_eq!(roman(&read("しゃちょう")), ["sha", "cho", "o"]);
    assert_eq!(roman(&read("きって")), ["ki", "t", "te"], "っ's note is the doubled consonant");
    assert_eq!(roman(&read("まっちゃ")), ["ma", "t", "cha"]);
    assert_eq!(roman(&read("にほん")), ["ni", "ho", "n"], "ん is a note of its own");
    assert_eq!(roman(&read("コーヒー")), ["ko", "o", "hi", "i"]);
    assert_eq!(roman(&read("を")), ["o"]);
    assert_eq!(roman(&read("でかけよう やゆよ")), ["de", "ka", "ke", "yo", "o", "ya", "yu", "yo"], "y alone: not yyo (07fb9c3)");
    assert_eq!(roman(&read("ファイト")), ["fa", "i", "to"]);
    let s = read("さくら");
    assert_eq!(s.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["さ", "く", "ら"]);
    assert_eq!(s[0].jeongeum, None, "⊙ off: no 正音 layer, the sound is upstream's");
    // ⊙ on: the book's 正音 reader (jeongeum_kana.rs), ん and っ in the coda of the mora before
    set_marks(MARK_ARAE);
    assert_eq!(roman(&read("きって")), ["kit", "te"], "the small tsu doubles the next consonant");
    assert_eq!(roman(&read("にほん")), ["ni", "hon"], "ん closes the mora before");
    let s = read("さくら");
    assert_eq!(s.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["さ", "く", "ら"]);
    assert_eq!(s[0].jeongeum.as_deref(), Some("사"));
    set_marks(0);
}

/// Devanagari: IAST, a cell an akshara; a consonant with a virama closes the syllable before.
#[test]
fn devanagari_is_spelled_in_iast() {
    let g2p = EnglishG2P::new();
    let read = |text: &str| lyrics_to_syllables(text, &g2p);
    assert_eq!(roman(&read("भारत")), ["bhā", "ra", "ta"]);
    assert_eq!(roman(&read("गांधी")), ["gāṃ", "dhī"]);
    assert_eq!(roman(&read("धर्म")), ["dhar", "ma"]);
    assert_eq!(roman(&read("कृष्ण")), ["kṛ", "ṣṇa"], "a syllabic ṛ passes the cluster on");
    assert_eq!(roman(&read("शक्तिः")), ["śak", "tiḥ"]);
    assert_eq!(roman(&read("ज्ञान")), ["jñā", "na"], "a cluster that starts the word stays its onset");
    assert_eq!(roman(&read("आङ्ग्लेय")), ["āṅ", "gle", "ya"], "one coda consonant, the rest start the next cell");
    assert_eq!(roman(&read("संस्कृत")), ["saṃ", "skṛ", "ta"], "after anusvāra the cluster starts the next cell");
    assert_eq!(roman(&read("णस्य")), ["ṇa", "sya"], "a retroflex cell passes its coda on");
    assert_eq!(roman(&read("ॐ")), Vec::<&str>::new());
}

/// Latin-script lyrics have no such layer: the page shows them as spelled.
#[test]
fn latin_script_lyrics_stay_as_spelled() {
    let g2p = EnglishG2P::new();
    for text in ["twinkle little star", "żółć się"] {
        assert!(lyrics_to_syllables(text, &g2p).iter().all(|s| s.roman.is_none()), "{text}");
    }
}

/// Kanji among kana that nothing reads (사용자 지정 2026-12-10; 2026-12-13: no reading in the lyrics and none in
/// the dictionary, here none loaded). Each keeps its place as a silent syllable: the character as written,
/// and `君(?)` in the layers a slice shows, asking for its reading (japanese_kanji.rs reads them).
#[test]
fn kanji_among_kana_keep_their_place_as_silent_syllables() {
    let g2p = EnglishG2P::new();
    let mut zh = MandarinLexicon::new();
    zh.load("君\tjun1\n名\tming2\n");
    let read = |text: &str| chimera::phonetics::syllables::lyrics_to_syllables_with(text, &g2p, &zh);
    let syls = read("君の名は");
    assert_eq!(syls.iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["君", "の", "名", "は"]);
    assert_eq!(syls.iter().map(silent).collect::<Vec<_>>(), [true, false, true, false]);
    assert_eq!((syls[0].jeongeum.as_deref(), syls[0].roman.as_deref()), (Some("君(?)"), Some("君(?)")));
    assert_eq!(roman(&syls), ["君(?)", "no", "名(?)", "ha"]);
    // two kanji in a row are a cell each
    assert_eq!(read("東京へ").iter().map(|s| s.text.as_str()).collect::<Vec<_>>(), ["東", "京", "へ"]);
    // without kana the characters are Chinese, read as before
    let han = read("君名");
    assert!(han.iter().all(|s| !silent(s)), "{han:?}");
}

/// A silent syllable takes its note and the voice rests for it: nothing is planned inside the note,
/// and the syllables on both sides are sung on their own beats.
#[test]
fn a_silent_syllable_is_a_rest_on_its_note() {
    let g2p = EnglishG2P::new();
    let syls = lyrics_to_syllables("あ君の", &g2p);
    assert_eq!(syls.len(), 3);
    let notes: Vec<SungNote> = syls.iter().map(|s| SungNote { midi: 60.0, beats: 1.0, syl: s.clone() }).collect();
    // 60 bpm: the notes are at 0.5, 1.5 and 2.5 s
    let plan = plan_song(&notes, &SongOptions { body: BodyMix::FEMALE, bpm: 60.0, t0: 0.5, vibrato: 0.0 });
    let vowels: Vec<(&str, f64, f64)> = plan.segments.iter().filter(|s| s.kind == "vowel").map(|s| (s.ipa.as_str(), s.t0, s.t1)).collect();
    // ⊙ off: upstream's Japanese vowels (the 正音 reader's are a i ʉ e̞ o̞)
    assert_eq!(vowels.iter().map(|v| v.0).collect::<Vec<_>>(), ["a", "o"], "{:?}", plan.segments);
    // あ ends before the rest's beat, and の's vowel starts on its own beat
    assert!(vowels[0].2 <= 1.5 + 1e-9, "{vowels:?}");
    assert!((vowels[1].1 - 2.5).abs() < 0.03, "{vowels:?}");
    // no segment lies inside the rest (bar the release of あ and the n of の at its edges)
    let inside = plan.segments.iter().filter(|s| s.t0 > 1.6 && s.t1 < 2.3).count();
    assert_eq!(inside, 0, "{:?}", plan.segments);
    // a live key on the silent syllable sings nothing
    let live = plan_note_on(&syls[1], 60.0, &NoteOnOptions { body: BodyMix::FEMALE, vibrato: 0.0, tag: 1.0, legato_from: None });
    assert!(live.is_empty());
    // a song of rests alone plans nothing
    let rests: Vec<SungNote> = lyrics_to_syllables("君の", &g2p).into_iter().take(1).map(|syl| SungNote { midi: 60.0, beats: 1.0, syl }).collect();
    assert!(plan_song(&rests, &SongOptions { body: BodyMix::FEMALE, bpm: 60.0, t0: 0.5, vibrato: 0.0 }).gestures.is_empty());
}
