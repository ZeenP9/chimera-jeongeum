"""The font test page (폰트 수정 공간): public/fonttest/ of the deployed site.

Why: on the 12 px chips one device pixel is about 0.044 em, so two fonts 0.01 em apart look the same, and pushing one value at a
time leaves the user comparing with memory (user, 2026-12-01). This page shows several values of one parameter side by side, in
the chips' own size and tracking and larger, on the user's own screen. The user picks by eye; only that value goes into the font.

usage: python3 make_fonttest.py base_step1.otf out_dir
  base_step1.otf: build.py's output (python3 build.py base.otf out.otf 0 -25 big)
Edit VARIANTS and WORDS below for the question at hand. Each variant is a whole build of build_blocks.py with env overrides, cut
down to the page's own letters (a few KB each), so the page costs the site almost nothing.
"""
import os, subprocess, sys, hashlib, html
here = os.path.dirname(os.path.abspath(__file__))
base, out = sys.argv[1], sys.argv[2]
SHIPPED = ['130', '0.8']                                  # build_blocks.py's FINAL_SHIFT and NARROW as shipped
TITLE = 'ㅡㅐ (that) · ㅡㆍㅓ (thought) 아래 받침을 왼쪽으로 옮기는 양'
NOW = '0.25'                                             # the value in the shipped font
VARIANTS = [(v, {'JG_EU_AE_FINAL': str(round(float(v) * 1000)), 'JG_EU_ARAEA_EO_FINAL': str(round(float(v) * 1000))})
            for v in ('0.15', '0.20', '0.25', '0.30', '0.44')]
WORDS = [('that', '드ᅢᇫᇀ'), ('thought', '트ᆟᇫᇀ'),
         ('ㅡㅐ + ㅌ', '드ᅢᇀ'), ('ㅡㆍㅓ + ㅌ', '트ᆟᇀ'),
         ('think (그대로)', '틔ᇫᆼ'), ('hat (그대로)', 'ᄒᆞᅢᇀ')]
text = ''.join(w for _, w in WORDS)
os.makedirs(out, exist_ok=True)
script = os.path.join(here, 'build_blocks.py') if os.path.exists(os.path.join(here, 'build_blocks.py')) else os.path.join(here, 'build3.py')
faces = []
for label, env in VARIANTS:
    full = os.path.join(out, '_full.otf'); name = 'v' + label.replace('.', '_') + '.woff2'
    subprocess.run([sys.executable, script, base, full] + SHIPPED, check=True, env={**os.environ, **env}, stdout=subprocess.DEVNULL)
    subprocess.run(['pyftsubset', full, '--text=' + text, "--layout-features=*", '--flavor=woff2', '--output-file=' + os.path.join(out, name),
                    '--no-hinting', '--desubroutinize'], check=True)
    h = hashlib.md5(open(os.path.join(out, name), 'rb').read()).hexdigest()[:8]
    faces.append((label, name, h)); os.remove(full)
css = ''.join('@font-face{font-family:"V%d";src:url("%s?v=%s") format("woff2")}\n' % (i, n, h) for i, (_, n, h) in enumerate(faces))
def row(size, ls, chip):
    cells = ''
    for i, (label, _, _) in enumerate(faces):
        inner = ''.join('<span class="%s" style="font-family:V%d;font-size:%dpx;letter-spacing:%spx">%s</span>' % ('chip' if chip else 'big', i, size, ls, w)
                        for _, w in WORDS)
        cells += '<td class="%s"><div class="lab">%s em%s</div>%s</td>' % ('now' if label == NOW else '', label, ' · 현재' if label == NOW else '', inner)
    return '<tr>' + cells + '</tr>'
page = '''<!doctype html><html lang="ko"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>正音 폰트 수정 공간</title><style>
%s
html,body{margin:0;background:#000;color:#fff;font-family:system-ui,sans-serif}
main{padding:16px 20px}
h1{font-size:16px;font-weight:600;margin:0 0 4px} p{font-size:13px;color:#9ab;margin:0 0 14px;line-height:1.5}
h2{font-size:13px;font-weight:600;color:#6cf;margin:22px 0 6px}
table{border-collapse:collapse} td{vertical-align:top;padding:8px 14px 10px 10px;border-left:1px solid #234}
td.now{background:#0b1a26} .lab{font-size:12px;line-height:16px;height:16px;overflow:hidden;color:#fc6;margin-bottom:8px;white-space:nowrap}
span.chip{display:block;width:max-content;font-weight:400;line-height:17.4px;padding:2px 7px 3px;border:1px solid #1d4f7a;margin:0 0 6px;-webkit-font-smoothing:antialiased}
span.big{display:block;font-weight:400;line-height:1.3;-webkit-font-smoothing:antialiased}
.words{font-size:12px;color:#9ab}
</style><main>
<h1>正音 폰트 수정 공간</h1>
<p>%s<br>열마다 값이 다른 폰트입니다. 위에서부터: %s<br>눈으로 고른 값을 알려 주시면 그 값만 정키의 폰트에 넣습니다. 이 페이지는 정키 본 화면과 따로입니다.</p>
<h2>정간보 크기 (12px, 자간 1.68px)</h2><table>%s</table>
<h2>두 배 크기 (24px)</h2><table>%s</table>
<h2>크게 (64px)</h2><table>%s</table>
</main></html>
''' % (css, html.escape(TITLE), html.escape(', '.join(n for n, _ in WORDS)), row(12, '1.68', True), row(24, '0', False), row(64, '0', False))
open(os.path.join(out, 'index.html'), 'w', encoding='utf-8').write(page)
print('wrote', out, [(l, os.path.getsize(os.path.join(out, n))) for l, n, _ in faces])
