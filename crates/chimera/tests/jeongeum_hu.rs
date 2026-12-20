//! 헝가리어 → 正音 (fork, jeongeum_hu.rs): 《正音으로 듣고쓰다》 189–191쪽 (hun-min.com/?p=464) 과 저자 결정
//! (2026-12-19) 의 표기, 그리고 동화 1~5 가 바꾼 소리. 규정집 docs/jeongeum/rulebook.md 3.11.
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::syllables::lyrics_to_syllables;

/// 正音 층과 음절별 IPA (장모음·겹자음은 ː). 앞의 ő 는 가사를 헝가리어로 알리는 글자라 결과에서 뺀다
fn read_hu(text: &str) -> (String, String) {
    chimera::phonetics::jeongeum::set_marks(chimera::phonetics::jeongeum::MARK_ARAE);
    let syl = lyrics_to_syllables(&format!("ő {text}"), &EnglishG2P::new());
    let t: Vec<String> = syl.iter().skip(1).map(|s| s.jeongeum.clone().unwrap_or(s.text.clone())).collect();
    let ipa: Vec<String> = syl
        .iter()
        .skip(1)
        .map(|s| s.onset.iter().chain(std::iter::once(&s.nucleus)).chain(s.coda.iter()).map(|x| format!("{}{}", x.ipa, if x.length.is_some() { "ː" } else { "" })).collect::<String>())
        .collect();
    (t.concat(), ipa.join(" "))
}

/// 완성형 음절을 자모로 풀어 비교한다 (正音 은 옛 받침이 붙으면 자모로 적는다: 텨ᇹ = 텨ᇹ)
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

fn check(cases: &[(&str, &str, &str)]) {
    for (hu, text, ipa) in cases {
        let (t, i) = read_hu(hu);
        assert_eq!(jamo(&t), jamo(text), "{hu}");
        assert_eq!(i, *ipa, "{hu}");
    }
}

/// 책 190쪽 표의 글자와 191쪽 예 가운데 규칙과 책이 같은 것
#[test]
fn hungarian_is_written_as_the_book_writes_it() {
    check(&[
        // ty 와 c 는 받침 없는 음절에 ᇹ, 뒤의 p t k 는 ㅃ ㄸ ㄲ (cipó 치ᇹ뽀)
        ("gyertya", "걔ᄛᅠ텨ᇹ", "ɟɛɾ cɒ"),
        ("cipó", "치ᇹ뽀ː", "tsi poː"),
        ("kutyus", "꾸튜ᇹᄉᆛ", "ku cuʃ"),
        // s zs cs dzs 는 y 줄, i ü 앞은 ㅟ
        ("csiga", "취ᇹᄀᆟ", "tʃi gɒ"), // 단모음 i 는 ᅵᇹ (저자 2026-12-20)
        ("csütörtök", "취ᄐᆚᄛᅠᄄᆚᆿ", "tʃy tøɾ tøk"),
        ("sem", "섐", "ʃɛm"),
        ("szem", "쌤", "sɛm"),
        ("gyümölcs", "귀ᄆᆚᆯᄎᆛ", "ɟy møltʃ"),
        // r: 파열음 앞은 받침 없는 작은 ᄛ, 그 밖의 종성은 ퟛ
        ("kert", "캐ᄛᅠ트", "kɛɾt"),
        ("bárhol", "바ퟛ홀", "baːɾ hol"),
        ("már", "마ᄛᅠ", "maːɾ"),
        // 받침 자리가 찬 뒤의 k 는 낱자, 모음 앞 l 은 앞 블록에도 ㄹ
        ("szilánk", "씰랑ㅋ", "si laːŋk"), // 책 실랑ㅋ; sz 는 ㅆ, 경음이라 단모음 i 의 ᇹ 없음 (저자 2026-12-20)
        ("csak", "쳨", "tʃɒk"),
        // 종성 j 는 제 블록 '이', 그 뒤의 t 는 그 블록의 받침
        ("sújt", "슈ː잍", "ʃuːjt"),
        ("jajszó", "여이쏘ː", "jɒj soː"),
        // 장모음은 ː, á é 는 바탕이 다른 짝이라 ː 가 없다
        ("bűn", "ᄇᆛᆫː", "byːn"),
        ("erőd", "애ᄛᆚ드", "ɛ ɾøːd"),
    ]);
}

