#!/usr/bin/env python3
"""正音: build the French pronouncing dictionary for the French front end (french.rs).

Usage: python3 tools/build-french.py [path/to/french_mfa.dict]   (downloads the pinned release when no path is given)
Output: public/data/french.txt.gz, lines "regrette<TAB>ʁ ə ɡ ʁ ɛ t": a French word in lower case and one
pronunciation in the dictionary's own phone set (french.rs maps it to the engine's sounds).

One pronunciation per word: the one the dictionary gives the highest probability. A few entries' most
probable pronunciation is another word's (yeux "l e z j ø"), so a pronunciation whose first sound cannot be
the first letter's is passed over when another one fits. Entries that are not words (spn, bracketed) are
left out; the probability columns are dropped.

Source: Montreal Forced Aligner, French MFA dictionary v3.0.0
(https://github.com/MontrealCorpusTools/mfa-models/releases/tag/dictionary-french_mfa-v3.0.0), CC BY 4.0.
"""
import gzip, os, sys, urllib.request

URL = "https://github.com/MontrealCorpusTools/mfa-models/releases/download/dictionary-french_mfa-v3.0.0/french_mfa.dict"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")

VOWELS = set("a ɑ ɑ̃ e ɛ ɛ̃ ə i o ɔ ɔ̃ u y ø œ".split())
GLIDES = {"j", "w", "ɥ"}
# the sounds a word's first consonant letter can begin with (a vowel letter: any vowel or glide)
FIRST = {
    "b": "b", "c": "k c s ʃ tʃ ts", "ç": "s", "d": "d dʒ", "f": "f", "g": "ɡ ɟ ʒ dʒ ɲ", "j": "ʒ dʒ j", "k": "k c",
    "l": "l ʎ", "m": "m mʲ", "n": "n ɲ", "p": "p f", "q": "k c", "r": "ʁ", "s": "s z ʃ", "t": "t ts tʃ", "v": "v",
    "w": "w v", "x": "ɡ k z s", "z": "z d ts",
}


def fits(word, phones):
    if word[0] in "aàâeéèêëiîïoôuùûüyœæ":
        return phones[0] in VOWELS or phones[0] in GLIDES
    allowed = FIRST.get(word[0])
    if allowed is None:  # h, a digit or a mark: not checked
        return True
    return phones[0] in allowed.split() or (word[0] in "cgkq" and phones[0] in GLIDES)


def main():
    if len(sys.argv) > 1:
        text = open(sys.argv[1], encoding="utf-8").read()
    else:
        text = urllib.request.urlopen(URL).read().decode("utf-8")
    best = {}
    for line in text.splitlines():
        cols = line.split("\t")
        word, phones = cols[0].lower(), cols[-1].split()
        if not phones or phones == ["spn"] or word.startswith("[") or word.startswith("<"):
            continue
        prob = float(cols[1]) if len(cols) == 6 else 1.0
        key = (fits(word, phones), prob)
        if word not in best or key > best[word][0]:
            best[word] = (key, phones)
    lines = [f"{w}\t{' '.join(p)}" for w, (_, p) in sorted(best.items())]
    out = os.path.join(ROOT, "public", "data", "french.txt.gz")
    with open(out, "wb") as f:
        f.write(gzip.compress(("\n".join(lines) + "\n").encode("utf-8"), 9, mtime=0))
    print(f"{out}: {len(lines)} words, {os.path.getsize(out) // 1024} KB")


if __name__ == "__main__":
    main()
