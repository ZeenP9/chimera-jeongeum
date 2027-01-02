//! The 正音 front ends (fork): reproductions of the bugs found by ear on the deployed page.
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::syllables::lyrics_to_syllables;

/// 정음 리더는 북쪽 조각(⊙)이 켜져 있을 때만 한글·정음을 읽는다 (사용자 지정 2026-11-30): 이 파일의 시험은
/// 정음 리더의 것이라 모두 북쪽을 켜고 돈다. 다른 조각은 그 위에 더한다.
fn north(bits: u8) {
    chimera::phonetics::jeongeum::set_marks(bits | chimera::phonetics::jeongeum::MARK_ARAE);
}

fn read(text: &str) -> Vec<(String, Vec<String>, String)> {
    let g2p = EnglishG2P::new();
    lyrics_to_syllables(text, &g2p)
        .into_iter()
        .map(|s| (s.jeongeum.unwrap_or(s.text), s.onset.into_iter().map(|o| o.ipa).collect(), s.nucleus.ipa))
        .collect()
}

#[test]
fn a_lone_consonant_letter_is_read_with_the_vowel_of_heu_arae_a() {
    north(0);
    // ㅸ typed alone (compatibility jamo, as a keyboard gives it) sang nothing: no vowel, and the
    // router didn't claim the letter. 正音 reads a lone consonant with ᅙᆞ's vowel [ə]
    for (typed, onset) in [("ㅸ", "β"), ("ᄫ", "β"), ("ㄱ", "k"), ("ㆆ", "ʔ")] {
        let s = read(typed);
        assert_eq!(s.len(), 1, "{typed}");
        assert_eq!((s[0].1.as_slice(), s[0].2.as_str()), ([onset.to_string()].as_slice(), "ə"), "{typed}");
    }
    // after a syllable, ㆆ ㅿ ㆁ ㅱ are still its tail (간ㆆ = 간ᇹ)
    assert_eq!(read("간ㆆ").len(), 1);
}

#[test]
fn sanskrit_follows_the_books_spellings() {
    north(0);
    let text: Vec<String> = read("गांधी पारमिता भूमि विभेद घोंघा").into_iter().map(|s| s.0).collect();
    assert_eq!(jamo(&text.concat()), jamo("ᄀퟅᆫᄃᆜ빠러미ᇹ따부후미ᄫᅵ베ㅡ더고홍ᄀᆣ"));
}

/// 겹자음 사이(사용자 지정 2026-12-12): 받침은 virāma 자음의 첫째 하나만(같은 자음 겹침은 함께), 나머지는 뒤 음절
/// 초성. anusvāra 가 받침 자리를 차지했으면 모두 초성. 그 전에는 आङ्ग्ले 가 앙+ᆨ 한 칸, संस्कृत 가 써ᇰ+ᆺ 한 칸으로 깨졌다
#[test]
fn sanskrit_clusters_split_one_coda_consonant() {
    north(0);
    let spell = |w: &str| -> Vec<String> { read(w).into_iter().map(|s| jamo(&s.0)).collect() };
    let want = |v: &[&str]| -> Vec<String> { v.iter().map(|s| jamo(s)).collect() };
    assert_eq!(spell("आङ्ग्लेय"), want(&["앙", "그레", "여"]));
    assert_eq!(spell("संस्कृत"), want(&["ᄊᆞᇰ", "쓰끄ᇹᆯ", "떠"]));
    assert_eq!(spell("चन्द्र"), want(&["쩐", "드러"]));
    assert_eq!(spell("बोधिसत्त्व"), want(&["보", "ᄃᆜᇹ", "썯", "ᄫᅥ"]));
    assert_eq!(spell("लक्ष्मी"), want(&["럭", "싀미"]), "ʂ without a vowel is 싀");
    let onsets: Vec<Vec<String>> = read("आङ्ग्लेय").into_iter().map(|s| s.1).collect();
    assert_eq!(onsets[1], ["g", "l"]);
}

/// 권설 음절의 비모음 anusvāra (사용자 지정 2026-12-15): 받침 ㆁ 과 ㅿ 를 한 글자 ᇲ 로 (폴란드어 쇼ᇲ 와 같은 꼴).
/// 2026-12-12 에는 글꼴에서 깨지는 ᇫᇰ 을 피해 ᇫᆼ 으로 적었으나 2026-12-14 규정으로 ᆼ 은 [ŋ] 이다
#[test]
fn sanskrit_retroflex_nasal_vowel_writes_yesieung_pansios() {
    north(0);
    let r = read("षां");
    assert_eq!(jamo(&r[0].0), jamo("샤ᇲ"));
    assert!(read("षां")[0].0.contains('ᇲ'));
    assert_eq!(jamo(&read("घोंघा")[0].0), jamo("고홍"), "before a velar the anusvāra is ㅇ (2026-12-14: coda [ŋ] = ㅇ)");
}

/// anusvāra 와 candrabindu (책 105–108쪽, 사용자 지정 2026-12-15): anusvāra 는 뒤 초성의 계열에 맞춘 받침 — 연구개 ㅇ
/// (2026-12-14 규정으로 종성 [ŋ] = ㅇ), 구개 ㄴㆆ, 권설 ㄴㅿ, 치 ㄴ, 순 ㅁ, 마찰음 앞은 비모음 ㆁ. 앞의 짧은 a 는 ㆍ.
/// 긴 ā 는 ᅟퟅ. candrabindu 는 산스크리트에서 받침 ㅎㄴ, 모음은 그대로. 그 전에는 a 가 ㅓ, 구개·권설 앞이 모두 ㄴ, 연구개 앞이 ㆁ, candrabindu 가 받침 없음
#[test]
fn sanskrit_anusvara_follows_the_next_consonant_and_candrabindu_is_hieuh_nieun() {
    north(0);
    let first = |w: &str| -> String { jamo(&read(w)[0].0) };
    assert_eq!(first("शंकर"), jamo("셩"), "velar: ㅇ (the vowel of ś stays y-row)");
    assert_eq!(first("संज्ञा"), jamo("ᄊᆞᆫᇹ"), "palatal: ㄴㆆ");
    assert_eq!(first("कंठ"), jamo("ᄁᆞᇈ"), "retroflex: ㄴㅿ");
    assert_eq!(first("गांधी"), jamo("ᄀퟅᆫ"), "dental: ㄴ, a long ā is ᅟퟅ");
    assert_eq!(first("मांस"), jamo("ᄆퟅᇰ"), "before s: a nasal vowel");
    assert_eq!(first("शांति"), jamo("샨"), "after ś the y-row vowel stays");
    assert_eq!(first("संभव"), jamo("ᄊᆞᆷ"), "labial: ㅁ");
    assert_eq!(first("हँस"), jamo("허ᇵ"), "candrabindu: ㅎㄴ, the a stays ㅓ");
    assert_eq!(first("आँख"), jamo("아ᇵ"), "candrabindu: the ā stays ㅏ");
    assert_eq!(read("संज्ञा")[0].2, "ɐ", "the sound is unchanged");
}

/// 권설 음절 뒤의 virāma 자음 (사용자 지정 2026-12-12): 받침 ㅿ 음절에는 받침을 더 붙이지 않고 뒤 음절 초성으로
/// 넘긴다. 그 전에는 झान्सीपट्ट्णस्य 의 णस् 가 너ᇫ+ᆺ 한 칸으로 깨졌다
#[test]
fn sanskrit_retroflex_syllable_passes_its_coda_on() {
    north(0);
    let spell = |w: &str| -> Vec<String> { read(w).into_iter().map(|s| jamo(&s.0)).collect() };
    let want = |v: &[&str]| -> Vec<String> { v.iter().map(|s| jamo(s)).collect() };
    assert_eq!(spell("णस्य"), want(&["너ᇫ", "셔"]));
    assert_eq!(spell("रामस्य"), want(&["라", "머", "셔"]), "s + y starts the next cell after any syllable");
    assert_eq!(spell("सत्य"), want(&["썯", "여"]), "other consonants + y stay as they were");
    let r = read("णस्य");
    assert_eq!(r[1].1, ["s", "j"]);
}

/// 짧은 i 의 ㆆ 이 권설 받침 ㅿ 와 겹치면 (사용자 지정 2026-12-12): ㆆ 대신 초성을 된소리로. 그 전에는 षितं 이 시ᇫ+ᇹ
/// 한 칸으로 깨졌다
#[test]
fn sanskrit_short_i_glottal_on_a_retroflex_syllable_drops_or_tenses_s() {
    north(0);
    let spell = |w: &str| -> Vec<String> { read(w).into_iter().map(|s| jamo(&s.0)).collect() };
    let want = |v: &[&str]| -> Vec<String> { v.iter().map(|s| jamo(s)).collect() };
    assert_eq!(spell("षितं")[0], want(&["씨ᇫ"])[0]);
    assert_eq!(spell("कोटिपति")[1], want(&["띠ᇫ"])[0], "other onsets just drop the ㆆ");
    assert_eq!(spell("पीडित")[1], want(&["디ᇫ"])[0], "ㄱ ㄷ ㅂ ㅈ are not tensed");
    assert_eq!(spell("मणिपद्म")[1], want(&["니ᇫ"])[0]);
    assert_eq!(spell("पारमिता")[2], want(&["미ᇹ"])[0], "no other coda: the ㆆ stays");
    assert_eq!(read("षितं")[0].1, ["ʂ"], "the sound is still ʂ");
}

/// 성절 r·l (사용자 지정 2026-12-12): ṛ 그ᇹᆯ, ṝ ᄛᅠ으, ḷ 받침 ㄹㅿ, ḹ 받침 ㄹㅿ + 으. 그 전에는 ṝ ḷ ḹ 음절이 통째로 사라졌다
#[test]
fn sanskrit_syllabic_r_and_l() {
    north(0);
    let spell = |w: &str| -> String { jamo(&read(w).into_iter().map(|s| s.0).collect::<Vec<_>>().join("|")) };
    assert_eq!(spell("गृह"), jamo("그ᇹᆯ|허"));
    assert_eq!(spell("कृष्ण"), jamo("끄ᇹᆯ|싀너ᇫ"), "the cluster after ṛ starts the next cell");
    assert_eq!(spell("ऋत"), jamo("으ᇹᆯ|떠"));
    assert_eq!(spell("कॄत"), jamo("끄ᄛᅠ으|떠"));
    assert_eq!(spell("ॠत"), jamo("ᄛᅠ으|떠"));
    assert_eq!(spell("ऌ"), jamo("으ᇗ"));
    assert_eq!(spell("ॡ"), jamo("으ᇗ으"));
    assert_eq!(read("कॄत")[0].1, ["k", "ɾ"]);
    // ळ ḷ [ɭ]: 앞 음절의 받침 ㄹㅿ, 제 모음은 ㅇ 음절. 그 전에는 ळ 가 든 낱말이 그 자리에서 끊겼다 (काळा = 까)
    assert_eq!(spell("काळा"), jamo("까ᇗ|아"));
    assert_eq!(spell("ईळे"), jamo("이ᇗ|에"));
    assert_eq!(read("काळा")[1].1, ["ɭ"]);
}

