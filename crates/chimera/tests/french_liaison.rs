//! 프랑스어 리에종 판정 (파리 사람의 허용 목록): 설계 문서의 표 75개, plus 의 부정·비교급, h aspiré,
//! 구두점·줄바꿈, 줄어든 앞머리 (l' d' qu' …).
use chimera::phonetics::french_liaison::{is_h_aspire, liaison_between, read as units, takes_liaison, tokens};

/// 문장을 읽어 "낱말‿자음" 꼴로: 이은 자리마다 살아난 자음을 보인다 (구두점은 빠진다).
fn read(text: &str) -> String {
    let mut out = String::new();
    for u in units(text) {
        out.push_str(&u.word);
        if let Some(c) = u.link {
            out.push_str(&format!("‿{c}"));
        }
        out.push(if u.joined { '-' } else { ' ' });
    }
    out.trim_end().to_string()
}

#[test]
fn the_design_table_links_54_words_before_a_vowel() {
    #[rustfmt::skip]
    let link = [("les", "z"), ("des", "z"), ("un", "n"), ("mes", "z"), ("tes", "z"), ("ses", "z"), ("nos", "z"), ("vos", "z"), ("leurs", "z"), ("ces", "z"), ("aux", "z"), ("mon", "n"), ("ton", "n"), ("son", "n"), ("quels", "z"), ("quelles", "z"), ("quelques", "z"), ("plusieurs", "z"), ("certains", "z"), ("aucun", "n"), ("deux", "z"), ("trois", "z"), ("six", "z"), ("dix", "z"), ("vingt", "t"), ("cent", "t"), ("on", "n"), ("nous", "z"), ("vous", "z"), ("ils", "z"), ("elles", "z"), ("en", "n"), ("dans", "z"), ("sans", "z"), ("chez", "z"), ("sous", "z"), ("très", "z"), ("tout", "t"), ("quand", "t"), ("rien", "n"), ("est", "t"), ("petit", "t"), ("grand", "t"), ("gros", "z"), ("premier", "ʁ"), ("dernier", "ʁ"), ("ancien", "n"), ("petits", "z"), ("grands", "z"), ("jeunes", "z"), ("autres", "z"), ("c'est", "t"), ("font", "t"), ("suis", "z")];
    assert_eq!(link.len(), 54);
    for (word, consonant) in link {
        assert_eq!(liaison_between(word, "ami", false), Some(consonant), "{word} ami");
        assert_eq!(liaison_between(word, "hôtel", false), Some(consonant), "{word} hôtel");
        assert_eq!(liaison_between(word, "garçon", false), None, "{word} garçon");
        assert_eq!(liaison_between(word, "héros", false), None, "{word} héros");
    }
}

#[test]
fn the_design_table_leaves_21_words_unlinked() {
    #[rustfmt::skip]
    let no = ["bien", "trop", "pas", "moins", "jamais", "toujours", "mais", "puis", "après", "sont", "était", "c'était", "étaient", "étais", "ont", "avait", "avaient", "fait", "peut", "faut", "bon"];
    assert_eq!(no.len(), 21);
    for word in no {
        assert_eq!(liaison_between(word, "ami", false), None, "{word} ami");
    }
}

#[test]
fn a_word_outside_the_list_never_links() {
    for word in ["beaucoup", "enfants", "allez", "prend", "temps", "toujours", "comment", "chacun", "quelqu'un", "eux"] {
        assert_eq!(liaison_between(word, "ami", false), None, "{word} ami");
    }
}

#[test]
fn ant_participles_and_adjectives_link_with_t() {
    // 사용자 지정 2026-12-12: -ant 분사·형용사 뒤는 잇는다. 명사로 더 자주 쓰이는 꼴은 한정사 뒤에서 잇지 않는다
    assert_eq!(read("Volant en"), "Volant‿t en");
    assert_eq!(read("en volant en rond"), "en volant‿t en rond");
    assert_eq!(read("un volant en cuir"), "un volant en cuir");
    assert_eq!(read("un charmant enfant"), "un charmant‿t enfant");
    assert_eq!(read("chantant à tue-tête"), "chantant‿t à tue-tête");
    assert_eq!(read("l'étudiant anglais"), "l'étudiant anglais");
    // 분사가 아닌 명사, 주로 전치사·부사인 꼴은 잇지 않는다
    assert_eq!(read("Un enfant ici"), "Un‿n enfant ici");
    assert_eq!(read("pendant une heure"), "pendant une heure");
    assert_eq!(read("maintenant il pleut"), "maintenant il pleut");
}

