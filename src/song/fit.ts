/**
 * Anyone's words onto a tune: the lyrics' lines go onto the tune's phrases in turn (round the
 * tune again if there are more lines), and each line is fitted to its phrase's notes without
 * changing the phrase's length in beats:
 *  - more syllables than notes: the longest note splits in two (same pitch) until there are enough
 *  - fewer: each syllable takes a run of notes, its vowel held from one pitch to the next (a
 *    melisma, as "-" does in Sing), the extra notes going to the line's last syllables; with less
 *    than half a note's worth of syllables, the shortest neighbouring notes merge first
 * A line too long for one phrase splits at a word end; a line of a word or two joins the next.
 */
import type { Syllable, SungNote } from "../wasm/types.ts";
import type { Tune } from "./tunes.ts";

/** the tune's typical phrase, in notes: the line length the lyrics are cut to */
export function phraseSize(tune: Tune): number {
  return Math.max(1, Math.round(tune.phrases.reduce((n, p) => n + p.length, 0) / tune.phrases.length));
}

/** The lyrics' syllables in lines of about `size` (as indices into `syls`). */
export function lines(syls: Syllable[], size: number): number[][] {
  const raw: number[][] = [];
  let cur: number[] = [];
  for (let i = 0; i < syls.length; i++) {
    cur.push(i);
    if (syls[i].phraseEnd) {
      raw.push(cur);
      cur = [];
    }
  }
  if (cur.length) raw.push(cur);
  const short = (p: number[]) => p.length < size / 3;
  const fits = (a: number[], b: number[]) => a.length + b.length <= 1.5 * size;
  // "Oh, yeah, baby": a line of a word or two joins the next one (the last joins the one before)
  const merged: number[][] = [];
  for (const p of raw) {
    const prev = merged[merged.length - 1];
    if (prev && short(prev) && fits(prev, p)) prev.push(...p);
    else merged.push([...p]);
  }
  if (merged.length > 1) {
    const last = merged[merged.length - 1], prev = merged[merged.length - 2];
    if (short(last) && fits(prev, last)) prev.push(...merged.pop()!);
  }
  // a long line: cut at the word ends nearest equal parts (never before a held vowel)
  const out: number[][] = [];
  for (const p of merged) {
    if (p.length <= 1.5 * size) {
      out.push(p);
      continue;
    }
    const k = Math.ceil(p.length / size);
    let start = 0;
    for (let c = 1; c < k; c++) {
      const target = Math.round((c * p.length) / k);
      let cut = -1;
      for (let i = start + 1; i < p.length; i++) if (syls[p[i - 1]].wordEnd && !syls[p[i]].melisma && (cut < 0 || Math.abs(i - target) < Math.abs(cut - target))) cut = i;
      if (cut < 0) break;
      out.push(p.slice(start, cut));
      start = cut;
    }
    out.push(p.slice(start));
  }
  return out;
}

/**
 * One line onto one phrase's notes (see the file's comment). The last note ends the phrase, and
 * only it. `from[k]` is the line's syllable note k sings (a held vowel: the syllable it holds).
 */
export function fitLine(line: Syllable[], phrase: readonly [number, number][]): { notes: SungNote[]; from: number[] } {
  const n = line.length;
  if (!n) return { notes: [], from: [] };
  const notes = phrase.map(([midi, beats]) => ({ midi, beats }));
  while (notes.length < n) {
    let k = 0;
    for (let i = 1; i < notes.length; i++) if (notes[i].beats > notes[k].beats) k = i;
    const half = notes[k].beats / 2;
    notes.splice(k, 1, { midi: notes[k].midi, beats: half }, { midi: notes[k].midi, beats: half });
  }
  // merge the shortest neighbours, keeping the first's pitch (the phrase's last note keeps its own)
  while (notes.length > 2 * n) {
    let k = 0;
    const last = notes.length > 2 ? notes.length - 2 : notes.length - 1;
    for (let i = 1; i < last; i++) if (notes[i].beats + notes[i + 1].beats < notes[k].beats + notes[k + 1].beats) k = i;
    notes.splice(k, 2, { midi: notes[k].midi, beats: notes[k].beats + notes[k + 1].beats });
  }
  const m = notes.length;
  // note j sings syllable at(j); counted from the end, so spare notes go to the last syllables
  const at = (j: number) => n - 1 - Math.floor(((m - 1 - j) * n) / m);
  const out = notes.map((note, j) => {
    const s = line[at(j)];
    const held = j > 0 && at(j - 1) === at(j);
    const syl: Syllable = held ? { text: "~", onset: [], nucleus: s.nucleus, coda: [], melisma: true, wordEnd: s.wordEnd, phraseEnd: false } : { ...s, phraseEnd: false };
    if (j === m - 1) syl.phraseEnd = true;
    return { midi: note.midi, beats: note.beats, syl };
  });
  return { notes: out, from: notes.map((_, j) => at(j)) };
}