/// 힌디어 읽기 (사용자 지정 2026-12-12): 위 조각(⊙)과 오른쪽 조각(ㅡ ḥ)이 함께 켜지면 데바나가리를 힌디어로 읽고
/// 힌디어식 正音 으로 적는다. 책 《正音으로 듣고쓰다》의 힌디어 예 (짧은 a 는 ㅓ 로 통일: 책의 라쓰 랏씨 는 러쓰 럿씨)
#[test]
fn hindi_is_read_with_the_top_and_right_slices() {
    use chimera::phonetics::jeongeum::MARK_EU;
    let g2p = EnglishG2P::new();
    let hindi = |w: &str| -> (String, String) {
        let r = lyrics_to_syllables(w, &g2p);
        let text = r.iter().map(|s| s.jeongeum.clone().unwrap_or(s.text.clone())).collect::<Vec<_>>().join(".");
        let ipa = r
            .iter()
            .map(|s| format!("{}{}{}", s.onset.iter().map(|o| o.ipa.as_str()).collect::<String>(), s.nucleus.ipa, s.coda.iter().map(|o| o.ipa.as_str()).collect::<String>()))
            .collect::<Vec<_>>()
            .join(".");
        (jamo(&text), ipa)
    };
    north(MARK_EU);
    for (w, text, ipa) in [
        // 낱말 끝 a 의 탈락: 받침 ㄹ, r 은 르, s 는 쓰, 겹자음 뒤는 ㅡ 블록
        ("बल", "벌", "bəl"),
        ("बाल", "발", "bal"),
        ("भाल", "ᄇᆣᆯ", "bal"),
        ("घर", "ᄀᅼ르", "gəɾ"),
        ("रस", "러쓰", "ɾəs"),
        ("रस्सी", "럿.씨", "ɾəs.si"),
        ("मल्ल", "멀르", "məll"),
        ("कर्म", "꺼르므", "kəɾm"),
        // 낱말 끝 h 는 a ā 뒤에서 가로지른ㅡ, 모음 사이의 l 은 ㄹㄹ
        ("मल्लाह", "멀.ᄅᆣ", "məl.lah"),
        ("भला", "ᄇᅼᆯ.라", "bə.la"),
        ("धूलि", "두훌.리", "du.lɪ"),
        // ड़ ढ़: 앞 음절의 받침 ퟛ ᆶ, 제 모음은 ㅇ 음절; 낱말 안의 a 탈락
        ("पड़ना", "뻐ퟛ.나", "pəɽ.na"),
        ("पढ़ना", "뻟.나", "pəɽ.na"),
        ("बड़ा", "버ퟛ.아", "bə.ɽa"),
        ("बढ़िया", "벓.이.야", "bə.ɽɪ.ja"),
        ("कढ़ाई", "껋.아.이", "kə.ɽa.i"),
        ("गढ़", "걿", "gəɽ"),
        // ai = ㅐ, 비모음 a = ㆍ, ṛ = 리, 짧은 u = ᆗ, 권설 음절 아래의 ㄹ ㄴ
        ("ओघैः", "오.개ㅡ해", "o.gɛh"),
        ("संस्कृत", "ᄊᆞᇰ.쓰끄리ᇹ뜨", "sə.skɾɪt"),
        ("कुण्डलिनी", "ᄁᆗᇈ.더ᇗ.리.니", "kʊɳ.ɖə.lɪ.ni"),
        // candrabindu: 긴 ū 는 다음 블록의 초성 ㆁ (사용자 지정 2026-12-15), 그 밖은 받침 ㅎㄴ (2027-01-02, 전에는 받침 ㆁ)
        ("पूँछ", "뿌ᅌᅮ츠", "putɕ"),
        ("साँस", "싸ᇵ쓰", "sas"),
        ("हाँ", "하ᇵ", "ɦa"),
        ("आँख", "아ᇵ크", "ak"),
        // 그 뒤의 자음은 받침으로 올리지 않는다 (사용자가 준 보기 셋). 전에는 마ᇰᆨ.네, 바ᇰᆮ.네, 허ᇰᆺ.떼 로 받침 둘이 겹쳤다
        ("माँगने", "마ᇵ그.네", "mag.ne"),
        ("बाँटने", "바ᇵ뜨ᇫ.네", "baʈ.ne"),
        ("हँसते", "허ᇵ스.떼", "ɦəs.te"),
        ("अँग्रेज़ी", "어ᇵ.그레.지", "ə.gɾe.dʑi"),
        ("गाँड़ी", "가ᇵ.리ᇫ", "ga.ɽi"),
        // 다음 음절의 초성이 비었으면 받침 대신 그 자리에 ㆁ
        ("कुँआ", "ᄁᆗ.ᅌᅡ", "kʊ.a"),
        // 권설 음절은 ㅿ 과 한 글자인 ᇲ 그대로, ㅎ 를 살린 블록에는 ㅎㄴ
        ("टाँग", "따ᇲ그", "ʈag"),
        ("ढूँढना", "두ᇫ후ᇵ드ᇫ.나", "ɖuɖ.na"),
        // ㅎㄴ 이 받침이므로 짧은 i 의 ㆆ 은 겹치지 않는다
        ("सिँचाई", "씨ᇵ.차ᇹ.이", "sɪ.tɕa.i"),
        // anusvāra 는 그대로
        ("मांगने", "ᄆퟅᆼ.거.네", "maŋ.gə.ne"),
        // 긴 ū 는 'ㅇ' 블록을 더한다 (사용자 지정 2026-12-15), 받침은 뒤 블록에
        ("पूछ", "뿌우츠", "putɕ"),
        ("मूढ़", "무욿", "muɽ"),
        ("गांधी", "ᄀퟅᆫ.ᄃᆜ", "gan.di"),
        // y 로 끝나는 낱말은 a 를 남긴다 (그 앞 음절도 탈락시키지 않는다)
        ("समय", "써.머.여", "sə.mə.jə"),
    ] {
        assert_eq!(hindi(w), (jamo(text), ipa.to_string()), "{w}");
    }
    // 오른쪽 조각 없이는 산스크리트 그대로
    north(0);
    assert_eq!(hindi("बल"), (jamo("버.러"), "bɐ.lɐ".to_string()));
}

/// precomposed blocks as their jamo, so a spelling compares however its blocks are encoded
fn jamo(s: &str) -> String {
    s.chars()
        .flat_map(|c| {
            let u = c as u32;
            if (0xAC00..=0xD7A3).contains(&u) {
                let i = u - 0xAC00;
                let mut v = vec![char::from_u32(0x1100 + i / 588).unwrap(), char::from_u32(0x1161 + (i % 588) / 28).unwrap()];
                if i % 28 != 0 {
                    v.push(char::from_u32(0x11A7 + i % 28).unwrap());
                }
                v
            } else {
                vec![c]
            }
        })
        .collect()
}

#[test]
fn the_vowel_chart_matches_the_users_table() {
    north(0);
    // 사용자 지정 2026-11-23: 모음사각도의 IPA 모음과 正音 모음
    for (typed, vowel) in [
        ("ᅟᆚ", "ø"), ("ᅟᆛ", "y"), ("ㆉ", "œ"), ("ᅟᆟ", "ɔ"), ("ᅙᅵ", "ɪ"), ("ᅟᅵᇹ", "ɪ"),
        ("ᅟힺ", "ɘ"), ("에", "e̞"), ("이", "i"), ("애", "ɛ"), ("아", "a"), ("ᅟퟅ", "ɑ"), ("ᅙᆞ", "ə"), ("오", "o̞"), ("ᅟᆞᅢ", "æ"), ("ㆍㅐ", "æ"), ("ᅟᆜᅮ", "ʏ"), ("ᅟᅵᅳᅮ", "ʏ"),
    ] {
        let s = read(typed);
        assert_eq!(s.len(), 1, "{typed}");
        // ㆆ marks the vowel here: no [ʔ] before or after it
        assert!(s[0].1.is_empty(), "{typed}: {:?}", s[0].1);
        assert_eq!(s[0].2, vowel, "{typed}");
    }
}

#[test]
fn the_female_bodys_vowels_keep_the_charts_order() {
    north(0);
    // the female body's vowels are one speaker's (J. Beck's cardinal vowels, Seeing Speech), one
    // value per symbol, so going down each column of the IPA chart its calibrated F1 rises: the bug
    // was o̞ (Beck) under o (Hillenbrand). The male and child bodies are upstream's, for now
    use chimera::phonetics::planner::vowel_table;
    let columns: [&[&str]; 5] = [
        &["i", "e", "e̞", "ɛ", "a"],
        &["y", "ø", "ø̞", "œ", "ɶ"],
        &["ɯ", "ɤ", "ɤ̞", "ʌ", "ɑ"],
        &["u", "o", "o̞", "ɔ", "ɒ"],
        &["ɨ", "ɘ", "ə", "ɐ", "ɐ̞"],
    ];
    let tables = vowel_table();
    let table = &tables["female"];
    for col in columns {
        let f1: Vec<f64> = col.iter().map(|v| table.get(*v).unwrap_or_else(|| panic!("{v}")).formants[0]).collect();
        assert!(f1.windows(2).all(|w| w[0] < w[1]), "{col:?}: F1 {f1:?}");
    }
    // one entry per symbol: no ◌͙ or ◌̠ copies of a chart vowel
    assert!(!table.keys().any(|k| k.contains('\u{359}') || ["ɤ̠", "ʌ̠", "ɯ̠", "ɑ̠"].contains(&k.as_str())));
}

#[test]
fn the_jeongeum_vowels_take_their_symbol_from_the_syllable() {
    north(0);
    // 사용자 지정 2026-11-23. ㅔ [e̞] whatever the onset; ㅐ [ɛ]; ㅚ [ø̞]; ㅏ [a] (2026-11-26; was [a]); ퟅ [ɑ]; ᆟ [ɔ] (2026-12-03; [ɔ̞] before, a vowel now gone).
    // ㅣ ㅡ ㅓ ㅗ by the coda: none or a 정음 sonorant (ㄴ ㄹ ㅁ ㅿ ㆁ, ㅇ) → i ɤ ʌ o̞, any other → ɪ ɯ ɤ̞ o
    for (typed, v) in [
        ("에", "e̞"), ("게", "e̞"), ("세", "e̞"), ("네", "e̞"), ("애", "ɛ"), ("외", "ø̞"), ("아", "a"), ("악", "a"), ("ᅟퟅ", "ɑ"), ("ᅟᆟ", "ɔ"),
        ("이", "i"), ("인", "i"), ("잉", "i"), ("익", "ɪ"), ("잎", "ɪ"), ("있", "ɪ"),
        ("으", "ɤ"), ("그", "ɤ"), ("은", "ɤ"), ("극", "ɯ"), ("윽", "ɯ"),
        ("어", "ʌ"), ("거", "ʌ"), ("언", "ʌ"), ("업", "ɤ̞"), ("걱", "ɤ̞"),
        ("오", "o̞"), ("고", "o̞"), ("온", "o̞"), ("옥", "o"), ("곡", "o"),
    ] {
        assert_eq!(read(typed)[0].2, v, "{typed}");
    }
    // ㅔ is e̞ everywhere: ᅙᅦ is [ʔe̞], ㆆ sounding as usual
    let s = read("ᅙᅦ");
    assert_eq!((s[0].1.as_slice(), s[0].2.as_str()), (["ʔ".to_string()].as_slice(), "e̞"));
    // ᅟᆗ alone is [ʔʊ]
    let s = read("ᅟᆗ");
    assert_eq!((s[0].1.as_slice(), s[0].2.as_str()), (["ʔ".to_string()].as_slice(), "ʊ"));
    // ㆍ still by the onset: ə, ɐ after a 정음 sonorant (ᄛ ㅿ count; ɐ since 2026-11-27, ɑ before)
    for (typed, v) in [("ᄇᆞ", "ə"), ("ᄂᆞ", "ɐ"), ("ᅀᆞ", "ɐ"), ("ᄛᆞ", "ɐ")] {
        assert_eq!(read(typed)[0].2, v, "{typed}");
    }
}

#[test]
fn english_cup_and_jeongeum_keop_send_their_own_symbols() {
    north(0);
    // English keeps the symbol upstream registered for it ("cup" is ʌ; 사용자 지정 2026-11-24, undoing
    // the fork's ɐ); 正音 컵 is ㅓ before ㅂ = [ɤ̞]
    let g2p = EnglishG2P::new();
    let n = |t: &str| lyrics_to_syllables(t, &g2p)[0].nucleus.ipa.clone();
    assert_eq!(n("cup"), "ʌ");
    assert_eq!(n("컵"), "ɤ̞");
}

#[test]
fn eo_with_a_bansiot_coda_is_the_r_coloured_vowel() {
    north(0);
    // 사용자 지정: ᅟᅥᇫ = [ɝ] (English ɜːr); ɜ itself has no 正音 spelling. Hanzi zi ci si keep the apical ɿ
    for typed in ["ᅟᅥᇫ", "버ᇫ"] {
        assert_eq!(read(typed)[0].2, "ɝ", "{typed}");
    }
}

fn read_pl(text: &str) -> (String, String) {
    let syl = lyrics_to_syllables(text, &EnglishG2P::new());
    // the 正音 layer (the router keeps the written word in `text`)
    let t: Vec<String> = syl.iter().map(|s| s.jeongeum.clone().unwrap_or(s.text.clone())).collect();
    let ipa: Vec<String> = syl
        .iter()
        .map(|s| s.onset.iter().chain(std::iter::once(&s.nucleus)).chain(s.coda.iter()).map(|x| if x.palatalized == Some(true) { format!("{}ʲ", x.ipa) } else { x.ipa.clone() }).collect::<String>())
        .collect();
    // the east slice's tip-held y (ɨˢ ɨᶴ) is the same vowel ɨ here: these tests turn the slice on to fix the
    // reading as Polish; the held tip is tested in polish_tip_hold.rs
    (t.concat(), ipa.join(" ").replace("ɨˢ", "ɨ").replace("ɨᶴ", "ɨ"))
}

