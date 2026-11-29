/**
 * Drawing 正音 the way the user writes it, where the font alone cannot (user, 2026-11-29). Shared by
 * the lyric chips (정간보), the Keys window's "Next" and the words at the mouth.
 *
 * - th: 트ᇫ or 드ᇫ followed by a block with no consonant of its own (think 트ᇫᅟᅵᆼ, that 드ᇫᅟᅢᇀ) is
 *   drawn with both halves at 85 % width, their ink overlapping by 0.20 em.
 * - ㅿ + ㅌ ㄷ ㄴ ㄹ: a block closed by ㅿ (the r colour) and followed by a loose ㅌ ㄷ ㄴ ㄹ (earth 어ᇫㅌ스,
 *   turn 터ᇫㄴ, world 워ᇫㄹ드) is drawn as one block with a double final. Unicode has no such
 *   finals. The block is the font's own with an old double final holding the letter on the right (어 + ㄴㅌ): its initial, vowel and
 *   right-hand final are untouched, and only the left letter of its final is replaced, by the ㅿ of the block with ㅿㅂ
 *   (ퟳ), widened 15 % leftward. Where the final row starts and where its two letters part are
 *   measured from the glyphs' pixels, not assumed: a fixed cut at 58 % of the line box ran through
 *   the vowel on the page.
 * - æ: a block with ㆍ then ㅐ (ᄋᆞᅢ, cat ᄏᆞᅢᇀ) is drawn as two glyphs side by side, since no font
 *   composes it: the initial with ㆍ (ᄋᆞ), emboldened and narrowed, then ㅐ with any final (ᅟᅢᇀ).
 *   Open: front 55 % wide and 0.04 em lower, ㅐ 120 % wide, 0.1 em apart. Closed: front 60 %, the
 *   back emboldened and 80 % wide, touching. Widths are of the ink, from its left edge; the gaps are
 *   ink to ink (user, 2026-11-29, tuned on the deployed font).
 *
 * The text itself is never changed: these only draw it.
 */

export const TH_SCALE = 0.85;
export const TH_OVERLAP = 0.2;
const TH = new Set(["트ᇫ", "트ᇫ", "드ᇫ", "드ᇫ"]);
const FILL = "ᅟ";
const PANSIOS = "ᇫ";
/** ㅿㅂ: the double final whose left half is ㅿ */
const PANSIOS_PIEUP = "ퟳ";
/**
 * the loose letter → an old double final with it on the right (ㄴㅌ ㄹㄷ ㄹㄴ ㄹㄹ). Not the modern ㄹㅌ
 * for ㅌ: 엁 is a precomposed glyph, drawn apart from the jamo-composed 어 + ㅿㅂ, so the two do not
 * match above the final row.
 */
const RIGHT: Record<string, string> = { "ㅌ": "ᇉ", "ㄷ": "ᇎ", "ㄴ": "ᇍ", "ㄹ": "ᇐ" };
const WIDEN = 1.15;
// one syllable block: a modern syllable with any trailing finals, a conjoining L+ V+ T* run, or one character
const BLOCK = /[가-힣][ᆨ-ᇿퟋ-ퟻ]*|[ᄀ-ᅟꥠ-ꥼ]+[ᅠ-ᆧힰ-ퟆ]+[ᆨ-ᇿퟋ-ퟻ]*|[\s\S]/gu;
/** the face 正音 is drawn in: the deployed subset first, then the same font if it is installed */
export const JEONGEUM_FONT = '"Jeongeum Hangul", "Noto Sans CJK KR", "Noto Sans KR", sans-serif';
const HANGUL = /[ᄀ-ᇿ㄰-㆏ꥠ-꥿가-퟿]/u;

export type Part = string | { th: [string, string] } | { dj: { lv: string; letter: string; text: string } } | { ae: string };

/** ㆍ + ㅐ in one block (æ): its initial, and its final if any */
const AE = /^([ᄀ-ᅟꥠ-ꥼ]+)\u119e\u1162([ᆨ-ᇿퟋ-ퟻ]*)$/u;

