// TAMRIEL4: the continent's ink, pinned on a synthetic trace: the land's 0.5 contour, Chaikin's capped cut, a
// border's ends on the coast's line, the Bay's frame dropped from the shore, and the lore rivers only off a trace.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { setTamrielTrace } from '../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit, bayToPicture } from '../../src/world/tamriel/tamrielFrame.js';
import {
  contourSegments, chaikinCapped, dropEdgeRuns, EDGE_RUN_PX, tracedChains, buildTamrielInk, STITCH_REACH, SMOOTH_PASSES, COAST_SIMPLIFY_PX,
  COAST_CUT_PX, BORDER_SNAP_PX,
} from '../../src/ui/tamrielInk.js';
import { linkSegments } from '../../src/ui/ink/inkMap.js';
import { RIVERS } from '../../src/world/tamriel/tamrielGeography.js';

const read = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
afterEach(() => { setTamrielTrace(null); setTamrielFit(null); });

/** A grid from rows of characters: '.' sea, a digit a province's land. */
function grid(rows) {
  const h = rows.length, w = rows[0].length;
  const land = new Uint8Array(w * h), province = new Uint8Array(w * h);
  rows.forEach((r, y) => [...r].forEach((c, x) => { if (c !== '.') { land[y * w + x] = 1; province[y * w + x] = Number(c); } }));
  return { w, h, land, province };
}

/** The fixture's lands, as tamriel3.test.js lays them (Breton, Redguard, Nord, and the Imperial Province between). */
function lands() {
  const W = 320, H = 200;
  const land = new Uint8Array(W * H), province = new Uint8Array(W * H);
  const put = (x0, y0, x1, y1, p) => { for (let y = y0; y < y1; y++) for (let x = x0; x < x1; x++) { land[y * W + x] = 1; province[y * W + x] = p; } };
  put(40, 30, 140, 90, 1); put(40, 90, 140, 150, 2); put(180, 30, 280, 90, 3); put(140, 30, 180, 90, 9);
  return { w: W, h: H, land, province };
}

test('TAMRIEL4 contour: the land\'s 0.5 contour over its pixel centres - an edge between land and sea crossed at its middle, a lone pixel a diamond, a saddle\'s two lands kept apart', () => {
  const one = linkSegments(contourSegments((x, y) => x === 1 && y === 1, 3, 3));
  assert.equal(one.length, 1);
  const ring = one[0];
  assert.deepEqual(ring[0], ring[ring.length - 1], 'closed');
  assert.deepEqual(new Set(ring.slice(0, -1).map((p) => `${p.x},${p.y}`)), new Set(['1,1.5', '1.5,1', '2,1.5', '1.5,2']), 'the pixel (1,1) centred at (1.5, 1.5): the middles between its centre and its four neighbours\'');
  const saddle = linkSegments(contourSegments((x, y) => (x === 0 && y === 0) || (x === 1 && y === 1), 2, 2));
  assert.equal(saddle.length, 2, 'two diagonal lands are two coasts');
  for (const c of saddle) assert.deepEqual(c[0], c[c.length - 1], 'each closed round its own land');
  const off = linkSegments(contourSegments((x, y) => x === 0 && y === 0, 1, 1));
  assert.equal(off.length, 1, 'land at the picture\'s edge is closed by the sea round it');
});

test('TAMRIEL4 smoothing: Chaikin\'s cut keeps an open chain\'s ends and closes a ring; each cut at most a quarter of its run and never past `maxCut`', () => {
  const open = [{ x: 0, y: 0 }, { x: 10, y: 0 }, { x: 10, y: 10 }];
  const c = chaikinCapped(open, 1);
  assert.deepEqual(c[0], { x: 0, y: 0 }); assert.deepEqual(c[c.length - 1], { x: 10, y: 10 });
  assert.deepEqual(c.slice(1, -1), [{ x: 7.5, y: 0 }, { x: 10, y: 2.5 }], 'the corner cut a quarter of each run');
  const capped = chaikinCapped(open, 1, 0.75);
  assert.deepEqual(capped.slice(1, -1), [{ x: 9.25, y: 0 }, { x: 10, y: 0.75 }], 'and no more than maxCut');
  const sq = [{ x: 0, y: 0 }, { x: 4, y: 0 }, { x: 4, y: 4 }, { x: 0, y: 4 }, { x: 0, y: 0 }];
  const r = chaikinCapped(sq, 2);
  assert.deepEqual(r[0], r[r.length - 1]);
  assert.equal(r.length, 4 * 2 * 2 + 1, 'every corner cut, twice');
  assert.deepEqual([SMOOTH_PASSES, COAST_SIMPLIFY_PX, COAST_CUT_PX, BORDER_SNAP_PX], [3, 0.4, 0.75, 1.5]);
});

