import { useLayoutEffect, useRef } from "react";

/**
 * A sung syllable's 正音, with two kinds of letters drawn closer than the font sets them
 * (user, 2026-11-29). Everything else is plain text, and the text itself (copy, screen readers) is
 * unchanged.
 *
 * - th: 트ᇫ or 드ᇫ followed by a block with no consonant of its own (think 트ᇫᅟᅵᆼ, that 드ᇫᅟᅢᇀ) is
 *   drawn with both halves at 85 % width, their ink overlapping by 0.20 em.
 * - ㅿ + ㅌ ㄷ ㄴ ㄹ: a block closed by ㅿ (the r colour) and followed by a loose ㅌ ㄷ ㄴ ㄹ (earth 어ᇫㅌ스,
 *   turn 터ᇫㄴ, world 워ᇫㄹ드) is drawn as one block with a double final. Unicode has no such
 *   finals, so the block is put together from the font's own: the top and the ㅿ from the block
 *   with ㅿㅂ, the right half of the final row from the block with ㄹ + the letter (ㄹㅌ ㄹㄷ ㄹㄴ ㄹㄹ).
 *   The ㅿ is widened 15 %, growing leftward, so the letter beside it does not move.
 *
 * Positions are measured from the glyphs' ink once the 正音 face has loaded, so they hold whichever
 * font the page ends up with.
 */

const SCALE = 0.85;
const OVERLAP = 0.2;
const TH = new Set(["트ᇫ", "트ᇫ", "드ᇫ", "드ᇫ"]);
const FILL = "ᅟ";
const PANSIOS = "ᇫ";
/** ㅿㅂ: the double final whose left half is ㅿ */
const PANSIOS_PIEUP = "ퟳ";
/** the loose letter → a double final with it in the right half */
const RIGHT: Record<string, string> = { "ㅌ": "ᆴ", "ㄷ": "ᇎ", "ㄴ": "ᇍ", "ㄹ": "ᇐ" };
/** where the final row starts, and where it splits, as fractions of the em box */
const ROW = 0.58;
const MID = 0.5;
const WIDEN = 1.15;
// one syllable block: a modern syllable with any trailing finals, a conjoining L+ V+ T* run, or one character
const BLOCK = /[가-힣][ᆨ-ᇿퟋ-ퟻ]*|[ᄀ-ᅟꥠ-ꥼ]+[ᅠ-ᆧힰ-ퟆ]+[ᆨ-ᇿퟋ-ퟻ]*|[\s\S]/gu;

type Part = string | { th: [string, string] } | { dj: [string, string] };

function parts(text: string): Part[] {
  const b = text.match(BLOCK) ?? [];
  const out: Part[] = [];
  for (let i = 0; i < b.length; i++) {
    const next = b[i + 1];
    if (TH.has(b[i]) && next !== undefined && next.startsWith(FILL) && next.length > 1) {
      out.push({ th: [b[i], next] });
      i++;
    } else if (b[i].length > 1 && b[i].endsWith(PANSIOS) && next !== undefined && RIGHT[next]) {
      const lv = b[i].normalize("NFD").slice(0, -1);
      out.push({ dj: [lv + PANSIOS_PIEUP, lv + RIGHT[next]] });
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
let inkCanvas: HTMLCanvasElement | null = null;
/** Metrics are taken at this size and scaled: at the chips' 10 px they come back rounded to whole pixels. */
const PROBE = 100;

/** the right edge of `text`'s ink inside the left part of the final row, in em */
function inkRight(text: string, font: string): number | null {
  inkCanvas ??= document.createElement("canvas");
  inkCanvas.width = PROBE;
  inkCanvas.height = Math.ceil(PROBE * 1.3);
  const c = inkCanvas.getContext("2d", { willReadFrequently: true });
  if (!c) return null;
  c.clearRect(0, 0, inkCanvas.width, inkCanvas.height);
  c.font = font;
  c.textBaseline = "top";
  c.fillText(text, 0, 0);
  const d = c.getImageData(0, 0, inkCanvas.width, inkCanvas.height).data;
  let right = -1;
  for (let y = Math.floor(ROW * PROBE); y < inkCanvas.height; y++) {
    for (let x = 0; x < MID * PROBE; x++) {
      if (d[(y * inkCanvas.width + x) * 4 + 3] > 60 && x > right) right = x;
    }
  }
  return right < 0 ? null : (right + 1) / PROBE;
}

async function fit(el: HTMLSpanElement) {
  const cs = getComputedStyle(el);
  const fs = parseFloat(cs.fontSize);
  const font = `${cs.fontStyle} ${cs.fontWeight} ${PROBE}px ${cs.fontFamily}`;
  // the 正音 face is fetched only when its glyphs are first needed (unicode-range), so wait for it:
  // measured before it arrives, the fallback face's boxes are the wrong ones
  await document.fonts?.load(font, el.textContent ?? "").catch(() => {});
  if (el.classList.contains("dj")) {
    const sios = el.children[1] as HTMLElement | undefined;
    const right = inkRight(sios?.textContent ?? "", font);
    if (sios && right !== null) {
      sios.style.transformOrigin = `${right}em 0`;
      sios.style.transform = `scaleX(${WIDEN})`;
    }
    return;
  }
  const [a, b] = el.children as unknown as [HTMLSpanElement, HTMLSpanElement];
  if (!a || !b) return;
  measure ??= document.createElement("canvas").getContext("2d");
  if (!measure) return;
  measure.font = font;
  const k = fs / PROBE;
  const ma = measure.measureText(a.textContent ?? "");
  const mb = measure.measureText(b.textContent ?? "");
  a.style.marginRight = `${(SCALE - 1) * ma.width * k}px`;
  // b's ink starts OVERLAP em before a's ink ends
  b.style.marginLeft = `${(SCALE * ma.actualBoundingBoxRight + SCALE * mb.actualBoundingBoxLeft - SCALE * ma.width) * k - OVERLAP * fs}px`;
  b.style.marginRight = `${(SCALE - 1) * mb.width * k}px`;
}

export function JeongeumText({ text }: { text: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const p = parts(text);
  const drawn = p.some((x) => typeof x !== "string");
  useLayoutEffect(() => {
    if (!drawn || !ref.current) return;
    let live = true;
    const run = () => live && ref.current?.querySelectorAll<HTMLSpanElement>(".th-pair, .dj").forEach((e) => void fit(e));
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
            <span>{x.th[1]}</span>
          </span>
        ) : (
          <span key={i} className="dj" aria-hidden="true">
            <span className="dj-top">{x.dj[0]}</span>
            <span className="dj-sios">{x.dj[0]}</span>
            <span className="dj-right">{x.dj[1]}</span>
          </span>
        ),
      )}
    </span>
  );
}
