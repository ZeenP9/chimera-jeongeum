"""Second step for the 正音 face: on top of build.py's output, blocks that Unicode has no single letter for.

Finals (two conjoining finals typed one after the other):  ㅿㄴ ㅿㄹ ㅿㅁ ㅿㅇ ㅿㄷ ㅿㅌ  ㅎㄱ  ㄴㆆ  ㆆㄴ ㆆㄹ  ㅎㅎ
  (ㅎㅎ = the final ㆅ, which Unicode has no conjoining letter for: ᇂ+ᇂ typed. User, 2026-12-17)
Vowels (conjoining vowels typed one after the other):
  ㅡ+ㅐ            ㅐ to the right of ㅡ, as in ㅢ and ힻ (ㅡㅔ)
  ㅔ+ㅡ ㅐ+ㅡ      ㅡ under the vowel, as in ᅼ (ㅓㅡ) and ᆜ (ㅣㅡ)
  ㅗ+ㅡ            ㅡ under ㅗ, as in ᆂ (ㅗㅗ)
  ᆜ+ㅜ ퟃ+ㅜ ᆜ+ㅛ  the second vowel under the first, as in ퟃ (ㅣㅠ) and ퟂ (ㅣㅛ)
Typed after a modern syllable too (그+ㅐ, 베+ㅡ, 갛+ㄱ, 간+ㆆ): HarfBuzz has by then made the syllable one glyph, so closing
lookups under ccmp take it apart again. Shapes and why: the comments below, each marked with the user's decision it follows.
usage: build_blocks.py in.otf out.otf [FINAL_SHIFT [NARROW]]        (in.otf: build.py's output; the shipped font: 0 0.8)"""
import sys, copy, os
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables import otTables as ot
from fontTools.pens.recordingPen import RecordingPen
from fontTools.pens.t2CharStringPen import T2CharStringPen
src, dst = sys.argv[1], sys.argv[2]
FINAL_SHIFT = int(sys.argv[3]) if len(sys.argv) > 3 else 0
AE_RIGHT = 30
NARROW = float(sys.argv[4]) if len(sys.argv) > 4 else 0     # the initial before ㆍㅐ without a final: this fraction of its width
f = TTFont(src); gs = f.getGlyphSet(); cm = f.getBestCmap(); g = f['GSUB'].table; L = g.LookupList.Lookup
feat = lambda tag: [fr for fr in g.FeatureList.FeatureRecord if fr.FeatureTag == tag][0].Feature
CELL = f['hmtx'][cm[0x1100]][0]

# ---------- outlines
def contours(name):
    r = RecordingPen(); gs[name].draw(r); out = []; cur = []
    for op, a in r.value:
        cur.append((op, a))
        if op == 'closePath': out.append(cur); cur = []
    return out
def pts(c): return [p for op, a in c for p in a]
def box(cs_):
    ps = [p for c in cs_ for p in pts(c)]; xs = [p[0] for p in ps]; ys = [p[1] for p in ps]
    return min(xs), min(ys), max(xs), max(ys)
curved = lambda c: any(op == 'curveTo' for op, _ in c)
def area(c):
    p = pts(c) if not curved(c) else [a[-1] for op, a in c if a]
    return sum(x0 * y1 - x1 * y0 for (x0, y0), (x1, y1) in zip(p, p[1:] + p[:1])) / 2
SIGN = 1 if area([c for c in contours(cm[0x119C]) if not curved(c)][0]) > 0 else -1     # which way an outer contour runs
def poly(points):
    c = [('moveTo', (points[0],))] + [('lineTo', (p,)) for p in points[1:]] + [('closePath', ())]
    if (area(c) > 0) != (SIGN > 0): return poly([points[0]] + points[:0:-1])
    return c
def rect(x0, y0, x1, y1): return poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
def tr(c, dx=0, dy=0, sx=1, sy=1, ox=0, oy=0):
    return [(op, tuple((round(ox + (x - ox) * sx + dx), round(oy + (y - oy) * sy + dy)) for x, y in a)) for op, a in c]
def set_bottom(c, y_new):                     # the lowest edge of a straight-edged contour, moved
    y0 = box([c])[1]
    return [(op, tuple((x, y_new if abs(y - y0) < 3 else y) for x, y in a)) for op, a in c]
def set_left(c, x_new):
    x0 = box([c])[0]
    return [(op, tuple((x_new if abs(x - x0) < 3 else x, y) for x, y in a)) for op, a in c]

# ---------- new glyphs in the CID-keyed CFF
top = f['CFF '].cff.topDictIndex[0]; cs = top.CharStrings
order = list(f.getGlyphOrder())
for n in order: cs[n]
top.FDSelect.gidArray = list(top.FDSelect.gidArray)
free = (('cid%05d' % c) for c in range(60000, 65535) if 'cid%05d' % c not in gs)
def add(parts, like):
    name = next(free); fd = top.FDSelect[f.getGlyphID(like)]; priv = top.FDArray[fd].Private; adv = f['hmtx'][like][0]
    pen = T2CharStringPen(None if adv == priv.defaultWidthX else adv - priv.nominalWidthX, None)
    for c in parts:
        for op, a in c: getattr(pen, op)(*a)
    ch = pen.getCharString(priv, top.GlobalSubrs)
    cs.charStringsIndex.append(ch); cs.charStrings[name] = len(cs.charStringsIndex) - 1
    top.charset.append(name); top.FDSelect.gidArray.append(fd); order.append(name)
    f['hmtx'][name] = (adv, int(box(parts)[0])); f['vmtx'][name] = f['vmtx'][like]
    return name

# ---------- the forms Noto keeps
vj = [L[i].SubTable[0].SubstLookupRecord[0].LookupListIndex for i in feat('vjmo').LookupListIndex]
vform = {}
for s in vj:
    m = L[s].SubTable[0].mapping
    vform['jj' if box(contours(m[cm[0x1162]]))[1] > 0 else 'vn'] = m          # vowel before a final / without one