/// 폴란드어 → 正音 (《正音으로 듣고쓰다》 217–218쪽): 책의 표와 예시의 표기, 폴란드어의 소리.
#[test]
fn polish_is_written_in_jeongeum_and_sounds_polish() {
    north(0);
    for (pl, text, ipa) in [
        ("Szczebrzeszyn", "싀쳬ᇫ브ᅀᅨᇫᄉᆜᇈ", "ʃtʃɛ bʒɛ ʃɨn"),
        ("odpowiedź", "ᄋᆟᇀᄑᆟᄫᅵ에ᄎᆛ", "ɔt pɔ vʲɛtɕ"),
        ("Również", "ᄛᅮㅸ녜싀", "ɾu vɲɛʃ"),
        ("imię", "이미애", "i mʲɛ"),
        ("zęby", "ᅀᅢᆷᄇᆜ", "zɛm bɨ"),
        ("pięć", "피앤ᇹᄎᆛ", "pʲɛɲtɕ"),
        // 모음 없는 w 는 낱자 ㅸ ㆄ (사용자 지정 2026-12-09)
        ("wziąć", "ㅸᅀᅧᆫᇹᄎᆛ", "vʑɔɲtɕ"),
        ("piękny", "피앵ㅋᄂᆜ", "pʲɛŋk nɨ"),
        ("błysk", "브ᇢᅙᆜ슼", "bwɨsk"),
        ("światła", "ᄉᆛᅗᅵ아트와", "ɕfʲa twa"),
        ("Tajemny król się", "타옘ᄂᆜ크ᄛᅮᆯ섀", "ta jɛm nɨ kɾul ɕɛ"),
        ("Że nie", "ᅀᅨᇫ녜", "ʒɛ ɲɛ"),
    ] {
        let (t, i) = read_pl(pl);
        assert_eq!(jamo(&t), jamo(text), "{pl}");
        assert_eq!(i, ipa, "{pl}");
    }
    // ą ę 앞뒤: 마찰음 앞은 비모음, 낱말 끝과 무성음 앞의 유성음은 무성음
    let syl = lyrics_to_syllables("mąż", &EnglishG2P::new());
    assert_eq!(syl[0].nucleus.nasalized, Some(true));
    assert_eq!(syl[0].coda[0].ipa, "ʃ");
    // 모음 없는 낱말 (w z)은 뒤 낱말의 첫소리에 붙는다
    assert_eq!(read_pl("w każdym").1, "fka ʒdɨm");
    // 소리는 원본 PR #139 (alpatrykos) 를 따른다 (사용자 지정 2026-12-09): 권설 글자 (싀 쳬ᇫ) 는 그대로이되 소리는
    // 엔진의 후치경음 [ʃ tʃ ʒ dʒ]; 모음 앞 i 는 순음·l·ch 를 구개음화하고 k g 를 [c ɟ] 로 (t d r 은 [j] 그대로);
    // marznąć 의 rz 는 r + z (przemarznąć 의 prze- 는 그대로 [pʃ]). 폴란드어 글자가 없는 낱말도 있어 동쪽 조각으로
    north(chimera::phonetics::jeongeum::MARK_I);
    for (pl, text, ipa) in [
        ("czy", "ᄎᆜᇫ", "tʃɨ"), ("żaba", "ᅀᅣᇫ바", "ʒa ba"), ("dżem", "졔ᇟ", "dʒɛm"), ("szkoła", "싀ᄏᆟ와", "ʃkɔ wa"),
        ("pies", "피에스", "pʲɛs"), ("kiedy", "키에ᄃᆜ", "cɛ dɨ"), ("kino", "키ᄂᆟ", "ci nɔ"), ("gitara", "기타ᄛᅡ", "ɟi ta ɾa"),
        ("radio", "ᄛᅡ디ᄋᆟ", "ɾa djɔ"), ("marznąć", "마ᄛᅳᅀᅳᄂᆟᆫᇹᄎᆛ", "maɾ znɔɲtɕ"), ("przemarznąć", "ㅍ셰ᇫ마ᄛᅳᅀᅳᄂᆟᆫᇹᄎᆛ", "pʃɛ maɾ znɔɲtɕ"),
    ] {
        let (t, i) = read_pl(pl);
        assert_eq!(jamo(&t), jamo(text), "{pl}");
        assert_eq!(i, ipa, "{pl}");
    }
    // 음절을 닫는 무성 파열음 p t k 와 c [ts] 는 ㅡ 블록이 아니라 받침이다 (사용자 지정 2026-12-10: tak 탘, takt 탘ㅌ,
    // nic ᄂᆛᆾ; 그 전에는 타크 타크트 니츠). 받침 자리가 차 있으면 낱자 ㅍ ㅌ ㅋ (c 는 츠), 앞이 모음 없는 ㅡ 블록이면
    // 그 블록의 받침 (most ᄆᆟ슽). 유성음·마찰음은 그대로 ㅡ 블록; 낱말 맨 앞의 p t k 는 낱자 (아래)
    for (pl, text) in [
        ("tak", "탘"), ("takt", "탘ㅌ"), ("nic", "ᄂᆛᆾ"), ("kot", "ᄏᆟᇀ"), ("chleb", "ᅘᅳᆯ렢"), ("dąb", "ᄃᆟᆷㅍ"),
        ("bank", "방ㅋ"), ("pociąg", "ᄑᆟ췅ㅋ"), ("rząd", "ᅀᆟᇈㅌ"), ("most", "ᄆᆟ슽"), ("tekst", "텤슽"), ("Gdańsk", "그단ᇹ슼"),
        ("krzyk", "ㅋᄉᆜᇫㅋ"), ("ptak", "ㅍ탘"), ("kto", "ㅋᄐᆟ"), ("miesiąc", "미에숸츠"), ("koc", "ᄏᆟᆾ"), ("wóz", "ᄫᅮ스"),
        ("brydż", "브ᄛᆜ츼"),
    ] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    // 낱말 안에서도 음절을 닫으면 받침이다: 무성 파열음 뒤에 파열음·파찰음·비음이 오면 사전이 그 사이에서 끊는다
    // (wód‧ka /vut.ka/, mat‧ka, pięk‧ny, chęt‧ny, wszyst‧ko). 소리의 음절도 같이 옮긴다. 유음·반모음 앞은 뒤 음절의
    // 초성 그대로 (świa‧tło), 유성음도 그대로 (także 타그ᅀᅨᇫ)
    for (pl, text, ipa) in [
        ("wódka", "ᄫᅮᇀ카", "vut ka"), ("matka", "맡카", "mat ka"), ("chętny", "ᅘᅢᆫㅌᄂᆜ", "xɛnt nɨ"),
        ("wszystko", "ㆄᄉᆜᇫ슽ᄏᆟ", "fʃɨst kɔ"), ("światła", "ᄉᆛᅗᅵ아트와", "ɕfʲa twa"), ("także", "타그ᅀᅨᇫ", "ta gʒɛ"),
        ("siostra", "숴스트ᄛᅡ", "ɕɔ stɾa"),
    ] {
        let (t, i) = read_pl(pl);
        assert_eq!((jamo(&t), i.as_str()), (jamo(text), ipa), "{pl}");
    }
    // 초성 자리의 모음 없는 무성 파열음 p t k (사용자 지정 2026-12-10): 무성 장애음 앞에서는 ㅡ 없이 낱자 ㅍ ㅌ ㅋ
    // (twym ㅌᅗᆜᆷ; 그 전에는 ㅡ 블록 트ᅗᆜᆷ), 울림소리 l ł r m n ń 앞에서는 ㅡ 블록. 유성음은 그대로 ㅡ 블록 (브 그)
    // r 앞에서도 ㅡ 블록 (사용자 지정 2026-12-10: 낱자는 r 이 아닌 자음 앞에서만; 그 전에는 tronem ㅌ…, król ㅋ…, proszę ㅍ…).
    // rz 는 소리가 r 이 아니라서 낱자 그대로 (krzesło, przecież)
    for (pl, text) in [
        ("twym", "ㅌᅗᆜᆷ"), ("krzesło", "ㅋ셰ᇫ스워"), ("kto", "ㅋᄐᆟ"), ("proszę", "프ᄛᆟ섀ᇫ"), ("król", "크ᄛᅮᆯ"), ("kwiat", "ㅋᅗᅵ앝"),
        ("tronem", "트ᄛᆟ넴"), ("trawa", "트ᄛᅡᄫᅡ"), ("prawda", "프ᄛᅡㅸ다"), ("krwi", "크ᄛᅳᄫᅵ"), ("trwać", "트ᄛᅳᄫᅡᄎᆛ"), ("ptak", "ㅍ탘"), ("przecież", "ㅍ셰ᇫ쳬싀"),
        ("klasa", "클라사"), ("płyta", "프ᇢᅙᆜ타"), ("kłos", "크워스"), ("sprzedać", "슾셰ᇫ다ᄎᆛ"), ("grał", "그ᄛᅡᇢ"), ("brzmi", "브ᅀᅴ미"),
    ] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    // 비음도 울림소리라 그 앞은 ㅡ 블록 (2026-12-10; 그 전에는 낱자 ㅋ누ᄎᆛ). 무성 장애음 앞의 p t k 는 낱말 맨 앞이 아니어도
    // ㅡ 없이: 같은 무리의 앞 ㅡ 블록이 있으면 그 받침 (사용자 지정: sprzedać 슾셰ᇫ다ᄎᆛ; 그 전에는 스프…), 없으면 낱자.
    // 낱말 안에서도 사전이 그 앞에서 끊으므로 (o‧przeć, o‧twar‧ty, ła‧twy, bi‧twa) 앞 음절의 받침이 아니라 낱자
    for (pl, text) in [
        ("knuć", "크누ᄎᆛ"), ("tnie", "트녜"), ("pnie", "프녜"), ("kmin", "크민"),
        ("skrzydło", "슼ᄉᆜᇫ드워"), ("państwo", "판ᇹ슽ᅗᆟ"), ("tkwić", "ㅌㅋᅗᅵᄎᆛ"),
        ("oprzeć", "ᄋᆟㅍ셰ᇫᄎᆛ"), ("zaprzeczyć", "ᅀᅡㅍ셰ᇫᄎᆜᇫᄎᆛ"), ("otwarty", "ᄋᆟㅌᅗᅡᄛᅳᄐᆜ"), ("łatwy", "와ㅌᅗᆜ"), ("bitwa", "비ㅌᅗᅡ"),
        ("światła", "ᄉᆛᅗᅵ아트와"), ("siostra", "숴스트ᄛᅡ"), ("piękny", "피앵ㅋᄂᆜ"),
    ] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    // 무성 파열음 + s sz ś 는 사전이 그 사이에서 끊는다 (lep‧szy /ˈlɛp.ʂɨ/, tak‧sów‧ka, kap‧sel): 받침, 소리의 음절도 같이
    for (pl, text, ipa) in [("lepszy", "렢ᄉᆜᇫ", "lɛp ʃɨ"), ("taksówka", "탘수ㆄ카", "tak su fka"), ("kapsel", "캎셀", "kap sɛl"), ("ekstra", "엨스트ᄛᅡ", "ɛk stɾa"),] {
        let (t, i) = read_pl(pl);
        assert_eq!((jamo(&t), i.as_str()), (jamo(text), ipa), "{pl}");
    }
    // 접두사 + ps: 사전은 ze‧psuć /ˈzɛ.psut͡ɕ/ 로 접두사 뒤에서 끊지만 받침이다 (사용자가 듣고 확인 2026-12-10; z 는 ᅀ 이라 ᅀᅦᇁ수ᄎᆛ)
    assert_eq!(jamo(&read_pl("zepsuć").0), jamo("ᅀᅦᇁ수ᄎᆛ"));
    // 겹자음 nn: 앞 n 은 받침이 아니라 제 블록 '느', 뒤 n 은 초성 (사용자 지정 2026-12-10, 들어 보고: Anna 아느나, Kuchenne
    // 쿠ᅘᅦ느네; 그 전에는 받침 + 느 안느나, 처음에는 쿠ᅘᅦᆫ네). 소리는 그대로. 다른 겹자음은 받침 + 초성 그대로
    for (pl, text) in [("inny", "이느ᄂᆜ"), ("panna", "파느나"), ("gamma", "감마"), ("willa", "ᄫᅵᆯ라"), ("lekki", "렠키"),] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    for (pl, text, ipa) in [("Kuchenne", "쿠ᅘᅦ느네", "ku xɛn nɛ"), ("Anna", "아느나", "an na"), ("pani", "파ᄂᆛ", "pa ɲi"), ("Tajemny", "타옘ᄂᆜ", "ta jɛm nɨ")] {
        let (t, i) = read_pl(pl);
        assert_eq!((jamo(&t), i.as_str()), (jamo(text), ipa), "{pl}");
    }
    // 자음 + ł + y·u 는 자음의 ㅡ 블록에 받침 ㅱ, 이어 ᅙᆜ · 우 (사용자 지정 2026-12-10: błysk 브ᇢᅙᆜ슼; 그 전에는 자음+ㅜ 블록
    // 부ᅙᆜ슼 두우ᄀᆟ). 다른 모음 앞은 그대로 워 웨 와, 자음이 앞에 없는 ł 도 그대로 (łyżka 우ᅙᆜ…, biały …우ᅙᆜ)
    for (pl, text) in [
        ("usłyszysz", "우스ᇢᅙᆜᄉᆜᇫ싀"), ("zły", "ᅀᅳᇢᅙᆜ"), ("płyta", "프ᇢᅙᆜ타"), ("szły", "싀ᇢᅙᆜ"), ("długo", "드ᇢ우ᄀᆟ"),
        ("głupi", "그ᇢ우피"), ("głowa", "그워ᄫᅡ"), ("złe", "ᅀᅳ웨"), ("łyżka", "우ᅙᆜ싀카"), ("biały", "비아우ᅙᆜ"),
    ] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    // 받침 자리의 ń [ɲ] 은 겹받침 ㄴㆆ, koni 의 ni 는 ᄂᆛ (사용자 지정 2026-12-10: koń ᄏᆟᆫᇹ, koni ᄏᆟᄂᆛ; 그 전에는
    // ń 도 제 블록 ᄂᆛ 이라 둘이 같았다). 모음 블록이 앞에 없으면 ᄂᆛ 그대로 (pieśń)
    for (pl, text, ipa) in [
        ("koń", "ᄏᆟᆫᇹ", "kɔɲ"), ("koni", "ᄏᆟᄂᆛ", "kɔ ɲi"), ("dzień", "졘ᇹ", "dʑɛɲ"), ("tańczyć", "탄ᇹᄎᆜᇫᄎᆛ", "taɲ tʃɨtɕ"),
        ("pieśń", "피에ᄉᆛᄂᆛ", "pʲɛɕɲ"),
    ] {
        let (t, i) = read_pl(pl);
        assert_eq!((jamo(&t), i.as_str()), (jamo(text), ipa), "{pl}");
    }
    // ni 의 모음 i 는 ᆛ: ᄂᆛ (사용자 지정 2026-12-10: nic ᄂᆛᆾ, pani 파ᄂᆛ; 그 전에는 니). 모음 앞의 ni 는 그대로 (녜 냐)
    // ci si zi dzi 도 같다: 책의 표 (217쪽) 대로 경구개음의 모음 i 는 ᆛ (사용자가 표를 들어 바로잡음 2026-12-10; 그 전에는
    // 치 시 ᅀᅵ 지). 모음 앞의 i 는 구개음 표지라 y계 중성 그대로 (챠 샤 ᅀᅨ)
    for (pl, text) in [("cicho", "ᄎᆛᅘᆟ"), ("siła", "ᄉᆛ와"), ("zima", "ᅀᆛ마"), ("dzik", "ᄌᆛᆿ"), ("lepsi", "렢ᄉᆛ"), ("dzisiaj", "ᄌᆛ샤이"), ("nici", "ᄂᆛᄎᆛ"), ("wrócić", "ㅸᄛᅮᄎᆛᄎᆛ"), ("ciasto", "챠스ᄐᆟ"), ("siano", "샤ᄂᆟ"), ("ziemia", "ᅀᅨ미아"),] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    // 낱말 끝의 유성 파열음은 소리대로 받침 ㅌ (사용자 확인 2026-12-10: Dawid 의 d 는 [t]), mm 은 받침 + 초성 그대로 (gamma 감마)
    for (pl, text) in [("Dawid", "다ᄫᅵᇀ"), ("gamma", "감마")] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    for (pl, text) in [("nikt", "ᄂᆛᆿㅌ"), ("nigdy", "ᄂᆛ그ᄃᆜ"), ("pani", "파ᄂᆛ"), ("niania", "냐냐"), ("nie", "녜")] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    // 접두사 od- pod- nad- 의 d: 사전의 음절 경계가 판단한다 (사용자 지정 2026-12-10). 사전 IPA 가 d 뒤에서 끊으면
    // (odżywić /ɔdˈʐɨ.vit͡ɕ/ od‧ży‧wić, odznaka /ɔdˈzna.ka/) 그 d 는 '드' 한 블록 (ɔd. = ᄋᆟ드, pɔd. = ᄑᆟ드);
    // d 앞에서 끊으면 한 소리 (podzielić po‧dzie‧lić, nadzieja na‧dzie‧ja)
    for (pl, text) in [
        ("odżywić", "ᄋᆟ드ᅀᆜᇫᄫᅵᄎᆛ"), ("podzwrotnik", "ᄑᆟ드ᅀᅳㅸᄛᆟᇀᄂᆛᆿ"), ("odznaka", "ᄋᆟ드ᅀᅳ나카"),
        ("odrzucić", "ᄋᆟ드ᅀᆗᄎᆛᄎᆛ"), ("nadzór", "나드ᅀᅮᄛᅳ"), ("podżegać", "ᄑᆟ드ᅀᅨᇫ가ᄎᆛ"), ("odżyć", "ᄋᆟ드ᅀᆜᇫᄎᆛ"),
        ("podzielić", "ᄑᆟ졜리ᄎᆛ"), ("nadzieja", "나졔야"),
    ] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    // ż 앞은 목록 없이: 낱말 첫머리의 접두사 + ż 는 언제나 경계; 한 소리 dż 는 낱말 안의 żdż 와 외래어에만
    for (pl, ipa) in [
        ("odżywić", "ɔd ʒɨ vʲitɕ"), ("odżyć", "ɔd ʒɨtɕ"), ("odżegnać", "ɔd ʒɛ gnatɕ"), ("podżyrować", "pɔd ʒɨ ɾɔ vatɕ"),
        ("nadżerka", "nad ʒɛɾ ka"), ("nieodżywiony", "ɲɛ ɔd ʒɨ vʲɔ nɨ"), ("współodżywianie", "fspu wɔd ʒɨ vʲa ɲɛ"),
        ("odzywać", "ɔd zɨ vatɕ"), ("podziemie", "pɔd ʑɛ mʲɛ"), ("nadzorować", "nad zɔ ɾɔ vatɕ"),
        ("miażdżyca", "mʲa ʒdʒɨ tsa"), ("brydżysta", "bɾɨ dʒɨ sta"), ("Tadżyk", "ta dʒɨk"), ("dżyn", "dʒɨn"),
    ] {
        assert_eq!(read_pl(pl).1, ipa, "{pl}");
    }
    north(0);
    // 폴란드어 글자가 없어도 sz cz rz 가 든 낱말이 있으면 그 앞의 모음 없는 W 도 폴란드어 전치사로 (영어 글자 이름
    // 'double u' 가 아니다; 사용자 지정 2026-12-09)
    let (t, i) = read_pl("W Szczebrzeszynie");
    assert_eq!((jamo(&t), i.as_str()), (jamo("ㆄ싀쳬ᇫ브ᅀᅨᇫᄉᆜᇫ녜"), "fʃtʃɛ bʒɛ ʃɨ ɲɛ"));
    // 폴란드어 글자가 든 가사는 로마자 낱말을 모두 폴란드어로; 없으면 영어 그대로
    assert_eq!(read_pl("Pan się").1.split(' ').next(), Some("pan"));
}

