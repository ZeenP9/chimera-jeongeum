"""The 正音 face (public/fonts/jeongeum-hangul.woff2): Noto Sans CJK KR (SIL OFL), its Hangul blocks, with two changes.

1. ㆍ+ㅐ (and ㆍ+ㅏ+ㅣ) compose into one block (æ: ᄋᆞᅢ, ᄏᆞᅢᇀ). (The ㅐ was first widened toward the initial, 40 / 25 units: fine
   large, but at the chips' 12 px the two touched. User, 2026-12-01: too close. Now 0 / -25.) Three glyphs cloned after Noto's own ㆍㅔ (U+D7C6: the lone
   letter, the form without a final, the form with one): its ㆍ with Noto's ㅐ, and ㆍㅐ named wherever GSUB names ㆍㅔ.
2. The initials stacked on ㅇ (ᄛ ㅱ ㅸ ㅹ ㆄ) before ퟅ ᆟ ퟆ ㆎ ㆍㅐ without a final: Noto squeezes them into the upper left to
   leave room for the ㆍ, which makes these five tiny. Here the small form is stretched downward from its top until ㅱ is
   BIG_HEIGHT units tall (user, 2026-11-30: 480; Noto's 360, the full-size initial's 563), and ᆟ ㆎ after them have their ㆍ at
   the height of ㆍㅐ's. With a final nothing changes: the finals leave no room.

Nothing else moves: every other L V (T) sequence and every modern syllable shapes as in the untouched subset (checked over
all 1,638,750 old-Hangul sequences with HarfBuzz).

To rebuild (needs fonttools, brotli, uharfbuzz):
  curl -sSfL -o noto.otf https://github.com/notofonts/noto-cjk/raw/main/Sans/OTF/Korean/NotoSansCJKkr-Regular.otf
  pyftsubset noto.otf --unicodes="U+1100-11FF,U+302E-302F,U+3130-318F,U+A960-A97F,U+AC00-D7A3,U+D7B0-D7FF,U+25CC" \
      --layout-features='*' --output-file=base.otf
  python3 build.py base.otf out.otf 0 -25 big         # ㅐ in ㆍㅐ: Noto's width without a final, its left stem 25 units right with one
  python3 build_blocks.py out.otf final.otf 130 0.8    # compound vowels and double finals; under ㆍㅐ the final 130 units left,
                                                       # before ㆍㅐ without a final the initial at 80 % width: see that file
  python3 z_letter.py final.otf final.otf             # the Turkish word-final z letter (ᅀ + filler as one glyph): see that file
To choose a value by eye, put the candidates side by side on the font test page first (make_fonttest.py -> public/fonttest/, the
site's /fonttest/): on the 12 px chips a pixel is about 0.044 em, so values closer than that cannot be told apart one push at a time.
After replacing public/fonts/jeongeum-hangul.woff2, change the ?v= in src/ui/styles.css to the first 8 characters of the new
file's md5 (md5sum): browsers keep the old font for ten minutes or more otherwise, and the user then judges the previous font.
Check a change on the real screen before judging it: paste panel.js into the deployed page's console (it draws the chips'
12 px text at fixed places), capture it there and in the working environment, and compare pixel for pixel. Windows draws
strokes about one device pixel fatter than headless Linux Chrome, so gaps come out a pixel narrower there (2026-12-01).
  then save final.otf as woff2 (fontTools: f.flavor = "woff2").
"""
import sys, copy
from fontTools.ttLib import TTFont
from fontTools.pens.recordingPen import RecordingPen
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.boundsPen import BoundsPen
src, dst, W_OPEN, W_CLOSED = sys.argv[1], sys.argv[2], int(sys.argv[3]), int(sys.argv[4])
BIG = len(sys.argv) > 5 and sys.argv[5] == 'big'   # larger initials for the letters stacked on ㅇ (ᄛ ㅱ ㅸ ㅹ ㆄ)
STACKED = (0x111B, 0x111D, 0x112B, 0x112C, 0x1157)
BIG_HEIGHT = 480
f = TTFont(src); gs = f.getGlyphSet(); cm = f.getBestCmap()
ARAEA, A, I, AE, EO = (cm[c] for c in (0x119E, 0x1161, 0x1175, 0x1162, 0x1165))
E_BASE = cm[0xD7C6]                       # ㆍㅔ, the model
g = f['GSUB'].table
def single(feature_lookup, glyph):        # the form a jamo takes: by which single substitution
    return g.LookupList.Lookup[feature_lookup].SubTable[0].mapping[glyph]
