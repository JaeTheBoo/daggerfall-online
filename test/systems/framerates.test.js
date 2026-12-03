// The frame's kept parts (systems/frameRates.js): a part that need not run every frame asks a rate whether it is due.
// The hover is the first (ui/worldPlaque.js): a host's race is run RATE_HZ.hover times a second and its last hit stands
// between, while the frame is still resolved and folded every frame.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { FRAME_RATES, RATE_HZ, RATE_SLACK_MS, createRate, startFrameRates } from '../../src/systems/frameRates.js';
import { worldHoverFrame, destroyWorldPlaque } from '../../src/ui/worldPlaque.js';
import { PrecipitationRenderer, SHELTER_JUMP_M } from '../../src/render/precipitation.js';
import { ShadowPass } from '../../src/render/shadowPass.js';
import { createGrassField, GRASS_CELL, GRASS_CALM_CELLS } from '../../src/render/labGrass.js';
import { drawAdvanceTiles } from '../../src/ui/hud/hudAdvance.js';
import { resetQuickLoot } from '../../src/systems/quickLoot.js';
import { setUiSkin } from '../../src/systems/uiSkin.js';
import { _resetForTests as resetPrefs } from '../../src/systems/uiPrefs.js';

afterEach(() => { FRAME_RATES.on = false; });

/** A rate on a clock the test moves. */
function onClock(hz) {
  const clock = { t: 1000 };
  return { clock, rate: createRate(hz, () => clock.t) };
}
/** How many of `frames` frames, `gap` ms apart, a rate called due. */
function turns(rate, clock, frames, gap) {
  let n = 0;
  for (let i = 0; i < frames; i++) { if (rate.due()) n++; clock.t += gap; }
  return n;
}

test('off, every ask is due: a tool and a test read a part as it runs every frame', () => {
  const { rate, clock } = onClock(30);
  assert.equal(FRAME_RATES.on, false, 'off until a page turns it on');
  assert.equal(turns(rate, clock, 50, 0), 50, 'fifty asks in one instant, fifty turns');
});

test('on, a rate holds its turns a second whatever the frame rate, and never two in a frame', () => {
  FRAME_RATES.on = true;
  for (const fps of [144, 120, 60, 240]) {
    const { rate, clock } = onClock(30);
    const n = turns(rate, clock, fps * 10, 1000 / fps);
    assert.ok(Math.abs(n - 300) <= 2, `${fps} frames a second: ${n} turns in ten seconds`);
  }
  const slow = onClock(30);
  assert.equal(turns(slow.rate, slow.clock, 200, 50), 200, 'at 20 frames a second it is due every frame, once');
  const same = onClock(30);
  assert.equal(same.rate.due(), true);
  assert.equal(same.rate.due(), false, 'asked again in the same instant: not due');
});

test('on, the average holds over uneven frames, and a long gap does not owe a burst', () => {
  FRAME_RATES.on = true;
  const { rate, clock } = onClock(30);
  let n = 0;
  for (let i = 0; i < 1440; i++) { if (rate.due()) n++; clock.t += i % 2 ? 4 : 9.9; }   // ten seconds, 144 a second, uneven
  assert.ok(Math.abs(n - 300) <= 3, `${n} turns`);
  clock.t += 5000;   // the page put away
  assert.equal(rate.due(), true);
  assert.equal(rate.due(), false, 'one turn after the gap, not the hundred and fifty it missed');
  clock.t += 1000 / 30 - RATE_SLACK_MS / 2;
  assert.equal(rate.due(), true, 'a frame a hair early is not a missed turn');
});

test('`fresh` is due at once and starts the count again', () => {
  FRAME_RATES.on = true;
  const { rate, clock } = onClock(30);
  assert.equal(rate.due(), true);
  clock.t += 5;
  assert.equal(rate.due(), false);
  assert.equal(rate.due(true), true, 'the last answer no longer stands');
  clock.t += 20;
  assert.equal(rate.due(), false, 'counted from the fresh turn');
});

