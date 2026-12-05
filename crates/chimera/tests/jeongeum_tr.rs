//! 터키어의 正音 표기 (jeongeum_tr.rs) 와 TR 입력창의 正音 읽기 (fork; 사용자 지정 2026-12-01 ~ 02).
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::jeongeum::{MARK_ARAE, set_marks};
use chimera::phonetics::turkish::lyrics_to_syllables;

fn ipa(s: chimera::phonetics::Syllable) -> String {
    s.onset.iter().map(|o| o.ipa.as_str()).chain([s.nucleus.ipa.as_str()]).chain(s.coda.iter().map(|c| c.ipa.as_str())).collect()
}
/// 완성형 음절을 자모로 풀어 견준다 (같은 글자가 완성형으로도 조합형으로도 적힌다).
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
/// 터키어 입력창(TR)에서의 正音 표기.
/// 빠르게 부를 때의 꼴 (1 박 이하의 음표): 받침 r·h 를 받침에 수납.
fn spell(text: &str) -> String {
    lyrics_to_syllables(text).into_iter().map(|s| s.jeongeum_quick.or(s.jeongeum).unwrap_or(s.text)).collect::<Vec<_>>().join("")
}
/// 느리게 부를 때의 꼴 (긴 음표, 건반 연주): 받침 r 은 ᄛᅠ, 받침 h 는 낱글자 ㅎ.
fn slow(text: &str) -> String {
    lyrics_to_syllables(text).into_iter().map(|s| s.jeongeum.unwrap_or(s.text)).collect::<Vec<_>>().join("")
}
/// TR 입력창에서의 소리.
fn tr(text: &str) -> String {
    lyrics_to_syllables(text).into_iter().map(ipa).collect::<Vec<_>>().join(".")
}
/// EN 입력창에서의 소리.
fn en(text: &str) -> String {
    chimera::phonetics::syllables::lyrics_to_syllables(text, &EnglishG2P::new()).into_iter().map(ipa).collect::<Vec<_>>().join(".")
}