/// 폴란드어 正音의 구분 표기 (사용자 지정 2026-12-06): 소리가 다르면 글자도 다르다. 치음 · 경구개음 · 권설음은
/// 맨 글자 · y계 중성(ᆛ) · 종성 ㅿ(또는 ㅢ) 로 갈리고, rz 는 ᅀ+w중성이 아니라 ᅀ+ᇫ, ł 앞 자음은 제 블록, r 은 ᄛ.
#[test]
fn polish_sounds_that_differ_are_written_apart() {
    // 폴란드어 글자가 없는 낱말도 있어 동쪽 조각으로 고정해 읽는다
    north(chimera::phonetics::jeongeum::MARK_I);
    for (pl, text) in [
        // 그 전에는 둘씩 같은 글자였다: syn = szyn = ᄉᆜᆫ, rzeka 와 złe 가 둘 다 ᅀᅰ, lak = rak = 라크
        ("syn", "ᄉᆜᆫ"), ("szyn", "ᄉᆜᇈ"), ("cyrk", "ᄎᆜᄛᅳᆿ"), ("czy", "ᄎᆜᇫ"),
        ("zysk", "ᅀᆜ슼"), ("życie", "ᅀᆜᇫ쳬"), ("dżem", "졔ᇟ"),
        ("rzeka", "ᅀᅨᇫ카"), ("złe", "ᅀᅳ웨"), ("krzesło", "ㅋ셰ᇫ스워"), ("także", "타그ᅀᅨᇫ"), ("przy", "ㅍᄉᆜᇫ"), ("żaba", "ᅀᅣᇫ바"), ("zła", "ᅀᅳ와"),
        ("lak", "랔"), ("rak", "ᄛᅡᆿ"), ("Ale", "알레"),
        // 낱말 끝 ź dź 는 ś ć 와 같은 ᄉᆛ ᄎᆛ (sz cz 의 싀 츼 와 갈린다)
        ("wieś", "ᄫᅵ에ᄉᆛ"), ("gałęź", "가왜ᇰᄉᆛ"), ("bicz", "비츼"), ("kosz", "ᄏᆟ싀"),
        // 경구개 + 모음은 y계 중성 한 블록
        ("niania", "냐냐"), ("ciasto", "챠스ᄐᆟ"), ("siano", "샤ᄂᆟ"), ("źle", "ᅀᆛᆯ레"),
        // ą 의 비모음은 ㅗᇰ, 낱말 끝 ę 는 구강
        ("są", "소ᇰ"), ("mąż", "모ᇰ싀"), ("się", "섀"),
        // ć dź 앞 [ɲ] 는 ㄴㆆ, t 앞 [n] 은 ㄴ
        ("chęć", "ᅘᅢᆫᇹᄎᆛ"), ("chętny", "ᅘᅢᆫㅌᄂᆜ"),
        // 받침이 더 선 권설 음절은 ᇫ 와 겹친 겹받침, trz drz 는 cz dż, 권설 + y 는 ㅢ + ᇫ, k g 앞 ę 는 비모음 아닌 ㅇ
        ("szczęście", "싀챼ᇲᄉᆛ쳬"), ("trzcinie", "츼ᄎᆛ녜"), ("trzy", "ᄎᆜᇫ"), ("drzewo", "졔ᇫᄫᆟ"), ("kosz", "ᄏᆟ싀"), ("koszy", "ᄏᆟᄉᆜᇫ"), ("ręka", "ᄛᅢᆼ카"), ("brzmi", "브ᅀᅴ미"),
        ("przyjaciel", "ㅍᄉᆜᇫ야쳴"),
        // 권설 + y 는 ᆜ + ᇫ (사용자 지정 2026-12-07; rzy ży 도 ᅀᆜᇫ)
        ("szyba", "ᄉᆜᇫ바"), ("czuje", "ᄎᆗ예"), ("miesiąc", "미에숸츠"), ("żona", "ᅀᆟᇫ나"), ("pociąg", "ᄑᆟ췅ㅋ"), ("siostra", "숴스트ᄛᅡ"), ("czoło", "ᄎᆟᇫ워"), ("rząd", "ᅀᆟᇈㅌ"), ("chrząszcz", "ᅘᅳ쇼ᇲ싀츼"),
        // k g 앞 n 은 [ŋ] 받침 ㅇ (사용자 지정 2026-12-08)
        ("Szymankowszczyzna", "ᄉᆜᇫ망ᄏᆟㆄ싀ᄎᆜᇫᅀᅳ나"), ("bank", "방ㅋ"), ("ojczyzna", "ᄋᆟ이ᄎᆜᇫᅀᅳ나"), ("wciąż", "ㆄ쵸ᇰ싀"), ("zarzucasz", "ᅀᅡᅀᆗ차싀"), ("szukać", "ᄉᆗ카ᄎᆛ"), ("żółw", "ᅀᆗᇢㆄ"), ("dżyngiel", "ᄌᆜᇫᆼ기엘"),
        // 권설 + ą ę + [ɲ]: 종성 ㅿ ㄴ ㆆ 대신 ㆆ 을 중성 j 로 (사용자 지정 2026-12-09)
        ("żąć", "ᅀᅧᇈᄎᆛ"), ("żęcie", "ᅀᅤᇈ쳬"), ("rządzić", "ᅀᅧᇈᄌᆛᄎᆛ"), ("rzędzie", "ᅀᅤᇈ졔"), ("zarządzić", "ᅀᅡᅀᅧᇈᄌᆛᄎᆛ"), ("szczędzić", "싀챼ᇈᄌᆛᄎᆛ"),
        // tsz 도 cz 한 자음 (사용자 지정 2026-12-09)
        ("najświętszy", "나이ᄉᆛᅗᅵ앤ᄎᆜᇫ"),
        // j + o 는 ㅕ (사용자 지정 2026-12-09)
        ("jodła", "여드와"),
        // 경구개 + io ią: 유성 자음 뒤 ㅕ, 무성 자음 뒤 ㅝ (사용자 지정 2026-12-09)
        ("anioł", "아녀ᇢ"), ("zioło", "ᅀᅧ워"), ("dziobak", "져밬"), ("ciocia", "춰챠"), ("cios", "춰스"), ("moje", "ᄆᆟ예"), ("mojo", "ᄆᆟ여"), ("życie", "ᅀᆜᇫ쳬"),
        // 모음 앞이 아닌 ł 은 종성 ㅱ (사용자 지정 2026-12-07); 받침 자리가 차 있으면 '우'
        ("grał", "그ᄛᅡᇢ"), ("był", "ᄇᆜᇢ"), ("brzmiał", "브ᅀᅴ미아ᇢ"), ("sił", "ᄉᆛᇢ"), ("jabłko", "야브ᇢᄏᆟ"), ("cieszył", "쳬ᄉᆜᇫ우"), ("dziękuję", "쟹쿠얘"),
    ] {
        assert_eq!(jamo(&read_pl(pl).0), jamo(text), "{pl}");
    }
    north(0);
}

