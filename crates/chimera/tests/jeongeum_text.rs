//! 正音 키보드의 글 → 글 변환 (jeongeum_text.rs): 입력창 글의 소리를 적은 글. 키보드가 원문 뒤에 붙인다.
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::jeongeum_text::convert;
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
        zh.load(&data("mandarin.txt.gz"));
        zh.french.load(&data("french.txt.gz"));
        zh.japanese.load(&data("japanese.txt.gz"));
        zh.arabic.load(&data("arabic.txt.gz"));
        zh.cantonese.load(&data("cantonese.txt.gz"));
        zh.minnan.load(&data("minnan.txt.gz"));
        zh.hakka.load(&data("hakka.txt.gz"));
        for (r, n) in [(2, "xinan"), (3, "zhongyuan"), (4, "dongbei")] {
            zh.guan.entry(r).or_default().load(&data(&format!("guan-{n}.txt.gz")));
            zh.load_region(r, &data(&format!("han-{n}.txt.gz")));
        }
        (en, zh)
    })
}

const N: u8 = 4; // 북 ⊙
const E: u8 = 1; // 동 ɨ
const W: u8 = 2; // 서 ḥ
const S: u8 = 8; // 남 ع

fn conv(text: &str, marks: u8, region: u8) -> String {
    let (en, zh) = dicts();
    convert(text, en, zh, marks, region)
}

