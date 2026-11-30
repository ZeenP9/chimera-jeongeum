/**
 * 正音 Mood box: the Select knob's clicks, clear but small beside the voice: a wooden '도각' as it reaches a
 * dot, and a switch's '달깍' as its centre is pushed in and let out (`clickSamples` below).
 *
 * It never touches the voice. The engine sings in its AudioWorklet and its sound goes master → room →
 * speakers; the click is a short buffer played by its own node straight to the speakers, mixed there by
 * the browser. So it can't hold up or break the engine, it isn't in a recorded clip (the recorder takes
 * the master), it gets no room, and the scopes don't see it. The host plays it with `play(ctx)`; in the
 * plugin it is not played (it would land on the DAW's track).
 */

/** the voice's peak as the engine makes it (≈ 0.75), less 20 dB */
const PEAK = 0.75 * Math.pow(10, -20 / 20);
/** at most one click in this long (s): a fast turn past several dots doesn't rattle */
const GAP = 0.03;

/** One part of the click: noise dying away over `decay` s through a resonance at `f` Hz, `bw` Hz wide. */
function knock(
  rate: number,
  n: number,
  f: number,
  bw: number,
  decay: number,
  seed: number,
): Float64Array {
  const out = new Float64Array(n);
  const r = Math.exp((-2 * Math.PI * bw) / rate);
  const a1 = -2 * r * Math.cos((2 * Math.PI * f) / rate),
    a2 = r * r;
  let s = seed,
    y1 = 0,
    y2 = 0,
    peak = 0;
  for (let i = 0; i < n; i++) {
    s = (s * 1664525 + 1013904223) >>> 0;
    const y =
      (s / 2147483648 - 1) * Math.exp(-i / rate / decay) - a1 * y1 - a2 * y2;
    out[i] = y;
    y2 = y1;
    y1 = y;
    peak = Math.max(peak, Math.abs(y));
  }
  for (let i = 0; i < n; i++) out[i] /= peak;
  return out;
}

/** Which click: the knob reaching a dot, or its centre pushed in (tone-mute) or let out again. */
export type TickKind = "detent" | "mute" | "unmute";

/**
 * A knock and, `lag` s later, a catch at `mix` of it, `len` s long, at PEAK. Fixed seeds: every click of
 * a kind is the same click.
 */
function twoPart(
  rate: number,
  len: number,
  knockAt: [f: number, bw: number, decay: number],
  catchAt: [f: number, bw: number, decay: number],
  lag: number,
  mix: number,
): Float32Array<ArrayBuffer> {
  const n = Math.round(len * rate);
  const d = knock(rate, n, ...knockAt, 5);
  const g = knock(rate, n, ...catchAt, 7);
  const k = Math.round(lag * rate);
  const sum = new Float64Array(n);
  let peak = 0;
  for (let i = 0; i < n; i++) {
    sum[i] = d[i] + (i >= k ? mix * g[i - k] : 0);
    peak = Math.max(peak, Math.abs(sum[i]));
  }
  const out = new Float32Array(n);
  for (let i = 0; i < n; i++) out[i] = (sum[i] / peak) * PEAK;
  return out;
}

/**
 * The clicks the user picked from samples (2026-11-29/30), all 20 dB under the voice:
 * - detent, "dogak wood": a round 850 Hz knock (4 ms) and 4 ms later a 2.4 kHz catch (1.2 ms) at 0.8;
 * - mute, "bakelite": a pushed switch's '달깍', a low 420 Hz knock (7 ms) and 9 ms later a 2.1 kHz
 *   catch (1.4 ms) at 0.9;
 * - unmute, "higher": the same switch let out, its catch four semitones up (2.65 kHz), so the ear can
 *   tell which way it went.
 */
function clickSamples(rate: number, kind: TickKind): Float32Array<ArrayBuffer> {
  if (kind === "detent")
    return twoPart(
      rate,
      0.03,
      [850, 850 * 0.25, 0.004],
      [2400, 2400 * 0.2, 0.0012],
      0.004,
      0.8,
    );
  const f = kind === "mute" ? 2100 : 2650;
  return twoPart(
    rate,
    0.05,
    [420, 420 * 0.3, 0.007],
    [f, f * 0.2, 0.0014],
    0.009,
    0.9,
  );
}

export class Tick {
  private buffers = new Map<TickKind, AudioBuffer>();
  private last = -1;
  /** a small context of its own for the clicks until the voice's has started (see `play`) */
  private own: AudioContext | null = null;

  /**
   * Play a click. `ctx` is the voice's context, or null before the voice has started: the page makes
   * it on the first Sing or key (사용자 지정 2026-12-01: after a refresh the knob clicked only once
   * the voice had sung). Until then the clicks get a context of their own, made on the knob's touch
   * (the page has had a gesture, so the browser lets it run), and closed once the voice's runs.
   */
  play(voice: AudioContext | null, kind: TickKind = "detent"): void {
    let ctx: AudioContext;
    if (voice && voice.state === "running") {
      ctx = voice;
      if (this.own) {
        void this.own.close().catch(() => {});
        this.own = null;
        this.buffers.clear();
        this.last = -1;
      }
    } else {
      if (!this.own) {
        try {
          this.own = new AudioContext({ latencyHint: "interactive" });
        } catch {
          return;
        }
        this.buffers.clear();
        this.last = -1;
      }
      ctx = this.own;
      if (ctx.state !== "running") {
        void ctx.resume().then(
          () => {
            if (ctx.state === "running") this.play(null, kind);
          },
          () => {},
        );
        return;
      }
    }
    // fast turns don't rattle; a push always sounds
    if (
      kind === "detent" &&
      this.last >= 0 &&
      ctx.currentTime - this.last < GAP
    )
      return;
    let buffer = this.buffers.get(kind);
    if (!buffer || buffer.sampleRate !== ctx.sampleRate) {
      const s = clickSamples(ctx.sampleRate, kind);
      buffer = ctx.createBuffer(1, s.length, ctx.sampleRate);
      buffer.copyToChannel(s, 0);
      this.buffers.set(kind, buffer);
    }
    const src = ctx.createBufferSource();
    src.buffer = buffer;
    src.connect(ctx.destination);
    src.start();
    if (kind === "detent") this.last = ctx.currentTime;
  }
}