/**
 * The whole song: every line on its phrase, `shift` semitones from the tune's pitch. `from[k]` is
 * the index in `syls` of the syllable note k sings.
 */
export function fitSong(tune: Tune, syls: Syllable[], shift = 0): { notes: SungNote[]; from: number[] } {
  const notes: SungNote[] = [], from: number[] = [];
  lines(syls, phraseSize(tune)).forEach((line, k) => {
    const phrase = tune.phrases[k % tune.phrases.length];
    const sung = withMuteE(line.map((i) => syls[i]), line, phrase.length);
    const f = fitLine(sung.syls, phrase);
    for (const n of f.notes) notes.push({ ...n, midi: n.midi + shift });
    for (const j of f.from) from.push(sung.index[j]);
  });
  return { notes, from };
}

/**
 * 正音 (프랑스어): 줄에 음표가 남으면, 남는 만큼 낱말 끝 e muet (`muteE`) 를 앞에서부터 차례로 음절로 넣는다
 * (사용자 지정 2026-12-13: (나) 음표가 남을 때만, 작시법의 e caduc 규칙). 앞 음절의 끝 받침 (첫소리가 될 수 있는 무리) 이 그 첫소리로 가고,
 * 앞 음절의 표기 (正音) 는 그대로 둔다 (ᄁᆟᆷ믜). 그래도 남는 음표는 전처럼 멜리스마. `index`: 각 음절의 `syls` 자리
 * (넣은 e 는 앞 음절의 자리).
 */
export function withMuteE(line: Syllable[], index: number[], noteCount: number): { syls: Syllable[]; index: number[] } {
  let spare = noteCount - line.length;
  if (spare <= 0 || !line.some((s) => s.muteE?.length)) return { syls: line, index };
  const syls: Syllable[] = [], at: number[] = [];
  line.forEach((s, i) => {
    const e = s.muteE?.[0];
    if (e && spare > 0 && s.coda.length) {
      spare--;
      const text = s.text.endsWith(e.text) && s.text.length > e.text.length ? s.text.slice(0, s.text.length - e.text.length) : s.text;
      syls.push({ ...s, text, coda: s.coda.slice(0, s.coda.length - e.onset.length), wordEnd: false, phraseEnd: false, muteE: undefined, ...(e.muteHost ? { jeongeum: e.muteHost, jeongeumQuick: undefined } : {}) });
      syls.push({ ...e, wordEnd: s.wordEnd, phraseEnd: s.phraseEnd });
      at.push(index[i], index[i]);
    } else {
      syls.push(s);
      at.push(index[i]);
    }
  });
  return { syls, index: at };
}

/** 正音 한 음절 표기의 마지막 글자에서 받침을 뗀다 (픟햍 → 픟해, ᄅᆛᆫ → ᄅᆛ) */
function withoutFinal(jeongeum: string): string {
  const c = jeongeum.charCodeAt(jeongeum.length - 1);
  if (c >= 0xac00 && c <= 0xd7a3) return jeongeum.slice(0, -1) + String.fromCharCode(c - ((c - 0xac00) % 28));
  const final = (c >= 0x11a8 && c <= 0x11ff) || (c >= 0xd7cb && c <= 0xd7fb);
  return final ? jeongeum.slice(0, -1) : jeongeum;
}

