import { create } from "zustand";
import { moodHost } from "./host.ts";

/** The four slices of the 正音 switch: left ɨㅣ, top ⊙, right ㅡḥ, bottom ㆆع. */
export type Slice = "i" | "arae" | "eu" | "hieut";
export type Marks = Record<Slice, boolean>;

/** Reading bits the 正音 reader understands (crates/chimera/src/phonetics/jeongeum.rs `MARK_*`). */
export const READ_I = 1; // ᆜ as [ɨ]: Polish, Russian
export const READ_EU = 2; // Sanskrit, Hindi
export const READ_ARAE = 4; // ⊙: English read the British way (jeongeum_en.rs `british`)
export const READ_AIN = 8; // ㆆع: Arabic script read the standard way (jeongeum_ar.rs)
export const READ_FR = 16; // left + right together: Latin script read as French (french.rs)

/**
 * What the switch asks of the reader. All off is the default (neutral) reading. Left + right together is a
 * mode of its own, not the two readings at once: it sends READ_FR alone, and Latin-script lyrics are read as
 * Paris French (사용자 지정 2026-12-11 ~ 12); other scripts are read as with both slices off. The top slice sends READ_ARAE: English lyrics are read the British way, in 正音, and
 * sung so. The bottom slice sends READ_AIN, and with the top slice it sets how Arabic script is read
 * (사용자 지정 2026-12-10, DESIGN_arabic.md): both off, not read, as upstream; bottom alone, the standard
 * reading with its romanization shown; top alone, the Cairo reading in 正音; both, the standard reading in 正音.
 */
export function readingBits(m: Marks): number {
  const top = (m.arae ? READ_ARAE : 0) | (m.hieut ? READ_AIN : 0);
  if (m.i && m.eu) return top | READ_FR;
  return (m.i ? READ_I : 0) | (m.eu ? READ_EU : 0) | top;
}

/*
 * The north slice (⊙, 사용자 지정 2026-11-30, DESIGN_jeongeum_plugin.md) makes CHIMERA a Korean: the engine
 * sings from the user's tuned vowel chart instead of upstream's, the 正音 reader reads Hangul instead of
 * upstream's Korean front end, and English is read the British way (all on READ_ARAE). Off, with every
 * slice off, the plugin leaves CHIMERA as upstream made it. (Before 2026-11-30 the slice was planned as a
 * route, input → 正音 → the 正音 reader → the engine; that plan is dropped, with `route()`.)
 */

/**
 * The Tone page's Select knob (사용자 지정 2026-11-29): whose tones Han characters are read with. Chinese
 * speakers share the characters but read them with their own sounds and tones. The ids are the engine's
 * (jeongeum.rs `HAN_TONES_*`); 北京 has its tones and 西南, 中原, 東北, 越 Cantonese, 閩 Min-Nan and 客家 Hakka their own sounds and tones; 吳 reads
 * without tones, as tone-mute does, until its own come (사용자 지정 2026-11-30).
 * `name` is what the knob's window shows: a region that reads one city's table names the city (사용자 지정
 * 2026-12-01; 越 is 香港 and 閩 is 臺北, 2026-12-02). 客家 reads 梅縣's and stays bare: the name is not one a
 * Korean reader knows, and 客家 already says whose speech it is.
 */
export const HAN_REGIONS = [
  { id: 1, name: "北京", label: "北京(官)" },
  { id: 2, name: "西南(成都)", label: "西南(官)" },
  { id: 3, name: "中原(西安)", label: "中原(官)" },
  { id: 4, name: "東北(哈爾濱)", label: "東北(官)" },
  { id: 5, name: "越(香港)", label: "Cantonese-越" },
  { id: 6, name: "閩(臺北)", label: "Min-Nan-閩" },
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
  /** set some slices at once (a French tune turns left and right on, and gives them back) */
  setMarks: (m: Partial<Marks>) => void;
  /** choose a region (and leave tone-mute) */
  setHanRegion: (id: number) => void;
  toggleToneMute: () => void;
}

/** Which of a syllable's three layers the page shows: what was typed, its romanization, or its 正音. */
export type Layer = "text" | "roman" | "jeongeum";

/**
 * The layer the page shows for a syllable (사용자 지정 2026-12-10; before, any slice brought the 正音 out):
 * - all four slices off: `text`, the lyrics as typed (원간보), as upstream shows them;
 * - the top slice (⊙) on: the 正音 layer (정간보), whatever else is on. CHIMERA is a Korean then, and 正音
 *   is what a Korean reader knows;
 * - the top slice off and any other on: the romanization an English reader knows for a script that is not
 *   Latin's (`roman`: pinyin, Jyutping, Tâi-lô, Hepburn, IAST; Arabic script's ALA-LC is in `text` itself
 *   under the bottom slice). Latin-script lyrics have no such layer and stay as spelled.
 */
export function shownLayer(m: Marks): Layer {
  if (m.arae) return "jeongeum";
  return m.i || m.eu || m.hieut ? "roman" : "text";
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
  // 北京 with PUSH-MUTE lit: upstream's reading of Han characters, until the knob is turned (사용자 지정 2026-11-30)
  hanRegion: 1,
  toneMute: true,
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
  setMarks: (m) => {
    set((s) => ({ marks: { ...s.marks, ...m } }));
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
