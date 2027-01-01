//! fork (正音): kanji in Japanese lyrics (사용자 지정 2026-12-13). A kanji has no sound of its own, so its
//! reading comes, in this order, from a reading written in the lyrics (`舗道(ほどう)`, `舗道(hodō)`,
//! `｜舗道《ほどう》`), from the one dictionary (JMdict: public/data/japanese.txt.gz, tools/build-japanese.py),
//! or nowhere: a silent note shown `舗(?)`. The word is shown `今日(kyō)` on its first note and `~` on the
//! rest; a reading the dictionary chose among others is marked a guess.
use chimera::phonetics::Syllable;
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::jeongeum::{MARK_ARAE, MARK_I, set_marks};
use chimera::phonetics::jeongeum_kana::{JapaneseLexicon, kana_of_romaji, mark_ruby, romaji, RUBY_CLOSE, RUBY_OPEN};
use chimera::phonetics::mandarin::MandarinLexicon;
use chimera::phonetics::sing::silent;
use chimera::phonetics::syllables::lyrics_to_syllables_with;

/// Lines of public/data/japanese.txt.gz that these tests read (the file's own lines).
const TABLE: &str = "W\t今日\tきょう\t?\nW\t明日\tあした\t?\nW\t東京\tとうきょう\nW\t雪\tゆき\nW\t華\tはな\t?\nW\t舗道\tほどう\n\
W\t夕\tゆう\t?\nW\t闇\tやみ\nW\t歩\tほ\t?\nW\t話\tはなし\t?\nW\t上\tうえ\t?\nW\t山桜\tやまざくら\nW\t山\tやま\t?\nW\t桜\tさくら\nW\t私\tわたし\t?\nW\t歌\tうた\n\
S\t歩\tある\tく\t5\nS\t話\tはな\tす\t5\nS\t行\tい\tく\t5\nS\t行\tおこな\tう\t5\nS\t思\tおも\tう\t5\nS\t生\tい\tきる\t1\n\
V\t步\t歩\nV\t氣\t気\nW\t気\tき\t?\nS\t見\tみ\tる\t1\nS\t高\tたか\tい\ta\nS\t来\tく\tる\tk\nS\t上\tあ\tがる\t5\n\
J\t夕闇\nW\t今年\tことし\nW\t最初\tさいしょ\n";

fn lexicon() -> MandarinLexicon {
    let mut l = MandarinLexicon::new();
    l.japanese.load(TABLE);
    l
}

fn read(text: &str, marks: u8) -> Vec<Syllable> {
    set_marks(marks);
    let out = lyrics_to_syllables_with(text, &EnglishG2P::new(), &lexicon());
    set_marks(0);
    out
}

fn readings(text: &str) -> String {
    let w: Vec<char> = text.chars().collect();
    let mut l = JapaneseLexicon::new();
    l.load(TABLE);
    let (mut i, mut out) = (0, String::new());
    while i < w.len() {
        match l.at(&w, i) {
            Some((n, r, _)) => {
                out.push_str(&r);
                i += n;
            }
            None => {
                out.push(w[i]);
                i += 1;
            }
        }
    }
    out
}

fn layer<'a>(syls: &'a [Syllable], f: fn(&'a Syllable) -> Option<&'a str>) -> Vec<&'a str> {
    syls.iter().map(|s| f(s).unwrap_or(s.text.as_str())).collect()
}

#[test]
fn the_dictionary_reads_the_longest_form_and_a_verbs_stem_before_its_kana() {
    assert_eq!(readings("東京"), "とうきょう");
    // 歩 alone is ほ; with kana that go on as 歩く it is the stem ある
    assert_eq!(readings("歩"), "ほ");
    assert_eq!(readings("歩いて"), "あるいて");
    // a noun and its particle are not a verb: 話を is はなし, 話して is はなして
    assert_eq!(readings("話を"), "はなしを");
    assert_eq!(readings("話して"), "はなして");
    assert_eq!(readings("上に"), "うえに");
    assert_eq!(readings("上がる"), "あがる");
    // 行って: the shorter reading (いって) before おこなって; 行う is おこなう
    assert_eq!(readings("行って"), "いって");
    assert_eq!(readings("行う"), "おこなう");
    // an ichidan verb's stem with its kana, an adjective's, 見る's bare stem only before its endings
    assert_eq!(readings("生きて"), "いきて");
    assert_eq!(readings("高く"), "たかく");
    assert_eq!(readings("見て"), "みて");
    // 来る: き before た, こ before な, く before る
    assert_eq!((readings("来た"), readings("来ない"), readings("来る")), ("きた".into(), "こない".into(), "くる".into()));
    // a form the parts would read otherwise stays whole
    assert_eq!(readings("山桜"), "やまざくら");
}

