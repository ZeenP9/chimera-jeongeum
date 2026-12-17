//! 正音 키보드의 글 → 글 변환 (jeongeum_text.rs): 원문은 그대로 두고 외국어 조각에만 正音.
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::jeongeum_text::{Piece, annotate};
use chimera::phonetics::mandarin::MandarinLexicon;
use std::io::Read;
use std::sync::OnceLock;

fn data(file: &str) -> String {
    let gz = std::fs::read(format!("{}/../../public/data/{file}", env!("CARGO_MANIFEST_DIR"))).unwrap();
    let mut text = String::new();
    flate2::read::GzDecoder::new(&gz[..]).read_to_string(&mut text).unwrap();
    text
}

fn dicts() -> &'static (EnglishG2P, MandarinLexicon) {
    static D: OnceLock<(EnglishG2P, MandarinLexicon)> = OnceLock::new();
    D.get_or_init(|| {
        let mut en = EnglishG2P::default();
        en.load_dict(&data("cmudict.txt.gz"));
        en.load_british(&data("britfone.txt.gz"));
        let mut zh = MandarinLexicon::new();
        zh.french.load(&data("french.txt.gz"));
        zh.japanese.load(&data("japanese.txt.gz"));
        (en, zh)
    })
}

fn show(text: &str) -> String {
    let (en, zh) = dicts();
    let pieces = annotate(text, en, zh);
    assert_eq!(pieces.iter().map(|p| p.text.as_str()).collect::<String>(), text, "원문이 그대로 남아야 한다");
    pieces.iter().map(|Piece { text, jeongeum }| match jeongeum {
        Some(j) => format!("{text}({j})"),
        None => text.clone(),
    }).collect()
}

// 2026-12-17 의 正音 (정키와 같은 읽기: ⊙ 켬, 영국식 영어). 읽기 규칙을 일부러 바꿀 때만 고친다.
const CASES: &[(&str, &str)] = &[
    // 영어 (키보드 예제의 breathe·think)
    ("breathe", "breathe(\u{be0c}\u{111b}\u{1175}\u{b4dc}\u{11eb})"),
    ("think", "think(\u{d2b8}\u{11eb}\u{115f}\u{1175}\u{11bc}\u{314b})"),
    ("I love you", "I(\u{c544}\u{c774}) love(\u{b7ec}\u{3178}) you(\u{c720})"),
    ("don\'t", "don\'t(\u{b3c4}\u{110b}\u{1197}\u{11ab}\u{314c})"),
    ("self-made", "self-made(\u{c38c}\u{3184}\u{ba54}\u{c774}\u{b4dc})"),
    // 양쪽 사전에 다 있는 낱말만 있으면 영어
    ("croissant", "croissant(\u{d06c}\u{111b}\u{1165}\u{1109}\u{119f}\u{11bc})"),
    ("table", "table(\u{d14c}\u{c774}\u{be14})"),
    // 프랑스어: 악센트, 프랑스어에만 있는 낱말, c' j' 로 줄어든 낱말이 문장 전체를 프랑스어로
    ("Bonjour, \u{e7}a va?", "Bonjour(\u{1107}\u{1169}\u{11f0}\u{1140}\u{1172}\u{11f6}), \u{e7}a(\u{c2f8}) va(\u{112b}\u{1161})?"),
    ("je t\'aime", "je(\u{1140}\u{1174}) t\'aime(\u{b55c})"),
    ("Je suis l\u{e0}", "Je(\u{1140}\u{1174}) suis(\u{1109}\u{1194}) l\u{e0}(\u{b77c})"),
    ("C\'est la vie", "C\'est(\u{c314}) la(\u{b77c}) vie(\u{112b}\u{1175})"),
    // 일본어: 가나, 가나 속 한자, 한자만
    ("\u{3055}\u{304f}\u{3089}", "\u{3055}\u{304f}\u{3089}(\u{c0ac}\u{110f}\u{1195}\u{b77c})"),
    ("\u{685c}\u{304c}\u{54b2}\u{3044}\u{305f}", "\u{685c}\u{304c}\u{54b2}\u{3044}\u{305f}(\u{c0ac}\u{110f}\u{1195}\u{b77c}\u{1100}\u{d7b9}\u{c0ac}\u{c774}\u{d0c0})"),
    ("\u{6771}\u{4eac}\u{306b}\u{884c}\u{304d}\u{307e}\u{3059}", "\u{6771}\u{4eac}\u{306b}\u{884c}\u{304d}\u{307e}\u{3059}(\u{d1a0}\u{c624}\u{cfc4}\u{c624}\u{b2c8}\u{c774}\u{d0a4}\u{b9c8}\u{1109}\u{1195})"),
    ("\u{6708}\u{5f71}", "\u{6708}\u{5f71}(\u{ce3b}\u{d0a4}\u{ce74}\u{1100}\u{d7bb})"),
    // 한글·숫자·띄어쓰기·문장부호는 그대로, 섞인 글
    ("\u{c624}\u{b298} meeting \u{c740} 3\u{c2dc}\u{c608}\u{c694}", "\u{c624}\u{b298} meeting(\u{bbf8}\u{d305}) \u{c740} 3\u{c2dc}\u{c608}\u{c694}"),
    ("Hello, world! 3\u{6642}", "Hello(\u{d5ec}\u{b85c}), world(\u{c6d4}\u{b4dc})! 3\u{6642}(\u{d1a0}\u{d0a4})"),
    ("\u{314b}\u{314b} 123 :) \n", "\u{314b}\u{314b} 123 :) \n"),
    ("", ""),
];

#[test]
fn a_sentence_ends_at_its_stop() {
    // c'est la vie 는 프랑스어, 마침표 뒤 breathe 는 영어: 한 문장으로 묶으면 둘이 비겨 영어가 된다
    let (en, zh) = dicts();
    let p = annotate("c'est la vie! breathe", en, zh);
    let fr = annotate("c'est la vie", en, zh);
    assert_eq!(p[0].jeongeum, fr[0].jeongeum);
    assert_eq!(p.last().unwrap().jeongeum, annotate("breathe", en, zh)[0].jeongeum);
}

#[test]
fn messages() {
    for (text, want) in CASES {
        assert_eq!(show(text), *want, "{text}");
    }
}

#[test]
fn leaves_the_reading_switches_as_they_were() {
    use chimera::phonetics::jeongeum::{marks, set_marks};
    set_marks(1);
    show("Bonjour hello さくら");
    assert_eq!(marks(), 1);
}

