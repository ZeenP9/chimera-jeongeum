/**
 * The engine as the UI uses it: constants, planners, G2P, the anatomy model and the creature
 * catalogue, all from the Rust engine (crates/chimera) through its JSON interface. Import only
 * after `initChimera()` has resolved (main.tsx does this before loading any UI module): the
 * constants below are read from the engine when this module loads.
 */
import { call } from "./chimera.ts";
import { CREATURE_VISUALS } from "../ui/creatureVisuals.ts";
import type {
  ArticKey, ArticSpec, BeatPreset, BodyMix, BeatSound, BeatStep, CreatureDef, CreatureTelemetry, DemoSong, Gesture, HumanArtic, HumanBody,
  HumanFrame, Lang, Phrase, Plan, Segment, SkippedIpa, SungNote, Syllable, VoiceSource, VowelRef,
} from "./types.ts";

export type * from "./types.ts";

interface Catalog {
  neutral: HumanArtic;
  bodies: { male: HumanBody; female: HumanBody; child: HumanBody };
  articKeys: ArticKey[];
  articSpecs: Record<ArticKey, ArticSpec>;
  defaultSource: VoiceSource;
  exhaleLabel: string;
  bassNote: number;
  beatSounds: BeatSound[];
  beatPresets: BeatPreset[];
  vowelTargets: Record<string, Record<string, { artic: Partial<HumanArtic>; formants: number[] }>>;
  demoSongs: DemoSong[];
  vowels: VowelRef[];
  creatures: Omit<CreatureDef, "visual">[];
}

const CATALOG = call<Catalog>("catalog");

export const NEUTRAL: Readonly<HumanArtic> = CATALOG.neutral;
export const BODY_MALE: HumanBody = CATALOG.bodies.male;
export const BODY_FEMALE: HumanBody = CATALOG.bodies.female;
export const BODY_CHILD: HumanBody = CATALOG.bodies.child;
export const ARTIC_KEYS: readonly ArticKey[] = CATALOG.articKeys;
export const ARTIC_SPECS: Readonly<Record<ArticKey, ArticSpec>> = CATALOG.articSpecs;
export const DEFAULT_SOURCE: Readonly<VoiceSource> = CATALOG.defaultSource;
/** label of the end-of-breath-group abduction (a live note can drop it when the next one starts) */
export const EXHALE_LABEL: string = CATALOG.exhaleLabel;
/** default hum note of the beatbox bass (MIDI) */
export const BASS_NOTE: number = CATALOG.bassNote;
export const BEAT_SOUNDS: readonly BeatSound[] = CATALOG.beatSounds;
export const BEAT_PRESETS: readonly BeatPreset[] = CATALOG.beatPresets;
/** calibrated vowels per body: articulation and the formants it gives */
export const VOWEL_TARGETS = CATALOG.vowelTargets;
export const DEMO_SONGS: readonly DemoSong[] = CATALOG.demoSongs;
/** reference vowels (IPA chart, vowel map) */
export const VOWELS: readonly VowelRef[] = CATALOG.vowels;
/** the creatures, with how each is drawn */
export const CREATURES: readonly CreatureDef[] = CATALOG.creatures.map((c) => ({ ...c, visual: CREATURE_VISUALS[c.id] }));
export const creatureById = (id: string): CreatureDef | undefined => CREATURES.find((c) => c.id === id);

// ------------------------------------------------------------------ text → phonemes

/** IPA text → segments (stress marks, word breaks, multi-character symbols). */
export function tokenizeIpa(text: string): Segment[] {
  return call("tokenizeIpa", { text });
}

/**
 * What `tokenizeIpa` leaves out of IPA text without a word, in input order, each item once: symbols
 * the engine does not know, symbols it knows but has no sound for, and letters whose mark it
 * cannot say (shown with the letter). Stress, length, spaces and the marks it reads are not listed.
 */
export function skippedIpa(text: string): SkippedIpa {
  return call("skippedIpa", { text });
}

/**
 * English text → phonemes: CMUdict once loaded (fetched and gunzipped here, parsed by the
 * engine), letter-to-sound rules until then. One dictionary per page (the engine keeps it).
 */
