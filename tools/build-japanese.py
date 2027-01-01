#!/usr/bin/env python3
"""正音: build the Japanese reading dictionary for the kanji in kana lyrics (jeongeum_kana.rs).

Usage: python3 -I tools/build-japanese.py [path/to/jisho-package [path/to/opencc-js-package]]
       (the unpacked npm packages @johnmorrisdotca/jisho and opencc-js; `npm pack` fetches the pinned versions
       when no path is given. Their data files are read as data, JSON string literals, never run.)
Output: public/data/japanese.txt.gz, two kinds of line:

  W<TAB>舗道<TAB>ほどう[<TAB>?]      a written form and the one reading it is sung with ("?": another common
                                       word is written the same way, so the page marks this one as a guess)
  V<TAB>氣<TAB>気                      a character a lyric copied from a Chinese site may carry, read as the
                                       Japanese kanji (OpenCC's tables; only where the dictionary lacks it)
  S<TAB>歩<TAB>ある<TAB>く<TAB>5      a verb's or adjective's kanji stem, its reading, the kana its dictionary
                                       form ends in, and its class (1 ichidan, 5 godan, a adjective, k 来る):
                                       歩いて is read from it, which no written form spells

What is kept (사용자 지정 2026-12-13: one dictionary, a reading per word, nothing guessed per character):
- Written forms with a kanji: all kanji (舗道), kanji with okurigana when the word is a verb or an adjective
  (歩く), nouns with okurigana inside (引き出し) unless a kana there is a particle (今日の今日), and お/ご + kanji
  (ご飯). Not phrases and greetings (今日は is こんにちは as an interjection, but kyō wa in a lyric), not
  forms or readings JMdict marks search-only or outdated.
- A form's reading: its entry's first reading that may be written with it; a common entry's before a rare
  one, an entry whose usual spelling it is before one it is another spelling of (中 なか, not うち), a word
  before a bound morpheme (人 ひと, not the suffix じん), then the higher frequency band; a few by hand
  (tools/japanese-extra.tsv: 空 そら, not から). The form is marked "?" (a grey chip) only when another
  common word, whose usual spelling it is too, reads it otherwise (何 なに / なん, 開く ひらく / あく); not for a
  suffix (君 くん), another word's rare spelling (中 うち), a lone kanji's on reading (風 ふう) or the word's
  own other readings (今日 こんにち), but always for the few in tools/japanese-extra.tsv (明日 あした / あす).
- A form of kanji only whose reading is its parts' readings joined (経済政策 = 経済 + 政策, read the same
  way this table is read: longest form first) is left out: the reader finds it from its parts. That halves
  the table. A form the parts would read otherwise (山桜 やまざくら) stays. A left-out form is still listed
  as a word, without its reading (`J` lines): the page shows 夕闇(yūyami) as one word, but 今年最初 as
  今年(kotoshi) 最初(saisho), two (사용자 지정 2026-12-14).

- A verb or adjective with っ between its kanji (突っ込む つっこむ) whose parts read otherwise (突 とっ + っ + 込む gave
  とっっこむ, 引 had no reading before っ, and 張る is ぱる in 引っ張る) is a W line up to its last kanji (突っ込 つっこ): the
  okurigana after it changes with the verb's form (突っ込んで). na-adjectives with っ as nouns (突っ慳貪, 真っ当; not 知った風,
  which a lyric may mean as the wind).

Source: JMdict (the Electronic Dictionary Research and Development Group, EDRDG), CC BY-SA 4.0 under the
Group's licence (https://www.edrdg.org/edrdg/licence.html), as published in @johnmorrisdotca/jisho
(JMdict release named in its data files). This table is derived from it and is under the same licence:
public/data/JAPANESE-LICENSE.txt.
"""
import gzip, json, os, re, subprocess, sys, tempfile
from collections import defaultdict