#[test]
fn turkish_letters_are_spelled_in_jeongeum() {
    for (typed, want) in [
        // 모음: ö = ᆚ, ü = ᆛ; ö + 받침 y 는 어느 줄에서도 합치지 않는다 (ö 의 꼴 + 이)
        ("bütün", "ᄇᆛᄐᆛᆫ"),
        ("özlem", "ᄋᆚᅀᅳᆯ램"),
        ("söyle", "ᄊᆚ일레"),
        ("köy", "ᄏퟂ이"),
        ("göy", "ᄀퟂ이"),
        // 2026-12-05 ~ 06: ş ç c j g k + ö = ퟂ, + ü = ퟃ, + üy = ᆔ; öy 는 어느 줄에서도 합치지 않는다; yö = ᄋퟂ, yü = ᄋퟃ (tüy 는 받침 y 가 제 블록)
        ("şöyle", "ᄉퟂ일레"),
        ("yön", "ᄋퟂᆫ"),
        ("yöre", "ᄋퟂ레"),
        // yöy 는 낱말이 없어 전용 꼴을 두지 않는다: 일반 규칙대로 (ㆉ 를 내지 않는다)
        ("yöy", "ᄋퟂ이"),
        ("şüy", "ᄉᆔ"),
        ("tüy", "ᄐᆛ이"),
        // öyle / yöre 는 갈린다
        ("öyle", "ᄋᆚ일레"),
        ("böyle", "ᄇᆚ일레"),
        ("zöy", "ᅀᆚ이"),
        ("vöy", "ᄫᆚ이"),
        ("gücün", "ᄀퟃᄌퟃᆫ"),
        ("gül", "ᄀퟃᆯ"),
        // 받침 m n l r 앞의 e = ㅐ (y 줄은 ㅒ); 그 밖의 e 는 ㅔ
        ("ben", "밴"),
        ("yer", "얘ퟝ"),
        ("yerimi", "예리미"),
        ("istemek", "이스테멬"),
        // 전설모음 앞의 k g 는 따로 표시하지 않는다; 후설모음 앞의 구개음만 y 줄
        ("gereken", "계레컌"),
        ("gücünle", "ᄀퟃᄌퟃᆫ레"),
        ("günler", "ᄀퟃᆫ래ퟝ"),
        ("teşekkürler", "테쉨ᄏퟃퟝ래ퟝ"),
        ("göklere", "ᄀퟂ클레레"),
        ("iki", "이키"),
        ("ekmek", "엨멬"),
        ("kâr", "캬ퟝ"),
        // y = ㅑ ㅕ ㅛ ㅠ 줄; yü 는 ᄋퟃ, yö 는 ᄋퟂ
        ("yüreğim", "ᄋퟃ레ᅙᅵᆷ"),
        ("uyuyor", "우유요ퟝ"),
        ("yıkıldı", "ᄋᆜ클드"),
        // c ç j: 주/조 추/초 의 꼴 (a ㅘ, e ㅞ, i ㅟ, ı ㅡ), 모음 없는 자리 (낱말 끝·자음 앞) 는 ᆛ
        ("taksici", "탘씨쥐"),
        ("parça", "파ퟝ촤"),
        ("kraliçe", "크랄리췌"),
        ("çok", "춐"),
        ("çocuk", "쵸즄"),
        ("çıkalım", "ᄎᆜᅮ칼ᅙᅳᆷ"),
        ("çünkü", "ᄎퟃᆫᄏퟃ"),
        ("çiçek", "취췤"),
        ("maç", "마ᄎᆛ"),
        ("sac", "싸ᄌᆛ"),
        ("masaj", "마싸ᅀᆛ"),
        ("müjde", "ᄆᆛᅀᆛ데"),
        // 낱말 끝의 z 는 z 낱글자 ᅀ + 채움, 자음 앞은 ᅀᅳ: kız 크ᅀᅠ / kızı 크ᅀᅳ / özlem ᄋᆚᅀᅳᆯ램
        ("kız", "크ᅀᅠ"),
        ("kızı", "크\u{1140}\u{1173}"),
        // 모음 없는 s 는 「스」: sı 쓰 와 갈린다
        ("sı", "쓰"),
        ("as", "아스"),
        ("spor", "스포ퟝ"),
        // j 와 z 는 초성이 같은 ㅿ: jo ᅀᅭ, ju ᅀᅲ, jı ᅀᆜ / zo ᅀᅩ, zu ᅀᅮ, zı ᅀᅳ; zü 는 ᅀᆜㅜ (모음 없는 j 의 ᅀᆛ 와 갈린다)
        ("jo", "\u{1140}\u{116d}"),
        ("zo", "\u{1140}\u{1169}"),
        ("ju", "\u{1140}\u{1172}"),
        ("zu", "\u{1140}\u{116e}"),
        ("jı", "ᅀᆜᅮ"),
        ("zı", "\u{1140}\u{1173}"),
        ("zü", "ᅀᆛ"),
        ("jü", "ᅀퟃ"),
        ("jimnastik", "ᅀᅱᆷ나스팈"),
        // ş: şa 솨, şe 쉐, şi 쉬, şı ᄉᆜㅜ, şo 쇼, şu 슈, şö ᄉퟂ, şü ᄉퟃ, 모음 없는 자리 ᄉᆛ (ç 도 같다: çı ᄎᆜㅜ, çü ᄎퟃ)
        ("akşam", "앜솸"),
        ("şimdi", "쉼디"),
        ("başıma", "바ᄉᆜᅮ마"),
        ("şoför", "쇼ᅗᆚퟝ"),
        ("şu", "슈"),
        ("şö", "ᄉퟂ"),
        ("şü", "ᄉퟃ"),
        ("kış", "크ᄉᆛ"),
        ("cız", "ᄌᆜᅮᅀᅠ"),
        ("gücün", "ᄀퟃᄌퟃᆫ"),
        ("yorulmuştum", "요룰무ᄉᆛ툼"),
        // p k 는 ㅍ ㅋ, s ㅆ, z ㅿ (낱말 끝은 z 낱글자 ᅀ + 채움), v ㅸ, f ㆄ
        ("kapım", "카픔"),
        ("bakın", "바큰"),
        ("olması", "올마쓰"),
        ("zamanı", "ᅀᅡ마느"),
        ("yaramaz", "야라마ᅀᅠ"),
        ("taraf", "타라ㆄ"),
        ("avcıyız", "아ㅸᄌᆜᅮᄋᆜᅀᅠ"),
        // 받침 r = ퟝ; r + 받침 자음은 ᄛᅳ 블록
        ("bir", "비ퟝ"),
        ("parlamam", "파ퟝ라맘"),
        ("parıldasın", "파를다쓴"),
        ("korktum", "코ᄛᅳᆿ툼"),
        ("türk", "ᄐᆛᄛᅳᆿ"),
        // 모음 앞의 l: [l] ㄹㄹ, [ɫ] ㄹ + ㆆ; 받침을 넣을 자리가 없으면 ㄹ 하나
        ("yalana", "얄ᅙᅡ나"),
        ("bulamadım", "불ᅙᅡ마듬"),
        ("saklanmaktan", "싸클ᅙᅡᆫ맠탄"),
        ("bizimle", "비ᅀᅵᆷ레"),
        ("bizler", "비ᅀᅳᆯ래ퟝ"),
        // ğ: 끊어지면 초성 ㆆ, 부드럽게 이어지면 (같은 모음, 둘 다 원순) 초성 ㆁ, 뒤에 모음이 없으면 낱글자 ㆁ
        ("bağır", "바ᅙᅳퟝ"),
        ("değil", "데ᅙᅵᆯ"),
        ("istediğimi", "이스테디ᅌᅵ미"),
        ("büyüğüm", "ᄇᆛᄋퟃᅌᆛᆷ"),
        ("ördüğüm", "ᄋᆚퟝᄃᆛᅌᆛᆷ"),
        ("dağ", "다ㆁ"),
        ("doğru", "도ㆁ루"),
        ("eğri", "에ᅙᅵ리"),
        // 받침 h, 받침 y, oh
        ("sahne", "쌓네"),
        ("sabah", "싸밯"),
        ("haykırmak", "하이크ퟝ맠"),
        ("hadi", "하디"),
        ("oh", "오"),
    ] {
        assert_eq!(jamo(&spell(typed)), jamo(want), "{typed}");
    }
}