test('the page turns the rates on; `rates=off` in its address keeps them off', () => {
  assert.equal(startFrameRates(''), true);
  assert.equal(FRAME_RATES.on, true);
  assert.equal(startFrameRates('?online=1&rates=off'), false);
  assert.equal(FRAME_RATES.on, false);
  assert.equal(startFrameRates('?rates=on'), true);
  assert.equal(RATE_HZ.hover, 30);
  assert.equal(RATE_HZ.shelters, 5);
  assert.equal(RATE_HZ.lanternSigs, 20);
  assert.equal(RATE_HZ.grassLook, 4);
});

// --- the hover on its rate ---

/** A page with a body, the enhanced skin and a mouse, so the plaque draws; a real clock the test moves. */
function hoverPage() {
  const made = [];
  const node = () => {
    const n = { style: { setProperty() {} }, classList: { add() {}, remove() {}, toggle() {}, contains: () => false }, children: [], dataset: {},
      append(...c) { n.children.push(...c); }, appendChild(c) { n.children.push(c); return c; }, replaceChildren(...c) { n.children = c; }, remove() {},
      querySelector: () => null, querySelectorAll: () => [], setAttribute() {}, removeAttribute() {}, addEventListener() {}, textContent: '' };
    made.push(n);
    return n;
  };
  const was = { document: globalThis.document, performance: globalThis.performance, matchMedia: globalThis.matchMedia };
  globalThis.document = /** @type {any} */ ({ createElement: node, body: node(), head: node(), getElementById: () => null, documentElement: node(), addEventListener() {}, querySelector: () => null });
  globalThis.matchMedia = /** @type {any} */ (() => ({ matches: false, addEventListener() {} }));
  const clock = { t: 5000 };
  Object.defineProperty(globalThis, 'performance', { value: { now: () => clock.t }, configurable: true });
  resetPrefs(); setUiSkin('enhanced'); resetQuickLoot();
  return {
    clock,
    done() {
      destroyWorldPlaque();
      Object.defineProperty(globalThis, 'performance', { value: was.performance, configurable: true });
      globalThis.document = was.document; globalThis.matchMedia = was.matchMedia;
      setUiSkin(null); resetPrefs();
    },
  };
}
const EYE = [0, 0, 0], DIR = [0, 0, 1], COLLIDER = { raycast: () => Infinity };
/** A host's frame: its race counted, the thing it hits named by its own key. */
function host(count) {
  return (key, over = {}) => worldHoverFrame({
    eye: EYE, dir: DIR, collider: COLLIDER, canvas: null,
    pick: () => { count.races++; return key ? { key, distance: 1, reach: 6.4 } : null; },
    name: (k) => { count.names++; return { title: `the ${k}` }; },
    ...over,
  });
}

test('the hover: off, the host\'s race runs every frame', () => {
  const page = hoverPage();
  try {
    const count = { races: 0, names: 0 }, frame = host(count);
    for (let i = 0; i < 10; i++) frame('door:1');
    assert.equal(count.races, 10);
  } finally { page.done(); }
});

test('the hover: on, the race runs at its rate and its last hit stands between, the frame still resolved every frame', () => {
  const page = hoverPage();
  try {
    FRAME_RATES.on = true;
    const count = { races: 0, names: 0 }, frame = host(count);
    const seen = [];
    for (let i = 0; i < 144; i++) { seen.push(frame(i < 72 ? 'door:1' : 'person:2')?.title ?? null); page.clock.t += 1000 / 144; }
    assert.ok(count.races >= 29 && count.races <= 32, `a second at 144 frames: ${count.races} races`);
    assert.equal(count.names, 144, 'named every frame, from the hit that stands');
    assert.equal(seen[0], 'the door:1');
    assert.equal(seen[143], 'the person:2');
    const turned = seen.indexOf('the person:2');
    assert.ok(turned >= 72 && turned <= 72 + 5, `the new thing named within one turn of the rate (frame ${turned})`);
  } finally { page.done(); }
});

