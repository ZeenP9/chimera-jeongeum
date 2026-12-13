// 正音: French in the web app's Sing, through the wasm engine as the page calls it: the 正音 switch's left and
// right slices together send READ_FR, and the dictionary (public/data/french.txt.gz) is read with frLoad.
import { describe, expect, test } from "bun:test";
import { gunzipSync } from "node:zlib";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { initEngine } from "./harness.ts";

await initEngine();
const { lyricsToSyllables, setJeongeumMarks, hasLatin } = await import("../src/wasm/engine.ts");
const { call } = await import("../src/wasm/chimera.ts");
const { readingBits, READ_ARAE, READ_FR, READ_I, READ_EU } = await import("../src/mood/store.ts");
const { fitSong } = await import("../src/song/fit.ts");

const table = () => gunzipSync(readFileSync(fileURLToPath(new URL("../public/data/french.txt.gz", import.meta.url)))).toString("utf8");
const sounds = (s: ReturnType<typeof lyricsToSyllables>) =>
  s.map((x) => [...x.onset.map((o) => o.ipa), x.nucleus.ipa, ...x.coda.map((c) => c.ipa)].join("").replaceAll("ᶠ", "")).join(" ");
const read = (bits: number, text: string) => {
  setJeongeumMarks(bits);
  const s = lyricsToSyllables(text);
  setJeongeumMarks(0);
  return s;
};

describe("French lyrics in the web app", () => {
  test("left and right together send the French bit, and not their own readings", () => {
    const off = { i: false, arae: false, eu: false, hieut: false };
    expect(readingBits({ ...off, i: true, eu: true })).toBe(READ_FR);
    expect(readingBits({ ...off, i: true, eu: true, arae: true })).toBe(READ_FR | READ_ARAE);
    expect(readingBits({ ...off, i: true })).toBe(READ_I);
    expect(readingBits({ ...off, eu: true })).toBe(READ_EU);
    expect(hasLatin("été")).toBe(true);
    expect(hasLatin("빵 愛")).toBe(false);
  });

  test("before the dictionary is in, words are read by spelling", () => {
    expect(sounds(read(READ_FR, "vous avancez"))).toBe("vu za vɒ se");
  });

  test("with the dictionary: liaison, enchaînement, and the spelling on the page", () => {
    call("frLoad", { text: table() });
    const s = read(READ_FR, "Les enfants ont un ami, il arrive");
    expect(sounds(s)).toBe("le zɒ fɒ ɔⁿ œⁿ na mi i la ʁiv");
    expect(s.map((x) => x.text)).toEqual(["Les", "en", "fants", "ont", "un", "a", "mi", "il", "ar", "rive"]);
    // without the French bit the same words are English, as before
    expect(read(0, "les amis").some((x) => x.nucleus.ipa.includes("ᶠ"))).toBe(false);
  });

  test("a sung e muet takes a spare note, before a consonant only (작시법의 e caduc, 2026-12-13)", () => {
    call("frLoad", { text: table() });
    const s = read(READ_FR | READ_ARAE, "comme les autres");
    // comme 는 les (자음) 앞이라 e muet 후보, autres 는 줄 끝이라 아니다
    expect(s[0].muteE?.[0].jeongeum).toBe("믜");
    expect(s.at(-1)?.muteE).toBeUndefined();
    const tune = (n: number) => ({ id: "t", name: "t", bpm: 100, octave: { male: 0, female: 0, child: 0 }, phrases: [Array.from({ length: n }, () => [60, 1] as [number, number])] });
    // 음표가 음절 수만큼: e 를 부르지 않는다
    const tight = fitSong(tune(s.length), s);
    expect(tight.notes.map((n) => n.syl.jeongeum)).toEqual(s.map((x) => x.jeongeum));
    // 음표가 하나 남으면: comme 의 e 가 그 음표를 가진다 (앞 음절의 표기는 ᄁᆟᆷ 그대로, 소리는 [kɔ.mə])
    const loose = fitSong(tune(s.length + 1), s);
    expect(loose.notes.map((n) => n.syl.jeongeum).slice(0, 2)).toEqual(["ᄁᆟᆷ", "믜"]);
    expect(loose.notes[0].syl.coda).toEqual([]);
    expect(loose.notes[1].syl.onset.map((o) => o.ipa)).toEqual(["m"]);
    expect(loose.from.slice(0, 2)).toEqual([0, 0]);
    // 모음 앞 (comme un) 은 앙셰느망: e 후보가 없다
    expect(read(READ_FR | READ_ARAE, "comme un fou")[0].muteE).toBeUndefined();
  });
});