#[test]
fn a_long_note_sets_a_final_r_or_h_apart() {
    for (typed, want) in [
        ("bir", "비ᄛᅠ"),
        ("şoför", "쇼ᅗᆚᄛᅠ"),
        ("parlamam", "파ᄛᅠ라맘"),
        ("şarkını", "솨ᄛᅠ크느"),
        ("sahne", "싸ㅎ네"),
        ("sabah", "싸바ㅎ"),
        // 받침이 둘이면 두 꼴이 같다
        ("korktum", "코ᄛᅳᆿ툼"),
        ("sörf", "ᄊᆚퟝㆄ"),
        // r·h 받침이 없는 낱말도 같다
        ("gereken", "계레컌"),
    ] {
        assert_eq!(jamo(&slow(typed)), jamo(want), "{typed}");
    }
    // 두 꼴이 같으면 빠른 꼴을 따로 싣지 않는다
    assert!(lyrics_to_syllables("gereken").iter().all(|s| s.jeongeum_quick.is_none()));
    assert!(lyrics_to_syllables("bir")[0].jeongeum_quick.is_some());
}

#[test]
fn the_spelling_leaves_the_typed_text_and_the_sound_alone() {
    let s = lyrics_to_syllables("dağ yüreğim");
    assert_eq!(s.iter().map(|x| x.text.as_str()).collect::<Vec<_>>(), ["dağ", "yü", "re", "ğim"]);
    assert_eq!(tr("dağ yüreğim"), "da.jy.ɾe.jim");
}

#[test]
fn jeongeum_in_the_tr_box_is_read_as_turkish() {
    set_marks(MARK_ARAE);
    // 블록 뒤의 낱글자 ㆁ: TR 에서는 소리도 음절도 없고 (dağ), EN 에서는 전처럼 받침 ㆁ (비모음 묶음)
    assert_eq!(tr("다ㆁ"), "ta");
    assert_eq!(tr("도ㆁ루"), "to̞.ɾu");
    assert_eq!(en("다ㆁ"), "tɛ");
    let cells: Vec<String> = lyrics_to_syllables("도ㆁ루").into_iter().map(|s| jamo(&s.jeongeum.unwrap_or(s.text))).collect();
    assert_eq!(cells, [jamo("도ㆁ"), jamo("루")]);
    // 모음 앞의 초성 ㆆ: TR 에서는 [ʔ] 없이, 전설모음 사이에서만 [j]; EN 에서는 전처럼
    assert_eq!(tr("바ᅙᅳ"), "pa.ɤ");
    assert_eq!(en("바ᅙᅳ"), "pa.ʔɤ");
    assert_eq!(tr("레ᅙᅵᆷ"), "ɾe̞.jim");
    assert_eq!(en("레ᅙᅵᆷ"), "ɾe̞.ɪʔm");
    assert_eq!(tr("아ᅙᅡ"), "a.a");
    // 모음 앞의 초성 ㆁ 도 TR 에서는 ğ: [ŋ] 없이 (EN 에서는 전처럼 [ŋ])
    assert_eq!(tr("부ᅌᅮ"), "pu.u");
    assert_eq!(en("부ᅌᅮ"), "pu.ŋu");
    assert_eq!(tr("디ᅌᅵ"), "ti.ji");
    // 낱글자를 받침으로 읽는 대체 입력은 TR 에서 꺼진다; EN 에서는 그대로 (간ㆆ = 간ᇹ)
    assert_eq!(lyrics_to_syllables("간ㆆ").len(), 2);
    assert_eq!(en("간ㆆ"), "kaɲ");
    set_marks(0);
}
