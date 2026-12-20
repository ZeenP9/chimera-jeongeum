import { type ReactNode, useLayoutEffect, useRef } from "react";
import { TH_OVERLAP, TH_SCALE, TH_T_DROP, dropsFinal, lowerFinal, parts } from "../jeongeumDraw.ts";

/**
 * A syllable's 正音 as DOM text (jeongeumDraw.ts): the lyric chips (정간보) and the Keys window's
 * "Next". Blocks the 正音 font has (that ㄷ + ㅡㅐ + ㅿㅌ, turn 터 + ㅿㄴ) are plain text in it; only a th
 * pair the font has no block for is still fitted here.
 */

/** Metrics are taken at this size and scaled: at the chips' size they come back rounded to whole pixels. */
const PROBE = 100;
let measure: CanvasRenderingContext2D | null = null;

async function fitTh(el: HTMLSpanElement) {
  const [a, b] = el.children as unknown as [HTMLSpanElement, HTMLSpanElement];
  if (!a || !b) return;
  const cs = getComputedStyle(el);
  const fs = parseFloat(cs.fontSize);
  const font = `${cs.fontStyle} ${cs.fontWeight} ${PROBE}px ${cs.fontFamily}`;
  // the 正音 face is fetched only when its glyphs are first needed (unicode-range): measured before
  // it arrives, the fallback face's boxes put the halves ~2 px too far apart
  await document.fonts?.load(font, el.textContent ?? "").catch(() => {});
  measure ??= document.createElement("canvas").getContext("2d");
  if (!measure) return;
  measure.font = font;
  const k = fs / PROBE;
  const ma = measure.measureText(a.textContent ?? "");
  const mb = measure.measureText(b.textContent ?? "");
  a.style.marginRight = `${(TH_SCALE - 1) * ma.width * k}px`;
  // b's ink starts TH_OVERLAP em before a's ink ends
  b.style.marginLeft = `${(TH_SCALE * ma.actualBoundingBoxRight + TH_SCALE * mb.actualBoundingBoxLeft - TH_SCALE * ma.width) * k - TH_OVERLAP * fs}px`;
  b.style.marginRight = `${(TH_SCALE - 1) * mb.width * k}px`;
  // a pair still drawn, closed by ㅌ: the second half's final ㅌ sits TH_T_DROP em lower, so that half is drawn as an image
  const text = b.dataset.text ?? b.textContent ?? "";
  if (dropsFinal(text)) {
    const low = lowerFinal(text, PROBE, TH_T_DROP);
    if (low) {
      const url = `url(${low.canvas.toDataURL()})`;
      b.dataset.text = text;
      b.classList.add("th-drawn");
      b.style.width = `${low.adv * k}px`;
      b.style.height = `${(low.asc + low.des) * k}px`;
      b.style.verticalAlign = `${-low.des * k}px`;
      b.style.setProperty("mask-image", url);
      b.style.setProperty("-webkit-mask-image", url);
    }
  }
}

/**
 * A syllable block of more than one character (산ᇹ = ㅅ ㅏ ㄴ ㆆ, ᄒᆞᅢᇀ) is drawn by the font as more than
 * one glyph, and the chips' letter-spacing went in between them: in the 정간보 the double final ㄴㆆ stood
 * 0.14 em right of the rest of its block (1.68 px at 12 px; measured 2026-12-20,
 * claude/jeongeum/FONT_jeonggan_offset.md). The font is kept neutral, for the keyboard app and every other
 * place without letter-spacing; here a block takes no spacing inside, and the chip's one spacing after it
 * (.syl .jg-tight).
 */
const MULTI = /[가-힣][ᆨ-ᇿퟋ-ퟻ]+|[ᄀ-ᅟꥠ-ꥼ]+[ᅠ-ᆧힰ-ퟆ]+[ᆨ-ᇿퟋ-ퟻ]*/gu;
function Tight({ text }: { text: string }) {
  const out: ReactNode[] = [];
  let i = 0;
  for (const m of text.matchAll(MULTI)) {
    const at = m.index ?? 0;
    if (at > i) out.push(text.slice(i, at));
    out.push(
      <span key={at} className="jg-tight">
        {m[0]}
      </span>,
    );
    i = at + m[0].length;
  }
  if (i < text.length) out.push(text.slice(i));
  return <>{out}</>;
}

export function JeongeumText({ text }: { text: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const p = parts(text);
  const drawn = p.some((x) => typeof x !== "string");
  useLayoutEffect(() => {
    if (!drawn || !ref.current) return;
    let live = true;
    const run = () => {
      if (!live || !ref.current) return;
      ref.current.querySelectorAll<HTMLSpanElement>(".th-pair").forEach((e) => void fitTh(e));
    };
    run();
    document.fonts?.addEventListener("loadingdone", run);
    return () => {
      live = false;
      document.fonts?.removeEventListener("loadingdone", run);
    };
  }, [text, drawn]);
  // 正音: a Han character with its reading in a Mandarin region after it in IPA, 念(niã) (jeongeum_guan.rs):
  // the IPA is not capitals (x is not X, ɤ has no capital) and is set in a face that has its letters.
  // A Japanese kanji word with its Hepburn, 今日(kyō), 引き出し(hikidashi) (jeongeum_kana.rs), is set the same
  // way, one word or one kanji alike
  const ipa = /^((?:\p{Script=Han}|[々〆ヶ])[\p{Script=Han}\p{Script=Hiragana}\p{Script=Katakana}々〆ヶ]*)\((.+)\)$/u.exec(text);
  if (ipa) {
    return (
      <span aria-label={text}>
        <span className="syl-han">{ipa[1]}</span>
        <span className="syl-ipa">({ipa[2]})</span>
      </span>
    );
  }
  if (!drawn) {
    // all of it is text in the 正音 font; where blocks were joined (that, turn) the label keeps what was written
    const shown = p.join("");
    if (!shown.match(MULTI)) return shown === text ? <>{text}</> : <span aria-label={text}>{shown}</span>;
    return (
      <span aria-label={text}>
        <Tight text={shown} />
      </span>
    );
  }
  return (
    <span ref={ref} aria-label={text}>
      {p.map((x, i) =>
        typeof x === "string" ? (
          <span key={i} aria-hidden="true">
            {x}
          </span>
        ) : (
          <span key={i} className="th-pair" aria-hidden="true">
            <span>{x.th[0]}</span>
            <span data-text={x.th[1]}>
              <span>{x.th[1]}</span>
            </span>
          </span>
        ),
      )}
    </span>
  );
}