PACKAGE = "@johnmorrisdotca/jisho@2.12.0"
# the character variants: OpenCC's tables as opencc-js ships them (Apache-2.0)
OPENCC = "opencc-js@1.4.2"
ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")

HAN = r"㐀-䶿一-鿿豈-﫿々〆ヶ"
HIRA = r"ぁ-ゖ"
RE_HAN = re.compile(f"^[{HAN}]+$")
RE_OKURI = re.compile(f"^([{HAN}]+)([{HIRA}]+)$")
RE_INNER = re.compile(f"^(?:[{HAN}]+[{HIRA}]{{1,3}})+[{HAN}]*[{HIRA}]{{0,3}}$")
RE_PREFIX = re.compile(f"^[おご][{HAN}]+$")
# a compound verb or adjective with っ between its kanji: 突っ込 + む, 引っ繰り返 + す, 素っ気 + ない
RE_SOKUON = re.compile(f"^([{HAN}]+っ(?:[{HAN}]+[{HIRA}]{{0,2}})*[{HAN}]+)([{HIRA}]+)$")
PARTICLES = set("のはがをにへとでもやか")
RE_KANA_RUN = re.compile(f"[{HIRA}]+")
HAS_HAN = re.compile(f"[{HAN}]")


def rows(words_dir):
    """The rows of the data files: e* (entries), r* and common (reading rows), as data."""
    dec = json.JSONDecoder()
    out = {"e": [], "r": []}
    for f in sorted(os.listdir(words_dir)):
        m = re.match(r"^(x?e\d+|x?r\d+|common)\.data\.js$", f)
        if not m:
            continue
        s = open(os.path.join(words_dir, f), encoding="utf-8").read()
        i = s.index("[", s.index("rows:")) + 1
        kind = "e" if re.match(r"^x?e", f) else "r"
        while True:
            while s[i] in " \n\r\t,":
                i += 1
            if s[i] == "]":
                break
            row, i = dec.raw_decode(s, i)
            out[kind].append(row)
    return out


def release(words_dir):
    s = open(os.path.join(words_dir, "common.data.js"), encoding="utf-8").read()
    m = re.search(r'release:\s*"([^"]+)"', s)
    return m.group(1) if m else "?"


def verb_class(pos):
    if any(p.startswith("v1") for p in pos):
        return "1"
    if "vk" in pos:
        return "k"
    if any(p.startswith("v5") for p in pos):
        return "5"
    if "adj-i" in pos or "adj-ix" in pos:
        return "a"
    return None


def simple_tail(tail, cls):
    """The okurigana of one verb or adjective, not a compound's (書きこむ): a godan verb's last kana (歩く),
    or with one before it (上がる); an ichidan verb's (生きる, 食べる, 生まれる) and an adjective's (高い,
    美しい) up to three. 来る is the one k verb read."""
    if cls == "5":
        return len(tail) <= 2
    if cls == "k":
        return tail == "る"
    return len(tail) <= 3


GODAN = {"う": "わいうえおっ", "く": "かきくけこい", "ぐ": "がぎぐげごい", "す": "さしすせそ", "つ": "たちつてとっ",
         "ぬ": "なにぬねのん", "ぶ": "ばびぶべぼん", "む": "まみむめもん", "る": "らりるれろっ"}


def conjugates(han, tail, cls, rest):
    """Whether `rest`, the kana after a kanji stem, goes on as the verb or adjective whose dictionary form ends
    in `tail` (jeongeum_kana.rs `conjugates`: the same rule)."""
    prefix, last = tail[:-1], tail[-1]
    if not rest.startswith(prefix):
        return False
    after = rest[len(prefix):]
    if cls == "1":
        return prefix != "" or (after != "" and after[0] in "るれろよたてなまずさらぬ")
    if cls == "a":
        return after != "" and after[0] in "いくかけさそすみげ"
    if cls == "k":
        return after != ""
    row = GODAN.get(last, "")
    return after != "" and (after[0] in row or (han == "行" and last == "く" and after[0] == "っ"))