/// 폴란드어로 읽는 때 (사용자 지정 2026-12-06): 폴란드어 글자가 든 가사는 자동으로, 동쪽 조각(ɨ ㅣ)은 그런 글자가
/// 없어도 폴란드어로 고정한다. ó 는 스페인어 corazón 에도 있어 신호로 보지 않는다.
#[test]
fn polish_is_found_by_its_letters_or_fixed_by_the_east_slice() {
    use chimera::phonetics::jeongeum::MARK_I;
    north(0);
    let english = read_pl("syn").1;
    assert_ne!(english, "sɨn", "no Polish letter, east off: not Polish");
    assert_eq!(read_pl("syn ż").1.split(' ').next(), Some("sɨn"));
    north(MARK_I);
    assert_eq!(read_pl("syn").1, "sɨn");
    north(0);
    // 그 전에는 ó 하나로 폴란드어가 되어 [tsɔ ɾa zun] 으로 읽었다
    assert_ne!(read_pl("corazón").1, "tsɔ ɾa zun", "ó alone is not Polish");
    // ó 만 있는 폴란드어 (król) 는 다른 폴란드어 글자나 동쪽 조각이 있어야 폴란드어로 읽는다
    north(MARK_I);
    assert_eq!(jamo(&read_pl("Tajemny król").0), jamo("타옘ᄂᆜ크ᄛᅮᆯ"));
    north(0);
    // dz 도 폴란드어 낱말의 신호 (사용자 지정 2026-12-09): odznaka 는 동쪽 조각 없이도 폴란드어
    assert_eq!(read_pl("odznaka").1, "ɔd zna ka");
    // 폴란드어가 쓰지 않는 라틴 글자가 있으면 자동 인식은 폴란드어가 아니다 (사용자 지정 2026-12-09):
    // 헝가리어 sz [s] 를 [ʃ] 로, 독일어 rz 를 [ʒ] 로 읽지 않는다
    assert!(!read_pl("szép szia").1.contains('ʃ'), "Hungarian é: not Polish");
    assert!(!read_pl("größer Herz").1.contains('ʒ') && !read_pl("größer Herz").1.contains('ʃ'), "German ö ß: not Polish");
    assert!(!read_pl("čaša kuća").1.contains("tɕa"), "Croatian č š: not Polish even with ć");
    // 동쪽 조각은 그래도 폴란드어로 고정한다
    north(MARK_I);
    assert_eq!(read_pl("syn é").1.split(' ').next(), Some("sɨn"));
    north(0);
}

/// 가로지른 ㅡ (ᅼ ᆣ ᆜ) 와 블록 + 낱글자 ㅡ 는 초성의 갈래로 읽는다 (사용자 지정 2026-11-27; 스위치가 모두 꺼진 중립):
/// ㄱ ㄷ ㅂ ㅈ ㅸ 은 유성 자음 + 모음 + [ɤ], ㅋ ㅌ ㅍ ㅊ ㆄ 은 모음 + [ɤ̤], 정음 sonorant 는 모음 + [ɝ], ᄉᆜ 은 [ɕi].
/// 초성 없는 ᆜ 는 [iɯ] (2026-11-26), [ɨ] 는 ᅙᆜ.
#[test]
fn typed_i_eu_is_i_then_eu() {
    north(0);
    for (w, ipa) in [
        ("ᄉᆜ", "ɕiɤ̤"), ("ᄉᆜᆫ", "ɕiɤ̤n"), ("ᅟᆜ", "iɯ"), ("ᅙᆜ", "ʔɨ"),
        ("ᄃᆜ", "diɤ"), ("ᄇᅼ", "bɐɤ"), ("ᄇᆣ", "baɤ"), ("ᄫᅼ", "βɐɤ"),
        ("ᄏᅼ", "kɐɤ̤"), ("ᄐᆣ", "taɤ̤"), ("ᄎᆜ", "tɕiɤ̤"),
        ("ᄂᆜ", "niɝ"), ("ᄂᅼ", "nɐɝ"), ("ᄆᆣ", "maɝ"),
        ("베ㅡ", "be̞ɤ"), ("데ㅡ", "de̞ɤ"), ("배ㅡ", "bɛɤ"), ("케ㅡ", "ke̞ɤ̤"), ("메ㅡ", "me̞ɝ"),
        // 초성 없음과 ㅎ ㄲ ㄸ ㅃ ㅉ ㅆ 은 모음 + [ɤ], ㅅ + ᅼ ᆣ 는 모음 + [h], ㅗㅡ = [oʊ] (2026-11-27 밤)
        ("ᅟᅼ", "ɐɤ"), ("ᅟᆣ", "aɤ"), ("ᄒᅼ", "hɐɤ̤"), ("ᄒᆣ", "haɤ̤"), ("ᄒᆜ", "hiɤ̤"), ("ᄄᆣ", "tʔaɤ"), ("ᄊᆣ", "saɤ"), ("ᄉᅼ", "sɐɤ̤"), ("ᄉᆣ", "saɤ̤"),
        ("세ㅡ", "se̞ɤ"), ("에ㅡ", "e̞ɤ"), ("오ㅡ", "oʊ"), ("노ㅡ", "noʊ"),
    ] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
        let syl = lyrics_to_syllables(w, &EnglishG2P::new());
        assert_eq!(syl[0].nucleus.breathy, None, "{w}");
    }
}

/// 데바나가리로 넣은 유성 유기음: 숨은 모음 앞 (터진 직후), 구절 끝에서만 모음 뒤에도 숨이 따른다 (사용자 지정
/// 2026-11-24). 직접 입력한 ᄃᅼ ᄀᅼ 은 다르다 (2026-11-27): 유성 자음 + ㅡ 로 풀리는 모음이고 뒤에 숨을 덧붙이지 않는다.
#[test]
fn a_breathy_syllable_breathes_out_after_its_vowel_only_at_a_phrase_end() {
    north(0);
    let syl = lyrics_to_syllables("ध घ, भ का ध", &EnglishG2P::new());
    let codas: Vec<String> = syl.iter().map(|s| s.coda.iter().map(|c| c.ipa.as_str()).collect()).collect();
    assert_eq!(codas, ["", "h", "", "", "h"]);
    let breathy: Vec<bool> = syl.iter().map(|s| s.onset[0].breathy == Some(true)).collect();
    assert_eq!(breathy, [true, true, true, false, true], "{:?}", syl.iter().map(|s| s.text.clone()).collect::<Vec<_>>());
    // 직접 입력한 ᄃᅼ ᄀᅼ (스위치 꺼짐): 유성 자음 + ㅡ 로 풀리는 모음, 뒤에 숨을 덧붙이지 않는다
    let typed = lyrics_to_syllables("ᄃᅼ ᄀᅼ, ᄇᆣ", &EnglishG2P::new());
    let said: Vec<String> = typed.iter().map(|s| format!("{}{}{}", s.onset[0].ipa, s.nucleus.ipa, s.coda.iter().map(|c| c.ipa.as_str()).collect::<String>())).collect();
    assert_eq!(said, ["dɐɤ", "gɐɤ", "baɤ"]);
    assert!(typed.iter().all(|s| s.onset[0].breathy.is_none()));
}

/// 받침 ㆁ 은 프랑스어 비모음의 표지: 중성 + ㆁ 을 한 묶음으로 비모음 다섯에 잇는다 (사용자 지정 2026-11-24).
#[test]
fn a_vowel_with_a_yesieung_coda_is_one_french_nasal_vowel() {
    north(0);
    for (w, onset, v) in [("커ᇰ", "k", "ɒ"), ("ᄏힺᇰ", "k", "ɒ"), ("ᅟힺᇰ", "", "ɒ"), ("ᄫᅡᇰ", "β", "ɛ"), ("패ᇰ", "p", "ɛ"), ("보ᇰ", "p", "ɔ"), ("ᅟᆟᇰ", "", "œ"), ("롸ᇰ", "", "ɛ")] {
        let syl = lyrics_to_syllables(w, &EnglishG2P::new());
        assert_eq!(syl.len(), 1, "{w}");
        assert_eq!(syl[0].nucleus.ipa, v, "{w}");
        assert_eq!(syl[0].nucleus.nasalized, Some(true), "{w}");
        assert!(syl[0].coda.is_empty(), "{w}: {:?}", syl[0].coda);
        if !onset.is_empty() {
            assert_eq!(syl[0].onset[0].ipa, onset, "{w}");
        }
    }
    // 다섯 묶음 밖의 모음 + ㆁ 은 正音에 없는 표기: 소리를 지어내지 않는다
    for w in ["으ᇰ", "우ᇰ", "에ᇰ", "이ᇰ"] {
        assert!(lyrics_to_syllables(w, &EnglishG2P::new()).is_empty(), "{w}");
    }
    // 받침 ㅇ 은 그대로 [ŋ]
    let syl = lyrics_to_syllables("강", &EnglishG2P::new());
    assert_eq!(syl[0].coda[0].ipa, "ŋ");
    assert_eq!(syl[0].nucleus.nasalized, None);
}

/// 포르투갈어 비이중모음: ᆟ + ᅌᅮ = [ɐ̃w] 한 음절 (coração 꼬라ᄉᆟᅌᅮ, 사용자 지정 2026-11-24).
#[test]
fn eo_then_ngu_is_the_portuguese_nasal_diphthong() {
    north(0);
    let syl = lyrics_to_syllables("꼬라ᄉᆟᅌᅮ", &EnglishG2P::new());
    assert_eq!(syl.len(), 3);
    let last = &syl[2];
    assert_eq!(jamo(&last.text), jamo("ᄉᆟᅌᅮ"));
    assert_eq!((last.onset[0].ipa.as_str(), last.nucleus.ipa.as_str(), last.coda[0].ipa.as_str()), ("s", "ɐ", "w"));
    assert_eq!(last.nucleus.nasalized, Some(true));
    // ᆟ 홀로는 그대로 [ɔ], ᅌᅮ 홀로도 그대로
    assert_eq!(read_pl("ᄉᆟ 우").1, "sɔ u");
}

