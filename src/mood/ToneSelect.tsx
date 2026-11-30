import { useLayoutEffect, useRef, useState } from "react";
import "./mood.css";
import { moodHost } from "./host.ts";
import { HAN_REGIONS, useMood } from "./store.ts";

/**
 * The Tone page's Select knob (사용자 지정 2026-11-29), after McIntosh's input selectors: a silver knob with
 * eight dots 45° apart, a lit red dot on the region chosen, and leader lines to the region names. Han
 * characters in the lyrics are read with that region's tones; pushing the knob's centre is tone-mute (the
 * sounds without their tones, as the original CHIMERA reads them).
 *
 * Turning it works like the host's encoders (src/ui/components/Encoder.tsx): drag up or right to turn it
 * clockwise, 20 px a step (the encoders' 160 px for the whole range, over eight steps), around and around;
 * on touch only horizontal drags turn it. The arrow keys turn it too, and Enter or Space pushes it.
 *
 * Its centre sits under the page's own tab (TONE), whatever the zoom: it is laid out at 150 % on the
 * user's screen, and the tab moves with the zoom.
 */

// the knob's rim, the dots' circle, how far the labels start from the centre, the label rows (px)
const RK = 22;
const RD = 28;
const RL = 38;
// the middle two rows (西南 中原, Min-Nan Hakka) are level with their dots, and their leaders run straight
// across; the top and bottom rows are as far again, and their leaders bend up and down to them
// (사용자 지정 2026-11-29)
const MID = RD * Math.cos((67.5 * Math.PI) / 180);
const ROWS = [-3 * MID, -MID, MID, 3 * MID];
// how steeply the bent leaders climb or fall (from the level)
const CLIMB = (60 * Math.PI) / 180;
const ANG = [22.5, 67.5, 112.5, 157.5];
// left: 北京 西南 中原 東北 from the top; right: Cantonese Min-Nan Hakka Shanghai
const LEFT = [1, 2, 3, 4];
const RIGHT = [5, 6, 7, 8];
// clockwise from the top
const RING = [5, 6, 7, 8, 4, 3, 2, 1];
// the svg's box, in px around the knob's centre: on the left just the labels, so it stays off Bright's dial
const X0 = -84;
const X1 = 108;
const Y0 = -38;
const H = 76;
// turning: the encoders' 270° over 160 px, and a dot lights when the knob points within NEAR° of it
const DEG_PER_PX = 270 / 160;
// 사용자 지정 2026-12-01: 18° was too much; 15°
const NEAR = 15;
// 吳 Shanghai's dot is never chosen (사용자 지정 2026-12-01: its tones will take long to come). Inside its
// neighbours' pull-free span (45° − NEAR either side) the knob runs ahead of the hand, faster the nearer it
// comes to 吳 (사용자 지정 2026-12-01: an accelerating sweep, not a jump to the next dot), and it crosses
// the last REPEL_GAP° either side of 吳 at once, so it never rests on that dot.
const REPELLED = 8;
const REPEL_GAP = 6;
// 사용자 지정 2026-12-01: 0.2 (0.5 was too mild)
const REPEL_POWER = 0.2;
// let go near 吳, the knob slides to the neighbour on its side over this long
const SLIDE_MS = 160;
/** where the knob shows for a hand `off`° from 吳 (|off| < 45° − NEAR): steeper as |off| nears 0 */
const repelled = (off: number) => {
  const span = 45 - NEAR;
  return Math.sign(off || 1) * (REPEL_GAP + (span - REPEL_GAP) * (Math.abs(off) / span) ** REPEL_POWER);
};
// the dots, and the lit one (사용자 지정 2026-11-29: 75 % of the first size)
const DOT = 1.125;
const LIT = 1.425;
// the column is centred on the svg's box, the knob is this far left of that: the window under it moves over too
const OFF = (X0 + X1) / 2;
// the window's text stands on the top of the % under Bright's number (measured at 150 %): the 한자 sit a
// little lower in their line than tone-mute's letters
const DROP_HAN = 11.5;
const DROP_LATIN = 15.2;

const region = (id: number) =>
  HAN_REGIONS.find((r) => r.id === id) ?? HAN_REGIONS[0];
const pt = (deg: number, r: number) =>
  [
    r * Math.sin((deg * Math.PI) / 180),
    -r * Math.cos((deg * Math.PI) / 180),
  ] as const;
/** the dot the knob points at, if it is within NEAR° of one */
const nearest = (deg: number) => {
  for (const id of RING) {
    if (id === REPELLED) continue;
    const d = ((((deg - angleOf(id)) % 360) + 540) % 360) - 180;
    if (Math.abs(d) <= NEAR) return id;
  }
  return null;
};
const angleOf = (id: number) =>
  RING.indexOf(id) < 4 ? ANG[RING.indexOf(id)] : -ANG[LEFT.indexOf(id)];