export function hasHangul(text: string): boolean {
  return HANGUL.test(text);
}

export function parts(text: string): Part[] {
  const b = text.match(BLOCK) ?? [];
  const out: Part[] = [];
  for (let i = 0; i < b.length; i++) {
    const next = b[i + 1];
    if (TH.has(b[i]) && next !== undefined && next.startsWith(FILL) && next.length > 1) {
      out.push({ th: [b[i], next] });
      i++;
    } else if (AE.test(b[i])) {
      out.push({ ae: b[i] });
    } else if (b[i].length > 1 && b[i].endsWith(PANSIOS) && next !== undefined && RIGHT[next]) {
      out.push({ dj: { lv: b[i].normalize("NFD").slice(0, -1), letter: next, text: b[i] + next } });
      i++;
    } else if (typeof out[out.length - 1] === "string") {
      out[out.length - 1] += b[i];
    } else {
      out.push(b[i]);
    }
  }
  return out;
}

/** whether the face is loaded for these glyphs; starts loading it if not */
export function ready(font: string, text: string): boolean {
  const f = typeof document !== "undefined" ? document.fonts : undefined;
  if (!f) return true;
  if (f.check(font, text)) return true;
  void f.load(font, text).catch(() => {});
  return false;
}

interface Glyph {
  c: HTMLCanvasElement;
  w: number;
  h: number;
  asc: number;
  des: number;
  adv: number;
}

function glyph(text: string, font: string): Glyph | null {
  const c = document.createElement("canvas");
  const x = c.getContext("2d", { willReadFrequently: true });
  if (!x) return null;
  x.font = font;
  const m = x.measureText(text);
  const asc = Math.ceil(m.fontBoundingBoxAscent);
  const des = Math.ceil(m.fontBoundingBoxDescent);
  c.width = Math.max(1, Math.ceil(m.width));
  c.height = Math.max(1, asc + des);
  x.font = font;
  x.fillStyle = "#fff";
  x.fillText(text, 0, asc);
  return { c, w: c.width, h: c.height, asc, des, adv: m.width };
}

/**
 * Where the two blocks' finals start: the first row from the top where their left halves differ.
 * Above it both are the same initial and vowel (pixel for pixel: same font, same size); a fixed
 * fraction or an empty band does not do, since a vowel's stem can run down to the ㅿ (워).
 */
function finalsStart(a: Uint8ClampedArray, b: Uint8ClampedArray, w: number, h: number): number | null {
  const half = Math.floor(w / 2);
  for (let y = 0; y < h; y++) {
    let diff = 0;
    for (let x = 0; x < half; x++) if (a[(y * w + x) * 4 + 3] > 40 !== b[(y * w + x) * 4 + 3] > 40) diff++;
    if (diff > 0) return y;
  }
  return null;
}

/**
 * Below row `top`: the column between the final's two letters, the one with the least ink near
 * the middle (in the deployed font the ㅿ of ㅿㅂ touches the ㅂ, so there may be no empty one),
 * and the left letter's right edge left of it.
 */
function split(d: Uint8ClampedArray, w: number, h: number, top: number, at?: number): { split: number; right: number } {
  const ink = (px: number, py: number) => d[(py * w + px) * 4 + 3] > 40;
  let best = at ?? -1;
  if (at === undefined) {
    let least = Infinity;
    for (let px = Math.floor(w * 0.3); px < w * 0.7; px++) {
      let n = 0;
      for (let py = top; py < h; py++) if (ink(px, py)) n++;
      if (n < least || (n === least && Math.abs(px - w / 2) < Math.abs(best - w / 2))) {
        least = n;
        best = px;
      }
    }
  }
  let right = -1;
  for (let py = top; py < h; py++) for (let px = 0; px < best; px++) if (ink(px, py) && px > right) right = px;
  return { split: best, right: right + 1 };
}

