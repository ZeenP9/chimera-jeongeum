// 正音: the Latin-letter layer in the web app's Sing, through the wasm engine as the page calls it, with the
// lexicons the page loads (public/data): pinyin, Jyutping, Tâi-lô, the Hakka form, Hepburn and IAST
// (crates/chimera/src/phonetics/roman.rs; 사용자 지정 2026-12-10), which layer the 正音 switch shows
// (src/mood/store.ts `shownLayer`), and the kanji among kana: read (2026-12-13), or silent chips that ask for a reading.
import { describe, expect, test } from "bun:test";
import { gunzipSync } from "node:zlib";
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { initEngine } from "./harness.ts";

await initEngine();
const { lyricsToSyllables, setHanTones, setJeongeumMarks } = await import("../src/wasm/engine.ts");
const { call } = await import("../src/wasm/chimera.ts");
const { shownLayer } = await import("../src/mood/store.ts");

const data = (file: string) => gunzipSync(readFileSync(fileURLToPath(new URL(`../public/data/${file}`, import.meta.url)))).toString("utf8");
const MUTED = 16;
const read = (region: number, text: string) => {
  setHanTones(region);
  const s = lyricsToSyllables(text);
  setHanTones(1 + MUTED);
  return s;
};
const roman = (s: ReturnType<typeof lyricsToSyllables>) => s.map((x) => x.roman ?? null);

describe("the Latin-letter layer in the web app", () => {
  test("which layer the switch shows", () => {
    const off = { i: false, arae: false, eu: false, hieut: false };
    expect(shownLayer(off)).toBe("text");
    // any of the three other slices, with the top one off: Latin letters
    expect(shownLayer({ ...off, i: true })).toBe("roman");
    expect(shownLayer({ ...off, eu: true })).toBe("roman");
    expect(shownLayer({ ...off, hieut: true })).toBe("roman");
    expect(shownLayer({ ...off, i: true, eu: true, hieut: true })).toBe("roman");
    // the top slice, alone or with any other: 正音
    expect(shownLayer({ ...off, arae: true })).toBe("jeongeum");
    expect(shownLayer({ ...off, arae: true, i: true, eu: true, hieut: true })).toBe("jeongeum");
  });

  test("Han characters: pinyin, marked only while tones are sung", () => {
    call("zhLoad", { text: data("mandarin.txt.gz") });
    const muted = read(1 + MUTED, "你好中国");
    expect(roman(muted)).toEqual(["ni", "hao", "zhong", "guo"]);
    const beijing = read(1, "你好中国");
    expect(roman(beijing)).toEqual(["nǐ", "hǎo", "zhōng", "guó"]);
    // all three layers ride on the same syllable, and the sound is the same either way
    expect(beijing.map((x) => x.text)).toEqual(["你", "好", "中", "国"]);
    expect(beijing.every((x) => typeof x.jeongeum === "string")).toBe(true);
    expect(muted.map((x) => x.nucleus.ipa)).toEqual(beijing.map((x) => x.nucleus.ipa));
  });

  test("Han characters in the southern regions", () => {
    call("yueLoad", { text: data("cantonese.txt.gz") });
    call("minLoad", { text: data("minnan.txt.gz") });
    call("hakLoad", { text: data("hakka.txt.gz") });
    expect(roman(read(5, "香港"))).toEqual(["hoeng1", "gong2"]);
    expect(roman(read(5 + MUTED, "香港"))).toEqual(["hoeng", "gong"]);
    // Tâi-lô: every syllable its own tone (sandhi is sung, not spelled), in Tâi-lô's numbers; the lexicon has
    // the literary readings, so 北 is pok (the everyday name of the city is Tâi-pak)
    expect(roman(read(6, "臺北"))).toEqual(["tai5", "pok4"]);
    expect(roman(read(6 + MUTED, "臺北"))).toEqual(["tai", "pok"]);
    // every reading of the 閩 lexicon has a Tâi-lô spelling
    const unspelled = data("minnan.txt.gz")
      .split("\n")
      .filter((l) => l.includes("\t"))
      .map((l) => l.split("\t")[0])
      .filter((c) => [...c].length === 1 && roman(read(6, c))[0] === c);
    expect(unspelled).toEqual([]);
    const hak = roman(read(7, "客家"));
    expect(hak.every((r) => /^\p{Script=Han}\(.+\)$/u.test(r ?? ""))).toBe(true);
    expect(hak[0]?.startsWith("客(")).toBe(true);
  });

  test("kana in Hepburn, Devanagari in IAST, Latin script as spelled", () => {
    expect(roman(lyricsToSyllables("さくら さくら"))).toEqual(["sa", "ku", "ra", "sa", "ku", "ra"]);
    expect(roman(lyricsToSyllables("भारत"))).toEqual(["bhā", "ra", "ta"]);
    expect(roman(lyricsToSyllables("daisy daisy"))).toEqual([null, null, null, null]);
    expect(roman(lyricsToSyllables("tôi yêu em"))).toEqual(lyricsToSyllables("tôi yêu em").map(() => null));
  });

  test("the layer does not depend on the switch", () => {
    // the engine writes the layer whatever the slices say: the page picks what to show
    for (const bits of [0, 1, 2, 4, 8]) {
      setJeongeumMarks(bits);
      expect(roman(lyricsToSyllables("さくら"))).toEqual(["sa", "ku", "ra"]);
    }
    setJeongeumMarks(0);
  });

  test("kanji among kana that nothing reads keep their place as silent chips", () => {
    // before the Japanese dictionary is in, and with no reading written after them
    const s = lyricsToSyllables("君の名は");
    expect(s.map((x) => x.text)).toEqual(["君", "の", "名", "は"]);
    expect(s.map((x) => x.nucleus.ipa === "")).toEqual([true, false, true, false]);
    // a slice's layer asks for the reading (사용자 지정 2026-12-13)
    expect(s[0].jeongeum).toBe("君(?)");
    // a reading written after the kanji is sung, and shown in Hepburn
    const r = lyricsToSyllables("君(kimi)の");
    expect(r.map((x) => x.roman ?? x.text)).toEqual(["君(kimi)", "~", "no"]);
    // without kana the same characters are Chinese, and sung
    expect(lyricsToSyllables("君名").every((x) => x.nucleus.ipa !== "")).toBe(true);
  });

  test("with the Japanese dictionary, kanji are read: the word on its first chip, in Hepburn", () => {
    call("jaLoad", { text: data("japanese.txt.gz") });
    // the top slice ⊙ (MARK_ARAE): kana in 正音
    setJeongeumMarks(4);
    const s = lyricsToSyllables("雪の華 明日");
    expect(s.map((x) => x.jeongeum ?? x.text)).toEqual(["雪(yuki)", "~", "노", "華(hana)", "~", "明日(ashita)", "~", "~"]);
    // grey only where a singer must choose (明日 ashita / asu); 華 (also か, a lone kanji's on reading) is not
    expect(s.map((x) => x.readingGuess ?? false)).toEqual([false, false, false, false, false, true, true, true]);
    // every slice off: as written, and sung
    setJeongeumMarks(0);
    const off = lyricsToSyllables("雪の華");
    expect(off.map((x) => x.text)).toEqual(["雪", "~", "の", "華", "~"]);
    expect(off.every((x) => x.nucleus.ipa !== "")).toBe(true);
  });
});
