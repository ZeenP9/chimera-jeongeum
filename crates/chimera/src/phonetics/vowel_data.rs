//! Reference vowel formants (Hz) used to calibrate articulatory vowel targets.
//!
//! Fork (正音, 사용자 지정 2026-11-23): the female body is J. Beck's; the male and child bodies are
//! left as they were (upstream's values: Hillenbrand, Getty, Clark & Wheeler 1995 for the English
//! vowels, literature values for the rest; the child's derived from the male's), until the female
//! one is heard to work. So each row is (male: as before, female: Beck, child: as before).
//! The female values are Janet Beck's cardinal vowels on Seeing Speech (seeingspeech.ac.uk, IPA
//! chart 4, the ultrasound session's audio), one speaker, so the chart's order and spacing hold:
//! LPC orders 11-15 at 11025 Hz on the middle half of the held vowel, median over frames and
//! orders (her F0 208-216 Hz). ɪ ʊ have only MRI takes, scaled by the MRI→studio ratio of the
//! vowels with both (front F1 0.94 F2 0.91 F3 0.92, back F1 0.94 F2 0.97). Without a recording, the
//! lowered mids (e̞ ø̞ ɤ̞ o̞ ɐ̞), æ ɐ ʏ ɘ ɵ ɜ ɞ are the midpoint of the two recorded vowels round
//! them (ä, open central, being a–ɑ's). Least sure: o's F3 (orders gave 2815-3830), a's F1 (850 or
//! 970), and the F1 of the close vowels, near her F0. Symbols the male table lacked (ɐ̞; ɔ̞ too, until 2026-12-03) take
//! her values × the mean men/women ratio of Hillenbrand's vowels. Known and accepted for now: on
//! the male and child bodies a symbol can mean upstream's vowel (ʌ: American "hud"), and their o
//! is opener than their o̞. English keeps upstream's symbols ("cup" is ʌ), so on the female body
//! an English word sounds with Beck's vowel of that symbol (her ʌ is a back vowel).
//!
//! Fork (正音, 사용자 지정 2026-11-29/30, 「14살」): the male body now takes the female body's vowel
//! chart. Its targets began as the female targets ÷ (1.17, 1.2, 1.15), were moved by F1 band
//! (F1 ≤ 430: +60/+45, 430–540: +40/+20, ≥ 540: +50/0, i +60/+80) and then set vowel by vowel by
//! the user (i y ɪ ʏ e ɛ æ a ɯ u; a has no F3 target, the number here is where it sounds). The
//! computed vowels are midpoints of the male vowels as fitted. The male entries of
//! vowelTargets.generated.json were fitted in an experiment worktree (the female body's tables
//! applied to the male body, male = female / 0.9; narrowest section 0.30 cm² at least, u 0.24;
//! root within ±0.7 but o u; some vowels freed of the Beck tables) and are NOT reproduced by
//! `calibrate vowels male` as it stands: do not overwrite them with its output. The child
//! targets that used to be derived from the male ones (× 1.3, 1.33, 1.24) are written out, so the
//! child body is unchanged.
//! 2026-11-30 (user): i 342/2322 (lips 1.046 at most, for the apical ɿ ʅ), y 300/1800 (protruded
//! 1.0 at least, for yue), ɪ 380/2030, ɑ 680/1100 (no Beck lip table), ɨ 409/1605, ʉ 430/1357,
//! ɯ 410/1180 (lips held unrounded by the female ɯ rule); ɪ ɨ ʉ ɯ with the narrowest section
//! 0.20 cm² at least and otherwise free; ɘ ɵ ɜ ɞ ɐ̞ recomputed from the new fits.
//! Later the same day (user): ə 522/1388/2344 with only the root within ±0.5 (it rounds a
//! little: protrusion 0.44; the tongue 6.75 high keeps you3's glide and F3 keeps er's start); i
//! 330/2160 with the narrowest section 0.70 cm² at least and the root within ±0.5 (it sounds
//! 347/2134, lips 1.98 high: wider than ɿ ʅ, see the apical test); œ 560/1575 (rounded, root
//! within ±0.5); ʌ and ɔ's F2 +35; ɐ's F2 +100 (narrowest section 0.70 at least); ɔ̞'s lip-height
//! floor lifted; ø̞ o̞ ɤ̞ ɔ̞ ɘ ɵ ɜ ɞ recomputed from the new fits.
//! 2026-12-03 (user): ɔ̞ (the ɔ·ɒ midpoint) removed, from every body; ᆟ, the one 正音 vowel on it, is ɔ.
//! 2026-12-01 (user): o 467/910/2450 with the larynx within ±0.5 and the narrowest section 0.40 cm²
//! at least, otherwise free (it was 467/899 with the larynx 1.14 up); o̞ recomputed (o·ɔ).
//! Then ɒ ɐ ɨ ʊ œ refitted to the sound they had, with upstream calibrate's soft pulls added (root
//! 0.002, larynx 0.006 toward 0, tongue body 0.006 toward where it was) and the narrowest section
//! no narrower than before: their larynx and root had sat at the limits (ɨ -0.94, œ +0.91, ʊ +0.75,
//! ɐ's root +0.85, ɒ's -0.70), which makes every transition through them long. ɔ̞ ɞ ɜ ɘ ø̞ recomputed.
//! The same day (user), the female body: ʉ u ɯ ɤ ɨ ɪ ɒ ɶ refitted to the sound they had (F1/F2 as
//! measured, F3 left out) with every table and rule of `calibrate vowels female` off, only those
//! soft pulls and the narrowest section 0.20 cm² at least; ʉ u ɯ ɪ also with upstream's jaw pull
//! (0.004) and lip class rule (0.05). Their larynx had sat at -1.30 (ɨ ʉ), -1.07 (u), -0.73 (ɯ),
//! +0.86 (ɶ), the root at +0.7 to +0.9 or -0.9. u now sounds 386/1064 and ɯ 370/1371 (the user's
//! choice). ɵ ɘ recomputed. a and ɝ keep their postures: a needs its raised larynx for F1 835, ɝ
//! its lowered one for F3. These eight entries are NOT reproduced by `calibrate vowels female`.
//! Later that day (user), to open the narrowest section, same fit (soft pulls, tables off): i
//! 350/2560 with 0.50 cm² at least (it was 328/2495 at 0.31; F3 kept in the fit, without it the
//! lips close), ɪ 385/2280 with 0.35 at least (0.23), ʏ 343/2099 with 0.50 at least (0.27), e
//! 445/2405 and ø 437/2161 (0.50 at least), œ 595/1818; e̞ ø̞ recomputed. Not reproduced either.
//! Then ə 545/1603 with 0.50 at least (525/1603 at 0.31 before; at 525 its lips protrude 0.34
//! to hold the floor, at 545 they do not); ɘ ɵ ɜ ɞ recomputed.