export class EnglishG2P {
  private loading: Promise<void> | null = null;
  private isLoaded = false;

  get loaded(): boolean {
    return this.isLoaded;
  }

  /** Load the gzipped dictionary ("word\tPHONES" lines). */
  load(url = `${import.meta.env.BASE_URL}data/cmudict.txt.gz`): Promise<void> {
    if (this.isLoaded) return Promise.resolve();
    if (this.loading) return this.loading;
    // 正音: the British dictionary (Britfone) beside it, read first when the top slice (⊙) is on.
    // Without it the American one is read the British way, as before, so its failure is not an error.
    const british = fetchGzText(`${import.meta.env.BASE_URL}data/britfone.txt.gz`).then(
      (text) => void call("g2pLoadBritish", { text }),
      () => {},
    );
    this.loading = Promise.all([fetchGzText(url), british]).then(
      ([text]) => this.setDictionaryText(text),
      (e) => {
        this.loading = null; // allow a retry
        throw e;
      },
    );
    return this.loading;
  }

  setDictionaryText(text: string): void {
    call("g2pLoad", { text });
    this.isLoaded = true;
  }

  /** Text → phrases of segments. */
  toPhrases(text: string): Phrase[] {
    return call("g2pPhrases", { text });
  }

  /** One word → segments with lexical stress. `reduce`: weak forms of function words (speech). */
  word(w: string, reduce = true): Segment[] {
    return call("g2pWord", { word: w, reduce });
  }
}

/** Fetch a gzipped text file (servers differ: some send Content-Encoding: gzip, already inflated). */
async function fetchGzText(url: string): Promise<string> {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`${url}: ${res.status}`);
  const bytes = new Uint8Array(await res.arrayBuffer());
  if (bytes[0] === 0x1f && bytes[1] === 0x8b) {
    const stream = new Blob([bytes]).stream().pipeThrough(new DecompressionStream("gzip"));
    return new Response(stream).text();
  }
  return new TextDecoder().decode(bytes);
}

/** Han characters, which the Mandarin front end reads once its lexicon is loaded. */
export const hasHan = (text: string): boolean => /[\u3400-\u4dbf\u4e00-\u9fff\uf900-\ufaff]/u.test(text);

/** 正音: Arabic letters (and the Persian ones names are spelled with), as jeongeum_ar.rs `is_letter` has them. */
export const hasArabic = (text: string): boolean => /[\u0621-\u063a\u0641-\u064a\u0671\u067e\u0686\u06a4\u06a9\u06af\u06be\u06cc]/u.test(text);

/**
 * 正音: the Arabic front end's word table (public/data/arabic.txt.gz, tools/build-arabic.py): the short
 * vowels the script leaves out. Fetched once, when lyrics have Arabic script and a slice that reads it
 * is on. Until it is in, a word is read from its letters with the vowels filled in by rule.
 */
export class ArabicLexicon {
  private loading: Promise<void> | null = null;
  private isLoaded = false;

  get loaded(): boolean {
    return this.isLoaded;
  }

  load(url = `${import.meta.env.BASE_URL}data/arabic.txt.gz`): Promise<void> {
    if (this.isLoaded) return Promise.resolve();
    this.loading ??= fetchGzText(url).then(
      (text) => {
        call("arLoad", { text });
        this.isLoaded = true;
      },
      (e) => {
        this.loading = null;
        throw e;
      },
    );
    return this.loading;
  }
}

/** 正音: kana (hiragana, katakana): lyrics with kana are Japanese, and their kanji Japanese kanji. */
export const hasKana = (text: string): boolean => /[\u3041-\u3096\u30a1-\u30fa]/u.test(text);

/**
 * 正音: the Japanese readings of kanji (public/data/japanese.txt.gz, tools/build-japanese.py, from JMdict). Fetched
 * once, when the lyrics have kana and kanji. Until it is in, a kanji is read only from a reading written after
 * it in the lyrics (`舗道(ほどう)`), else it is a silent note shown `舗(?)` (jeongeum_kana.rs `KanaReader`).
 */
