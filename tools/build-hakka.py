#!/usr/bin/env python3
"""正音: build a Hakka lexicon for Han characters (the Tone page's Select knob, 客家 Hakka).

Usage: python3 tools/build-hakka.py   (downloads the pinned table below; needs
       `pip install opencc-python-reimplemented` for the simplified forms of its characters)
Output: public/data/hakka.txt.gz, lines "國<TAB>kuet7": the character and its reading in Meixian
Hakka, in the table's IPA with its tone class at the end (1 陰平 44, 2 陽平 11, 3 上 31, 5 去 53,
7 陰入 1, 8 陽入 5).

One reading a character (사용자 지정 2026-12-01): the 梅縣 table's, and for a character it lacks
(人, 那: 290 of the 3,500 common characters) the 臺灣四縣腔 table's, respelt the way the 梅縣 table
writes the same sounds (tɕ tɕʰ ɕ → ts tsʰ s; ɨ → ɿ, or ə before a coda; ieu → iau; ie → iai;
ien iet → ian iat after k kʰ ŋ h or no initial; iem iep → iam iap; ŋ̍ → n̩). Its tone class is kept
and sung with 梅縣's value for that class. Where a table gives several readings, a literary one
(marked "=") goes before an unmarked one, and that before a colloquial one (marked "-", "+");
among equals, the first listed. The marks are dropped. A simplified form (国) is added where it
isn't a character of its own in either table.

Sources: 漢字音典 (MCPDict, https://github.com/osfans/MCPDict, MIT): its 梅縣 table, entered from
《梅县话音档》 and 《梅县方言词典》, and its 臺灣四縣腔 table, from 《臺灣客語辭典》.
"""
import collections, gzip, os, re, urllib.request

from opencc import OpenCC

PIN = "d3698e53483fbd92fa56cf77125913d3f398efe4"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
t2s = OpenCC("t2s")

RANK = {"=": 0, "": 1, "-": 2, "+": 2}


def table(name):
    url = f"https://raw.githubusercontent.com/osfans/MCPDict/{PIN}/tools/tables/output/{urllib.request.quote(name)}.tsv"
    readings = collections.defaultdict(list)
    for line in urllib.request.urlopen(url).read().decode("utf8").splitlines():
        cols = line.split("\t")
        if line.startswith("#") or len(cols) < 2 or len(cols[0]) != 1 or cols[0] == "□":
            continue
        m = re.fullmatch(r"(.+?[123578])([=+-]?)", cols[1])
        if m:
            readings[cols[0]].append((m.group(1), RANK[m.group(2)]))
    return {c: min(rs, key=lambda r: r[1])[0] for c, rs in readings.items()}


def as_meixian(r):
    """A 四縣 reading in the 梅縣 table's spelling."""
    body, tone = r[:-1], r[-1]
    body = body.replace("ŋ\u030d", "n\u0329").replace("tɕʰ", "tsʰ").replace("tɕ", "ts").replace("ɕ", "s")
    body = re.sub(r"ɨ(?=[mnptkŋ])", "ə", body).replace("ɨ", "ɿ")
    body = body.replace("ieu", "iau").replace("iem", "iam").replace("iep", "iap")
    body = re.sub(r"ie$", "iai", body)
    body = re.sub(r"^(kʰ|k|ŋ|h|)ie([nt])$", r"\1ia\2", body)
    return body + tone


meixian, sixian = table("梅縣"), table("臺灣四縣腔")
chars = dict(meixian)
borrowed = {c: as_meixian(r) for c, r in sixian.items() if c not in meixian}
chars.update(borrowed)
for c in list(chars):
    s = t2s.convert(c)
    if s != c and s not in meixian and s not in sixian:
        chars.setdefault(s, chars[c])
out = os.path.join(ROOT, "public/data/hakka.txt.gz")
with open(out, "wb") as f:
    f.write(gzip.compress(("\n".join(f"{c}\t{r}" for c, r in sorted(chars.items())) + "\n").encode("utf8"), mtime=0))
print(f"{out}: {len(chars)} characters ({len(meixian)} from 梅縣, {len(borrowed)} from 四縣), {os.path.getsize(out)} bytes")
