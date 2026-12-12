//! 프랑스어 리에종 판정 (fork): 파리(일드프랑스) 사람이 잇는 자리만 잇는 허용 목록.
//!
//! 프랑스어 일반의 규범이 아니라 파리 사람의 실제 발화를 따른다 (사용자 결정 2026-12-12; 낱말마다의 근거와 수치는
//! 프로젝트 문서 DESIGN_french_liaison.md). 근거 자료는 PFC 말뭉치 (Durand, Laks & Lyche 2002) 의 Puteaux-Courbevoie
//! 화자 6명의 리에종 부호를 직접 센 값과 Mallet (2008) 의 PFC 전체 낱말별 비율이다. 여기에는 그 결정만 들어 있고
//! 말뭉치 자료는 들어 있지 않다.
//!
//! 판정 순서 (낱말 두 개가 만날 때):
//! 1. 뒤 낱말이 모음 소리로 시작하지 않으면 끝.
//! 2. 뒤 낱말이 h aspiré 이면 잇지 않는다 (les héros). h 없이 같은 구실을 하는 낱말 (onze, oui, yaourt, oh …) 도 같다.
//! 3. 앞 낱말이 plus 이면: 같은 문장에서 그보다 앞에 ne 또는 n' 가 있으면 잇지 않고 (부정), 없으면 잇는다 (비교급).
//!    ne 하나는 바로 다음 plus 하나에만 걸린다 (Ils ne sont plus ici, mais on est plus‿heureux).
//! 4. 앞 낱말이 [`LINK`] 에 있으면 잇는다. 살아나는 자음은 표의 값.
//! 5. 그 밖에는 잇지 않는다. c'était, pas, bien, trop, bon … 은 [`NO_LINK`] 에 적어 두었다.
//!
//! 이 순서보다 앞서는 것 둘 (사용자 결정 2026-12-12):
//! - 붙임표 뒤의 il elle on ils elles y en 앞은 언제나 잇는다 (est-il, ont-ils, vas-y, prends-en; a-t-il 의 t 도 같다).
//! - 굳은 표현 [`FIXED`] 은 표현째로 잇는다 (de temps en temps, pas à pas, peut-être, États-Unis, bien entendu).
//!
//! 같은 가사는 언제나 같은 결과가 나온다 (확률로 섞지 않는다). 판정은 낱말 단위라 문맥을 보지 않는다: 목록의 형용사가
//! 명사로 쓰인 자리 (le petit est …, les autres ont dit) 도 잇고, ne 를 빼고 쓴 부정문 (j'en veux plus) 의 plus 도 잇는다.
//!
//! 여기서 하지 않는 일:
//! - 이을 때 앞 낱말의 모음이 달라지는 것은 소리를 내는 쪽 (french.rs) 의 일이다. 여기서는 자음과, 비모음이
//!   풀리는 낱말인지 ([`Unit::denasal`]: bon appétit [bɔn], ancien ami [ɑ̃sjɛn]) 만 준다.
//! - 뒤 낱말이 모음 소리로 시작하는지는 철자로 본다.
//!
//! 프랑스어 처리기 (french.rs) 가 가사 전체를 [`read`] 로 먼저 읽고, 낱말마다 그 결과를 쓴다.