export class JapaneseLexicon {
  private loading: Promise<void> | null = null;
  private isLoaded = false;

  get loaded(): boolean {
    return this.isLoaded;
  }

  load(url = `${import.meta.env.BASE_URL}data/japanese.txt.gz`): Promise<void> {
    if (this.isLoaded) return Promise.resolve();
    this.loading ??= fetchGzText(url).then(
      (text) => {
        call("jaLoad", { text });
        this.isLoaded = true;
      },
      (e) => {
        this.loading = null;
        throw e;
      },
    );
    return this.loading;
  }
}

/** 正音: Latin letters, which the French front end reads when the 正音 switch's left and right slices are both on. */
export const hasLatin = (text: string): boolean => /[A-Za-z\u00c0-\u024f]/u.test(text);

/**
 * 正音: the French front end's pronouncing dictionary (public/data/french.txt.gz, tools/build-french.py).
 * Fetched once, when the left and right slices are both on and the lyrics have Latin letters. Until it is
 * in, French words are read by spelling rules.
 */
export class FrenchLexicon {
  private loading: Promise<void> | null = null;
  private isLoaded = false;

  get loaded(): boolean {
    return this.isLoaded;
  }

  load(url = `${import.meta.env.BASE_URL}data/french.txt.gz`): Promise<void> {
    if (this.isLoaded) return Promise.resolve();
    this.loading ??= fetchGzText(url).then(
      (text) => {
        call("frLoad", { text });
        this.isLoaded = true;
      },
      (e) => {
        this.loading = null;
        throw e;
      },
    );
    return this.loading;
  }
}

/** 正音: the Select knob's region as last sent (`setHanTones`, without its tone-mute bit). */
let hanRegion = 1;
/** 正音: the regions that read Han characters from a lexicon of their own (2 西南, 3 中原, 4 東北: the Mandarin regions' readings; 5 越 Cantonese, 6 閩 Min-Nan, 7 客家 Hakka), each fetched once, when the knob is on it. */
const REGION_LEXICONS: Record<number, { file: string; call: string; args?: object; loaded: boolean; loading: Promise<void> | null }> = {
  2: { file: "guan-xinan.txt.gz", call: "guanLoad", args: { region: 2 }, loaded: false, loading: null },
  3: { file: "guan-zhongyuan.txt.gz", call: "guanLoad", args: { region: 3 }, loaded: false, loading: null },
  4: { file: "guan-dongbei.txt.gz", call: "guanLoad", args: { region: 4 }, loaded: false, loading: null },
  5: { file: "cantonese.txt.gz", call: "yueLoad", loaded: false, loading: null },
  6: { file: "minnan.txt.gz", call: "minLoad", loaded: false, loading: null },
  7: { file: "hakka.txt.gz", call: "hakLoad", loaded: false, loading: null },
};
function regionReady(): boolean {
  return REGION_LEXICONS[hanRegion]?.loaded ?? true;
}
function loadRegion(): Promise<void> {
  const r = REGION_LEXICONS[hanRegion];
  if (!r || r.loaded) return Promise.resolve();
  r.loading ??= fetchGzText(`${import.meta.env.BASE_URL}data/${r.file}`).then(
    (text) => {
      call(r.call, { ...r.args, text });
      r.loaded = true;
    },
    (e) => {
      r.loading = null;
      throw e;
    },
  );
  return r.loading;
}

/** The Mandarin front end's lexicon (character and phrase readings), fetched once when needed. */
export class MandarinLexicon {
  private loading: Promise<void> | null = null;
  private isLoaded = false;

  /** 正音: with the knob on a region that has its own lexicon, Han characters aren't ready until that is in too */
  get loaded(): boolean {
    return this.isLoaded && regionReady();
  }

  load(url = `${import.meta.env.BASE_URL}data/mandarin.txt.gz`): Promise<void> {
    if (!regionReady()) return Promise.all([this.loadMandarin(url), loadRegion()]).then(() => {});
    return this.loadMandarin(url);
  }

