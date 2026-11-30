/**
 * Drawing 正音 the way the user writes it. Shared by the lyric chips (정간보), the Keys window's
 * "Next" and the words at the mouth.
 *
 * Since the 正音 font has the blocks itself (tools/jeongeum-font: ㅡ+ㅐ, ㅿ+ㄴ ㄷ ㄹ ㅁ ㅇ ㅌ), what used
 * to be pasted together as a picture is now plain text in that font (user, 2026-12-01):
 * - th before ㅐ, ㆍㅓ or ㅣ: 드ᇫ + ᅟᅢᇀ (that) is shown as the one block ㄷ + ㅡㅐ + ㅿㅌ, 트ᇫ + ᅟᆟᇀ (thought) as
 *   ㅌ + ㅡㆍㅓ + ㅿㅌ, 트ᇫ + ᅟᅵᆼ (think) as ㅌ + ㅢ + ㅿㅇ: the ㅡ joins the vowel, the ㅿ joins the final.
 * - ㅿ + ㅌ ㄷ ㄴ ㄹ: a block closed by ㅿ (the r colour) and followed by a loose ㅌ ㄷ ㄴ ㄹ (earth 어ᇫㅌ스,
 *   turn 터ᇫㄴ, world 워ᇫㄹ드) is shown as one block with the font's double final.
 *
 * Still drawn, because the font has no block for it:
 * - th before any other vowel, or with a final the font has no ㅿ cluster
 *   for: both halves at 85 % width, their ink overlapping by 0.20 em.
 *
 * The text itself is never changed: these only show it.
 */

export const TH_SCALE = 0.85;
export const TH_OVERLAP = 0.2;
const TH = new Set(["트ᇫ", "트ᇫ", "드ᇫ", "드ᇫ"]);
const FILL = "ᅟ";
const PANSIOS = "ᇫ";
/** the loose letter after a ㅿ final → the final it becomes beside the ㅿ (the font's ㅿㅌ ㅿㄷ ㅿㄴ ㅿㄹ) */
const RIGHT: Record<string, string> = { "ㅌ": "\u11c0", "ㄷ": "\u11ae", "ㄴ": "\u11ab", "ㄹ": "\u11af" };
/** th + this vowel → the vowel with the th's ㅡ in it: ㅡ+ㅐ and ㅡ+ㆍㅓ (the font's own blocks), ㅢ */
const TH_VOWEL: Record<string, string> = { "\u1162": "\u1173\u1162", "\u119f": "\u1173\u119f", "\u1175": "\u1174" };
/** the final after that vowel → the final with the th's ㅿ in it; ㅿㅂ is Unicode's own (U+D7F3) */
const TH_FINAL: Record<string, string> = {
  "": "\u11eb",
  "\u11ab": "\u11eb\u11ab",
  "\u11ae": "\u11eb\u11ae",
  "\u11af": "\u11eb\u11af",
  "\u11b7": "\u11eb\u11b7",
  "\u11bc": "\u11eb\u11bc",
  "\u11c0": "\u11eb\u11c0",
  "\u11b8": "\ud7f3",
};

/** a th pair as one block (that: ㄷ + ㅡㅐ + ㅿㅌ), or null where the font has no such block */
function thBlock(a: string, b: string): string | null {
  const lead = a.normalize("NFD")[0];
  const rest = [...b].slice(1);
  if (rest.length < 1 || rest.length > 2) return null;
  const v = TH_VOWEL[rest[0]];
  const t = TH_FINAL[rest[1] ?? ""];
  return v !== undefined && t !== undefined ? lead + v + t : null;
}

// one syllable block: a modern syllable with any trailing finals, a conjoining L+ V+ T* run, or one character
const BLOCK = /[가-힣][ᆨ-ᇿퟋ-ퟻ]*|[ᄀ-ᅟꥠ-ꥼ]+[ᅠ-ᆧힰ-ퟆ]+[ᆨ-ᇿퟋ-ퟻ]*|[\s\S]/gu;
/** the face 正音 is drawn in: the deployed subset first, then the same font if it is installed */
export const JEONGEUM_FONT = '"Jeongeum Hangul", "Noto Sans CJK KR", "Noto Sans KR", sans-serif';
const HANGUL = /[ᄀ-ᇿ㄰-㆏ꥠ-꥿가-퟿]/u;

export type Part = string | { th: [string, string] };

export function hasHangul(text: string): boolean {
  return HANGUL.test(text);
}

export function parts(text: string): Part[] {
  const b = text.match(BLOCK) ?? [];
  const out: Part[] = [];
  const plain = (t: string) => {
    if (typeof out[out.length - 1] === "string") out[out.length - 1] += t;
    else out.push(t);
  };
  for (let i = 0; i < b.length; i++) {
    const next = b[i + 1];
    if (TH.has(b[i]) && next !== undefined && next.startsWith(FILL) && next.length > 1) {
      const one = thBlock(b[i], next);
      if (one) plain(one);
      else out.push({ th: [b[i], next] });
      i++;
    } else if (b[i].length > 1 && b[i].endsWith(PANSIOS) && next !== undefined && RIGHT[next]) {
      plain(b[i] + RIGHT[next]);
      i++;
    } else {
      plain(b[i]);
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

const pixels = (g: Glyph) => g.c.getContext("2d", { willReadFrequently: true })?.getImageData(0, 0, g.w, g.h).data ?? null;

export interface Drawn {
  canvas: HTMLCanvasElement;
  /** advance width, ascent, descent: canvas pixels */
  adv: number;
  asc: number;
  des: number;
}

/** th + a block closed by ㅌ that stays a drawn pair: its ㅌ is drawn this much lower, in em (user, 2026-11-29) */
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

const wordCache = new Map<string, Drawn | null>();

/**
 * A whole word, white on transparent, at `px` canvas pixels: plain runs as text, th pairs drawn
 * as above. For canvases (the words at the mouth). Null until the face loads.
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
    } else {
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