/// p t k = ㅍ ㅌ ㅋ / ㅃ ㄸ ㄲ (저자 2026-12-19): 결합한 모음이 정한다. 장모음 á é ó ő 는 ㅍ ㅌ ㅋ, 단모음 (a e 포함) 과 í ú ű 는 ㅃ ㄸ ㄲ
#[test]
fn p_t_k_follow_the_vowel_they_are_sung_with() {
    check(&[
        // 장모음과 결합: ㅍ ㅌ ㅋ
        ("széttép", "쎄뗖", "seːt teːp"),
        ("pók", "퐄ː", "poːk"),
        // 높은 장모음 í ú ű 와 결합: ㅃ ㄸ ㄲ (저자 2026-12-19, tűz ᄄᆛᅀ)
        ("tűrnéd", "ᄄᆛퟛː니드", "tyːɾ neːd"),
        ("tűz", "ᄄᆛːᅀᅳ", "tyːz"),
        ("kút", "꿑ː", "kuːt"),
        // 단모음 i ü u o ö 와 결합: ㅃ ㄸ ㄲ
        ("titok", "띠똨", "ti tok"),
        ("kutyus", "꾸튜ᇹᄉᆛ", "ku cuʃ"),
        // 단모음 a e 도 낱말 첫머리여도 ㅃ ㄸ ㄲ (저자 2026-12-19), 장모음 á 는 ㅍ ㅌ ㅋ (저자 2026-12-19)
        ("talán", "ᄄᆟ란", "tɒ laːn"),
        ("pár", "파ᄛᅠ", "paːɾ"),
        ("tehén", "때힌", "tɛ heːn"),
        // 장모음 뒤 단모음과 결합하면 ㄷ (아래 long_then_short)
        ("étel", "이탤", "eː tɛl"),
        ("pityóka", "삐툐ᇹːᄁᆟ", "pi coː kɒ"),
        // ny 의 받침 ㄴㆆ 은 c ty 의 ᇹ 이 아니다 (fénykép 의 ké 는 장모음 é 라 ㅋ)
        ("fénykép", "ᅗᅵᆫᇹ킾", "feːɲ keːp"),
    ]);
}

/// 동화 1~5: 正音 은 바뀐 소리를 적는다
#[test]
fn hungarian_writes_the_assimilated_sound() {
    check(&[
        // 1. 유·무성 역행 동화 (v 는 앞 소리를 유성음으로 만들지 않는다)
        ("népdal", "니브ᄃᆟᆯ", "neːb dɒl"),
        ("vasból", "ᄫᆟᅀᆛ볼ː", "vɒʒ boːl"),
        ("azt", "ᄋᆟ쓰트", "ɒst"),
        ("hívsz", "히ːㆄ쓰", "hiːfs"),
        ("kétvár", "킽ᄫᅡᄛᅠ", "keːt vaːɾ"),
        // 2. 경구개 동화: t d n l + j → 긴 경구개음
        ("látja", "랕텨ᇹ", "laːc cɒ"),
        ("adja", "ᄋᆟᆮ겨", "ɒɟ ɟɒ"),
        ("hallja", "ᄒᆟ이여", "hɒj jɒ"),
        ("hányja", "한ᇹ녀", "haːɲ ɲɒ"),
        // 3. 치찰음 동화: t d + s sz → 긴 파찰음, 치찰음끼리는 뒤 소리
        ("barátság", "ᄇᆟᄛᅡᇀ챸", "bɒ ɾaːtʃ tʃaːg"),
        ("bújhatsz", "부ː이ᄒᆟᇀ쯔", "buːj hɒtsː"),
        ("egészség", "애기쉭", "ɛ geːʃ ʃeːg"),
        // község 의 zs 는 겹글자가 아니다 (köz + ség)
        ("község", "ᄁᆚ쉭", "køʃ ʃeːg"),
        // 4. n 의 위치 동화
        ("színpad", "씸ːᄈᆟ드", "siːm pɒd"),
        ("munka", "뭉ᄁᆟ", "muŋ kɒ"),
        // 5. 낱말 끝 h 탈락
        ("méh", "미", "meː"),
    ]);
    // 유·무성 동화는 낱말 경계를 넘는다: egy kert 의 gy 는 [c]
    assert_eq!(read_hu("egy kert").1, "ɛc kɛɾt");
    // egy 는 모음 앞에서도 잇지 않는다 (책 ᄛᅢᆨᄋᆟᆯ토ː); 다른 낱말은 잇는다 (titok a 띠또ᄁᆟ)
    assert_eq!(read_hu("egy ajtó").1, "ɛɟ ɒj toː");
    // 울림소리 앞의 t 는 터지므로 ㅡ 블록 (책: hit remény 히트ᄛᅦ…), 그 밖에는 받침
    assert_eq!(jamo(&read_hu("hit remény").0), jamo("히트ᄛᅢ민ᇹ"));
    assert_eq!(read_hu("hit").0, "힡");
}