const pixels = (g: Glyph) => g.c.getContext("2d", { willReadFrequently: true })?.getImageData(0, 0, g.w, g.h).data ?? null;

export interface Drawn {
  canvas: HTMLCanvasElement;
  /** advance width, ascent, descent: canvas pixels */
  adv: number;
  asc: number;
  des: number;
}

const djCache = new Map<string, Drawn | null>();

/** a ㅿ double-final block, white on transparent, at `px` canvas pixels; null if the font cannot make it */
export function doubleFinal(lv: string, letter: string, px: number): Drawn | null {
  const font = `400 ${px}px ${JEONGEUM_FONT}`;
  const key = `${lv}${letter}@${px}`;
  if (djCache.has(key)) return djCache.get(key) ?? null;
  const donor = glyph(lv + RIGHT[letter], font);
  const pp = glyph(lv + PANSIOS_PIEUP, font);
  let out: Drawn | null = null;
  const dd = donor && pixels(donor);
  const pd = pp && pixels(pp);
  if (donor && pp && dd && pd && donor.w === pp.w && donor.h === pp.h) {
    const top = finalsStart(dd, pd, donor.w, donor.h);
    // one split for both: the donor's letters part cleanly, the ㅿ of ㅿㅂ may touch its ㅂ
    const fd = top === null ? null : split(dd, donor.w, donor.h, top);
    const fp = top === null || !fd ? null : split(pd, pp.w, pp.h, top, fd.split);
    const c = document.createElement("canvas");
    c.width = donor.w;
    c.height = donor.h;
    const x = c.getContext("2d");
    if (x && top !== null && fd && fp) {
      x.drawImage(donor.c, 0, 0);
      x.clearRect(0, top, fd.split, donor.h - top); // the ㄹ out
      x.save();
      x.beginPath();
      x.rect(0, top, fp.split, pp.h - top);
      x.clip();
      x.translate(fp.right, 0); // the ㅿ in, 15 % wider, growing leftward
      x.scale(WIDEN, 1);
      x.translate(-fp.right, 0);
      x.drawImage(pp.c, 0, 0);
      x.restore();
      out = { canvas: c, adv: donor.adv, asc: donor.asc, des: donor.des };
    }
  }
  djCache.set(key, out);
  return out;
}

/** th + a block closed by ㅌ (that 드ᇫᅟᅢᇀ): its ㅌ is drawn this much lower, in em (user, 2026-11-29) */
export const TH_T_DROP = 0.01;
const T_FINAL = "\u11c0";

/** whether the second half of a th pair gets its final ㅌ lowered */
export function dropsFinal(b: string): boolean {
  return b.normalize("NFD").endsWith(T_FINAL);
}

const dropCache = new Map<string, Drawn | null>();

/**
 * A block, white on transparent, at `px` canvas pixels, with its final moved down `drop` em: the
 * final is what lies below the lowest empty row. Null if there is no such row.
 */
export function lowerFinal(text: string, px: number, drop: number): Drawn | null {
  const key = `${text}@${px}@${drop}`;
  if (dropCache.has(key)) return dropCache.get(key) ?? null;
  const font = `400 ${px}px ${JEONGEUM_FONT}`;
  const g = glyph(text, font);
  const d = g && pixels(g);
  let out: Drawn | null = null;
  if (g && d) {
    const dy = Math.round(drop * px);
    let top = -1;
    let seen = false;
    for (let y = g.h - 1; y >= 0 && top < 0; y--) {
      let any = false;
      for (let x = 0; x < g.w && !any; x++) any = d[(y * g.w + x) * 4 + 3] > 40;
      if (any) seen = true;
      else if (seen) top = y + 1;
    }
    if (top > 0) {
      const c = document.createElement("canvas");
      c.width = g.w;
      c.height = g.h + dy;
      const x = c.getContext("2d");
      if (x) {
        x.drawImage(g.c, 0, 0, g.w, top, 0, 0, g.w, top);
        x.drawImage(g.c, 0, top, g.w, g.h - top, 0, top + dy, g.w, g.h - top);
        out = { canvas: c, adv: g.adv, asc: g.asc, des: g.des + dy };
      }
    }
  }
  dropCache.set(key, out);
  return out;
}

