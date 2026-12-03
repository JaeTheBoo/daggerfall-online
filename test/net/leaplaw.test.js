// The leap law (src/net/realm/leapLaw.js): whether the server knows why a character landed where a room heard it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  LEAP_PIXEL_M, LEAP_NEAR_PX, LEAP_MPS, LEAP_GAP_MS, LEAP_LOCAL_M, LEAP_JOURNEY_MS, LEAP_PORTAL_MS, LEAP_FALL_MS,
  LEAP_HAVEN_PX, LEAP_STONE_TEMPLATE, leapBookOf, leapPixelOk, landFrameOk, portalFrameOk, landingJudged, leapStood,
  leapBound, leapFell, leapAnchored, anchorPixelOf, stonesTaken,
} from '../../src/net/realm/leapLaw.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { STEP_MPS, STEP_UNITS_PER_M } from '../../src/net/realm/stepLaw.js';
import { PIXEL_UNITS } from '../../src/net/wire.js';
import { PORTAL_STONE_TEMPLATE } from '../../src/systems/gate/gateSpoils.js';
import { PORTAL_OPEN_MS } from '../../src/systems/portalStone.js';

const T = 1_000_000_000;
const v = (book, land, at) => landingJudged(book, land, at).v;

test('leap law: its numbers are the game\'s own', () => {
  assert.equal(LEAP_PIXEL_M, PIXEL_UNITS / STEP_UNITS_PER_M, 'a map pixel in metres');
  assert.equal(LEAP_MPS, STEP_MPS.wing, 'the fastest carrier');
  assert.equal(LEAP_STONE_TEMPLATE, PORTAL_STONE_TEMPLATE);
  assert.ok(LEAP_PORTAL_MS >= PORTAL_OPEN_MS + 60_000, 'a portal explains a landing for as long as it stands open and a load after');
});

test('leap law: the book keeps pixels and stamped pixels, the world over, and nothing else', () => {
  assert.equal(leapBookOf(null), null);
  assert.equal(leapBookOf({ s: [1, 'x'], j: [1, 2], zz: 1 }), null);
  const full = { s: [200, 210], a: [-40, 1200], k: 1, j: [5, 6, T], p: [7, 8, T], d: [9, 10, T] };
  const { k: _seen, ...unseen } = full;
  assert.deepEqual(leapBookOf({ ...full, zz: 1, k: 2 }), unseen, 'a field it does not know and a mark it cannot read are left out');
  assert.deepEqual(leapBookOf(full), full);
  assert.ok(leapPixelOk([-40, 1200]) && !leapPixelOk([0.5, 1]) && !leapPixelOk([1, 2, 3]) && !leapPixelOk([1e9, 0]));
  // it rides the held clock, and a clock with a book it cannot read still reads
  assert.deepEqual(heldOf({ ...newHeld(), lp: full })?.lp, full);
  assert.equal(heldOf({ ...newHeld(), lp: { s: 'here' } })?.lp, undefined);
});

test('leap law: a landing is near by the ground a body covers in the time since the home heard its place', () => {
  const book = leapStood(null, [200, 200]);
  assert.equal(v(null, { at: [5, 5], k: 'first' }, { now: T, heard: null }), 'start', 'the home never heard a place');
  assert.equal(v(book, { at: [203, 200], k: 'first' }, { now: T, heard: T }), 'near', 'a town covers more than a pixel');
  assert.equal(v(book, { at: [204, 200], k: 'first' }, { now: T, heard: T }), 'warp');
  // thirty seconds on the fastest carrier is a little over two pixels
  const run = (30 * LEAP_MPS) / LEAP_PIXEL_M;
  assert.equal(v(book, { at: [200 + LEAP_NEAR_PX + Math.floor(run), 200], k: 'seen' }, { now: T + 30_000, heard: T }), 'near');
  assert.equal(v(book, { at: [200 + LEAP_NEAR_PX + Math.ceil(run), 200], k: 'seen' }, { now: T + 30_000, heard: T }), 'warp');
  // no more time counts than the longest gap, however long the home heard nothing, and a new sitting counts it whole
  const most = LEAP_NEAR_PX + (LEAP_GAP_MS / 1000) * LEAP_MPS / LEAP_PIXEL_M;
  assert.equal(v(book, { at: [200 + Math.floor(most), 200], k: 'first' }, { now: T + 86_400_000, heard: T }), 'near');
  assert.equal(v(book, { at: [200 + Math.ceil(most), 200], k: 'first' }, { now: T + 86_400_000, heard: T }), 'warp');
  assert.equal(v(book, { at: [200 + Math.floor(most), 200], k: 'first' }, { now: T, heard: null }), 'near');
  // the pixels leapt are said
  assert.equal(landingJudged(book, { at: [500, 600], k: 'first' }, { now: T, heard: T }).px, 500);
  // past the Bay as on it
  const west = leapStood(null, [-300, 1400]);
  assert.equal(v(west, { at: [-302, 1401], k: 'seen' }, { now: T, heard: T }), 'near');
  assert.equal(v(west, { at: [200, 200], k: 'seen' }, { now: T, heard: T }), 'warp');
});