/// 겹자음: 모음 사이는 받침 + 초성, 낱말 끝은 받침 + ː (저자 2026-12-19), 다른 자음 곁에서는 짧다
#[test]
fn hungarian_long_consonants() {
    check(&[
        ("fullaszt", "ᅗᅮᆯᄅᆟ쓰트", "ful lɒst"),
        ("kell", "캘ː", "kɛlː"),
        ("itt", "잍ː", "itː"),
        ("könny", "ᄁᆚᆫᇹː", "køɲː"),
        ("folttal", "ᅗᅩᆯᄄᆟᆯ", "fol tɒl"),
    ]);
    // 소리의 길이: 장모음 1.7 배, 낱말 끝 겹자음 1.6 배
    let syl = lyrics_to_syllables("ő kell", &EnglishG2P::new());
    assert_eq!(syl[1].coda[0].length, Some(1.6));
    let syl = lyrics_to_syllables("ő szív", &EnglishG2P::new());
    assert_eq!(syl[1].nucleus.length, Some(1.7));
}

/// 헝가리어로 읽는 가사: ő ű, 또는 헝가리어 모음 글자와 겹글자 낱말이 함께. 다른 언어는 건드리지 않는다
#[test]
fn hungarian_is_found_by_its_letters() {
    let hu = |t: &str| lyrics_to_syllables(t, &EnglishG2P::new()).iter().any(|s| s.jeongeum.as_deref() == Some("섐"));
    assert!(hu("idő sem"));
    assert!(hu("én sem szép"));
    // 겹글자 없이 á é 만 있으면 헝가리어로 보지 않는다 (프랑스어 été, 스페인어 corazón)
    assert!(!hu("été sem"));
    // 헝가리어가 쓰지 않는 글자가 있으면 아니다 (독일어 ä ß, 폴란드어 ł)
    assert!(!hu("schön Straße sem"));
    assert!(!hu("szczęście sem"));
    // 영어·폴란드어 가사는 그대로
    let en = lyrics_to_syllables("sem", &EnglishG2P::new());
    assert_ne!(en[0].jeongeum.as_deref(), Some("섐"));
    let pl = lyrics_to_syllables("Szczebrzeszyn się", &EnglishG2P::new());
    assert!(pl.iter().all(|s| s.jeongeum.as_deref() != Some("섐")));
    // én 은 성조 붙은 병음이 아니라 헝가리어 (헝가리어 처리기가 병음보다 먼저 읽는다); n 은 és 에 이어 적는다
    let s = lyrics_to_syllables("én és ő", &EnglishG2P::new());
    assert_eq!(s[0].jeongeum.as_deref(), Some("이"));
    assert_eq!(s[1].jeongeum.as_deref(), Some("니ᄉᆛ")); // ő 는 장모음이라 잇지 않는다
}