# vjmo: the chain lookups name the single substitutions (with a final / without)
vj = [fr for fr in g.FeatureList.FeatureRecord if fr.FeatureTag == 'vjmo'][0].Feature.LookupListIndex
subs = [g.LookupList.Lookup[i].SubTable[0].SubstLookupRecord[0].LookupListIndex for i in vj]
forms = {}
for s in subs:
    e, ae = single(s, E_BASE), single(s, AE)
    bp = BoundsPen(gs); gs[ae].draw(bp)
    forms['jj' if bp.bounds[1] > 0 else 'vn'] = (s, e, ae)
assert set(forms) == {'jj', 'vn'}, forms

def contours(name):
    r = RecordingPen(); gs[name].draw(r); out = []; cur = []
    for op, a in r.value:
        cur.append((op, a))
        if op == 'closePath': out.append(cur); cur = []
    return out
def dot_of(name):                         # the ㆍ: the one contour with curves
    return [c for c in contours(name) if any(op == 'curveTo' for op, _ in c)][0]
def stems_bottom(name):                   # the lowest y of the straight contours (ㅔ of ㆍㅔ)
    return min(p[1] for c in contours(name) if c is not dot_of(name) and not any(op == 'curveTo' for op, _ in c) for op, a in c for p in a)
def ae_shape(name, widen, bottom=None, dx=0):
    """ㅐ: its left stem moved `widen` units left (the bar grows); optionally both stems reach down to `bottom`"""
    (c,) = contours(name)
    xs = sorted({p[0] for op, a in c for p in a}); ys = sorted({p[1] for op, a in c for p in a})
    left = set(xs[:2]); low = [y for y in ys if y < ys[0] + 40]
    out = []
    for op, a in c:
        out.append((op, tuple(((x - widen if x in left else x) + dx, bottom if (bottom is not None and y in low) else y) for x, y in a)))
    return out
def shifted(c, dx):
    return [(op, tuple((x + dx, y) for x, y in a)) for op, a in c]

top = f['CFF '].cff.topDictIndex[0]; cs = top.CharStrings
order = list(f.getGlyphOrder())
def add(name, parts, like):
    fd = top.FDSelect[f.getGlyphID(like)]; priv = top.FDArray[fd].Private
    adv = f['hmtx'][like][0]
    pen = T2CharStringPen(None if adv == priv.defaultWidthX else adv - priv.nominalWidthX, None)
    for c in parts:
        for op, a in c: getattr(pen, op)(*a)
    ch = pen.getCharString(priv, top.GlobalSubrs)
    cs.charStringsIndex.append(ch); cs.charStrings[name] = len(cs.charStringsIndex) - 1
    top.charset.append(name); top.FDSelect.gidArray.append(fd)
    assert top.charset is not order
    order.append(name)
    xmin = min(p[0] for c in parts for op, a in c for p in a)
    f['hmtx'][name] = (adv, int(xmin)); f['vmtx'][name] = f['vmtx'][like]

