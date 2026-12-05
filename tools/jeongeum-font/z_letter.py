"""The Turkish word-final z letter: ᅀ (U+1140) + the vowel filler (U+1160) shown as one glyph.

The glyph is the font's own ᅀᅳ block with the bottom stroke of the triangle taken away and the two legs drawn on down at
their own slope, so that a caret stands over the ㅡ (user, 2026-12-06: sample v3 approved, after a sample the user sent:
「스」 in a font whose ㅅ is a plain caret). Before that the letter was the compatibility ㅿ (U+317F); that code point is left
alone because the site also uses it as the name of the letter, so the text now carries ᅀ + filler, an initial with no vowel.

How: one new glyph at the end of the glyph order, and a new lookup 0 under ccmp (on for every glyph, and first, so it sees
the typed jamo before ljmo / vjmo give them their positional forms). Lookup 0 is a chain context with two rules: ᅀ + filler
followed by a final does nothing (that block keeps its old shape), ᅀ + filler otherwise calls a ligature lookup put at the
end of the lookup list. All other lookup indices move up by one.

Nothing else moves: of every L V (T) sequence (125 x 95 x 138 = 1,638,750, as in build.py) only ᅀ + filler with no final
shapes differently (checked with HarfBuzz, 2026-12-06, again after SCALE).

  python3 z_letter.py final.otf final_z.otf        # after build_blocks.py; then save as woff2 as build.py says
The same script, run on the site's copy of this face (hun-min.com, plugin jeongeum-player), gives that copy the same letter.
"""
import sys
import pathops
from fontTools.ttLib import TTFont
from fontTools.ttLib.tables import otTables as ot
from fontTools.pens.t2CharStringPen import T2CharStringPen
from fontTools.pens.boundsPen import BoundsPen
from fontTools.pens.transformPen import TransformPen

MODEL = 'cid63735'          # ᅀᅳ, one ready-made block in this face
# The whole letter drawn as at a font size 2 px smaller than 16.5 px (user, 2026-12-06: the full-size letter looked too big
# next to ㅿ; the aim is that it and ㅿ look alike in size). Scaled about the baseline (y = 0) and the middle of the advance,
# which stays 920: the letter keeps its place in the line, only smaller.
SCALE = 14.5 / 16.5


