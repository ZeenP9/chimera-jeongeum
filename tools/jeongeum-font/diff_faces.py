"""Which syllables two builds of the 正音 face draw differently: run it after every font edit, before committing.

usage: python3 diff_faces.py before.woff2 after.woff2
Shapes every initial × vowel × final below with HarfBuzz in both faces and lists the syllables whose glyphs land anywhere
else. A font edit should change exactly the syllables it meant to. Why (2026-12-20): the edit for ᅗᅦᆫᇹ and ᄫᅡᆫᇹ (fb979bb)
shipped a face that also moved the double final ㄴㆆ under 16 vowels after every initial (400 syllables, 깐ᇹ among them),
undoing the 12-14 fixes; nobody compared the whole face, so the user found it on screen.
  e.g. git show HEAD:public/fonts/jeongeum-hangul.woff2 > /tmp/before.woff2
       python3 tools/jeongeum-font/diff_faces.py /tmp/before.woff2 public/fonts/jeongeum-hangul.woff2
"""
import io, sys
import uharfbuzz as hb
from fontTools.ttLib import TTFont
from fontTools.pens.boundsPen import BoundsPen


def load(p):
    f = TTFont(p); f.flavor = None; b = io.BytesIO(); f.save(b)
    return hb.Font(hb.Face(b.getvalue())), f.getGlyphOrder(), f.getGlyphSet()


def ink(face, text):
    font, order, gs = face
    buf = hb.Buffer(); buf.add_str(text); buf.guess_segment_properties(); hb.shape(font, buf, {})
    x, out = 0, []
    for i, p in zip(buf.glyph_infos, buf.glyph_positions):
        bp = BoundsPen(gs); gs[order[i.codepoint]].draw(bp); bd = bp.bounds
        out.append((round(x + p.x_offset + bd[0]), round(x + p.x_offset + bd[2]), round(bd[1]), round(bd[3])) if bd else None)
        x += p.x_advance
    return out


INITIALS = list(range(0x1100, 0x1113)) + [0x1140, 0x114C, 0x1157, 0x1158, 0x1159, 0x112B]
VOWELS = [chr(v) for v in list(range(0x1161, 0x1176)) + [0x119E, 0x119F, 0xD7BA, 0xD7C3, 0x119B, 0x119C, 0x1197]]
# the font's own compound-vowel blocks (build_blocks.py): ㆍㅐ, that's ㅡㅐ, thought's ㅡㆍㅓ, ᆜ+ㅜ, ㅐ+ㅡ, ㅔ+ㅡ, ㅗ+ㅡ, ퟃ+ㅜ,
# ᆜ+ㅛ, ᆜ+ㅗ (2026-12-20: the old list had none of them, so moves of their finals went past the deploy gate unseen)
VOWELS += ['\u119E\u1162', '\u1173\u1162', '\u1173\u119E\u1165', '\u119C\u116E', '\u1162\u1173', '\u1166\u1173',
           '\u1169\u1173', '\uD7C3\u116E', '\u119C\u116D', '\u119C\u1169']
FINALS = ['', '\u11A8', '\u11AB', '\u11AF', '\u11B7', '\u11BC', '\u11C0', '\u11C1', '\u11BF', '\u11F0', '\u11F9', '\u11EB', '\u11E2',
          '\u11AB\u11F9', '\u11EB\u11BC', '\u11EB\u11C0', '\u11EB\u11AB', '\u11F0\u11EB', '\u11B5', '\u11C2\u11C2', '\uD7DD', '\uD7DE']
def changed(before_path, after_path):
    """The syllables (as jamo) the two faces draw differently, and how many were shaped."""
    a, b = load(before_path), load(after_path)
    n, diff = 0, []
    for v in VOWELS:
        for l in INITIALS:
            for t in FINALS:
                s = chr(l) + v + t; n += 1
                if ink(a, s) != ink(b, s):
                    diff.append(s)
    return diff, n


if __name__ == '__main__':
    diff, n = changed(sys.argv[1], sys.argv[2])
    print(f"{n} syllables shaped, {len(diff)} drawn differently")
    for s in diff:
        print(' ', s, ' '.join(f'U+{ord(c):04X}' for c in s))