_, e_vn, ae_vn = forms['vn']; _, e_jj, ae_jj = forms['jj']
bot = stems_bottom(e_jj)
free = [c for c in range(65000, 65535) if 'cid%05d' % c not in gs][:3]   # CID-keyed CFF: glyph names are cidNNNNN
G_BASE, G_VN, G_JJ = ('cid%05d' % c for c in free)
new = {E_BASE: G_BASE, e_vn: G_VN, e_jj: G_JJ}
print('new glyphs: ㆍㅐ', G_BASE, ' no final', G_VN, ' with final', G_JJ)
cs.charStringsIndex.items  # (force the index to load before appending)
for n in list(order): cs[n]
top.FDSelect.gidArray = list(top.FDSelect.gidArray)
add(G_VN, [dot_of(e_vn), ae_shape(ae_vn, W_OPEN)], e_vn)
add(G_JJ, [dot_of(e_jj), ae_shape(ae_jj, W_CLOSED, bot)], e_jj)
base_dx = f['hmtx'][E_BASE][0]            # the spacing form is the closed one moved into its own cell
add(G_BASE, [shifted(dot_of(e_jj), base_dx), ae_shape(ae_jj, W_CLOSED, bot, base_dx)], E_BASE)
big_vn = {}; big_jj = {}; G_JJ_LOW = None
if BIG:
    import uharfbuzz as hb
    face = hb.Face(hb.Blob.from_file_path(src)); hbf = hb.Font(face); src_order = TTFont(src).getGlyphOrder()
    def lead(s):
        b = hb.Buffer(); b.add_str(s); b.guess_segment_properties(); hb.shape(hbf, b); return src_order[b.glyph_infos[0].codepoint]
    def box(cs_):
        xs = [p[0] for c in cs_ for op, a in c for p in a]; ys = [p[1] for c in cs_ for op, a in c for p in a]
        return min(xs), min(ys), max(xs), max(ys)
    def fit(cs_, top, bottom):               # squeeze vertically into top..bottom (never stretch), top edges kept
        x0, y0, x1, y1 = box(cs_); k = min(1.0, (top - bottom) / (y1 - y0))
        return [[(op, tuple((x, round(top - (y1 - y) * k)) for x, y in a)) for op, a in c] for c in cs_]
    free2 = [c for c in range(65000, 65535) if 'cid%05d' % c not in gs and 'cid%05d' % c not in order]
    GAP = 34
    # without a final: the initial drawn for a plain ㅐ, lifted so that it clears the ㆍ
    dot = box([dot_of(e_vn)]); adv = f['hmtx'][e_vn][0]
    # (user, 2026-11-30) the small form stretched downward from its top until ㅱ is BIG_HEIGHT tall (Noto's is 360, the
    # full-size initial 563): one factor for all five letters
    m_small = box(contours(lead('\u111d\ud7c6'))); STRETCH = BIG_HEIGHT / (m_small[3] - m_small[1])
    print('stacked initials stretched x%.3f' % STRETCH)
    for u in STACKED:
        small, plain = lead(chr(u) + '\ud7c6'), lead(chr(u) + '\u1162')
        ytop = box(contours(small))[3]
        name = 'cid%05d' % free2.pop(0)
        add(name, [[(op, tuple((x, round(ytop - (ytop - y) * STRETCH)) for x, y in a)) for op, a in c] for c in contours(small)], small); big_vn[small] = name
    # the other vowels that take the same small initial (ퟅ ㆍㅏ, ᆟ ㆍㅓ, ퟆ ㆍㅔ, ㆎ ㆍㅣ) the same way. Where the ㆍ sits
    # higher than that of ㆍㅐ (ᆟ ㆎ), a form with the ㆍ at the height of ㆍㅐ's follows the larger initial
    def second(s):
        b = hb.Buffer(); b.add_str(s); b.guess_segment_properties(); hb.shape(hbf, b); return src_order[b.glyph_infos[1].codepoint]
    kin = []; lowered = {}
    for v in (0xD7C5, 0x119F, 0xD7C6, 0x11A1):
        assert lead('\u1157' + chr(v)) in big_vn, hex(v)
        vn = second('\u1157' + chr(v)); kin.append(vn)
        d = dot_of(vn); dy = dot[3] - box([d])[3]
        if dy < -5:
            name = 'cid%05d' % free2.pop(0)
            add(name, [[(op, tuple((x, y + dy) for x, y in a)) for op, a in d]] + [c for c in contours(vn) if c != d], vn); lowered[vn] = name
    # with a final: the ㆍ moves down to just above the tallest final, the initial takes the room that frees
    finals = set()
    for fr in g.FeatureList.FeatureRecord:
        if fr.FeatureTag == 'tjmo':
            for i in fr.Feature.LookupListIndex:
                st = g.LookupList.Lookup[i].SubTable[0]
                if any(e_jj in c.glyphs for c in st.BacktrackCoverage):
                    finals |= set(g.LookupList.Lookup[st.SubstLookupRecord[0].LookupListIndex].SubTable[0].mapping.values())
    ftop = max(box(contours(x))[3] for x in finals if contours(x))
    d = dot_of(e_jj); dbox = box([d]); drop = min(40, max(0, dbox[1] - (ftop + 18)))
    if drop >= 20:       # otherwise the finals leave no room below the ㆍ: the initial stays as Noto draws it
        low = [(op, tuple((x, y - drop) for x, y in a)) for op, a in d]
        G_JJ_LOW = 'cid%05d' % free2.pop(0)
        add(G_JJ_LOW, [low, ae_shape(ae_jj, W_CLOSED, bot)], e_jj)
        for u in STACKED:
            small, plain = lead(chr(u) + '\ud7c6\u11ab'), lead(chr(u) + '\u1162\u11ab')
            ytop = box(contours(small))[3]
            name = 'cid%05d' % free2.pop(0)
            add(name, fit(contours(plain), ytop, dbox[3] - drop + GAP), small); big_jj[small] = name
    print('big initials: finals reach', ftop, ' ㆍ lowered by', drop)
