#!/usr/bin/env python3
"""正音: build the Hungarian compound and prefix stems (jeongeum_hu.rs `SPLIT`).

Usage: python3 -I tools/build-hungarian-stems.py path/to/kaikki.org-dictionary-Hungarian.jsonl
       (https://kaikki.org/dictionary/Hungarian/, Wiktionary extracted by wiktextract; read as JSON data)
Output: crates/chimera/src/phonetics/jeongeum_hu_stems.txt, one stem a line: the word with '|' at the
boundary of its two parts (meg|áll, köz|ség), matched at the start of a lyric's word.

A word is kept when Wiktionary gives it as two parts (its affix or compound template, neither part a
suffix), the parts spell the word, its hyphenation breaks there, and the break is one the spelling
alone would get wrong:
- a consonant before the break and a vowel after it (meg|áll: the spelling would sing me-gáll);
- a digraph read across the break (köz|ség: not zs; vad|zab: not dz);
- a doubled digraph read across it (kis|szék: s + sz, not ssz).
Superlatives with leg- (leg|okosabb) are left to a rule in the code, not listed (about 500 of them).
The stems are Wiktionary's, CC BY-SA 4.0: the output file says so in its header.
"""
import json
import pathlib
import sys

V = set("aáeéiíoóöőuúüű")
DIGRAPHS = ["dzs", "cs", "dz", "gy", "ly", "ny", "sz", "ty", "zs", "ch"]
DOUBLED = ["ssz", "ccs", "zzs", "ggy", "nny", "tty", "lly"]
OUT = pathlib.Path(__file__).resolve().parent.parent / "crates/chimera/src/phonetics/jeongeum_hu_stems.txt"


def parts_of(entry):
    for t in entry.get("etymology_templates", []):
        if t.get("name") in ("af", "affix", "compound", "com"):
            a = t.get("args", {})
            ps = [a[k] for k in sorted((k for k in a if k.isdigit() and k != "1"), key=int)]
            if len(ps) == 2 and not ps[0].startswith("-") and not ps[1].startswith("-"):
                return [p.replace("-", "") for p in ps]
    return None


def breaks(entry):
    cuts = set()
    for h in entry.get("hyphenations", []):
        i = 0
        for p in h.get("parts", [])[:-1]:
            i += len(p)
            cuts.add(i)
    return cuts


def main(path):
    out = {}
    with open(path, encoding="utf-8") as f:
        for line in f:
            e = json.loads(line)
            w = e.get("word", "")
            if not w.isalpha() or w.lower() != w:
                continue
            ps = parts_of(e)
            if not ps or ps[0] + ps[1] != w or ps[0] == "leg":
                continue
            b = len(ps[0])
            if b < 2 or len(ps[1]) < 2 or b not in breaks(e):
                continue
            vowel_after = w[b] in V and w[b - 1] not in V
            across = any(w[s:s + len(g)] == g for g in DIGRAPHS for s in range(max(0, b - len(g) + 1), b))
            doubled = any(w[b - 1:b - 1 + len(x)] == x for x in DOUBLED)
            if vowel_after or across or doubled:
                out[w] = f"{ps[0]}|{ps[1]}"
    lines = sorted(set(out.values()))
    head = [
        "# 헝가리어 합성어·접두사 줄기 (jeongeum_hu.rs SPLIT): '|' 가 경계, 낱말 첫머리에서 찾는다.",
        "# 출처: Wiktionary (CC BY-SA 4.0), kaikki.org 의 wiktextract 추출본. tools/build-hungarian-stems.py 가 만든다: 손으로 고치지 않는다.",
    ]
    OUT.write_text("\n".join(head + lines) + "\n", encoding="utf-8")
    print(f"{len(lines)} stems -> {OUT}", file=sys.stderr)


if __name__ == "__main__":
    main(sys.argv[1])