/// 검토에서 찾은 것 (2026-12-19): 영어 가사의 é + ly·ty 는 헝가리어가 아니고, 모음 없는 낱말 s (= és) 는 뒤 낱말에
/// 붙고, 겹ㄹ 은 모음 블록에만 붙고, 멜리스마 뒤에서도 낱말 경계의 동화가 된다
#[test]
fn hungarian_review_findings() {
    let g = EnglishG2P::new();
    for en in ["café really", "Beyoncé is pretty", "fiancé only"] {
        assert!(lyrics_to_syllables(en, &g).iter().all(|s| s.jeongeum.as_deref() != Some("온ᇹː")), "{en}");
        assert_ne!(lyrics_to_syllables(en, &g).last().unwrap().onset.first().map(|o| o.ipa.as_str()), Some("c"), "{en}");
    }
    let (t, i) = read_hu("s a ház");
    assert_eq!(jamo(&t), jamo("ᄉᆛᄋᆟ하ᅀᅳ"));
    assert_eq!(i, "ʃɒ haːz");
    // 겹ㄹ 은 받침 없는 모음 블록에만 (bajla 의 '이', hagyla 의 '기' 는 아니다)
    assert_eq!(jamo(&read_hu("bajla").0), jamo("ᄇᆟ이ᄅᆟ"));
    assert_eq!(jamo(&read_hu("hagyla").0), jamo("ᄒᆟ기ᄅᆟ"));
    // 멜리스마를 사이에 두어도 egy 는 뒤 ház 의 h 앞에서 무성음
    let s = lyrics_to_syllables("ő egy ~ ház", &g);
    assert_eq!(s[1].coda[0].ipa, "c");
}

/// 합성어·접두사 경계 (Wiktionary 의 음절 나눔, tools/build-hungarian-stems.py): 경계 앞 자음은 앞 음절에 남는다
#[test]
fn hungarian_compounds_break_where_the_dictionary_does() {
    // meg|állok: me-gál-lok 이 아니다; vas|út: va-sút 이 아니다; leg|okosabb
    assert_eq!(read_hu("megállok").1, "mɛg aːl lok");
    assert_eq!(read_hu("vasút").1, "vɒʃ uːt");
    assert_eq!(read_hu("rendőr").1, "rɛnd øːɾ".replace("rɛ", "ɾɛ"));
    assert_eq!(read_hu("legokosabb").1, "lɛg o ko ʃɒbː");
    // 경계가 없는 낱말은 그대로 (legelő, megy)
    assert_eq!(read_hu("legelő").1, "lɛ gɛ løː");
    assert_eq!(read_hu("megy").1, "mɛɟ");
}

/// 저자가 정키 화면에서 본 것 (2026-12-19 저녁): L-vocalization, 파찰음·ny 앞 r, 장모음 앞 gy
#[test]
fn hungarian_after_the_author_listened() {
    check(&[
        // á ó ú 뒤 자음 앞 l: 초성 없는 음절은 ᅌ + ㄹ 받침, 초성이 있으면 ᅌ + 같은 모음 (책 189쪽)
        ("álmot", "ᅌᅡᆯ몯", "aːl mot"),
        ("múlt", "무ᅌᅮᇀ", "muːlt"),
        // 단모음·é 뒤는 그대로 (halvány, félsz: 책)
        ("halvány", "ᄒᆟᆯᄫᅡᆫᇹ", "hɒl vaːɲ"),
        ("félsz", "ᅗᅵᆯ쓰", "feːls"),
        // r: 다음 음절을 여는 파찰음·ny 앞은 작은 ᄛ, 낱말 끝 rc 와 n 앞은 ퟛ (책)
        ("hercegnő", "해ᄛᅠ채ᇹ그ᄂᆚː", "hɛɾ tsɛg nøː"),
        ("szörnyű", "ᄊᆚᄛᅠ뉘ː", "søɾ ɲyː"),
        ("álarc", "알ᄋᆟퟛᄎᆞᇹ", "aːl ɒɾts"),
        ("tűrnéd", "ᄄᆛퟛː니드", "tyːɾ neːd"),
        // ː 를 붙이는 장모음 앞 gy 는 ᅀ 줄, 단모음 앞은 ㄱ 줄
        ("gyógyító", "ᅀᅭːᅀᅱː토ː", "ɟoː ɟiː toː"),
        ("gyertya", "걔ᄛᅠ텨ᇹ", "ɟɛɾ cɒ"),
    ]);
}