def kuru(rest):
    """来る's stem before its kana: き before た て ま (来た, 来て, 来ます), こ before な よ い さ ら (来ない, 来よう,
    来い), く before る れ (来る, 来れば)."""
    return "き" if rest[0] in "たてまち" else "こ" if rest[0] in "なよいさら" else "く"


def on_readings(pkg):
    """Each kanji's on (Sino-Japanese) readings in hiragana, from the package's KANJIDIC2 table (as data)."""
    s = open(os.path.join(pkg, "dist", "data", "kanji.data.js"), encoding="utf-8").read()
    rows, _ = json.JSONDecoder().raw_decode(s, s.index("[", s.index("rows:")))
    hira = lambda t: "".join(chr(ord(c) - 0x60) if "ァ" <= c <= "ヶ" else c for c in t)
    return {r[0]: {hira(x).replace("-", "") for x in r[5]} for r in rows if isinstance(r, list) and len(r) > 5}


def han_run(w, i):
    j = i
    while j < len(w) and HAS_HAN.match(w[j]):
        j += 1
    return j - i


def choose(w, i, has, reading_of, longest, stem_list):
    """The reading of the kanji at w[i] as jeongeum_kana.rs `JapaneseLexicon::at` chooses it: (characters
    read, reading) or None. The longest written form there; but a verb's or adjective's stem as long as a
    form of kanji only wins when the kana after it go on as that word (歩いて: 歩 alone is ほ)."""
    h = han_run(w, i)
    form = None
    for n in range(min(longest, len(w) - i), 0, -1):
        if has(w[i : i + n]):
            form = (n, reading_of(w[i : i + n]))
            break
    # a form with kana before て た で だ is a verb's (向いて mui·te, not 向い むかい): jeongeum_kana.rs the same
    te = bool(form) and form[0] > h and i + form[0] < len(w) and w[i + form[0]] in "てたでだ"
    if form and form[0] > h and not te:
        return form
    j = i + h
    while j < len(w) and not HAS_HAN.match(w[j]):
        j += 1
    rest = w[i + h : j]
    for k in range(h, 0, -1):
        if form and k < form[0] and not te:
            break
        stem_han = w[i : i + k]
        for st, tail, cls in stem_list.get(stem_han, []):
            if k == h and rest and conjugates(stem_han, tail, cls, rest):
                return (k, kuru(rest) if cls == "k" else st)
    return form


def unpack(spec):
    tmp = tempfile.mkdtemp()
    subprocess.run(["npm", "pack", spec, "--pack-destination", tmp, "-q"], check=True)
    tgz = [f for f in os.listdir(tmp) if f.endswith(".tgz")][0]
    subprocess.run(["tar", "xzf", os.path.join(tmp, tgz), "-C", tmp], check=True)
    return os.path.join(tmp, "package")


def opencc_table(pkg, name):
    """An OpenCC character table as opencc-js ships it (a JS string literal "from to …|…"), read as data."""
    s = open(os.path.join(pkg, "dist", "esm-lib", "dict", name + ".js"), encoding="utf-8").read()
    text, _ = json.JSONDecoder().raw_decode(s, s.index('"'))
    out = {}
    for pair in text.split("|"):
        k, _, vals = pair.partition(" ")
        if len(k) == 1 and vals:
            out[k] = vals.split(" ")
    return out


def variants(opencc, known):
    """Characters lyrics copied from a Chinese site may carry for a Japanese kanji: an older or Chinese
    traditional form (氣 for 気, 步 for 歩, 來 for 来: OpenCC's JPShinjitaiCharactersRev) or a simplified one
    (见 for 見: STCharacters, then the first table), each mapped only when the dictionary has no word with the
    character itself and has one with the Japanese form (恋 is Japanese too: it is not read as 戀)."""
    jp = {k: v[0] for k, v in opencc_table(opencc, "JPShinjitaiCharactersRev").items()}
    st = opencc_table(opencc, "STCharacters")
    out = {}
    for c, to in jp.items():
        if c not in known and to in known:
            out[c] = to
    for c, tos in st.items():
        if c in known or c in out or len(tos) != 1:
            continue
        to = jp.get(tos[0], tos[0])
        if to in known and to != c:
            out[c] = to
    return out


