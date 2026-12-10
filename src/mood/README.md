# 正音 AYRE box (옛 이름 Mood)

Sing 노브 묶음의 **AYRE** 페이지다(Play 탭의 Voice 묶음에는 넣지 않는다. 2026-12-06 사용자 지정. 잔향은 최종 출력에 걸리므로 Sing에서 맞춘 값이 Play 소리에도 그대로 들어간다. 2026-11-30에 Mood에서 이름을 바꿨다. 화면의 탭 이름만 바뀌었고, 폴더·코드 이름은 `mood` 그대로다). 잔향 노브 세 개(Dry/Wet · Mass · Decay)와 정음 네 조각 스위치, 그리고 스위치 아래 표시 칸으로 이루어진다. Sing의 **Tone** 페이지에 놓이는 한자 성조 Select 노브도 이 상자에 들어 있다.

정음키메라는 나중에 성숙한 원본 CHIMERA를 새로 fork한 뒤 이 상자만 옮겨 붙일 계획이다. 그래서 이 폴더는 원본 코드와 맞닿는 곳이 가장 적도록 짜여 있다.

## 폴더 안

| 파일 | 하는 일 | 원본 코드를 아는가 |
|---|---|---|
| `host.ts` | 상자가 원본에서 필요로 하는 것(`MoodHost`)과 그것을 끼우는 `setMoodHost` | 아니오 |
| `store.ts` | 상자의 상태(잔향 값, 네 조각), 스위치 → 읽기 비트(`readingBits`), 위 조각 → 경로(`route`), `resendMood` | 아니오 |
| `room.ts` | 잔향: 임펄스 응답을 만들고 Web Audio로 끼워 넣는 `Room` | 아니오 |
| `MoodPage.tsx` | 노브 세 개와 스위치를 노브 한 페이지로 내놓는 `useMoodPage()` | 원본의 `EncoderPage` 타입만 |
| `JeongeumSwitch.tsx`, `JeongeumLegend.tsx`, `ToneSelect.tsx`, `mood.css` | 네 조각 스위치와 표시 칸, Tone 페이지의 Select 노브 | 원본의 CSS 변수(`--white` 등)와 노브 칸 클래스(`.encoder`, `.enc-label`, `.enc-value`, `.enc-unit`)만 |
| `chimera.ts` | **이 fork에 상자를 끼우는 파일.** 원본 엔진을 아는 곳은 여기뿐 | 예 |

## 새 fork에 옮길 때 할 일

1. `src/mood/` 폴더를 통째로 복사한다.
2. `chimera.ts`를 새 원본에 맞게 고친다. `MoodHost`의 일곱 가지만 채우면 된다.
   - `inPlugin`: 플러그인 안이면 Mood 페이지를 숨긴다(DAW가 잔향을 맡는다).
   - `setRoom`, `setRoomShape`: 잔향 값 전달. 새 원본에 잔향이 없으면 아래 3번처럼 `Room`을 끼운다.
   - `setReadingMarks`: 정음 리더의 읽기 비트 전달. 정음 리더를 아직 붙이지 않았다면 빈 함수로 둬도 상자는 돌아간다.
   - `tick`: Select 노브가 점에 닿을 때의 딸깍 소리. 이 fork는 `AudioEngine.playTick()`이 `tick.ts`의 버퍼를 스피커로 바로 보낸다(목소리·녹화·잔향과 섞이지 않음, 플러그인에서는 내지 않음).
   - `holdTick`: 손이 노브에 닿아 있는 동안 출력을 깨워 둔다(−80 dB 직류, 들리지 않음). 안드로이드 Chrome은 조용해진 출력을 재웠다가 페이드인으로 깨우는데, 그때 30 ms 클릭이 통째로 묻힌다. 이 fork는 `AudioEngine.holdTick()` → `Tick.hold()`.
   - `setHanTones`: Select 노브의 값(0 tone-mute, 1–8 지역) 전달. 새 원본의 중국어 처리기가 성조를 내지 않으면 빈 함수로 둔다.
3. 오디오 출력에 `Room`을 끼운다(`src/audio/AudioEngine.ts`, 이 fork에서 「正音 Mood box」 주석이 달린 네 곳).
   - `readonly room = new Room();`
   - 마스터 다음 출력 직전: `const out = inPlugin ? master : this.room.attach(ctx, master);`, 이후 출력들은 `out`에 잇는다.
   - `setRoom(v)` → `this.room.setMix(v)`, `setRoomShape(s, d)` → `this.room.setShape(s, d)`.
