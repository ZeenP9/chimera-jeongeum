#!/usr/bin/env python3
"""正音: build a Cantonese lexicon for Han characters (the Tone page's Select knob, 越 Cantonese).

Usage: python3 tools/build-cantonese.py   (downloads the pinned sources below; needs
       `pip install opencc-python-reimplemented` for the simplified forms)
Output: public/data/cantonese.txt.gz, in the shape of public/data/mandarin.txt.gz: lines
"國<TAB>gwok3" (each character's most common reading, in Jyutping with its tone 1-6) and
"銀行<TAB>ngan4 hong4" (words whose reading differs from their characters' own, which is what
decides a polyphone: 行 alone is haang4).

A character's reading is the one rime-cantonese weighs highest (an unmarked reading is 100 %).
Where several tie (行 haang4 / hang4 / hong4, all 5 %), Unicode's kCantonese reading decides if
it is one of them, else the first listed. Traditional characters are the keys; a simplified
form (国) is added where it isn't a character of its own in the source. A word's simplified
spelling is added the same way.

Sources: rime-cantonese (CanCLID, CC BY 4.0), jyut6ping3.chars.dict.yaml and
jyut6ping3.words.dict.yaml; Unicode's Unihan_Readings.txt (kCantonese), for ties only.
"""
import gzip, io, os, re, urllib.request, zipfile

from opencc import OpenCC

RIME = "https://raw.githubusercontent.com/rime/rime-cantonese/259f0e48bba840c3a2e0d117539e96937f3d89bc"
UNIHAN = "https://www.unicode.org/Public/18.0.0/ucd/Unihan.zip"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
SYLLABLE = re.compile(r"[a-z]+[1-6]")
t2s = OpenCC("t2s")


def get(url):
    return urllib.request.urlopen(url).read()


def rows(name):
    body = get(f"{RIME}/{name}").decode("utf8").split("\n...\n", 1)[1]
    for line in body.split("\n"):
        cols = line.split("\t")
        if line.startswith("#") or len(cols) < 2:
            continue
        weight = float(cols[2].rstrip("%")) if len(cols) > 2 and cols[2].endswith("%") else 100.0
        yield cols[0], cols[1], weight


def unihan():
    local = os.environ.get("UNIHAN_READINGS")  # a local Unihan_Readings.txt, where unicode.org can't be reached
    text = open(local, encoding="utf8").read() if local else zipfile.ZipFile(io.BytesIO(get(UNIHAN))).read("Unihan_Readings.txt").decode("utf8")
    out = {}
    for line in text.splitlines():
        cols = line.split("\t")
        if len(cols) == 3 and cols[1] == "kCantonese":
            out[chr(int(cols[0][2:], 16))] = cols[2].split(" ")[0]
    return out


customary = unihan()
readings = {}
for c, r, w in rows("jyut6ping3.chars.dict.yaml"):
    if len(c) == 1 and SYLLABLE.fullmatch(r):
        readings.setdefault(c, []).append((r, w))
chars = {}
for c, rs in readings.items():
    top = max(w for _, w in rs)
    tied = [r for r, w in rs if w == top]
    chars[c] = customary[c] if customary.get(c) in tied else tied[0]
# 正讀 where rime-cantonese weighs a colloquial reading higher (user, 2026-12-03: 媚 is mei6; every word with 媚 reads mei6)
OVERRIDE = {"媚": "mei6"}
chars.update(OVERRIDE)
for c in list(chars):
    s = t2s.convert(c)
    if s != c and s not in readings:
        chars.setdefault(s, chars[c])

words = {}
for w, r, _ in rows("jyut6ping3.words.dict.yaml"):
    syls = r.split(" ")
    if len(w) < 2 or len(w) != len(syls) or not all(SYLLABLE.fullmatch(s) for s in syls) or not all(c in chars for c in w):
        continue
    if any(chars[c] != s for c, s in zip(w, syls)):
        words.setdefault(w, r)
for w in list(words):
    s = t2s.convert(w)
    if s != w and len(s) == len(w):
        words.setdefault(s, words[w])

lines = [f"{c}\t{r}" for c, r in sorted(chars.items())] + [f"{w}\t{r}" for w, r in sorted(words.items())]
out = os.path.join(ROOT, "public/data/cantonese.txt.gz")
with open(out, "wb") as f:
    f.write(gzip.compress(("\n".join(lines) + "\n").encode("utf8"), mtime=0))
print(f"{out}: {len(chars)} characters, {len(words)} words, {os.path.getsize(out)} bytes")