/// 뒤가 모음 소리이면 잇는 앞 낱말과, 그때 살아나는 자음 (IPA). 설계 문서의 "이음" 54개.
/// c'est 는 잇는다 (사용자 지정 2026-12-12 저녁; 그 전에는 안 이음). font 도 잇는다 (font‿t un seul jour;
/// 사용자 지정 2026-12-13). suis 도 잇는다 (je suis‿z une; 사용자 지정 2026-12-13, 그 전에는 안 이음).
#[rustfmt::skip]
const LINK: &[(&str, &str)] = &[
    ("les", "z"), ("des", "z"), ("un", "n"), ("mes", "z"), ("tes", "z"), ("ses", "z"), ("nos", "z"), ("vos", "z"),
    ("leurs", "z"), ("ces", "z"), ("aux", "z"), ("mon", "n"), ("ton", "n"), ("son", "n"), ("quels", "z"), ("quelles", "z"),
    ("quelques", "z"), ("plusieurs", "z"), ("certains", "z"), ("aucun", "n"), ("deux", "z"), ("trois", "z"), ("six", "z"), ("dix", "z"),
    ("vingt", "t"), ("cent", "t"), ("on", "n"), ("nous", "z"), ("vous", "z"), ("ils", "z"), ("elles", "z"), ("en", "n"),
    ("dans", "z"), ("sans", "z"), ("chez", "z"), ("sous", "z"), ("très", "z"), ("tout", "t"), ("quand", "t"), ("rien", "n"),
    ("est", "t"), ("petit", "t"), ("grand", "t"), ("gros", "z"), ("premier", "ʁ"), ("dernier", "ʁ"), ("ancien", "n"), ("petits", "z"),
    ("grands", "z"), ("jeunes", "z"), ("autres", "z"), ("c'est", "t"), ("font", "t"), ("suis", "z"),
];

/// 표에서 "안 이음" 으로 정한 앞 낱말 21개. 목록에 없는 낱말은 어차피 잇지 않으므로 대부분은 기록이지만,
/// c'était 는 여기 있어야 한다: 없으면 c' 를 떼고 était 로 읽히는데, 그것도 안 이음이라 결과는 같다.
#[rustfmt::skip]
const NO_LINK: &[&str] = &[
    "bien", "trop", "pas", "moins", "jamais", "toujours", "mais", "puis", "après", "sont",
    "était", "c'était", "étaient", "étais", "ont", "avait", "avaient", "fait", "peut", "faut", "bon",
];

/// 굳은 표현: (낱말들, 몇 번째 낱말 뒤를 잇는가, 살아나는 자음, 붙임표로 이었을 때만인가).
/// 세 프로그램 (eSpeak NG, french_phonologizer, lectura-g2p) 의 판정이 서로 달라, 오늘 파리에서 잇지 않으면
/// 어색한 것만 골랐다 (사용자가 맡김 2026-12-12). 흔들리는 것 (de haut en bas, nuit et jour, corps et âme) 은 뺐다.
#[rustfmt::skip]
const FIXED: &[(&[&str], usize, &str, bool)] = &[
    (&["temps", "en", "temps"], 0, "z", false), (&["temps", "à", "autre"], 0, "z", false), (&["pas", "à", "pas"], 0, "z", false),
    (&["dos", "à", "dos"], 0, "z", false), (&["moins", "en", "moins"], 0, "z", false), (&["mieux", "en", "mieux"], 0, "z", false),
    (&["vis", "à", "vis"], 0, "z", false), (&["états", "unis"], 0, "z", false), (&["champs", "élysées"], 0, "z", false),
    (&["nations", "unies"], 0, "z", false), (&["jeux", "olympiques"], 0, "z", false), (&["arts", "et", "métiers"], 0, "z", false),
    (&["ponts", "et", "chaussées"], 0, "z", false), (&["bras", "ouverts"], 0, "z", false), (&["dix", "huit"], 0, "z", false),
    (&["dix", "huitième"], 0, "z", false), (&["dix", "huitièmes"], 0, "z", false), (&["vingt", "huit"], 0, "t", false),
    (&["mot", "à", "mot"], 0, "t", false), (&["fond", "en", "comble"], 0, "t", false), (&["tôt", "ou", "tard"], 0, "t", false),
    (&["peut", "être"], 0, "t", true), (&["c'est", "à", "dire"], 0, "t", false), (&["quant", "à"], 0, "t", false),
    (&["quant", "au"], 0, "t", false), (&["quant", "aux"], 0, "t", false), (&["comment", "allez"], 0, "t", false),
    (&["était", "une", "fois"], 0, "t", false), (&["avant", "hier"], 0, "t", false), (&["pied", "à", "terre"], 0, "t", false),
    (&["pot", "au", "feu"], 0, "t", false), (&["pot", "aux", "roses"], 0, "t", false), (&["accent", "aigu"], 0, "t", false),
    (&["fait", "accompli"], 0, "t", false), (&["bien", "entendu"], 0, "n", false), (&["bien", "aimé"], 0, "n", true),
    (&["bien", "aimée"], 0, "n", true), (&["bien", "aimés"], 0, "n", true), (&["bien", "aimées"], 0, "n", true),
    (&["bien", "être"], 0, "n", true), (&["bon", "appétit"], 0, "n", false), (&["bon", "anniversaire"], 0, "n", false),
    (&["moyen", "âge"], 0, "n", false), (&["plein", "air"], 0, "n", false),
];