#[test]
fn readings_written_in_the_lyrics_are_marked_for_the_reader() {
    let m = |r: &str| format!("{RUBY_OPEN}{r}{RUBY_CLOSE}");
    assert_eq!(mark_ruby("宇宙(そら)へ"), format!("宇宙{}へ", m("そら")));
    assert_eq!(mark_ruby("宇宙（ソラ）"), format!("宇宙{}", m("そら")));
    assert_eq!(mark_ruby("｜運命《さだめ》"), format!("運命{}", m("さだめ")));
    assert_eq!(mark_ruby("彷徨(さまよ)う"), format!("彷徨{}う", m("さまよ")));
    assert_eq!(mark_ruby("舗道(hodō)"), format!("舗道{}", m("ほどう")));
    // brackets after kana, or around what is not a reading, stay as they are
    assert_eq!(mark_ruby("さくら(Ah)"), "さくら(Ah)");
    assert_eq!(mark_ruby("君(!!)"), "君(!!)");
}

#[test]
fn hepburn_both_ways() {
    assert_eq!(kana_of_romaji("hodō").as_deref(), Some("ほどう"));
    assert_eq!(kana_of_romaji("sora").as_deref(), Some("そら"));
    assert_eq!(kana_of_romaji("kitte").as_deref(), Some("きって"));
    assert_eq!(kana_of_romaji("kon'nichi").as_deref(), Some("こんにち"));
    assert_eq!(kana_of_romaji("matcha").as_deref(), Some("まっちゃ"));
    assert_eq!(kana_of_romaji("!!"), None);
    assert_eq!(romaji("とうきょう"), "tōkyō");
    assert_eq!(romaji("きょう"), "kyō");
    assert_eq!(romaji("ほどう"), "hodō");
    assert_eq!(romaji("いって"), "itte");
    assert_eq!(romaji("きんよう"), "kin'yō");
    assert_eq!(romaji("おおさか"), "ōsaka");
    assert_eq!(romaji("ちいさい"), "chiisai");
}

#[test]
fn a_kanji_word_is_shown_whole_on_its_first_note_with_its_reading() {
    for marks in [MARK_ARAE, MARK_I] {
        let s = read("雪の華", marks);
        // ゆ·き の は·な
        assert_eq!(s.len(), 5, "{s:?}");
        assert_eq!(layer(&s, |x| x.roman.as_deref()), ["雪(yuki)", "•", "no", "華(hana)", "•"]);
        // a reading with another beside it (華 はな, か, け) is a guess; 雪 is not
        assert_eq!(s.iter().map(|x| x.reading_guess).collect::<Vec<_>>(), [false, false, false, true, true]);
        // the layer the 正音 slice shows: the kanji word in Latin letters, the kana in 正音
        assert_eq!(layer(&s, |x| x.jeongeum.as_deref())[0], "雪(yuki)");
    }
    // ⊙ on: the kana are 正音
    assert_eq!(read("雪の華", MARK_ARAE)[2].jeongeum.as_deref(), Some("노"));
    // every slice off: the lyrics as written
    let off = read("雪の華", 0);
    assert_eq!(off.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["雪", "•", "の", "華", "•"]);
    // and the kanji are sung: ゆき, はな
    assert!(off.iter().all(|x| !silent(x)), "{off:?}");
}