f.setGlyphOrder(order)

# --- GSUB: wherever a form of ㆍㅔ is named, name the matching form of ㆍㅐ
from fontTools.ttLib.tables import otTables as ot
gid = {n: i for i, n in enumerate(order)}
def grow(cov):
    add_ = [new[x] for x in cov.glyphs if x in new and new[x] not in cov.glyphs]
    cov.glyphs = sorted(cov.glyphs + add_, key=gid.__getitem__)
    return len(add_)
n_ctx = n_single = 0
for l in g.LookupList.Lookup:
    for st in l.SubTable:
        t = type(st).__name__
        if t == 'SingleSubst':
            for k, v in list(st.mapping.items()):
                if k in new: st.mapping[new[k]] = new[v]; n_single += 1
        elif t == 'ChainContextSubst':
            assert st.Format == 3
            for cov in list(st.BacktrackCoverage) + list(st.InputCoverage) + list(st.LookAheadCoverage): n_ctx += grow(cov)
        elif t == 'LigatureSubst':
            if ARAEA in st.ligatures and any(x.LigGlyph == E_BASE for x in st.ligatures[ARAEA]):
                def lig(comp):
                    x = ot.Ligature(); x.Component = comp; x.LigGlyph = G_BASE; x.CompCount = len(comp) + 1; return x
                ligs = st.ligatures[ARAEA] + [lig([A, I]), lig([AE])]      # ㆍ+ㅏ+ㅣ and ㆍ+ㅐ
                st.ligatures[ARAEA] = sorted(ligs, key=lambda x: -len(x.Component))   # longest first
                n_lig = 2
        else: raise SystemExit('unexpected ' + t)
# A final after ㆍ+ㅐ: HarfBuzz's Hangul shaper turns tjmo on only for the final of a plain <L, V, T>; in <L, V, V, T> the
# final gets no jamo feature at all. So the tjmo rule whose context is the with-final form of ㆍㅔ is repeated for ㆍㅐ
# under ccmp (on for every glyph), as a last lookup: by then vjmo has already put the vowel in its with-final form.
extra = []
def cov_of(glyphs):
    c = ot.Coverage(); c.glyphs = sorted(glyphs, key=gid.__getitem__); return c
def add_lookup(kind, sub):
    l = ot.Lookup(); l.LookupType = kind; l.LookupFlag = 0; l.SubTable = [sub]; l.SubTableCount = 1
    g.LookupList.Lookup.append(l); g.LookupList.LookupCount = len(g.LookupList.Lookup); return len(g.LookupList.Lookup) - 1
def swap(mapping, back=(), ahead=()):       # one glyph for another, in a context
    ss = ot.SingleSubst(); ss.mapping = dict(mapping); si = add_lookup(1, ss)
    st = ot.ChainContextSubst(); st.Format = 3
    st.BacktrackCoverage = [cov_of(back)] if back else []; st.BacktrackGlyphCount = len(st.BacktrackCoverage)
    st.InputCoverage = [cov_of(mapping)]; st.InputGlyphCount = 1
    st.LookAheadCoverage = [cov_of(ahead)] if ahead else []; st.LookAheadGlyphCount = len(st.LookAheadCoverage)
    r = ot.SubstLookupRecord(); r.SequenceIndex = 0; r.LookupListIndex = si; st.SubstLookupRecord = [r]; st.SubstCount = 1
    extra.append(add_lookup(6, st))
