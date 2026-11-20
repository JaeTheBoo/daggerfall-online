// Classic text layout and the HUD's screen maths, run through the JS that draws them: src/ui/text.js (measureText,
// drawText), src/ui/talkWindow.js (wrapText), src/ui/native/nativePanel.js (nativeMetrics, shadowText,
// pointToNative), src/ui/hud/hud.js (hudScale, compassScroll, barFill), src/ui/hud/hudVitals.js (mathfRound) and
// src/ui/hud/hudText.js (the popup rows). A stub renderer records every quad drawText asks for, so the fixture holds
// glyph positions, source windows and colours. Per font: FONT0000..FONT0004. The crate dfo-ui's tests match it.
import { FntFile } from '../../../src/formats/fntFile.js';
import { measureText, drawText } from '../../../src/ui/text.js';
import { wrapText } from '../../../src/ui/talkWindow.js';
import { nativeMetrics, shadowText, pointToNative } from '../../../src/ui/native/nativePanel.js';
import { hudScale, compassScroll, barFill } from '../../../src/ui/hud/hud.js';
import { mathfRound } from '../../../src/ui/hud/hudVitals.js';
import { HudText } from '../../../src/ui/hud/hudText.js';
import { readArena2 } from './_util.mjs';
import { names } from './_image.mjs';

/** Strings that reach every rule: plain words, spaces, a code with no glyph (tab), codes past 127, DEL (a glyph). */
export const SAMPLES = [
  '',
  'A',
  'Hello, Tamriel!',
  'Your Long Blade skill has improved.',
  'two  spaces',
  'tab\there',
  'café über \u{1F600}',
  'del\u007f~',
  'The quick brown fox jumps over the lazy dog 0123456789',
];
export const WRAP_WIDTHS = [1, 20, 60, 120, 320];
/** After the clock steps: [label, action] pairs the Rust test replays in the same order. */
export const POPUP_TAIL = [
  ['alone', (t) => t.add('Alone', 0.5)],
  ['alone again, longer', (t) => t.add('Alone', 3)],
  ['tick 3.5', (t) => t.tick(3.5)],
  ['added mid-slide', (t) => t.add('Second', 2.5)],
  ['blank', (t) => t.add('  \t')],
  ['tick 0.6', (t) => t.tick(0.6)],
  ['tick 2', (t) => t.tick(2)],
];
export const CANVASES = [[320, 200], [640, 400], [800, 600], [1280, 720], [1920, 1080], [300, 150], [961, 541]];

/** A renderer that records each quad: [tex, x, y, w, h, u0, v0, u1, v1, r, g, b, a]. */
function recorder() {
  const quads = [];
  return {
    quads,
    drawScreenQuad(tex, d, s, c) {
      quads.push([tex, d.x, d.y, d.w, d.h, s?.u0 ?? 0, s?.v0 ?? 0, s?.u1 ?? 1, s?.v1 ?? 1, ...(c ?? [1, 1, 1, 1])]);
    },
  };
}

function perFont(fnt) {
  const font = { fnt, tex: 'atlas' };
  const draws = SAMPLES.map((text) => {
    const r = recorder();
    const advance = drawText(r, font, text, 5.5, 7, 3, [0.25, 0.5, 0.75, 1]);
    return { text, measure: measureText(fnt, text), advance, quads: r.quads };
  });
  const wraps = SAMPLES.map((text) => WRAP_WIDTHS.map((w) => wrapText(fnt, text, w)));
  const shadows = CANVASES.map(([width, height]) => {
    const m = nativeMetrics({ width, height });
    const r = recorder();
    const left = shadowText(r, font, 'Shadowed', m, 10, 20);
    const centre = shadowText(r, font, 'Centred', m, 0, 40, { align: 'center', w: 320, shadowOffset: 2, scale: 0.5 });
    shadowText(r, font, 'No shadow', m, 3, 60, { shadowOffset: 0, color: [1, 0, 0, 1] });
    return { left, centre, quads: r.quads };
  });
  // PopupText: rows added, then the clock run; each step's drawn quads (FONT is the font the HUD hands it)
  const hudText = [];
  const t = new HudText('conformance');
  const step = (what) => {
    const r = recorder();
    t.draw(r, { width: 960, height: 600 }, font);
    hudText.push({ what, timer: t.timer, next: t.nextPopDelay, rows: t.lines.map((l) => l.text), quads: r.quads });
  };
  for (let i = 0; i < 9; i++) t.add(`Message number ${i}`);
  t.add('Message number 8');
  step('nine added, a repeat dropped');
  for (const dt of [0.5, 0.6, 0.3, 0.7, 1.4, 0.05, 2.5, 4]) {
    t.tick(dt);
    step(`tick ${dt}`);
  }
  // one row said twice keeps its dwell; a row said mid-slide raises the next pop's delay; a blank row is not queued
  for (const [what, act] of POPUP_TAIL) {
    act(t);
    step(what);
  }
  return { fixedWidth: fnt.fixedWidth, fixedHeight: fnt.fixedHeight, draws, wraps, shadows, hudText };
}

export default function (arena2) {
  const fonts = {};
  for (const name of names(arena2, /^FONT\d+\.FNT$/i)) fonts[name] = perFont(new FntFile().load(readArena2(arena2, name)));
  const screens = CANVASES.map(([width, height]) => {
    const m = nativeMetrics({ width, height });
    const points = [[0, 0], [m.ox, m.oy], [m.ox + 1, m.oy + 1], [width / 2, height / 2], [width - 1, height - 1], [m.ox + 320 * m.s, m.oy]];
    return { width, height, m, hudScale: hudScale(width, height), points: points.map(([x, y]) => [x, y, pointToNative(m, x, y)]) };
  });
  const headings = [0, 0.1, 0.25, 0.5, 0.999, 1, 1.5, -0.25, -1.75, 0.3333333];
  const rounds = [0, 0.49, 0.5, 1.5, 2.5, 3.5000001, 7.25, 11.75, -0.5, -1.5];
  const fills = [[0, 100], [50, 100], [100, 100], [150, 100], [-5, 100], [5, 0], [33, 77]];
  return {
    fonts,
    screens,
    compass: headings.map((h) => [h, compassScroll(h)]),
    rounds: rounds.map((v) => [v, mathfRound(v)]),
    fills: fills.map(([c, m]) => [c, m, barFill(c, m)]),
  };
}