tj_chain = [L[i].SubTable[0] for i in feat('tjmo').LookupListIndex]
tvar = [L[st.SubstLookupRecord[0].LookupListIndex].SubTable[0].mapping for st in tj_chain]   # the four shapes of a final
lj = []                                                                       # (first-vowel coverage, with final?, initial's form)
for i in feat('ljmo').LookupListIndex:
    st = L[i].SubTable[0]
    lj.append((st.LookAheadCoverage[0], len(st.LookAheadCoverage) == 2, L[st.SubstLookupRecord[0].LookupListIndex].SubTable[0].mapping))
def lead_form(vowel_base, final):
    (m,) = [m for cov, fin, m in lj if fin == final and vowel_base in cov.glyphs]; return m

# ---------- vowels
E_JJ, AE_JJ = vform['jj'][cm[0x1166]], vform['jj'][cm[0x1162]]
def stems_of(c):                              # x ranges of the uprights of a straight-edged letter, left to right, by its top edge
    ps = pts(c); ytop = max(y for _, y in ps)
    return sorted({x for x, y in ps if abs(y - ytop) < 30})
def upright_pair(kind, model, off, lead_limit):
    """ㅔ or ㅐ in the place of the ㅓ of ㅓㅡ: Noto's with-final ㅔ/ㅐ, its right stem on the ㅓ's stem, its foot on the ㅓ's foot"""
    eo = [c for c in model if len(c) > 6][0]
    x1 = box([eo])[2]; foot = box([eo])[1]
    srcs = contours(E_JJ if kind == 'e' else AE_JJ); dx = x1 - (box(srcs)[2] + off) + off
    out = [set_bottom(tr(c, dx), foot) for c in srcs]
    if kind == 'e':                           # the tick of ㅓ stops short of the initial
        left = min(out, key=lambda c: box([c])[0])
        out = [set_left(c, max(box([c])[0], lead_limit)) if c is left else c for c in out]
    return out
def tiers(model, kind, key):
    """ퟃ (ㅣ over ㅠ) or ퟂ (ㅣ over ㅛ) as the frame: the ㅣ kept, the lower letter's place refilled. (user, 2026-11-30:)
    Over a final: the two bars as thick as those of ㅗㅡ over a final and as far apart; the ㅜ's foot where ᆗ (ㅢㅜ) has it.
    ᆜ+ㅜ without a final: the heights of ᆗ. The short strokes of ㅛ stand where ퟃ's two stems are, 10 % closer together."""
    i_stem = min(model, key=len); low = max(model, key=len)
    x0, zb, x1, zt = box([low]); ys = sorted({y for _, y in pts(low)})
    t = (ys[-1] - ys[-2]) if kind != 'yo' else (ys[1] - ys[0])        # the model bar's thickness
    yu = max(contours(model_forms(0xD7C3)[key]), key=len)             # ퟃ's ㅠ: where two stems stand
    xs = sorted({x for x, y in pts(yu) if abs(y - box([yu])[1]) < 3}); w = xs[1] - xs[0]; mid = (x0 + x1) / 2
    if kind == 'yo':
        d = 0.05 * (xs[2] - xs[1]); xs = [xs[0] + d, xs[1] + d, xs[2] - d, xs[3] - d]
    yiu = lambda k: sorted({y for _, y in pts([c for c in contours(model_forms(0x1197)[k]) if len(c) > 6 and not curved(c)][0])})   # ᆗ's ㅜ: foot, bar
    if key != 'vn':
        ref = contours(model_forms(0x1182)['jj'])[0]; rys = sorted({y for _, y in pts(ref)}); T = rys[1] - rys[0]; G = rys[2] - rys[1]
        foot, bar2 = yiu('jj')[0], yiu('jj')[1] - 10
        b2 = (bar2, bar2 + T); b1 = (b2[1] + G, b2[1] + G + T)
        ticks = 0.6 * G; hang = 0.56 * G
    elif kind == 'u':
        yy = yiu('vn'); T = yy[2] - yy[1]; foot = yy[0]; b2 = (yy[1], yy[2])
        low1 = box([c for c in contours(model_forms(0x1197)['vn']) if curved(c)])[1]; b1 = (low1, low1 + T)
    else:
        H = zt - zb
        if kind == 'yu_u':
            T = min(t, 0.27 * H); hang = min(70, 0.18 * H); gap = min(30, 0.10 * H); foot = zb
            b1 = (zt - T, zt); b2 = (b1[0] - hang - gap - T, b1[0] - hang - gap)
        else:
            T = min(t, 0.32 * H); b1 = (zt - T, zt); b2 = (zb, zb + T); ticks = 0.62 * (H - 2 * T)
    out = [set_bottom(i_stem, max(box([i_stem])[1], b1[1] + 20))]
    under = lambda: poly([(x0, b2[0]), (mid - w / 2, b2[0]), (mid - w / 2, foot), (mid + w / 2, foot), (mid + w / 2, b2[0]), (x1, b2[0]), (x1, b2[1]), (x0, b2[1])])
    if kind == 'u':                           # ᆜ + ㅜ: ㅡ, then ㅜ
        out += [rect(x0, b1[0], x1, b1[1]), under()]
    elif kind == 'yu_u':                      # ퟃ + ㅜ: ㅠ, then ㅜ
        y2 = b1[0] - hang
        out += [poly([(x0, b1[0]), (xs[0], b1[0]), (xs[0], y2), (xs[1], y2), (xs[1], b1[0]), (xs[2], b1[0]), (xs[2], y2), (xs[3], y2), (xs[3], b1[0]),
                      (x1, b1[0]), (x1, b1[1]), (x0, b1[1])]), under()]
    else:                                     # ᆜ + ㅛ: ㅡ, then ㅛ
        y2 = b2[1] + ticks
        out += [rect(x0, b1[0], x1, b1[1]),
                poly([(x0, b2[0]), (x1, b2[0]), (x1, b2[1]), (xs[3], b2[1]), (xs[3], y2), (xs[2], y2), (xs[2], b2[1]), (xs[1], b2[1]), (xs[1], y2),
                      (xs[0], y2), (xs[0], b2[1]), (x0, b2[1])])]
    return [[(op, tuple((round(x), round(y)) for x, y in a)) for op, a in c] for c in out]
