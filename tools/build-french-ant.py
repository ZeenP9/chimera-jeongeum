"""正音: the -ant words after which the French front end links with t (user 2026-12-12: "volant en" [vɔ.lɑ̃.tɑ̃]).

After a present participle or an -ant adjective, liaison is optional in French (liaison facultative); Paris
speech mostly leaves it, song and reading make it, and the user chose to make it. A noun in -ant (un enfant,
un volant) does not link. The dictionary (MFA) has no parts of speech, so they come from Lexique 3.83
(New, Pallier et al.; CC BY-SA 4.0, http://www.lexique.org):

  an -ant form links before a vowel when it can be a present participle (VER rows with "par:pre") or an
  adjective, unless it is mostly a preposition, adverb or conjunction (films + books frequency of the PRE ADV
  CON rows above that of the participle and adjective rows: pendant, maintenant, avant, cependant).
  '+' (participle and adjective at least as frequent as noun: charmant, chantant, vivant) links always;
  '~' (mostly a noun: volant, étudiant, courant) links unless a determiner stands before it (un volant,
  le courant are nouns; volant en, en volant en rond are not). Nouns that are no participle (enfant,
  instant, restaurant's noun rows aside) are not listed.

Writes crates/chimera/src/phonetics/french_ant.txt (CC BY-SA 4.0, as Lexique). Usage:
  python3 tools/build-french-ant.py Lexique383.tsv
"""
import csv, os, sys
from collections import defaultdict

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "crates", "chimera", "src", "phonetics", "french_ant.txt")


def main():
    rows = csv.reader(open(sys.argv[1], encoding="cp1252", errors="replace"), delimiter="\t", quoting=csv.QUOTE_NONE)
    head = next(rows)
    ix = {h.split("_", 1)[1]: i for i, h in enumerate(head)}
    num = lambda s: float(s.replace(",", ".") or 0)
    use = defaultdict(lambda: [0.0, 0.0, 0.0])  # word -> [participle + adjective, noun, preposition + adverb + conjunction]
    for r in rows:
        w = r[ix["ortho"]]
        if not w.endswith("ant") or " " in w:
            continue
        f = num(r[ix["freqfilms2"]]) + num(r[ix["freqlivres"]])
        cg = r[ix["cgram"]]
        if (cg == "VER" and "par:pre" in r[ix["infover"]]) or cg == "ADJ":
            use[w][0] += f + 1e-6
        elif cg == "NOM":
            use[w][1] += f
        elif cg in ("PRE", "ADV", "CON"):
            use[w][2] += f
    kind = {w: "+" if pa >= noun else "~" for w, (pa, noun, other) in use.items() if pa > 0 and pa >= other}
    ant = sorted(kind)
    with open(OUT, "w", encoding="utf-8") as f:
        f.write("# 正音: -ant words after which French links with t (tools/build-french-ant.py). From Lexique 3.83, CC BY-SA 4.0.\n")
        f.write("# + links before a vowel; ~ links unless a determiner stands before it (then it is a noun).\n")
        for w in ant:
            f.write(kind[w] + w + "\n")
    print(len(ant), "words,", os.path.getsize(OUT), "bytes")
    for w in ["volant", "enfant", "chantant", "charmant", "aimant", "restaurant", "étudiant", "habitant", "instant", "brillant", "méchant", "pendant", "avant", "maintenant", "croissant", "éléphant", "géant", "puissant", "savant", "vivant", "courant", "devant", "tant", "quant", "cependant", "durant", "suivant"]:
        print(w, kind.get(w, "-"))


main()