#[test]
fn a_reading_in_the_lyrics_comes_before_the_dictionary() {
    let s = read("宇宙(sora)へ 今日(こんにち)", MARK_ARAE);
    assert_eq!(layer(&s, |x| x.jeongeum.as_deref()), ["宇宙(sora)", "•", "에", "今日(konnichi)", "•", "•"]);
    assert!(s.iter().all(|x| !x.reading_guess));
    // the reading is what is sung: そ ら (こん に ち: ん closes こ's note under ⊙)
    assert_eq!(s[0].onset[0].ipa, "s");
}

#[test]
fn a_kanji_nothing_reads_is_a_silent_note_asking_for_its_reading() {
    let s = read("さ鬱く", MARK_ARAE);
    assert_eq!(layer(&s, |x| x.jeongeum.as_deref()), ["사", "鬱(?)", "ᄁᆕ"]);
    assert!(silent(&s[1]));
    // with every slice off the character itself, as written
    assert_eq!(read("さ鬱く", 0)[1].text, "鬱");
}

/// 사용자 지정 2026-12-13: kana after a kanji go on in the word; their 청음 is medial, ㄲㄸㅃㅉ (2026-12-26); a space
/// starts a word again.
#[test]
fn kana_after_a_kanji_are_not_a_words_first() {
    let s = read("歩く", MARK_ARAE);
    assert_eq!(layer(&s, |x| x.jeongeum.as_deref()), ["歩(aru)", "•", "ᄁᆕ"]);
    // a space: か is a word's first again (歩 alone is ほ)
    assert_eq!(layer(&read("歩 かさ", MARK_ARAE), |x| x.jeongeum.as_deref()), ["歩(ho)", "카", "사"]);
    // っ after a kanji nothing reads has no note to close, and the 청음 after it is still ㅋㅌㅍㅊ
    assert_eq!(layer(&read("鬱ったか", MARK_ARAE), |x| x.jeongeum.as_deref()), ["鬱(?)", "타", "까"]);
    // っ after a kanji closes the kanji's last note (行って: い + ʔ, then て)
    let s = read("行って", MARK_ARAE);
    assert_eq!(s.len(), 2, "{s:?}");
    assert_eq!(s[0].coda.first().map(|c| c.ipa.as_str()), Some("ʔ"));
}

/// A vowel at the start of a kanji's reading, or of the kana after a stem, is a note of its own, not the
/// long vowel of the kana before it: この歌 no·u·ta, 思う o·mo·u.
#[test]
fn a_vowel_after_a_word_piece_is_not_a_long_vowel() {
    for marks in [0, MARK_ARAE] {
        let s = read("この歌を思う", marks);
        let n: Vec<&str> = s.iter().map(|x| x.nucleus.ipa.as_str()).collect();
        assert_eq!(s.len(), 8, "{n:?}");
        assert!(s.iter().all(|x| x.melisma != Some(true)), "{s:?}");
    }
}

/// Kanji side by side are one word on the page when the dictionary has the word, though it keeps only the
/// parts' readings (夕闇 = 夕 + 闇, a `J` line): 夕闇(yūyami), not 夕(yū) 闇(yami).
#[test]
fn kanji_side_by_side_are_shown_as_one_word() {
    let s = read("夕闇の", MARK_ARAE);
    assert_eq!(layer(&s, |x| x.jeongeum.as_deref()), ["夕闇(yūyami)", "•", "•", "•", "노"]);
    // one of the parts is a guess (夕 ゆう, せき): the word is
    assert!(s[..4].iter().all(|x| x.reading_guess));
}

/// A gikun written after the word wins, in romaji too: この瞬間(toki)に is to·ki, a white chip.
#[test]
fn a_reading_written_in_romaji_wins_over_the_dictionary() {
    let mut l = MandarinLexicon::new();
    l.japanese.load("W\t瞬間\tしゅんかん\t?\n");
    let s = lyrics_to_syllables_with("この瞬間(toki)に", &EnglishG2P::new(), &l);
    let s: Vec<_> = s.into_iter().filter(|x| !silent(x)).collect();
    assert_eq!(s.iter().map(|x| x.roman.as_deref().unwrap_or("")).collect::<Vec<_>>(), ["ko", "no", "瞬間(toki)", "•", "ni"]);
    assert!(s.iter().all(|x| !x.reading_guess));
}

