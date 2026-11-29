import { useLayoutEffect, useRef } from "react";

/**
 * A sung syllable's 正音, with each th pair drawn as one letter: 트ᇫ or 드ᇫ followed by a block
 * that has no consonant of its own (think 트ᇫᅟᅵᆼ, that 드ᇫᅟᅢᇀ) is drawn with both halves at 85 %
 * width and their ink overlapping by 0.20 em (user, 2026-11-29). Everything else is plain text.
 * The overlap is measured from the glyphs' ink, so it holds whichever font the page falls back to.
 */

const SCALE = 0.85;
const OVERLAP = 0.2;
const TH = new Set(["트ᇫ", "트ᇫ", "드ᇫ", "드ᇫ"]);
const FILL = "ᅟ";
// one syllable block: a modern syllable with any trailing finals, a conjoining L+ V+ T* run, or one character
const BLOCK = /[가-힣][ᆨ-ᇿퟋ-ퟻ]*|[ᄀ-ᅟꥠ-ꥼ]+[ᅠ-ᆧힰ-ퟆ]+[ᆨ-ᇿퟋ-ퟻ]*|[\s\S]/gu;

type Part = string | [string, string];

function parts(text: string): Part[] {
  const b = text.match(BLOCK) ?? [];
  const out: Part[] = [];
  for (let i = 0; i < b.length; i++) {
    if (TH.has(b[i]) && i + 1 < b.length && b[i + 1].startsWith(FILL) && b[i + 1].length > 1) {
      out.push([b[i], b[i + 1]]);
      i++;
    } else if (typeof out[out.length - 1] === "string") {
      out[out.length - 1] += b[i];
    } else {
      out.push(b[i]);
    }
  }
  return out;
}

let measure: CanvasRenderingContext2D | null = null;

function fit(pair: HTMLSpanElement) {
  const [a, b] = pair.children as unknown as [HTMLSpanElement, HTMLSpanElement];
  if (!a || !b) return;
  measure ??= document.createElement("canvas").getContext("2d");
  if (!measure) return;
  const cs = getComputedStyle(pair);
  const fs = parseFloat(cs.fontSize);
  measure.font = `${cs.fontStyle} ${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
  const ma = measure.measureText(a.textContent ?? "");
  const mb = measure.measureText(b.textContent ?? "");
  a.style.marginRight = `${(SCALE - 1) * ma.width}px`;
  // b's ink starts OVERLAP em before a's ink ends
  b.style.marginLeft = `${SCALE * ma.actualBoundingBoxRight - OVERLAP * fs + SCALE * mb.actualBoundingBoxLeft - SCALE * ma.width}px`;
  b.style.marginRight = `${(SCALE - 1) * mb.width}px`;
}

export function JeongeumText({ text }: { text: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const p = parts(text);
  const paired = p.some((x) => typeof x !== "string");
  useLayoutEffect(() => {
    if (!paired || !ref.current) return;
    const run = () => ref.current?.querySelectorAll<HTMLSpanElement>(".th-pair").forEach(fit);
    run();
    let live = true;
    document.fonts?.ready.then(() => live && run());
    return () => {
      live = false;
    };
  }, [text, paired]);
  if (!paired) return <>{text}</>;
  return (
    <span ref={ref} aria-label={text}>
      {p.map((x, i) =>
        typeof x === "string" ? (
          <span key={i} aria-hidden="true">
            {x}
          </span>
        ) : (
          <span key={i} className="th-pair" aria-hidden="true">
            <span>{x[0]}</span>
            <span>{x[1]}</span>
          </span>
        ),
      )}
    </span>
  );
}
