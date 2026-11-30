// The test panel for the 正音 face: the chips' own text style at fixed places, with 24 px and 64 px rows and plain shapes.
// Evaluate it in the deployed page (it overlays the top-left 640 x 240 css px; remove #jg-panel after) and in the working
// environment with the same font file and device scale, capture both, and compare cell by cell.
(() => {
  const old = document.getElementById('jg-panel'); if (old) old.remove();
  const P = document.createElement('div'); P.id = 'jg-panel';
  P.style.cssText = 'position:fixed;left:0;top:0;width:640px;height:240px;background:#000;z-index:2147483647;overflow:hidden;margin:0;padding:0;-webkit-font-smoothing:antialiased;user-select:none;pointer-events:none';
  const FF = 'Hershey, Archivo, "Jeongeum Hangul", system-ui, -apple-system, "Segoe UI", "Noto Sans", sans-serif';
  const items = ['ᄒᆞᅢᇀ','ᄋᆞᅢ','쁠','ᄒᆞᅢᆫ','드','ᄏᆞᅢᇀ','ᄉᆞᅢᆷ','ᄆᆞᅢ','해','햇','핸','그ᅢ','오ᅳᆫ','어ᇫᆼ','\u1103\u1173\u1162\u11EB\u11C0'];
  const put = (t, x, y, size, ls) => { const s = document.createElement('span'); s.textContent = t;
    s.style.cssText = `position:absolute;left:${x}px;top:${y}px;font-family:${FF};font-size:${size}px;font-weight:400;letter-spacing:${ls}px;line-height:${size * 1.45}px;color:#fff;white-space:nowrap;-webkit-font-smoothing:antialiased`; P.appendChild(s); };
  items.forEach((t, i) => put(t, 10 + i * 40, 10, 12, 1.68));          // the chips' own size and tracking
  items.forEach((t, i) => put(t, 10 + i * 42, 46, 24, 0));
  items.slice(0, 7).forEach((t, i) => put(t, 10 + i * 88, 92, 64, 0));
  const box = (x, y, w, h) => { const d = document.createElement('div'); d.style.cssText = `position:absolute;left:${x}px;top:${y}px;width:${w}px;height:${h}px;background:#fff`; P.appendChild(d); };
  for (let i = 0; i < 8; i++) box(10 + i * 24, 200, 8 + i, 8 + i);     // squares 8..15 px
  box(220, 200, 100, 1); box(220, 206, 100, 2); box(330, 196, 1, 30); box(336, 196, 2, 30);   // 1 and 2 px rules
  box(350, 200, 64, 24);                                               // a 64 x 24 block: the aspect check
  document.body.appendChild(P);
  return document.fonts.load('12px "Jeongeum Hangul"', items.join('')).then(() => 'panel up, dpr ' + devicePixelRatio);
})()