def z_outline(gs):
    src = pathops.Path(); gs[MODEL].draw(src.getPen())

    def poly(pts):
        p = pathops.Path(); pen = p.getPen(); pen.moveTo(pts[0])
        for q in pts[1:]:
            pen.lineTo(q)
        pen.closePath(); return p

    def rect(x0, y0, x1, y1): return poly([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
    U = pathops.PathOp
    top = pathops.op(src, rect(0, 392, 920, 1000), U.INTERSECTION)   # the caret: the triangle above its bottom stroke (324-388)
    bar = pathops.op(src, rect(0, 0, 920, 200), U.INTERSECTION)      # the ㅡ (40-106)
    k, cx, apex, w = 0.727, 459, 770, 94     # the legs' outer slope, centre, apex, horizontal thickness (measured on MODEL)
    y_end, y_join = 295, 400                 # legs end two strokes above the ㅡ, as in the user's sample
    ox = lambda y: k * (apex - y)
    left = poly([(cx - ox(y_end), y_end), (cx - ox(y_end) + w, y_end), (cx - ox(y_join) + w, y_join), (cx - ox(y_join), y_join)])
    right = poly([(cx + ox(y_end), y_end), (cx + ox(y_join), y_join), (cx + ox(y_join) - w, y_join), (cx + ox(y_end) - w, y_end)])
    return pathops.op(pathops.op(pathops.op(top, left, U.UNION), right, U.UNION), bar, U.UNION)


def bump(obj, seen):        # every SubstLookupRecord's lookup index + 1 (a lookup goes in at 0)
    if id(obj) in seen:
        return
    seen.add(id(obj))
    if type(obj).__name__ == 'SubstLookupRecord':
        obj.LookupListIndex += 1; return
    if isinstance(obj, list):
        for x in obj:
            bump(x, seen)
        return
    if hasattr(obj, '__dict__'):
        for v in vars(obj).values():
            if isinstance(v, list) or hasattr(v, '__dict__'):
                bump(v, seen)


def cov(glyphs, f):
    c = ot.Coverage(); c.glyphs = sorted(set(glyphs), key=f.getGlyphID); return c


def patch(src, dst):
    f = TTFont(src)
    order = list(f.getGlyphOrder()); gs = f.getGlyphSet(); cm = f.getBestCmap()
    Z, FILL = cm[0x1140], cm[0x1160]
    finals = [cm[u] for u in list(range(0x11A8, 0x1200)) + list(range(0xD7CB, 0xD7FC)) if u in cm]
    cff = f['CFF '].cff; top = cff.topDictIndex[0]; cs = top.CharStrings
    fd = top.FDSelect[order.index(MODEL)]; priv = top.FDArray[fd].Private
    name = 'cid%05d' % (max(int(n[3:]) for n in order if n.startswith('cid')) + 1)
    path = z_outline(gs)
    pen = T2CharStringPen(920 - priv.nominalWidthX, None)
    path.draw(TransformPen(pen, (SCALE, 0, 0, SCALE, 460 * (1 - SCALE), 0)))
    cs.charStringsIndex.append(pen.getCharString(private=priv, globalSubrs=cff.GlobalSubrs))
    cs.charStrings[name] = len(cs.charStringsIndex) - 1
    top.charset.append(name); top.FDSelect.append(fd)
    order.append(name); f.setGlyphOrder(order)
    bp = BoundsPen(None); path.draw(TransformPen(bp, (SCALE, 0, 0, SCALE, 460 * (1 - SCALE), 0)))
    f['hmtx'].metrics[name] = (920, int(round(bp.bounds[0])))
    if 'vmtx' in f:
        f['vmtx'].metrics[name] = f['vmtx'].metrics[MODEL]
    if 'VORG' in f and MODEL in f['VORG'].VOriginRecords:
        f['VORG'].VOriginRecords[name] = f['VORG'].VOriginRecords[MODEL]

    g = f['GSUB'].table
    assert getattr(g, 'FeatureVariations', None) is None
    seen = set()
    for lk in g.LookupList.Lookup:
        bump(lk, seen)
    for fr in g.FeatureList.FeatureRecord:
        fr.Feature.LookupListIndex = [i + 1 for i in fr.Feature.LookupListIndex]

    def lookup(kind, subs):
        lk = ot.Lookup(); lk.LookupType = kind; lk.LookupFlag = 0; lk.SubTable = subs; lk.SubTableCount = len(subs); return lk
    ls = ot.LigatureSubst(); ls.Format = 1
    lig = ot.Ligature(); lig.LigGlyph = name; lig.Component = [FILL]; lig.CompCount = 2
    ls.ligatures = {Z: [lig]}
    g.LookupList.Lookup.insert(0, None)                     # placeholder: the chain lookup
    g.LookupList.Lookup.append(lookup(4, [ls]))
    lig_index = len(g.LookupList.Lookup) - 1

    def chain(lookahead, records):
        st = ot.ChainContextSubst(); st.Format = 3
        st.BacktrackGlyphCount = 0; st.BacktrackCoverage = []
        st.InputGlyphCount = 2; st.InputCoverage = [cov([Z], f), cov([FILL], f)]
        st.LookAheadGlyphCount = len(lookahead); st.LookAheadCoverage = lookahead
        st.SubstCount = len(records); st.SubstLookupRecord = records
        return st
    rec = ot.SubstLookupRecord(); rec.SequenceIndex = 0; rec.LookupListIndex = lig_index
    g.LookupList.Lookup[0] = lookup(6, [chain([cov(finals, f)], []),     # before a final: leave it
                                        chain([], [rec])])
    g.LookupList.LookupCount = len(g.LookupList.Lookup)
    n = 0
    for fr in g.FeatureList.FeatureRecord:
        if fr.FeatureTag == 'ccmp':
            fr.Feature.LookupListIndex.insert(0, 0); fr.Feature.LookupCount = len(fr.Feature.LookupListIndex); n += 1
    assert n >= 1
    if dst.endswith('.woff2'):
        f.flavor = 'woff2'
    f.save(dst)
    return name


if __name__ == '__main__':
    print(patch(sys.argv[1], sys.argv[2]))
