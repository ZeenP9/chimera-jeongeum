// 正音: Arabic script in the web app's Sing, through the wasm engine as the page calls it: the four states
// of the 正音 switch's top (⊙) and bottom (ㆆع) slices, and the word table (public/data/arabic.txt.gz).
import { describe, expect, test } from "bun:test";
import { gunzipSync } from "node:zlib";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { initEngine } from "./harness.ts";

await initEngine();
const { lyricsToSyllables, setJeongeumMarks, hasArabic } = await import("../src/wasm/engine.ts");
const { call } = await import("../src/wasm/chimera.ts");
const { readingBits, READ_AIN, READ_ARAE, READ_FR } = await import("../src/mood/store.ts");

const table = () => gunzipSync(readFileSync(fileURLToPath(new URL("../public/data/arabic.txt.gz", import.meta.url)))).toString("utf8");
const sounds = (s: ReturnType<typeof lyricsToSyllables>) => s.map((x) => [...x.onset.map((o) => o.ipa), x.nucleus.ipa, ...x.coda.map((c) => c.ipa)].join("")).join(" ");
const read = (bits: number, text: string) => {
  setJeongeumMarks(bits);
  const s = lyricsToSyllables(text);
  setJeongeumMarks(0);
  return s;
};
const LINE = "حبيبي يا نور العين";

describe("Arabic lyrics in the web app", () => {
  test("the bottom slice sends its bit, alone and with the others", () => {
    const off = { i: false, arae: false, eu: false, hieut: false };
    expect(readingBits({ ...off, hieut: true })).toBe(READ_AIN);
    expect(readingBits({ ...off, hieut: true, arae: true })).toBe(READ_AIN | READ_ARAE);
    expect(readingBits({ ...off, hieut: true, i: true, eu: true })).toBe(READ_AIN | READ_FR);
    expect(hasArabic(LINE)).toBe(true);
    expect(hasArabic("habibi 愛")).toBe(false);
  });

  test("before the table is in, a word is read from its letters", () => {
    expect(read(READ_AIN, "كتب").map((x) => x.text)).toEqual(["katb"]);
  });

  test("the four states, with the table", () => {
    call("arLoad", { text: table() });
    // both off: Arabic script is not read, as upstream
    expect(read(0, LINE)).toEqual([]);
    // bottom alone: the standard reading, its romanization shown
    const south = read(READ_AIN, LINE);
    expect(south.map((x) => x.text)).toEqual(["ḥa", "bī", "bī", "yā", "nūr", "al-", "ʻayn"]);
    expect(south.every((x) => x.jeongeum == null)).toBe(true);
    expect(sounds(south)).toBe("ħa bi bi ja nur ʔal ʕajn");
    // top alone: the Cairo reading, in 正音
    const north = read(READ_ARAE, LINE);
    expect(sounds(north)).toBe("ħæ bi bi jæ nur ʔil ʕen");
    expect(north.map((x) => x.jeongeum)).toEqual(["ᄒퟅᇹ", "비이", "비", "얘", "누우ퟛ", "일", "ᅙퟆᇂ엔"]);
    expect(north.map((x) => x.text).join("")).toBe(LINE.replaceAll(" ", ""));
    // both: the standard reading, in 正音
    const both = read(READ_ARAE | READ_AIN, LINE);
    expect(sounds(both)).toBe(sounds(south));
    expect(both[0].jeongeum).toBe("ᄒퟅᇹ");
    expect(both[2].jeongeum).toBe("비이");
  });

  test("vowel marks, and other scripts beside it", () => {
    expect(read(READ_AIN, "كَتَبَ").map((x) => x.text)).toEqual(["ka", "ta", "ba"]);
    expect(read(READ_AIN, "habibi حبيبي").length).toBe(6);
  });
});