/// Two words side by side stay two (사용자 지정 2026-12-14): 今年最初 is 今年(kotoshi) 最初(saisho), not one
/// chip over six notes (6650fa3 joined every kanji neighbour).
#[test]
fn two_words_of_kanji_side_by_side_stay_two() {
    let s = read("今年最初の", MARK_ARAE);
    assert_eq!(layer(&s, |x| x.jeongeum.as_deref()), ["今年(kotoshi)", "•", "•", "最初(saisho)", "•", "•", "노"]);
    let s = read("今年最初の", 0);
    assert_eq!(layer(&s, |x| x.roman.as_deref()), ["今年(kotoshi)", "•", "•", "最初(saisho)", "•", "•", "no"]);
}

/// A character a lyric copied from a Chinese site carries (氣, 步) is read as the Japanese kanji, and shown
/// as it was written: 步いて is 步(aru) + いて, 氣 is 氣(ki).
#[test]
fn chinese_forms_are_read_as_the_japanese_kanji() {
    assert_eq!(readings("步いて"), "あるいて");
    let s = read("氣の步いて", MARK_ARAE);
    assert_eq!(layer(&s, |x| x.jeongeum.as_deref()), ["氣(ki)", "노", "步(aru)", "•", "이", "떼"]);
}

/// Without kana, Han characters are Chinese, as before.
#[test]
fn han_without_kana_stays_chinese() {
    let mut l = lexicon();
    l.load("東\tdong1\n京\tjing1\n");
    let s = lyrics_to_syllables_with("東京", &EnglishG2P::new(), &l);
    assert_eq!(s.iter().map(|x| x.onset[0].ipa.as_str()).collect::<Vec<_>>(), ["t", "tɕ"]);
}

/// The dictionary as built: a few lyrics' words read from the file itself.
#[test]
fn the_built_dictionary_reads_common_lyrics() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/../../public/data/japanese.txt.gz");
    let gz = std::fs::read(path).expect("public/data/japanese.txt.gz (tools/build-japanese.py)");
    let mut text = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&gz[..]), &mut text).unwrap();
    let mut l = JapaneseLexicon::new();
    l.load(&text);
    let read = |s: &str| {
        let w: Vec<char> = s.chars().collect();
        let (mut i, mut out) = (0, String::new());
        while i < w.len() {
            if let Some((n, r, _)) = l.at(&w, i) {
                out.push_str(&r);
                i += n;
            } else {
                out.push(w[i]);
                i += 1;
            }
        }
        out
    };
    for (lyric, reading) in [
        ("雪の華", "ゆきのはな"),
        ("舗道に", "ほどうに"),
        ("今日は", "きょうは"),
        ("明日", "あした"),
        ("東京へ", "とうきょうへ"),
        ("歩いて行って", "あるいていって"),
        ("生まれた", "うまれた"),
        ("夢を見た", "ゆめをみた"),
        ("抱きしめた", "だきしめた"),
        ("経済政策", "けいざいせいさく"),
        ("山桜", "やまざくら"),
        ("来ない", "こない"),
        // 何 is grey (なに, なん), 君 中 風 今日 are not (사용자 지정 2026-12-14)
        // a word before a bound morpheme, a form's usual word before a rare spelling, and the hand list
        // (tools/japanese-extra.tsv): 夕闇の中を, 人, 空, 前 (rank bug of 3e321ee: うち, じん, から, ぜん)
        ("夕闇の中を", "ゆうやみのなかを"),
        ("人", "ひと"),
        ("空", "そら"),
        ("前", "まえ"),
        // Chinese forms (OpenCC): 步 歩, 來 来, 氣 気
        ("步いて來た", "あるいてきた"),
        ("氣持ち", "きもち"),
        // an ichidan stem's kana before another kanji (溢れ出す), and 降り by hand (降り止む, not くだり)
        ("溢れ出す", "あふれだす"),
        ("降り止む", "ふりやむ"),
        ("華", "はな"),
        // rare entries JMdict lists on reading first, kun chosen by hand (사용자 지정 2026-12-14): 月影 is read from its parts
        ("月影の", "つきかげの"),
        // a kana form before て た is a verb's (사용자 지정 2026-12-14, 「上を向いて歩こう」): 向いて mui·te, the noun 向い むかい
        ("上を向いて", "うえをむいて"),
        ("向いの家", "むかいのいえ"),
        ("夜雨", "よさめ"),
        ("風波", "かざなみ"),
    ] {
        assert_eq!(read(lyric), reading, "{lyric}");
    }
    // grey chips are few (사용자 지정 2026-12-14): where another common word is written the same, or the hand list
    let guess = |s: &str| l.at(&s.chars().collect::<Vec<_>>(), 0).map(|x| x.2);
    for (form, grey) in [("明日", true), ("何", true), ("今日", false), ("君", false), ("中", false), ("風", false), ("心", false), ("華", false)] {
        assert_eq!(guess(form), Some(grey), "{form}");
    }
    // gikun lyrics often give (사용자 지정 2026-12-14: 「雪の華」 この瞬間に is toki): grey, though 地球 is read from its parts
    for form in ["瞬間", "宇宙", "地球", "運命", "未来", "永遠", "理由", "本気", "強敵", "現在"] {
        assert_eq!(guess(form), Some(true), "{form}");
    }
    // a verb's stem with another common reading, or on the hand list, is grey too (사용자 지정 2026-12-14): 弄って
    // ijitte / masagutte, 行って itte / yutte, 抱いて daite / idaite; 歩いて, 思って have one
    for (lyric, grey) in [("弄って", true), ("行って", true), ("抱いて", true), ("辛い", true), ("春夏", true), ("秋冬", true), ("夜雨", false), ("歩いて", false), ("思って", false), ("躓いて", false)] {
        assert_eq!(guess(lyric), Some(grey), "{lyric}");
    }
    // words of kanji read from their parts are still words, shown as one (사용자 지정 2026-12-14)
    assert!(l.is_word("夕闇") && l.is_word("経済政策") && l.is_word("今年"));
    assert!(!l.is_word("今年最初"));
}