  private loadMandarin(url: string): Promise<void> {
    if (this.isLoaded) return Promise.resolve();
    if (this.loading) return this.loading;
    // 正音: with it, the regions' tone classes (tools/build-han-regions.py; 4 = 東北, 2 = 西南, 3 = 中原 on the Tone page's Select knob)
    const regions = [
      { region: 4, file: "han-dongbei.txt.gz" },
      { region: 2, file: "han-xinan.txt.gz" },
      { region: 3, file: "han-zhongyuan.txt.gz" },
    ];
    this.loading = Promise.all([fetchGzText(url), ...regions.map((r) => fetchGzText(`${import.meta.env.BASE_URL}data/${r.file}`))]).then(
      ([text, ...tables]) => {
        call("zhLoad", { text });
        tables.forEach((t, k) => call("zhLoadRegion", { region: regions[k].region, text: t }));
        this.isLoaded = true;
      },
      (e) => {
        this.loading = null;
        throw e;
      },
    );
    return this.loading;
  }
}

/**
 * Lyrics → sung syllables through the built-in front ends: pinyin, the Latin-script language
 * (`lang`: English through the page's dictionary, see EnglishG2P, or Turkish), Korean, Russian,
 * and Mandarin once its lexicon is loaded.
 */
/**
 * 正音: the Mood page's reading switches, summed (ㅣ→ɨ is 1, the only one with a reading yet), for the text
 * read from now on (crates/chimera/src/phonetics/jeongeum.rs `set_marks`).
 */
export function setJeongeumMarks(bits: number): void {
  call("setJeongeumMarks", { bits });
}

/**
 * 正音: how Han characters carry their tones, from the Tone page's Select knob: 0 tone-mute (the sounds
 * alone, as the original CHIMERA reads them), 1 北京 … 8 吳 (crates/chimera/src/phonetics/jeongeum.rs `set_han_tones`).
 */
export function setHanTones(region: number): void {
  hanRegion = region & 15;
  call("setHanTones", { region });
}

export function lyricsToSyllables(text: string, lang: Lang = "en"): Syllable[] {
  return call("lyricsToSyllables", { text, lang });
}

/**
 * Turkish text → phrases of segments. Its spelling rules are the G2P, so there is no dictionary to
 * load (crates/chimera/src/phonetics/turkish.rs).
 */
export function turkishPhrases(text: string): Phrase[] {
  return call("trPhrases", { text });
}

// ------------------------------------------------------------------ planning

export interface PlanOptions {
  body: BodyMix;
  /** voice-clock start time (s) */
  t0: number;
  /** speaking-rate multiplier (>1 = faster) */
  rate?: number;
  /** baseline pitch (Hz) */
  f0?: number;
  intonation?: "statement" | "question" | "flat";
  /** pitch excursion for stressed syllables (fraction) */
  accent?: number;
  /** the last segment is held open-ended (a sung note): no end-of-breath release */
  openEnd?: boolean;
  /** a sung phrase (planSong sets it): consonants given a pitch hold it, and pitch ramps shrink
   *  to fit short notes */
  sung?: boolean;
}

export function planUtterance(segments: Segment[], options: PlanOptions): Plan {
  return call("planUtterance", { segments, options });
}

/** How many planned segments each segment becomes (a diphthong is planned as its two vowels). */
export function plannedCounts(ipa: string[]): number[] {
  return call("plannedCounts", { ipa });
}

export function planPhrases(phrases: { segments: Segment[]; intonation?: "statement" | "question" | "flat"; pause?: number }[], options: PlanOptions): Plan {
  return call("planPhrases", { phrases: phrases.map((p) => ({ segments: p.segments, intonation: p.intonation, pause: p.pause })), options });
}

export function planSong(notes: SungNote[], options: { body: BodyMix; bpm: number; t0: number; vibrato: number }): Plan {
  return call("planSong", { notes, options });
}

export function planNoteOn(syl: Syllable, midi: number, options: { body: BodyMix; vibrato: number; tag: number; legatoFrom?: { syl: Syllable; midi: number } }): Gesture[] {
  return call("planNoteOn", { syl, midi, options });
}

