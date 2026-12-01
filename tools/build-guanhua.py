#!/usr/bin/env python3
"""正音: build the Mandarin regions' own readings of Han characters (the Tone page's Select knob:
西南, 中原, 東北; 사용자 지정 2026-12-01: 성조뿐 아니라 독음도 그 지역 것으로).

Usage: python3 tools/build-guanhua.py   (downloads the pinned tables below, or reads them from the
       directory in MCPDICT_TABLES; needs `pip install opencc-python-reimplemented`)
Output: public/data/guan-xinan.txt.gz (成都), guan-zhongyuan.txt.gz (西安), guan-dongbei.txt.gz
(哈爾濱): lines "山<TAB>saⁿ1", the character and its readings there in the table's IPA, each with its
tone class at the end (1 陰平, 2 陽平, 3 上, 5 去), several joined by "/" (長 tʂʰaŋ2/tʂaŋ3): the engine
takes the one whose tone class is the one 北京's reading in the phrase has there
(jeongeum.rs, JeongeumHan::word), else the first.

A character's readings are in the table's order, but one the table marks literary ("=") comes
first and one it marks colloquial ("-") last (成都 家 tɕia1 before ka1: as 閩 reads the literary
ones). Neutral-tone readings (0) are left out: 北京's neutral syllables are sung as 北京's. The marks
are dropped. A simplified or traditional form is added where it isn't a character of its own in
the table.

Source: 漢字音典 (MCPDict, https://github.com/osfans/MCPDict, MIT): its 成都 table (from
《四川成都话音系词汇调查研究》), 西安 table and 哈爾濱 table (《哈尔滨市志》).
"""
import collections, gzip, os, re, unicodedata, urllib.request

from opencc import OpenCC

PIN = "d3698e53483fbd92fa56cf77125913d3f398efe4"
REGIONS = {"xinan": "成都", "zhongyuan": "西安", "dongbei": "哈爾濱"}
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LOCAL = os.environ.get("MCPDICT_TABLES")
t2s, s2t = OpenCC("t2s"), OpenCC("s2t")
RANK = {"=": 0, "": 1, "-": 2, "+": 2}

for name, table in REGIONS.items():
    if LOCAL:
        text = open(os.path.join(LOCAL, table + ".tsv"), encoding="utf8").read()
    else:
        url = f"https://raw.githubusercontent.com/osfans/MCPDict/{PIN}/tools/tables/output/{urllib.request.quote(table)}.tsv"
        text = urllib.request.urlopen(url).read().decode("utf8")
    readings = collections.defaultdict(list)
    for line in text.splitlines():
        cols = line.split("\t")
        if line.startswith("#") or len(cols) < 2 or len(cols[0]) != 1 or cols[0] == "□":
            continue
        m = re.fullmatch(r"(.+?)([1235])([=+-]?)", unicodedata.normalize("NFC", cols[1]))
        if m and (m.group(1) + m.group(2)) not in [r for r, _ in readings[cols[0]]]:
            readings[cols[0]].append((m.group(1) + m.group(2), RANK[m.group(3)]))
    chars = {c: "/".join(r for r, _ in sorted(rs, key=lambda x: x[1])) for c, rs in readings.items() if rs}
    known = set(chars)
    for c in list(chars):
        for other in (t2s.convert(c), s2t.convert(c)):
            if other != c and len(other) == 1 and other not in known:
                chars.setdefault(other, chars[c])
    out = os.path.join(ROOT, f"public/data/guan-{name}.txt.gz")
    with open(out, "wb") as f:
        f.write(gzip.compress(("\n".join(f"{c}\t{r}" for c, r in sorted(chars.items())) + "\n").encode("utf8"), mtime=0))
    print(f"{out}: {len(chars)} characters ({len(known)} in the {table} table), {os.path.getsize(out)} bytes")