/** æ (ᄋᆞᅢ): the user's settings, in em and fractions of the ink's width */
export const AE_OPEN = { front: 0.55, frontDrop: 0.04, back: 1.2, backBold: false, gap: 0.1 };
export const AE_CLOSED = { front: 0.6, frontDrop: 0, back: 0.8, backBold: true, gap: 0 };
/** emboldening the font's one weight: an outline this thick, in em (the face has no bold) */
export const AE_BOLD = 0.03;

interface Ink {
  c: HTMLCanvasElement;
  /** where the pen started, the ink's left and right edges: canvas x */
  x0: number;
  l: number;
  r: number;
  asc: number;
  des: number;
  adv: number;
}

/** a glyph with its ink's horizontal extent, optionally emboldened (padded so the outline is not cut) */
function inked(text: string, px: number, bold: boolean): Ink | null {
  const font = `400 ${px}px ${JEONGEUM_FONT}`;
  const c = document.createElement("canvas");
  const x = c.getContext("2d", { willReadFrequently: true });
  if (!x) return null;
  x.font = font;
  const m = x.measureText(text);
  const pad = Math.ceil(px * AE_BOLD) + 2;
  const asc = Math.ceil(m.fontBoundingBoxAscent);
  const des = Math.ceil(m.fontBoundingBoxDescent);
  c.width = Math.ceil(m.width) + 2 * pad;
  c.height = asc + des;
  x.font = font;
  x.fillStyle = x.strokeStyle = "#fff";
  x.fillText(text, pad, asc);
  if (bold) {
    x.lineWidth = AE_BOLD * px;
    x.lineJoin = "round";
    x.strokeText(text, pad, asc);
  }
  const d = x.getImageData(0, 0, c.width, c.height).data;
  let l = c.width;
  let r = -1;
  for (let py = 0; py < c.height; py++)
    for (let p = 0; p < c.width; p++)
      if (d[(py * c.width + p) * 4 + 3] > 40) {
        if (p < l) l = p;
        if (p > r) r = p;
      }
  if (r < 0) return null;
  return { c, x0: pad, l, r: r + 1, asc, des, adv: m.width };
}

const aeCache = new Map<string, Drawn | null>();

/** an æ block (ᄋᆞᅢ, ᄏᆞᅢᇀ), white on transparent, at `px` canvas pixels; null if it is not one */
export function aeBlock(text: string, px: number): Drawn | null {
  const key = `${text}@${px}`;
  if (aeCache.has(key)) return aeCache.get(key) ?? null;
  const m = AE.exec(text);
  let out: Drawn | null = null;
  if (m) {
    const [, init, fin] = m;
    const s = fin ? AE_CLOSED : AE_OPEN;
    const f = inked(`${init}\u119e`, px, true);
    const b = inked(`${FILL}\u1162${fin}`, px, s.backBold);
    if (f && b) {
      // pen at x = 0: the front's ink keeps its left edge, the back's starts the gap after the front's ends
      const fl = f.l - f.x0;
      const fr = fl + (f.r - f.l) * s.front;
      const bl = fr + s.gap * px;
      const br = bl + (b.r - b.l) * s.back;
      const adv = br + Math.max(0, b.adv - (b.r - b.x0)); // the back's own right side bearing
      const dy = Math.round(s.frontDrop * px);
      const asc = Math.max(f.asc, b.asc);
      const des = Math.max(f.des + dy, b.des);
      const c = document.createElement("canvas");
      c.width = Math.max(1, Math.ceil(adv) + 1);
      c.height = asc + des;
      const x = c.getContext("2d");
      if (x) {
        x.save();
        x.translate(fl, asc - f.asc + dy);
        x.scale(s.front, 1);
        x.drawImage(f.c, -f.l, 0);
        x.restore();
        x.save();
        x.translate(bl, asc - b.asc);
        x.scale(s.back, 1);
        x.drawImage(b.c, -b.l, 0);
        x.restore();
        out = { canvas: c, adv, asc, des };
      }
    }
  }
  aeCache.set(key, out);
  return out;
}

