//! Phonetics: IPA, English G2P, syllables, durations, the gestural planner, singing, beatbox.
//! Their output is a [`Plan`] of gestures that a voice plays. These run off the audio thread (they
//! allocate), except the live note planners in [`sing`] (`*_into`).

use crate::control::score::Gesture;
use serde::{Deserialize, Serialize};

pub mod beatbox;
pub mod durations;
pub mod english;
pub mod french;
pub mod french_jeongeum;
pub mod french_liaison;
pub mod inventory;
pub mod japanese;
pub mod ipa;
pub mod jeongeum;
pub mod jeongeum_ar;
pub mod jeongeum_deva;
pub mod jeongeum_en;
pub mod jeongeum_kana;
pub mod jeongeum_guan;
pub mod jeongeum_hu;
pub mod jeongeum_hak;
pub mod jeongeum_min;
pub mod jeongeum_pl;
pub mod jeongeum_tr;
pub mod jeongeum_vi;
pub mod jeongeum_yue;
pub mod korean;
pub mod mandarin;
pub mod planner;
pub mod roman;
pub mod russian;
pub mod sing;
pub mod songs;
pub mod syllables;
pub mod turkish;
pub mod vowel_data;

/// One phoneme in an utterance.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Segment {
    pub ipa: String,
    /// duration override (s)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dur: Option<f64>,
    /// 0 unstressed, 1 primary, 2 secondary
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stress: Option<u8>,
    /// explicit pitch (Hz) for this segment (singing)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub f0: Option<f64>,
    /// word boundary after this segment
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub word_end: Option<bool>,
    /// a voiceless stop or affricate's aspiration, as its front end decides it (Mandarin and Korean
    /// contrast it); None: the planner's default, English's rule (aspirated syllable-initially
    /// before a vowel, not after /s/)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aspirated: Option<bool>,
    /// how long an aspirated stop or affricate aspirates (voice onset time, s), as its front end
    /// decides it (Korean's lax stops aspirate briefly, its aspirated ones long); None: 50 ms
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vot: Option<f64>,
    /// a vowel said with the velum lowered (IPA combining tilde); None or false: oral
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nasalized: Option<bool>,
    /// a consonant made with a second, palatal gesture: the tongue body raised and fronted toward
    /// the palate (IPA ʲ); None or false: plain
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub palatalized: Option<bool>,
    /// breathy voice: a voiced stop or affricate released with the folds apart (IPA ʱ), or a
    /// vowel said with them part-open (IPA combining diaeresis below); None or false: modal
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub breathy: Option<bool>,
    /// a vowel that is a glide off the vowel before it: reached over this long (s) while that vowel
    /// lets go over the glide's own length, so the two are one movement, not two held targets;
    /// None: a vowel of its own
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub glide: Option<f64>,
    /// a long sound: it lasts this many times what the duration rules give it (Turkish's vowel
    /// before ğ, "dağ" [daː]); None: as they give. An explicit `dur` wins.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub length: Option<f64>,
    /// the dictionary writes this k or g as a palatal stop (French [c] [ɟ]): it is said as `ipa`
    /// and only its 正音 spelling differs, so it never leaves the front end
    #[serde(skip)]
    pub written_palatal: bool,
}

impl Segment {
    pub fn new(ipa: &str) -> Segment {
        Segment { ipa: ipa.to_string(), ..Default::default() }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Intonation {
    /// final fall
    #[default]
    Statement,
    /// final rise
    Question,
    Flat,
}

/// A segment as the planner timed it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PlannedSegment {
    pub ipa: String,
    pub t0: f64,
    pub t1: f64,
    /// lexical stress of vowels (0 unstressed, 1 primary, 2 secondary)
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stress: Option<u8>,
    pub kind: String,
}

/// Gestures for a voice plus the timeline they realise (times relative to the plan's t0 origin).
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    pub gestures: Vec<Gesture>,
    pub segments: Vec<PlannedSegment>,
    pub end: f64,
}