/// A text's jamo: a block and the same block with its final written after it (반, 반) compare equal.
fn jamo(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        let k = c as u32;
        if (0xAC00..=0xD7A3).contains(&k) {
            let k = k - 0xAC00;
            out.extend([0x1100 + k / 588, 0x1161 + k % 588 / 28].map(|x| char::from_u32(x).unwrap()));
            out.extend((k % 28 > 0).then(|| char::from_u32(0x11A7 + k % 28).unwrap()));
        } else {
            out.push(c);
        }
    }
    out
}

/// 청음 (사용자 지정 2026-12-26, in place of 2026-12-14's): ㅋㅌㅍㅊ at a word's start and after a final ㆆ (っ, ん [ɲ]),
/// ㄲㄸㅃㅉ everywhere else in a word, after つ and after a devoiced vowel too.
#[test]
fn voiceless_stops_are_tense_but_at_a_words_start_and_after_hieuh() {
    let shown = |t: &str| layer(&read(t, MARK_ARAE), |x| x.jeongeum.as_deref()).join("|");
    for (lyric, want) in [
        ("か", "카"),
        ("さくら", "사|ᄁᆕ|라"),
        ("わたしと", "와|따|ᄉᆜ|또"),
        ("ちから", "치|까|라"),
        ("きく", "키|ᄁᆕ"),
        ("した", "ᄉᆜ|따"),
        // after つ, whose 츻 ends in ㅎ
        ("つき", "츻|끼"),
        ("つくえ", "츻|ᄁᆕ|에"),
        ("ふつか", "ᄒᆕ|츻|까"),
        ("いつか", "이|츻|까"),
        ("ふたつ", "ᄒᆕ|따|츻"),
        // after っ: ㆆ is already the tense side
        ("きって", "키ᇹ|테"),
        ("まっか", "마ᇹ|카"),
        ("いっぱい", "이ᇹ|파|이"),
        ("まっちゃ", "마ᇹ|챠"),
        // つっ is 츻, not 츻ᇹ: what follows tells it (사용자 지정 2027-01-01)
        ("つった", "츻|타"),
        ("つた", "츻|따"),
        ("つって", "츻|테"),
        ("つて", "츻|떼"),
        ("あつっ", "아|츻"),
        // っ written again and again is one ㆆ (the same day)
        ("ゥッッッ", "ᄋᆕᇹ"),
        ("あっっ", "아ᇹ"),
        ("つっっ", "츻"),
        ("きっっって", "키ᇹ|테"),
        // after ん: ㄴㆆ as っ, the others medial
        ("ばんち", "반ᇹ|치"),
        ("さんぽ", "삼|뽀"),
        ("かんたん", "칸|딶"),
        ("みかん", "미|깒"),
        ("こんにゃく", "콘ᇹ|냐|ᄁᆕ"),
        ("げんき", "ᄀힻᆼ|끼"),
        // a space starts a word
        ("はるかに てらせ", "하|ᄅᆕ|까|니|테|라|세"),
    ] {
        assert_eq!(jamo(&shown(lyric)), jamo(want), "{lyric}");
    }
}

