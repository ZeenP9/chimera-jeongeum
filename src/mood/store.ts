import { create } from "zustand";
import { moodHost } from "./host.ts";

/** The four slices of the 正音 switch: left ɨㅣ, top ⊙, right ㅡḥ, bottom ㆆع. */
export type Slice = "i" | "arae" | "eu" | "hieut";
export type Marks = Record<Slice, boolean>;

/** Reading bits the 正音 reader understands (crates/chimera/src/phonetics/jeongeum.rs `MARK_*`). */
export const READ_I = 1; // ᆜ as [ɨ]: Polish, Russian
export const READ_EU = 2; // Sanskrit, Hindi
export const READ_ARAE = 4; // ⊙: English read the British way (jeongeum_en.rs `british`)

/**
 * What the switch asks of the reader. All off is the default (neutral) reading. Left + right together is a
 * mode of its own (French written in 正音), not the two readings at once; its rules are not set yet, so it
 * reads as neutral. The top slice sends READ_ARAE: English lyrics are read the British way, in 正音, and
 * sung so. The bottom slice sends nothing yet.
 */
export function readingBits(m: Marks): number {
  const top = m.arae ? READ_ARAE : 0;
  if (m.i && m.eu) return top;
  return (m.i ? READ_I : 0) | (m.eu ? READ_EU : 0) | top;
}

/**
 * The path text takes to the voice (the top slice, 사용자 지정 2026-11-28):
 *   "ipa"      (off, the default): the input's own front end makes IPA, the engine sings that, and 正音 only
 *              shows it on the canvas (the back dancer);
 *   "jeongeum" (on): the input is first written in 正音, and that 正音 is read to IPA for the engine.
 * Wired for English only (READ_ARAE, read by the engine's English front end); other inputs still take the
 * "ipa" path whatever the slice says.
 */
export function route(m: Marks): "ipa" | "jeongeum" {
  return m.arae ? "jeongeum" : "ipa";
}

/**
 * The Tone page's Select knob (사용자 지정 2026-11-29): whose tones Han characters are read with. Chinese
 * speakers share the characters but read them with their own sounds and tones. The ids are the engine's
 * (jeongeum.rs `HAN_TONES_*`); 北京 and 東北 have their tones and 越 Cantonese its own sounds and tones; the others read
 * without tones, as tone-mute does, until theirs come (사용자 지정 2026-11-30).
 * `name` is what the knob's window shows.
 */
export const HAN_REGIONS = [
  { id: 1, name: "北京", label: "北京(官)" },
  { id: 2, name: "西南", label: "西南(官)" },
  { id: 3, name: "中原", label: "中原(官)" },
  { id: 4, name: "東北", label: "東北(官)" },
  { id: 5, name: "越", label: "Cantonese-越" },
  { id: 6, name: "閩", label: "Min-Nan-閩" },
  { id: 7, name: "客家", label: "Hakka-客家" },
  { id: 8, name: "吳", label: "Shanghai-吳" },
] as const;

interface MoodState {
  /** how much of the room is mixed in (0 = dry, as the engine makes it) */
  room: number;
  /** the room's size (0 small room, 1 large hall) and how live it is for that size (0 to 1) */
  roomSize: number;
  roomDecay: number;
  marks: Marks;
  /** the Select knob's region (`HAN_REGIONS` id) and whether its centre is pushed in (tone-mute) */
  hanRegion: number;
  toneMute: boolean;
  /** where the Select knob points (degrees clockwise from the top): it turns freely, not in steps */
  toneKnobAngle: number;
  setToneKnobAngle: (deg: number) => void;
  setRoom: (v: number) => void;
  setRoomShape: (shape: { roomSize?: number; roomDecay?: number }) => void;
  toggleMark: (k: Slice) => void;
  /** choose a region (and leave tone-mute) */
  setHanRegion: (id: number) => void;
  toggleToneMute: () => void;
}

/**
 * What the engine is sent for the Select knob: the region, plus 16 when muted (jeongeum.rs
 * `HAN_TONES_MUTED`): the region's sounds without its tones.
 */
export function hanTones(s: { hanRegion: number; toneMute: boolean }): number {
  return s.hanRegion + (s.toneMute ? 16 : 0);
}

export const useMood = create<MoodState>((set, get) => ({
  // 19 %: the room 14 dB under the voice
  room: 0.19,
  // a small room, 0.30 s
  roomSize: 0,
  roomDecay: 0.5,
  marks: { i: false, arae: false, eu: false, hieut: false },
  hanRegion: 1,
  toneMute: false,
  // 北京's dot
  toneKnobAngle: -22.5,
  setToneKnobAngle: (deg) => set({ toneKnobAngle: deg }),
  setRoom: (v) => {
    set({ room: v });
    moodHost().setRoom(v);
  },
  setRoomShape: (shape) => {
    set(shape);
    const st = get();
    moodHost().setRoomShape(st.roomSize, st.roomDecay);
  },
  toggleMark: (k) => {
    set((s) => ({ marks: { ...s.marks, [k]: !s.marks[k] } }));
    moodHost().setReadingMarks(readingBits(get().marks));
  },
  setHanRegion: (id) => {
    set({ hanRegion: id, toneMute: false });
    moodHost().setHanTones(hanTones(get()));
  },
  toggleToneMute: () => {
    set((s) => ({ toneMute: !s.toneMute }));
    moodHost().setHanTones(hanTones(get()));
  },
}));

/** Send everything the box holds to the host again: call it whenever the host has a new engine. */
export function resendMood(): void {
  const s = useMood.getState(),
    h = moodHost();
  h.setRoom(s.room);
  h.setRoomShape(s.roomSize, s.roomDecay);
  h.setReadingMarks(readingBits(s.marks));
  h.setHanTones(hanTones(s));
}