/// fork (正音): syllables as the page receives them, each with its 正音 layer beside upstream's
/// fields (`jeongeum`, left out where a syllable has none). The two places the engine hands
/// syllables to the page use it: the wasm's `lyricsToSyllables` and the plugin's bridge.
pub struct ForPage<'a>(pub &'a [Syllable]);
impl Serialize for ForPage<'_> {
    fn serialize<S: serde::Serializer>(&self, ser: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct One<'a> {
            #[serde(flatten)]
            syllable: &'a Syllable,
            #[serde(skip_serializing_if = "Option::is_none")]
            jeongeum: Option<&'a str>,
            #[serde(rename = "jeongeumQuick", skip_serializing_if = "Option::is_none")]
            jeongeum_quick: Option<&'a str>,
            #[serde(skip_serializing_if = "Option::is_none")]
            roman: Option<&'a str>,
            #[serde(rename = "muteE", skip_serializing_if = "Option::is_none")]
            mute_e: Option<ForPage<'a>>,
            #[serde(rename = "muteHost", skip_serializing_if = "Option::is_none")]
            mute_host: Option<&'a str>,
            #[serde(rename = "readingGuess", skip_serializing_if = "std::ops::Not::not")]
            reading_guess: bool,
        }
        ser.collect_seq(self.0.iter().map(|s| One {
            syllable: s,
            jeongeum: s.jeongeum.as_deref(),
            jeongeum_quick: s.jeongeum_quick.as_deref(),
            roman: s.roman.as_deref(),
            mute_e: s.mute_e.as_deref().map(|e| ForPage(std::slice::from_ref(e))),
            mute_host: s.mute_host.as_deref(),
            reading_guess: s.reading_guess,
        }))
    }
}