export function ToneSelect() {
  const hanRegion = useMood((s) => s.hanRegion);
  const mute = useMood((s) => s.toneMute);
  const setRegion = useMood((s) => s.setHanRegion);
  const toggleMute = useMood((s) => s.toggleToneMute);
  const angle = useMood((s) => s.toneKnobAngle);
  const setAngle = useMood((s) => s.setToneKnobAngle);
  const root = useRef<HTMLDivElement>(null);
  const svg = useRef<SVGSVGElement>(null);
  const input = useRef<HTMLInputElement>(null);
  // how far right the svg sits so the knob is under the page's tab
  const [shift, setShift] = useState(0);
  // the right labels' widths, measured: the long outer two are pushed in so all four end on one line
  const [widths, setWidths] = useState<number[] | null>(null);
  const drag = useRef<{
    x: number;
    y: number;
    at: number;
    id: number;
    touch: boolean;
    moved: boolean;
    centre: boolean;
  } | null>(null);
  // the slide off 吳 under way, if any
  const slide = useRef<number | null>(null);

  useLayoutEffect(() => {
    const el = root.current;
    if (!el) return;
    const place = () => {
      const tab = el.closest(".enc-pages")?.querySelector(".enc-tab.on");
      const box = el.getBoundingClientRect();
      if (!tab) return setShift(0);
      const t = tab.getBoundingClientRect();
      const want = t.left + t.width / 2 - box.left + X0;
      setShift(Math.max(0, Math.min(want, box.width - (X1 - X0))));
    };
    place();
    const ro = new ResizeObserver(place);
    ro.observe(el);
    const pages = el.closest(".enc-pages");
    if (pages) ro.observe(pages);
    window.addEventListener("resize", place);
    return () => {
      ro.disconnect();
      window.removeEventListener("resize", place);
    };
  }, []);

  useLayoutEffect(() => {
    const measure = () => {
      const ts = svg.current?.querySelectorAll<SVGTextElement>(".jt-right");
      // each label's tspans, added up: the gap put between 客 and 家 isn't counted
      if (ts && ts.length === 4)
        setWidths(
          Array.from(ts, (t) =>
            Array.from(t.querySelectorAll("tspan")).reduce(
              (w, x) => w + x.getComputedTextLength(),
              0,
            ),
          ),
        );
    };
    measure();
    void document.fonts?.ready.then(measure);
  }, []);

  // the centre pushed in (tone-mute) or let out: a switch's '달깍', its catch higher when let out
  const push = () => {
    moodHost().tick(useMood.getState().toneMute ? "unmute" : "mute");
    toggleMute();
  };
  // turned like a volume knob: it goes where the hand takes it, and as it comes near a dot that region is
  // chosen (and tone-mute let go); between dots the last region chosen holds, with no dot lit.
  // Near a dot the knob is drawn onto it, as if by a magnet (사용자 지정 2026-11-30): it never rests a little
  // off a dot. The hand's own angle is kept by the drag, so pulling on past NEAR° lets it go again.
  const turnTo = (deg: number) => {
    const was = nearest(useMood.getState().toneKnobAngle);
    const off = ((((deg - angleOf(REPELLED)) % 360) + 540) % 360) - 180;
    // near 吳 the knob sweeps on ahead of the hand, and no dot is chosen there
    if (Math.abs(off) < 45 - NEAR) {
      setAngle(angleOf(REPELLED) + repelled(off));
      return;
    }
    const id = nearest(deg);
    setAngle(id !== null ? angleOf(id) : deg);
    // a click as the knob reaches a dot, like a detent
    if (id !== null && id !== was) moodHost().tick();
    if (id !== null && (id !== hanRegion || mute)) setRegion(id);
  };

  // let go inside 吳's span, the knob slides on to the neighbour on its side, eased out, and clicks there
  // as if it had been turned onto it (사용자 지정 2026-12-01)
  const settle = () => {
    const from = useMood.getState().toneKnobAngle;
    const off = ((((from - angleOf(REPELLED)) % 360) + 540) % 360) - 180;
    if (Math.abs(off) >= 45 - NEAR) return;
    const id = off < 0 ? 7 : 4;
    const to = angleOf(id);
    // the short way round: 東北 is stored at −157.5°, just past 吳's 157.5°
    const by = ((((to - from) % 360) + 540) % 360) - 180;
    const t0 = performance.now();
    const step = (t: number) => {
      const k = Math.min(1, (t - t0) / SLIDE_MS);
      if (k < 1) {
        setAngle(from + by * (1 - (1 - k) ** 3));
        slide.current = requestAnimationFrame(step);
        return;
      }
      slide.current = null;
      setAngle(to);
      moodHost().tick();
      if (id !== hanRegion || mute) setRegion(id);
    };
    slide.current = requestAnimationFrame(step);
  };

  // the right labels end on one line, where Min-Nan-閩 ends: Min-Nan starts right after its leader, the long
  // outer two are pushed in, and 客 and 家 are set a little apart (사용자 지정 2026-11-29)
  const start = RL + 2.5;
  const edge = widths ? start + Math.max(widths[1], widths[2]) : null;
  const rightX = (k: number) =>
    widths && edge !== null && (k === 0 || k === 3) ? edge - widths[k] : start;
  const hakkaGap =
    widths && edge !== null ? Math.max(0, edge - start - widths[2]) : 0;

  const leader = (side: -1 | 1, k: number, textX: number) => {
    const ang = side * ANG[k];
    const [dx, dy] = pt(ang, RD);
    const y = ROWS[k];
    const end = side * (Math.abs(textX) - 2.5);
    if (k === 1 || k === 2)
      return `M${(dx + side * 3.5).toFixed(2)} ${dy.toFixed(2)}H${end.toFixed(2)}`;
    // up (or down) and out from the dot, then across
    const ux = side * Math.cos(CLIMB),
      uy = Math.sign(y - dy) * Math.sin(CLIMB);
    const sx = dx + ux * 3,
      sy = dy + uy * 3;
    const bx = sx + (ux * (y - sy)) / uy;
    return `M${sx.toFixed(2)} ${sy.toFixed(2)}L${bx.toFixed(2)} ${y.toFixed(2)}H${end.toFixed(2)}`;
  };

  const chosen = region(hanRegion);
  const lit = mute ? null : nearest(angle);
  const [p1x, p1y] = pt(angle, RK * 0.85);
  const [p2x, p2y] = pt(angle, RK);

  return (
    <div ref={root} className="encoder jt-select">
      <div className="jt-col" style={{ marginLeft: shift, width: X1 - X0 }}>
        <span className="enc-label" aria-hidden="true">
          {" "}
        </span>
        <div
          className="jt-dial"
          onPointerDown={(e) => {
            if (e.button !== 0) return;
            const r = svg.current!.getBoundingClientRect();
            const cx = r.left - X0,
              cy = r.top - Y0;
            (e.currentTarget as Element).setPointerCapture(e.pointerId);
            if (slide.current !== null) cancelAnimationFrame(slide.current);
            slide.current = null;
            drag.current = {
              x: e.clientX,
              y: e.clientY,
              // a slide cut short starts the turn from where the knob now shows
              at: useMood.getState().toneKnobAngle,
              id: e.pointerId,
              touch: e.pointerType === "touch",
              moved: false,
              centre: Math.hypot(e.clientX - cx, e.clientY - cy) <= RK,
            };
            input.current?.focus({ preventScroll: true });
          }}
          onPointerMove={(e) => {
            const d = drag.current;
            if (!d || d.id !== e.pointerId) return;
            const dx = e.clientX - d.x,
              dy = e.clientY - d.y;
            if (Math.hypot(dx, dy) > 3) d.moved = true;
            if (d.touch && Math.abs(dx) < 6) return;
            turnTo(d.at + (d.touch ? dx : dx - dy) * DEG_PER_PX);
          }}
          onPointerUp={(e) => {
            const d = drag.current;
            drag.current = null;
            if (d && d.id === e.pointerId && !d.moved && d.centre) push();
            else if (d) settle();
          }}
          onPointerCancel={() => {
            if (drag.current) settle();
            drag.current = null;
          }}
          onLostPointerCapture={() => {
            if (drag.current) settle();
            drag.current = null;
          }}
        >
          <svg
            ref={svg}
            viewBox={`${X0} ${Y0} ${X1 - X0} ${H}`}
            aria-hidden="true"
          >
            <defs>
              <radialGradient id="jt-glow">
                <stop offset="0" stopColor="#ff4a3d" stopOpacity=".55" />
                <stop offset=".35" stopColor="#ff4a3d" stopOpacity=".18" />
                <stop offset="1" stopColor="#ff4a3d" stopOpacity="0" />
              </radialGradient>
              <radialGradient id="jt-rim" cx="40%" cy="30%" r="80%">
                <stop offset="0" stopColor="#ffffff" />
                <stop offset=".35" stopColor="#d9dde0" />
                <stop offset=".6" stopColor="#8b9196" />
                <stop offset=".8" stopColor="#e9ecee" />
                <stop offset="1" stopColor="#5d6266" />
              </radialGradient>
              <linearGradient id="jt-rim2" x1="0" y1="0" x2="1" y2="1">
                <stop offset="0" stopColor="#fff" />
                <stop offset=".5" stopColor="#9aa0a5" />
                <stop offset="1" stopColor="#f4f6f7" />
              </linearGradient>
              <radialGradient id="jt-face" cx="50%" cy="50%" r="50%">
                <stop offset="0" stopColor="#2a2d30" />
                <stop offset=".7" stopColor="#121416" />
                <stop offset="1" stopColor="#050506" />
              </radialGradient>
            </defs>
            {/* the knob: a silver rim, a knurled edge, a dark face brushed from the centre */}
            <circle cx={1.2} cy={1.8} r={RK + 0.5} fill="#000" opacity={0.8} />
            <circle r={RK} fill="url(#jt-rim)" />
            <circle
              r={RK}
              fill="none"
              stroke="#c9ced2"
              strokeWidth={0.6}
              strokeDasharray=".5 .6"
              opacity={0.8}
            />
            <circle r={RK * 0.85} fill="url(#jt-rim2)" />
            <circle r={RK * 0.77} fill="url(#jt-face)" />
            {Array.from({ length: 60 }, (_, i) => {
              const [ax, ay] = pt(i * 6, 2),
                [bx, by] = pt(i * 6, RK * 0.77);
              return (
                <line
                  key={i}
                  x1={ax}
                  y1={ay}
                  x2={bx}
                  y2={by}
                  stroke="#fff"
                  strokeOpacity={
                    0.03 + 0.05 * Math.abs(Math.cos((i * 12 * Math.PI) / 180))
                  }
                  strokeWidth={0.7}
                />
              );
            })}
            {
              <line
                x1={p1x}
                y1={p1y}
                x2={p2x}
                y2={p2y}
                stroke="#1a1c1e"
                strokeWidth={1.4}
                strokeLinecap="round"
              />
            }
            {([-1, 1] as const).map((side) =>
              (side < 0 ? LEFT : RIGHT).map((id, k) => {
                const [dx, dy] = pt(side * ANG[k], RD);
                const on = id === lit;
                const tx = side < 0 ? -start : rightX(k);
                const r = region(id);
                const [lat, han] =
                  side > 0
                    ? [
                        r.label.slice(0, r.label.lastIndexOf("-")),
                        r.label.slice(r.label.lastIndexOf("-") + 1),
                      ]
                    : [r.label, ""];
                return (
                  <g key={id}>
                    {/* lit, the lamp throws a little light on the black around it, as the 正音 switch's lit slices do */}
                    {on && (
                      <circle cx={dx} cy={dy} r={7} fill="url(#jt-glow)" />
                    )}
                    <circle
                      cx={dx}
                      cy={dy}
                      r={on ? LIT : DOT}
                      className={on ? "jt-dot on" : "jt-dot"}
                    />
                    <path d={leader(side, k, tx)} className="jt-leader" />
                    {side < 0 ? (
                      <text
                        x={tx}
                        y={ROWS[k] + 3.2}
                        textAnchor="end"
                        className="jt-label"
                      >
                        {lat}
                      </text>
                    ) : (
                      <text
                        x={tx}
                        y={ROWS[k] + 3.2}
                        className={`jt-label jt-right${!mute && id === hanRegion ? " chosen" : ""}`}
                      >
                        <tspan className="jt-latin">{lat}-</tspan>
                        {[...han].map((c, i) => (
                          <tspan
                            key={i}
                            dx={i > 0 && k === 2 ? hakkaGap : undefined}
                          >
                            {c}
                          </tspan>
                        ))}
                      </text>
                    )}
                  </g>
                );
              }),
            )}
            <text x={0} y={RK + 28} textAnchor="middle" className="jt-push">
              PUSH - MUTE
            </text>
          </svg>
          <input
            ref={input}
            className="enc-input"
            type="range"
            min={0}
            max={7}
            step={1}
            value={RING.indexOf(hanRegion)}
            aria-label="Tones of Han characters (Enter: tone-mute)"
            aria-valuetext={mute ? "tone-mute" : chosen.label}
            onChange={(e) => {
              const to = Number(e.target.value);
              const from = RING.indexOf(hanRegion);
              // the arrow keys step over 吳, as the hand is pushed off it
              let id = RING[to];
              if (id === REPELLED)
                id = RING[Math.max(0, Math.min(7, to + (to > from ? 1 : -1)))];
              setAngle(angleOf(id));
              setRegion(id);
              moodHost().tick();
            }}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") {
                e.preventDefault();
                push();
              }
            }}
          />
        </div>
        <output
          className={`enc-value jt-value${mute ? " mute" : ""}`}
          style={{
            transform: `translate(${-OFF}px, ${mute ? DROP_LATIN : DROP_HAN}px)`,
          }}
        >
          {mute ? "tone-mute" : chosen.name}
        </output>
        <span className="enc-unit" aria-hidden="true">
          {" "}
        </span>
      </div>
    </div>
  );
}