4. 원본 상태 저장소가 새 엔진에 설정을 다시 보내는 곳(이 fork의 `src/ui/store.ts` `sendState`)에 `resendMood()` 한 줄을 넣는다. `chimera.ts`를 import하면 상자가 엔진에 끼워진다.
5. 노브 줄에 상자가 들어갈 자리를 만든다(`src/ui/components/Encoder.tsx`).
   - `EncoderSpec.slot`: 노브 색을 자리와 따로 정한다(Mood는 초록·빨강·흰색).
   - `EncoderPage.extra`: 노브가 아닌 것(스위치)을 줄의 빈자리에 넣는다.
6. 노브 페이지 목록에 `...useMoodPage()`를 넣는다(이 fork: `SingPanel.tsx`의 `SongControls`. Play의 `VoiceControls.tsx`에는 넣지 않는다). Tone 페이지에는 `extra: <ToneSelect />`를 넣는다(이 fork: `SingPanel.tsx`). 노브는 지금 열린 페이지 탭(`.enc-tab.on`) 아래로 스스로 자리를 옮긴다.
7. 정음 리더를 쓸 경우, 엔진 쪽 세 곳을 함께 옮긴다.
   - `crates/chimera/src/phonetics/jeongeum.rs`의 `set_marks`, `MARK_I`, `MARK_EU`. `store.ts`의 `READ_*`와 값이 같아야 한다.
   - `crates/chimera-wasm/src/api.rs`의 `"setJeongeumMarks"`
   - `src/wasm/engine.ts`의 `setJeongeumMarks`
   - 가사 다시 읽기: `src/ui/singing.ts`의 `useMood.subscribe` 한 덩어리(북쪽 조각이나 성조 셀렉터가 바뀌면 가사를 다시 읽는다)
   - 한자 성조: `jeongeum.rs`의 `set_han_tones`, `HAN_TONES_*`(`store.ts`의 `HAN_REGIONS` id와 같다), `api.rs`의 `"setHanTones"`, `engine.ts`의 `setHanTones`

## 네 조각과 표시 칸

| 켜진 조각 | 용도 | 표시 칸 | 지금 |
|---|---|---|---|
| 왼쪽 ɨㅣ | 폴란드어 y처럼 날카로운 ɨ (ᆜ = [ɨ]) | ɨ=ᅟᆜ | `READ_I` |
| 오른쪽 ㅡḥ | 힌디어 등 산스크리트계 언어의 정음 표기 | Sanskrit | `READ_EU` |
| 왼쪽 + 오른쪽 | 프랑스어를 정음으로 적은 글 (두 기능을 겹치는 것이 아닌 별개 모드) | 프랑스 국기 | 규칙 미정, 중립으로 읽음 |
| 아래 ㆆع | 아랍 문자 가사를 읽는다 (2026-12-10). 아래만: 표준 발음, 로마자 표시 · 위만: 카이로 발음, 정음 표시 · 위 + 아래: 표준 발음, 정음 표시 · 둘 다 끔: 아랍 문자는 읽지 않음(원본대로) | حَبِيبِي (다른 조각이 켜져도 먼저 보임) | `READ_AIN` (`jeongeum_ar.rs`) |
| 위 ⊙ | 경로 전환(아래) | 태극 (다른 조각이 켜지면 물러남) | `route()`만 있음 |

모두 꺼진 상태가 기본이고, 기본 상태에서 주요 언어가 제대로 읽혀야 한다. 스위치는 대부분의 사용자가 건드리지 않는 미세 조정이다.

## 화면에 보이는 층 (2026-12-10 사용자 지정)

음절마다 세 층이 있다: 입력한 글(`text`, 원간보), 로마자(`roman`), 正音(`jeongeum`, 정간보). 어느 층을 보일지는 `store.ts`의 `shownLayer`가 정한다 (`src/ui/singing.ts`의 `lyricOf`가 쓴다).

| 조각 | 화면 |
|---|---|
| 모두 끔 | 입력한 글 그대로 (원본과 같다) |
| 위 ⊙ 켬 (다른 조각과 무관) | 正音 |
| 위 ⊙ 끔 + 왼쪽·오른쪽·아래 중 하나라도 켬 | 영미계 사용자에게 익숙한 로마자 표기 |

로마자 층은 로마자에서 나오지 않은 문자에만 있다 (`crates/chimera/src/phonetics/roman.rs`).