/// A sung syllable.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Syllable {
    /// lyric text shown on the note
    pub text: String,
    /// fork (正音): the syllable's sound written in 正音, shown in place of `text` where the page
    /// draws the lyric (the lyric chips, the piano roll, the words at the mouth). A second layer
    /// beside `text`, which stays what upstream writes there (a piece of the spelling). None:
    /// `text` is shown. Not written by `Syllable`'s own serialization, which stays upstream's
    /// (its golden text compares the JSON key for key): the page receives it through `ForPage`
    #[serde(default, skip_serializing)]
    pub jeongeum: Option<String>,
    /// fork (正音): the same sound as `jeongeum` written for a short note, where the two differ: a
    /// consonant the long spelling sets apart is tucked under the block as its final (Turkish
    /// bir: 비ᄛᅠ on a long note, 비ퟝ on a short one). The page picks by the note's length
    /// (src/ui/singing.ts `lyricOf`). None: `jeongeum` serves both
    #[serde(default, skip_serializing)]
    pub jeongeum_quick: Option<String>,
    /// fork (正音): the syllable's sound in the Latin letters an English reader knows for its script
    /// (사용자 지정 2026-12-10): pinyin for a Han character (Jyutping when 越 reads it, Tâi-lô for 閩, the
    /// character with its IPA for 客家), Hepburn for kana, IAST for Devanagari. A third layer beside
    /// `text` and `jeongeum`: the page shows it while the top slice (⊙) is off and another slice is
    /// on (src/mood/store.ts `shownLayer`). None: `text` is shown there (Latin-script lyrics stay as
    /// spelled). Like `jeongeum`, it reaches the page through `ForPage` only
    #[serde(default, skip_serializing)]
    pub roman: Option<String>,
    /// fork (正音, 프랑스어): 이 낱말 끝에서 노래로 부를 수 있는 e muet 음절 (comme → com·me). 곡조의 줄에 음표가
    /// 남을 때만 화면 (src/song/fit.ts `fitSong`) 이 이 음절 뒤에 넣는다: 이 음절의 마지막 받침이 그 첫소리가 된다.
    /// 작시법의 e caduc 규칙 (사용자 지정 2026-12-13): 자음 소리 뒤의 끝 e (-e -es, 동사 -ent) 가 자음 (h aspiré
    /// 포함) 으로 시작하는 뒤 낱말 앞에 올 때만. 모음 앞 (앙셰느망) 과 줄 끝은 셈하지 않는다. `ForPage` 로만 간다.
    /// 화면이 되돌려 보낸 것은 읽지 않는다 (skip): `ForPage` 는 이것을 배열로 적으므로, 부르지 않은 e 가 남은 가사
    /// (comme les autres) 를 planSong·planNoteOn 이 거부해 소리가 나지 않았다 (2026-12-25)
    #[serde(skip)]
    pub mute_e: Option<Box<Syllable>>,
    /// fork (正音): `mute_e` 음절에만: 그 e 를 부를 때 앞 음절의 正音 (reste: ㅎ래스트 → ㅎ래스 + 띄). None: 앞 음절의
    /// 표기 그대로 (받침 하나가 넘어간 comme 는 ᄁᆟᆷ + 믜)
    #[serde(default, skip_serializing)]
    pub mute_host: Option<String>,
    /// fork (正音, 일본어): 이 칸의 한자 읽기는 사전이 고른 것이고 다른 읽기도 있다 (明日 ashita / asu). 화면이 칸을
    /// 흐리게 보인다 (사용자 지정 2026-12-13). `ForPage` 로만 간다
    #[serde(default, skip_serializing)]
    pub reading_guess: bool,
    pub onset: Vec<Segment>,
    /// vowel (a diphthong stays one nucleus: "aɪ")
    pub nucleus: Segment,
    pub coda: Vec<Segment>,
    /// continue the previous syllable's vowel at a new pitch
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub melisma: Option<bool>,
    /// last syllable of a word (codas sound here; phrase breaks follow punctuation); may be left
    /// out of hand-written JSON (false)
    #[serde(default)]
    pub word_end: bool,
    /// a breath follows (comma, full stop, line break); may be left out (false)
    #[serde(default)]
    pub phrase_end: bool,
    /// pitch bends inside the sung note, as the syllable's front end writes them (a tone, a pitch
    /// accent, a scoop); none: the note's pitch as written
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub pitch: Vec<Bend>,
    /// 正音: the syllable's tone as a pitch target the voice approaches through the syllable
    /// (qTA), carried on from the syllable before; None: the note's pitch and `pitch`'s bends
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tone: Option<ToneTarget>,
    /// nasalise this fraction of the vowel before a closing rhyme's nasal coda (`closing`; at most
    /// 0.25 s), as Mandarin does; None: the velum lowers only for the nasal itself
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nasal_lead: Option<f64>,
    /// the rhyme's ending (a falling diphthong's off-glide, a nasal coda) is one closing movement at
    /// the end of the note, this long at most (s), as Mandarin's 韵尾 is: the main vowel moves into
    /// it and it is not held. None: the off-glide holds a share of the note and the coda is a
    /// consonant of its own
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub closing: Option<f64>,
    /// how long after the onset's last consonant the voice starts (s): an aspiration, a burst, a
    /// fricative's release. A song then starts the vowel that long before its beat, so the voice
    /// is there on the beat (before a medial glide the glide takes it, at its own start). None:
    /// the vowel's segment starts on the beat and the voice after it
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub voice_lag: Option<f64>,
    /// in a song, the consonants before this syllable's vowel (its onset and medial glide, the
    /// voice's lag, the coda before them) take at most this share of the time from the vowel
    /// before to this one, and shorten in proportion when a fast note leaves them less: singers'
    /// consonants shorten with the notes. None: they keep their lengths until the vowel before is
    /// down to its floor
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub onset_share: Option<f64>,
}

/// Which end of its sung vowel a pitch bend sits at.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Edge {
    Start,
    /// centred on the vowel's middle (a dip or a peak inside the note: Mandarin's tone 3)
    Middle,
    End,
}

/// 正音: a tone as a pitch target (quantitative target approximation: Prom-on, Xu &
/// Thipakorn, JASA 125, 2009): a line of `slope` (semitones a second; semitones from the note, t in seconds
/// from the syllable's start; `height` is where the line ends, at the syllable's end), approached at `strength` (1/s) from wherever the
/// syllable before left it (a critically damped third-order system).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ToneTarget {
    pub slope: f64,
    pub height: f64,
    pub strength: f64,
}

/// A bend of the pitch inside a sung note: `st` semitones from the note, at the vowel's start or
/// end, over `len` of the vowel but at most `max` seconds. The melody stays as written; a bend only
/// colours part of the note (a scoop, a pitch accent).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Bend {
    pub at: Edge,
    pub len: f64,
    pub max: f64,
    pub st: f64,
    /// 正音: the bend comes in over this share of the vowel instead of 15 ms, so the pitch glides
    /// to it (a tone's contour between two levels). None: a quick step
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ramp_in: Option<f64>,
    /// 正音: and goes out over this share of the vowel instead of 40 ms. None: a quick step
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ramp_out: Option<f64>,
}