// 2026-12-18 의 읽기 (정키 처리기 그대로, DECISIONS_keyboard_2026-12-18.md 의 층). 읽기 규칙을 일부러 바꿀 때만 고친다.
// (글, 네 조각, Tone 셀렉터, 소리를 적은 글)
const CASES: &[(&str, u8, u8, &str)] = &[
    ("hat", N, 1, "ᄒᆞᅢᇀ"),
    ("hat", 0, 1, "/hæt/"),
    ("I love you, my friend.", N, 1, "아이 러ㅸ 유, 마이 ᅗᅳᄛᅦᆫ드."),
    ("I love you, my friend.", 0, 1, "/aɪ lʌv ju/, /maɪ fɹɛnd/."),
    ("Bonjour, ça va?", N | E | W, 1, "보ᇰᅀᅲᇶ, 싸 ᄫᅡ?"),
    ("Bonjour, ça va?", E | W, 1, "/bɔ̃ʒuʁ/, /sa va/?"),
    // 프랑스어 리에종: 띄어 쓴 낱말들을 한 번에 읽는다 (낱말마다 읽으면 les amis 가 레 아미 였다)
    ("les amis", N | E | W, 1, "레 ᅀᅡ미"),
    ("les amis", E | W, 1, "/le zami/"),
    ("C'est un ami", N | E | W, 1, "쌔 ᄄᆟᇰ 나미"),
    ("les enfants, ils ont", E | W, 1, "/le zɑ̃fɑ̃/, /il zɔ̃/"),
    ("les héros", E | W, 1, "/le eʁo/"),
    // 정키는 폴란드어 홀로 선 w z 를 뒤 낱말의 첫소리로 읽는다: 그 낱말 하나로 적는다
    ("Raz wyżej w dur", N, 1, "ᄛᅡ스 ᄫᆜᅀᅨᇫ이 ㅸ두ᄛᅳ"),
    // 홀로 선 w 뒤 낱말이 w 로 시작해도 (w 를 그 낱말의 첫 글자로 맞추다 막혀 줄 전체를 낱말마다 읽었고 w 가 남았다)
    ("pracuje w szpitalu w Warszawie.", N | E, 1, "프ᄛᅡ추예 ㆄ싀피탈루 ㅸᄫᅡᄛᅳ샤ᇫᄫᅵ에."),
    ("z zamku", N | E, 1, "ᅀᅳᅀᅡᆷ쿠"),
    // 폴란드어 ɨˢ ɨᶴ (소리 합성의 혀끝 표시) 는 IPA 로 ɨ
    ("Pan cieszył się", 0, 1, "/pan tɕɛʃɨw ɕɛ/"),
    ("Bonjour, ça va?", N, 1, "븐ᅀᅲ어ᇫ, ᅙᆞ ᄫᆞᅢ?"),
    ("Dzień dobry", N, 1, "졘ᇹ ᄃᆟ브ᄛᆜ"),
    ("Dzień dobry", 0, 1, "/dʑɛɲ dɔbɾɨ/"),
    ("dobry", N | E, 1, "ᄃᆟ브ᄛᆜ"),
    ("Merhaba, nasılsın?", N, 1, "매ퟝ하바, 나쓸쓴?"),
    ("sahne bir", N, 1, "ᄊᆞᅢㄴ 버"),
    ("Merhaba, nasılsın?", 0, 1, "/ˈmeɾhaba/, /ˈnasɯɫsɯn/?"),
    ("Şu sahne bir", N, 1, "슈 쌓네 비ퟝ"),
    ("你好，世界", N, 1, "니ᅌᅵᄒힹ오，싀졔"),
    ("你好，世界", 0, 1, "nǐ hǎo，shì jiè"),
    // 앞에 자음이 없는 북경어 ou·o 와 3성 bo po mo fo 의 둘째 블록은 초성 ㅇ (사용자 지정 2027-01-02); 영어 th 뒤의 초성 없는 덩이는 그대로
    ("歐洲", N, 1, "\u{110B}\u{119F}우져우"),
    ("偶像", N, 1, "\u{110B}\u{D7BA}우샹"),
    ("海鷗", N, 4, "\u{1112}\u{D7B9}이\u{110B}\u{119F}우"),
    ("歐洲", 0, 1, "ōu zhōu"),
    ("哦", N, 1, "\u{110B}\u{119F}\u{114C}\u{1165}"),
    ("跛", N, 1, "\u{1108}\u{119F}\u{110B}\u{D7BA}"),
    ("thoughts", N, 1, "트\u{11EB}\u{115F}\u{119F}\u{11BE}"),
    ("你好", N, 5, "ᄂힻᅌᅵᄒᆟᅌᅮ"),
    ("你好", 0, 5, "nei5 hou2"),
    ("你好", N, 6, "li2 ho2"), // 閩 은 북쪽 켬이어도 사전 표기 (사용자 지정 2026-12-20)
    ("你好", 0, 6, "li2 ho2"),
    ("你好", 0, 7, "你(ni) 好(hau)"),
    ("你好", N, 4, "니ᅌᅵᄒힹ오"),
    ("你好", 0, 4, "nǐ hǎo"),
    ("東京に行きます", N, 1, "토오꾜오니이끼마ᄉᆕ"),
    // 로마자 층은 정키 화면의 칸 그대로: 한자 낱말은 옆에 적는 읽기(tōkyō), 가나는 긴소리 둘째 박·촉음의 칸도
    // (전에는 tokyoniikimasu · kohi · fute: 끄는 음 칸을 버렸다)
    ("東京に行きます", 0, 1, "tōkyōniikimasu"),
    ("コーヒーを一杯ください", 0, 1, "koohiioippaikudasai"),
    ("雨が降っている", 0, 1, "amegafutteiru"),
    ("雨が降っている", N, 1, "아메ᄀힹᄒᆕᇹ테이ᄅᆕ"),
    // 청음 (사용자 지정 2026-12-26): 어두와 종성 ㆆ 뒤는 ㅋㅌㅍㅊ, 그 밖의 어중은 ㄲㄸㅃㅉ. 한자도 正音 으로 보이니
    // 새 낱말 (私の|心) 과 합성어 뒷부분 (繰り返す, お金, 足首) 이 글자로 갈린다
    ("くらきより くらき道にぞ いりぬべき", N, 1, "ᄏᆕ라끼요리 ᄏᆕ라끼미찌니ᅀᅩ 이리ᄂᆕ베끼"),
    ("はるかに照らせ 山のはの月", N, 1, "하ᄅᆕ까니테라세 야마노하노츻끼"),
    ("二日 切手 桜 私と", N, 1, "ᄒᆕ츻까 키ᇹ테 사ᄁᆕ라 와따ᄉᆜ또"),
    ("私の心", N, 1, "와따ᄉᆜ노코꼬로"),
    ("繰り返す 今日のお金", N, 1, "ᄏᆕ리까에ᄉᆕ 쿄오노오까네"),
    ("足首の", N, 1, "아ᄉᆜᄁᆕ비노"),
    // つっ 는 츻ᇹ 이 아니라 츻, 겹쳐 쓴 っ 는 ㆆ 하나 (사용자 지정 2027-01-01)
    ("釣った つた 釣って つて", N, 1, "츻타 츻따 츻테 츻떼"),
    ("ブゥッッッ", N, 1, "ᄇᆕᄋᆕᇹ"),
    // っ 가 한자 사이에 든 동사는 통째로 읽는다 (突っ込ん 은 토ᇹᇹ콚, 引っ張る 는 引(?) 였다)
    ("突っ込んで 突っ張る 突っ立って 突っ走れ", N, 1, "츻콘ᄃힻ 츻파ᄅᆕ 츻타ᇹ테 츻파ᄉᆜ레"),
    ("引っ張って 酔っ払った", N, 1, "히ᇹ파ᇹ테 요ᇹ파라ᇹ타"),
    ("भारत", N | W, 1, "ᄇᆣ러뜨"),
    ("भारत", W, 1, "bhārata"),
    ("भारत", 0, 1, "bhārata"),
    ("नमस्ते", N, 1, "너멋떼"),
    ("حبيبي", N, 1, "ᄒퟅᇹ비이비"),
    ("حبيبي", N | S, 1, "ᄒퟅᇹ비이비이"),
    ("حبيبي", 0, 1, "ḥabībī"),
    ("حبيبي", S, 1, "ḥabībī"),
    ("Bonjour حبيبي", N | E | W | S, 1, "보ᇰᅀᅲᇶ ᄒퟅᇹ비이비이"),
    ("aap kaise ho भारत", W, 1, "aap kaise ho bhārata"),
    ("hat", W | S, 1, "hat"),
    ("habibi حبيبي", S, 1, "habibi ḥabībī"),
    ("안녕 hat 123", N, 1, "안녕 ᄒᆞᅢᇀ 123"),
    // 영어 낱말 끝 z: 모음·유성음 앞은 ᅀᅳ, 구절 끝·쉼표 앞·무성음(과 th) 앞은 터키어의 z 낱글자 ᅀᅠ (사용자 지정 2026-12-19)
    ("is it", N, 1, "ᅙᅵᅀᅳ ᅙᅵᇀ"),
    ("it is.", N, 1, "ᅙᅵᇀ ᅙᅵᅀᅠ."),
    ("is that", N, 1, "ᅙᅵᅀᅠ 드ᇫᅟᅢᇀ"),
    ("was quite", N, 1, "워ᅀᅠ 크와잍"),
    ("was a dog, days go", N, 1, "워ᅀᅳ ᅙᆞ ᄃᆟ그, 데이ᅀᅳ 고"),
    ("themselves", N, 1, "드ᇫᅟힺᆷ셀ㅸᅀᅠ"),
    ("kız ve oğlan", N, 1, "크ᅀᅠ ᄫᅦ 오ㆁ란"),
    // 베트남어 (정키 jeongeum_vi.rs 그대로, 사용자 지정 2026-12-20): 베트남 글자가 있으면 자동 인식, 성조는 안 적음.
    // 북쪽 켬 = 正音 (README_vietnamese_jeongeum.md 의 실행 예), 북쪽 끔 = 철자 그대로
    ("Em mới là người yêu anh", N, 1, "엠 ᄆힺ이 랑 으ᄋힺ이 ᅙᅲ 아ᅙᅵ"),
    ("Ta ngồi bên nhau, là người", N, 1, "땅 오이 `벤 냐우, 랑 으ᄋힺ이"),
    ("Trong lòng em giờ đây từng cảm xúc bất thường", N, 1, "츠ᅌᆟᆼ ᄅᆟᆼ 엠 ᅀᅧ `데이 뜽 깜 쑥 `벝 트ᄋힺᆼ"),
    ("cạnh tay khóc", N, 1, "\u{1101}\u{1161}\u{11AB}\u{11F9} 때이 ᅘᆟᆨ"), // 깐ᇹ: nh 받침은 자모로 (정키 그대로)
    ("Em mới là người yêu anh", 0, 1, "Em mới là người yêu anh"),
    // 베트남어 글에 섞인 영어는 쓴 그대로 (사용자 지정 2026-12-20, README 의 앱용 to_jeongeum 처럼)
    ("cạnh tay khóc But I just can't say, oh", N, 1, "\u{1101}\u{1161}\u{11AB}\u{11F9} 때이 ᅘᆟᆨ But I just can't say, oh"),
    ("cạnh tay khóc But I just can't say, oh", 0, 1, "cạnh tay khóc But I just can't say, oh"),
    // 헝가리어 (정키 main 3a4d361 의 jeongeum_hu.rs 그대로, 사용자 지정 2026-12-20): ő ű, 또는 한 낱말 안의 á é í ö ú ü +
    // 겹글자 (sz cs gy …) 가 있으면 글 전체의 로마자를 헝가리어로. 북쪽 켬 = 正音, 끔 = IPA (긴 소리 ː)
    ("fogy az idő", N, 1, "ᅗᅩ기 ᄋᆟ ᅀᅵᇹᄃᆚː"),
    ("Köszönöm szépen", N, 1, "ᄁᆚᄊᆚᄂᆚᆷ 쎄팬"),
    ("Jó reggelt, szép napot!", N, 1, "요ː ᄛᅢᆨ갤ㅌ, 쎄프 ᄂᆟ뽙!"),
    ("Jó reggelt, szép napot!", 0, 1, "/joː ɾɛggɛlt/, /seːp nɒpot/!"),
    // 글 전체로 가린다: 한글로 떨어진 napot 도 헝가리어 (조각마다 가리면 영어 네이ᄈᆟᇀ 였다)
    ("szép 날 napot", N, 1, "쎞 날 ᄂᆟ뽙"),
    // 줄 맨 앞 국기 = 그 줄은 그 말로 (사용자 지정 2026-12-20). 국기는 남는다. 국기 없으면 글자로 가린다 (tay 테이)
    ("tay", N, 1, "테이"),
    ("🇻🇳 tay", N, 1, "🇻🇳 때이"),
    ("🇻🇳 tay", 0, 1, "🇻🇳 tay"),
    ("🇭🇺 csak már", N, 1, "🇭🇺 쳐크 마ᄛᅠ"),
    ("🇭🇺 csak már", 0, 1, "🇭🇺 /tʃɒk maːɾ/"),
    ("🇵🇱 prosze dziekuje", N, 1, "🇵🇱 \u{d504}\u{111b}\u{119f}\u{1109}\u{1168}\u{11eb} 졔쿠예"),
    ("🇹🇷 su sahne bir", N, 1, "🇹🇷 쑤 쌓네 \u{1107}\u{1175}\u{d7dd}"),
    ("🇫🇷 les amis", N, 1, "🇫🇷 레 ᅀᅡ미"),
    ("🇫🇷 les amis", 0, 1, "🇫🇷 /le zami/"),
    // 프랑스어 새 표기 (정키 fb63d12, 사용자 지정 2026-12-22; HANDOFF_french_jeongeum_2026-12-22.md 1~3절): 무성 자음 뒤 r 은
    // 받침 ㅎ + 초성 ㅎ, 무성 자음 + r + w 는 ㆅ + w계 한 블록 (r 한 번만), 낱말 끝 z 는 작은 스 ᅀᅠ, 리에종으로 이어진
    // 낱말의 자음 + j 는 한 블록. 여기서는 실제 사전으로 본다 (정키 tests/french.rs 는 시험 사전)
    ("prix prie près trou", N | E | W, 1, "픟히 픟히 픟해 틓후"),
    ("prune, creux, train, être", N | E | W, 1, "픟ᄒᆛᆫ, 킇ᄒᆚ, 틓하ᇰ, 애틀흐"),
    ("écrire fruit", N | E | W, 1, "에킇리ᇶ ᅗᅳᇂᄒᆔ"),
    ("croissant, trois, proie, froid, croire", N | E | W, 1, "크ᅘᅪᄊힺᇰ, 트ᅘᅪ, 프ᅘᅪ, ᅗᅳᇂ화, 크ᅘᅪᇶ"),
    ("gratuit droit Paris mari", N | E | W, 1, "긓라ᄐᆔ 듷와 빻리 맣리"),
    // 같은 날 저녁 사용자가 다시 정한 것 (정키 main fb63d12 와 다르다): 초성 ㅎ 은 낱말 첫머리의 pr tr cr fr 만, 낱말 안과 유성
    // 자음 뒤는 받침 ㅎ + 초성 ㄹ. fr + 비모음은 ㄹ (France). r + [wa] 는 p t k 뒤만 ㆅ 한 블록, f 뒤는 받침 ㅎ + 화, 유성 자음 뒤는
    // 받침 ㅎ + 와 (droit 듷와)
    ("écrire, être, après", N | E | W, 1, "에킇리ᇶ, 애틀흐, 아픟래"),
    ("très bien, c'est très", N | E | W, 1, "틓해 비야ᇰ, 쌔 틓해"),
    ("Je voudrais, grand bras", N | E | W, 1, "ᅀᅴ ᄫᅮ듷래, 긓ᄅힺᇰ 븧라"),
    ("France, français, front", N | E | W, 1, "ᅗᅳᇂᄅힺᇰ스, ᅗᅳᇂᄅힺᇰ쌔, ᅗᅳᇂ로ᇰ"),
    ("frère, offrir, train", N | E | W, 1, "ᅗᅳᇂ해ᇶ, ᄋᆟᅗᅳᇂ리ᇶ, 틓하ᇰ"),
    ("bruit, truite, détruit", N | E | W, 1, "븧ᄅᆔ, 틓ᄒᆔᇀ, 데틀ᄒᆔ"),
    ("endroit étroit terroir", N | E | W, 1, "ᄋힺᇰ듷와 에트ᅘᅪ 땧롸ᇶ"),
    ("broie, effroi", N | E | W, 1, "븧와, 에ᅗᅳᇂ화"),
    ("rien, roi, sur", N | E | W, 1, "ㅎ리야ᇰ, ㅎ롸, ᄊᆛᇶ"),
    ("amoureuse", N | E | W, 1, "아뭏ᄅᆚᅀᅠ"),
    ("premier, bien", N | E | W, 1, "픟희미예, 비야ᇰ"),
    ("les étoiles", N | E | W, 1, "레 ᅀᅦ트왈"),
    // 낱말 끝 z 가 리에종으로 뒤 낱말에 넘어가면 낱말 끝이 아니다. 문장부호 앞은 낱말 끝
    ("douze, douze amis", N | E | W, 1, "두ᅀᅠ, 두 ᅀᅡ미"),
    ("la chose.", N | E | W, 1, "라 쇼ᅀᅠ."),
    // 낱말 끝 v 는 받침 ᇦ 이 아니라 낱자 ㅸ (사용자 지정 2026-12-22: 「래ᇦ 보다는 '래ㅸ'가 나을꺼 같아」). 낱말 안의 받침은
    // 그대로, 리에종으로 넘어간 v 는 뒤 낱말의 첫소리
    ("arrive, neuve, élève", N | E | W, 1, "앟리ㅸ, ᄂᆈㅸ, 엘래ㅸ"),
    ("livre souvenir", N | E | W, 1, "리ᄫᅳᆯ흐 쑤ᇦ니ᇶ"),
    // 사용자 지정 2026-12-25. 낱말 끝 -re 는 [ʀ] 의 표기 ㄹㅎ 로 (틀흐): 철자가 -re 면 사전의 끝 schwa 와 상관없이, -res -rent 는
    // 사전에 schwa 가 없을 때만 (있으면 받침 ㅎ + 릐). 자음 + r 이 아닌 -re (genre terre) 는 그대로
    ("livre, mètre, mètres, ombre, nombre", N | E | W, 1, "리ᄫᅳᆯ흐, 매틀흐, 매틀흐, 오ᇰ블흐, 노ᇰ블흐"),
    ("prendre, vendre, notre, montrent", N | E | W, 1, "픟ᄒힺᇰ들흐, ᄫힺᇰ들흐, ᄂᆟ틀흐, 모ᇰ틓릐"),
    ("livres, autres", N | E | W, 1, "리ᄫᅳᇂ릐, 오틓릐"),
    ("ministre, arbre, genre, terre", N | E | W, 1, "미니스틀흐, 아ᇶ블흐, ᅀᅧᇰ흐, 때ᇶ"),
    // 모음으로 시작하는 뒤 낱말이 오면 흐 + 모음 = 한 블록이고 붙여 적는다. notre 의 끝은 모음이 아니라 뒤 r 을 붙이지 않는다
    ("quatre amis", N | E | W, 1, "까틀하미"),
    ("entre eux", N | E | W, 1, "ᄋힺᇰ틀ᄒᆚ"),
    ("livre ouvert", N | E | W, 1, "리ᄫᅳᆯ후ᄫᅢᇶ"),
    ("quatre oiseaux", N | E | W, 1, "까틀화ᅀᅩ"),
    ("ministre en, arbre immense", N | E | W, 1, "미니스틀ᄒힺᇰ, 아ᇶ블히ᄆힺᇰ스"),
    ("entre une amie", N | E | W, 1, "ᄋힺᇰ틀ᄒᆛ 나미"),
    ("notre rêve", N | E | W, 1, "ᄂᆟ틀흐 ㅎ래ㅸ"),
    // spr- str- scr- 는 정키처럼 ㄹ, 낱말 안 tr + [ɥi] 는 틀ᄒᆔ, ch j + [i] 는 ᆜ, 낱말 끝 gn 은 ᄂퟃ
    ("stress, sprint, scrupule", N | E | W, 1, "스틓랫, 스픟린트, 스킇ᄅᆛᄈᆛᆯ"),
    ("construire, truite", N | E | W, 1, "꼬ᇰ스틀ᄒᆔᇶ, 틓ᄒᆔᇀ"),
    ("trouait", N | E | W, 1, "트ᅘᅫ"),
    ("agile, asile, bougie, fusil, chic, fille", N | E | W, 1, "아ᅀᆜᆯ, 아ᅀᅵᆯ, 부ᅀᆜ, ᅗᆛᅀᅵ, ᄉᆜᆿ, ᅗᆜ"),
    ("cogne, connu, gagner", N | E | W, 1, "ᄁᆟᄂퟃ, ᄁᆟᄂᆛ, 가녜"),
    // 사전이 복수에만 적은 끝소리 (bancs [bɑ̃k], laits [lɛt]) 는 사전의 잘못이라 단수와 같이 적는다. 다른 -s 낱말 (parcs) 은 그대로
    ("banc, bancs, blancs, tabacs, fusils", N | E | W, 1, "ᄇힺᇰ, ᄇힺᇰ, 블ᄅힺᇰ, 따바, ᅗᆛᅀᅵ"),
    ("lait, laits, culs, portraits, bourgs, parcs, reconnaissables", N | E | W, 1, "래, 래, ᄁᆛ, ᄈᆟᇶ틓래, 부ᇶ, 빠ᇶ크, ㅎ릐ᄁᆟ내쌉르"),
    ("lait et", N | E | W, 1, "래 에"),
    // [c] [ɟ] 는 자음표의 끼 기 + 모음 한 블록. 사전이 [k] 로 남긴 앞모음 앞 (Lucain, dominicain) 과 앞 낱말의 k 가 넘어온 자리도 같다
    ("raquette, hoquet, quelle, qu'elle, question, requête", N | E | W, 1, "ㅎ라꺹, ᄋᆟ꺠, 꺨, 꺨, 꺠스쵸ᇰ, ㅎ릐꺹"),
    ("quai, qui, quinzaine, africain, Lucain, qu'est", N | E | W, 1, "꼐, 끼, 꺄ᇰᅀᅢᆫ, 아ᅗᅳᇂ리꺄ᇰ, ᄅᆛ꺄ᇰ, 꺠"),
    // 낱말로 정한 것 (2026-12-25 10:24)
    ("quinze, quinze jours, quinze ans", N | E | W, 1, "꺄ᇰᅀᅳ, 꺄ᇰᅀᅳ ᅀᅲᇶ, 꺄ᇰ ᅀힺᇰ"),
    ("dominicain, dominicains, dominicaine, dominicaines", N | E | W, 1, "ᄃᆟ미ᄂᆜ꺄ᇰ, ᄃᆟ미ᄂᆜ꺄ᇰ, ᄃᆟ미ᄂᆜ꺤, ᄃᆟ미ᄂᆜ꺤"),
    ("guerre, gai, guide, garçon, bouquet, bouquets", N | E | W, 1, "걔ᇶ, 걔, 긷, 가ᇶ쏘ᇰ, 부꺠, 부꺠"),
    ("avec elle", N | E | W, 1, "아ᄫᅢ꺨"),
    ("avec amour, avec un, sac et, les amis", N | E | W, 1, "아ᄫᅢ 까무ᇶ, 아ᄫᅢ ᄁᆟᇰ, 싸꼐, 레 ᅀᅡ미"),
    ("qu'un, aucun, cœur, carte, cou, que", N | E | W, 1, "ᄁᆟᇰ, 오ᄁᆟᇰ, ᄁᆈᇶ, 까ᇶ트, 꾸, 끠"),
    // que 는 t d 로 시작하는 낱말 앞에서만 ᄁᆜ
    ("que tu, que des, que je, que", N | E | W, 1, "ᄁᆜ ᄄᆛ, ᄁᆜ 데, 끠 ᅀᅴ, 끠"),
    ("rêve encore", N | E | W, 1, "ㅎ래 ᄫힺᇰᄁᆟᇶ"),
    // 낱말 경계나 리에종으로 모음 사이에 온 r 은 띄어 쓰지 않고 붙여 적는다 (같은 문서 4절: 정키 화면은 아직 띄어 쓰고,
    // 키보드의 글에서만 붙인다). 비모음도 모음이다 (낱말 안의 Henri ᄋힺᇰㅎ리 와 같은 꼴)
    ("le rêve", N | E | W, 1, "릐ㅎ래ㅸ"),
    ("Le Rêve", N | E | W, 1, "릐ㅎ래ㅸ"),
    ("la rose", N | E | W, 1, "라ㅎ로ᅀᅠ"),
    ("le roi", N | E | W, 1, "릐ㅎ롸"),
    ("premier amour", N | E | W, 1, "픟희먜ㅎ라무ᇶ"),
    ("leur ami", N | E | W, 1, "ᄅᆈㅎ라미"),
    ("mon rêve, Henri", N | E | W, 1, "모ᇰㅎ래ㅸ, ᄋힺᇰㅎ리"),
    ("la rue de Rivoli", N | E | W, 1, "라ㅎᄅᆛ 듸ㅎ리ᄫᆟᆯ리"),
    ("le  rêve", N | E | W, 1, "릐ㅎ래ㅸ"),
    ("🇫🇷 le rêve", N, 1, "🇫🇷 릐ㅎ래ㅸ"),
    // 자음 뒤, 문장부호·따옴표·줄바꿈 뒤, 글 첫머리의 r 은 그대로 띄어 쓴다
    ("pour rien", N | E | W, 1, "뿌ᇶ ㅎ리야ᇰ"),
    ("une rose rouge", N | E | W, 1, "ᄋᆛᆫ ㅎ로ᅀᅠ ㅎ루ᅀᅴ"),
    ("le, rêve", N | E | W, 1, "릐, ㅎ래ㅸ"),
    ("la \"rose\"", N | E | W, 1, "라 \"ㅎ로ᅀᅠ\""),
    ("le\nrêve", N | E | W, 1, "릐\nㅎ래ㅸ"),
    ("le rêve, la rose.\nà Rome", N | E | W, 1, "릐ㅎ래ㅸ, 라ㅎ로ᅀᅠ.\n아ㅎᄅᆟᆷ"),
    // r 이 아닌 리에종 (레 ᅀᅡ미) 과 북쪽 끔의 IPA 는 띄어쓰기 그대로
    ("le rêve", E | W, 1, "/lə ʁɛv/"),
    ("premier amour", E | W, 1, "/pʁəmjɛ ʁamuʁ/"),
    // 영어 (프랑스어가 아닌 로마자 글) 는 그대로
    ("the rose", N, 1, "ᄃힺᇫ ᄛᅩᄋᆗᅀᅠ"),
    ("東京", N, 1, "또옹지잉"),
    ("🇯🇵 東京", N, 1, "🇯🇵 토오꾜오"),
    ("🇯🇵 東京", 0, 1, "🇯🇵 tōkyō"),
    ("🇨🇳 東京", N, 1, "🇨🇳 또옹지잉"),
    ("🇹🇼 東京", 0, 1, "🇹🇼 tong1 king1"),
    // 閩 은 正音 이 없어 북쪽 켬이어도 사전 표기 (사용자 지정 2026-12-20; 전에는 아무것도 안 붙었다)
    ("🇹🇼 東京", N, 1, "🇹🇼 tong1 king1"),
    ("🇹🇼 你好", N, 1, "🇹🇼 li2 ho2"),
    ("🇺🇸 water", N, 1, "🇺🇸 워\u{1105}\u{1165}\u{11eb}"),
    ("🇬🇧 water", 0, 1, "🇬🇧 /ˈwɔtə/"),
    ("🇮🇳 भारत", N, 1, "🇮🇳 ᄇᆣ러뜨"),
    // 국기는 그 줄만: 국기 없는 줄은 지금처럼
    ("hat\n🇻🇳 tay\nkert szép", N, 1, "ᄒᆞᅢᇀ\n🇻🇳 때이\n캐ᄛᅠ트 쎞"),
    // 아직 지원하지 않는 국기·깃발, 짝 없는 국기 글자, 줄 끝의 국기는 없는 것과 같다 (오류 없이)
    ("🇬🇷 hat", N, 1, "🇬🇷 ᄒᆞᅢᇀ"),
    ("🇳🇱 hat", N, 1, "🇳🇱 ᄒᆞᅢᇀ"),
    ("🏴\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F} hat", N, 1, "🏴\u{E0067}\u{E0062}\u{E0065}\u{E006E}\u{E0067}\u{E007F} ᄒᆞᅢᇀ"),
    ("🇰 hat", N, 1, "🇰 ᄒᆞᅢᇀ"),
    ("tay 🇻🇳", N, 1, "테이 🇻🇳"),
    ("🇻🇳", N, 1, "🇻🇳"),
];

#[test]
fn keyboard_readings() {
    let mut bad = Vec::new();
    for &(t, m, r, want) in CASES {
        let got = conv(t, m, r);
        if got != want {
            bad.push(format!("{t} [{m} {r}]: {got} (기대 {want})"));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// 바꿀 것이 없으면 원문 그대로 (키보드는 그때 아무것도 붙이지 않는다)
#[test]
fn nothing_to_read_stays() {
    for t in ["안녕하세요", "123, ㅎㅎ", ""] {
        assert_eq!(conv(t, N, 1), t);
    }
}