| 입력 | 로마자 층 |
|---|---|
| 한자 | 병음. 성조를 싣는 동안은 성조 부호, tone-mute 면 부호 없이 (부호로 멜로디에 성조가 실리는지 보인다) |
| 한자, 노브 越 | 윳핑 |
| 한자, 노브 閩 | 臺羅 (성조 숫자, 본래 성조) |
| 한자, 노브 客家 | 한자+(IPA): 國(kuet) |
| 가나 | 헵번식 |
| 데바나가리 | IAST |
| 아랍 문자 | ALA-LC. 층이 아니라 아래 조각만 켠 상태의 `text` 가 로마자다 (`jeongeum_ar.rs`) |
| 로마자 계열 (영어·폴란드어·터키어·베트남어 …) | 없음: 철자 그대로 |

그 전(2026-11-30)에는 조각이 하나라도 켜지면 正音 을 보였다.

가나 사이의 한자는 일본어 독음 사전이 들어올 때까지 글자마다 소리 없는 칸 하나다 (`jeongeum_kana.rs`의 `JeongeumKanji`): 음표 하나를 차지하고 세 층 모두 한자를 보인다.

## Tone 페이지의 Select 노브 (2026-11-29)

중국어 화자들은 한자를 함께 쓰지만 같은 글자를 저마다의 소리와 성조로 읽는다. 이 노브는 입력창의 한자를 어느 지역의 성조로 읽을지 고른다.

- 왼쪽: 北京(官) · 西南(官) · 中原(官) · 東北(官), 오른쪽: Cantonese-越 · Min-Nan-閩 · Hakka-客家 · Shanghai-吳. 점은 45° 간격, 12시와 6시는 비워 둔다.
- 가운데를 누르면(PUSH - MUTE) **tone-mute**: 원본 키메라처럼 성조 없이 중국어 소리만 낸다. 원본이 성조를 넣지 않은 까닭은 성조가 Sing 탭의 멜로디와 섞이면 어색하다는 지적이었다.
- 돌리는 법은 원본 노브와 같다: 위나 오른쪽으로 끌면 시계방향, 160 px에 270°. 볼륨 노브처럼 부드럽게 돌고, 점에서 ±12° 안에 들면 그 점에 붉은 불이 켜지며 그 지역이 골라진다(점 사이에서는 마지막 지역이 그대로, 불은 꺼짐). 점에 닿을 때 나무 노브의 '도각', 가운데를 누를 때 베이클라이트 스위치의 '달깍', 풀 때는 '깍'이 4반음 높은 '달깍'이 난다(모두 목소리보다 20 dB 작게). 터치는 가로로만, 키보드는 방향키(점에서 점으로)와 Enter·Space(누르기).
- 지금은 北京(디폴트) 성조, 西南(成都)·中原(西安)·東北(哈爾濱)의 제 성조와 제 독음(북경어 사전이 구 안에서 고른 독음에 가장 가까운 그 지역 독음, `public/data/guan-*.txt.gz`, `jeongeum_guan.rs`; 소리가 북경어와 같은 글자는 북경어 그대로), 越 Cantonese의 제 독음과 성조(광동어 사전 `public/data/cantonese.txt.gz`, `jeongeum_yue.rs`), 客家 Hakka의 제 독음과 성조(梅縣, `public/data/hakka.txt.gz`, `jeongeum_hak.rs`), 閩 Min-Nan의 제 독음과 성조(臺北 문독, 한자 묶음의 마지막 글자만 본래 성조이고 앞 글자는 연독변조, `public/data/minnan.txt.gz`, `jeongeum_min.rs`)가 있다. 吳 Shanghai는 독음 사전과 성조 곡선이 들어올 때까지 tone-mute처럼 성조 없이 읽는다.
- 엔진에는 지역 번호를 보내고, tone-mute면 16을 더해 보낸다(그 지역의 소리에 성조만 뺀다).

## 위 조각: 두 가지 경로

`route(marks)`가 돌려준다.

- **`"ipa"` (꺼짐, 기본)**: 입력창의 외국어는 원본의 언어 처리기가 IPA로 바꾸고, 엔진은 그 IPA로 소리 낸다. 정음은 그 IPA를 캔버스에 정음으로 보여 주기만 한다(백댄서).
- **`"jeongeum"` (켜짐)**: 입력창의 글을 먼저 정음으로 바꾸고, 그 정음을 정음 리더가 IPA로 읽어 엔진에 보낸다.

아직 연결하지 않았다. 연결할 때는 원본이 가사를 음절로 바꾸는 곳(이 fork: `lyricsToSyllables`를 부르는 곳)에서 `route(useMood.getState().marks)`를 보고 경로를 고르면 된다. 상자 쪽은 바꿀 것이 없다.

## 태극 로고

괘 막대의 경로(`JeongeumLegend.tsx`의 `GWAE`)는 `tools/gen-jeongeum-taegeuk.py`로 만든다. 태극 반지름, 막대가 끝나는 선, 연마 반지름을 바꾸면 다시 만든다.