/// 연음 (저자 2026-12-19 「이어 적기 (책처럼)」, 2026-12-20 잇지 않는 자리): 낱말 끝 자음은 모음으로 시작하는 뒤 낱말의 첫 초성이 된다.
/// 소리도 옮긴다. 쉼표에서는 잇지 않고, 앞에서 이어 받은 초성은 다음 잇기에서도 남는다 (fogy az idő)
#[test]
fn hungarian_links_across_words() {
    check(&[
        ("fogy az idő", "ᅗᅩ기ᄋᆟᅀᅵᇹᄃᆚː", "foɟ ɒ zi døː"),
        ("ez a", "애ᅀᆟ", "ɛ zɒ"),
        ("titok a", "띠또ᄁᆟ", "ti to kɒ"),
        // egy 는 늘 받침 ㄱ, 뒤에 잇지 않는다 (저자 2026-12-19 「배ᅀᅡᄛᅢ기 가 아니고 배ᅀᅡᄛᅢᆨ」)
        ("bezár egy", "배ᅀᅡᄛᅢᆨ", "bɛ zaː ɾɛɟ"),
        ("bezár egy ajtó", "배ᅀᅡᄛᅢᆨᄋᆟ이토ː", "bɛ zaː ɾɛɟ ɒj toː"),
        ("egy csók, egy kert", "액춐ː액캐ᄛᅠ트", "ɛc tʃoːk ɛc kɛɾt"),
        // 이어 받은 초성은 다음 낱말의 동화에서도 남는다
        ("titok az kert", "띠또ᄁᆟ쓰캐ᄛᅠ트", "ti to kɒs kɛɾt"),
        // 끝 h 는 소리가 없어 잇지 않는다; 겹자음은 하나만 넘어간다
        ("méh a", "미ᄋᆟ", "meː ɒ"),
        // L-vocalization 의 ᅌ 에는 잇지 않는다 (저자 2026-12-19 「파ᅌᅡ 모트」 → 책 ᅗᅵᆫㆆ킾 ᅌᅡ모트)
        ("fénykép álmot", "ᅗᅵᆫᇹ킾ᅌᅡᆯ몯", "feːɲ keːp aːl mot"),
        // 잇지 않는 자리 (저자 2026-12-20): 앞 낱말이 l y 로 끝날 때, 뒤 낱말이 장모음 (é 는 아님) 으로 시작할 때
        ("kell a", "캘ːᄋᆟ", "kɛlː ɒ"),
        ("Ölel a", "ᄋᆚᆯ랠ᄋᆟ", "ø lɛl ɒ"),
        ("vagy el", "ᄫᆟ기앨", "vɒɟ ɛl"),
        ("lángban álló", "랑그ᄇᆟᆫ알로ː", "laːŋg bɒn aːl loː"),
        ("Lesz új", "래쓰우ː이", "lɛs uːj"),
        ("óv és", "오ːᄫᅵᄉᆛ", "oː veːʃ"),
        ("máglyán ég", "마그야닉", "maːg jaː neːg"),
        // L-vocalization 은 낱말 안에서만 (másról szól 의 l 뒤 sz 는 뒤 낱말)
        ("másról szól", "마ᄉᆛᄛᅩᆯː쏠ː", "maːʃ ɾoːl soːl"),
    ]);
    // 쉼표 뒤로는 잇지 않는다
    assert_eq!(jamo(&read_hu("idő, ez").0), jamo("이ᇹᄃᆚː애ᅀᅳ"));
}

/// 장모음과 단모음 사이의 p t k 는 ᄪ ㄷ ㄱ (저자 2026-12-19 밤). 뒤 모음이 장모음이면 그대로 ㅍ ㅌ ㅋ,
/// 앞 음절이 c ty 음절이면 ㅃ ㄸ ㄲ (cápa, pityóka)
#[test]
fn long_then_short_p_t_k() {
    check(&[
        ("átok", "아독", "aː tok"),
        ("rákos", "ᄛᅡ고ᄉᆛ", "ɾaː koʃ"),
        ("kétes", "키대ᄉᆛ", "keː tɛʃ"),
        ("kékes", "키개ᄉᆛ", "keː kɛʃ"),
        ("székek", "쎄객", "seː kɛk"),
        ("szépen", "쎄팬", "seː pɛn"),
        ("ápol", "아ᄪᅩᆯ", "aː pol"),
        ("szőke", "ᄊᆚː개", "søː kɛ"),
        ("játék", "야텤", "jaː teːk"),
        ("lépés", "리피ᄉᆛ", "leː peːʃ"),
        ("csípős", "취ːᄑᆚːᄉᆛ", "tʃiː pøːʃ"),
        ("cápa", "차ᄈᆟ", "tsaː pɒ"), // c + 장모음은 ᇹ 없이 ㅊ, ㅃ 는 그대로 (저자 2026-12-20)
        ("pityóka", "삐툐ᇹːᄁᆟ", "pi coː kɒ"),
    ]);
}