#[test]
fn plus_links_as_a_comparative_and_not_after_ne() {
    assert_eq!(read("plus important"), "plus‿z important");
    assert_eq!(read("elle est plus âgée"), "elle est plus‿z âgée");
    assert_eq!(read("je ne veux plus aller"), "je ne veux plus aller");
    assert_eq!(read("il n'en a plus aucun"), "il n'en‿n a plus aucun");
    // ne 는 문장 끝까지만: 다음 문장의 plus 는 다시 비교급
    assert_eq!(read("je ne sais pas. plus important"), "je ne sais pas plus‿z important");
    // 쉼표와 줄바꿈은 문장을 끝내지 않는다
    // ne 하나는 plus 하나에만 걸린다
    assert_eq!(read("Ils ne sont plus ici, mais on est plus heureux"), "Ils ne sont plus ici mais on‿n est plus‿z heureux");
    assert_eq!(read("je ne veux,\nplus aller"), "je ne veux plus aller");
}

#[test]
fn h_aspire_blocks_and_h_muet_links() {
    for w in ["héros", "haut", "hauts", "haricots", "honte", "huit", "hasard", "hache", "haine", "hais", "hurlait", "hors", "hibou",
        "halte", "hamac", "harpe", "hérisson", "Hollande", "hongrois", "houle", "hublot", "hume", "héla", "hameau", "honni"]
    {
        assert!(is_h_aspire(w), "{w} 는 유음");
        assert!(!takes_liaison(w), "{w}");
    }
    for w in ["homme", "heure", "histoire", "hier", "hôtel", "habitude", "honneur", "honnête", "hôpital", "hiver", "humain",
        "humeur", "haleine", "haltère", "harmonie", "hameçon", "héroïne", "héroïque", "huître", "huitre", "huile", "hélas",
        "hélice", "herbe", "hésiter", "horreur", "hormone", "hallucination", "hippique"]
    {
        assert!(!is_h_aspire(w), "{w} 는 무음");
        assert!(takes_liaison(w), "{w}");
    }
    assert_eq!(read("les héros"), "les héros");
    assert_eq!(read("les héroïnes"), "les‿z héroïnes");
    assert_eq!(read("en haut"), "en haut");
    assert_eq!(read("un hôtel"), "un‿n hôtel");
    assert_eq!(read("deux heures"), "deux‿z heures");
    assert_eq!(read("les haricots"), "les haricots");
}

#[test]
fn words_that_block_without_an_h() {
    assert_eq!(read("les onze"), "les onze");
    assert_eq!(read("vous oui"), "vous oui");
    assert_eq!(read("des yaourts"), "des yaourts");
    assert_eq!(read("des oh"), "des oh");
    assert_eq!(read("les yeux"), "les‿z yeux");
    assert_eq!(read("ils y vont"), "ils‿z y vont");
}

#[test]
fn the_user_decisions() {
    assert_eq!(read("c'est un ami"), "c'est‿t un‿n ami");
    assert_eq!(read("il est à Paris"), "il est‿t à Paris");
    assert_eq!(read("je suis ici"), "je suis‿z ici");
    assert_eq!(read("un bon ami"), "un bon ami");
    assert_eq!(read("les petits enfants"), "les petits‿z enfants");
    assert_eq!(read("chez elle"), "chez‿z elle");
    assert_eq!(read("sous un arbre"), "sous‿z un‿n arbre");
    assert_eq!(read("il est bien arrivé"), "il est bien arrivé");
    assert_eq!(read("trop aimable"), "trop aimable");
    assert_eq!(read("les autres enfants"), "les‿z autres‿z enfants");
    assert_eq!(read("ils ont eu"), "ils‿z ont eu");
    assert_eq!(read("pas encore"), "pas encore");
}