/// θ ð 는 초성 ㅌ ㄷ + 모음의 ㅡ + 받침 ㅿ 세 성분이 다 있을 때만; ㅡ 가 없으면 받침 ㅿ 은 권설 (사용자 지정 2026-11-24).
#[test]
fn the_dental_fricatives_need_all_three_parts() {
    north(0);
    for (w, onset, v) in [("ᄐힺᇫ", "θ", "ʌ"), ("ᄐힹᇫ", "θ", "a"), ("타ᇫ", "ʈ", "a"), ("터ᇫ", "ʈ", "ʌ"), ("ᄃힺᇫ", "ð", "ʌ"), ("다ᇫ", "ɖ", "a"), ("따ᇫ", "ʈ", "a")] {
        let syl = lyrics_to_syllables(w, &EnglishG2P::new());
        assert_eq!(syl[0].onset[0].ipa, onset, "{w}");
        assert_eq!(syl[0].nucleus.ipa, v, "{w}");
        assert!(syl[0].coda.is_empty(), "{w}");
    }
    // ɪ 는 언제나 [ɪʔ] (사용자 지정 2026-11-27).
    // 세 자리 code 에 붙은 ㅣ 는 [ɪ]; 그 ㅿ 은 받침이 아니어서 다른 모음의 받침 규칙에도 들지 않는다
    for (w, ipa) in [("듸ᇫ", "ðɪʔ"), ("틔ᇫ", "θɪʔ"), ("틔ᇫᆼ", "θɪʔŋ"), ("ᄃힺᇫ", "ðʌ"), ("ᄐힺᇫᆨ", "θɤ̞k")] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
    let syl = lyrics_to_syllables("타ᇫ 따ᇫ", &EnglishG2P::new());
    assert_eq!((syl[0].onset[0].aspirated, syl[1].onset[0].aspirated), (Some(true), Some(false)));
}

/// 낱자 ㅋ ㅌ ㅅ ㅎ 은 모음 없이 자음으로만 읽는다; ㅡ 를 적으면 [ɤ] 가 난다 (사용자 지정 2026-11-24).
/// 듸ᇫㅅ = 영어 this [ðɪs], 듸ᇫ스 = 한국인이 외래어로 읽는 [ðɪ sɤ].
#[test]
fn a_lone_consonant_letter_is_a_bare_consonant() {
    north(0);
    for (w, ipa) in [("듸ᇫㅅ", "ðɪʔs"), ("듸ᇫ스", "ðɪʔ sɤ"), ("틔ᇫᆼㅋ", "θɪʔŋk"), ("ㅅ타", "sta"), ("버스", "pʌ sɤ"), ("ㅸ", "βə"), ("ㆄ", "fə")] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
}

/// 받침 ㅿ = 권설음화: 혀끝을 쓰지 않는 초성에서는 모음 뒤의 권설 접근음 [ɻ] (파ᇫ = par; 사용자 지정 2026-11-24).
#[test]
fn a_bansiot_coda_after_a_non_coronal_onset_is_a_retroflex_approximant() {
    north(0);
    for (w, ipa) in [("파ᇫ", "paɻ"), ("가ᇫ", "kaɻ"), ("아ᇫ", "aɻ"), ("모ᇫ", "mo̞ɻ"), ("버ᇫ", "pɝ"), ("어ᇫ", "ɝ"), ("다ᇫ", "ɖa")] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
}

/// 혀끝 초성 + 받침 ㅿ 은 초성이 권설음: ㄴ ɳ · ㅅ ʂ · ㅈ dʐ (유성) · ㅊ tʂ. 받침 ㄴㅿ(ᇈ) 은 권설 비음 [ɳ]
/// (산스크리트 jaṇ = 저ᇈ). 북경어의 즤 츼 는 ㅢ 로 적어 겹치지 않는다 (사용자 지정 2026-11-24).
#[test]
fn a_bansiot_coda_makes_a_coronal_onset_retroflex() {
    north(0);
    for (w, ipa) in [("나ᇫ", "ɳa"), ("사ᇫ", "ʂa"), ("자ᇫ", "dʐa"), ("저ᇫ", "dʐʌ"), ("차ᇫ", "tʂa"), ("저ᇈ", "dʐʌɳ"), ("셔ᇈ", "ʂʌɳ"), ("가ᇈ", "kaɳ"), ("떠ᇫ", "ʈʌ"), ("터ᇫ", "ʈʌ"), ("더ᇫ", "ɖʌ"), ("셔ᇫ", "ʂʌ"), ("즤", "tʂʅ"), ("저", "tɕʌ")] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
}

/// ㅡ 는 유성 표지: ㅈ ㄷ ㅂ + ㅡ결합 모음은 유성음 + 남은 모음 (ᄌힺ = 산스크리트 ja, ᄌힹ = jā; 사용자 지정 2026-11-24).
#[test]
fn a_combined_eu_vowel_voices_its_onset() {
    north(0);
    for (w, ipa) in [("ᄌힺ", "dʑʌ"), ("ᄌힹ", "dʑa"), ("ᄃힹ", "da"), ("ᄇힺ", "bʌ"), ("저", "tɕʌ")] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
}

/// 한글 발음 규칙 둘만 正音 처리기에 넣는다 (ㅎ 거센소리 되기, 구개음화): 글은 그대로, 소리만.
/// 받침 ㅎ 이 인두 표지인 음절(중성에 ㆍ, 그리고 듷 ᅀᅳᇂ)과 겹받침 ㄶ ㅀ 은 건드리지 않는다.
#[test]
fn h_aspirates_its_neighbour_and_t_palatalises_before_i() {
    north(0);
    for (w, ipa) in [
        ("좋다", "tɕo̞ ta"),
        ("놓고", "no̞ ko̞"),
        ("좋아", "tɕo̞ a"),
        ("놓은", "no̞ ɤn"),
        ("입학", "i pak"),
        ("같이", "ka tɕi"),
        ("굳이", "ku dʑi"),
        ("닫히다", "ta tɕi da"),
        ("붙여", "pu tɕjʌ"),
    ] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
    // 인두 표지 ㅎ 뒤의 ㅂ ㄷ 은 그대로 (ᄄퟅᇂ빕 ṭabīb, 듷다)
    for (w, onset) in [("ᄄퟅᇂ빕", "p"), ("듷다", "t"), ("싫다", "t"), ("않다", "d")] {
        let syl = lyrics_to_syllables(w, &EnglishG2P::new());
        // 듷 = ðˤ 은 자음만인 음절이라 다 의 첫소리 앞에 붙는다 ([ðʕta]): ㄷ 은 첫소리의 마지막
        assert_eq!(syl.last().unwrap().onset.last().unwrap().ipa, onset, "{w}");
        assert_ne!(syl.last().unwrap().onset.last().unwrap().vot, Some(0.08), "{w}");
    }
}

/// 받침 ㅅ ㅆ, 연음, 된소리, 인두 표지 (사용자 지정 2026-11-26).
#[test]
fn codas_link_to_a_vowel_and_s_is_unreleased_at_a_word_end() {
    north(0);
    for (w, ipa) in [
        ("여섯", "jʌ sɤ̞t"),
        ("여섯은", "jʌ sɤ̞s ɤn"),
        ("했었지", "hɛt sɤ̞t tɕʔi"),
        ("먹어", "mʌ gʌ"),
        ("물이", "mu ɾi"),
        ("강이", "kaŋ i"),
        ("아까", "a kʔa"),
        ("아빠", "a pʔa"),
        ("오또", "o̞ tʔo̞"),
        ("가짜", "ka tɕʔa"),
        ("알ᄅퟅᇂ아", "al ɾɑʕ a"),
        ("듷아", "ðʕa"),
        ("ᅀᅳᇂ아", "zʕa"),
        ("ᄒퟅᇹ", "ħɑ"),
    ] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
}

/// 프랑스어 r: 받침 ㅎ + 다음 음절 ㄹ (Paris 빻리), 받을 음절이 없으면 겹받침 ㅎㄹ (merci 메ᇶ씨).
#[test]
fn the_french_r_is_h_then_l_or_the_hl_coda() {
    north(0);
    for (w, ipa) in [("빻리", "pʔa ʁi"), ("메ᇶ씨", "me̞ʁ ɕi"), ("멯ㄹ씨", "me̞ʁ ɕi")] {
        assert_eq!(read_pl(w).1, ipa, "{w}");
    }
}

/// Mood 페이지 네 조각 스위치의 ㅣ → ɨ (사용자 지정 2026-11-26): 꺼진 것이 기본이고, 켜면 ᆜ 가 [ɨ].
/// 나머지 세 조각은 자리만 있고 읽기를 바꾸지 않는다.
#[test]
fn the_i_switch_reads_the_yi_vowel_as_barred_i() {
    north(0);
    use chimera::phonetics::jeongeum::{MARK_I, set_marks};
    for (bits, w, ipa) in [(0, "ᄉᆜ", "ɕiɤ̤"), (MARK_I, "ᄉᆜ", "sɨ"), (MARK_I, "ᄇᆜ", "pɨ"), (MARK_I, "ᅙᆜ", "ʔɨ"), (0, "ᅙᆜ", "ʔɨ"), (MARK_I, "시", "ɕi")] {
        north(bits);
        assert_eq!(read_pl(w).1, ipa, "{w} with switches {bits}");
    }
    set_marks(0);
}

/// ㅡ → ḥ 스위치 (사용자 지정 2026-11-26): 산스크리트·힌디어를 정음으로 적었을 때의 읽기. 꺼지면 기본 그대로다.
#[test]
fn the_eu_switch_reads_sanskrit_and_hindi() {
    north(0);
    use chimera::phonetics::jeongeum::{MARK_EU, set_marks};
    let ipa = |t: &str| read_pl(t).1.replace(' ', ".");
    let cases = [
        ("ᅟᆜ", "iɯ", "iɤ̤"),
        ("이ퟛ", "ir", "iɽ"),            // 종성 ㄹㆁ 은 정음 sonorant: 앞 모음이 [i]
        // 꺼짐: 모음이 숨 섞인 ㅡ 로 풀린다 (중립). 켜짐: 유성 유기음 + 그 모음 (인도 발음; 낱말이 구절 끝이라 뒤에도 숨)
        ("ᄀᅼ", "gɐɤ", "gɐh"),
        ("ᄃᆣ", "daɤ", "dah"),
        ("ᄇᅼᆫ", "bɐɤn", "bɐn"),
        ("ᄃᆜ", "diɤ", "di"),
        ("ᄂᅼ", "nɐɝ", "nɐɦ"),           // 정음 sonorant 뒤: 꺼짐은 [ɝ] 로 풀리고, 켜짐은 끝에 [ɦ]
        ("ᄏᅼ", "kɐɤ̤", "kɐɤ̤"),          // ㅋ ㅌ ㅍ ㅊ 뒤: 켜도 꺼도 같다
        ("뻐ퟛ나", "pʔʌr.na", "pʌɽ.na"),   // 종성 ㄹㆁ 은 정음 sonorant: ㅓ = [ʌ]
        ("뻟나", "pʔʌʀ.na", "pʌɽɦ.na"),
        ("베ㅡ", "be̞ɤ", "be"),            // भे: 평소 [be̞ɤ̤], 켜면 유성 유기음 [bʱe]
        ("게ㅡ", "ge̞ɤ", "ge"),
        ("까", "kʔa", "ka"),
        ("따", "tʔa", "ta"),
        ("짜", "tɕʔa", "tɕa"),
        ("차ᇹ", "tɕaʔ", "tɕa"),          // च: 초성 ㅊ + 종성 ㆆ = 기식 없는 tɕ, ㆆ 은 소리 나지 않는다
        ("처ᇹ", "tɕɤ̞ʔ", "tɕɤ̞"),         // 모음은 받침 있는 음절의 값: 쩌 [tɕʌ] 와 갈린다
        ("쩌", "tɕʔʌ", "tɕʌ"),
        ("차", "tɕa", "tɕa"),
        ("ᅟᅡᇗ", "aɭ", "aɭ"),
        ("하", "ha", "ɦa"),
        ("라", "ɾa", "ɾa"),
        ("가", "ka", "ga"),
        ("자", "tɕa", "dʒa"),
        ("다", "ta", "da"),
        ("바", "pa", "ba"),
        ("사", "sa", "ɕa"),
        ("싸", "sa", "sa"),
        ("씨", "ɕi", "si"),
        ("사ᇫ", "ʂa", "ʂa"),
    ];
    for (text, off, on) in cases {
        north(0);
        assert_eq!(ipa(text), off, "{text} (off)");
        north(MARK_EU);
        assert_eq!(ipa(text), on, "{text} (on)");
    }
    set_marks(0);
}