/// 단모음 i 는 ᅵᇹ (경음 초성 뒤는 생략), c + 장모음은 ᇹ 없는 ㅊ (저자 2026-12-20)
#[test]
fn short_i_and_c_before_a_long_vowel() {
    check(&[
        ("ki", "끼", "ki"),
        ("kicsi", "끼취ᇹ", "ki tʃi"),
        ("cipó", "치ᇹ뽀ː", "tsi poː"),
        ("cukor", "추ᇹ꼬ᄛᅠ", "tsu koɾ"),
        ("cél", "칠", "tseːl"),
        // 경음 초성은 이미 ㆆ 를 품어 ᇹ 를 겹쳐 적지 않는다 (ㆆ+ㄱㄷㅂㅈ = ㄲㄸㅃㅉ)
        ("titok", "띠똨", "ti tok"),
        ("csiga", "취ᇹᄀᆟ", "tʃi gɒ"),
        // 받침이 있으면 ᇹ 없음, 모음 앞 l 의 겹ㄹ 과 만나면 ㄹㆆ 겹받침
        ("kis", "끼ᄉᆛ", "kiʃ"),
        ("világ", "ᄫᅵᇙ락", "vi laːg"),
    ]);
}

/// p t k 는 들리는 모음 길이를 따르고 (r 앞 i 는 길다), 낱말 끝 ly 는 이, é 는 ㅣ (ː 없음), sz 는 ㅆ (저자 2026-12-20)
#[test]
fn heard_length_e_and_sz() {
    check(&[
        ("király", "키ᄛᅡ이", "ki ɾaːj"),
        ("pirul", "피ᄛᅮᆯ", "pi ɾul"),
        ("személy", "쌔미이", "sɛ meːj"),
        ("fénykép", "ᅗᅵᆫᇹ킾", "feːɲ keːp"),
        ("visz", "ᄫᅵ쓰", "vis"),
    ]);
}

/// 무성음 사이의 é 는 ㅔ, 낱말 안의 겹친 p t k 는 뒤 초성에만 된소리로 (저자 2026-12-20: széttép 쎄뗖)
#[test]
fn e_between_voiceless_and_geminate_stops() {
    for (w, want) in [("széttép", "쎄뗖"), ("szék", "쎜"), ("sétál", "쉐탈"), ("akkor", "ᄋᆟ꼬ᄛᅠ"), ("hittem", "히땜"), ("végét", "ᄫᅵ긷"), ("fénykép", "ᅗᅵᆫᇹ킾"), ("kétes", "키대ᄉᆛ"), ("játék", "야텤"), ("lépés", "리피ᄉᆛ")] {
        assert_eq!(jamo(&read_hu(w).0), jamo(want), "{w}");
    }
}

/// r 앞의 단모음은 장모음처럼 들린다 (저자 2026-12-20 일반 원칙: kert 캐ᄛ트, csütörtök 취ᄐᆚퟛᄄᆚᆿ)
#[test]
fn short_vowel_before_r_counts_as_long() {
    // e 는 n m l (ny) 앞도 (저자 2026-12-20: kell 캘ː, étel 이탤, kenyér 캐…)
    for (w, want) in [("kert", "캐ᄛᅠ트"), ("csütörtök", "취ᄐᆚᄛᅠᄄᆚᆿ"), ("kell", "캘ː"), ("étel", "이탤"), ("tenger", "탱개ᄛᅠ"), ("tele", "탤래"), ("szépen", "쎄팬"), ("képem", "키팸"), ("kenyér", "캐니이ᄛᅠ")] {
        assert_eq!(jamo(&read_hu(w).0), jamo(want), "{w}");
    }
    // r 이 없으면 그대로 ㄲ ㄸ
    assert!(read_hu("könny").0.starts_with('\u{1101}') || jamo(&read_hu("könny").0).starts_with('\u{1101}'));
}

