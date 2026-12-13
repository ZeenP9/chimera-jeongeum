//! Polish y with the sibilant's tongue tip held (正音 east slice on; the user, 2026-12-12): after
//! s z c dz the vowel is ɨˢ, after sz ż·rz cz dż ɨᶴ, elsewhere plain ɨ; and the held tip, not the
//! tongue back, is the tract's narrowest section (female ≈0.20 cm², male ≈0.24 cm²).
use chimera::anatomy::human::{ArticKey, BodyName, HumanArtic, NEUTRAL, BODY_FEMALE, BODY_MALE};
use chimera::phonetics::jeongeum::{set_marks, MARK_ARAE, MARK_I};
use chimera::phonetics::jeongeum_pl::JeongeumPolish;
use chimera::phonetics::planner::vowel_artic;
use chimera::phonetics::syllables::read_lyrics;
use chimera::voice::human_airway::HumanAirway;

fn nuclei(text: &str) -> Vec<String> {
    let pl = JeongeumPolish::for_lyrics(text, true);
    read_lyrics(text, &[&pl]).into_iter().map(|s| s.nucleus.ipa).filter(|v| v.starts_with('ɨ')).collect()
}

/// (narrowest section in front of the tongue back, narrowest behind it), lips left out
fn sections(ipa: &str, b: BodyName) -> (f64, f64) {
    let body = if b == BodyName::Male { BODY_MALE } else { BODY_FEMALE };
    let k = body.scale / 0.9;
    let mut h: HumanArtic = NEUTRAL;
    for (key, x) in vowel_artic(ipa, b.into()).unwrap().iter() {
        h.set(key, x);
    }
    let mut air = HumanAirway::new(96000.0, body);
    air.apply(&h, 0.0);
    let (ol, n) = (air.or_len, air.or_min.len());
    let (mut front, mut back) = (f64::INFINITY, f64::INFINITY);
    for (j, x) in air.or_min.iter().enumerate() {
        let d = ol - (j as f64 + 0.5) * ol / n as f64;
        if d < 0.35 * k {
            continue;
        }
        if d < 4.0 * k { front = front.min(*x) } else { back = back.min(*x) }
    }
    for x in &air.ph_min {
        back = back.min(*x);
    }
    let _ = ArticKey::TtY;
    (front, back)
}

#[test]
fn east_slice_holds_the_tip_after_sibilants_only() {
    set_marks(0);
    assert_eq!(nuclei("syn szyja być życie trzy"), ["ɨ", "ɨ", "ɨ", "ɨ", "ɨ"]);
    set_marks(MARK_I);
    // syn: s; szyja: ʃ; być: b (no tip); życie: ʒ; trzy: tʃ
    assert_eq!(nuclei("syn szyja być życie trzy"), ["ɨˢ", "ɨᶴ", "ɨ", "ɨᶴ", "ɨᶴ"]);
    set_marks(MARK_ARAE);
    for (b, want) in [(BodyName::Female, 0.20), (BodyName::Male, 0.24)] {
        for v in ["ɨˢ", "ɨᶴ"] {
            let (front, back) = sections(v, b);
            assert!((front - want).abs() < 0.015, "{b:?} {v}: tip {front:.3}, want {want}");
            assert!(front < back, "{b:?} {v}: tip {front:.3} not narrower than the tongue back {back:.3}");
        }
    }
    set_marks(0);
}

/// Polish p t k (and kie's [c], the affricates) keep the engine's own aspiration (the user, 2026-12-12):
/// with `aspirated: Some(false)` the release noise that tells the places apart was half as long, and
/// p t k and kie all sounded like [d].
#[test]
fn polish_voiceless_stops_keep_the_engines_aspiration() {
    // no set_marks here: the switch is one global, and the test above flips it
    let text = "kiedy tak, proszę cię, pan też czy";
    let pl = JeongeumPolish::for_lyrics(text, true);
    let syl = read_lyrics(text, &[&pl]);
    let stops: Vec<_> = syl.iter().flat_map(|s| s.onset.iter().chain(s.coda.iter())).filter(|x| matches!(x.ipa.as_str(), "p" | "t" | "k" | "c" | "ts" | "tʃ" | "tɕ")).collect();
    assert!(stops.len() >= 8, "{}", stops.len());
    for x in stops {
        assert_eq!((x.aspirated, x.vot), (None, None), "{}", x.ipa);
    }
}

/// With the east slice on, Polish p t k (pie's [pʲ], tie's t, kie's [c] too) take a 30 ms aspiration,
/// shorter than the engine's English one (the user, 2026-12-13); the affricates keep the engine's.
#[test]
fn east_slice_gives_polish_stops_a_short_aspiration() {
    set_marks(MARK_I);
    let text = "kiedy tak, pies, tie, proszę cię, czy";
    let pl = JeongeumPolish::for_lyrics(text, true);
    let syl = read_lyrics(text, &[&pl]);
    set_marks(0);
    let segs: Vec<_> = syl.iter().flat_map(|s| s.onset.iter().chain(s.coda.iter())).collect();
    let stops: Vec<_> = segs.iter().filter(|x| matches!(x.ipa.as_str(), "p" | "t" | "k" | "c")).collect();
    assert!(stops.len() >= 6, "{}", stops.len());
    for x in &stops {
        assert_eq!((x.aspirated, x.vot), (Some(true), Some(0.03)), "{}", x.ipa);
    }
    for x in segs.iter().filter(|x| matches!(x.ipa.as_str(), "ts" | "tʃ" | "tɕ")) {
        assert_eq!((x.aspirated, x.vot), (None, None), "{}", x.ipa);
    }
}