/// ᅌᅥ = [əɝ] (받침이 붙어도), ᅌᅥᇫ = [ɻ] (사용자 지정 2026-11-27).
#[test]
fn ng_eo_is_the_mandarin_er_and_with_bansiot_its_consonant() {
    north(0);
    for (text, ipa) in [
        ("\u{114C}\u{1165}", "əɝ"),
        ("\u{114C}\u{1165}\u{11EB}", "əɝ"),            // 홀로: 제 음절
        ("우안\u{114C}\u{1165}\u{11EB}", "u anɻ"),       // 단어 끝: 앞 음절의 받침 (儿화)
        ("\u{114C}\u{1165}\u{11EB}아", "ɻa"),           // 모음 앞: 첫소리
        ("\u{114C}\u{1165}\u{11AB}", "əɝn"),           // 받침이 붙어도 [əɝ]
    ] {
        assert_eq!(read_pl(text).1, ipa, "{text}");
    }
}

/// The Tone page's Select knob (사용자 지정 2026-11-29): Han characters sing their tones as pitch bends, and
/// tone-mute reads them as the original CHIMERA does, the same sounds without a bend.
#[test]
fn tone_mute_sings_han_characters_without_their_tones() {
    north(0);
    use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_MUTE, JeongeumHan, set_han_tones};
    use chimera::phonetics::mandarin::MandarinLexicon;
    use chimera::phonetics::syllables::read_lyrics;
    let mut l = MandarinLexicon::new();
    l.load("你\tni3\n好\thao3\n去\tqu4\n学\txue2\n");
    let read = || read_lyrics("你好去学", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_BEIJING);
    let toned = read();
    assert!(toned.iter().all(|s| s.tone.is_some()), "北京 gives every syllable its tone's target");
    set_han_tones(HAN_TONES_MUTE);
    let muted = read();
    set_han_tones(HAN_TONES_BEIJING);
    assert!(muted.iter().all(|s| s.pitch.is_empty() && s.tone.is_none()));
    let sound = |v: &[chimera::phonetics::Syllable]| v.iter().map(|s| (s.text.clone(), s.nucleus.ipa.clone())).collect::<Vec<_>>();
    assert_eq!(sound(&toned), sound(&muted), "the spelling and the sounds stay");
}

/// The Select knob's 東北 (사용자 지정 2026-11-29): the same sounds and the same tone classes as 北京, sung
/// with Northeastern Mandarin's tone values 44 · 35 · 213 · 53, two semitones a level around the note,
/// gliding between the levels.
#[test]
fn dongbei_sings_the_same_syllables_with_its_own_tone_values() {
    north(0);
    use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_DONGBEI, JeongeumHan, set_han_tones};
    use chimera::phonetics::mandarin::MandarinLexicon;
    use chimera::phonetics::syllables::read_lyrics;
    let mut l = MandarinLexicon::new();
    l.load("妈\tma1\n麻\tma2\n马\tma3\n骂\tma4\n");
    let read = || read_lyrics("妈麻马骂马", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_BEIJING);
    let beijing = read();
    set_han_tones(HAN_TONES_DONGBEI);
    let dongbei = read();
    set_han_tones(HAN_TONES_BEIJING);
    let sound = |v: &[chimera::phonetics::Syllable]| v.iter().map(|s| (s.text.clone(), s.nucleus.ipa.clone())).collect::<Vec<_>>();
    assert_eq!(sound(&beijing), sound(&dongbei));
    let st = |i: usize| dongbei[i].pitch.iter().map(|b| b.st).collect::<Vec<_>>();
    assert_eq!(st(0), [2.0], "44: level, a step above the note");
    assert_eq!(st(1), [0.0, 4.0], "35");
    assert_eq!(st(2), [-2.0, -4.0], "213 inside a phrase: 21");
    assert_eq!(st(3), [4.0, 0.0], "53");
    assert_eq!(st(4), [-2.0, -4.0, 0.0], "213 at the end of a phrase");
    assert!(dongbei[1].pitch[1].ramp_in.is_some(), "the pitch glides to the second level");
    assert!(beijing.iter().all(|s| s.pitch.is_empty() && s.tone.is_some()) && dongbei.iter().all(|s| s.tone.is_none()), "北京 sings targets, 東北 bends");
}

/// 앞에 자음이 없는 北京 ou 와 o, 3성 bo po mo fo 의 둘째 블록은 초성 ㅇ 으로 적는다 (사용자 지정 2027-01-02):
/// 歐洲 ᄋᆟ우져우, 哦 ᄋᆟᅌᅥ, 跛 ᄈᆟᄋힺ. 그 전에는 초성 채움 (U+115F) 이라 초성 자리가 비어 보였다. 소리는 중국어 처리기의 것 그대로다.
#[test]
fn a_beijing_block_without_an_initial_is_written_with_ieung() {
    north(0);
    use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, JeongeumHan, pinyin_to_jeongeum, set_han_tones};
    use chimera::phonetics::mandarin::MandarinLexicon;
    use chimera::phonetics::syllables::read_lyrics;
    for (py, want) in [
        ("ou1", "\u{110B}\u{119F}우"),
        ("ou2", "\u{110B}\u{119F}\u{114C}\u{116E}"),
        ("ou3", "\u{110B}\u{D7BA}우"),
        ("ou4", "\u{110B}\u{119F}\u{1159}\u{116E}"),
        ("ou5", "\u{110B}\u{119F}우"),
        ("o1", "\u{110B}\u{119F}어"),
        ("o2", "\u{110B}\u{119F}\u{114C}\u{1165}"),
        ("o3", "\u{110B}\u{119F}\u{110B}\u{D7BA}"),
        ("o4", "\u{110B}\u{119F}"),
        ("o5", "\u{110B}\u{119F}어"),
        ("bo3", "\u{1108}\u{119F}\u{110B}\u{D7BA}"),
        ("po3", "\u{1111}\u{119F}\u{110B}\u{D7BA}"),
        ("mo3", "\u{1106}\u{119F}\u{110B}\u{D7BA}"),
        ("fo3", "\u{1157}\u{119F}\u{110B}\u{D7BA}"),
    ] {
        assert_eq!(pinyin_to_jeongeum(py), Some(want), "{py}");
    }
    let mut l = MandarinLexicon::new();
    l.load("歐\tou1\n洲\tzhou1\n偶\tou3\n像\txiang4\n");
    set_han_tones(HAN_TONES_BEIJING);
    let text = |s: &str| read_lyrics(s, &[&JeongeumHan(&l)]).iter().map(|s| s.jeongeum.clone().unwrap()).collect::<String>();
    assert_eq!(text("歐洲"), "\u{110B}\u{119F}우져우");
    assert_eq!(text("偶像"), "\u{110B}\u{D7BA}우샹");
}

/// 東北 reads a character with the tone class it has in Harbin (사용자 지정 2026-11-30): 国 is a second
/// tone in the lexicon and a third in Harbin, so 東北 sings it 21 inside a phrase where 北京 sings a
/// second tone. A character the table doesn't list keeps the lexicon's tone, a reading with
/// another tone than the one the table goes by is left alone, and the third-tone sandhi follows
/// the region's tones.
#[test]
fn dongbei_reads_a_character_with_harbins_tone_class() {
    north(0);
    use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_DONGBEI, JeongeumHan, set_han_tones};
    use chimera::phonetics::mandarin::MandarinLexicon;
    use chimera::phonetics::syllables::read_lyrics;
    let mut l = MandarinLexicon::new();
    l.load("国\tguo2\n家\tjia1\n好\thao3\n长\tzhang3\n很\then3\n");
    l.load_region(HAN_TONES_DONGBEI, "国\t23\n长\t31\n");
    assert_eq!(l.read_in("国家", HAN_TONES_BEIJING), ["guo2", "jia1"]);
    assert_eq!(l.read_in("国家", HAN_TONES_DONGBEI), ["guo3", "jia1"]);
    assert_eq!(l.read_in("国好", HAN_TONES_DONGBEI), ["guo2", "hao3"], "third + third: the first is sung second");
    assert_eq!(l.read_in("很长", HAN_TONES_DONGBEI), ["hen3", "chang2"], "the table is about zhang3, not this reading");
    // 西南 (成都): its own classes, its own values, and none of 北京's sandhi
    use chimera::phonetics::jeongeum::HAN_TONES_XINAN;
    l.load("一\tyi1\n个\tge4\n");
    l.load_region(HAN_TONES_XINAN, "一\t12\n");
    assert_eq!(l.read_in_unchanged("好好", HAN_TONES_XINAN), ["hao3", "hao3"], "two 上 stay 上");
    assert_eq!(l.read_in_unchanged("一个", HAN_TONES_XINAN), ["yi2", "ge4"], "一 is 陽平 there, and not changed by what follows");
    set_han_tones(HAN_TONES_XINAN);
    let x = read_lyrics("好一个家", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_BEIJING);
    let st = |s: &chimera::phonetics::Syllable| s.pitch.iter().map(|b| b.st).collect::<Vec<_>>();
    // 上 42, 陽平 21, 去 213 (whole, inside the phrase too), 陰平 45
    assert_eq!([st(&x[0]), st(&x[1]), st(&x[2]), st(&x[3])], [vec![2.0, -2.0], vec![-2.0, -4.0], vec![-2.0, -4.0, 0.0], vec![2.0, 4.0]]);
    assert!(x.iter().all(|s| s.tone.is_none()), "bends, not 北京's targets");
    set_han_tones(HAN_TONES_DONGBEI);
    let s = read_lyrics("国家", &[&JeongeumHan(&l)]);
    set_han_tones(HAN_TONES_BEIJING);
    assert_eq!(s[0].pitch.iter().map(|b| b.st).collect::<Vec<_>>(), [-2.0, -4.0], "213 inside a phrase: 21");
    assert_eq!(s[0].nucleus.ipa, read_lyrics("国家", &[&JeongeumHan(&l)])[0].nucleus.ipa, "the sound is 北京's");
}

/// Only 北京 and 東北 have their tones yet (사용자 지정 2026-11-30): 西南, 中原, 越, 閩, 客家 and 吳 on the
/// Select knob sing as tone-mute does, without tones, until theirs come, even with 東北's table loaded.
/// (越 reads Cantonese once its own lexicon is loaded, tests/jeongeum_yue.rs; here it isn't.)
#[test]
fn regions_without_tones_yet_sing_as_tone_mute() {
    north(0);
    use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_DONGBEI, HAN_TONES_MUTE, JeongeumHan, set_han_tones};
    use chimera::phonetics::mandarin::MandarinLexicon;
    use chimera::phonetics::syllables::read_lyrics;
    let mut l = MandarinLexicon::new();
    l.load("国\tguo2\n家\tjia1\n好\thao3\n去\tqu4\n学\txue2\n");
    l.load_region(HAN_TONES_DONGBEI, "国\t23\n");
    let sung = |region: u8| {
        set_han_tones(region);
        let s = read_lyrics("国家好去学", &[&JeongeumHan(&l)]);
        set_han_tones(HAN_TONES_BEIJING);
        s.iter().map(|s| (s.text.clone(), s.nucleus.ipa.clone(), s.pitch.iter().map(|b| (b.st, b.len, b.max)).collect::<Vec<_>>(), s.tone)).collect::<Vec<_>>()
    };
    let mute = sung(HAN_TONES_MUTE);
    assert!(mute.iter().all(|s| s.2.is_empty() && s.3.is_none()));
    // (西南 2 and 中原 3 have their tones since 2026-12-01; 越 閩 客家 read their own lexicons, not loaded here)
    for region in [5, 6, 7, 8] {
        assert_eq!(sung(region), mute, "region {region}");
    }
    assert_ne!(sung(chimera::phonetics::jeongeum::HAN_TONES_XINAN), mute, "西南 has its own");
    assert_ne!(sung(chimera::phonetics::jeongeum::HAN_TONES_ZHONGYUAN), mute, "中原 has its own");
    assert_ne!(sung(HAN_TONES_BEIJING), mute, "北京 has its tones");
    assert_ne!(sung(HAN_TONES_DONGBEI), mute, "東北 has its own");
}