def o_eu(model):                              # ㅗㅗ with the lower ㅗ cut down to its bar
    if len(model) == 2:
        low = min(model, key=lambda c: box([c])[1]); up = [c for c in model if c is not low][0]
        x0, y0, x1, _ = box([low]); ys = sorted({y for _, y in pts(low)})
        return [rect(x0, y0, x1, ys[1]), up]
    (c,) = model; x0, y0, x1, y1 = box([c]); ys = sorted({y for _, y in pts(c)})      # one outline: bar, stem, bar, stem
    sx = sorted({x for x, y in pts(c) if abs(y - y1) < 3})
    return [rect(x0, y0, x1, ys[1]), poly([(x0, ys[-3]), (x1, ys[-3]), (x1, ys[-2]), (sx[1], ys[-2]), (sx[1], y1), (sx[0], y1), (sx[0], ys[-2]), (x0, ys[-2])])]
def eu_ae(model, form_key, off):              # ㅡㅔ with ㅐ for the ㅔ
    bar = [c for c in model if curved(c)][0]; rest = [c for c in model if not curved(c)]
    foot = min(box([c])[1] for c in rest)
    a = tr(contours(vform['vn' if form_key == 'vn' else 'jj'][cm[0x1162]])[0], off)
    if form_key != 'vn': a = set_bottom(a, foot)
    bx = box([bar]); room = box([a])[0] - 30
    if bx[2] > room: bar = tr(bar, sx=(room - bx[0]) / (bx[2] - bx[0]), ox=bx[0])
    return [bar, a]

def eu_araea_eo(model, key):
    """ㅡ + ㆍㅓ (thought: ㅌ + ㅡㆍㅓ + ㅿㅌ; user, 2026-12-01: the block was two halves pasted together, to be made anew).
    ㅡㅓ (U+D7BA) as the frame, read along the foot of the ㅓ as it is typed: the ㅡ, then the ㆍ, then the ㅓ's stem. The ㆍ is
    ᆟ's own dot, at the bar's height, DOT_GAP from the stem; the bar is shortened from its right end to stop DOT_GAP short of the ㆍ
    (it still runs under the whole initial)."""
    DOT_GAP = 45
    bar = [c for c in model if curved(c)][0]; eo = [c for c in model if not curved(c)][0]
    dot = [c for c in contours(model_forms(0x119F)[key]) if curved(c)][0]
    stem = stems_of(eo)[0]; db = box([dot]); bb = box([bar])
    dot = tr(dot, stem - DOT_GAP - db[2], (bb[1] + bb[3]) / 2 - (db[1] + db[3]) / 2)
    end = box([dot])[0] - DOT_GAP
    bar = tr(bar, sx=(end - bb[0]) / (bb[2] - bb[0]), ox=bb[0])
    return [bar, dot, eo]

def model_forms(u):
    b = cm[u]; return {'base': b, 'jj': vform['jj'][b], 'vn': vform['vn'][b]}
