"""Move the finals under one compound vowel to the left, on the shipped face itself (no Noto download needed).

The same step as build_blocks.py's shift_finals (4b–4d): copies of the finals that follow the vowel's with-final form,
AMOUNT units to the left, chosen by a ccmp lookup with that vowel form as backtrack. build_blocks.py does it when the
face is rebuilt from Noto; this script does it on public/fonts/jeongeum-hangul.woff2 when Noto can't be fetched.

usage: shift_final.py in.woff2 out.woff2 AMOUNT VOWEL_JAMO... [--only FINAL_JAMO...] [--after INITIAL_JAMO...]
  A negative AMOUNT moves right. --after: only under these initials (the backtrack is then initial + vowel).
  e.g. shift_final.py jeongeum-hangul.woff2 new.woff2 150 119C 116E --only 11BC
       (ᆜ+ㅜ, the final ㅇ only, 0.15 em: user, 2026-12-03, ᄆᆜᅮᆼ "받침ㅇ이 너무 우측"; 0.25 em went too far)
       shift_final.py jeongeum-hangul.woff2 new.woff2 150 119C 116E --only 11B7 11AB 11AF 11BF
       (ᆜ+ㅜ, the finals ㅁ ㄴ ㄹ ㅋ, 0.15 em: user, 2026-12-09, Turkish Dalmışım ᄉᆜᅮᆷ "종성ㅁ이 우측으로 쏠려있다"; 0.25 em went too far)
       shift_final.py jeongeum-hangul.woff2 new.woff2 150 119C 116E --only 11C1 11C0 D7DD
       (the same for ㅍ ㅌ and the light ㄹ ퟝ, on the face the run above made: user, later that day)
       shift_final.py jeongeum-hangul.woff2 new.woff2 150 1161 --only 11AB+11F9
       (ㅏ, the double final ㄴㆆ, 0.15 em: user, 2026-12-14, 「라+종성ㄴㆆ … 우측으로 너무 치우쳐」; a double final is
       its two jamo joined by +; then 1166, 1169, 1162 the same, one run each: 렌ᇹ 콘ᇹ 앤ᇹ, the user the same day)
       shift_final.py jeongeum-hangul.woff2 new.woff2 -150 1166 --only 11AB+11F9 --after 1157
       (ㆄ+ㅔ, the double final ㄴㆆ back 0.15 em to the right: user, 2026-12-19, Hungarian fénykép ᅗᅦᆫᇹ 「종성이 왼쪽으로
       치우쳐 있다. 우측으로 0.15em」; the 12-14 move under ㅔ stays for every other initial, 렌ᇹ)
       shift_final.py jeongeum-hangul.woff2 new.woff2 -150 1161 --only 11AB+11F9 --after 112B
       (ㅸ+ㅏ the same, ᄫᅡᆫᇹ: user, the same evening)
       shift_final.py jeongeum-hangul.woff2 new.woff2 150 1175 --only 11AB+11F9
       (ㅣ, the double final ㄴㆆ, 0.15 em left as ㅏ's: user, 2026-12-20, 「시ㄴㆆ의 종성이 치우쳐 보인다」 after 다ㄴㆆ looked right)
  (2026-12-20: the face fb979bb shipped for the two runs above also moved ㄴㆆ under 16 vowels after every initial, 400
  syllables; they were redone on 99e2528's face, and diff_faces.py checks that only ᅗᅦᆫᇹ ᄫᅡᆫᇹ moved.)
  Run it on a face without the shift (the one before), or the moves add up. Another final under the same vowel
  (--only) is a separate run on the face as it is: each run moves only the finals it names.
"""
import sys, io
import uharfbuzz as hb
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables import otTables as ot
from fontTools.pens.recordingPen import RecordingPen
from fontTools.pens.t2CharStringPen import T2CharStringPen

src, dst, amount = sys.argv[1], sys.argv[2], int(sys.argv[3])
rest = sys.argv[4:]
after = None
if '--after' in rest:
    after = [int(x, 16) for x in rest[rest.index('--after') + 1:]]; rest = rest[:rest.index('--after')]
# a final: one jamo (11BC) or a double final, its two jamo joined by + (11AB+11F9, build_blocks.py's ㄴㆆ)
only = [[int(y, 16) for y in x.split('+')] for x in rest[rest.index('--only') + 1:]] if '--only' in rest else None
vowel = [int(x, 16) for x in (rest[:rest.index('--only')] if only else rest)]
f = TTFont(src)
order = list(f.getGlyphOrder())


def font_bytes():
    b = io.BytesIO(); flavor = f.flavor; f.flavor = None; f.save(b); f.flavor = flavor; return b.getvalue()


def shaper():
    face = hb.Face(font_bytes()); font = hb.Font(face)
    names = TTFont(io.BytesIO(font_bytes())).getGlyphOrder()
    def shape(cps):
        buf = hb.Buffer(); buf.add_codepoints(cps); buf.guess_segment_properties(); hb.shape(font, buf, {})
        return [names[i.codepoint] for i in buf.glyph_infos]
    return shape


