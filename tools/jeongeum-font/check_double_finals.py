"""Under every vowel the font builds, a double final made of one jamo twice (ㆅ = ᇂᇂ) stands where the single
final stands. 2026-12-20: the 正音 face was made neutral (793a53a: shifts that had compensated the 정간보's
letter-spacing undone), but ㆅ under ㆍㅐ ㅡㅐ ㅡㆍㅓ ㅐㅡ kept the old shifts, 0.13–0.27 em left of ᇂ
(found by the 정음키보드 app's agent). Usage: python3 check_double_finals.py <face>; exits 1 on a miss."""
import io, sys
import uharfbuzz as hb
from fontTools.ttLib import TTFont
from fontTools.pens.boundsPen import BoundsPen

# The compound vowels the font builds itself (build_blocks.py), and plain ones for reference. Under ㅓ and ㅣ the
# ㆅ block (99e2528) stands 0.03–0.05 em right of ᇂ as drawn on 2026-12-17; left as it is until the author decides.
VOWELS = {"ㅏ": "\u1161", "ㅗ": "\u1169", "ㅜ": "\u116E", "ㅡ": "\u1173", "ㆍ": "\u119E",
          "ᆜ": "\u119C", "ㆍㅐ": "\u119E\u1162", "ㅡㅐ": "\u1173\u1162", "ㅡㆍㅓ": "\u1173\u119E\u1165",
          "ᆜㅜ": "\u119C\u116E", "ㅐㅡ": "\u1162\u1173", "ㅔㅡ": "\u1166\u1173", "ㅗㅡ": "\u1169\u1173"}
LIMIT = 30  # units of 1000 per em


def main(path):
    f = TTFont(path); f.flavor = None; b = io.BytesIO(); f.save(b)
    font = hb.Font(hb.Face(b.getvalue())); order = f.getGlyphOrder(); gs = f.getGlyphSet()

    def last_ink(s):
        buf = hb.Buffer(); buf.add_str(s); buf.guess_segment_properties(); hb.shape(font, buf, {})
        x = 0; box = None
        for i, q in zip(buf.glyph_infos, buf.glyph_positions):
            bp = BoundsPen(gs); gs[order[i.codepoint]].draw(bp)
            if bp.bounds: box = (x + q.x_offset + bp.bounds[0], x + q.x_offset + bp.bounds[2])
            x += q.x_advance
        return (box[0] + box[1]) / 2

    bad = []
    for name, v in VOWELS.items():
        for l in "\u1100\u1112\u1109\u1106":
            d = last_ink(l + v + "\u11C2\u11C2") - last_ink(l + v + "\u11C2")
            if abs(d) > LIMIT:
                bad.append(f"{l}{v}ᇂᇂ ({name}): ㆅ {d / 1000:+.3f} em from ᇂ")
    print(f"{len(VOWELS) * 4} checked, {len(bad)} off"); print("\n".join(bad))
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