#[test]
fn elided_words_are_read_without_their_head() {
    assert_eq!(read("d'autres idées"), "d'autres‿z idées");
    assert_eq!(read("qu'on aime"), "qu'on‿n aime");
    assert_eq!(read("j'en ai"), "j'en‿n ai");
    assert_eq!(read("il n'est à personne"), "il n'est‿t à personne");
    // c'était 는 통째로 "안 이음", quelqu'un 은 un 이 아니다
    assert_eq!(read("c'était un homme"), "c'était un‿n homme");
    assert_eq!(read("quelqu'un a dit"), "quelqu'un a dit");
    // 굽은 아포스트로피도 같다
    assert_eq!(read("c\u{2019}est un ami"), "c\u{2019}est‿t un‿n ami");
}

#[test]
fn nothing_links_across_punctuation_or_a_line_break() {
    assert_eq!(read("nous, on aime"), "nous on‿n aime");
    assert_eq!(read("les\namis"), "les amis");
    assert_eq!(read("Les Amis"), "Les‿z Amis");
    assert_eq!(read("les - amis"), "les amis");
}

#[test]
fn after_a_hyphen_the_pronouns_y_and_en_always_link() {
    assert_eq!(tokens("est-il arrivé"), ["est-il", "arrivé"]);
    assert_eq!(read("est-il arrivé"), "est‿t-il arrivé");
    assert_eq!(read("ont-ils eu"), "ont‿t-ils‿z eu");
    assert_eq!(read("prend-elle"), "prend‿t-elle");
    assert_eq!(read("vas-y"), "vas‿z-y");
    assert_eq!(read("prends-en un"), "prends‿z-en‿n un");
    assert_eq!(read("a-t-il"), "a-t‿t-il");
    // 붙임표가 없으면 목록대로 (ont 은 안 이음), 붙임표 뒤라도 다른 낱말은 목록대로
    assert_eq!(read("ils ont eu"), "ils‿z ont eu");
    assert_eq!(read("dis-le"), "dis-le");
    assert_eq!(read("quelques-uns"), "quelques‿z-uns");
}

#[test]
fn fixed_expressions_link_as_a_whole() {
    assert_eq!(read("de temps en temps"), "de temps‿z en temps");
    assert_eq!(read("pas à pas"), "pas‿z à pas");
    assert_eq!(read("ce n'est pas à moi"), "ce n'est pas à moi");
    assert_eq!(read("de moins en moins"), "de moins‿z en moins");
    assert_eq!(read("mot à mot"), "mot‿t à mot");
    assert_eq!(read("peut-être"), "peut‿t-être");
    assert_eq!(read("il peut être ici"), "il peut être ici");
    assert_eq!(read("c'est-à-dire"), "c'est‿t-à-dire");
    assert_eq!(read("les États-Unis"), "les‿z États‿z-Unis");
    assert_eq!(read("dix-huit"), "dix‿z-huit");
    assert_eq!(read("bien entendu"), "bien‿n entendu");
    assert_eq!(read("il était une fois"), "il était‿t une fois");
    assert_eq!(read("comment allez-vous"), "comment‿t allez-vous");
    // 표현 가운데 구두점이 끼면 표현이 아니다
    assert_eq!(read("pas, à pas"), "pas à pas");
    // 비모음이 풀리는 낱말
    let u = units("bon appétit");
    assert!(u[0].link == Some("n") && u[0].denasal);
    let u = units("mon ami");
    assert!(u[0].link == Some("n") && !u[0].denasal);
}

#[test]
fn the_same_line_reads_the_same_every_time() {
    let line = "Je n'sais pas ce qui m'arrive ce soir";
    assert_eq!(read(line), "Je n'sais pas ce qui m'arrive ce soir");
    assert_eq!(read(line), read(line));
}