if BIG:
    swap(big_vn, ahead=[G_VN] + kin)                        # the initial before ㆍㅐ ퟅ ᆟ ퟆ ㆎ without a final
    swap(lowered, back=list(big_vn.values()))               # ᆟ ㆎ after it: the ㆍ lower
    if big_jj:
        swap(big_jj, ahead=[G_JJ])                          # the initial before ㆍㅐ with a final
        swap({G_JJ: G_JJ_LOW}, back=list(big_jj.values()))  # and its ㆍ, lower
n_before = len(extra)
for fr in g.FeatureList.FeatureRecord:
    if fr.FeatureTag != 'tjmo': continue
    for i in fr.Feature.LookupListIndex:
        st = g.LookupList.Lookup[i].SubTable[0]
        if not any(G_JJ in c.glyphs for c in st.BacktrackCoverage): continue
        n = copy.deepcopy(g.LookupList.Lookup[i]); t = n.SubTable[0]
        assert len(t.BacktrackCoverage) == 1 and not t.LookAheadCoverage
        t.BacktrackCoverage[0].glyphs = sorted([G_JJ] + ([G_JJ_LOW] if G_JJ_LOW else []), key=gid.__getitem__)
        g.LookupList.Lookup.append(n); g.LookupList.LookupCount = len(g.LookupList.Lookup); extra.append(len(g.LookupList.Lookup) - 1)
assert len(extra) == n_before + 1
for fr in g.FeatureList.FeatureRecord:
    if fr.FeatureTag == 'ccmp':
        fr.Feature.LookupListIndex += extra; fr.Feature.LookupCount = len(fr.Feature.LookupListIndex)
print('GSUB: ligatures', n_lig, 'single', n_single, 'context', n_ctx)
# --- GPOS (vertical writing only): the same adjustment as the model
for l in f['GPOS'].table.LookupList.Lookup:
    for st in l.SubTable:
        assert type(st).__name__ == 'SinglePos'
        hit = [x for x in st.Coverage.glyphs if x in new]
        if not hit: continue
        if st.Format == 2:
            vals = dict(zip(st.Coverage.glyphs, st.Value))
            for x in hit: vals[new[x]] = copy.deepcopy(vals[x])
            st.Coverage.glyphs = sorted(vals, key=gid.__getitem__); st.Value = [vals[x] for x in st.Coverage.glyphs]; st.ValueCount = len(st.Value)
        else: grow(st.Coverage)
# --- names
NAME, KO = 'Jeongeum Gothic', '정음고딕'
nm = f['name']
old0 = nm.getDebugName(0)
for r in list(nm.names):
    if r.nameID in (1, 4, 16, 17, 18, 3, 6): nm.removeNames(nameID=r.nameID)
for pid, eid, lid in ((3, 1, 0x409), (1, 0, 0)):
    nm.setName(old0 + ' Modified 2026 by 진현수 (ㆍ+ㅐ ligature added; initials ᄛ ㅱ ㅸ ㅹ ㆄ enlarged before ㆍ vowels). Based on Noto Sans CJK KR.' if pid == 3 else old0 + ' Modified 2026 (araea+ae ligature added; five stacked initials enlarged before araea vowels). Based on Noto Sans CJK KR.', 0, pid, eid, lid)
    nm.setName(NAME, 1, pid, eid, lid); nm.setName('Regular', 2, pid, eid, lid); nm.setName(NAME + ' Regular', 4, pid, eid, lid)
    nm.setName('JeongeumGothic-Regular', 6, pid, eid, lid); nm.setName('2.004;JeongeumGothic-Regular', 3, pid, eid, lid)
nm.setName(KO, 1, 3, 1, 0x412); nm.setName(KO + ' Regular', 4, 3, 1, 0x412)
cff = f['CFF '].cff; cff.fontNames = ['JeongeumGothic-Regular']
top.rawDict['CIDFontName'] = 'JeongeumGothic-Regular' if 'CIDFontName' in top.rawDict else top.rawDict.get('CIDFontName')
if hasattr(top, 'CIDFontName'): top.CIDFontName = 'JeongeumGothic-Regular'
f.save(dst)
print('saved', dst, len(order), 'glyphs')