test('TAMRIEL4 ink on the trace: the coast stays within half a picture pixel of the traced land and no corner is square; a border\'s ends sit on the coast\'s line; a run along the Bay\'s frame is no shore; the lore map\'s rivers are not drawn on the picture', () => {
  const trace = lands();
  setTamrielTrace(trace);
  setTamrielFit({ ox: 50 * 18, oy: 40 * 18, ppu: 18 });
  const ch = tracedChains(trace);
  const toPic = (p) => bayToPicture(p.x, p.y);
  // the union's outline: x 40..280 at y 30..90, x 40..140 down to 150
  const offOutline = ([px, py]) => {
    const d = [];
    if (py >= 29 && py <= 91) d.push(Math.abs(px - 40), Math.abs(px - 280));
    if (px >= 39 && px <= 281) d.push(Math.abs(py - 30));
    if (py >= 89 && py <= 151) d.push(Math.abs(px - 40), Math.abs(px - 140));
    if (px >= 39 && px <= 141) d.push(Math.abs(py - 150));
    if (px >= 139 && px <= 281) d.push(Math.abs(py - 90));
    return Math.min(...d);
  };
  for (const c of ch.coast) for (const p of c) assert.ok(offOutline(toPic(p)) <= 0.55, `${toPic(p)} within half a pixel of the land`);
  assert.ok(!ch.coast.flat().some((p) => { const [px, py] = toPic(p); return Math.abs(px - 40) < 1e-6 && Math.abs(py - 30) < 1e-6; }), 'the corner is drawn round, not square');
  const round = ch.coast.flat().filter((p) => { const [px, py] = toPic(p); return Math.hypot(px - 40.5, py - 30.5) < 1.2; }).length;
  assert.ok(round >= 4, `${round} points round the corner: a curve, not the contour's one 45-degree cut`);
  const toLine = (ex, ey, chains = ch.coast) => {
    let d = Infinity;
    for (const c of chains) for (let i = 0; i + 1 < c.length; i++) {
      const [ax, ay] = toPic(c[i]), [bx, by] = toPic(c[i + 1]), dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy;
      const t = l2 > 0 ? Math.max(0, Math.min(1, ((ex - ax) * dx + (ey - ay) * dy) / l2)) : 0;
      d = Math.min(d, Math.hypot(ax + dx * t - ex, ay + dy * t - ey));
    }
    return d;
  };
  for (const b of ch.borders) {
    for (const end of [b[0], b[b.length - 1]]) {
      const [ex, ey] = toPic(end);
      const atCoast = toLine(ex, ey);
      // PIN MOVED (SMOOTH-LAND, test/world/smoothland.test.js): where three provinces meet off the coast (Cyrodiil's two
      // neighbours at its corner) a border ends on the line of the border that goes on through the meeting - the zone's
      const atJunction = ch.borders.some((o) => o !== b && ([o[0], o[o.length - 1]].some((q) => Math.hypot(q.x - end.x, q.y - end.y) < 1e-6) || toLine(ex, ey, [o]) < 1e-6));
      assert.ok(atCoast < 0.06 || atJunction, `a border's end ON the coast's line or at a meeting of borders: ${ex}, ${ey} (${atCoast})`);
    }
  }
  // a border that meets a stepped shore at a pixel's corner, off the contour's cut: moved onto it
  const step = grid([
    '..........',
    '.....2222.',
    '....12222.',
    '...112222.',
    '..1112222.',
    '..1112222.',
    '..........',
  ]);
  setTamrielTrace(step);
  const sc = tracedChains(step);
  assert.equal(sc.borders.length, 1);
  const top = [sc.borders[0][0], sc.borders[0][sc.borders[0].length - 1]].map(toPic).sort((a, b) => a[1] - b[1])[0];
  let best = Infinity;
  for (const c of sc.coast) for (let i = 0; i + 1 < c.length; i++) {
    const [ax, ay] = toPic(c[i]), [bx, by] = toPic(c[i + 1]), dx = bx - ax, dy = by - ay, l2 = dx * dx + dy * dy;
    const t = l2 > 0 ? Math.max(0, Math.min(1, ((top[0] - ax) * dx + (top[1] - ay) * dy) / l2)) : 0;
    best = Math.min(best, Math.hypot(ax + dx * t - top[0], ay + dy * t - top[1]));
  }
  assert.ok(best < 0.06, `the border's top end on the stepped shore's line, to the ink's own simplification (${best} off) - the pixel corner (5, 2) is a third of a pixel off it`);
  setTamrielTrace(trace);
  // the frame
  const r = { x0: 0, y0: 0, x1: 100, y1: 50 };
  assert.deepEqual(dropEdgeRuns([{ x: -5, y: 10 }, { x: 0, y: 10 }, { x: 0, y: 30 }, { x: -5, y: 30 }], r), [[{ x: -5, y: 10 }, { x: 0, y: 10 }], [{ x: 0, y: 30 }, { x: -5, y: 30 }]]);
  assert.deepEqual(dropEdgeRuns([{ x: -5, y: 10 }, { x: 0, y: 12 }], r), [[{ x: -5, y: 10 }, { x: 0, y: 12 }]], 'a chain that only ends on the frame is kept');
  // EDGE-RUN: SMOOTH-LAND's frame line lies up to half a pixel off the edge (x -0.109 on the freeware's west edge)
  assert.equal(EDGE_RUN_PX, 0.5);
  assert.deepEqual(dropEdgeRuns([{ x: -5, y: 10 }, { x: -0.109, y: 12 }, { x: -0.103, y: 30 }, { x: -5, y: 32 }], r), [[{ x: -5, y: 10 }, { x: -0.109, y: 12 }], [{ x: -0.103, y: 30 }, { x: -5, y: 32 }]]);
  assert.deepEqual(dropEdgeRuns([{ x: 90, y: 55 }, { x: 80, y: 50.5 }, { x: 60, y: 49.5 }, { x: 50, y: 55 }], r), [[{ x: 90, y: 55 }, { x: 80, y: 50.5 }], [{ x: 60, y: 49.5 }, { x: 50, y: 55 }]], 'half a pixel either side of the bottom edge is the frame');
  assert.deepEqual(dropEdgeRuns([{ x: 105, y: 10 }, { x: 100.2, y: 10 }, { x: 100.3, y: 20 }, { x: 105, y: 20 }], r), [[{ x: 105, y: 10 }, { x: 100.2, y: 10 }], [{ x: 100.3, y: 20 }, { x: 105, y: 20 }]], 'the right edge');
  assert.deepEqual(dropEdgeRuns([{ x: 10, y: -5 }, { x: 10, y: -0.3 }, { x: 30, y: 0.2 }, { x: 30, y: -5 }], r), [[{ x: 10, y: -5 }, { x: 10, y: -0.3 }], [{ x: 30, y: 0.2 }, { x: 30, y: -5 }]], 'the top edge');
  assert.deepEqual(dropEdgeRuns([{ x: 101, y: 10 }, { x: 100.51, y: 10 }, { x: 100.51, y: 30 }], r), [[{ x: 101, y: 10 }, { x: 100.51, y: 10 }, { x: 100.51, y: 30 }]], 'past half a pixel a run is a shore');
  const ink = buildTamrielInk();
  assert.deepEqual(ink.rivers, [], 'the picture\'s own water is its rivers');
  assert.equal(ink.traced, true);
  setTamrielTrace(null);
  assert.ok(buildTamrielInk().rivers.length >= RIVERS.length - 1, 'the authored shape keeps its rivers');
  assert.equal(STITCH_REACH, 64);
});

test('TAMRIEL4 by source: the ink drops the frame\'s runs from the traced coast, and draws the lore map\'s rivers only on the authored shape', () => {
  const ink = read('src/ui/tamrielInk.js');
  assert.match(ink, /for \(const c of traced\.coast\) for \(const piece of clipOutsideRect\(c, rect\)\) coast\.push\(\.\.\.dropEdgeRuns\(piece, rect\)\);/);
  assert.match(ink, /if \(!traced\) for \(const rv of RIVERS\)/);
});