/// 붙임표 뒤에 오면 앞 낱말의 끝 자음을 언제나 받는 낱말 (도치한 대명사, 명령형 뒤의 y en).
const AFTER_HYPHEN: &[&str] = &["il", "elle", "on", "ils", "elles", "y", "en"];

/// n 으로 이을 때 비모음이 풀리는 낱말 (bon ami [bɔnami]). mon ton son un on en rien 은 비모음 그대로 잇는다.
const DENASAL: &[&str] = &["bon", "ancien", "plein", "moyen", "certain", "prochain"];

/// 떼고 볼 앞머리 (모음 앞에서 줄어든 낱말). quelqu'un, aujourd'hui 는 떼지 않는다.
const ELIDED: &[&str] = &["l'", "d'", "j'", "n'", "m'", "t'", "s'", "c'", "qu'", "jusqu'", "lorsqu'", "puisqu'", "quoiqu'"];

/// h aspiré: 이 접두로 시작하면 유음 (리에종·엘리지옹을 막는다). [`H_MUET_PREFIX`] 가 더 길게 맞으면 무음.
/// 직접 쓴 목록이다 (사전에서 옮기지 않았다). Lexique 3.83 의 h 낱말 2,332개에 돌려 983개가 유음으로 나오는 것을 확인했다.
#[rustfmt::skip]
const H_ASPIRE_PREFIX: &[&str] = &[
    "hâbl", "hach", "hack", "haddock", "hadj", "hagard", "haie", "hain", "haill", "haïr", "haïss", "haïku",
    "hal", "hâl", "ham", "han", "happ", "haquen", "har", "has", "hât", "hau", "hav", "hâv",
    "hayon", "heaum", "héler", "hélé", "hélant", "hélai", "hélons", "hélez", "hèle", "henn", "hérau", "hériss",
    "herni", "héron", "hers", "hêtr", "heurt", "hibou", "hide", "hiérarch", "hiss", "hobb", "hoberea", "hoch",
    "hockey", "hold", "holland", "homard", "hong", "honni", "hont", "hoqu", "hord", "horion", "hors-", "hot-",
    "hott", "hou", "hublo", "huch", "hue", "hué", "hua", "huons", "huez", "huguen", "huit", "hulul",
    "hupp", "hurl", "hussar", "hutt", "husky", "hooligan", "hara-kiri", "hi-fi", "hip-hop", "hit-", "haqu", "husk",
    "hotdog", "hickor", "highland", "hollywood", "hondur", "hittit", "huron", "hulott", "huè", "hurrah", "holster", "hotline",
    "high-", "haggis", "hovercraft", "hiérogly", "hiérat", "hindi", "home-",
];

/// 유음 접두에 걸리지만 h 가 무음인 낱말의 접두 (haleine, haltère, harmonie, hameçon, huitre …).
#[rustfmt::skip]
const H_MUET_PREFIX: &[&str] = &[
    "halein", "haltèr", "haltér", "hallucin", "halogèn", "halieut", "hameçon", "harmon", "huitr", "hamamélis", "halog", "haloth",
    "halop", "halon", "hallali", "harmatt", "harusp",
];