FINALS = [c for c in range(0x11A8, 0x1200)] + [c for c in range(0xD7CB, 0xD7FC)]
PAIRS = [(0x11EB, 0x11AB), (0x11EB, 0x11AF), (0x11EB, 0x11B7), (0x11EB, 0x11BC), (0x11EB, 0x11AE), (0x11EB, 0x11C0),
         (0x11C2, 0x11A8), (0x11AB, 0x11F9), (0x11F9, 0x11AB), (0x11F9, 0x11AF)]       # build_blocks.py's ten double finals
INITIALS = [0x1106, 0x1100, 0x110B, 0x1112, 0x110A]                                   # ㅁ ㄱ ㅇ ㅎ ㅆ: the final's form may differ by initial

shape = shaper()
vjj = None
finals = set()
lead = set()                                                                          # --after: the initials' forms here
for ini in (after or INITIALS):
    for t in (only if only else [[c] for c in FINALS] + [list(p) for p in PAIRS]):
        out = shape([ini] + vowel + t)
        if len(out) != 3: continue
        if vjj is None: vjj = out[1]
        if out[1] == vjj:
            finals.add(out[2])
            if after: lead.add(out[0])
assert vjj, 'the vowel did not shape as one glyph over a final'
print('vowel form', vjj, '; finals after it:', len(finals))

# copies, AMOUNT units left
gs = f.getGlyphSet(); top = f['CFF '].cff.topDictIndex[0]; cs = top.CharStrings
for n in order: cs[n]
top.FDSelect.gidArray = list(top.FDSelect.gidArray)
free = (('cid%05d' % c) for c in range(60000, 65535) if 'cid%05d' % c not in gs)
moved = {}
for v in sorted(finals, key=order.index):
    r = RecordingPen(); gs[v].draw(r)
    if not r.value: continue
    name = next(free); fd = top.FDSelect[f.getGlyphID(v)]; priv = top.FDArray[fd].Private; adv = f['hmtx'][v][0]
    pen = T2CharStringPen(None if adv == priv.defaultWidthX else adv - priv.nominalWidthX, None)
    xs = []
    for op, a in r.value:
        a = tuple((x - amount, y) for x, y in a); xs += [p[0] for p in a]
        getattr(pen, op)(*a)
    cs.charStringsIndex.append(pen.getCharString(priv, top.GlobalSubrs)); cs.charStrings[name] = len(cs.charStringsIndex) - 1
    top.charset.append(name); top.FDSelect.gidArray.append(fd); order.append(name)
    f['hmtx'][name] = (adv, int(min(xs))); f['vmtx'][name] = f['vmtx'][v]
    moved[v] = name
f.setGlyphOrder(order)
gid = {n: i for i, n in enumerate(order)}

g = f['GSUB'].table; L = g.LookupList.Lookup
def cov(gl):
    c = ot.Coverage(); c.glyphs = sorted(set(gl), key=gid.__getitem__); return c
def add_lookup(kind, sub):
    l = ot.Lookup(); l.LookupType = kind; l.LookupFlag = 0; l.SubTable = [sub]; l.SubTableCount = 1
    L.append(l); g.LookupList.LookupCount = len(L); return len(L) - 1
ss = ot.SingleSubst(); ss.mapping = dict(moved); k = add_lookup(1, ss)
st = ot.ChainContextSubst(); st.Format = 3
st.BacktrackCoverage = [cov([vjj])] + ([cov(lead)] if after else []); st.BacktrackGlyphCount = len(st.BacktrackCoverage)
st.InputCoverage = [cov(moved)]; st.InputGlyphCount = 1; st.LookAheadCoverage = []; st.LookAheadGlyphCount = 0
rec = ot.SubstLookupRecord(); rec.SequenceIndex = 0; rec.LookupListIndex = k; st.SubstLookupRecord = [rec]; st.SubstCount = 1
cc = [fr for fr in g.FeatureList.FeatureRecord if fr.FeatureTag == 'ccmp'][0].Feature
cc.LookupListIndex.append(add_lookup(6, st)); cc.LookupCount = len(cc.LookupListIndex)

f.flavor = 'woff2'; f.save(dst)
# check: the final under the vowel is a moved copy; other vowels' finals are not
f = TTFont(dst); shape = shaper()
probe = only[0] if only else [0x11BC]                  # a final this run moved
ini = (after or [0x1106])[0]
got = shape([ini] + vowel + probe)
assert got[2] in moved.values(), got
if after: assert shape([0x1106] + vowel + probe)[2] not in moved.values()   # not under another initial
print('%s + vowel + %s ->' % (chr(ini), ''.join(map(chr, probe))), got, '; ᄆ + vowel + same ->', shape([0x1106] + vowel + probe), '; ᄆᆗᆼ ->', shape([0x1106, 0x1197, 0x11BC]), '; saved', dst)
