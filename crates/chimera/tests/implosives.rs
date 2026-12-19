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
    let plan = plan_utterance(&tokenize_ipa(ipa), &PlanOptions { body: name.into(), t0: 0.05, f0: Some(f0), ..Default::default() });
    let seg = plan.segments.iter().find(|s| s.ipa == stop).unwrap_or_else(|| panic!("{ipa}: no {stop}"));
    let (t0, t1) = (seg.t0, seg.t1);
    let mut v = HumanVoice::new(FS, body, 2);
    v.set_source(&SourcePatch::f0(f0));
    v.schedule(&plan.gestures);
    let (o0, on) = (v.airway.oral.first_node(), v.airway.oral.n);
    let mut out = vec![0.0f32; (FS * (plan.end + 0.3)).round() as usize];
    let mut p_end = 0.0;
    for (k, c) in out.chunks_mut(BLOCK).enumerate() {
        v.render(c);
        let t = (k * BLOCK) as f64 / FS;
        // the mouth behind the closure, just before it opens
        if t >= t1 - 0.012 && t < t1 - 0.004 {
            p_end = (o0..o0 + on.saturating_sub(2)).map(|i| v.airway.net.p[i]).sum::<f64>() / (on.saturating_sub(2)) as f64;
        }
    }
    let lungs = v.source.pressure * 980.665;
    let rms = |a: f64, b: f64| {
        let (a, b) = ((a * FS) as usize, ((b * FS) as usize).min(out.len()));
        (out[a..b].iter().map(|x| (*x as f64).powi(2)).sum::<f64>() / (b - a) as f64).sqrt()
    };
    let vowel = plan.segments.iter().filter(|s| s.kind == "vowel").map(|s| rms(s.t0, s.t1)).fold(0.0, f64::max);
    let voice = 20.0 * (rms(t0 + 0.2 * (t1 - t0), t1 - 0.005) / vowel).log10();
    println!("{name} {ipa}: mouth {:.2}x the lungs' at release, voice in the closure {voice:+.1} dB", p_end / lungs);
    (p_end / lungs, voice)
}

#[test]
fn an_implosive_keeps_the_mouth_pressure_down_and_the_voice_on() {
    for (body, name, f0) in VOICES {
        for (plain, imp) in [("b", "ɓ"), ("d", "ɗ")] {
            let (pb, vb) = closure(&format!("ˈa{plain}a"), plain, body, name, f0);
            let (pi, vi) = closure(&format!("ˈa{imp}a"), imp, body, name, f0);
            println!("  {name} {plain} → {imp}: pressure {pb:.2} → {pi:.2}, voice {vb:+.1} → {vi:+.1} dB");
            // measured 2026-12-20: male b 0.73 → 0.51, d 0.77 → 0.46; female b 0.71 → 0.38, d 0.66 → 0.42;
            // the voice through the closure 3.4-6.9 dB stronger
            assert!(pi < pb - 0.15, "{name} {imp}: the mouth pressure {pi:.2} of the lungs' is not below {plain}'s {pb:.2}");
            assert!(vi > vb + 2.5, "{name} {imp}: the voice in the closure {vi:+.1} dB is not stronger than {plain}'s {vb:+.1} dB");
        }
    }
}
