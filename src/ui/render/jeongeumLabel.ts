/**
 * label() for text with 正音 in it, on a canvas: the Latin runs in Hershey as label() draws them,
 * the 正音 runs as the lyric chips draw them (jeongeumDraw.ts: blocks joined in the font, th pairs, in the
 * 正音 face, never the system's, which cannot compose old Hangul: ᅙᆞ fell apart into ㆆ ㆍ).
 * Used by the face screen (the words at the mouth, the "Syllable" line), not by the pitch roll.
 */
import { drawWord, hasHangul } from "../jeongeumDraw.ts";
import { label, labelWidth, type LabelOpts } from "./vector.ts";

/** 正音 runs are drawn once at this size (canvas px) and scaled: the words at the mouth shrink every frame */
const PX = 128;
const tinted = new Map<string, HTMLCanvasElement>();
const HANGUL_RUN = /([ᄀ-ᇿ㄰-㆏ꥠ-꥿가-퟿]+)/u;

function tint(text: string, color: string): { c: HTMLCanvasElement; adv: number; asc: number } | null {
  const d = drawWord(text, PX);
  if (!d) return null;
  const key = `${text}|${color}`;
  let c = tinted.get(key);
  if (!c) {
    c = document.createElement("canvas");
    c.width = d.canvas.width;
    c.height = d.canvas.height;
    const x = c.getContext("2d");
    if (!x) return null;
    x.drawImage(d.canvas, 0, 0);
    x.globalCompositeOperation = "source-in";
    x.fillStyle = color;
    x.fillRect(0, 0, c.width, c.height);
    if (tinted.size > 200) tinted.clear();
    tinted.set(key, c);
  }
  return { c, adv: d.adv, asc: d.asc };
}

type Run = { text: string; w: number; img: { c: HTMLCanvasElement; adv: number; asc: number } | null };

function runs(ctx: CanvasRenderingContext2D, text: string, o: LabelOpts): Run[] | null {
  const size = o.size ?? 11;
  const out: Run[] = [];
  for (const t of text.split(HANGUL_RUN)) {
    if (!t) continue;
    if (hasHangul(t)) {
      const img = tint(t, o.color ?? "#fff");
      if (!img) return null; // the face is still loading: label() this frame
      out.push({ text: t, w: (img.adv * size) / PX, img });
    } else out.push({ text: t, w: labelWidth(ctx, t, o), img: null });
  }
  return out;
}

/** width of jeongeumLabel()'s line */
export function jeongeumLabelWidth(ctx: CanvasRenderingContext2D, text: string, o: LabelOpts = {}): number {
  if (!hasHangul(text)) return labelWidth(ctx, text, o);
  const r = runs(ctx, text, o);
  return r ? r.reduce((s, x) => s + x.w, 0) : labelWidth(ctx, text, o);
}

/** label(), with any 正音 in the text drawn as the lyric chips draw it */
export function jeongeumLabel(ctx: CanvasRenderingContext2D, text: string, x: number, y: number, o: LabelOpts = {}): void {
  const r = hasHangul(text) ? runs(ctx, text, o) : null;
  if (!r) return label(ctx, text, x, y, o);
  const size = o.size ?? 11;
  const total = r.reduce((s, x) => s + x.w, 0);
  let at = o.align === "center" ? x - total / 2 : o.align === "right" || o.align === "end" ? x - total : x;
  for (const run of r) {
    if (run.img) {
      const k = size / PX;
      ctx.save();
      ctx.globalCompositeOperation = "lighter";
      ctx.globalAlpha = o.alpha ?? 1;
      ctx.drawImage(run.img.c, at, y - run.img.asc * k, run.img.c.width * k, run.img.c.height * k);
      ctx.restore();
    } else label(ctx, run.text, at, y, { ...o, align: "left" });
    at += run.w;
  }
}