test('the hover: no hit stands longer than one turn - after a window, the first frame races', () => {
  const page = hoverPage();
  try {
    FRAME_RATES.on = true;
    const count = { races: 0, names: 0 }, frame = host(count);
    assert.equal(frame('door:1')?.title, 'the door:1');
    page.clock.t += 2;
    assert.equal(frame('person:2')?.title, 'the door:1', 'two ms on: the hit on the door stands');
    assert.equal(count.races, 1);
    page.clock.t += 2;
    assert.equal(frame('person:2', { cursorActive: true }), null, 'a window up: no plaque');
    page.clock.t += 1000 / RATE_HZ.hover;
    assert.equal(frame('person:2')?.title, 'the person:2', 'the window gone a turn later: raced, never the door of before');
    assert.equal(count.races, 2);
  } finally { page.done(); }
});

test('the hover: a host that hands a list, not a race, is read every frame as before', () => {
  const page = hoverPage();
  try {
    FRAME_RATES.on = true;
    let lists = 0;
    for (let i = 0; i < 20; i++) {
      worldHoverFrame({ eye: EYE, dir: DIR, collider: COLLIDER, targets: () => { lists++; return []; } });
      page.clock.t += 1;
    }
    assert.equal(lists, 20);
  } finally { page.done(); }
});

// --- the rain's shelters on their rate ---

/** A rain renderer that never met a GL context: setShelters touches its own arrays alone. */
const rainOf = () => /** @type {any} */ (Object.create(PrecipitationRenderer.prototype));
const box = (x, z) => ({ aabb: { min: [x - 2, 0, z - 2], max: [x + 2, 6, z + 2] } });

test('the shelters: a list handed as it is, is packed every frame, on or off', () => {
  FRAME_RATES.on = true;
  const rain = rainOf();
  rain.setShelters([box(5, 5)], [0, 0, 0]);
  assert.equal(rain._shelterN, 1);
  rain.setShelters([], [0, 0, 0]);
  assert.equal(rain._shelterN, 0, 'the next frame\'s list, at once');
});

test('the shelters: off, a host asked for its list is asked every frame', () => {
  const rain = rainOf();
  let asked = 0;
  for (let i = 0; i < 12; i++) rain.setShelters(() => { asked++; return [box(5, 5)]; }, [0, 0, 0]);
  assert.equal(asked, 12);
  assert.equal(rain._shelterN, 1);
});

test('the shelters: on, a host is asked at the rate and the pack stands between; an eye that jumped is asked at once', () => {
  const was = globalThis.performance;
  const clock = { t: 9000 };
  Object.defineProperty(globalThis, 'performance', { value: { now: () => clock.t }, configurable: true });
  try {
    FRAME_RATES.on = true;
    const rain = rainOf();
    let asked = 0, list = [box(5, 5)];
    const eye = [0, 0, 0];
    const frame = () => { rain.setShelters(() => { asked++; return list; }, eye); clock.t += 1000 / 144; eye[0] += 0.03; };
    for (let i = 0; i < 144; i++) frame();
    assert.ok(asked >= RATE_HZ.shelters - 1 && asked <= RATE_HZ.shelters + 2, `a second walked at 144 frames: asked ${asked} times`);
    assert.equal(rain._shelterN, 1, 'the pack of the last asking stands');
    for (let n = asked; asked === n; ) frame();   // to the frame of an asking
    list = [box(5, 5), box(9, 9)];
    const before = asked;
    frame();
    assert.equal(rain._shelterN, 1, 'a new building waits its turn');
    assert.equal(asked, before);
    eye[0] += SHELTER_JUMP_M + 1;   // a new origin
    list = [box(eye[0] + 3, 3)];
    frame();
    assert.equal(asked, before + 1, 'asked at once');
    assert.equal(rain._shelterN, 1);
    assert.ok(Math.abs(rain._shelterXZ[0] - (eye[0] - 0.03 + 3 - 2)) < 1e-3, 'the pack is the new place\'s');
  } finally { Object.defineProperty(globalThis, 'performance', { value: was, configurable: true }); }
});

// --- the lanterns' signatures on their rate ---

