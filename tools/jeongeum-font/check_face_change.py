"""CI gate for the 正音 face (fork, 2026-12-20): a push that changes public/fonts/jeongeum-hangul.woff2 must name, in its
commit messages, every syllable the new face draws differently from the one before the push. Otherwise the deploy stops.

Why: fb979bb meant to move the final ㄴㆆ under two syllables (ᅗᅦᆫᇹ ᄫᅡᆫᇹ) and shipped a face that moved it under 400
(깐ᇹ 란ᇹ …), undoing the 12-14 fixes; the user found it on screen a day later. AGENTS.md: "A 正音 font edit changes only
the syllables it means to."

usage: python3 check_face_change.py BASE_COMMIT [FONT]
  BASE_COMMIT: the commit before the push (github.event.before); its face is the reference. The commits BASE..HEAD are
  the push. A syllable counts as named if it appears in a message, precomposed or as jamo (깐ᇹ or 깐ᇹ).
  Exit 0: the face did not change, or every changed syllable is named. Exit 1: the list of the ones not named.
"""
import os, subprocess, sys, tempfile
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from diff_faces import changed

FONT = 'public/fonts/jeongeum-hangul.woff2'


def git(*a, binary=False):
    r = subprocess.run(['git', *a], capture_output=True, check=True)
    return r.stdout if binary else r.stdout.decode('utf-8')


def jamo(s):
    """precomposed Hangul syllables → their jamo; everything else as it is"""
    out = []
    for c in s:
        u = ord(c)
        if 0xAC00 <= u <= 0xD7A3:
            i = u - 0xAC00
            out += [chr(0x1100 + i // 588), chr(0x1161 + (i % 588) // 28)] + ([chr(0x11A7 + i % 28)] if i % 28 else [])
        else:
            out.append(c)
    return ''.join(out)


def evaluate(before, after, messages):
    """(changed syllables, how many shaped, the changed ones the messages do not name)"""
    diff, n = changed(before, after)
    named = jamo(messages)
    return diff, n, [s for s in diff if s not in named]


def main():
    base = sys.argv[1]
    font = sys.argv[2] if len(sys.argv) > 2 else FONT
    if not base or set(base) == {'0'}:
        base = git('rev-parse', 'HEAD~1').strip()
    if not git('diff', '--name-only', base, 'HEAD', '--', font).strip():
        print(f'{font}: unchanged since {base[:7]}')
        return 0
    messages = git('log', '--format=%B', f'{base}..HEAD')
    restores = [l.split(':', 1)[1].strip() for l in messages.splitlines() if l.strip().lower().startswith('face-base:')]
    ref = restores[0] if restores else base   # git log is newest first: the latest face-base line wins
    with tempfile.TemporaryDirectory() as d:
        before = os.path.join(d, 'before.woff2')
        with open(before, 'wb') as f:
            f.write(git('show', f'{ref}:{font}', binary=True))
        diff, n, missing = evaluate(before, font, messages)
    print(f'{font}: {n} syllables shaped, {len(diff)} drawn differently from {ref[:7]}'
          f'{" (face-base)" if restores else ""}, {len(diff) - len(missing)} named in the commit messages')
    if missing:
        print(f'{len(missing)} changed but not named (name each one in the commit message, or fix the face):')
        for s in missing[:60]:
            print(' ', s, ' '.join(f'U+{ord(c):04X}' for c in s))
        if len(missing) > 60:
            print(f'  … and {len(missing) - 60} more')
        return 1
    return 0


if __name__ == '__main__':
    sys.exit(main())
