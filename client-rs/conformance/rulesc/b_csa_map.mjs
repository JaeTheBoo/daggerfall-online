// The boat's sea chart (systems/comeSailAway/comeSailAwayMap.js) against the Rust port.
import * as M from '../../../src/systems/comeSailAway/comeSailAwayMap.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { rulescCases, mulberry32 } from './cases.mjs';

const { add, write } = rulescCases();
const FITS = [null, { ox: 900, oy: 1000, ppu: 20 }];
const PIXELS = [[0, 0], [999, 499], [1000, 0], [1400, 700], [-862, -975], [-863, 0], [5137, 2774], [5138, 2774], [NaN, 3], [Infinity, 2], [-100, 600]];
for (const fit of FITS) {
  setTamrielFit(fit);
  for (const p of PIXELS) add('mapSheetAt', [fit, p], M.mapSheetAt(p));
  for (const p of [[1400, 700], [-500, 100], [0, 0]]) add('tamrielCrossAt', [fit, p], M.tamrielCrossAt(p, { x: 10, y: 20, w: 800, h: 500 }));
}
setTamrielFit(null);
add('mapSheetAt', [null, null], M.mapSheetAt(null));
const RECTS = [{ x: 0, y: 0, width: 1920, height: 1080 }, { width: 1280.5, height: 720 }, { x: 13.3, y: 7.1, width: 640, height: 400 }];
const SCALES = [[1, 1], [0.66666, 0.75], [2.5, 2.5]];
for (const r of RECTS) for (const s of SCALES) {
  add('mapRect', [r, s], M.mapRect(r, s));
  add('sheetRect', [r, s, 'tamriel'], M.sheetRect(r, s, 'tamriel'));
  add('sheetRect', [r, s, null], M.sheetRect(r, s, null));
  for (const mouse of [[0, 0], [960.4, 540.6], [100.5, 1000.5], [1919, 1]]) {
    const gui = M.guiMouse(r, mouse);
    add('guiMouse', [r.height, mouse], gui);
    add('mapPixelUnder', [M.mapRect(r, s), gui], M.mapPixelUnder(M.mapRect(r, s), gui));
    add('guiRectContains', [M.mapRect(r, s), gui], M.guiRectContains(M.mapRect(r, s), gui));
  }
}
const marks = [M.placedMarker([3, 4], 'a', { r: 1 }), M.placedMarker([3, 4], 'b', { r: 2 }, 'tamriel'), M.placedMarker([10, -2], 'c', 'x', '')];
for (const m of marks) {
  add('savedMarker', [m], M.savedMarker(m));
  for (const [pos, sheet] of [[[3, 4], null], [[3, 4], 'tamriel'], [[6, 8], null], [[10, -2], ''], [[10, -2], null]]) {
    add('markerOn', [m, pos, sheet], M.markerOn(m, pos, sheet));
    add('markerDistance', [m, pos, sheet], M.markerDistance(m, pos, sheet));
  }
}
for (const d of [0, 1, 2, 3, 19, 20, 21, 22, 29, 30]) add('dayOfMonthWithSuffix', [d], M.dayOfMonthWithSuffix(d));
add('markerLabel', [[12, 34], '3rd', 'Frostfall'], M.markerLabel([12, 34], '3rd', 'Frostfall'));
const FLOATS = [0, -0, 1, -1, 0.1, 1 / 3, 2 / 3, 123.456, 1234567, 1234567.5, 1234568.5, 9999999, 9999999.5, 10000000, 12345678, 1e-4, 1e-5,
  0.00012345678, 9.9999999e-5, 3.4e38, 1e-40, NaN, Infinity, -Infinity, 1e39, 100, 0.5, 1e6, 999999.95, 5e-324, 16777217, 0.30000001];
const rnd = mulberry32(5);
for (let i = 0; i < 300; i++) FLOATS.push((rnd() - 0.5) * 10 ** Math.floor(rnd() * 24 - 10));
for (const v of FLOATS) add('csFloatString', [v], M.csFloatString(v));
add('labels', [], [M.MAP_MARKER_MODE_LABELS, M.MAP_HELP_LINES]);
// the pictures over a made bitmap (no game bytes) and the overlay's draw list
const bm = { width: 320, height: 200, data: Uint8Array.from({ length: 320 * 200 }, (_, i) => ((i % 320) * 31 + Math.floor(i / 320) * 17) % 256) };
const colorOf = (i) => ({ r: i, g: 255 - i, b: (i * 7) % 256 });
const pic = (p) => [p.width, p.height, Array.from(p.data)];
for (const [w, h] of [[25, 12], [7, 31]]) add('travelMapPicture', [w, h], pic(M.travelMapPicture(bm, colorOf, w, h)));
const small = { width: 9, height: 4, data: bm.data.slice(0, 36) };
add('tamrielMapPicture', [], pic(M.tamrielMapPicture(small, colorOf)));
const mk = (pos, label, mode, sheet) => M.placedMarker(pos, label, M.MAP_MARKER_MODE_COLORS[mode], sheet);
for (const fit of FITS) {
  setTamrielFit(fit);
  for (const pixel of [[300, 200], [1400, 700], [-6000, 9000]]) for (const time of [0.1, 0.7]) for (const ot of [0, 2]) {
    const o = {
      screenRect: { x: 0, y: 0, width: 1280, height: 720 }, screen: [1280, 720], scale: [1.28, 1.44], mouse: [320.5, 210],
      unscaledTime: time, showingPosition: true, pixel, markers: [mk([30, 40], 'a', 0), mk([31, 41], 'b', 3, 'tamriel'), mk([500, 300], 'c', 5)],
      markerMode: ot ? 7 : 2, opacity: 0.6, lineThickness: 1.5, markerThickness: 2, outlineThickness: ot, markerThicknessRaw: 3, clickRange: 400,
    };
    add('mapOverlayDraws', [fit, o], M.mapOverlayDraws(o));
  }
}
setTamrielFit(null);
console.log('b_csa_map', write('b_csa_map.json'));
