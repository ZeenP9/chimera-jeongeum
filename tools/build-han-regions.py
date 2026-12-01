#!/usr/bin/env python3
"""正音: build the regional tone classes of Han characters for the Tone page's Select knob.

Usage: python3 tools/build-han-regions.py   (downloads the pinned table below; needs
       `pip install opencc-python-reimplemented` for the simplified forms of its characters)
Output: public/data/han-dongbei.txt.gz, han-xinan.txt.gz and han-zhongyuan.txt.gz, lines "克<TAB>41": the character, the
tone the Mandarin lexicon (public/data/mandarin.txt.gz) reads it with, and the tone class it has in
東北官話 (Harbin), 西南官話 (Chengdu, where the old checked-tone characters are 陽平: 國 一 不 六)
or 中原官話 (Xi'an, where most of them are 陰平: 一 六 日 月).
Tones are numbered as the lexicon numbers them: 1 陰平, 2 陽平, 3 上, 4 去.

Only the characters whose class differs are listed, so a character not listed keeps the lexicon's
tone. A character is listed when the region's table gives it one tone class only and the lexicon's
most common reading has another. Characters with several readings there are left as the lexicon
reads them (which reading goes with which Beijing reading isn't in the table), and so are
neutral-tone readings.

Source: 漢字音典 (MCPDict, https://github.com/osfans/MCPDict, MIT): its 哈爾濱 table, entered from
《哈尔滨市志》, its 成都 table, from 《四川成都话音系词汇调查研究》, and its 西安 table. The tables mark tone classes
1 陰平, 2 陽平, 3 上, 5 去, 0 輕聲.
"""
import collections, gzip, os, re, urllib.request

from opencc import OpenCC

PIN = "d3698e53483fbd92fa56cf77125913d3f398efe4"
REGIONS = {"dongbei": "哈爾濱", "xinan": "成都", "zhongyuan": "西安"}
CLASS = {"1": 1, "2": 2, "3": 3, "5": 4}
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
t2s = OpenCC("t2s")

lexicon = {}
with gzip.open(os.path.join(ROOT, "public/data/mandarin.txt.gz"), "rt", encoding="utf8") as f:
    for line in f:
        w, py = line.rstrip("\n").split("\t")
        if len(w) == 1 and py[-1] in "1234":
            lexicon[w] = int(py[-1])

for name, table in REGIONS.items():
    url = f"https://raw.githubusercontent.com/osfans/MCPDict/{PIN}/tools/tables/output/{urllib.request.quote(table)}.tsv"
    text = urllib.request.urlopen(url).read().decode("utf8")
    classes = collections.defaultdict(set)
    for line in text.splitlines():
        cols = line.split("\t")
        if line.startswith("#") or len(cols) < 2 or len(cols[0]) != 1:
            continue
        m = re.search(r"(\d)$", cols[1])
        if not m:
            continue
        # a neutral-tone reading (0) still counts as a second reading of the character
        for c in {cols[0], t2s.convert(cols[0])}:
            classes[c].add(CLASS.get(m.group(1), 0))
    lines = []
    for c in sorted(classes):
        (cls,) = classes[c] if len(classes[c]) == 1 else (0,)
        if cls and c in lexicon and lexicon[c] != cls:
            lines.append(f"{c}\t{lexicon[c]}{cls}")
    out = os.path.join(ROOT, f"public/data/han-{name}.txt.gz")
    with open(out, "wb") as f:
        # mtime 0: the same input makes the same file
        f.write(gzip.compress(("\n".join(lines) + "\n").encode("utf8"), mtime=0))
    print(f"{out}: {len(lines)} characters of {len(classes)} in the table, {os.path.getsize(out)} bytes")