use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VowelRef {
    pub ipa: &'static str,
    /// example word / description
    pub example: &'static str,
    pub male: [f64; 3],
    pub female: [f64; 3],
    pub child: [f64; 3],
    pub round: bool,
    /// 0 close … 1 open
    pub height: f64,
    /// 0 front … 1 back
    pub back: f64,
}

const fn scale_ref(m: [f64; 3], k: [f64; 3]) -> [f64; 3] {
    [m[0] * k[0], m[1] * k[1], m[2] * k[2]]
}
const FEM: [f64; 3] = [1.17, 1.2, 1.15];
const CHI: [f64; 3] = [1.3, 1.33, 1.24];

#[allow(clippy::too_many_arguments)]
const fn vref(ipa: &'static str, example: &'static str, male: [f64; 3], female: Option<[f64; 3]>, child: Option<[f64; 3]>, round: bool, height: f64, back: f64) -> VowelRef {
    let female = match female {
        Some(f) => f,
        None => scale_ref(male, FEM),
    };
    let child = match child {
        Some(c) => c,
        None => scale_ref(male, CHI),
    };
    VowelRef { ipa, example, male, female, child, round, height, back }
}

#[rustfmt::skip]
pub static VOWELS: &[VowelRef] = &[
    vref("i", "male 340/2212 set by the user 2026-12-06: target 340/2230, narrowest section 0.52 cm² at least (palatal), no weak pulls, larynx within ±0.3; F2 stops at 2212 with the root at +1.0 (start 가). female 385/2606 set by the user 2026-12-05: target 385/2650 fitted without the weak pulls but the larynx held within ±0.3 (root +1.0, larynx +0.22, palatal 0.58; F3 3167, start 나). female target 385/2650 set by the user 2026-12-04 with the weak pulls: F2 stops near 2560 (it sounds 384/2560, F3 3204, palatal 0.58, start 다). 350/2560 set by the user 2026-12-01 (narrowest section 0.50 cm² at least, it sounds 355/2546); 325/2500 set by the user 2026-11-28, tongue held 0.4 lower than J. Beck's (calibrate.rs, BECK_TONGUE); cardinal 1: 300/2500 set by the user 2026-11-26 (J. Beck 235/2555, fitted 270/2497)", [340.0, 2212.0, 2720.0], Some([385.0, 2606.0, 3167.0]), Some([452.0, 3081.0, 3702.0]), false, 0.0, 0.0),
    vref("ɪ", "385/2280 set by the user 2026-12-01 (narrowest section 0.35 cm² at least; 385/2300 before); near-close front: F1 F2 set by the user 2026-11-25 (J. Beck's MRI take gave 425/2355, below e's 405; the tongue is held at that take's, so it sounds about 406/2364), F3 Beck", [380.0, 2030.0, 2535.0], Some([385.0, 2280.0, 2915.0]), Some([511.0, 2552.0, 3403.0]), false, 0.15, 0.1),
    vref("e", "male 465/1995 (upstream's male e) set by the user 2026-12-06: no weak pulls, larynx +0.52 (start 나). female 473/2429 set by the user 2026-12-05: target 475/2450 fitted without the weak pulls but the larynx held within ±0.3 (larynx +0.30, root +0.28; F3 2935). 445/2405 set by the user 2026-12-01 (430/2400 before); cardinal 2: F1 F2 set by the user 2026-11-25 (J. Beck measured 405 / 2445), F3 Beck", [465.0, 1995.0, 2582.0], Some([473.0, 2429.0, 2935.0]), Some([564.0, 2656.0, 3323.0]), false, 0.33, 0.0),
    vref("ɛ", "male 570/1785 set by the user 2026-12-06: no weak pulls, larynx within ±0.3 (jaw 1.40, root +0.37; start 나). male 568/1768 set by the user 2026-12-06 (F2 moved to upstream's male ɛ): no weak pulls, larynx within ±0.3 (start 나). cardinal 3, J. Beck", [570.0, 1785.0, 2663.0], Some([620.0, 2075.0, 2955.0]), Some([749.0, 2267.0, 3310.0]), false, 0.66, 0.0),
    vref("æ", "male 637/1714 set by the user 2026-12-06 (F2 moved to upstream's male æ): no weak pulls, larynx within ±0.3 (start 나). user set 710/1870 (2026-11-25; was the ɛ–a midpoint 795/1870, computed from J. Beck)", [637.0, 1714.0, 2645.0], Some([710.0, 1870.0, 3320.0]), Some([717.0, 2501.0, 3289.0]), false, 0.83, 0.0),
    vref("a", "male 722/1580 set by the user 2026-12-06 (target 750/1600 out of reach: F1 stops at 737 with the larynx at +1.0; no weak pulls, larynx within ±0.6). male 725/1560 set by the user 2026-12-06: no weak pulls, larynx within ±0.6 (+0.60; it sounds 724/1559). cardinal 4, J. Beck", [722.0, 1580.0, 2660.0], Some([970.0, 1670.0, 3685.0]), Some([1014.0, 1928.5, 3162.0]), false, 1.0, 0.0),
    vref("ɑ", "male 700/1140 set by the user 2026-12-06 (weak pulls; pharynx 0.74). female 763/1349 set by the user 2026-12-05 (F2 +50; it sounds 763/1348, nothing narrower than the epilarynx, start 가). female 763/1300 set by the user 2026-12-03, F1 and F3 free, narrowest section 0.72 cm² at least (pharynx; it was 0.67): it sounds 763/1299, F3 2857, start 가. 763/1278 earlier that day (F1 +15, F2 +70). cardinal 5 (user set 750/1200, 2026-11-25; J. Beck 630/1000)", [700.0, 1140.0, 2520.0], Some([763.0, 1349.0, 2849.0]), Some([1002.0, 1688.0, 2950.0]), false, 1.0, 1.0),
    vref("ɒ", "male target 660/970 set by the user 2026-12-07, pharynx 0.52 kept, lip width 0.6 at most and the other lip limits lifted: 657/979/2592 taken (start 나; lips 2.0 open, 0.49 wide, 0.40 forward). male target 650/964 (F1 -10, F2 -20) set by the user 2026-12-06 with the pharynx kept 0.52: F1 falls with it, 627/970 taken (weak pulls, start 가). female 713/1167 set by the user 2026-12-03, the narrowest section (pharynx) 0.52 cm² at least: F1 does not hold 738 there (it falls to 708-718), F2 raised as little as that needs (F3 2809, start 가). 738/1109 set by the user earlier that day (F2 raised from 1029 until the narrowest section reached 0.38 cm²; +55 was not enough). male 670/975 set by the user 2026-12-03, narrowest section 0.52 cm² at least (it sounds 660/984: F1 stops near 660 on this body); 637/995 with 0.58 earlier that day. cardinal 13: 755/1020 set by the user 2026-11-26 (700/940 before; 735/840 cannot be sounded: on this body F2 stays 210 Hz or more above F1; J. Beck 580/855)", [657.0, 979.0, 2592.0], Some([713.0, 1167.0, 2809.0]), Some([806.0, 1170.4, 3100.0]), true, 1.0, 1.0),
    vref("ɔ", "female 640/1100 set by the user 2026-12-03, the narrowest section (pharynx) 0.52 cm² at least, F2 raised as little as that needs (F3 2715, start 나). 640/1049 set by the user earlier that day (F2 +55; narrowest section 0.38 cm² at least, it is 0.40). male 588/954 set by the user 2026-12-03 (F2 raised from 875 until the narrowest section reached 0.58 cm²; F3 untargeted, as sounded). 640/990 set by the user 2026-11-27 (before it 640/900); cardinal 6: 640/900 set by the user 2026-11-26 (600/840 the day before; J. Beck 490/770)", [588.0, 954.0, 2434.0], Some([640.0, 1100.0, 2715.0]), Some([803.0, 1210.0, 2982.0]), true, 0.66, 1.0),
    vref("o", "female 480/1100 set by the user 2026-12-03, the narrowest section on the tongue back (0.30) and not at the lips (0.38): it was the lips at 0.32, a lip jet that hissed (it sounds 483/1095). male 467/935 set by the user 2026-12-03 (F2 +25; narrowest section 0.47 cm² at the lips kept, F3 untargeted). 480/1010 set by the user 2026-11-28, fitted rounded with the tract 0.32 cm² open at least and the root within ±0.4 (calibrate.rs, FREE_LEAST; it sounds 490/1046), the tongue held at (1.4, 5.5) earlier that day (HELD; it sounded 482/1014); 450/1010 set by the user 2026-11-27 (before it 450/920); cardinal 7: 450/920 set by the user 2026-11-26; before it 468/852, which is what the female body gives with the lips as open as J. Beck's (0.52 cm, 0.7 of her reading), set by the user 2026-11-25 (420/840 before, which needed them 0.13 cm apart; Beck 410/845)", [467.0, 935.0, 2382.0], Some([480.0, 1100.0, 2581.0]), Some([597.0, 1137.0, 2987.0]), true, 0.33, 1.0),
    vref("ʊ", "male 440/1044 set by the user 2026-12-06 (F2 +40): narrowest 0.38 at least (the lips 0.38, tongue back 0.58; weak pulls, start 나). female 450/1240 set by the user 2026-12-03, narrowest section 0.30 cm² at least on the tongue back, lips 0.33 at least (it sounds 454/1235, F3 2600, start 다). 440/1210 set by the user earlier that day (above u in F1 and F2, as IPA has it; u is 418/1177): narrowest section on the tongue back 0.25 cm² at least, lips 0.28 at least, not the lips (it was the lips at 0.22); it sounds 444/1206, F3 2599, start 다. 444/1150 set by the user 2026-11-28, fitted free with the tract 0.20 cm² open at least (calibrate.rs, FREE_LEAST; it sounds 444/1150); 420/1040 earlier that day, tongue held at (1.343, 4.98) (HELD; it sounded 444/1038); near-close back (MRI take, ×MRI→studio), J. Beck 410/1040", [440.0, 1044.0, 2153.0], Some([450.0, 1240.0, 2600.0]), Some([568.0, 1490.0, 3072.0]), true, 0.15, 0.9),
    vref("u", "male target 380/960 set by the user 2026-12-06 with the narrowest section 0.35 cm² at least: F2 stops near 987 (it sounds 389/987, tongue back 0.35, root +0.85, start 가). female 419/1093 set by the user 2026-12-05: F1 410 aimed, F2 lowered (option B), narrowest 0.28 cm² at least with the lips preferred (lips and tongue back both 0.28; root +0.84, larynx -0.22; F3 2622, start 가); F2 kept above the Mandarin contributor's 1089 Hz floor. female 400/1120 set by the user 2026-12-03, the narrowest section on the tongue back (0.30), lips 0.38 (was the lips at 0.20); it sounds 418/1177: with the lips wider than the tongue back this body does not go lower. 380/1040 set by the user 2026-11-28, tongue held at (2.55, 7.54), lips free, the tract 0.18 cm² open at least (calibrate.rs, HELD_FREE; it sounds 379/1041); 350/975 set by the user 2026-11-27, lips rounded (300/920 earlier that day); 300/920 set by the user 2026-11-27 (before it 300/830); cardinal 8, J. Beck", [380.0, 960.0, 2186.0], Some([419.0, 1093.0, 2622.0]), Some([494.0, 1345.0, 2988.0]), true, 0.0, 1.0),
    vref("ʌ", "male 612/1125 set by the user 2026-12-06 (F1 kept, F2 +24): no weak pulls, larynx within ±0.3; nothing narrow (start 가). female 660/1333 set by the user 2026-12-05 (F2 +50; it sounds 662/1331, tongue back 0.64, start 가). 650/1270 set by the user 2026-11-27 (before it 680/1180); cardinal 14: 680/1180 set by the user 2026-11-26 (680/1100 earlier that day, 635/1090 the day before; J. Beck measured 595/1055, where 녕 was heard near 뇽), F3 Beck", [612.0, 1125.0, 2334.0], Some([660.0, 1333.0, 2569.0]), Some([749.0, 1546.0, 3145.0]), false, 0.66, 1.0),
    vref("ə", "545/1603 set by the user 2026-12-01 (narrowest section 0.50 cm² at least; it sounded 525/1603 at 0.31); schwa: F1 F2 set to ɝ's by the user 2026-11-25 (was 535/1400, user 2026-11-24; J. Beck measured 595 / 1630), F3 Beck", [522.0, 1388.0, 2344.0], Some([545.0, 1603.0, 2695.0]), Some([650.0, 1928.5, 3038.0]), false, 0.5, 0.5),
    vref("ɐ", "male 635/1475 set by the user 2026-12-06: no weak pulls, larynx within ±0.3 (larynx +0.12; start 가). male 625/1388 set by the user 2026-12-06: F2 to ə's (it sounds 625/1385, start 가). female 700/1700 set by the user 2026-12-04 (it sounds 702/1689, F3 2799, start 가; nothing narrower than the epilarynx). male 625/1340 set by the user 2026-12-03 (F3 untargeted, as sounded; narrowest section 0.95 cm²). F1 F2 set by the user 2026-11-25 to what it sounded (was the ə–ä midpoint of targets, ä = a–ɑ, 690/1510)", [635.0, 1475.0, 2579.0], Some([700.0, 1700.0, 2799.0]), Some([832.0, 1795.5, 3100.0]), false, 0.83, 0.5),
    vref("ɝ", "heard; male F1 F2 set to ə's by the user 2026-12-06, F3 below ə's (2100 aimed; it sounds 516/1388/2118, curl 0.93; holding F3 at 1677 left F1 F2 at 493/1349 with the root at its limit)", [522.0, 1388.0, 2100.0], Some([523.0, 1588.0, 1929.0]), Some([586.0, 1719.0, 2143.0]), true, 0.45, 0.5),
    vref("y", "male 330/1900 set by the user 2026-12-06 (F1 kept, F2 +100): weak pulls, tongue back 0.42 (start 가). male 330/1800 set by the user 2026-12-06: F1 raised so the narrowest section is 0.35 cm² at least, off the lips (tongue back 0.42; it sounds 330/1799, start 나). female 335/2330 set by the user 2026-12-04: tongue back 0.32 cm² at least, lips 0.37 at least (the lips are the narrowest, 0.37; it sounds 336/2338, F3 2821, start 가). 300/2300 set by the user 2026-11-28, tongue held at (4.04, 7.7) (calibrate.rs, TONGUE_HELD; it sounds 310/2338); cardinal 9: 290/2300 set by the user 2026-11-26, lips 0.45 cm apart and 1.5 cm wide at least (calibrate.rs, LIP_FLOORS; J. Beck 230/2290)", [330.0, 1900.0, 2156.0], Some([335.0, 2330.0, 2821.0]), Some([390.0, 2394.0, 2666.0]), true, 0.0, 0.05),
    vref("ø", "male 435/1750 set by the user 2026-12-06: no weak pulls, larynx within ±0.3; lips 0.90 (start 가). female 460/2020 set by the user 2026-12-04 (lips 0.71; it sounds 459/2021, F3 2674, start 가). female 440/2020 set by the user 2026-12-03, narrowest section 0.58 cm² at least (the lips, 0.71: the tongue does not narrow below 0.77 here), F3 2642, start 가. 437/2161 set by the user 2026-12-01; 410/2180 set by the user 2026-11-27, tongue freed (before it 390/2230); cardinal 10: 390/2230 set by the user 2026-11-26 (J. Beck 400/2260)", [435.0, 1750.0, 2447.0], Some([460.0, 2020.0, 2674.0]), Some([507.0, 2061.5, 2790.0]), true, 0.33, 0.05),
    vref("œ", "595/1818 set by the user 2026-12-01; cardinal 11, J. Beck (555/1830, it sounded 565/1768)", [560.0, 1575.0, 2483.0], Some([595.0, 1818.0, 2855.0]), Some([676.0, 1928.5, 2914.0]), true, 0.66, 0.05),
    vref("ɨ", "female 420/1850 set by the user 2026-12-12, narrowest section 0.24 cm² (tongue back, 6.4 cm behind the lips; between upstream's 0.20 and the female noise ceiling 0.28): F1 down toward French schwa, F2 between ø and œ (the user: ɨ is the start of French ᅟᆜ = ɨ→ɵ, and Polish y sharpens by the east slice's tip hold, not by a narrower tongue body); fit.rs from 420/1800, lips 0.70 x 0.60, jaw 0.19 (it sounds 420/1850, F3 2593). Before: male 365/1560 set by the user 2026-12-08 (409/1604 before: lower than ɪ, and 0.20 in ln F2 from ʉ, wider than i–y), narrowest section 0.32 cm² at least: dorsum 0.33, jaw 0.18, lips spread 0.85 (F3 2138, start 나, upstream's posture). female 380/1840 set by the user 2026-12-03, narrowest section 0.25 cm² at least (tongue back; it was 0.20), lips 0.51 (it sounds 381/1839, F3 2600, start 나). 353/1874 set by the user 2026-11-28 (F2 125 Hz lower; tongue held at (2.73, 7.66), lips free, calibrate.rs HELD_FREE); close central unrounded: F1 F2 set by the user 2026-11-24 (J. Beck measured 345 / 2110), F3 Beck", [365.0, 1560.0, 2138.0], Some([420.0, 1850.0, 2593.0]), Some([429.0, 2128.0, 2976.0]), false, 0.0, 0.5),
    vref("ɯ", "female 415/1357 set by the user 2026-12-03: narrowest section 0.25 cm² at least on the tongue back, lips 0.28 at least, root within ±0.5; F1 kept near, F2 raised as little as that needs (F3 2581, start 나). 400/1275 set by the user earlier that day: narrowest section on the tongue back (0.20), lips wider (0.22), root within ±0.5 (it sounds 401/1294; it was the lips at 0.20). 355/1310 set by the user 2026-11-27 (before it 375/1250); cardinal 16: 375/1250 set by the user 2026-11-26, (400/1200 the day before, 380 / 1160 before that; J. Beck measured 390 / 1460), F3 Beck", [410.0, 1180.0, 2226.0], Some([415.0, 1357.0, 2581.0]), Some([442.0, 1795.5, 2976.0]), false, 0.0, 1.0),
    vref("ɤ", "female 494/1323 set by the user 2026-12-03: narrowest section 0.30 cm² at least on the tongue back, lips 0.33 at least (it was the lips at 0.26); F1 within ±10 Hz, F2 +25 (it sounds 494/1323, F3 2592, start 다). 477/1306 set by the user 2026-11-28 (where it sounded), tongue held at (1.98, 7.25), root within ±0.85 (calibrate.rs, TONGUE_HELD); 460/1320 set by the user 2026-11-27 (before it 480/1260); cardinal 15: 480/1260 set by the user 2026-11-26 (460/1120 the day before; J. Beck measured 435 / 1090), F3 Beck", [470.0, 1135.0, 2178.0], Some([494.0, 1323.0, 2592.0]), Some([598.0, 1662.5, 3038.0]), false, 0.33, 1.0),
    // Mandarin's apical vowels: the -i of 四 si (after z c s) and of 是 shi (after zh ch sh r), the
    // consonant's tongue held open; the retroflex one has a low F3 (approximate male means)
    vref("ɿ", "Mandarin si (apical)", [360.0, 1400.0, 2600.0], None, None, false, 0.0, 0.45),
    vref("ʅ", "Mandarin shi (apical, retroflex)", [400.0, 1500.0, 2000.0], None, None, false, 0.05, 0.55),
    // Mandarin's own vowels, measured on Beijing speakers (Zee & Lee 2001, doi 10.21437/Eurospeech.2001-169:
    // 10 men and 10 women, 5 repetitions, LPC at the vowel's midpoint; female values are theirs, the child's
    // are the male's scaled by the file's factor). The English vowels of the same name are not Mandarin's:
    // American /u/ "who'd" has F2 ~1000 Hz, Mandarin's 661. The key is the English symbol plus U+0320
    // (retracted), so these entries cannot collide with, or be reached by typing, the English ones.
    // u̠ achieves (F1 / F2 / F3 Hz, target in brackets): male 383 / 649 / 2482 (345 / 661 / 2783), female 366 / 776 / 2841
    // (345 / 759 / 3309), child 465 / 942 / 3344 (449 / 879 / 3451). F2, what makes it not English /u/, is within
    // 2-3 % for the adults; F1 is +11 % male and +6 % female because the tube cannot go lower: male tbX, jaw and
    // lip width are at their lower bounds (1.2, 0.05, 0) and lip protrusion at its upper (1.4). The female
    // fit starts from the male solution (calibrate.rs `start_from`; from the generic guess it settled at
    // jaw 1.8, F2 +11 %). The child's F2 is +7 %.
    vref("u̠", "Mandarin wu, hu (back u); female too is upstream's, with ɿ ʅ ʊ̠ (user 2026-11-27: the Mandarin contributor's vowels stay as contributed; from 2026-11-24 until then the female u̠ was u). Its entry in vowelTargets.generated.json is upstream's, not a fit of this fork's calibrate: do not overwrite it", [345.0, 661.0, 2783.0], Some([345.0, 759.0, 3309.0]), None, true, 0.0, 1.0),
    // ʊ̠ is the vowel of ong / iong and the off-glide of ao ou iao iou (the table's "u before ŋ": Zee & Lee's
    // men 441 / 730 / 2881, women 533 / 945 / 3314; English /ʊ/ "hood" has F2 1122 / 1225). It achieves
    // (F1 / F2 / F3 Hz): male 422 / 765 / 2345, female 513 / 972 / 2859, child 555 / 1004 / 3360: F1 and F2 within
    // 5 % on every body (F3, weighted least in the fit, -14 to -19 % for the adults).
    vref("ʊ̠", "Mandarin ong (back ʊ)", [441.0, 730.0, 2881.0], Some([533.0, 945.0, 3314.0]), None, true, 0.2, 1.0),
    // fork (正音): symbols upstream lacked, from J. Beck's cardinal vowels (see the module note)
    vref("ʉ", "male 420/1320 set by the user 2026-12-06 (tongue back 0.50; start 가). 385/1580 set by the user 2026-11-28 (tongue held at (2.6, 7.52), lips 2.7-2.95 cm wide, root within ±0.7, calibrate.rs HELD_FREE; it sounds 407/1560; 385/1659 earlier that day); close central rounded, J. Beck 400/1745", [420.0, 1320.0, 2149.0], Some([385.0, 1580.0, 2135.0]), Some([444.6, 1944.46, 2280.36]), true, 0.0, 0.5),
    vref("ʏ", "female 354/2136 set by the user 2026-12-03: narrowest section off the lips, 0.50 cm² at least on the tongue back, lips 0.60 (it was the lips at 0.50; keeping 348/2120 needed 0.40), F3 2593, start 다. 343/2099 set by the user 2026-12-01 (350/2150 before); F1 F2 set by the user 2026-11-25 (was the y–ø midpoint computed from J. Beck, 315/2275)", [370.0, 1750.0, 2374.0], Some([354.0, 2136.0, 2593.0]), Some([468.0, 2171.89, 2749.08]), true, 0.15, 0.1),
    vref("ɘ", "female 483/1726 recomputed 2026-12-12 for ɨ 420/1850, ə 546/1602. male 443.5/1474 recomputed 2026-12-08 for ɨ 365/1560, ə 522/1388. female 463.5/1720.5 recomputed 2026-12-03 for ɨ 381/1839, ə 546/1602. recomputed 2026-12-01 late for ə 546/1602 (454.0/1735.5); ɨ–ə midpoint (computed; the central four stand around ə, user 2026-11-24), of their fitted formants since 2026-11-26 (recomputed 2026-12-01 for ɨ 362/1869, ə 525/1603; 442/1737 on 2026-11-28 for ɨ 359/1870; 439/1801 before, for ɨ 353/1999)", [443.5, 1474.0, 2214.0], Some([483.0, 1726.0, 2520.0]), Some([608.4, 2221.1, 3186.8]), false, 0.33, 0.5),
    vref("ɵ", "male 471/1354 recomputed 2026-12-06 for ʉ 420/1320, ə 522/1388. female fitted 2026-12-03 by the user's rule: formants kept, the narrowest section off the lips (tongue back 0.51, lips 0.74; it was the lips at 0.48), it sounds 479/1570, F3 2599, start 다; recomputing it, keep that rule. recomputed 2026-12-01 late for ə 546/1602 (476.5/1578.5); ʉ–ə midpoint (computed), of their fitted formants since 2026-11-26 (recomputed 2026-12-01 for ʉ 407/1555, ə 525/1603; 466/1581.5 on 2026-11-28 for ʉ 407/1560; 465/1620.5 for ʉ 405/1638 earlier that day, 455/1693.5 before, for ʉ 385/1784)", [471.0, 1354.0, 2100.0], Some([476.5, 1578.5, 2599.0]), Some([577.2, 1635.9, 2920.2]), true, 0.33, 0.5),
    vref("ɜ", "male 578.5/1431.5 recomputed 2026-12-06 for ə 522/1388, ɐ 635/1475. male 573.5/1386.5 recomputed 2026-12-06 for ə 522/1388, ɐ 625/1385. female 624/1645.5 refitted 2026-12-04 for ə 546/1602, ɐ 702/1689 (sounds 628/1642, F3 2671, start 다). female 617.5/1591.3 refitted 2026-12-03 for ə 546/1602, ɐ 689/1581 (F3 untargeted; root +0.68 → +0.09). male 573.3/1365.3 recomputed 2026-12-03 for ɐ 625/1343 (ə 522/1388). recomputed 2026-12-01 late for ə 546/1602 (617.5/1591.5); ə–ɐ midpoint (computed), of their fitted formants since 2026-11-26 (ə 525/1603, ɐ 689/1581)", [578.5, 1431.5, 2379.0], Some([624.0, 1645.5, 2671.0]), Some([782.6, 1995.0, 3196.72]), false, 0.66, 0.5),
    vref("ɞ", "male 560/1332 recomputed 2026-12-07 for ɶ 691/1349, ɒ 657/979 (ə 522/1388). male 556/1328 recomputed 2026-12-06 for ɶ 689/1325, ɒ 627/970 (ə 522/1388). female 595.9/1543.3 recomputed 2026-12-05 for ɶ 778/1567, ɒ 713/1167 (ə 546/1602). female 599.4/1528.4 recomputed 2026-12-03 for ɶ 782/1505, ɒ 738/1110 (ə 546/1602). female 600.6/1524.9 recomputed 2026-12-03 for ɒ 738/1110 (ə 546/1602, ɶ 791/1476). male 560.6/1321.1 recomputed 2026-12-03 for ɒ 660/984 (ə 522/1388, ɶ 693/1257). recomputed 2026-12-01 late for ə 546/1602 (600.62/1514.75); a quarter of the way from ə to the ɶ–ɒ midpoint, as ɜ is to ä (computed), of their fitted formants since 2026-11-26 (ə 525/1603, ɶ 791/1476, ɒ 739/1029)", [560.0, 1332.0, 2331.0], Some([595.9, 1543.3, 2645.0]), Some([761.8, 1627.92, 3030.56]), true, 0.66, 0.5),
    vref("ɶ", "male 711/1358 set 2026-12-06 to where ɐ̞ sounds after a 722/1580, ɑ 700/1139, with its own lips (it sounds 691/1349). male 703/1329 set 2026-12-06 to where ɐ̞ sounds after a moved to 724/1559, with its own lips (it sounds 689/1325: rounding stops F1). female 792/1573 set 2026-12-05 to where ɐ̞ sounds after ɑ moved to 763/1348, with its own lips (it sounds 778/1567). female 792/1549 set 2026-12-03 to where ɐ̞ sounds after ɑ moved to 763/1299, with its own lips (it sounds 779/1543). female 799.5/1508.6 set 2026-12-03 to where ɐ̞ now sounds, with its own lips (0.45 wide, protruded 0.1; it sounds 782/1505: rounding stops F1 there). cardinal 12: F1 F2 set by the user 2026-11-26 to where ɐ̞ sounds (791/1476), told from it by its lips (calibrate.rs, the ɶ branch of the cost); was 780/1450", [711.0, 1358.0, 2396.0], Some([792.0, 1573.0, 2832.0]), Some([760.5, 1713.04, 2980.96]), true, 1.0, 0.05),
    vref("ɤ̞", "male 542.5/1129.5 recomputed 2026-12-06 for ɤ 473/1134, ʌ 612/1125. female 578/1327 recomputed 2026-12-05 for ɤ 494/1323, ʌ 662/1331. female 577/1303 recomputed 2026-12-03 for ɤ 494/1323, ʌ 660/1283. midpoint of ɤ and ʌ as they are heard, their fitted formants (computed; recomputed 2026-11-28 for ɤ 490/1299, ʌ 660/1283; 568.5/1294.5 before, for ɤ 477/1306; 585.5/1224 before that, for ɤ 486/1257, ʌ 685/1191), not of their targets", [542.5, 1129.5, 2261.0], Some([578.0, 1327.0, 2600.0]), Some([572.0, 1181.04, 2823.48]), false, 0.5, 1.0),
    vref("e̞", "male 517.5/1890 recomputed 2026-12-06 for e 465/1995, ɛ 570/1785. male 516.5/1881.5 recomputed 2026-12-06 for e 465/1995, ɛ 568/1768. female 547.5/2247 recomputed 2026-12-05 for e 473/2429, ɛ 622/2065. midpoint of e and ɛ as they are heard, their fitted formants (user 2026-11-26; recomputed 2026-12-01 for e 444/2401, ɛ 622/2065; 521/2244.5 before, for e 420/2424), not of their targets", [517.5, 1890.0, 2774.0], Some([547.5, 2247.0, 3190.0]), Some([547.3, 2550.94, 3366.6]), false, 0.5, 0.0),
    vref("ø̞", "male 493/1653.5 recomputed 2026-12-06 for ø 435/1749, œ 551/1558. female 527/1919 recomputed 2026-12-04 for ø 459/2021, œ 595/1817. female 517.5/1918.5 recomputed 2026-12-03 for ø 440/2020, œ 595/1817. midpoint of ø and œ as they are heard, their fitted formants (computed; recomputed 2026-12-01 for ø 437/2162, œ 595/1817; 501/1965 earlier that day for œ 565/1768; 488/1975 on 2026-11-27 for ø 411/2182; before it 478.5/2000.5 for ø 392/2233), not of their targets; lips 1.65 cm wide (calibrate.rs, OE_LOWERED_WIDTH)", [493.0, 1653.5, 2407.0], Some([527.0, 1919.0, 2810.0]), Some([522.6, 2263.66, 3024.36]), true, 0.5, 0.05),
    vref("o̞", "female 561.5/1097.5 recomputed 2026-12-03 for o 483/1095, ɔ 640/1100, then fitted by the user's rule: the narrowest section off the lips, 0.45 cm² at least (lips 0.65 at least; pharynx 0.63, it was the lips at 0.43; it sounds 566/1099, F3 2654, start 다). Recomputing it, keep that rule. female 561.8/1071.7 recomputed 2026-12-03 for o 483/1095, ɔ 640/1049. male 527.5/944.2 recomputed 2026-12-03 for o 467/934, ɔ 588/954. female 565.3/1047.3 recomputed 2026-12-03 for o 490/1046, ɔ 640/1049. male 527.5/932 recomputed 2026-12-03 for o 467/910, ɔ 588/954. midpoint of o and ɔ as they are heard, their fitted formants (computed; recomputed 2026-11-28 for o 490/1046, ɔ 640/994; 561/1004 before, for o 481/1014; 545/1002 before, for o 450/1010; 551/925 before that, for o 469/939, ɔ 633/911), not of their targets", [527.5, 944.2, 2478.0], Some([561.5, 1097.5, 2654.0]), Some([508.3, 888.44, 3003.28]), true, 0.5, 1.0),
    vref("ɐ̞", "male 711/1359.5 recomputed 2026-12-06 for a 722/1580, ɑ 700/1139. male 704.0/1327.5 recomputed 2026-12-06 for a 724/1559, ɑ 684/1096. female 799/1546 recomputed 2026-12-05 for a 835/1744, ɑ 763/1348. female 799/1522 recomputed 2026-12-03 for ɑ 763/1299 (a 835/1745). female 799.1/1510.5 recomputed 2026-12-03 for ɑ 763/1276 (a 835/1745). midpoint of a and ɑ as they are heard, their fitted formants (user 2026-11-25; a 835/1744, ɑ 748/1207). Was the ɐ–ä midpoint of targets, 775/1475, which a's unreached F1 put 70 Hz below the line from a to ɑ", [711.0, 1359.5, 2553.0], Some([799.0, 1546.0, 2868.0]), Some([825.5, 1602.65, 3453.4]), false, 0.92, 0.5),
];