/// 접두로 적으면 다른 낱말까지 걸리는 h aspiré 낱말 (héros 는 유음, héroïne 은 무음; humer 는 유음, humeur 는 무음).
#[rustfmt::skip]
const H_ASPIRE_WORD: &[&str] = &[
    "ha", "habanera", "habaneras", "haha", "hais", "hait", "haka", "hase", "hases", "haï", "haïe", "haïes",
    "haïk", "haïks", "haïs", "haït", "hein", "hello", "hem", "hep", "hertz", "heu", "hi", "hi-han",
    "hic", "hie", "hies", "hile", "hiles", "hip", "hippie", "hippies", "hippy", "hit", "hits", "ho",
    "holà", "home", "homes", "hop", "hormis", "hors", "hot", "hourra", "hue", "hulk", "hum", "huma",
    "humaient", "humait", "humant", "hume", "hument", "humer", "humes", "humez", "humons", "humé", "humée", "humés",
    "hun", "hune", "hunes", "hunier", "huniers", "huns", "hunter", "hure", "hures", "hurra", "hurrah", "hère",
    "hères", "hé", "héla", "héros",
];

/// h 는 없지만 h aspiré 처럼 앞 낱말과 잇지 않는 낱말 (les onze, mais oui, des yaourts, des oh et des ah).
/// hélène 은 첫소리가 성문 파열 [ʔ] (正音 ㆆ) 로 들려 앞 낱말의 자음이 넘어오지 않는다 (사용자 지정 2026-12-12:
/// je m'appelle Hélène 마뺄 ᅙᅵᆯ렌).
#[rustfmt::skip]
const DISJUNCTIVE_WORD: &[&str] = &[
    "ah", "aïe", "eh", "euh", "oh", "onze", "onzième", "onzièmes", "ouah", "ouais", "ouf", "oui",
    "yacht", "yachts", "yak", "yaks", "yankee", "yankees", "yaourt", "yaourts", "yen", "yens", "yo-yo", "yoga",
    "yole", "yoles", "yéti", "yétis", "hélène",
];

/// 낱말을 견주기 좋게: 소문자, 굽은 아포스트로피는 곧은 것으로.
fn fold(word: &str) -> String {
    word.to_lowercase().replace(['\u{2019}', '\u{02bc}'], "'")
}

/// 줄어든 앞머리 (l' d' qu' …) 를 뗀 나머지. 뗄 것이 없으면 그대로.
fn after_elision(word: &str) -> &str {
    ELIDED.iter().find_map(|p| word.strip_prefix(p)).filter(|rest| !rest.is_empty()).unwrap_or(word)
}

/// h aspiré 로 시작하는 낱말인가 (les | héros, en | haut). h 로 시작하지 않으면 false.
pub fn is_h_aspire(word: &str) -> bool {
    let w = fold(word);
    if !w.starts_with('h') {
        return false;
    }
    if H_ASPIRE_WORD.contains(&w.as_str()) {
        return true;
    }
    let longest = |list: &[&str]| list.iter().filter(|p| w.starts_with(**p)).map(|p| p.len()).max().unwrap_or(0);
    longest(H_ASPIRE_PREFIX) > longest(H_MUET_PREFIX)
}

/// 앞 낱말의 끝 자음을 받을 수 있는 낱말인가: 모음 글자나 무음 h 로 시작하고, 리에종을 막는 낱말이 아니다.
pub fn takes_liaison(word: &str) -> bool {
    let w = fold(word);
    let Some(first) = w.chars().next() else { return false };
    if DISJUNCTIVE_WORD.contains(&w.as_str()) {
        return false;
    }
    match first {
        'h' => !is_h_aspire(&w),
        _ => "aàâäeéèêëiîïoôöuùûüyœæ".contains(first),
    }
}

/// 낱말 둘 사이의 리에종: 살아나는 자음 (IPA), 없으면 None. `ne_before`: 같은 문장에서 앞 낱말보다 앞에
/// ne 또는 n' 가 있었는가 (plus 의 부정과 비교급을 가른다).
pub fn liaison_between(prev: &str, next: &str, ne_before: bool) -> Option<&'static str> {
    if !takes_liaison(next) {
        return None;
    }
    let whole = fold(prev);
    let find = |w: &str| LINK.iter().find(|(k, _)| *k == w).map(|(_, c)| *c);
    if let Some(c) = find(&whole) {
        return Some(c);
    }
    if NO_LINK.contains(&whole.as_str()) {
        return None;
    }
    let word = after_elision(&whole);
    if word == "plus" {
        return if ne_before { None } else { Some("z") };
    }
    if NO_LINK.contains(&word) {
        return None;
    }
    find(word)
}