/// 北京's tones are qTA targets (사용자 지정 2026-11-30, in place of the stepped bends): the values of
/// Prom-on, Xu & Thipakorn (2009), table V, and the pitch they make through a phrase: a second tone
/// dips and comes up to just under the first's height, a third lies low, a fourth peaks early and falls.
#[test]
fn beijing_sings_its_tones_as_targets_the_pitch_approaches() {
    north(0);
    use chimera::control::score::ControlKey;
    use chimera::phonetics::jeongeum::JeongeumHan;
    use chimera::phonetics::mandarin::MandarinLexicon;
    use chimera::phonetics::sing::{SongOptions, SungNote, plan_song};
    use chimera::phonetics::syllables::read_lyrics;
    let mut l = MandarinLexicon::new();
    l.load("妈\tma1\n麻\tma2\n马\tma3\n骂\tma4\n");
    chimera::phonetics::jeongeum::set_han_tones(chimera::phonetics::jeongeum::HAN_TONES_BEIJING);
    let syls = read_lyrics("妈麻马骂", &[&JeongeumHan(&l)]);
    let t: Vec<_> = syls.iter().map(|s| s.tone.unwrap()).map(|t| (t.slope, t.height, t.strength)).collect();
    assert_eq!(t, [(0.0, 0.0, 54.5), (93.4, -2.2, 40.7), (0.0, -8.9, 34.1), (-106.4, -2.5, 39.3)]);
    let hz = 220.0;
    let notes: Vec<SungNote> = syls.into_iter().map(|syl| SungNote { midi: 57.0, beats: 1.0, syl }).collect();
    let plan = plan_song(&notes, &SongOptions { bpm: 280.0, t0: 0.3, ..Default::default() });
    let beat = 60.0 / 280.0;
    // the tone gestures' targets, in semitones from the note, by syllable
    let st = |k: usize| -> Vec<f64> {
        let (a, b) = (0.3 + k as f64 * beat - 0.03, 0.3 + (k as f64 + 1.0) * beat - 0.03);
        plan.gestures.iter().filter(|g| g.label.as_ref().is_some_and(|x| x.as_str() == "tone") && g.t0 >= a && g.t0 < b).map(|g| 12.0 * (g.targets.get(ControlKey::F0).unwrap() / hz).log2()).collect()
    };
    let min = |v: &[f64]| v.iter().cloned().fold(f64::MAX, f64::min);
    let max = |v: &[f64]| v.iter().cloned().fold(f64::MIN, f64::max);
    assert!(st(0).iter().all(|x| x.abs() < 0.01), "the first tone stays on the note: {:?}", st(0));
    let second = st(1);
    assert!(min(&second) < -5.0 && *second.last().unwrap() > -3.5 && max(&second) < 0.5, "a dip, then up to under the note: {second:?}");
    assert!(*st(2).last().unwrap() < -7.5, "the third tone lies low: {:?}", st(2));
    let fourth = st(3);
    // after a third tone it starts from the bottom: up six semitones or more, then down again
    assert!(max(&fourth) - fourth[0] > 6.0 && *fourth.last().unwrap() < max(&fourth) - 2.0, "the fourth peaks and falls: {fourth:?}");
}

/// 정음 플러그인의 기본 (사용자 지정 2026-11-30): PUSH-MUTE 가 켜진 채 시작해 한자를 원본 키메라처럼 성조 없이
/// 읽고, 가나가 한 글자라도 섞인 가사는 일본어로 보아 셀렉터를 무시한다 (가나 없이 한자만이면 셀렉터대로).
#[test]
fn the_selector_starts_muted_and_stands_aside_for_lyrics_with_kana() {
    north(0);
    use chimera::phonetics::jeongeum::{HAN_TONES_BEIJING, HAN_TONES_DEFAULT, JeongeumHan, set_han_tones};
    use chimera::phonetics::jeongeum_kana::JeongeumKana;
    use chimera::phonetics::mandarin::MandarinLexicon;
    use chimera::phonetics::syllables::read_lyrics;
    let mut l = MandarinLexicon::new();
    l.load("你\tni3\n好\thao3\n");
    let fe: [&dyn chimera::phonetics::syllables::FrontEnd; 2] = [&JeongeumKana, &JeongeumHan(&l)];
    let toned = |text: &str| read_lyrics(text, &fe).iter().filter(|s| s.tone.is_some() || !s.pitch.is_empty()).count();
    assert_eq!(toned("你好"), 0, "a fresh engine reads Han characters without tones");
    set_han_tones(HAN_TONES_BEIJING);
    assert_eq!(toned("你好"), 2, "turned to 北京: tones");
    assert_eq!(toned("你好です"), 0, "kana in the lyrics: the selector stands aside");
    assert_eq!(toned("你好"), 2, "and is back for the next lyrics");
    set_han_tones(HAN_TONES_DEFAULT);
}

/// 원간보 (사용자 지정 2026-11-30): a 正音-spelling reader's syllables keep the word as written in `text`
/// and their 正音 in the layer beside it, so the page shows さくら, not 사ᄁᆕ라, with the switch off.
#[test]
fn the_fork_readers_keep_the_written_word_and_put_jeongeum_beside_it() {
    north(0);
    let fe: [&dyn chimera::phonetics::syllables::FrontEnd; 2] = [&chimera::phonetics::jeongeum_kana::JeongeumKana, &chimera::phonetics::jeongeum_deva::JeongeumDeva];
    let written = |text: &str| chimera::phonetics::syllables::read_lyrics(text, &fe).into_iter().map(|s| (s.text, s.jeongeum.unwrap_or_default())).collect::<Vec<_>>();
    let k = written("さくら");
    assert_eq!(k.iter().map(|(t, _)| t.as_str()).collect::<String>(), "さくら");
    assert_eq!(k.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>(), ["さ", "く", "ら"]);
    assert_eq!(k[0].1, "사");
    let d = written("भारत");
    assert_eq!(d.iter().map(|(t, _)| t.as_str()).collect::<String>(), "भारत");
    assert!(d.iter().all(|(_, j)| !j.is_empty()));
    let small = written("きょう");
    assert_eq!(small[0].0, "きょ", "a small kana stays with its kana");
}

/// 발음 ん 의 받침 (사용자 지정 2026-12-14): 낱말 안에서는 뒤 박을 따라 ㅁ [m] · ㄴ [n] · ㄴㆆ [ɲ] · ㅇ [ŋ] ·
/// 종성 ㆁ (비모음: 앞 모음이 콧소리), 낱말 끝은 자리가 정해지지 않은 ㄶ [ɴ] (新聞 ᄉᆜᆷᄇᆕᆭ; 그 전에는 늘 ㄶ).
#[test]
fn the_moraic_nasal_takes_the_place_of_the_kana_after_it() {
    use chimera::phonetics::jeongeum_kana::JeongeumKana;
    use chimera::phonetics::syllables::FrontEnd;
    let read = |w: &str| JeongeumKana.word(w);
    let shown = |w: &str| read(w).into_iter().map(|s| s.text).collect::<Vec<_>>().join("");
    assert_eq!(shown("しんぶん"), "ᄉᆜᆷᄇᆕᆭ");
    let n = read("しんぶん");
    assert_eq!(n[0].coda.iter().map(|c| c.ipa.as_str()).collect::<Vec<_>>(), ["m"]);
    assert_eq!(n[1].coda.iter().map(|c| c.ipa.as_str()).collect::<Vec<_>>(), ["ɴ"]);
    // ㅁ ㄴ ㄴㆆ ㅇ: the nasal sounds where the next consonant is made
    for (w, tail, ipa) in [("さんぽ", "ᆷ", "m"), ("ほんだ", "ᆫ", "n"), ("かんじ", "ᆫᇹ", "ɲ"), ("こんにちは", "ᆫᇹ", "ɲ"), ("りんご", "ᆼ", "ŋ")] {
        let s = read(w);
        assert!(s[0].text.ends_with(tail), "{w}: {}", s[0].text);
        assert_eq!(s[0].coda.last().map(|c| c.ipa.as_str()), Some(ipa), "{w}");
    }
    // before a vowel, y, w, s, sh, h, f: 종성 ㆁ, the vowel before it nasal, no consonant
    for w in ["れんあい", "ほんや", "でんわ", "あんしん", "せんせい", "ほんふう", "ほんひ"] {
        let s = read(w);
        assert!(s[0].text.ends_with('ᇰ'), "{w}: {}", s[0].text);
        assert!(s[0].coda.is_empty() && s[0].nucleus.nasalized == Some(true), "{w}: {:?}", s[0]);
    }
    // つん: the book's 츠ᇵ (tsundere), and 츠ᇷ before p b m
    assert!(shown("つんでれ").starts_with("츠ᇵ"));
    assert!(shown("つんば").starts_with("츠ᇷ"));
}

/// 방점(〮 〯)이 든 가사는 15세기 훈민정음 문헌: 받침 ㆁ = [ŋ], 받침 ㅇ = 소리 없이 다음 음절로 잇는다 (사용자 지정
/// 2026-12-21). 방점이 없으면 지금의 正音 그대로: 받침 ㅇ = [ŋ], 다섯 묶음 밖의 받침 ㆁ 은 읽지 않는다
#[test]
fn bangjeom_text_reads_yesieung_coda_as_ng_and_ieung_coda_as_silent() {
    north(0);
    let codas = |t: &str| -> Vec<(String, Vec<String>)> {
        lyrics_to_syllables(t, &EnglishG2P::new())
            .into_iter()
            .map(|s| (s.text, s.coda.into_iter().map(|c| c.ipa).collect()))
            .collect()
    };
    // 한자는 이 시험의 빈 사전에서 칸이 없다: 듀ᇰ 귁 문 ᄍᆞᆼ 와 로 솅
    let with = codas("中듀ᇰ〮國귁〮 文문字ᄍᆞᆼ〮와〮로〮 世솅〮");
    let got: Vec<Vec<String>> = with.iter().map(|(_, c)| c.clone()).collect();
    let none = Vec::<String>::new;
    assert_eq!(got, vec![vec!["ŋ".to_string()], vec!["k".into()], vec!["n".into()], none(), none(), none(), none()], "{with:?}");
    // 받침 ㆁ 은 비모음이 아니다
    let s = lyrics_to_syllables("ᄒᆞᆫ〮 듀ᇰ", &EnglishG2P::new());
    assert!(s.iter().all(|x| x.nucleus.nasalized != Some(true)), "{s:?}");
    // 초성 ㆁ 은 그대로 [ŋ]
    // (방점 문헌에서는 중국어 儿 규칙 ᅌᅥ = [əɝ] 도 쓰지 않는다: 御ᅌᅥᆼ = [ŋʌ])
    for t in ["ᅌᅥ〮", "ᅌᅥᆼ〮", "ᅌᅡ〮"] {
        let s = lyrics_to_syllables(t, &EnglishG2P::new());
        assert_eq!(s[0].onset.first().map(|o| o.ipa.as_str()), Some("ŋ"), "{t}: {s:?}");
        assert!(s[0].coda.is_empty(), "{t}");
    }
    // 방점이 없으면 현대 正音: ᄍᆞᆼ = [ŋ], 듀ᇰ 은 읽지 않는다
    let plain = codas("ᄍᆞᆼ 듀ᇰ");
    assert_eq!(plain.len(), 1, "{plain:?}");
    assert_eq!(plain[0].1, ["ŋ"]);
    // 다음 가사는 다시 현대 正音
    assert_eq!(codas("강")[0].1, ["ŋ"]);
    // 방점 = 성조 (경상 방언 정도, 3반음): 평성(점 없음)은 굽이 없음, 거성(〮)은 처음부터 높게, 상성(〯)은 끝으로 오름
    let s = lyrics_to_syllables("나랏〮말〯ᄊᆞ", &EnglishG2P::new());
    let bend = |k: usize| s[k].pitch.first().map(|b| (format!("{:?}", b.at), b.st));
    assert_eq!(bend(0), None, "{s:?}");
    assert_eq!(bend(1), Some(("Start".to_string(), 3.0)));
    assert_eq!(bend(2), Some(("End".to_string(), 3.0)));
    assert_eq!(bend(3), None);
    // 방점 없는 正音 에는 성조가 없다
    assert!(lyrics_to_syllables("나랏말", &EnglishG2P::new()).iter().all(|x| x.pitch.is_empty()));
}
