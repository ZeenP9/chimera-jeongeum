//! 正音 키보드 (안드로이드 IME 의 WebView) 가 부르는 작은 wasm: 사전 싣기와 글 → 正音 만.
//! 키메라의 소리 합성은 부르지 않으므로 링커가 떼어 낸다.
//!
//! 쓰는 법 (JS): `p = jt_alloc(n)` 에 UTF-8 을 쓰고 `jt_load(kind, p, n)` 또는 `jt_convert(p, n, marks, region)`.
//! `jt_convert(p, n, marks, region)` 은 소리를 적은 글(UTF-8)의 길이를 돌려주고, 그 바이트는 `jt_out()` 에 있다.
//! marks: 네 조각 (1 동 ɨ, 2 서 ḥ, 4 북 ⊙, 8 남 ع), region: Tone 셀렉터 (1 北京 … 7 客家).
//! kind: 1 영어 CMU, 2 영어 Britfone, 3 프랑스어, 4 일본어, 5 북경어, 6 광동어, 7 민남어, 8 객가어,
//!       9 아랍어, 12·13·14 西南·中原·東北 독음 (guan-*), 22·23·24 그 성조 갈래 (han-*).
use chimera::phonetics::english::EnglishG2P;
use chimera::phonetics::jeongeum_text::convert;
use chimera::phonetics::mandarin::MandarinLexicon;
use std::cell::RefCell;

struct State {
    en: EnglishG2P,
    lex: MandarinLexicon,
    out: Vec<u8>,
}

thread_local! {
    static ST: RefCell<Option<State>> = const { RefCell::new(None) };
}

fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    ST.with(|s| {
        let mut s = s.borrow_mut();
        let st = s.get_or_insert_with(|| State { en: EnglishG2P::default(), lex: MandarinLexicon::new(), out: Vec::new() });
        f(st)
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn jt_alloc(n: usize) -> *mut u8 {
    let mut v = Vec::<u8>::with_capacity(n.max(1));
    let p = v.as_mut_ptr();
    std::mem::forget(v);
    p
}

/// # Safety
/// `p` came from `jt_alloc(n)`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jt_free(p: *mut u8, n: usize) {
    drop(unsafe { Vec::from_raw_parts(p, 0, n.max(1)) });
}

unsafe fn text<'a>(p: *const u8, n: usize) -> &'a str {
    std::str::from_utf8(unsafe { std::slice::from_raw_parts(p, n) }).unwrap_or("")
}

/// # Safety
/// `p..p+n` is UTF-8 written into memory from `jt_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jt_load(kind: u32, p: *const u8, n: usize) -> u32 {
    let t = unsafe { text(p, n) };
    with(|st| match kind {
        1 => st.en.load_dict(t),
        2 => st.en.load_british(t),
        3 => st.lex.french.load(t),
        4 => st.lex.japanese.load(t),
        5 => st.lex.load(t),
        6 => st.lex.cantonese.load(t),
        7 => st.lex.minnan.load(t),
        8 => st.lex.hakka.load(t),
        9 => st.lex.arabic.load(t),
        12..=14 => st.lex.guan.entry((kind - 10) as u8).or_default().load(t),
        22..=24 => st.lex.load_region((kind - 20) as u8, t),
        _ => {}
    });
    1
}

/// # Safety
/// `p..p+n` is UTF-8 written into memory from `jt_alloc`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn jt_convert(p: *const u8, n: usize, marks: u32, region: u32) -> usize {
    let t = unsafe { text(p, n) };
    with(|st| {
        st.out = convert(t, &st.en, &st.lex, marks as u8, region as u8).into_bytes();
        st.out.len()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn jt_out() -> *const u8 {
    with(|st| st.out.as_ptr())
}