/// -ant 낱말 (현재분사·형용사) 뒤의 리에종 (사용자 지정 2026-12-12: volant en [vɔ.lɑ̃.tɑ̃]): 규범에서는 해도 되고 안 해도
/// 되는 자리인데 노래와 낭송에서는 잇는다. 품사는 Lexique 3.83 에서 뽑은 `french_ant.txt` (tools/build-french-ant.py):
/// `+` 는 언제나 t 로 잇고, `~` (명사로 더 자주 쓰이는 꼴: volant, courant) 는 앞에 한정사가 있으면 명사라 잇지 않는다.
/// 분사가 아닌 명사 (enfant, éléphant) 와 주로 전치사·부사인 꼴 (pendant, maintenant, avant) 은 목록에 없다.
fn ant_link(before: Option<&str>, prev: &str, next: &str) -> Option<&'static str> {
    static ANT: &str = include_str!("french_ant.txt");
    if !takes_liaison(next) || !prev.ends_with("ant") {
        return None;
    }
    let word = after_elision(prev);
    let kind = ANT.lines().find(|l| l.get(1..) == Some(word)).and_then(|l| l.chars().next())?;
    let noun = before.is_some_and(|b| DETERMINER.contains(&after_elision(b)) || b.ends_with('\'') || b.ends_with('\u{2019}'));
    (kind == '+' || (kind == '~' && !noun && !prev.contains('\'') && !prev.contains('\u{2019}'))).then_some("t")
}

/// 앞에 오면 뒤의 -ant 꼴을 명사로 읽게 하는 한정사 (l' d' 처럼 줄어든 것은 `ant_link` 가 따로 본다).
const DETERMINER: &[&str] = &[
    "un", "une", "le", "la", "les", "des", "du", "de", "au", "aux", "mon", "ton", "son", "ma", "ta", "sa", "mes", "tes", "ses", "notre",
    "votre", "nos", "vos", "leur", "leurs", "ce", "cet", "cette", "ces", "quel", "quelle", "chaque", "aucun", "nul",
];

/// 가사 한 덩이를 낱말과 구두점으로 나눈다. 낱말 안의 아포스트로피와 붙임표는 낱말에 남고 (c'est, est-il),
/// 구두점은 글자마다 한 조각, 줄바꿈은 "\n" 한 조각이 된다.
pub fn tokens(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let is_word = |c: char| c.is_alphanumeric() || matches!(c, '\'' | '\u{2019}' | '\u{02bc}' | '-');
    let mut start: Option<usize> = None;
    for (i, c) in text.char_indices() {
        if is_word(c) {
            start.get_or_insert(i);
            continue;
        }
        if let Some(s) = start.take() {
            out.push(&text[s..i]);
        }
        if c == '\n' || !c.is_whitespace() {
            out.push(&text[i..i + c.len_utf8()]);
        }
    }
    if let Some(s) = start {
        out.push(&text[s..]);
    }
    // 낱말 양 끝의 붙임표·아포스트로피는 떼고 (따옴표로 쓴 '), 그것만 있는 조각은 구두점으로 남긴다 ("- oui")
    out.into_iter()
        .map(|t| {
            let word = t.trim_matches(|c| matches!(c, '-' | '\''));
            if word.is_empty() { t } else { word }
        })
        .collect()
}

fn is_word_token(token: &str) -> bool {
    token.chars().any(char::is_alphanumeric)
}

/// 가사의 낱말 하나 (붙임표로 이은 낱말은 조각마다 하나) 와, 그 뒤로 이어지는 소리.
#[derive(Clone, Debug, PartialEq)]
pub struct Unit {
    /// 적힌 그대로의 낱말 (조각)
    pub word: String,
    /// 다음 조각과 붙임표로 이어져 있다 (est-il 의 est)
    pub joined: bool,
    /// 다음 낱말 앞에서 살아나는 자음 (IPA)
    pub link: Option<&'static str>,
    /// 이을 때 이 낱말 끝의 비모음이 풀린다 (bon, ancien, plein, moyen)
    pub denasal: bool,
    /// 이 낱말 뒤에 구두점이나 줄바꿈이 온다 (또는 가사가 끝난다): 뒤 낱말과 잇지 않는다
    pub pause: bool,
}