/** A shadow pass that never met a GL context, with no record in its frame: a walk leaves every signature zero. */
function passOf() {
  const sp = /** @type {any} */ (Object.create(ShadowPass.prototype));
  sp._sigCasters = new Float64Array(48); sp._sigOut = new Int32Array(24); sp._casterBox = new Float64Array(6);
  sp.count = 0; sp.records = [];
  return sp;
}
/** Was the walk made? A mark left in the first signature is wiped by a walk and stands without one. */
function walked(sp, cp, nC, quads = true) {
  sp._sigOut[0] = 77;
  sp._staticSignatures(cp, nC, sp._sigOut, quads);
  return sp._sigOut[0] === 0;
}

test('the lanterns\' signatures: off, walked every frame', () => {
  const sp = passOf(), cp = sp._sigCasters;
  cp.set([1, 2, 3, 10]);
  for (let i = 0; i < 6; i++) assert.equal(walked(sp, cp, 1), true);
});

test('the lanterns\' signatures: on, walked at the rate while the lanterns stand as they were, at once when one differs', () => {
  const was = globalThis.performance;
  const clock = { t: 20000 };
  Object.defineProperty(globalThis, 'performance', { value: { now: () => clock.t }, configurable: true });
  try {
    FRAME_RATES.on = true;
    const sp = passOf(), cp = sp._sigCasters;
    cp.set([1, 2, 3, 10, 5, 2, 3, NaN]);   // the second asleep: its reach no number, and still the same lantern
    let walks = 0;
    for (let i = 0; i < 144; i++) { if (walked(sp, cp, 2)) walks++; clock.t += 1000 / 144; }
    assert.ok(walks >= RATE_HZ.lanternSigs - 1 && walks <= RATE_HZ.lanternSigs + 2, `a second at 144 frames: ${walks} walks`);
    while (!walked(sp, cp, 2)) clock.t += 1000 / 144;   // to a walk's own frame
    clock.t += 2;
    assert.equal(walked(sp, cp, 2), false, 'two ms on, the same lanterns: the last walk stands');
    cp[0] = 1.5;
    assert.equal(walked(sp, cp, 2), true, 'a lantern moved: walked at once');
    clock.t += 2;
    assert.equal(walked(sp, cp, 2), false);
    assert.equal(walked(sp, cp, 1), true, 'one fewer ranked: walked at once');
    clock.t += 2;
    assert.equal(walked(sp, cp, 1, false), true, 'asked by the sphere where it was asked by the quads: walked at once');
    const lo = new Int32Array(2); lo[0] = 9;
    sp._staticSignatures(cp, 1, lo, false, true);
    assert.equal(lo[0], 0, 'a room\'s own lamps, asked into their own list, are walked every frame');
  } finally { Object.defineProperty(globalThis, 'performance', { value: was, configurable: true }); }
});

// --- the grass field's look on its rate ---

/** A field over a renderer that keeps nothing, settled about (ex, ez), with its whole looks counted. */
function grassOf(ex, ez) {
  const t = { now: 0 };
  const field = createGrassField({ allocSlots() {}, clearSlot() {}, shiftSlots() {}, writeSlot() {} }, { keep: () => 0, clock: () => t.now });
  const count = { looks: 0 };
  const sweep = field.live.forEach;
  field.live.forEach = function (...a) { count.looks++; return sweep.apply(this, a); };   // a whole look sweeps the live cells first
  for (let f = 0; f < 5000 && field.update(ex, ez) !== 0; f++) t.now += 7;
  assert.equal(field.update(ex, ez), 0, 'settled');
  count.looks = 0;
  return { field, count };
}

test('the grass: off, a settled field looks every frame', () => {
  const { field, count } = grassOf(10, 10);
  for (let i = 0; i < 20; i++) field.update(10, 10);
  assert.equal(count.looks, 20);
});