def main():
    pkg = sys.argv[1] if len(sys.argv) > 1 else unpack(PACKAGE)
    opencc = sys.argv[2] if len(sys.argv) > 2 else unpack(OPENCC)
    words = os.path.join(pkg, "dist", "data", "words")
    data = rows(words)

    # commonness and frequency band by entry: a reading row "reading, forms, flags~priority#id"
    common, band = {}, {}
    for r in data["r"]:
        p = r.split("\t")
        if len(p) < 3 or "#" not in p[2]:
            continue
        whole = p[2]
        ident = int(whole[whole.index("#") + 1:], 36)
        stored = whole[: whole.index("#")]
        flags, _, prio = stored.partition("~")
        common[ident] = common.get(ident, False) or "C" in flags
        m = re.search(r"(\d\d)", prio)
        if m:
            band[ident] = min(band.get(ident, 99), int(m.group(1)))

    # candidates: form -> [(rank, reading, is_okuri_form)]
    cand = defaultdict(list)
    stems = defaultdict(list)
    sokuon = []
    for r in data["e"]:
        p = r.split("\t")
        if len(p) < 4 or not p[1]:
            continue
        ident = int(p[0], 36)
        pos = set()
        for sense in p[3:]:
            pos.update(x for x in sense.split("¦")[0].split(",") if x)
        if pos and pos <= {"exp", "int", "prt", "conj", "aux", "aux-v", "aux-adj", "cop", "unc"}:
            continue
        readings = []
        for k, x in enumerate(p[2].split("|")):
            text, marks, only, nokanji = (x.split("~") + ["", "", ""])[:4]
            marks = set(m for m in marks.split(",") if m)
            if nokanji == "!" or marks & {"sk", "ok", "ik"}:
                continue
            readings.append((k, text, set(o for o in only.split(",") if o)))
        cls = verb_class(pos)
        # a bound morpheme (人 じん as in 日本人, 中 じゅう as in 一日中) after a word that stands alone
        affix = bool(pos) and pos <= {"suf", "pref", "ctr", "n-suf", "n-pref"}
        for fi, form in enumerate(p[1].split("|")):
            text, _, marks = form.partition("~")
            marks = set(m for m in marks.split(",") if m)
            if marks & {"sK", "oK"} or not HAS_HAN.search(text):
                continue
            okuri = RE_OKURI.match(text)
            inner = RE_SOKUON.match(text) if cls else None
            if inner and "を" not in text and readings and readings[0][1].endswith(inner.group(2)):
                rank = (0 if common.get(ident) else 1, 1 if "rK" in marks else 0, 1 if fi else 0, band.get(ident, 99), ident)
                sokuon.append((rank, text, inner.group(1), readings[0][1], readings[0][1][: -len(inner.group(2))]))
            if RE_HAN.match(text) or RE_PREFIX.match(text):
                pass
            elif okuri and cls:
                pass
            elif RE_INNER.match(text) and ("n" in pos or ("adj-na" in pos and re.search("っ(?![てた])", text))) and not any(seg[0] in PARTICLES for seg in RE_KANA_RUN.findall(text)):
                pass
            else:
                continue
            for k, reading, only in readings:
                if only and text not in only:
                    continue
                # a common word's, where this form is the entry's usual spelling (中 is なか's headword, a rare
                # spelling of うち), not a bound morpheme, the higher frequency band, the entry's first reading
                # (降り is ふり's headword and a second spelling of common くだり, but 華 too is か's headword and a
                # second spelling of common はな: commonness first, and 降り ふり by hand)
                rank = (0 if common.get(ident) else 1, 1 if "rK" in marks else 0, 1 if fi else 0, 1 if affix else 0, band.get(ident, 99), k, ident)
                cand[text].append((rank, reading))
                if okuri and cls and simple_tail(okuri.group(2), cls):
                    han, tail = okuri.groups()
                    if reading.endswith(tail) and len(reading) > len(tail):
                        stem = reading[: -len(tail)]
                        # the order the reader tries them in: a common word's, the shorter reading (行って is
                        # いって before おこなって), the higher frequency band
                        stems[han].append((rank[:1] + (len(stem),) + rank[1:], stem, tail, cls))

    # readings chosen by hand for what a lyric means (tools/japanese-extra.tsv: 空 そら, not から), and forms
    # always marked a guess ("?" lines: 明日 ashita or asu, one word's two readings)
    chosen, always = {}, set()
    for line in open(os.path.join(ROOT, "tools", "japanese-extra.tsv"), encoding="utf-8"):
        if line.strip() and not line.startswith("#"):
            first, second = line.rstrip("\n").split("\t")[:2]
            if first == "?":
                always.add(second)
            else:
                chosen[first] = second
    on = on_readings(pkg)

    best = {}
    for form, cs in cand.items():
        cs.sort()
        reading = cs[0][1]
        if form in chosen:
            assert any(r == chosen[form] for _, r in cs), f"japanese-extra.tsv: JMdict has no {chosen[form]} for {form}"
            reading = chosen[form]
        # "?" only when another word is written the same way and is as much this form's own (사용자 지정
        # 2026-12-14: on the page's black, grey chips must be few and mean something): a different entry,
        # common, the form its usual spelling, not a bound morpheme, and for a lone kanji not one of its on
        # readings (風 ふう, 中 ちゅう, 心 しん live in compounds). 何 なに / なん is one. A word's own other
        # readings (今日 こんにち, 夜 よ) are not: the hand list marks the few a singer must choose (明日)
        ident = next(rank[-1] for rank, r in cs if r == reading)
        others = {
            r for rank, r in cs
            if r != reading and rank[-1] != ident and rank[:4] == (0, 0, 0, 0) and not (len(form) == 1 and r in on.get(form, ()))
        }
        best[form] = (reading, bool(others) or form in always)

    stem_list = {}
    for han, v in stems.items():
        seen, out = set(), []
        for _, st, tail, cls in sorted(v):
            if (st, tail) not in seen:
                seen.add((st, tail))
                out.append((st, tail, cls))
        stem_list[han] = out

    # a verb's or adjective's stem is marked "?" (사용자 지정 2026-12-14: 弄って is ijitte in the dictionary, masagutte in
    # 「森の小さなレストラン」) where the same kanji and kana have another reading of a common word: 行く iku / yuku, 抱く daku /
    # idaku, 辛い karai / tsurai. Not a rare or dialect reading (寒い さぶい, 弄る まさぐる: the hand list's "?" lines add the
    # few a lyric uses), nor a kana spelling of one sound (躓く つまずく / つまづく). The form of kanji and kana (行く) too.
    norm = str.maketrans("づぢ", "ずじ")
    grey_stems = set()
    groups = defaultdict(set)
    for han, v in stems.items():
        for rank, st, tail, cls in v:
            if rank[0] == 0 and rank[2] == 0 and rank[3] == 0 and rank[4] == 0:
                groups[(han, tail, cls)].add(st.translate(norm))
    for key, sts in groups.items():
        if len(sts) > 1:
            grey_stems.add(key)
    for han, v in stem_list.items():
        for st, tail, cls in v:
            if han + tail in always:
                grey_stems.add((han, tail, cls))
    for key in list(grey_stems):
        form = key[0] + key[1]
        if form in best:
            best[form] = (best[form][0], True)

    # leave out a form its parts read the same way, read as the reader reads (jeongeum_kana.rs), longest
    # first: 経済政策 = 経済 + 政策, 歩く = 歩 (stem ある) + く. 山桜 やまざくら stays (its parts: やまさくら)
    table = dict(best)
    longest = max(len(f) for f in table)

    def read(w, skip):
        i, out = 0, ""
        while i < len(w):
            if not HAS_HAN.match(w[i]):
                out += w[i]
                i += 1
                continue
            got = choose(w, i, lambda f: f != skip and f in table, lambda f: table[f][0], longest, stem_list)
            if got is None:
                return None
            out += got[1]
            i += got[0]
        return out

    for form in sorted(best, key=len, reverse=True):
        # a form always marked a guess keeps its line, else the mark goes with it (地球 = 地 + 球, but ? hoshi)
        if len(form) > 1 and form not in always and read(form, form) == best[form][0]:
            del table[form]
    # the verbs with っ between their kanji that their parts misread, up to the last kanji; the commoner verb first
    # (引っ掛 is ひっか of 引っ掛ける, not ひっかか of the rare spelling 引っ掛る)
    for _, text, head, reading, stem in sorted(sokuon):
        if head not in best and read(text, None) != reading:
            best[head] = table[head] = (stem, False)
    # one whose kanji another verb took (引っ捕らえる, 引っ捕まえる): with its okurigana but the last
    for _, text, head, reading, stem in sorted(sokuon):
        if len(text) > len(head) + 1 and text[:-1] not in best and read(text, None) != reading:
            best[text[:-1]] = table[text[:-1]] = (reading[:-1], False)
    # a form the smaller table reads otherwise than before goes back in (removals can interact)
    for _ in range(20):
        back = [f for f in best if f not in table and read(f, None) != best[f][0]]
        if not back:
            break
        for f in back:
            table[f] = best[f]
    lost = sum(1 for f in best if read(f, None) != best[f][0])

    known = {c for f in list(table) + list(stem_list) for c in f if HAS_HAN.match(c)}
    var = variants(opencc, known)

    lines = [f"# JMdict {release(words)} (EDRDG, CC BY-SA 4.0): readings for kanji in Japanese lyrics; V lines from OpenCC (Apache-2.0). tools/build-japanese.py"]
    for c in sorted(var):
        lines.append(f"V\t{c}\t{var[c]}")
    for form in sorted(table):
        reading, guess = table[form]
        lines.append(f"W\t{form}\t{reading}" + ("\t?" if guess else ""))
    for form in sorted(f for f in best if f not in table and all(HAS_HAN.match(c) for c in f)):
        lines.append(f"J\t{form}")
    for han in sorted(stem_list):
        for reading, tail, cls in stem_list[han]:
            lines.append(f"S\t{han}\t{reading}\t{tail}\t{cls}" + ("\t?" if (han, tail, cls) in grey_stems else ""))
    raw = ("\n".join(lines) + "\n").encode("utf-8")
    dest = os.path.join(ROOT, "public", "data", "japanese.txt.gz")
    with open(dest, "wb") as f:
        f.write(gzip.compress(raw, 9, mtime=0))
    n_w = sum(1 for l in lines if l.startswith("W"))
    n_g = sum(1 for l in lines if l.startswith("W") and l.endswith("?"))
    n_s = sum(1 for l in lines if l.startswith("S"))
    n_sg = len({tuple(l.split("\t")[1:5:2]) for l in lines if l.startswith("S") and l.endswith("?")})
    n_j = sum(1 for l in lines if l.startswith("J"))
    print(f"{dest}: {n_w} forms ({n_g} marked ?) of {len(best)}, {n_j} words read from their parts, {n_s} stems ({n_sg} kanji + kana marked ?), {len(var)} variants, {os.path.getsize(dest)} bytes; {lost} forms read otherwise")


if __name__ == "__main__":
    main()