export function planMelisma(midi: number, options: { vibrato: number; tag: number }): Gesture[] {
  return call("planMelisma", { midi, options });
}

export function planNoteOff(syl: Syllable, midi: number, body: BodyMix): Gesture[] {
  return call("planNoteOff", { syl, midi, body });
}

/** Smooth activation 0..1..0 with cosine ramps (for drawing the score; the engine's own blend uses its Rust twin). */
export function activation(g: Gesture, t: number): number {
  if (t <= g.t0 - g.rampIn || t >= g.t1 + g.rampOut) return 0;
  if (t < g.t0) return 0.5 - 0.5 * Math.cos((Math.PI * (t - (g.t0 - g.rampIn))) / Math.max(1e-6, g.rampIn));
  if (t > g.t1) return 0.5 + 0.5 * Math.cos((Math.PI * (t - g.t1)) / Math.max(1e-6, g.rampOut));
  return 1;
}

// ------------------------------------------------------------------ beatbox

export function parseBeat(text: string): (BeatStep | null)[] {
  return call("parseBeat", { text });
}

export function formatBeat(steps: readonly (BeatStep | null)[]): string {
  return call("formatBeat", { steps });
}

/** A beatboxer's ready posture for this body. */
export function beatReady(body: BodyMix): Partial<HumanArtic> {
  return call("beatReady", { body });
}

// ------------------------------------------------------------------ anatomy

/** Resting tongue-tip position (template coordinates) for a jaw and tongue body. */
export function restTip(jaw: number, tbX: number, tbY: number): { x: number; y: number } {
  return call("restTip", { jaw, tbX, tbY });
}

/** Template ↔ body coordinates of one body (mirrors HumanVocalTract::p / un_p, for drawing and dragging). */
export class TractMap {
  readonly scale: number;
  private readonly ph: number;
  constructor(body: HumanBody) {
    this.scale = body.scale;
    this.ph = body.pharynx;
  }
  P(x: number, y: number): { x: number; y: number } {
    const k = this.scale;
    const xx = x > 0.5 ? 0.5 + (x - 0.5) * 0.86 : x;
    const yy = y < 7 ? 7 - (7 - y) * this.ph : y;
    return { x: xx * k, y: yy * k };
  }
  unP(x: number, y: number): { x: number; y: number } {
    const k = this.scale;
    let xx = x / k, yy = y / k;
    if (xx > 0.5) xx = 0.5 + (xx - 0.5) / 0.86;
    if (yy < 7) yy = 7 - (7 - yy) / this.ph;
    return { x: xx, y: yy };
  }
}

/** The main thread's mirror of the worklet's airway for one body and sample rate. */
export interface AirwayModel {
  model: number;
  body: HumanBody;
  nPh: number;
  nOr: number;
  pharynxBranches: { base: number; n: number };
  oralBranches: { base: number; n: number };
  glottisPort: number;
}

export function airwayModel(body: BodyMix, sampleRate: number): AirwayModel {
  return call("model", { body, sampleRate });
}

/** Free a model (its id is invalid afterwards). */
export function dropAirwayModel(m: AirwayModel): void {
  call("dropModel", { model: m.model });
}

export function airwayFrame(m: AirwayModel, artic: HumanArtic): HumanFrame {
  return call("frame", { model: m.model, artic });
}

/** The tract's area function (what the worklet's airway would be given) for an articulation. */
export function airwayAreas(m: AirwayModel, artic: HumanArtic): { phAreas: number[]; orAreas: number[]; phLen: number; orLen: number } {
  return call("apply", { model: m.model, artic });
}

/** Transfer function (dB at 360 log-spaced frequencies 60 Hz–8 kHz) and formants. */
export function airwayTransfer(m: AirwayModel, artic: HumanArtic): { freqs: number[]; db: number[]; formants: number[] } {
  return call("transfer", { model: m.model, artic });
}

// ------------------------------------------------------------------ creatures

/** A creature's telemetry right after construction at these settings (drawn before audio starts). */
export function creaturePreview(id: string, params?: Record<string, number>): CreatureTelemetry {
  return call("creaturePreview", { id, params: params ?? {} });
}