def lead_limit(model_base, final, off):       # where an ordinary initial ends in this class, in the vowel glyph's coordinates
    m = lead_form(model_base, final)
    edges = sorted(box(contours(m[cm[u]]))[2] for u in range(0x1100, 0x1113))
    return edges[len(edges) // 2] + 30 - CELL + off
VOWELS = {}     # name -> (typed sequences, model, builder(form key, model contours, x offset))
VOWELS['eu_ae'] = ([[0x1173, 0x1162]], 0xD7BB, lambda k, m, off: eu_ae(m, k, off))
VOWELS['eu_araea_eo'] = ([[0x1173, 0x119F], [0x1173, 0x119E, 0x1165]], 0xD7BA, lambda k, m, off: eu_araea_eo(m, k))
VOWELS['e_eu'] = ([[0x1166, 0x1173]], 0x117C, lambda k, m, off: [min(m, key=len)] + upright_pair('e', m, off, lead_limit(cm[0x117C], k != 'vn', off)))
VOWELS['ae_eu'] = ([[0x1162, 0x1173]], 0x117C, lambda k, m, off: [min(m, key=len)] + upright_pair('ae', m, off, 0))
VOWELS['o_eu'] = ([[0x1169, 0x1173]], 0x1182, lambda k, m, off: o_eu(m))
VOWELS['ieu_u'] = ([[0x119C, 0x116E], [0x1175, 0x1173, 0x116E]], 0xD7C3, lambda k, m, off: tiers(m, 'u', k))
VOWELS['iyu_u'] = ([[0xD7C3, 0x116E], [0x1175, 0x1172, 0x116E]], 0xD7C3, lambda k, m, off: tiers(m, 'yu_u', k))
VOWELS['ieu_yo'] = ([[0x119C, 0x116D], [0x1175, 0x1173, 0x116D]], 0xD7C2, lambda k, m, off: tiers(m, 'yo', k))
new_v = {}; clone = {}
for name, (seqs, model_u, build) in VOWELS.items():
    mf = model_forms(model_u); made = {}
    for k in ('vn', 'jj', 'base'):
        made[k] = add(build(k, contours(mf[k]), CELL if k == 'base' else 0), mf[k])
    new_v[name] = made
    for k in made: clone.setdefault(mf[k], []).append(made[k])

# ---------- finals
def halves(name):
    cs_ = contours(name); spans = sorted((box([c])[0], box([c])[2]) for c in cs_)
    merged = [list(spans[0])]
    for a, b in spans[1:]:
        if a <= merged[-1][1]: merged[-1][1] = max(merged[-1][1], b)
        else: merged.append([a, b])
    cut = max(range(len(merged) - 1), key=lambda i: merged[i + 1][0] - merged[i][1])
    edge = (merged[cut][1] + merged[cut + 1][0]) / 2
    return [c for c in cs_ if box([c])[2] < edge], [c for c in cs_ if box([c])[0] > edge]
K = 0.5523
def ellipse(x0, y0, x1, y1, outer=True):
    cx, cy, rx, ry = (x0 + x1) / 2, (y0 + y1) / 2, (x1 - x0) / 2, (y1 - y0) / 2
    q = [(cx + rx, cy), (cx, cy + ry), (cx - rx, cy), (cx, cy - ry)]                 # counter-clockwise
    h = [((cx + rx, cy + K * ry), (cx + K * rx, cy + ry)), ((cx - K * rx, cy + ry), (cx - rx, cy + K * ry)),
         ((cx - rx, cy - K * ry), (cx - K * rx, cy - ry)), ((cx + K * rx, cy - ry), (cx + rx, cy - K * ry))]
    c = [('moveTo', (q[0],))] + [('curveTo', (h[i][0], h[i][1], q[(i + 1) % 4])) for i in range(4)] + [('closePath', ())]
    if (SIGN > 0) != outer:                   # the other way round
        c = [('moveTo', (q[0],))] + [('curveTo', (h[i][1], h[i][0], q[i])) for i in (3, 2, 1, 0)] + [('closePath', ())]
    return [(op, tuple((round(x), round(y)) for x, y in a)) for op, a in c]
def ring_stroke(pick):                        # how thick Noto draws a half-width ring: (sideways, up and down)
    r = [c for c in halves(pick(cm[0x11D9]))[1] if curved(c)]; o = box([max(r, key=lambda c: box([c])[2] - box([c])[0])]); i = box([min(r, key=lambda c: box([c])[2] - box([c])[0])])
    return (i[0] - o[0] + o[2] - i[2]) / 2, (i[1] - o[1] + o[3] - i[3]) / 2
LEFT = {'ㅿ': (0xD7F3, None), 'ㅎ': (0x11F5, None), 'ㄴ': (0x11AD, None), 'ㆆ': (0x11F5, None)}
RIGHT = {'ㅎ': 0x11AD, 'ㄴ': 0xD7DE, 'ㄹ': 0x11F6, 'ㅁ': 0x11B1, 'ㅇ': 0x11EE, 'ㄱ': 0x11B0, 'ㆆ': 0x11D9, 'ㄷ': 0x11CE, 'ㅌ': 0x11B4}   # (ㅅ+letter donors are drawn joined)
RIGHT_AFTER = {'ㆆ': {'ㄴ': 0x11F5, 'ㄹ': 0x11F6}}     # a nearer neighbour, where there is one
T_OF = {'ㅿ': 0x11EB, 'ㅎ': 0x11C2, 'ㄴ': 0x11AB, 'ㆆ': 0x11F9, 'ㄹ': 0x11AF, 'ㅁ': 0x11B7, 'ㅇ': 0x11BC, 'ㄱ': 0x11A8, 'ㄷ': 0x11AE, 'ㅌ': 0x11C0}
CLUSTERS = ['ㅿㄴ', 'ㅿㄹ', 'ㅿㅁ', 'ㅿㅇ', 'ㅎㄱ', 'ㄴㆆ', 'ㆆㄴ', 'ㆆㄹ', 'ㅿㄷ', 'ㅿㅌ', 'ㅎㅎ']   # ㅎㅎ: the left ㅎ of ㅎㄴ, the right ㅎ of ㄴㅎ
GAP = 26
def cluster_shape(a, b, pick):
    du, fix = LEFT[a]; ru = RIGHT_AFTER.get(a, {}).get(b, RIGHT[b])
    left = halves(pick(cm[du]))[0]; right = halves(pick(cm[ru]))[1]
    if a == 'ㆆ':
        # Noto's own half-width ㆆ (the right half of ㄹㆆ) moved to the left; its bar at the height of the right letter's top,
        # as ㄹㆆ has it (user, 2026-11-30), its ring down to the right letter's foot
        y = halves(pick(cm[0x11D9]))[1]; yb = box(y); rb = box(right)
        y = [tr(c, box(left)[0] - yb[0], rb[3] - yb[3]) for c in y]
        ring = [c for c in y if curved(c)]; rg = box(ring); foot = rb[1] - 9
        left = [c if not curved(c) else tr(c, sy=(rg[3] - foot) / (rg[3] - rg[1]), oy=rg[3]) for c in y]
    if b == 'ㅇ':
        # ㅿㅇ after Noto's own pairs with ㅿ (user, 2026-11-30: learn the proportions from ㅁㅿ ㄹㅿ ㆁㅿ, a designer's work).
        # The ㅿ of ㅿㅂ as it is; a ring in the ㅂ's place, as much wider than a square letter as Noto's ㆁ in ㆁㅿ is
        # than its ㅁ in ㅁㅿ, as much taller and deeper as the lone ㅇ is than the lone ㅁ; the lone ㅇ's outline, with the stroke of ㆁ's ring.
        sq = box(halves(pick(cm[0x11DF]))[0])                                    # ㅁ beside ㅿ
        ng = [c for c in contours(pick(cm[0x11F1])) if curved(c)]; n_in = min(ng, key=lambda c: box([c])[2] - box([c])[0])
        n_out = min((c for c in ng if c is not n_in), key=lambda c: box([c])[0]); ib, ob = box([n_in]), box([n_out])   # ㆁ beside ㅿ
        o1 = contours(pick(cm[0x11BC])); o_out = max(o1, key=lambda c: box([c])[2] - box([c])[0]); o_in = min(o1, key=lambda c: box([c])[2] - box([c])[0])
        m1 = box(contours(pick(cm[0x11B7])))
        rb = box(halves(pick(cm[0xD7F3]))[1]); dw = (ob[2] - ob[0]) - (sq[2] - sq[0])
        x0, x1 = rb[0] - dw / 2, rb[2] + dw / 2; y0 = rb[1] + (box([o_out])[1] - m1[1]); y1 = rb[3] + (box([o_out])[3] - m1[3])
        sx, sy = ib[0] - ob[0], ib[1] - ob[1]
        lb = box(left)
        if lb[3] - lb[1] > lb[2] - lb[0]:
            # (user, 2026-11-30) where the ㅿ is taller than wide, a ring of the ㅿ's height is taller than wide and looks the
            # bigger of the two: a round ring a little shorter than the ㅿ, on the ㅿ's floor, a little to the left.
            # Where the ㅿ is wider than tall (under ㅗ ㅜ ㅡ), the two of one height look right and stay as above.
            H = 0.93 * (lb[3] - lb[1]); W = max(H, x1 - x0); cx = (x0 + x1) / 2 - 12
            x0, x1, y0, y1 = cx - W / 2, cx + W / 2, lb[1], lb[1] + H
        def fit(c, bx):
            cb = box([c]); return [(op, tuple((round(bx[0] + (x - cb[0]) * (bx[2] - bx[0]) / (cb[2] - cb[0])), round(bx[1] + (y - cb[1]) * (bx[3] - bx[1]) / (cb[3] - cb[1]))) for x, y in a)) for op, a in c]
        print('   ㅿㅇ: ㅿ %dx%d, ring %dx%d (the ㅂ it replaces %dx%d), right edge %d' % (box(left)[2] - box(left)[0], box(left)[3] - box(left)[1], x1 - x0, y1 - y0, rb[2] - rb[0], rb[3] - rb[1], x1))
        return left + [fit(o_out, (x0, y0, x1, y1)), fit(o_in, (x0 + sx, y0 + sy, x1 - sx, y1 - sy))]
    lb, rb = box(left), box(right)
    if rb[0] - lb[2] < GAP:                    # the halves come from different letters: bring them to a common gap
        mid = (lb[2] + rb[0]) / 2
        left = [tr(c, sx=(mid - GAP / 2 - lb[0]) / (lb[2] - lb[0]), ox=lb[0]) for c in left]
        right = [tr(c, sx=(rb[2] - mid - GAP / 2) / (rb[2] - rb[0]), ox=rb[2]) for c in right]
    return left + right
new_t = {}
for name in CLUSTERS:
    a, b = name; du = LEFT[a][0]
    made = {'base': add(cluster_shape(a, b, lambda x: x), cm[du])}
    for k, m in enumerate(tvar): made[k] = add(cluster_shape(a, b, lambda x: m[x]), m[cm[du]])
    new_t[name] = made
    clone.setdefault(cm[du], []).append(made['base'])
f.setGlyphOrder(order); gid = {n: i for i, n in enumerate(order)}

# ---------- GSUB: the new letters wherever their models are named
def grow(cov):
    extra = [n for x in cov.glyphs for n in clone.get(x, []) if n not in cov.glyphs]
    cov.glyphs = sorted(cov.glyphs + extra, key=gid.__getitem__)
for l in L:                                   # (ccmp's contexts too: they keep <L, V> from becoming a ready-made syllable before a final)
    for st in l.SubTable:
        if type(st).__name__ != 'ChainContextSubst': continue
        assert st.Format == 3
        for cov in list(st.BacktrackCoverage) + list(st.InputCoverage) + list(st.LookAheadCoverage): grow(cov)
for name, made in new_v.items():
    for k in ('vn', 'jj'): vform[k][made['base']] = made[k]
oo_jj = vform['jj'][cm[0x1182]]
for name in ('ieu_u', 'iyu_u', 'ieu_yo'):     # deeper than their models over a final: the finals of ㅗㅗ, which sit lower
    for st in tj_chain:
        cov = st.BacktrackCoverage[0]; cov.glyphs = [x for x in cov.glyphs if x != new_v[name]['jj']]
        if oo_jj in cov.glyphs: cov.glyphs = sorted(cov.glyphs + [new_v[name]['jj']], key=gid.__getitem__)
for name, made in new_t.items():
    for k, m in enumerate(tvar): m[made['base']] = made[k]
# ccmp: the typed sequences
(lig_st,) = [st for i in feat('ccmp').LookupListIndex for st in L[i].SubTable if type(st).__name__ == 'LigatureSubst' and cm[0x119E] in st.ligatures]
def lig(seq, out):
    x = ot.Ligature(); x.Component = [cm[u] for u in seq[1:]]; x.LigGlyph = out; x.CompCount = len(seq)
    lst = lig_st.ligatures.setdefault(cm[seq[0]], [])
    assert not any(y.Component == x.Component for y in lst), ('already a ligature', [hex(u) for u in seq])
    lst.append(x); lst.sort(key=lambda y: -len(y.Component))
for name, (seqs, _, _) in VOWELS.items():
    for s in seqs: lig(s, new_v[name]['base'])
for name in CLUSTERS: lig([T_OF[name[0]], T_OF[name[1]]], new_t[name]['base'])

# ---------- last lookups, under ccmp (on for every glyph)
extra = []
def cov_of(glyphs):
    c = ot.Coverage(); c.glyphs = sorted(set(glyphs), key=gid.__getitem__); return c
def add_lookup(kind, sub):
    l = ot.Lookup(); l.LookupType = kind; l.LookupFlag = 0; l.SubTable = [sub]; l.SubTableCount = 1
    L.append(l); g.LookupList.LookupCount = len(L); return len(L) - 1
def single(mapping):
    ss = ot.SingleSubst(); ss.mapping = dict(mapping); return add_lookup(1, ss)
def multiple(mapping):
    ms = ot.MultipleSubst(); ms.mapping = dict(mapping); return add_lookup(2, ms)
def chain(inputs, records, ahead=()):
    st = ot.ChainContextSubst(); st.Format = 3
    st.BacktrackCoverage = []; st.BacktrackGlyphCount = 0
    st.InputCoverage = [cov_of(x) for x in inputs]; st.InputGlyphCount = len(inputs)
    st.LookAheadCoverage = [cov_of(x) for x in ahead]; st.LookAheadGlyphCount = len(ahead)
    st.SubstLookupRecord = []
    for seq, idx in records:
        r = ot.SubstLookupRecord(); r.SequenceIndex = seq; r.LookupListIndex = idx; st.SubstLookupRecord.append(r)
    st.SubstCount = len(records)
    extra.append(add_lookup(6, st))
syl = lambda l, v, t=0: cm[0xAC00 + (l * 21 + v) * 28 + t]
all_finals = list(tj_chain[0].InputCoverage[0].glyphs)
# 1. a modern syllable and a second vowel: HarfBuzz has already made <ㄱ, ㅡ> into 그, and the ㅐ after it is on its own.
#    그 + ㅐ -> the initial's form for this vowel + the new vowel's form (with a final following, or without)
for name, (seqs, model_u, _) in VOWELS.items():
    s = seqs[0]
    if not (0x1161 <= s[0] <= 0x1175) or len(s) != 2: continue
    v = s[0] - 0x1161; second = cm[s[1]]; made = new_v[name]
    for final in (True, False):
        m = lead_form(made['base'], final)
        syls = {syl(l, v): m[cm[0x1100 + l]] for l in range(19)}
        chain([list(syls), [second]], [(1, single({second: made['jj' if final else 'vn']})), (0, single(syls))], ahead=[all_finals] if final else [])
#    기 + ㅡ + ㅜ (the first vowel typed as its two letters): the same, the two loose vowels joined
def ligature(first, rest, out):
    st = ot.LigatureSubst(); x = ot.Ligature(); x.Component = rest; x.LigGlyph = out; x.CompCount = len(rest) + 1
    st.ligatures = {first: [x]}; return add_lookup(4, st)
for name, (seqs, model_u, _) in VOWELS.items():
    for s in seqs:
        if len(s) != 3 or not (0x1161 <= s[0] <= 0x1175): continue
        v = s[0] - 0x1161; made = new_v[name]
        for final in (True, False):
            m = lead_form(made['base'], final)
            syls = {syl(l, v): m[cm[0x1100 + l]] for l in range(19)}
            chain([list(syls), [cm[s[1]]], [cm[s[2]]]], [(1, ligature(cm[s[1]], [cm[s[2]]], made['jj' if final else 'vn'])), (0, single(syls))],
                  ahead=[all_finals] if final else [])
# 2. a modern syllable with a final, and a second final: 갛 + ㄱ -> the jamo forms of ㄱ and ㅏ, and the cluster
for name in ('ㅎㄱ', 'ㄴㆆ', 'ㅎㅎ'):
    t1 = T_OF[name[0]] - 0x11A7; second = cm[T_OF[name[1]]]; made = new_t[name]
    multi = {}; by_var = {}
    for v in range(21):
        vb = cm[0x1161 + v]; vjj = vform['jj'][vb]; m = lead_form(vb, True)
        (k,) = [k for k, st in enumerate(tj_chain) if vjj in st.BacktrackCoverage[0].glyphs]
        for l in range(19):
            multi[syl(l, v, t1)] = [m[cm[0x1100 + l]], vjj]; by_var.setdefault(k, []).append(syl(l, v, t1))
    mi = multiple(multi)
    for k, syls in by_var.items(): chain([syls, [second]], [(1, single({second: made[k]})), (0, mi)])
# 3. a final left without a form (HarfBuzz gives tjmo only to the final of a plain <L, V, T>): the tjmo rules once more
for i in feat('tjmo').LookupListIndex:
    L.append(copy.deepcopy(L[i])); g.LookupList.LookupCount = len(L); extra.append(len(L) - 1)
# 2026-12-20: every final shift below (4–4e) is 0 now, and the shipped face has none of them. They were chosen by eye on the
#    정간보 chips, where the chips' letter-spacing went between the characters of a block and pushed its final 0.14 em right
#    (claude/jeongeum/FONT_jeonggan_offset.md); JeongeumText now keeps the spacing out of a block, and the face stays neutral for
#    the keyboard app and every other place (user: 「예전 정간보 css의 잘못된 설정에 의해서 바꾼 것도 다 원점으로」). The
#    shipped face got it by shift_final.py with the negative of each amount; the finals then stand where Noto had them.
#    The double final ㄴㆆ (4f–4g) is centred on the cell (460) under every vowel in the shipped face (the test face of
#    /fonttest/nh/), not by the table below.
# 4. the final under ㆍㅐ, moved left (trial, 2026-12-01). Noto sets one final for every jamo-built block of a class, flush with the
#    vowel's right edge and well inside the initial's left edge: under ᄒᆞᅢ its centre is 66 units right of the centre of what is above.
#    Copies of that class's finals, FINAL_SHIFT units to the left, after ㆍㅐ only.
def shift_finals(vjj, amount, only=None, only_glyphs=None):   # only: these finals (code points), not all of them; only_glyphs: double finals (new_t[...])
    (k,) = [k for k, st in enumerate(tj_chain) if vjj in st.BacktrackCoverage[0].glyphs]
    global gid
    moved = {}
    pick = set(tvar[k].values()) | {made[k] for made in new_t.values()} if only is None else {tvar[k][cm[u]] for u in only}
    if only_glyphs is not None: pick = {made[k] for made in only_glyphs}
    for v in sorted(pick, key=gid.__getitem__):
        cs_ = contours(v) if v in gs else None
        if not cs_: continue
        moved[v] = add([tr(c, -amount) for c in cs_], v)
    f.setGlyphOrder(order); gid = {n: i for i, n in enumerate(order)}
    ss = single(moved)
    st = ot.ChainContextSubst(); st.Format = 3
    st.BacktrackCoverage = [cov_of([vjj])]; st.BacktrackGlyphCount = 1
    st.InputCoverage = [cov_of(moved)]; st.InputGlyphCount = 1; st.LookAheadCoverage = []; st.LookAheadGlyphCount = 0
    r = ot.SubstLookupRecord(); r.SequenceIndex = 0; r.LookupListIndex = ss; st.SubstLookupRecord = [r]; st.SubstCount = 1
    extra.append(add_lookup(6, st))
    return moved
if FINAL_SHIFT:
    ae_base = [x.LigGlyph for x in lig_st.ligatures[cm[0x119E]] if x.Component == [cm[0x1162]]][0]
    shift_finals(vform['jj'][ae_base], FINAL_SHIFT)
# 4b. the final under ㅡㅐ (that: ㄷ + ㅡㅐ + ㅿㅌ), EU_AE_FINAL_SHIFT units left (user, 2026-12-01: 70, 60 and none were tried on the real
#     screen, then 0.05 em; 0.03 em chosen on the font test page, then 0.44 em as the user ordered (2026-12-01; 0.044 had been put in its place unasked, which was wrong); 0.44 showed on the real screen and was too much, so 0.25 em, the same as under ㅡㆍㅓ)
EU_AE_FINAL_SHIFT = int(os.environ.get('JG_EU_AE_FINAL', 0))                 # the env override: make_fonttest.py's variants
if EU_AE_FINAL_SHIFT: shift_finals(new_v['eu_ae']['jj'], EU_AE_FINAL_SHIFT)
# 4c. the final under ㅡㆍㅓ (thought: ㅌ + ㅡㆍㅓ + ㅿㅌ), EU_ARAEA_EO_FINAL_SHIFT units left (user, 2026-12-01, on the real chips: the final stood
#     to the right, its centre 62 units right of the centre of what is above; 60 first, then 0.05 em; 0.03 em chosen on the font test page, then 0.44 em as the user ordered, then 0.25 em, for this and ㅡㅐ alike)
EU_ARAEA_EO_FINAL_SHIFT = int(os.environ.get('JG_EU_ARAEA_EO_FINAL', 0))
if EU_ARAEA_EO_FINAL_SHIFT: shift_finals(new_v['eu_araea_eo']['jj'], EU_ARAEA_EO_FINAL_SHIFT)
# 4d. the final ㅇ under ᆜ+ㅜ (夢 mung6 ᄆᆜᅮᆼ, Cantonese tone 6), 0.15 em left (user, 2026-12-03, on the real screen: "받침ㅇ이 너무 우측";
#     the final ㅇ only, as ordered; 0.25 em then stood at the left end, so 0.15 em: the ㅇ's centre on the initial ㅁ's, 307 units,
#     where Noto had it on the centre of the whole block above, 460). The shipped face got it by shift_final.py on the face before
#     any shift (Noto couldn't be fetched).
IEU_U_NG_SHIFT = int(os.environ.get('JG_IEU_U_NG', 0))
if IEU_U_NG_SHIFT: shift_finals(new_v['ieu_u']['jj'], IEU_U_NG_SHIFT, only=[0x11BC])
# 4d'. the finals ㅁ ㄴ ㄹ ㅋ ㅍ ㅌ and the light ㄹ (ퟝ, Turkish r) under ᆜ+ㅜ (Turkish Dalmışım ᄉᆜᅮᆷ, Dalmışın ᄉᆜᅮᆫ, çık ᄎᆜᅮᆿ),
#     0.15 em left, as the final ㅇ above (user, 2026-12-09, on the real screen: "종성ㅁ이 우측으로 쏠려있다"; 0.25 em was ordered first
#     and pushed, where the ㅁ's left end stood 0.09 em outside the cell, −92–513; then "내 기억이 부정확한거니 0.15em", "ㄴ ㄹ ㅋ도
#     동일하게 0.15em", and, having seen ᄉᆜᅮᆫ ᄎᆜᅮᆿ right on the real screen, "ㅍ ㅌ과 가벼운 ㄹ … 도 좌측으로 0.15em"). These seven and
#     ㅇ, as ordered; any other final stays where Noto has it, on the centre of the whole block above (460; the initial ㅅ's centre
#     is 314). Moved: ㅁ 8–613 (centre 310), ㄴ 8–630, ㄹ 6–615, ㅋ −6–612, ㅍ 13–619, ㅌ 8–613, ퟝ −1–615. The shipped face got it
#     by shift_final.py in two runs (--only 11B7 11AB 11AF 11BF, then --only 11C1 11C0 D7DD on that face).
IEU_U_FINALS_SHIFT = int(os.environ.get('JG_IEU_U_FINALS', 0))
if IEU_U_FINALS_SHIFT: shift_finals(new_v['ieu_u']['jj'], IEU_U_FINALS_SHIFT, only=[0x11B7, 0x11AB, 0x11AF, 0x11BF, 0x11C1, 0x11C0, 0xD7DD])
# 4e. the finals under ㅐ+ㅡ (輕 heng6 해ᅳᆼ, Cantonese tone 6), 0.15 em left (user, 2026-12-03, on the real screen: "종성이 우측으로
#     치우쳤어. 0.15em 만큼 왼쪽으로"): every final, as ordered; the final ㅇ's centre then on the initial's (310 under ㅎ's 313).
AE_EU_FINAL_SHIFT = int(os.environ.get('JG_AE_EU_FINAL', 0))
if AE_EU_FINAL_SHIFT: shift_finals(new_v['ae_eu']['jj'], AE_EU_FINAL_SHIFT)
# 4f. the double final ㄴㆆ under ㅏ (and ㅔ ㅗ ㅐ, below; Japanese 漢字 칸ᇹ지, Polish), 0.15 em left (user, 2026-12-14, on the real screen: 「라+종성ㄴㆆ
#     낱글자에서 '종성ㄴㆆ'이 우측으로 너무 치우쳐」, the 0.15 em of 4d–4e). The cluster stood 174–754 (a lone ㄴ under ㅏ in 란: 194–793),
#     after it 24–604. Only under ㅏ, as ordered. The shipped face got it by shift_final.py 150 1161 --only 11AB+11F9.
#     Then (user, 2026-12-14) under ㅔ ㅗ ㅐ too: 「렌ᇹ, 콘ᇹ, 앤ᇹ 3개 모두 종성을 좌측으로 0.15em」 — ㅔ ㅐ 212–814 → 62–664,
#     ㅗ 170–769 → 20–619 (shift_final.py 150 1166 / 1169 / 1162 --only 11AB+11F9, one run each on the face before).
#     (Its code is folded into 4g below, with the ㆄ+ㅔ and ㅸ+ㅏ moves back of 2026-12-19.)
# 4g. ...and then every vowel's ㄴㆆ centred (user, 2026-12-19: a test sheet of all 520 initial × vowel blocks with ㄴㆆ showed 110
#     leaning, all under ㅏ ㅗ ㅐ ㅔ (the 4f moves, 0.08–0.17 em left) and ㅙ ㅞ (Noto, 0.085 em right); 「모든 중성에서 가운데로 맞추기」).
#     Each vowel's ㄴㆆ moves by the median distance between its centre and the centre of the initial + vowel above (HarfBuzz, 20
#     initials), so the net move from Noto is this table (units left; 4f's 150 and its ㆄ+ㅔ / ㅸ+ㅏ exceptions are folded in:
#     those two are within 10 units of their vowel's line once it is centred). After it every block is within −22..+26.
#     The shipped face got it by shift_final.py on the face with 4f: AMOUNT = the median offset, one run per vowel, then
#     65 1166 --after 1157 (ᅗᅦ, which 4f' had moved back).
NQ_CENTRE = {0x1161: -12, 0x1169: 10, 0x1166: 68, 0x1162: 69, 0x119F: 49, 0x11A1: 49, 0x1165: 58, 0x1167: 58, 0x1175: 58,
             0x1168: 68, 0x1164: 69, 0x116C: 70, 0x116F: 70, 0x1171: 70, 0x1174: 70, 0x116B: 84, 0x1170: 86}
if os.environ.get('JG_NQ_CENTRE', '1') != '0':
    for vowel, amount in NQ_CENTRE.items():
        shift_finals(vform['jj'][cm[vowel]], amount, only_glyphs=[new_t['ㄴㆆ']])
# 5. ᄋᆞ and ㅐ further apart (user, 2026-12-01: first about 0.2 em more than the 97 units between ㅇ and ㅐ, NARROW 0.5; the initial then looked elongated, so a gap of about 0.09 em on the 12 px chips, NARROW 0.8). There is no room in the cell
#    but the initial's: before ㆍㅐ without a final the initial is NARROW of its width, from its left edge, and its uprights are
#    brought back to weight by laying the outline over itself shifted left and right (a horizontal smear; plain letters only:
#    doubled letters and clusters would close up). The ㆍ follows to under the narrowed initial.
if NARROW:
    import unicodedata
    ae_base = [x.LigGlyph for x in lig_st.ligatures[cm[0x119E]] if x.Component == [cm[0x1162]]][0]; ae_vn = vform['vn'][ae_base]
    forms = {}                                                            # initial's form before ㆍㅐ -> its letter
    rev = {v: k for k, v in cm.items()}
    for base, form in lead_form(ae_base, False).items():
        if base in rev: forms[form] = rev[base]
    for l in L:                                                           # the enlarged ᄛ ㅱ ㅸ ㅹ ㆄ of build.py
        for st in l.SubTable:
            if type(st).__name__ == 'ChainContextSubst' and st.LookAheadCoverage and ae_vn in st.LookAheadCoverage[0].glyphs and not st.BacktrackCoverage:
                for small, big in L[st.SubstLookupRecord[0].LookupListIndex].SubTable[0].mapping.items():
                    if small in forms: forms[big] = forms[small]
    plain = lambda u: 'SSANG' not in unicodedata.name(chr(u)) and '-' not in unicodedata.name(chr(u)) and u != 0x112C
    narrow = {}
    for form, u in sorted(forms.items(), key=lambda kv: gid[kv[0]]):
        cs_ = contours(form)
        if not cs_: continue
        b = box(cs_); d = round((1 - NARROW) * 68 / 2) if plain(u) else 4
        thin = [tr(c, sx=NARROW, ox=b[0]) for c in cs_]
        narrow[form] = add([tr(c, dx) for dx in (0, d, 2 * d) for c in thin], form)
    f.setGlyphOrder(order); gid = {n: i for i, n in enumerate(order)}
    ieung = narrow[lead_form(ae_base, False)[cm[0x110B]]]; gs2 = f.getGlyphSet()
    r_ = RecordingPen(); gs2[ieung].draw(r_); xs_ = [p[0] for op, a in r_.value for p in a]; centre = (min(xs_) + max(xs_)) / 2
    parts = contours(ae_vn); dot = [c for c in parts if curved(c)][0]; db = box([dot])
    shift = round(centre - CELL - (db[0] + db[2]) / 2)
    newp = [tr(c, shift) if c is dot else tr(c, AE_RIGHT) for c in parts]        # and the ㅐ a little to the right, to the cell's edge
    fd = top.FDSelect[f.getGlyphID(ae_vn)]; priv = top.FDArray[fd].Private; adv = f['hmtx'][ae_vn][0]
    pen = T2CharStringPen(None if adv == priv.defaultWidthX else adv - priv.nominalWidthX, None)
    for c in newp:
        for op, a in c: getattr(pen, op)(*a)
    cs.charStringsIndex[cs.charStrings[ae_vn]] = pen.getCharString(priv, top.GlobalSubrs); f['hmtx'][ae_vn] = (adv, int(box(newp)[0]))
    ss = single(narrow)
    st = ot.ChainContextSubst(); st.Format = 3
    st.BacktrackCoverage = []; st.BacktrackGlyphCount = 0
    st.InputCoverage = [cov_of(narrow)]; st.InputGlyphCount = 1; st.LookAheadCoverage = [cov_of([ae_vn])]; st.LookAheadGlyphCount = 1
    r = ot.SubstLookupRecord(); r.SequenceIndex = 0; r.LookupListIndex = ss; st.SubstLookupRecord = [r]; st.SubstCount = 1
    extra.append(add_lookup(6, st))
    print('narrowed initials before ㆍㅐ:', len(narrow), '; ㆍ moved', shift)
cc = feat('ccmp'); cc.LookupListIndex += extra; cc.LookupCount = len(cc.LookupListIndex)
for l in L:
    for st in l.SubTable:
        if type(st).__name__ == 'ChainContextSubst':
            for cov in list(st.BacktrackCoverage) + list(st.InputCoverage) + list(st.LookAheadCoverage): cov.glyphs = sorted(cov.glyphs, key=gid.__getitem__)
# GPOS (vertical writing): as the models
for l in f['GPOS'].table.LookupList.Lookup:
    for st in l.SubTable:
        hit = [x for x in st.Coverage.glyphs if x in clone]
        if not hit: continue
        if st.Format == 2:
            vals = dict(zip(st.Coverage.glyphs, st.Value))
            for x in hit:
                for n in clone[x]: vals[n] = copy.deepcopy(vals[x])
            st.Coverage.glyphs = sorted(vals, key=gid.__getitem__); st.Value = [vals[x] for x in st.Coverage.glyphs]; st.ValueCount = len(st.Value)
        else: st.Coverage.glyphs = sorted(set(st.Coverage.glyphs + [n for x in hit for n in clone[x]]), key=gid.__getitem__)
nm = f['name']
for r in list(nm.names):
    if r.nameID == 0:
        t = r.toUnicode()
        if 'compound vowels' not in t: nm.setName(t.replace('). Based on Noto Sans CJK KR.', '') + '; seven compound vowels and eleven double finals added). Based on Noto Sans CJK KR.', 0, r.platformID, r.platEncID, r.langID)
f.save(dst)
print('saved', dst, len(order), 'glyphs;', len(new_v), 'vowels,', len(new_t), 'finals,', len(extra), 'closing lookups')