test('leap law: a declared jump covers no ground - only its own length makes it near', () => {
  const book = leapStood(null, [200, 200]);
  const at = { now: T + 60_000, heard: T };
  assert.equal(v(book, { at: [200, 200], k: 'told', far: LEAP_LOCAL_M }, at), 'near', 'a ladder, a door, a bed');
  assert.equal(v(book, { at: [200, 200], k: 'told', far: LEAP_LOCAL_M + 1 }, at), 'warp', 'a jump inside one pixel');
  assert.equal(v(book, { at: [202, 200], k: 'told', far: 1700 }, at), 'warp', 'a jump a run would have covered');
  assert.equal(v(book, { at: [202, 200], k: 'seen' }, at), 'near');
  assert.equal(v(book, { at: [200, 200], k: 'told' }, at), 'warp', 'a jump of no said length');
});

test('leap law: a journey, a portal, an anchor and a death each explain a landing, for their while', () => {
  const book = leapStood(null, [200, 200]);
  const far = { at: [520, 340], k: 'told', far: 400_000 };
  const at = (ms = 0) => ({ now: T + ms, heard: T });
  assert.equal(v(book, far, at()), 'warp');
  // a journey the home kept, to within a few pixels of where it ends
  const went = leapBound(book, 'j', [521, 338], T);
  assert.equal(v(went, far, at(LEAP_JOURNEY_MS)), 'journey');
  assert.equal(v(went, far, at(LEAP_JOURNEY_MS + 1)), 'warp', 'a journey long past');
  assert.equal(v(leapBound(book, 'j', [530, 340], T), far, at()), 'warp', 'a journey to somewhere else');
  // a portal the character opened, or one the hub holds open from where it stood
  const stone = leapBound(book, 'p', [520, 340], T);
  assert.equal(v(stone, far, at(LEAP_PORTAL_MS)), 'portal');
  assert.equal(v(stone, far, at(LEAP_PORTAL_MS + 1)), 'warp');
  assert.equal(v(book, far, { ...at(), portal: true }), 'portal');
  // the anchor it laid, whenever
  assert.equal(v({ ...book, a: [519, 341] }, far, at(86_400_000)), 'anchor');
  assert.equal(v({ ...book, a: [100, 100] }, far, at()), 'warp');
  // a death it said where it stood: it wakes at a haven near by, for a while
  const fell = leapFell(book, T);
  assert.deepEqual(fell.d, [200, 200, T]);
  assert.equal(v(fell, { at: [200 + LEAP_HAVEN_PX, 200], k: 'first' }, at(LEAP_FALL_MS)), 'fall');
  assert.equal(v(fell, { at: [200 + LEAP_HAVEN_PX + 1, 200], k: 'first' }, at(LEAP_FALL_MS)), 'warp');
  assert.equal(v(fell, { at: [240, 200], k: 'first' }, at(LEAP_FALL_MS + 1)), 'warp');
  assert.equal(leapFell(null, T), null, 'a death with no place known is kept nowhere');
});

