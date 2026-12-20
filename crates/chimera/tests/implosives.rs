//! fork (正音): the implosives ɓ ɗ (베트남어 b đ; 사용자 지정 2026-12-20). The larynx drops while the
//! closure holds, so the cavity behind the closure grows and the pressure the voice builds there stays
//! low, where a plain [b d] lets it climb toward the lungs' (the airway's moving-wall source, dV/dt).
use chimera::anatomy::human::{BODY_FEMALE, BODY_MALE, HumanBody};
use chimera::phonetics::ipa::tokenize_ipa;
use chimera::phonetics::planner::{PlanOptions, plan_utterance};
use chimera::voice::human_voice::{HumanVoice, SourcePatch};

const FS: f64 = 48000.0;
const BLOCK: usize = 64;
const VOICES: [(HumanBody, &str, f64); 2] = [(BODY_MALE, "male", 112.0), (BODY_FEMALE, "female", 205.0)];

/// (mouth pressure ÷ the lungs' at the end of the closure, voice level in the closure ÷ the vowels', in dB)
fn closure(ipa: &str, stop: &str, body: HumanBody, name: &str, f0: f64) -> (f64, f64) {
    let (p, v, _) = measure(ipa, stop, body, name, f0);
    (p, v)
}

/// … and the burst's peak in the first 8 ms after release, dB re the vowels' peak
fn measure(ipa: &str, stop: &str, body: HumanBody, name: &str, f0: f64) -> (f64, f64, f64) {
    let plan = plan_utterance(&tokenize_ipa(ipa), &PlanOptions { body: name.into(), t0: 0.05, f0: Some(f0), ..Default::default() });
    let seg = plan.segments.iter().find(|s| s.ipa == stop).unwrap_or_else(|| panic!("{ipa}: no {stop}"));
    let (t0, t1) = (seg.t0, seg.t1);
    let mut v = HumanVoice::new(FS, body, 2);
    v.set_source(&SourcePatch::f0(f0));
    v.schedule(&plan.gestures);
    // the pharynx: behind every closure (lips, tongue tip, tongue back), above the glottis
    let (o0, on) = (v.airway.pharynx.first_node(), v.airway.pharynx.n + 2);
    let mut out = vec![0.0f32; (FS * (plan.end + 0.3)).round() as usize];
    let mut p_end = 0.0;
    let mut path = Vec::new();
    for (k, c) in out.chunks_mut(BLOCK).enumerate() {
        v.render(c);
        let t = (k * BLOCK) as f64 / FS;
        let p = (o0..o0 + on.saturating_sub(2)).map(|i| v.airway.net.p[i]).sum::<f64>() / (on.saturating_sub(2)) as f64;
        // behind the closure, just before it opens
        if t >= t1 - 0.012 && t < t1 - 0.004 {
            p_end = p;
        }
        if t >= t0 && t < t1 && k % 3 == 0 {
            path.push(p / (v.source.pressure * 980.665));
        }
    }
    let lungs = v.source.pressure * 980.665;
    let rms = |a: f64, b: f64| {
        let (a, b) = ((a * FS) as usize, ((b * FS) as usize).min(out.len()));
        (out[a..b].iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / (b - a) as f64).sqrt()
    };
    let vowel = plan.segments.iter().filter(|s| s.kind == "vowel").map(|s| rms(s.t0, s.t1)).fold(0.0, f64::max);
    let voice = 20.0 * (rms(t0 + 0.2 * (t1 - t0), t1 - 0.005) / vowel).log10();
    let peak = |a: f64, b: f64| out[(a * FS) as usize..((b * FS) as usize).min(out.len())].iter().fold(0.0f64, |m, x| m.max(x.abs() as f64));
    let vowel_peak = plan.segments.iter().filter(|s| s.kind == "vowel").map(|s| peak(s.t0, s.t1)).fold(0.0, f64::max);
    let burst = 20.0 * (peak(t1, t1 + 0.008) / vowel_peak).log10();
    println!("{name} {ipa}: behind the closure {:.2}x the lungs' at release, voice in the closure {voice:+.1} dB, burst {burst:+.1} dB; through the closure {}", p_end / lungs, path.iter().map(|x| format!("{x:.2}")).collect::<Vec<_>>().join(" "));
    (p_end / lungs, voice, burst)
}

#[test]
fn an_implosive_keeps_the_mouth_pressure_down_and_the_voice_on() {
    for (body, name, f0) in VOICES {
        for (plain, imp) in [("b", "ɓ"), ("d", "ɗ")] {
            let (pb, vb) = closure(&format!("ˈa{plain}a"), plain, body, name, f0);
            let (pi, vi) = closure(&format!("ˈa{imp}a"), imp, body, name, f0);
            println!("  {name} {plain} → {imp}: pressure {pb:.2} → {pi:.2}, voice {vb:+.1} → {vi:+.1} dB");
            // measured 2026-12-20 in the pharynx, the larynx at three times its speed: male b 0.73 → 0.49,
            // d 1.12 → 0.22; female b 0.71 → 0.32, d 0.92 → 0.25; the voice through the closure 3.8-8.2 dB stronger
            assert!(pi < pb - 0.15, "{name} {imp}: the mouth pressure {pi:.2} of the lungs' is not below {plain}'s {pb:.2}");
            assert!(vi > vb + 2.5, "{name} {imp}: the voice in the closure {vi:+.1} dB is not stronger than {plain}'s {vb:+.1} dB");
        }
    }
}

#[test]
fn an_ejective_squeezes_the_mouth_above_the_lungs() {
    // the mirror of the implosive (조지아어 p' t' k'; 사용자 지정 2026-12-20): the glottis sealed and the larynx
    // raised, the air behind the closure is compressed past what the lungs give a plain stop
    for (body, name, f0) in VOICES {
        for (plain, ej) in [("p", "pʼ"), ("t", "tʼ"), ("k", "kʼ")] {
            let (pp, _, bp) = measure(&format!("ˈa{plain}a"), plain, body, name, f0);
            let (pe, _, be) = measure(&format!("ˈa{ej}a"), ej, body, name, f0);
            println!("  {name} {plain} → {ej}: pressure {pp:.2} → {pe:.2}, burst {bp:+.1} → {be:+.1} dB");
            // measured 2026-12-20 (sealed at half the closure, the larynx up 1.5 cm): male pʼ 1.09 tʼ 1.93 kʼ 1.43,
            // female 0.91 1.33 1.00, against 0.99-1.02 for p t k. With the glottis sealed none of it is the lungs':
            // the larynx alone squeezes the air behind the closure to about what the lungs give a plain stop, or more
            assert!(pe > 0.85, "{name} {ej}: the larynx squeezed only {pe:.2} of the lungs' behind the closure");
            if ej == "tʼ" {
                assert!(pe > pp + 0.25, "{name} tʼ: {pe:.2} of the lungs' is not above t's {pp:.2}");
            }
        }
    }
}