/// つっ and ッッッ are spelling rules: the glottal stop still closes the mora, once.
#[test]
fn a_sokuon_closes_its_mora_once_however_it_is_spelled() {
    for (lyric, roman) in [("つった", "tsut"), ("きって", "kit"), ("きっっって", "kit"), ("つっった", "tsut")] {
        let s = read(lyric, MARK_ARAE);
        assert_eq!(s[0].coda.iter().map(|c| c.ipa.as_str()).collect::<Vec<_>>(), ["ʔ"], "{lyric}");
        assert_eq!(s[0].roman.as_deref(), Some(roman), "{lyric}");
    }
}

/// A verb with っ between its kanji is read whole from the dictionary (突っ込ん was とっ + っ + こん, 引っ張る had no reading).
#[test]
fn a_compound_verb_with_a_sokuon_is_read_whole() {
    let gz = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../../public/data/japanese.txt.gz")).unwrap();
    let mut text = String::new();
    std::io::Read::read_to_string(&mut flate2::read::GzDecoder::new(&gz[..]), &mut text).unwrap();
    let mut l = JapaneseLexicon::new();
    l.load(&text);
    for (lyric, want) in [
        ("突っ込んで", "つっこ"),
        ("突っ張る", "つっぱ"),
        ("突っ立つ", "つった"),
        ("突っ走れ", "つっぱし"),
        ("突っ慳貪", "つっけんどん"),
        ("引っ張って", "ひっぱ"),
        ("引っ掛かる", "ひっか"),
        ("引っ捕まえた", "ひっつかまえ"),
        ("酔っ払って", "よっぱら"),
        ("素っ気ない", "そっけ"),
    ] {
        let w: Vec<char> = lyric.chars().collect();
        assert_eq!(l.at(&w, 0).map(|x| x.1).as_deref(), Some(want), "{lyric}");
    }
}

/// The light breath is only a word's first mora's: the ㅋㅌㅍㅊ after っ and ん [ɲ] is spelling, its sound unbreathed.
#[test]
fn only_a_words_first_voiceless_stop_is_breathed() {
    let breath = |t: &str| read(t, MARK_ARAE).iter().map(|s| s.onset.first().and_then(|o| o.aspirated)).collect::<Vec<_>>();
    assert_eq!(breath("きって"), [Some(true), Some(false)]);
    assert_eq!(breath("ばんち"), [None, Some(false)]);
    assert_eq!(breath("かたつき"), [Some(true), Some(false), Some(false), Some(false)]);
}