/// 붙임표 뒤의 대명사·y·en 앞에서 살아나는 자음: 앞 낱말의 끝 글자가 정한다 (est-il t, prend-il t, vas-y z).
fn hyphen_consonant(left: &str) -> Option<&'static str> {
    match left.chars().last()? {
        's' | 'x' | 'z' => Some("z"),
        't' | 'd' => Some("t"),
        _ => None,
    }
}

/// 굳은 표현이 이 자리 (units[i] 와 units[i + 1] 사이) 를 잇는가.
fn fixed_link(words: &[String], joined: &[bool], i: usize) -> Option<&'static str> {
    FIXED.iter().find_map(|(phrase, k, consonant, joined_only)| {
        let start = i.checked_sub(*k)?;
        let end = start + phrase.len();
        if end > words.len() || (*joined_only && !joined[i]) {
            return None;
        }
        // 표현 안에서는 구두점·줄바꿈이 끼지 않는다: 끼면 words 에 빈 낱말이 들어 있다
        (words[start..end].iter().zip(*phrase).all(|(w, p)| w == p)).then_some(*consonant)
    })
}

/// 가사를 읽어 낱말 (조각) 마다 그 뒤의 리에종을 정한다. 구두점과 줄바꿈을 건너서는 잇지 않는다.
/// ne 는 다음 plus 하나에 걸리고, 문장이 끝나면 (. ! ? … ; :) 사라진다: 쉼표와 줄바꿈은 문장을 끝내지 않는다.
pub fn read(text: &str) -> Vec<Unit> {
    // 조각으로 편다. 구두점은 빈 낱말로 남겨 자리를 끊는다
    let mut units: Vec<Unit> = Vec::new();
    let mut ends_sentence: Vec<bool> = Vec::new();
    for token in tokens(text) {
        if !is_word_token(token) {
            units.push(Unit { word: String::new(), joined: false, link: None, denasal: false, pause: false });
            ends_sentence.push(token.chars().any(|c| matches!(c, '.' | '!' | '?' | '…' | ';' | ':')));
            continue;
        }
        let parts: Vec<&str> = token.split('-').filter(|p| !p.is_empty()).collect();
        for (k, part) in parts.iter().enumerate() {
            units.push(Unit { word: part.to_string(), joined: k + 1 < parts.len(), link: None, denasal: false, pause: false });
            ends_sentence.push(false);
        }
    }
    let words: Vec<String> = units.iter().map(|u| fold(&u.word)).collect();
    let joined: Vec<bool> = units.iter().map(|u| u.joined).collect();
    let mut ne_before = false;
    for i in 0..units.len() {
        let w = &words[i];
        if w.is_empty() {
            if ends_sentence[i] {
                ne_before = false;
            }
            continue;
        }
        let negative_plus = after_elision(w) == "plus" && ne_before;
        if after_elision(w) == "plus" {
            ne_before = false;
        }
        if w == "ne" || w.starts_with("n'") {
            ne_before = true;
        }
        let Some(next) = words.get(i + 1).filter(|n| !n.is_empty()) else {
            units[i].pause = true;
            continue;
        };
        let link = if let Some(c) = fixed_link(&words, &joined, i) {
            Some(c)
        } else if joined[i] && w == "t" {
            // a-t-il, va-t-on: 적힌 t 가 그대로 뒤 낱말의 첫소리
            Some("t")
        } else if joined[i] && AFTER_HYPHEN.contains(&next.as_str()) {
            hyphen_consonant(w)
        } else {
            liaison_between(w, next, negative_plus).or_else(|| ant_link(i.checked_sub(1).map(|k| words[k].as_str()), w, next))
        };
        units[i].link = link;
        units[i].denasal = link == Some("n") && DENASAL.contains(&after_elision(w));
    }
    units.retain(|u| !u.word.is_empty());
    units
}
