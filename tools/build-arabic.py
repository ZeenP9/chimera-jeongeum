#!/usr/bin/env python3
"""正音: build the Arabic word table (Arabic script → ALA-LC romanization).

Usage: python3 tools/build-arabic.py [path/to/size1.0.tsv]   (downloads the pinned table when no path is given)
Output: public/data/arabic.txt.gz, lines "حبيبي<TAB>ḥabībī": an unvowelled Arabic word and the romanization
library catalogues gave it most often, in lower case. The romanization writes the short vowels the script
leaves out, which is what the Arabic front end needs; its two readings (standard Arabic, Cairo Arabic) are
made from it by rule, so this one table serves both.

Kept: words written in Arabic letters only, whose romanization uses only the ALA-LC letters. The key is
normalized the way a lyric is before it is looked up (`key` below): vowel marks, shadda and tatweel are
dropped, and the Persian forms of kāf, hāʼ and yāʼ become the Arabic ones. Where two source words fall
together, the more frequent romanization is kept. Numbers, punctuation and Latin-script entries are left out.
A word ending in tāʼ marbūṭah is given its pausal form: the source has some 2,700 of them in the construct form
(مدرسة "madrasat"), and a lyric's word standing alone is read madrasah.

tools/arabic-extra.tsv, hand corrections, is read last and replaces the source's answer for the same word.

Source: CAMeL Lab, New York University Abu Dhabi, Arabic_ALA-LC_Romanization
(https://github.com/CAMeL-Lab/Arabic_ALA-LC_Romanization, BSD 3-Clause), demo/models/mle/size1.0.tsv:
the "MLE Simple" model of Eryani & Habash (2021), Automatic Romanization of Arabic Bibliographic Records.
"""
import gzip, os, re, sys, unicodedata, urllib.request

PIN = "af2e9be4ef6cc0ddb2d926594d83fd81df7ae031"
URL = f"https://raw.githubusercontent.com/CAMeL-Lab/Arabic_ALA-LC_Romanization/{PIN}/demo/models/mle/size1.0.tsv"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")

MARKS = re.compile("[ً-ْٰـ]")  # fatḥatān … sukūn, dagger alif, tatweel
FORMS = str.maketrans({"ک": "ك", "ھ": "ه", "ی": "ي", "ٱ": "ا"})
LETTERS = re.compile("[ء-غف-يپچڤگ]+")  # Arabic letters, and پ چ ڤ گ
# ALA-LC: the plain letters, the long vowels, alif maqṣūrah's á, the dotted consonants, ʻayn, hamza, the prime
# that keeps two letters from reading as a digraph (adʹham), and the hyphen after the article and the particles.
# c only in ch (چ: qubānchī). No e, o, x or other c: a romanization with one is not ALA-LC but a name in its
# own spelling (أرسطوطاليس "aristotle") or a cataloguer's English (محدد "identified", كذا "sic")
ROMAN = re.compile("(?:ch|[abdfghijklmnpqrstuvwyzāīūáḥṣḍṭẓʻʼʹ-])+")


def key(word):
    """An Arabic word as the table spells it: the same normalization the front end gives a lyric's word."""
    return MARKS.sub("", unicodedata.normalize("NFC", word)).translate(FORMS)


def roman(r):
    r = unicodedata.normalize("NFC", r).lower().replace("ʿ", "ʻ").replace("ʾ", "ʼ")
    return r.strip("-")


def main():
    if len(sys.argv) > 1:
        text = open(sys.argv[1], encoding="utf8").read()
    else:
        text = urllib.request.urlopen(URL).read().decode("utf8")
    best = {}
    for line in text.splitlines()[1:]:
        cols = line.split("\t")
        if len(cols) != 3 or not cols[2].isdigit():
            continue
        k, r, n = key(cols[0]), roman(cols[1]), int(cols[2])
        if not LETTERS.fullmatch(k) or not ROMAN.fullmatch(r) or not re.search("[aiuāīūá]", r):
            continue
        if k.endswith("\u0629") and r.endswith(("at", "āt")):  # حياة ḥayāt → ḥayāh too
            r = r[:-1] + "h"
        if k not in best or n > best[k][1]:
            best[k] = (r, n)
    extra = 0
    for line in open(os.path.join(ROOT, "tools", "arabic-extra.tsv"), encoding="utf8"):
        cols = line.rstrip("\n").split("\t")
        if line.startswith("#") or len(cols) < 2:
            continue
        k, r = key(cols[0]), roman(cols[1])
        assert LETTERS.fullmatch(k) and ROMAN.fullmatch(r), line
        best[k] = (r, 0)
        extra += 1
    out = os.path.join(ROOT, "public", "data", "arabic.txt.gz")
    body = "".join(f"{k}\t{best[k][0]}\n" for k in sorted(best))
    with open(out, "wb") as f:
        # mtime 0 and no file name, so the same table always builds the same bytes
        with gzip.GzipFile(filename="", mode="wb", fileobj=f, compresslevel=9, mtime=0) as g:
            g.write(body.encode("utf8"))
    print(f"{len(best)} words ({extra} from arabic-extra.tsv), {len(body.encode('utf8'))} bytes, {os.path.getsize(out)} gzipped → {out}")


if __name__ == "__main__":
    main()
