"""Britfone (British English pronunciations, MIT, github.com/JoseLlarena/Britfone) → public/data/britfone.txt.gz,
the dictionary read first when 正音's top slice (⊙) is on (crates/chimera/src/phonetics/english.rs `load_british`).

usage: python3 convert.py britfone.main.3.0.1.csv ../../public/data/britfone.txt.gz

One line per word, "word<TAB>phones": the engine's own symbols, a vowel followed by its stress digit (1 primary,
2 secondary, 0 none), e.g. "heritage<TAB>h ɛ1 ɹ ɪ0 t ɪ0 dʒ". One pronunciation a word: its first with a stressed vowel. Britfone's vowels
are the dictionary symbols of RP; the engine's are the ones jeongeum_en.rs `british` already makes of the American
dictionary, so the two sources meet in one set: ɐ (strut) is ʌ, əʊ is oʊ, the long marks are dropped.
"""
import gzip, re, sys
V = {'iː': 'i', 'i': 'i', 'ɪ': 'ɪ', 'ɛ': 'ɛ', 'æ': 'æ', 'ɑː': 'ɑ', 'ɒ': 'ɒ', 'ɔː': 'ɔ', 'ʊ': 'ʊ', 'uː': 'u', 'ɐ': 'ʌ', 'ɜː': 'ɜ', 'ə': 'ə',
     'eɪ': 'eɪ', 'aɪ': 'aɪ', 'ɔɪ': 'ɔɪ', 'əʊ': 'oʊ', 'aʊ': 'aʊ', 'ɪə': 'ɪə', 'ɛə': 'ɛə', 'ʊə': 'ʊə'}
C = set('p b t d k g f v s z h m n l w j ɹ θ ð ʃ ʒ ŋ tʃ dʒ'.split())
words, bad = {}, 0
for line in open(sys.argv[1], encoding='utf-8'):
    if ',' not in line: continue
    w, pr = line.rstrip('\n').split(',', 1)
    w = re.sub(r'\(\d+\)$', '', w.strip()).lower()
    if not re.fullmatch(r"[a-z'\-]+", w): continue
    ph = []
    for t in pr.split():
        stress = '1' if t[0] == 'ˈ' else '2' if t[0] == 'ˌ' else None
        t = t.lstrip('ˈˌ')
        if t in V: ph.append(V[t] + (stress or '0'))
        elif t in C and stress is None: ph.append(t)
        else: ph = None; break
    if not ph: bad += 1; continue
    words.setdefault(w, []).append(' '.join(ph))
# of a word's pronunciations, the first with a stressed vowel: lyrics sing the strong form (that ðæt, not ðət)
# a, the, and: sung weak (ə, ðə, ənd), which this choice would make eɪ, ðiː, ænd: left to the American dictionary, as before
SKIP = {'a', 'the', 'and'}
out = sorted(w + '\t' + next((p for p in ps if '1' in p), ps[0]) for w, ps in words.items() if w not in SKIP)
with gzip.GzipFile(sys.argv[2], 'wb', mtime=0) as f: f.write(('\n'.join(out) + '\n').encode('utf-8'))
print(len(out), 'words;', bad, 'pronunciations left out')