/// A kanji word inside a run: after kana it is a new word (私の心, 遥かに照らせ), but not as a compound's later part
/// (사용자 지정 2026-12-26: 앞말에 붙으므로 어중): kanji the dictionary has as one word, a verb's continuative form
/// before it (繰り返す, 食べ方), the prefix お ご (お金). Its chip shows Hepburn, so the breath tells.
#[test]
fn a_compounds_later_part_is_medial_and_a_new_word_is_not() {
    let mut l = MandarinLexicon::new();
    l.japanese.load(
        "W\t足\tあし\nW\t首\tくび\nJ\t足首\nW\t今日\tきょう\nW\t心\tこころ\nW\t金\tかね\nW\t家族\tかぞく\nW\t方\tかた\nW\t光\tひかり\n\
         S\t繰\tく\tる\t5\nS\t返\tかえ\tす\t5\nS\t食\tた\tべる\t1\nS\t買\tか\tう\t5\nS\t照\tて\tらす\t5\nS\t消\tき\tえる\t1\n\
         S\t強\tつよ\tい\ta\nS\t強\tし\tいる\t1\nS\t願\tねが\tう\t5\nS\t叶\tかな\tう\t5\nS\t悲\tかな\tしい\ta\nW\t大切\tたいせつ\n",
    );
    set_marks(MARK_ARAE);
    for (lyric, at, first) in [
        ("足首の", 2, false),
        ("足の首", 3, true),
        ("足今日の", 2, true),
        ("光の心", 4, true),
        ("はるかに照らせ", 4, true),
        ("光に消える", 4, true),
        ("繰り返す", 2, false),
        ("食べ方", 2, false),
        ("お金", 1, false),
        ("今日のお金", 4, false),
        ("ご家族", 1, false),
        ("りんご買う", 2, true),
        ("大切なお金", 6, false),
        ("いいお金", 3, false),
        ("大切なご家族", 6, false),
        ("なお悲しい", 2, true),
        ("心のほのお消えて", 7, true),
        // an adjective, not 強いる; a noun and its verb, not a compound
        ("強い方", 3, true),
        ("強い心", 3, true),
        ("願い叶え", 3, true),
    ] {
        let s = lyrics_to_syllables_with(lyric, &EnglishG2P::new(), &l);
        assert_eq!(s[at].onset[0].aspirated, Some(first), "{lyric}: {s:?}");
    }
    set_marks(0);
}

/// The particles は へ are sung wa e (사용자 지정 2026-12-14): right after a kanji word (幸せは, 桜へ) or ending a run
/// (ぼくは, そらへ); the page's text keeps は へ, the 正音 and Hepburn are the sound. Not inside a word (はな), nor a
/// laugh (ははは).
#[test]
fn the_particles_ha_and_he_are_sung_wa_and_e() {
    let shown = |t: &str, marks: u8, f: fn(&Syllable) -> Option<&str>| layer(&read(t, marks), f).join("|");
    // after a kanji word, between kanji words
    assert_eq!(shown("雪は桜へ", MARK_ARAE, |x| x.jeongeum.as_deref()), "雪(yuki)|•|와|桜(sakura)|•|•|에");
    assert_eq!(shown("雪は桜へ", MARK_ARAE, |x| x.roman.as_deref()), "雪(yuki)|•|wa|桜(sakura)|•|•|e");
    // the written text keeps は へ
    let s = read("雪は桜へ", MARK_ARAE);
    assert_eq!(s.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["雪", "•", "は", "桜", "•", "•", "へ"]);
    // right before a kanji word: the particle ending the kana (悲しみは星)
    assert_eq!(shown("ゆきは桜", MARK_ARAE, |x| x.roman.as_deref()), "yu|ki|wa|桜(sakura)|•|•");
    // ending a run of kana: sung わ, its text は
    let s = read("ぼくは", MARK_ARAE);
    assert_eq!(s.last().map(|x| (x.text.as_str(), x.roman.as_deref())), Some(("は", Some("wa"))));
    // with every slice off, upstream's reading: は as written
    assert_eq!(shown("ぼくは", 0, |x| x.roman.as_deref()), "bo|ku|ha");
    assert_eq!(shown("雪は", 0, |x| x.roman.as_deref()), "雪(yuki)|•|ha");
    assert_eq!(shown("ぼくは", MARK_ARAE, |x| x.jeongeum.as_deref()), "보|ᄁᆕ|와");
    // a word's own は, a laugh: ha
    assert_eq!(shown("はな", MARK_ARAE, |x| x.jeongeum.as_deref()), "하|나");
    assert_eq!(shown("ははは", MARK_ARAE, |x| x.roman.as_deref()), "ha|ha|ha");
}
