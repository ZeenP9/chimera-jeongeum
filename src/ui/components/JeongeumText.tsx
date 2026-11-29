import { useLayoutEffect, useRef } from "react";
import { JEONGEUM_FONT, TH_OVERLAP, TH_SCALE, TH_T_DROP, aeBlock, doubleFinal, dropsFinal, lowerFinal, parts, ready } from "../jeongeumDraw.ts";

/**
 * A syllable's 正音 as DOM text, with th pairs, ㅿ double finals and æ (ᄋᆞᅢ) drawn the user's way
 * (jeongeumDraw.ts): the lyric chips (정간보) and the Keys window's "Next". The text itself is
 * unchanged, for copying and screen readers.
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
  // that 드ᇫᅟᅢᇀ: the second half's final ㅌ sits TH_T_DROP em lower, so that half is drawn as an image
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

/** the ㅿ double final as one image, its colour the text's (a mask over currentColor) */
async function fitDj(el: HTMLSpanElement) {
  const { lv, letter, text } = el.dataset;
  if (!lv || !letter) return;
  const fs = parseFloat(getComputedStyle(el).fontSize);
  // drawn large and scaled down by the mask: at the chips' 12 px the gap between the vowel and the
  // final row is under a pixel, too small to find
  const px = PROBE;
  const font = `400 ${px}px ${JEONGEUM_FONT}`;
  if (!ready(font, `${lv}ퟳᆴ`)) await document.fonts?.load(font, `${lv}ퟳᆴ`).catch(() => {});
  const d = doubleFinal(lv, letter, px);
  if (!d) return; // stays as the plain text it was rendered with
  const url = `url(${d.canvas.toDataURL()})`;
  el.classList.add("dj-drawn"); // its text child (React's) is hidden, the image shows
  const k = fs / px;
  el.style.width = `${d.adv * k}px`;
  el.style.height = `${(d.asc + d.des) * k}px`;
  el.style.verticalAlign = `${-d.des * k}px`;
  el.style.setProperty("mask-image", url);
  el.style.setProperty("-webkit-mask-image", url);
  el.title = text ?? "";
}

/** æ (ᄋᆞᅢ) as one image, the same way */
async function fitAe(el: HTMLSpanElement) {
  const text = el.dataset.text;
  if (!text) return;
  const fs = parseFloat(getComputedStyle(el).fontSize);
  const px = PROBE;
  const font = `400 ${px}px ${JEONGEUM_FONT}`;
  if (!ready(font, text)) await document.fonts?.load(font, text).catch(() => {});
  const d = aeBlock(text, px);
  if (!d) return;
  const url = `url(${d.canvas.toDataURL()})`;
  el.classList.add("dj-drawn");
  const k = fs / px;
  el.style.width = `${d.adv * k}px`;
  el.style.height = `${(d.asc + d.des) * k}px`;
  el.style.verticalAlign = `${-d.des * k}px`;
  el.style.setProperty("mask-image", url);
  el.style.setProperty("-webkit-mask-image", url);
  el.title = text;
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
      ref.current.querySelectorAll<HTMLSpanElement>(".dj:not(.ae)").forEach((e) => void fitDj(e));
      ref.current.querySelectorAll<HTMLSpanElement>(".ae").forEach((e) => void fitAe(e));
    };
    run();
    document.fonts?.addEventListener("loadingdone", run);
    return () => {
      live = false;
      document.fonts?.removeEventListener("loadingdone", run);
    };
  }, [text, drawn]);
  if (!drawn) return <>{text}</>;
  return (
    <span ref={ref} aria-label={text}>
      {p.map((x, i) =>
        typeof x === "string" ? (
          <span key={i} aria-hidden="true">
            {x}
          </span>
        ) : "th" in x ? (
          <span key={i} className="th-pair" aria-hidden="true">
            <span>{x.th[0]}</span>
            <span data-text={x.th[1]}>
              <span>{x.th[1]}</span>
            </span>
          </span>
        ) : "ae" in x ? (
          <span key={`${i}${x.ae}`} className="dj ae" aria-hidden="true" data-text={x.ae}>
            <span>{x.ae}</span>
          </span>
        ) : (
          <span key={`${i}${x.dj.text}`} className="dj" aria-hidden="true" data-lv={x.dj.lv} data-letter={x.dj.letter} data-text={x.dj.text}>
            <span>{x.dj.text}</span>
          </span>
        ),
      )}
    </span>
  );
}