const wordCache = new Map<string, Drawn | null>();

/**
 * A whole word, white on transparent, at `px` canvas pixels: plain runs as text, th pairs and ㅿ
 * double finals drawn as above. For canvases (the words at the mouth). Null until the face loads.
 */
export function drawWord(text: string, px: number): Drawn | null {
  const font = `400 ${px}px ${JEONGEUM_FONT}`;
  const key = `${text}@${px}`;
  if (wordCache.has(key)) return wordCache.get(key) ?? null;
  if (!ready(`400 ${px}px ${JEONGEUM_FONT}`, text)) return null;
  const m = document.createElement("canvas").getContext("2d");
  if (!m) return null;
  m.font = font;
  const p = parts(text);
  // lay out first: each piece's x and width
  type Piece = { x: number; draw: (c: CanvasRenderingContext2D, x: number, base: number) => void };
  const pieces: Piece[] = [];
  let x = 0;
  const metrics = m.measureText("가");
  const asc = Math.ceil(metrics.fontBoundingBoxAscent);
  const des = Math.ceil(metrics.fontBoundingBoxDescent);
  for (const part of p) {
    if (typeof part === "string") {
      const at = x;
      pieces.push({ x: at, draw: (c, ox, base) => c.fillText(part, ox + at, base) });
      x += m.measureText(part).width;
    } else if ("th" in part) {
      const [a, b] = part.th;
      const ma = m.measureText(a);
      const mb = m.measureText(b);
      const at = x;
      const bx = TH_SCALE * ma.actualBoundingBoxRight + TH_SCALE * mb.actualBoundingBoxLeft - TH_OVERLAP * px;
      pieces.push({
        x: at,
        draw: (c, ox, base) => {
          c.save();
          c.translate(ox + at, base);
          c.scale(TH_SCALE, 1);
          c.fillText(a, 0, 0);
          c.restore();
          c.save();
          c.translate(ox + at + bx, base);
          c.scale(TH_SCALE, 1);
          const low = dropsFinal(b) ? lowerFinal(b, px, TH_T_DROP) : null;
          if (low) c.drawImage(low.canvas, 0, -low.asc);
          else c.fillText(b, 0, 0);
          c.restore();
        },
      });
      x += bx + TH_SCALE * mb.width;
    } else if ("ae" in part) {
      const d = aeBlock(part.ae, px);
      const at = x;
      const t = part.ae;
      if (d) {
        pieces.push({ x: at, draw: (c, ox, base) => c.drawImage(d.canvas, ox + at, base - d.asc) });
        x += d.adv;
      } else {
        pieces.push({ x: at, draw: (c, ox, base) => c.fillText(t, ox + at, base) });
        x += m.measureText(t).width;
      }
    } else {
      const d = doubleFinal(part.dj.lv, part.dj.letter, px);
      const at = x;
      if (d) {
        pieces.push({ x: at, draw: (c, ox, base) => c.drawImage(d.canvas, ox + at, base - d.asc) });
        x += d.adv;
      } else {
        const t = part.dj.text;
        pieces.push({ x: at, draw: (c, ox, base) => c.fillText(t, ox + at, base) });
        x += m.measureText(t).width;
      }
    }
  }
  const c = document.createElement("canvas");
  c.width = Math.max(1, Math.ceil(x));
  c.height = Math.max(1, asc + des);
  const g = c.getContext("2d");
  if (!g) return null;
  g.font = font;
  g.fillStyle = "#fff";
  for (const piece of pieces) piece.draw(g, 0, asc);
  const out = { canvas: c, adv: x, asc, des };
  if (wordCache.size > 200) wordCache.clear();
  wordCache.set(key, out);
  return out;
}