/**
 * 正音 (프랑스어 곡, `tune.french`): 곡의 제 가사를 악보의 음절로 나눈다: lune 은 lu-ne, Prête-moi 는 Prê-te-moi. 읽개는 작시법대로
 * 줄 끝과 붙임표 앞의 e 를 세지 않으므로, `read` 로 같은 가사를 줄과 붙임표 없이 이어 읽어 e 를 가져온다. 숨 쉬는 자리는 적힌
 * 가사 그대로다. 앞 음절의 표기에서는 e 로 넘어간 받침을 뗀다: 픟해 띄 므와, ᄅᆛ 늬 (사용자 지정 2026-12-26, 이 곡의 제 가사만.
 * 다른 가사는 `withMuteE` 의 ᄁᆟᆷ 믜 그대로).
 */
export function scoreSyllables(syls: Syllable[], lyrics: string, read: (text: string) => Syllable[]): Syllable[] {
  const flow = read(lyrics.replace(/[\n-]+/g, " "));
  if (flow.length !== syls.length) return syls;
  const line = syls.map((s, i) => ({ ...s, muteE: s.muteE ?? flow[i].muteE }));
  const { syls: out, index } = withMuteE(line, line.map((_, i) => i), Infinity);
  return out.map((s, k) =>
    index[k] === index[k + 1] && s.jeongeum && !line[index[k]].muteE?.[0].muteHost ? { ...s, jeongeum: withoutFinal(s.jeongeum), jeongeumQuick: undefined } : s,
  );
}

/** 읽기용 곡에서 자음 묶음으로 세지 않는 소리: 반모음과, 된소리·모음 첫머리의 성문 폐쇄 (까 [k ʔ], 과 [k w]) */
const NOT_A_CLUSTER = new Set(["j", "w", "ɥ", "ɰ", "ʔ"]);
/** 읽기용 곡에서 자음 묶음의 자음 하나에 더 주는 박 */
export const READ_CLUSTER_BEATS = 0.5;

/**
 * 읽기용 곡이 음절에 더 주는 박: 초성과 종성 각각에서 첫 자음 뒤의 자음마다 `READ_CLUSTER_BEATS`
 * (사용자 지정 2026-12-12). 한 박(280 bpm 에서 0.21초)에 폴란드어 szczy [ʃ tʃ ɨ] 를 넣으면 모음이 0.05초쯤만 남아
 * 폐쇄음의 무음이 촘촘히 이어져 말더듬처럼 들렸다. 자음 묶음이 없는 한국어·한자 음절은 그대로 한 박.
 */
export function readExtraBeats(syl: Syllable): number {
  const extra = (segs: Syllable["onset"]) => Math.max(0, segs.filter((x) => !NOT_A_CLUSTER.has(x.ipa)).length - 1);
  return READ_CLUSTER_BEATS * (extra(syl.onset) + extra(syl.coda));
}

/**
 * 正音: 읽기용 곡 (`tune.read`). 가사의 줄(구 끝)마다 음절 하나에 한 박짜리 음 하나, 줄 끝 음절은 곡의 끝 음
 * 길이만큼 길게 (숨이 거기서 나온다). 자음이 몰린 음절은 그만큼 더 길다 (`readExtraBeats`). 높이는 곡의 첫 음에서
 * 줄 안에서 `fall` 반음을 고르게 내려가고 줄 끝은 `end` 반음 더 내려간다. 음절의 성조 굽이는 그 음 위에 그대로 실린다.
 */
export function readSong(tune: Tune, syls: Syllable[], shift = 0): { notes: SungNote[]; from: number[] } {
  const read = tune.read ?? { fall: 0, end: 0 };
  const first = tune.phrases[0][0], lastNote = tune.phrases[0][tune.phrases[0].length - 1];
  const notes: SungNote[] = [], from: number[] = [];
  let line: number[] = [];
  const flush = () => {
    const n = line.length;
    line.forEach((i, j) => {
      const last = j === n - 1;
      const midi = first[0] + shift - (n > 1 ? (read.fall * j) / (n - 1) : 0) - (last && n > 1 ? read.end : 0);
      notes.push({ midi, beats: (last ? lastNote[1] : first[1]) + readExtraBeats(syls[i]), syl: { ...syls[i], phraseEnd: last } });
      from.push(i);
    });
    line = [];
  };
  syls.forEach((s, i) => {
    line.push(i);
    if (s.phraseEnd) flush();
  });
  flush();
  return { notes, from };
}

/** The words a tune is sung on when none are given: "la" on every note. */
export function la(tune: Tune): string {
  return tune.phrases.map((p) => p.map(() => "la").join(" ")).join("\n");
}
