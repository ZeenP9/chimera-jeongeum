#!/usr/bin/env python3
"""正音: build a Southern Min lexicon for Han characters (the Tone page's Select knob, 閩 Min).

Usage: python3 tools/build-minnan.py   (downloads the pinned tables below, or reads them from the
       directory in MCPDICT_TABLES; needs `pip install opencc-python-reimplemented` for the
       simplified forms of their characters)
Output: public/data/minnan.txt.gz, lines "國<TAB>kok7": the character and ONE reading, its
literary one (文讀; 사용자 지정 2026-12-01: 백독은 싣지 않는다), in the table's IPA with its tone
class at the end (臺北: 1 陰平 44, 2 陽平 24, 3 上 53, 5 陰去 11, 6 陽去 33, 7 陰入 32, 8 陽入 4).

The 臺北 table is the base (of the three it marks the most literary readings); a character it lacks
is read from the 漳州 table, then the 泉州 one, with 陽上 (4), which 臺北 does not have, as 陽去 (6).
Which reading of a character is the literary one, in this order:
  1. the one the table marks literary ("=");
  2. not one it marks colloquial ("-", "+");
  3. not one with the shape of a colloquial reading: a nasal vowel (suã), a syllabic nasal (tŋ̍),
     a glottal-stop ending (oʔ);
  4. the one whose initial and rhyme stand on the literary side of the pairs the tables do mark:
     where they mark a character's oŋ literary and its aŋ colloquial more often than the other way
     round (東 toŋ= taŋ-), an unmarked 黨 taŋ / toŋ is toŋ. Counted over all three tables, the
     initial and the rhyme each (compared with ian/iat as ien/iet, ɛ as e, 4 as 6);
  5. the one another of the three tables marks literary for the same character;
  6. the first listed.
The marks are dropped. A simplified or traditional form is added where it isn't a character of its
own in the tables.

Sources: 漢字音典 (MCPDict, https://github.com/osfans/MCPDict, MIT): its 臺北, 漳州 and 泉州 tables.
"""
import collections, gzip, os, re, sys, unicodedata, urllib.request

from opencc import OpenCC

PIN = "d3698e53483fbd92fa56cf77125913d3f398efe4"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
LOCAL = os.environ.get("MCPDICT_TABLES")
t2s, s2t = OpenCC("t2s"), OpenCC("s2t")


def table(name):
    """character → [(reading, mark)] in the table's order, the 陽上 class as 陽去."""
    if LOCAL:
        text = open(os.path.join(LOCAL, name + ".tsv"), encoding="utf8").read()
    else:
        url = f"https://raw.githubusercontent.com/osfans/MCPDict/{PIN}/tools/tables/output/{urllib.request.quote(name)}.tsv"
        text = urllib.request.urlopen(url).read().decode("utf8")
    readings = collections.defaultdict(list)
    for line in text.splitlines():
        cols = line.split("\t")
        if line.startswith("#") or len(cols) < 2 or len(cols[0]) != 1 or cols[0] == "□":
            continue
        m = re.fullmatch(r"(.+?)([1-8])([=+-]?)", unicodedata.normalize("NFC", cols[1]))
        if m:
            r = (m.group(1) + ("6" if m.group(2) == "4" else m.group(2)), m.group(3))
            if r not in readings[cols[0]]:
                readings[cols[0]].append(r)
    return readings


def colloquial_shape(r):
    d = unicodedata.normalize("NFD", r)
    return "̃" in d or "̍" in d or "̩" in d or "ʔ" in d


def key(r):
    """A reading as the other tables would spell it, to compare across them."""
    return r.replace("ian", "ien").replace("iat", "iet").replace("ɛ", "e")


def candidates(rs):
    """The readings left after rules 1 to 3, and the rule that decided."""
    lit = [r for r, m in rs if m == "="]
    if lit:
        return lit, 1
    plain = [r for r, m in rs if m == ""]
    if not plain:
        return [r for r, _ in rs], 2
    shaped = [r for r in plain if not colloquial_shape(r)]
    return (shaped, 3) if shaped else (plain, 3)


INITIALS = ["tsʰ", "ts", "dz", "pʰ", "tʰ", "kʰ", "p", "t", "k", "b", "ɡ", "m", "n", "ŋ", "l", "s", "h", "z"]


def parts(r):
    """(initial, rhyme) of a reading, the tone left out."""
    body = key(r)[:-1]
    ini = next((i for i in INITIALS if body.startswith(i)), "")
    return ini, body[len(ini):]


tables = {n: table(n) for n in ("臺北", "漳州", "泉州")}
# how often the tables mark x literary beside y colloquial in one character: [0] initials, [1] rhymes
marked_pairs = (collections.Counter(), collections.Counter())
for t in tables.values():
    for rs in t.values():
        for lit in {parts(r) for r, m in rs if m == "="}:
            for col in {parts(r) for r, m in rs if m in ("-", "+")}:
                for k in (0, 1):
                    if lit[k] != col[k]:
                        marked_pairs[k][(lit[k], col[k])] += 1


def literary_side(a, b):
    """> 0 when the marked pairs put reading a's initial and rhyme on the literary side of b's."""
    pa, pb = parts(a), parts(b)
    return sum(marked_pairs[k][(pa[k], pb[k])] - marked_pairs[k][(pb[k], pa[k])] for k in (0, 1) if pa[k] != pb[k])


counts = collections.Counter()
left = []


def pick(c, name):
    rs = tables[name][c]
    cands, rule = candidates(rs)
    if len(cands) == 1:
        counts["only one reading" if len(rs) == 1 else f"rule {rule}"] += 1
        return cands[0]
    scores = [sum(literary_side(a, b) for b in cands if b != a) for a in cands]
    best = max(scores)
    if best > 0 and scores.count(best) == 1:
        counts["rule 4"] += 1
        return cands[scores.index(best)]
    marked = {key(r) for other in tables if other != name for r, m in tables[other].get(c, []) if m == "="}
    agreed = [r for r in cands if key(r) in marked]
    if agreed:
        counts["rule 5"] += 1
        return agreed[0]
    counts["rule 6"] += 1
    left.append(f"{c}:{'/'.join(cands)}")
    return cands[0]


chars, source = {}, collections.Counter()
for name in ("臺北", "漳州", "泉州"):
    for c in tables[name]:
        if c not in chars:
            chars[c] = pick(c, name)
            source[name] += 1
known = set().union(*tables.values())
for c in list(chars):
    for other in (t2s.convert(c), s2t.convert(c)):
        if other != c and len(other) == 1 and other not in known:
            chars.setdefault(other, chars[c])
out = os.path.join(ROOT, "public/data/minnan.txt.gz")
with open(out, "wb") as f:
    f.write(gzip.compress(("\n".join(f"{c}\t{r}" for c, r in sorted(chars.items())) + "\n").encode("utf8"), mtime=0))
print(f"{out}: {len(chars)} characters ({dict(source)}), {os.path.getsize(out)} bytes")
print("decided by:", dict(sorted(counts.items())))
if "--pairs" in sys.argv:
    print("rhymes:", " ".join(f"{a}>{b}:{n}" for (a, b), n in marked_pairs[1].most_common(40)))
    print("initials:", " ".join(f"{a}>{b}:{n}" for (a, b), n in marked_pairs[0].most_common(20)))
if "--left" in sys.argv:
    print(" ".join(left))