/// 치찰음이 겹치면 뒤 음절 초성에만 적는다 (저자 2026-12-20: egészség 애기쉬그, 「'깃'이 어디서 나온거니?」)
#[test]
fn sibilant_geminates_are_written_once() {
    check(&[
        ("egészség", "애기쉭", "ɛ geːʃ ʃeːg"),
        ("község", "ᄁᆚ쉭", "køʃ ʃeːg"),
        ("házszám", "하쌈", "haːs saːm"),
        ("hosszú", "호쑤ː", "hos suː"),
        // 낱말 끝은 그대로 ː
        ("rossz", "ᄛᅩᆺː", "ɾosː"),
    ]);
}

/// 저자 2026-12-20 (원고 대조표를 보고): 유성 자음 + ér 의 é 는 ㅔ, 모음 앞 l 은 앞 받침에만, 낱말 끝 파열음 받침은
/// 초성의 갈래를 따른다 (ㅋ ㅌ ㅍ ㅊ 초성이면 ㅋ ㅌ ㅍ, 그 밖은 ㄱ ㄷ ㅂ)
#[test]
fn after_the_manuscript_table() {
    check(&[
        ("mért", "메ᄛᅠ트", "meːɾt"),
        ("vér", "ᄫᅦᄛᅠ", "veːɾ"),
        ("kérdés", "키ᄛᅠ디ᄉᆛ", "keːɾ deːʃ"),
        ("Ölel", "ᄋᆚᆯ랠", "ø lɛl"),
        ("talán", "ᄄᆟ란", "tɒ laːn"),
        ("csók", "춐ː", "tʃoːk"),
        ("véd", "ᄫᅵ드", "veːd"),
        ("még", "믹", "meːg"),
        ("hit", "힡", "hit"),
    ]);
}

/// 저자 2026-12-20 (대조표 5절): 낱말 끝 d 는 o ö u ü 뒤에서 드 (ː 없음), végét ᄫᅵ긷. l 은 기본 ㄹ + ㄹ, á 앞은 초성 ㄹ 만 (밤)
#[test]
fn final_d_and_l_before_a_long_vowel() {
    check(&[
        ("erőd", "애ᄛᆚ드", "ɛ ɾøːd"),
        ("sorsod", "쇼ퟛ쇼드", "ʃoɾ ʃod"),
        ("világod", "ᄫᅵᇙ라고드", "vi laː god"),
        ("szilánk", "씰랑ㅋ", "si laːŋk"),
        ("talán", "ᄄᆟ란", "tɒ laːn"),
        ("végét", "ᄫᅵ긷", "veː geːt"),
    ]);
}

/// 헝가리어 l (저자 2026-12-20 밤): 기본은 받침 ㄹ + 초성 ㄹ, 자음 앞은 받침 ㄹ, a 와 á 사이 (alá) 만 초성 ㄹ 만
#[test]
fn hungarian_l() {
    check(&[
        ("talán", "ᄄᆟ란", "tɒ laːn"),
        ("vállalás", "ᄫᅡᆯᄅᆟ라ᄉᆛ", "vaːl lɒ laːʃ"),
        ("Ölel", "ᄋᆚᆯ랠", "ø lɛl"),
        ("kalap", "ᄁᆟᆯᄅᆟᆸ", "kɒ lɒp"),
        ("bolond", "볼론드", "bo lond"),
        ("család", "쳐라드", "tʃɒ laːd"),
        ("világ", "ᄫᅵᇙ락", "vi laːg"),
        ("szilánk", "씰랑ㅋ", "si laːŋk"),
    ]);
}

/// 낱말 끝 철자 d 는 드, 뒤 무성 자음에 무성화되면 받침 ㄷ (저자 2026-12-20 밤: ᄛᅡᆮ ᄄᆟ랄)
#[test]
fn final_spelled_d_is_de() {
    check(&[
        ("véd", "ᄫᅵ드", "veːd"),
        ("rád talál", "ᄛᅡᆮᄄᆟ랄", "ɾaːt tɒ laːl"),
        ("fényed halvány", "ᅗᅵ냳ᄒᆟᆯᄫᅡᆫᇹ", "feː ɲɛt hɒl vaːɲ"),
    ]);
}