test('the grass: on, a calm field looks at its rate; a step past its reach, a cell let go or a new origin looks at once', () => {
  const was = globalThis.performance;
  const clock = { t: 40000 };
  Object.defineProperty(globalThis, 'performance', { value: { now: () => clock.t }, configurable: true });
  try {
    FRAME_RATES.on = true;
    const { field, count } = grassOf(10, 10);
    field.update(10, 10);   // the look that leaves it calm, on the clock the rate reads
    count.looks = 0;
    for (let i = 0; i < 144; i++) { clock.t += 1000 / 144; assert.equal(field.update(10, 10), 0); }
    assert.ok(count.looks >= RATE_HZ.grassLook - 1 && count.looks <= RATE_HZ.grassLook + 2, `a second standing at 144 frames: ${count.looks} looks`);
    const look = () => { const n = count.looks; clock.t += 2; const missing = field.update(ex, ez); return { looked: count.looks > n, missing }; };
    let ex = 10, ez = 10;
    while (!look().looked);   // to a look's own frame
    assert.equal(look().looked, false, 'two ms on, standing: calm');
    ex += GRASS_CELL * GRASS_CALM_CELLS * 0.5;
    assert.equal(look().looked, false, 'half the calm reach: still calm');
    ex += GRASS_CELL * GRASS_CALM_CELLS;
    assert.equal(look().looked, true, 'past the calm reach: looked at once');
    while (look().missing !== 0);   // what the step brought in, placed
    while (!look().looked);
    assert.equal(look().looked, false);
    field.invalidate(ex - 1, ez - 1, ex + 1, ez + 1);
    const after = look();
    assert.equal(after.looked, true, 'a cell let go: looked at once');
    assert.ok(after.missing > 0, 'and found missing');
    while (look().missing !== 0);
    while (!look().looked);
    assert.equal(look().looked, false);
    field.shiftOrigin([64, 0, 0]); ex += 64;
    assert.equal(look().looked, true, 'a new origin: looked at once');
  } finally { Object.defineProperty(globalThis, 'performance', { value: was, configurable: true }); }
});

// --- the HUD's values on their rates ---

test('the HUD\'s advance tiles: off, counted every frame; on, the same tiles\' counts stand between turns and other tiles are counted at once', () => {
  const was = globalThis.performance;
  const clock = { t: 60000 };
  Object.defineProperty(globalThis, 'performance', { value: { now: () => clock.t }, configurable: true });
  try {
    const tiles = { skill: null, firm: null }, other = { skill: null, firm: null };
    const a = drawAdvanceTiles(tiles, { hidden: true }), b = drawAdvanceTiles(tiles, { hidden: true });
    assert.notEqual(a, b, 'off: a count of its own each frame');
    assert.deepEqual(a, { skills: 0, stars: 0 });
    FRAME_RATES.on = true;
    const first = drawAdvanceTiles(tiles, { hidden: true });
    clock.t += 5;
    assert.equal(drawAdvanceTiles(tiles, { hidden: true }), first, 'five ms on: the count stands');
    assert.notEqual(drawAdvanceTiles(other, { hidden: true }), first, 'other tiles: counted at once');
    clock.t += 1000 / RATE_HZ.hudAdvance;
    const next = drawAdvanceTiles(other, { hidden: true });
    clock.t += 5;
    assert.equal(drawAdvanceTiles(other, { hidden: true }), next);
    assert.deepEqual(drawAdvanceTiles(null), { skills: 0, stars: 0 }, 'no tiles: none, as before');
  } finally { Object.defineProperty(globalThis, 'performance', { value: was, configurable: true }); }
});

test('the HUD\'s status tiles and hand plaques ask their rates after the frame\'s own words are taken', () => {
  const src = readFileSync(new URL('../../src/ui/enhanced/enhancedHud.js', import.meta.url), 'utf8');
  assert.match(src, /function drawStatus\(vitals, opts, live = null\) \{\n  last\.statEntity = vitals;[^\n]*\n  if \(!statusRate\.due\(\)\) return;\n/, 'the entity a right-click ends a spell on is this frame\'s, then the rate');
  assert.match(src, /function drawQuickslots\(vitals, opts\) \{\n  liveOpts = opts;\n  liveEntity = vitals \?\? null;\n  if \(!handsRate\.due\(\)\) return;\n/, 'the doors a press takes are this frame\'s, then the rate');
  assert.match(src, /const statusRate = createRate\(RATE_HZ\.hudStatus\), handsRate = createRate\(RATE_HZ\.hudHands\);/);
  assert.ok(RATE_HZ.hudStatus >= 10 && RATE_HZ.hudHands >= 15 && RATE_HZ.hudAdvance >= 5, 'no slower than a tenth of a second for what a player watches change');
});
