# CHIMERA

A physical-modeling voice synthesizer in the browser. Every sound comes from a simulated
airway (lungs, vocal folds or syrinx, a branched vocal tract, lips, nose), not from samples.
The engine is Rust, compiled to WebAssembly for an AudioWorklet; the same code runs natively
for tests and the `chimera` CLI.

**Jeongeum CHIMERA (this fork), live in the browser: https://zeenp9.github.io/chimera-jeongeum/**
It adds a front end that reads Hunminjeongeum (正音) spelling. The original is
[jamesondh/chimera-vocal-synth](https://github.com/jamesondh/chimera-vocal-synth).

Early in development this fork changed upstream so that the lyric box showed 正音 whatever script
was typed in. It no longer does: with the ⊙ button off, the Sing screen's lyric box and chips are
the same as upstream's. With ⊙ on, each note's chip shows the sound of its syllable in 正音, as a
help for people who can read Hangul or Hunminjeongeum: kana, Han characters (Mandarin), English,
Polish or Turkish below, Arabic script under
[the ㆆع button](#the-ㆆع-button-arabic-script-romanized-or-in-正音), Devanagari read as Hindi under
[the ㅡḥ button](#the-ㅡḥ-button-devanagari-in-iast-or-hindi-in-正音), and French under
[the left and right pieces together](#the-left-and-right-pieces-together-french-as-spoken-in-paris).
Upstream does not read French yet; this fork sings it, with a vowel chart of its own. The 正音 here only shows what is
sung; the voice still takes its sounds from the language's own front end. The spellings follow the examples on [hun-min.com](https://hun-min.com).

For people who read neither Hangul nor the script of the lyric, the other three buttons of the same
switch do the like in Latin letters. With ⊙ off and the left, right or bottom piece on, a lyric typed in a script that does not
come from the Latin alphabet is shown on the chips in the romanization an English reader knows for
it: pinyin for Han characters, Hepburn for kana, IAST for Devanagari, and ALA-LC for Arabic script
under the bottom piece ([below](#with--off-the-other-three-buttons-latin-letters)).

| Japanese kana | Mandarin | English |
|---|---|---|
| ![さくら さくら shown in 正音](docs/jeongeum/jeongeum_ja_sakura.png) | ![送别 shown in 正音](docs/jeongeum/jeongeum_zh_songbie.png) | ![Daisy Bell shown in 正音](docs/jeongeum/jeongeum_en_daisy_bell.png) |

| Polish | Turkish |
|---|---|
| ![Mazurek Dąbrowskiego shown in 正音](docs/jeongeum/jeongeum_pl_mazurek.png) | ![Turkish lyrics shown in 正音](docs/jeongeum/jeongeum_tr_ayre_north.png) |

### The ⊙ button: lyrics shown in 正音

The top piece (⊙) of the four-piece switch on the AYRE page turns the 正音 display on and off.
With ⊙ off, the lyric box works exactly as upstream's does. With ⊙ on, the chips show the lyric
in 正音, as in the captures above. Polish is typed into the English box (EN), Turkish into the
Turkish box (TR).

### With ⊙ off, the other three buttons: Latin letters

Han characters, kana, Devanagari and Arabic script do not come from the Latin alphabet: to someone
who reads only Latin letters they are another world. So the switch has a display for that reader
too, beside the one for a reader of Hangul:

| The four-piece switch | The chips show | For |
|---|---|---|
| all four pieces off | the lyric as typed | upstream's display |
| ⊙ (top) on, whatever else is on | 正音 | a reader of Hangul or Hunminjeongeum |
| ⊙ off, and the left (ㅣ), right (ㅡḥ) or bottom (ㆆع) piece on | Latin letters with their marks | a reader of English |

For Han characters, kana and Devanagari any one of the three pieces brings the Latin letters out,
and it does not matter which. Arabic script is read only with the top or the bottom piece on, so
its Latin letters come with the bottom piece. Each script is written in the romanization made for it:

| Lyrics typed in | The chips show | Example |
|---|---|---|
| Han characters | pinyin: with tone marks while a region's tones are sung, bare in PUSH-MUTE, so the marks say whether the melody carries tones | 你好 → nǐ hǎo · ni hao |
| Han characters, knob on 越 | Jyutping | 國 → gwok3 |
| Han characters, knob on 閩 | Tâi-lô with tone numbers (the syllable's own tone, not its sandhi tone) | 國 → kok4 |
| Han characters, knob on 客家 | the character with its IPA: the readings are Meixian's with Sixian's for what it lacks, and no romanization in use covers both | 國 → 國(kuet) |
| kana | Hepburn, a chip a mora | きって → kit · te |
| Devanagari | IAST | भारत → bhā · ra · ta |
| Arabic script | ALA-LC, under the bottom piece ([below](#the-ㆆع-button-arabic-script-romanized-or-in-正音)) | حبيبي → ḥa · bī · bī |
| Latin script (English, Polish, Turkish, Vietnamese …) | the spelling as typed | |

The voice is the same as with ⊙ on, bar what ⊙ itself changes (the vowel chart, British English,
the Arabic reading).

**Kanji among kana.** A lyric with kana in it is Japanese, and so are its kanji. A kanji has no
sound of its own, so its reading comes from, in this order:

1. a reading written after it in the lyrics, as lyric sites write the unusual ones:
   `宇宙(そら)`, `宇宙(sora)` in Hepburn, or Aozora Bunko's ruby `｜宇宙《そら》`;
2. one dictionary of written forms and their readings, built from JMdict (`japanese.txt.gz`, below;
   fetched only when the lyrics have kana and kanji). A verb's or adjective's kanji stem is read
   before its kana (歩いて: 歩 ある + いて). A Chinese form, as lyrics copied from a Chinese site
   carry them, is read as the Japanese kanji and shown as written (氣 as 気, 步 as 歩);
3. nothing: the kanji keeps its place as a chip that rests the voice for its note, shown `鬱(?)`
   in the pieces' displays, asking for its reading.

The reading is sung through the kana reader. With ⊙ or another piece on, the word shows whole on its
first chip, the kanji with its Hepburn, `今日(kyō)`, and its other notes as a filled dot `•` (not `~`, which
is a held vowel): one word, because a
reading such as 今日 kyō belongs to the two characters together. Kanji side by side are one chip only when
the dictionary has them as one word: 夕闇(yūyami), but 今年(kotoshi) 最初(saisho). With ⊙ on, the kana around it are
正音, so a reader needs neither hiragana nor katakana. With every piece off, the chips are the lyrics
as written. A chip is dimmed, rarely, where the dictionary had to choose between words written alike (何 nani or
nan, 開く hiraku or aku, a verb such as 行く iku or yuku) or a singer must choose (明日 ashita or asu; 瞬間 shunkan, which a lyric may give as toki in furigana a copied lyric loses: a hand-kept list): write the
reading you want after the kanji. Kana voiceless stops lie between 正音's breathed ㅋ ㅌ ㅍ ㅊ
and tense ㄲ ㄸ ㅃ ㅉ: they are written ㅋ ㅌ ㅍ ㅊ at a word's start and after a final ㆆ (っ, and ん before ち: きって 키ᇹ테, ばんち 반ᇹ치; つっ is 츻 alone, whose ㅎ takes no ㆆ: つった 츻타),
and ㄲ ㄸ ㅃ ㅉ everywhere else (さくら 사ᄁᆕ라, つき 츻끼, さんぽ 삼뽀), a particle and a compound's later part included (私と 와따ᄉᆜ또,
足首 아ᄉᆜᄁᆕ비); only a word's first is sung with a light breath. A space starts a word again. The particles は and へ are sung wa and e, where they follow a kanji
word (雪は yuki wa, 空へ sora e), come right before one (悲しみは星 kanashimi wa hoshi) or end a run of kana (ぼくは boku wa); the chip still shows は へ. With every piece off,
upstream reads them as written.

### The ㅣ button: Polish lyrics in 正音

Polish is typed into the English lyric box (EN). The voice sings it as Polish, and with the top
piece (⊙) on, the chips show it in 正音. With ⊙ off they show the spelling as typed, whatever the
other pieces say.

The left piece (ㅣ) of the four-piece switch says "this lyric is Polish":

- **ㅣ on**: every Latin-letter word is read as Polish, whatever its spelling. This is for lyrics
  with no letter that only Polish uses. `syn` alone is read as English (싸인 [saɪn]); with ㅣ on it is
  ᄉᆜᆫ [sɨn].
- **ㅣ off**: the spelling decides. A lyric with any of ą ć ę ł ń ś ź ż is Polish throughout.
  Otherwise a word with sz, cz, rz or dz is Polish by itself (lepszy 렢ᄉᆜᇫ). A Latin letter that
  Polish doesn't use (é ö ü ß č š …) means another language, so Hungarian, German or Croatian
  lyrics are left alone. ó alone doesn't count.
- ㅣ also makes the vowel ᆜ of lyrics typed in 正音 sound [ɨ], the Polish and Russian y.

The Turkish box (TR) reads Turkish only.

The spelling, in brief (every example is the engine's own output):

| Rule | Examples |
|---|---|
| Written as sounded: final devoicing and voicing assimilation are spelled | chleb ᅘᅳᆯ렢 [xlɛp] · wódka ᄫᅮᇀ카 · także 타그ᅀᅨᇫ |
| s z c dz (dental) are plain letters; ś ź ć dź ń (palatal) take a y-vowel, and ᆛ with the vowel i or with no vowel; sz ż/rz cz dż (retroflex) take a y-vowel and a final ㅿ, and ㅢ with no vowel | syn ᄉᆜᆫ · siano 샤ᄂᆟ · siła ᄉᆛ와 · kość ᄏᆟᄉᆛᄎᆛ · szyja ᄉᆜᇫ야 · kosz ᄏᆟ싀 |
| ń is a final ㄴㆆ when it closes a syllable | koń ᄏᆟᆫᇹ · pani 파ᄂᆛ |
| ł is 워 와 웨 before a vowel and a final ㅱ elsewhere | głowa 그워ᄫᅡ · był ᄇᆜᇢ · błysk 브ᇢᅙᆜ슼 |
| r is ᄛ, l is ㄹ | rak ᄛᅡᆿ · lak 랔 |
| ą ę take the final that the next consonant gives them, ㆁ when truly nasal | ręka ᄛᅢᆼ카 · są 소ᇰ · dziękuję 쟹쿠얘 |
| p t k that close a syllable go into the final; a bare letter when the final is taken | tak 탘 · wódka ᄫᅮᇀ카 · takt 탘ㅌ · bank 방ㅋ |
| p t k at the start of a syllable: a bare letter before a voiceless sound, the final of a ㅡ block just before it, a ㅡ block before r l ł m n | kto ㅋᄐᆟ · krzesło ㅋ셰ᇫ스워 · sprzedać 슾셰ᇫ다ᄎᆛ · król 크ᄛᅮᆯ · knuć 크누ᄎᆛ |
| Other consonants with no vowel are ㅡ blocks (ㅡ is a zero vowel); w is the bare letter ㅸ ㆄ | także 타그ᅀᅨᇫ · wziąć ㅸᅀᅧᆫᇹᄎᆛ · prawda 프ᄛᅡㅸ다 |
| nn: the first n is its own block 느 | Anna 아느나 |
| od- pod- nad- before z ż rz: the dictionary's syllable break decides between 드 and one sound | odżywić ᄋᆟ드ᅀᆜᇫᄫᅵᄎᆛ · podzielić ᄑᆟ졜리ᄎᆛ |

The final-consonant rules for p t k are for Polish only. The full rules are in
[docs/jeongeum/polish.md](docs/jeongeum/polish.md), and the book pages they come from are at
[hun-min.com/?p=384](https://hun-min.com/?p=384).

### Hungarian lyrics in 正音

Hungarian is typed into the English lyric box (EN) and found by its spelling: a lyric with ő or ű,
or with a word that has both one of á é í ö ú ü and one of sz zs cs gy ny ty ly (szép), is read as Hungarian throughout. A
Latin letter that Hungarian doesn't use (ä ß ç ñ ł č …) means another language. There is no button
for it. The voice sings Hungarian sounds, with long vowels held longer, and with ⊙ on the chips show
正音 as the book writes it (pages 189–191, [hun-min.com/?p=464](https://hun-min.com/?p=464)):

| Rule | Examples |
|---|---|
| Long í ó ő ú ű take ː; a is ᆟ [ɒ], á ㅏ, e ㅐ, é ㅣ (no ː); sz is ㅆ; a final ly is 이 | szív 씨ːㅸ · erőd 애ᄛᆚː드 · személy 쌔미이 |
| gy ny ty ly j take a y-vowel, ty and c a final ㆆ on an open syllable; s zs cs dzs too, with ㅟ for i ü | gyertya 걔ᄛᅠ텨ᇹ · cipó 치ᇹ뽀ː · csiga 취ᇹᄀᆟ · cápa 차ᄈᆟ (no ㆆ before a long vowel); short i is ᅵᇹ, left out under a tense initial (csiga 취ᇹᄀᆟ, ki 끼, világ ᄫᅵᇙ락) |
| p t k are ㅍ ㅌ ㅋ with á é ó ő, ㅃ ㄸ ㄲ with a short vowel (a e too, even at a word's start), with the high long vowels í ú ű (sung short), or after c ty; they follow the length heard, so any short vowel before r counts as long (király 키ᄛᅡ이, kert 캐ᄛ트, csütörtök 취ᄐᆚᄛᄄᆚᆿ), and e also before n m l ny (kell 캘ː, étel 이탤); ᄪ ㄷ ㄱ between a long vowel and a short one | széttép 씯팁 · titok 띠똨 · tehén 때힌 · tűz ᄄᆛːᅀᅳ · átok 아독 |
| Written as sounded: voicing (across words too), t d n l + j, t d + s sz, n before p b k g, final h | népdal 니브ᄃᆟᆯ · látja 랕텨ᇹ · barátság ᄇᆟᄛᅡᇀ챸 · munka 뭉ᄁᆟ · méh 미 |
| A single stop at a word's end is a final shaped by the syllable's initial: ㅋ ㅌ ㅍ after ㅋ ㅌ ㅍ ㅊ ㅎ ㆄ, else ㄱ ㄷ ㅂ; l before a vowel is a final ㄹ plus an initial ㄹ, but only the initial between a and á (talán); é is ㅔ between a voiced consonant and r | csók 춐ː · átok 아독 · véd ᄫᅵ드 · talán ᄄᆟ란 · Ölel ᄋᆚᆯ랠 · mért 메ᄛᅠ트 |
| r is ퟛ as a final inside a word, a small ᄛ at a word's end, before a stop, or before an affricate or ny that opens the next syllable; a doubled consonant at a word's end is a final and ː | bárhol 바ퟛ홀 · kert 캐ᄛᅠ트 · nyár 냐ᄛᅠ · szörnyű ᄊᆚᄛᅠ뉘ː · kell 캘ː |
| l after á ó ú and before a consonant in the same word is ᅌ (L-vocalization); gy before a long vowel marked ː is on the ᅀ row | álmot ᅌᅡᆯ몯 · múlt 무ᅌᅮᇀ · gyógyító ᅀᅭːᅀᅱː토ː |
| A word's last consonant is sung and written as the first sound of a next word that starts with a vowel; not across a comma, before a long vowel other than é, or after a final l or y | ez a 애 ᅀᆟ · óv és 오ː ᄫᅵᄉᆛ · lángban álló 랑그ᄇᆟᆫ 알로ː |

The full rules are in [docs/jeongeum/rulebook.md](docs/jeongeum/rulebook.md) 3.11.

### The ㆆع button: Arabic script, romanized or in 正音

Lyrics typed in Arabic script are read as the top (⊙) and bottom (ㆆع) pieces of the switch stand:

| ⊙ (top) | ㆆع (bottom) | The voice | The chips |
|---|---|---|---|
| off | off | Arabic script is not read, as upstream | the script as typed |
| off | on | Standard Arabic | romanization (ALA-LC) |
| on | off | Cairo Arabic | 正音 |
| on | on | Standard Arabic | 正音 |

Below, two traditional sayings: with the bottom piece alone (romanized), then with both pieces
(the same Standard reading in 正音).

![Arabic sayings romanized with the bottom piece, and in 正音 with both pieces](docs/jeongeum/jeongeum_ar_south_north.png)

A word is looked up in a table built from CAMeL Lab's ALA-LC romanization data. A word that is not
in the table is read from its letters, and vowel marks typed on a word come before the table.

### The ㅡḥ button: Devanagari in IAST, or Hindi in 正音

Lyrics typed in Devanagari are read as the top (⊙) and right (ㅡḥ) pieces stand:

| ⊙ (top) | ㅡḥ (right) | The voice | The chips | The switch's display |
|---|---|---|---|---|
| off | on | Sanskrit | IAST, a chip an akṣara | Sanskrit |
| on | on | Hindi | Hindi in 正音 | Hindi |

Most people who speak a language written in Devanagari today speak Hindi, not Sanskrit, so with ⊙
on the lyric is read as Hindi: the inherent a drops at the end of a word and between VC_CV
(बल 벌, घर ᄀᅼ르), ai and au are [ɛ] and [ɔ] (ㅐ ᆟ), short i and u are lax, and ड़ ढ़ close the
syllable before them. With ⊙ off the same lyric is sung as Sanskrit, every akṣara with its vowel,
and the chips show it in IAST. The spelling follows the book 《正音으로 듣고쓰다》 and
[hun-min.com/?p=235](https://hun-min.com/?p=235).

| Right piece alone: Sanskrit, shown in IAST |
|---|
| ![A Devanagari lyric sung as Sanskrit, the chips in IAST](docs/jeongeum/jeongeum_sa_iast_east.png) |

| Right piece and ⊙: Hindi, shown in 正音 |
|---|
| ![The same lyric sung as Hindi, the chips in 正音](docs/jeongeum/jeongeum_hi_east_north.png) |

### The left and right pieces together: French as spoken in Paris

Upstream has no French front end: a French lyric is read with another language's sounds. In this
fork, turning on the left (ㅣ) and right (ㅡḥ) pieces together says "this lyric is French", and the
voice sings it as Parisian French. Nothing reads French by its letters alone; with both pieces on,
French is read before pinyin, so mère, été and où are not taken for Mandarin.

| Pieces on | The voice | The chips | The switch's display |
|---|---|---|---|
| left + right | French, upstream's consonants | the spelling as typed | the flag of the Republic of Paris |
| left + right + ⊙ | French, the fork's consonants | French in 正音 | the French flag |

- **Words.** Each word's sounds come from the MFA French dictionary (v3.0.0); words it lacks (many
  verb forms) are read by spelling rules.
- **Linking words.** Liaison follows a list of where Parisians actually link, taken from the PFC
  survey's Paris-area speakers (c'est, chez, sous, autres, petits link; suis, bon, bien, trop do
  not; plus only as a comparative; h aspiré blocks it). Enchaînement carries a final consonant over
  to the next word's vowel (il arrive [i.la.ʁiv]).
- **The 正音 spelling** follows the user's own French spellings (letter table and chanson lyrics),
  written by ear: Hélène is ᅙᅵᆯ렌.

**The French vowel chart (Fr-모음배치도), a hybrid.** Neither of the fork's two vowel charts,
upstream's or the tuned one, places the French vowels well on its own. So each French vowel takes
the posture of whichever vowel, in either chart, comes nearest in Bark to a French speaker's
(UNSW's chart of French women's vowels), keeping at least 0.5 Bark between neighbours. The female
body's recipe:

| French | i | e | ɛ | a | ɔ | o | u | y | ø | œ |
|---|---|---|---|---|---|---|---|---|---|---|
| sung as | tuned i | tuned e̞ | upstream ɛ | upstream ɑ | upstream ɒ | upstream ʊ̠ | upstream u̝ | upstream ɨ | tuned ɵ | tuned ɞ |

The male body has its own recipe from the male charts (UNSW's women's values moved to a man's by
the male/female ratios of Calliope 1989), where the lips must also match: for ɛ, ø and y the
nearest vowel had lips of the wrong shape, so each takes the nearest one whose lips fit. The child
sings the female recipe. The schwa (je, le,
petit) is not one fixed vowel but a fast glide, written ㅢ in 正音: ɵ sliding to ø̞. A second
schwa, ᅟᆜ (ɨ sliding to ɵ), is ready for the places where the ear hears it. The chart is built by
`tools/gen-french-vowels.py`, and it is used whatever the ⊙ piece says.

**The four nasal vowels** are in too: [ɑ̃] (an, en), [ɛ̃] (in, ain), [ɔ̃] (on) and [œ̃] (un, um, eun,
ᆟᇰ in 正音). Each sits on the body's own oral vowel from the Fr chart (a, ɛ, ɔ, œ), which the engine
then nasalizes as upstream does any vowel with a tilde.

![A French lyric sung with the Fr vowel chart, shown in 正音](docs/jeongeum/jeongeum_fr_east_west_north.png)

### Han characters: heard by region, shown in 正音

The Tone page's Select knob has eight positions for Chinese. The voice reads the Han characters
with the chosen region's readings and tones, and the chips show the pronunciation in 正音
(Hunminjeongeum). Below, Cantonese (Hong Kong); the regions are listed under
[the Tone selector](#han-characters-by-region-the-tone-selector-jeongeum-fork).

![Han characters read in Cantonese and shown in 正音](docs/jeongeum/jeongeum_yue_tone_selector.png)

### Planned

As more language front ends are added, 正音 display is planned for Swedish and others.

### Vietnamese

Lyrics with Vietnamese letters (ă đ ơ ư, or a vowel with a tone mark) are read as Vietnamese
(Hanoi) on their own, as if upstream spoke it: ⊙ off shows the spelling, ⊙ on shows 正音 from the
user's manuscript (MIN, 「Em Mới Là Người Yêu Anh」), without tones. An unmarked word is Vietnamese
when a word next to it is, so English inside the song (`But I just can't say`) stays English.
`crates/chimera/src/phonetics/jeongeum_vi.rs`.

## Vision & scope

1. **One instrument**: a physically modeled voice (lungs, vocal folds, throat, mouth). No
   samples, no neural audio.
2. **The web app is the primary surface**: anyone should be able to make songs in it without
   an LLM's help. Mobile is the likely next surface. The plugin (CLAP/VST3/AU) still ships, but
   it's secondary.
3. **As realistic as we can make it**: the main push is to see how close the simulation gets to
   a real voice. The robotic, Vocaloid-like sound people like today stays playable as a preset
   ([#93](https://github.com/jamesondh/chimera-vocal-synth/issues/93)).
4. **Languages enter through one shared front-end design**, not one-off hacks. Each needs a
   native speaker's check and must leave English unchanged.
5. **The design language (the vector display) is settled**; the look within it can still evolve.
6. **Nothing copyrighted in git**; MIT; a deterministic, real-time-safe engine.
7. **Not now**: a DAW or sequencer, a light theme, multi-voice dialogue, translating the
   interface (the voice speaks and sings many languages; the labels stay in English).

## What it does

- **Play**: drag the tongue, lips and jaw in a live cutaway of the head; vowel pad, encoders,
  computer keyboard and Web MIDI.
- **Speak**: English text (CMUdict with a letter-to-sound fallback), Turkish text (EN/TR) or
  IPA, turned into gestures and prosody, with the gestural score and a consonant chart on screen.
  In IPA mode a notice under the box lists the symbols and marks the voice doesn't say
  (`chimera render speech` prints the same as warnings).
- **Sing**: type words and the **Sing** button sings them to a tune picked by its mood, each line
  fitted to a phrase of it (Tempo and Key on the Voice screen); **Record video** sings it again into a
  9:16 clip to share. The keys sing the same words a syllable at a time, legato or not, onto a
  pitch roll; consonants land before the beat. Lyrics can be English, Turkish (chosen with EN/TR:
  Latin script can't tell them apart), Korean (Hangul: one block per note, with Korean sound
  rules), Russian or, in this fork, Polish (in the EN box) and Arabic script; each language is a
  front end
  ([docs/language-front-ends.md](docs/language-front-ends.md)).
- **Beatbox**: pads and a step sequencer, every drum an articulatory gesture.
- **Bestiary**: songbird (two-voice syrinx), seal, alligator and elephant.
- **Duet** (`?show=<id>`): two 3D heads replay a pre-rendered song.

Male, female and child bodies blend continuously. Everything on screen animates from live
engine state: pressure in the airway, airflow, the vocal folds, spectra and formants.

## Run it

Needs Rust with the `wasm32-unknown-unknown` target, and Bun.

```sh
bun install
bun run dev        # builds the wasm, then Vite on 127.0.0.1:5317
bun run test       # wasm build, cargo test --workspace, bun test tests
```

The AudioWorklet needs a secure context, so open it on localhost or over HTTPS (for example
`tailscale serve`). Vercel builds it with `vercel.json`.

## As a plugin

Early: a CLAP, VST3 and AU instrument for macOS, and CLAP and VST3 for Windows, with the same UI in
a webview, in a window you can resize. On Linux (CLAP and VST3) the same UI opens in your web browser.
MIDI notes sing the lyrics, one syllable per note (Sing); play the posture you've set (Play); say
the next line of text (Speak); or play mouth drums and hum, with a beat that follows the host's tempo
(Beatbox). Everything saves with the project, and the voice parameters can be automated.

On a Mac (signed and notarised) or on Linux (x86_64), the release installs with one command (or
download it from [chimera.audio/plugin](https://chimera.audio/plugin/)):

```sh
curl -fsSL https://chimera.audio/install.sh | sh
```

To build it yourself, with Xcode's command line tools as well as the above:

```sh
crates/chimera-plugin/macos/build.sh --install
```

Or, with GitHub's `gh` logged in, install CI's newest build without building anything:

```sh
crates/chimera-plugin/macos/update.sh
```

To build it on Linux: `crates/chimera-plugin/linux/build.sh --install`. On Windows, in Git Bash with
Rust's MSVC toolchain: `crates/chimera-plugin/windows/build.sh --install`. The Windows build isn't
released yet. See [docs/plugin.md](docs/plugin.md), "Releases".

Offline renders and measurement:

```sh
cargo run --release -p chimera-cli -- render speech|text|song|notes|beatbox|creature|vowels …
cargo run --release -p chimera-cli -- diagnose       # nasal leakage, formants, bandwidths, pitch
cargo run --release -p chimera-cli -- compare csd    # against a real singer (docs/csd-comparison.md)
cargo run --release -p chimera-cli -- compare tsp    # against 23 real speakers (docs/speech-comparison.md)
bun tools/spectrogram.ts in.wav out.png
bun tools/musicxml-to-notes.ts score.mxl P1 --out p1.json   # a score's part → `render notes` melody
```

## Vowels (Jeongeum fork)

In this fork the female and male bodies have more IPA vowels than upstream (ʉ ʏ ɘ ɵ ɜ ɞ ɶ and the
lowered e̞ ø̞ ɤ̞ o̞ ɐ̞; ɔ̞ removed 2026-12-03), and their vowels were re-placed one by one: where a
vowel hissed, the narrowest point of its vocal tract was widened and the vowel fitted again. The
child body is upstream's.

Each body's vowels as they sound (F1/F2, measured from the fitted postures), with the narrowest
point of the vocal tract under each vowel (as of 2026-12-12). That point makes the frication noise.

### Female

Narrowest point shown where it is 0.7 cm² or less. For this body the noise fades in below 0.73 cm²
and is at full strength below 0.28 cm².

![Female vowel chart with the narrowest point of the vocal tract](docs/female_vowels_narrowest.svg)

### Male

Narrowest point shown where it is 0.9 cm² or less. For this body the noise fades in below 0.90 cm²
and is at full strength below 0.35 cm².

![Male vowel chart with the narrowest point of the vocal tract](docs/male_vowels_narrowest.svg)

## Han characters by region: the Tone selector (Jeongeum fork)

A lyric written only in Han characters is read in the region the Tone page's Select knob points to.
The default is PUSH-MUTE: upstream's reading, Mandarin without tones. Choosing a region reads the
characters with that region's own readings and tones (a lyric with kana in it is Japanese and keeps
the default). With ⊙ on, the lyric chips show each syllable in 正音 where the region has a 正音
spelling; with ⊙ off and another piece on, in Latin letters (`roman.rs`).

| Knob | Region (reference speech) | Tones, Chao numbers | Readings from | 正音 on the chips (⊙ on) | Latin letters on the chips (⊙ off, another piece on) |
|---|---|---|---|---|---|
| PUSH-MUTE | upstream | none | `mandarin.txt.gz` | pinyin in 正音 | pinyin without tone marks |
| 北京 | Beijing Mandarin | qTA pitch targets (Prom-on, Xu & Thipakorn) | `mandarin.txt.gz` | pinyin in 正音 | pinyin with tone marks (the character's own tone, as pinyin is written, not the sandhi tone that is sung) |
| 西南(成都) | Southwestern Mandarin, Chengdu | 45 · 21 · 42 · 213 | `han-xinan`, `guan-xinan` | as 北京; a character that sounds otherwise there is shown as 念(niã), the regional IPA | pinyin with the region's tone class; 念(niã) as in 正音 |
| 中原(西安) | Central Plains Mandarin, Xi'an | 21 · 24 · 53 · 44 | `han-zhongyuan`, `guan-zhongyuan` | as 西南 | as 西南 |
| 東北(哈爾濱) | Northeastern Mandarin, Harbin | 44 · 35 · 213 · 53 | `han-dongbei`, `guan-dongbei` | as 西南 | as 西南 |
| 越(香港) | Cantonese, Hong Kong | 55 · 35 · 33 · 11 · 23 · 22 (checked tones on 1 3 6) | `cantonese.txt.gz` | Jyutping in 正音, the nine tones (`jeongeum_yue::spell`) | Jyutping |
| 閩(臺北) | Southern Min, Taipei, literary readings, with tone sandhi | 44 · 24 · 53 · 11 · 33 · 32 · 4 | `minnan.txt.gz` | the characters | Tâi-lô with tone numbers (`roman::tailo`) |
| 客家 | Hakka, Meixian (Taiwanese Sixian for the characters Meixian lacks) | 44 · 11 · 31 · 53 · 1 · 5 | `hakka.txt.gz` | the characters | the character with its IPA, 國(kuet) |
| 吳 | Shanghai | not yet: the knob does not stop there | none | none | none |

With a region chosen and PUSH-MUTE pressed, the region's sounds are sung without its tones, and the
Latin letters lose their tone marks or numbers too.

The readings are files in `public/data/`, each built by a script in `tools/` from pinned sources.
All of them may be redistributed: their licenses are permissive and ship beside them.

| File | Built by | Source | License | Redistributable |
|---|---|---|---|---|
| `mandarin.txt.gz` | `build-mandarin.ts` | mozillazg's pinyin-data (from Unicode's Unihan readings) and phrase-pinyin-data (its base list, not `large_pinyin.txt`, which merges CC-CEDICT) | MIT | yes, with the notice: `MANDARIN-PINYIN-LICENSE.txt` |
| `han-*.txt.gz` (tone classes), `guan-*.txt.gz` (readings) | `build-han-regions.py`, `build-guanhua.py` | 漢字音典 MCPDict: its 成都 table (《四川成都话音系词汇调查研究》), 西安 table and 哈爾濱 table (《哈尔滨市志》) | MIT | yes, with the notice: `HAN-REGIONS-LICENSE.txt` |
| `cantonese.txt.gz` | `build-cantonese.py` | rime-cantonese (CanCLID) `jyut6ping3` characters and words; Unihan kCantonese for ties | CC BY 4.0; Unicode License v3 | yes, with attribution and the changes stated: `CANTONESE-LICENSE.txt` |
| `minnan.txt.gz` | `build-minnan.py` | 漢字音典 MCPDict: its 臺北, 漳州 and 泉州 tables | MIT | yes, with the notice: `MINNAN-LICENSE.txt` |
| `hakka.txt.gz` | `build-hakka.py` | 漢字音典 MCPDict: its 梅縣 table (《梅县话音档》, 《梅县方言词典》) and 臺灣四縣腔 table (《臺灣客語辭典》) | MIT | yes, with the notice: `HAKKA-LICENSE.txt` |
| `arabic.txt.gz` | `build-arabic.py` | CAMeL Lab's Arabic ALA-LC romanization data (its word table of Library of Congress catalogue romanizations), with a short list of our own (`tools/arabic-extra.tsv`) | BSD 3-Clause | yes, with the notice: `ARABIC-LICENSE.txt` |
| `french.txt.gz` | `build-french.py` | Montreal Forced Aligner's French MFA dictionary v3.0.0 (McAuliffe & Sonderegger 2024): one pronunciation a word | CC BY 4.0 | yes, with attribution: `FRENCH-LICENSE.txt` |
| `japanese.txt.gz` | `build-japanese.py` | JMdict (EDRDG; release named in the file), as published in `@johnmorrisdotca/jisho` 2.12.0: written forms with a kanji and the reading each is sung with, verb and adjective stems; forms whose parts read the same way kept only as words, without a reading (J lines: 夕闇 one word, 今年最初 two); a few readings by hand (`tools/japanese-extra.tsv`). Its V lines: OpenCC's character tables (opencc-js 1.4.2), Chinese forms read as the Japanese kanji (氣 気, 步 歩) | CC BY-SA 4.0 (the EDRDG licence); the V lines Apache-2.0 | yes, with attribution; this file stays CC BY-SA 4.0: `JAPANESE-LICENSE.txt` |
| `crates/chimera/src/phonetics/french_ant.txt` | `build-french-ant.py` | Lexique 3.83 (New, Pallier et al.; lexique.org): which -ant words are participles or adjectives, for French liaison | CC BY-SA 4.0 | yes, with attribution; this list stays CC BY-SA 4.0 |

Not used, because their licenses would bind this project's: CC-CEDICT (CC BY-SA), and with it
phrase-pinyin-data's `large_pinyin.txt`. Corrections made by hand, where a source weighs a colloquial
reading above the standard one (媚 mei6), are listed in the build script (`OVERRIDE`).

## Docs

- [docs/architecture.md](docs/architecture.md): the acoustic model (FDTD airway, sources,
  anatomy, gestures), and its [references and credits](docs/architecture.md#references-and-credits).
- [docs/rust-engine.md](docs/rust-engine.md): the engine's real-time and determinism contract,
  and the browser boundary.
- [docs/ui-redesign.md](docs/ui-redesign.md) and [docs/mockups/](docs/mockups/): the vector
  display look.
- [docs/csd-comparison.md](docs/csd-comparison.md): scoring the voice against the Children's
  Song Dataset.
- [docs/speech-comparison.md](docs/speech-comparison.md): scoring the speech against real
  speakers, phone by phone (the TSP speech database).
- [docs/russian.md](docs/russian.md): how Russian text is read, and what is approximate.
- [docs/turkish.md](docs/turkish.md): how Turkish text is read: k, g and l, ğ, stress.
- [docs/jeongeum/polish.md](docs/jeongeum/polish.md): the rules for writing Polish lyrics in 正音
  (this fork; in Korean).
- [docs/hill-climb/](docs/hill-climb/): the rules and log for tuning the voice one measured
  step at a time.

Contributing: see [CONTRIBUTING.md](CONTRIBUTING.md). Agents: see [AGENTS.md](AGENTS.md).

## License

[MIT](LICENSE). Bundled third-party files keep their own licenses: the CMU Pronouncing
Dictionary ([public/data/CMUDICT-LICENSE.txt](public/data/CMUDICT-LICENSE.txt)), Britfone
([public/data/BRITFONE-LICENSE.txt](public/data/BRITFONE-LICENSE.txt)) and the fonts
([public/fonts/](public/fonts/)).