test('leap law: ground covered only at the travel pace the page said is said so', () => {
  const book = leapStood(null, [200, 200]);
  const at = { now: T + 30_000, heard: T };
  assert.equal(v(book, { at: [260, 200], k: 'seen' }, at), 'warp');
  assert.equal(v(book, { at: [260, 200], k: 'seen', tv: 40 }, at), 'paced');
  assert.equal(v(book, { at: [202, 200], k: 'seen', tv: 40 }, at), 'near', 'ground a body covers anyway is near');
  assert.equal(v(book, { at: [260, 200], k: 'told', far: 50_000, tv: 40 }, at), 'warp', 'a pace carries no jump');
});

test('leap law: an anchor is the book\'s only where the character stood as it was laid', () => {
  // the first look takes the anchor as it stands: it was laid before the home kept one
  const first = leapAnchored(leapStood(null, [200, 200]), [640, 90]);
  assert.deepEqual([first.ok, first.book.a, first.book.k], [true, [640, 90], 1]);
  // after that: the same one stands, one laid where it stands is taken, one laid elsewhere is not
  assert.deepEqual(leapAnchored(first.book, [640, 90]), { book: first.book, ok: true });
  const here = leapAnchored(first.book, [201, 202]);
  assert.deepEqual([here.ok, here.book.a], [true, [201, 202]]);
  const away = leapAnchored(here.book, [900, 900]);
  assert.deepEqual([away.ok, away.book.a], [false, [201, 202]], 'the last it saw stands');
  // a save with none: the look is kept, and the anchor the book held is no more
  const none = leapAnchored(here.book, null);
  assert.deepEqual([none.ok, none.book.a, none.book.k], [true, undefined, 1]);
  assert.equal(leapAnchored({ k: 1 }, [5, 5]).ok, false, 'no place heard yet: laid nowhere the home knows');
  // read off a save
  assert.deepEqual(anchorPixelOf({ anchorPosition: { pixel: { x: 12, y: -3 } } }), [12, -3]);
  assert.equal(anchorPixelOf({ anchorPosition: null }), null);
  assert.equal(anchorPixelOf({ anchorPosition: { pixel: { x: 'a', y: 1 } } }), null);
});

test('leap law: a stone leaves a save from the last record back', () => {
  const stone = (n) => ({ templateIndex: LEAP_STONE_TEMPLATE, ...(n ? { stackCount: n } : {}) });
  const pack = [{ templateIndex: 1 }, stone(3)];
  const wagon = [stone(), { templateIndex: 2 }];
  assert.equal(stonesTaken([pack, wagon]), 1);
  assert.deepEqual([pack, wagon], [[{ templateIndex: 1 }, stone(3)], [{ templateIndex: 2 }]]);
  assert.equal(stonesTaken([pack, wagon], 2), 2);
  assert.deepEqual(pack, [{ templateIndex: 1 }, stone(1)]);
  assert.equal(stonesTaken([pack, wagon], 5), 1, 'no more than it holds');
  assert.deepEqual(pack, [{ templateIndex: 1 }]);
  assert.equal(stonesTaken([pack, wagon]), 0);
});

test('leap law: the frames', () => {
  assert.ok(landFrameOk({ k: 'first' }));
  assert.ok(landFrameOk({ k: 'told', at: [200, 200], far: 4000, tv: 40, dd: 1 }));
  for (const bad of [{}, { k: 'jumped' }, { k: 'seen', at: [1] }, { k: 'seen', far: -1 }, { k: 'seen', tv: 1 }, { k: 'seen', tv: 101 }, { k: 'seen', dd: 2 }, null])
    assert.equal(landFrameOk(bad), false, JSON.stringify(bad));
  assert.ok(portalFrameOk({ q: 1, n: 0, to: [200, 200] }));
  for (const bad of [{ q: 1, n: 0 }, { q: 1, n: -1, to: [1, 2] }, { n: 0, to: [1, 2] }, { q: 1, n: 0, to: [1, 2.5] }, null])
    assert.equal(portalFrameOk(bad), false, JSON.stringify(bad));
});
