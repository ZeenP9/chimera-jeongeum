/**
 * 正音 Mood box: the Select knob's detent click as it reaches a dot (사용자 지정 2026-11-29: "dogak wood"
 * of the samples, 18 dB under the voice's peak): a wooden knob's '도각', a round knock and a short catch
 * just after it, clear but small beside the voice.
 *
 * It never touches the voice. The engine sings in its AudioWorklet and its sound goes master → room →
 * speakers; the click is a short buffer played by its own node straight to the speakers, mixed there by
 * the browser. So it can't hold up or break the engine, it isn't in a recorded clip (the recorder takes
 * the master), it gets no room, and the scopes don't see it. The host plays it with `play(ctx)`; in the
 * plugin it is not played (it would land on the DAW's track).
 */

/** the voice's peak as the engine makes it (≈ 0.75), less 18 dB */
const PEAK = 0.75 * Math.pow(10, -18 / 20);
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

/** 30 ms: the '도' (850 Hz, dying over 4 ms) and 4 ms later the '각' (2.4 kHz, 1.2 ms, at 0.8), at PEAK.
 * Fixed seeds: every click is the same click. */
function clickSamples(rate: number): Float32Array<ArrayBuffer> {
  const n = Math.round(0.03 * rate);
  const d = knock(rate, n, 850, 850 * 0.25, 0.004, 5);
  const g = knock(rate, n, 2400, 2400 * 0.2, 0.0012, 7);
  const lag = Math.round(0.004 * rate);
  const sum = new Float64Array(n);
  let peak = 0;
  for (let i = 0; i < n; i++) {
    sum[i] = d[i] + (i >= lag ? 0.8 * g[i - lag] : 0);
    peak = Math.max(peak, Math.abs(sum[i]));
  }
  const out = new Float32Array(n);
  for (let i = 0; i < n; i++) out[i] = (sum[i] / peak) * PEAK;
  return out;
}

export class Tick {
  private buffer: AudioBuffer | null = null;
  private last = -1;

  play(ctx: AudioContext): void {
    if (ctx.state !== "running") return;
    if (this.last >= 0 && ctx.currentTime - this.last < GAP) return;
    if (!this.buffer || this.buffer.sampleRate !== ctx.sampleRate) {
      const s = clickSamples(ctx.sampleRate);
      this.buffer = ctx.createBuffer(1, s.length, ctx.sampleRate);
      this.buffer.copyToChannel(s, 0);
    }
    const src = ctx.createBufferSource();
    src.buffer = this.buffer;
    src.connect(ctx.destination);
    src.start();
    this.last = ctx.currentTime;
  }
}
