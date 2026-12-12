#!/usr/bin/env python3
"""正音: build the French vowel chart (Fr-모음배치도) from the two charts the fork already has.

Usage: python3 tools/gen-french-vowels.py [path/to/upstream/vowelTargets.generated.json]
Output: crates/chimera/src/phonetics/vowelTargets.french.generated.json

No vowel is calibrated here: each French vowel takes the articulation of the vowel, in upstream's chart or in
the fork's tuned one, whose F1/F2 on that body come nearest (in Bark) to a French speaker's. Each body has its
own recipe, picked from that body's vowels (user 2026-12-12; DESIGN_french.md). ɿ ʅ ɝ are never candidates.
The keys carry ᶠ so that only the French front end's vowels are sung from this chart.

female (and child, which has no reference of its own): against UNSW's chart of French women's vowels
  iᶠ  tuned i        eᶠ  tuned e̞       ɛᶠ  upstream ɛ      aᶠ  upstream ɑ      ɔᶠ  upstream ɒ
  oᶠ  upstream ʊ̠     uᶠ  upstream u̝    yᶠ  upstream ɨ      øᶠ  tuned ɵ         œᶠ  tuned ɞ
male: UNSW has no men, so its women's chart is moved to a man's by the male/female ratio of each vowel's
F1 and F2 in Calliope (1989), which measured both (e 481/1793 ɛ 546/1644 a 755/1187 ɔ 578/922 o 432/853
u 395/817 y 344/1676 ø 382/1421 œ 479/1300 Hz)
  iᶠ  tuned i        eᶠ  tuned e̞       ɛᶠ  upstream ɛ      aᶠ  upstream ɑ̠     ɔᶠ  tuned ɔ
  oᶠ  upstream ʊ̠     uᶠ  upstream u̝    yᶠ  tuned ʏ         øᶠ  upstream ø      œᶠ  tuned ɵ
  The lips must match the French vowel's (user 2026-12-12): the nearest vowels were tuned œ for ɛ, upstream
  ɯ for ø and upstream ɨ for y, whose lips are the wrong shape, so each is the nearest one whose lips fit.

and, on every body, the oral vowels under the three nasal vowels, as the user tuned them for 正音 French
(jeongeum.rs `nasal_vowel`): ɒᶠ tuned ɒ (an, en) · ɛᶠⁿ tuned ɛ (in, ain, un) · ɔᶠⁿ tuned ɔ (on);
and ɨᶠ, the tuned ɨ where the schwa ᅟᆜ (ɨ→ɵ) starts: with the north slice off a plain ɨ is upstream's.

u̝ and ɑ̠ (Finnish's vowels) are not in the fork's copy of upstream's chart, which stops at upstream commit
0885014: they are read from upstream at commit f462be2 (downloaded when no path is given).
"""
import json, os, sys, urllib.request

PIN = "f462be2"
URL = f"https://raw.githubusercontent.com/jamesondh/chimera-vocal-synth/{PIN}/crates/chimera/src/phonetics/vowelTargets.generated.json"
DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "chimera", "src", "phonetics")
NASAL = {"ɒᶠ": ("tuned", "ɒ"), "ɛᶠⁿ": ("tuned", "ɛ"), "ɔᶠⁿ": ("tuned", "ɔ"), "ɨᶠ": ("tuned", "ɨ")}
FEMALE = {
    "iᶠ": ("tuned", "i"), "eᶠ": ("tuned", "e̞"), "ɛᶠ": ("upstream", "ɛ"), "aᶠ": ("upstream", "ɑ"), "ɔᶠ": ("upstream", "ɒ"),
    "oᶠ": ("upstream", "ʊ̠"), "uᶠ": ("latest", "u̝"), "yᶠ": ("upstream", "ɨ"), "øᶠ": ("tuned", "ɵ"), "œᶠ": ("tuned", "ɞ"),
}
MALE = {
    "iᶠ": ("tuned", "i"), "eᶠ": ("tuned", "e̞"), "ɛᶠ": ("upstream", "ɛ"), "aᶠ": ("latest", "ɑ̠"), "ɔᶠ": ("tuned", "ɔ"),
    "oᶠ": ("upstream", "ʊ̠"), "uᶠ": ("latest", "u̝"), "yᶠ": ("tuned", "ʏ"), "øᶠ": ("upstream", "ø"), "œᶠ": ("tuned", "ɵ"),
}
RECIPE = {"male": MALE | NASAL, "female": FEMALE | NASAL, "child": FEMALE | NASAL}

def main():
    load = lambda name: json.load(open(os.path.join(DIR, name), encoding="utf-8"))
    charts = {"tuned": load("vowelTargets.generated.json"), "upstream": load("vowelTargets.upstream.generated.json")}
    if len(sys.argv) > 1:
        charts["latest"] = json.load(open(sys.argv[1], encoding="utf-8"))
    else:
        charts["latest"] = json.loads(urllib.request.urlopen(URL).read().decode("utf-8"))
    out = {}
    for body in charts["tuned"]:
        out[body] = {}
        for key, (chart, ipa) in RECIPE[body].items():
            e = charts[chart][body][ipa]
            out[body][key] = {"artic": e["artic"], "formants": e["formants"]}
    path = os.path.join(DIR, "vowelTargets.french.generated.json")
    with open(path, "w", encoding="utf-8") as f:
        json.dump(out, f, ensure_ascii=False, indent=1)
        f.write("\n")
    for body in out:
        print(body, " ".join(f"{k} {round(v['formants'][0])}/{round(v['formants'][1])}" for k, v in out[body].items()))


if __name__ == "__main__":
    main()
