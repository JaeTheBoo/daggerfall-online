// The forge's weapon mask: a composed frame knows which of its pixels the weapon in hand wins, the texture door's build
// keeps it under its archive's record's frame, and a class sprite drawn from the forge glows round that weapon alone.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { layerPath, composeFrame, forgeLookEntries, heldLayerOf, recordCanvas } from '../../../src/systems/studioArt/forgeLayers.js';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { keepHeld, heldKept, heldMade, clearHeld, heldKey, heldBytes, setFrameMaker, HELD_BYTES } from '../../../src/systems/studioArt/forgeHeld.js';
import { keepDepth, depthKept, clearDepth, DEPTH_BYTES } from '../../../src/systems/studioArt/forgeDepth.js';
import { FORGE_MOVES_ARCHIVE } from '../../../src/systems/studioArt/forgeMoves.js';
import { createPeerForge, cardRight, HELD_MIRROR_SUFFIX } from '../../../src/net/peer/peerForge.js';
import { HELD_SUFFIX } from '../../../src/player/eyeOfTheBeholder/eotbGlow.js';
import { forgePointsTable } from '../../../src/systems/studioArt/forgePoints.js';
import MALE from '../../../src/systems/studioArt/forgePoints-male.json' with { type: 'json' };
import { writePng, readPng } from '../../../tools/pngIO.mjs';

/** One body, a helm and an axe in an idle of two keyed frames, cells 4 x 3 - the axe in front of the body. */
const TINY = {
  bodies: { male: { anims: { idle: { frames: 2, cell: [4, 3], root: [2, 2] } }, layers: { body: ['idle'], helm: ['idle'], axe: ['idle'] } } },
  looks: { 488: { body: 'male', gear: ['helm'], weapon: 'axe', records: [{ anim: 'idle', view: 0, frames: 2, canvas: [3, 3], place: [1, 2], keys: [1, 0] }], own: [{ anim: 'idle', view: 1, frames: 1 }] } },
};
function tinyStrip(cols, fill) {
  const w = 4 * cols, h = 3 * 5, data = new Uint8Array(w * h * 4);
  for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) data.set(fill(Math.floor(y / 3), Math.floor(x / 4), x % 4, y % 3), (y * w + x) * 4);
  return { width: w, height: h, data };
}
const depth = (d) => [d >> 8, d & 255, 0, 255];
// the body everywhere, far; the helm on the cell's top row, nearest; the axe on its right column, between them
const STRIPS = {
  [layerPath('male', 'body', 'idle')]: tinyStrip(2, () => [10, 20, 30, 255]),
  [layerPath('male', 'body', 'idle', true)]: tinyStrip(2, () => depth(30000)),
  [layerPath('male', 'helm', 'idle')]: tinyStrip(2, (v, f, x, y) => (y === 0 ? [200, 200, 200, 255] : [0, 0, 0, 0])),
  [layerPath('male', 'helm', 'idle', true)]: tinyStrip(2, (v, f, x, y) => (y === 0 ? depth(20000) : [0, 0, 0, 0])),
  [layerPath('male', 'axe', 'idle')]: tinyStrip(2, (v, f, x) => (x === 3 ? [90, 90, 90, 255] : [0, 0, 0, 0])),
  [layerPath('male', 'axe', 'idle', true)]: tinyStrip(2, (v, f, x) => (x === 3 ? depth(25000) : [0, 0, 0, 0])),
};
const strip = async (p) => STRIPS[p] ?? null;

test('FG1: a composed frame marks the pixels its weapon in hand wins, top row first - none where a nearer layer covers it', async () => {
  const pic = await composeFrame(TINY.looks[488], 'idle', 0, 0, [3, 3], [1, 2], strip, TINY);
  // canvas x 0..2 is cell x 1..3: the axe's column is canvas x 2, under the helm on the top row
  assert.deepEqual([...pic.held], [0, 0, 0, 0, 0, 1, 0, 0, 1]);
  const bare = await composeFrame({ body: 'male', gear: ['helm'], weapon: 'none' }, 'idle', 0, 0, [3, 3], [1, 2], strip, TINY);
  assert.deepEqual([...bare.held], new Array(9).fill(0), 'no weapon: none marked');
});

test('FG2: the layer in hand is the bow in the bow\'s frames, a staff where the look has one, else its weapon', () => {
  const looks = { bodies: { male: { layers: { sword: ['idle', 'bow'], bow: ['bow'], longbow: ['bow'], staff_oak: ['idle'] } } } };
  assert.equal(heldLayerOf({ body: 'male', weapon: 'sword' }, 'idle', looks), 'sword');
  assert.equal(heldLayerOf({ body: 'male', weapon: 'sword' }, 'bow', looks), 'bow');
  assert.equal(heldLayerOf({ body: 'male', weapon: 'sword', bow: 'longbow' }, 'bow', looks), 'longbow');
  assert.equal(heldLayerOf({ body: 'male', weapon: 'sword', staff: 'staff_oak' }, 'idle', looks), 'staff_oak');
});

test('FG3: the store keeps a frame\'s weapon by its archive, record and frame; a mask not the picture\'s size is not kept; past its bytes the least recently read goes first', () => {
  clearHeld();
  const m = Uint8Array.from([0, 1, 1, 0]);
  keepHeld(488, 2, 3, m, 2, 2);
  assert.equal(heldKept(488, 2, 3).held, m);
  assert.deepEqual([heldKept(488, 2, 3).width, heldKept(488, 2, 3).height], [2, 2]);
  assert.equal(heldKept(488, 2, 4), null);
  keepHeld(488, 9, 0, new Uint8Array(3), 2, 2);
  assert.equal(heldKept(488, 9, 0), null, 'the wrong size');
  assert.equal(heldKey(488, 2, 3), '488_2#3', 'the renderer\'s texture key');
  const quarter = HELD_BYTES / 4, big = () => new Uint8Array(quarter);   // four of these fill the store
  for (let record = 0; record < 3; record++) keepHeld(1, record, 0, big(), quarter, 1);
  assert.ok(heldKept(488, 2, 3), 'read: kept longest');
  keepHeld(1, 3, 0, big(), quarter, 1);
  assert.equal(heldKept(1, 0, 0), null, 'the least recently read let go');
  assert.ok(heldKept(488, 2, 3), 'a frame read after it stays, though kept first');
  assert.ok(heldKept(1, 3, 0) && heldBytes() <= HELD_BYTES, 'within its bytes');
  keepHeld(1, 1, 0, m, 2, 2);   // kept again: its old bytes go
  assert.equal(heldBytes(), 2 * quarter + 2 * m.length);
  clearHeld();
  assert.equal(heldBytes(), 0);
});

test('FG3b: a frame read and not kept - its weapon or its depth - is composed again by its archive\'s maker, once a while; the depth store keeps its bytes as the weapon\'s does', async () => {
  clearHeld();
  clearDepth();
  const m = Uint8Array.from([0, 1, 1, 0]);
  let asked = 0;
  setFrameMaker(7, (record, frame) => {
    asked++;
    if (record === 9) return;   // a frame that makes nothing
    keepHeld(7, record, frame, m, 2, 2);
    keepDepth(7, record, frame, Uint8Array.from([1, 2, 3, 4]), 2, 2);
  });
  assert.equal(heldKept(7, 1, 2), null, 'not kept: asked of its maker');
  assert.equal((await heldMade(7, 1, 2)).held, m, 'composed again');
  assert.equal(asked, 1, 'once');
  assert.equal(depthKept(7, 1, 2)?.depth.length, 4, 'the depth came with it');
  assert.equal(await heldMade(7, 9, 0), null, 'made nothing');
  assert.equal(depthKept(7, 9, 0), null);
  await heldMade(7, 9, 0);
  assert.equal(asked, 2, 'asked a moment ago: not again, by either store');
  assert.equal(await heldMade(8, 0, 0), null, 'an archive with no maker: none');
  setFrameMaker(7, null);
  assert.equal(DEPTH_BYTES, HELD_BYTES);
  clearHeld();
  clearDepth();
});

test('FG4: a frame the texture door builds keeps its weapon under its own archive, record and frame - the class archive\'s and the forge\'s own', async () => {
  clearHeld();
  const io = { bytes: async (p) => (STRIPS[p] ? writePng(STRIPS[p]) : null), decode: async (b) => readPng(b) };
  const entries = forgeLookEntries(Object.keys(STRIPS), io, TINY);
  for (const e of entries) await e.build();
  assert.deepEqual([...heldKept(488, 0, 0).held], [0, 0, 0, 0, 0, 1, 0, 0, 1]);
  assert.ok(heldKept(488, 0, 1));
  const own = heldKept(FORGE_MOVES_ARCHIVE + 488, 0, 0);
  assert.deepEqual([own.width, own.height], [4, 3], 'the forge\'s own record: the cell');
  clearHeld();
  // a frame still drawn whose weapon was let go is built again for it, by its archive's own entries
  assert.deepEqual([...(await heldMade(488, 0, 0)).held], [0, 0, 0, 0, 0, 1, 0, 0, 1], 'made again');
  assert.ok(await heldMade(FORGE_MOVES_ARCHIVE + 488, 0, 0), 'the forge\'s own too');
  setFrameMaker(488, null);
  setFrameMaker(FORGE_MOVES_ARCHIVE + 488, null);
  clearHeld();
});

/** A renderer that records its uploads. */
const recorder = () => ({
  uploads: [], textures: new Map(),
  uploadTexture(archive, rec, img) { this.uploads.push({ archive, rec, img }); this.textures.set(`${archive}_${rec}`, img); },
});
const SHOCK = { templateIndex: 120, group: 'Weapons', equipSlot: 19, material: 1, glow: 'shock3' };   // a look's glow word
const peerWith = (shown, items = [SHOCK]) => ({ id: 'p1', look: { gender: 'male', race: 'Breton', items }, ak: null, shown });
const entryAt = (w, frame = 0) => ({ archive: 488, frameKeys: { record: 0, frame, rkey: `0#${frame}`, textureKey: `488_0#${frame}` }, batch: { origin: [5, 0, 5], size: { w, h: 1.8 } } });

test('FG5: a forge-drawn class sprite\'s weapon glows round the weapon alone, on the sprite\'s quad - mirrored with it; none sheathed, gathering, concealed, unglowing or before its frame is built', async () => {
  clearHeld();
  forgePointsTable('male', () => MALE);
  await new Promise((r) => setTimeout(r, 0));
  const W = 71, H = 115, held = new Uint8Array(W * H);
  for (let y = 40; y < 60; y++) held[y * W + 10] = 1;
  const r = recorder(), forge = createPeerForge(r), eye = [5, 1.6, 0];
  const drawn = { wd: 1, ga: 0 };
  forge.frameStart();
  forge.frame('p1', entryAt(0.8), peerWith(drawn), eye);
  assert.equal(forge.glowsDrawn().length, 0, 'not built yet: none');
  keepHeld(488, 0, 0, held, W, H);
  forge.frameStart();
  forge.frame('p1', entryAt(0.8), peerWith(drawn), eye);
  const [g] = forge.glowsDrawn();
  assert.ok(g, 'built: it glows');
  assert.equal(g.key, `488_0#0${HELD_SUFFIX}`, 'round the weapon\'s own picture');
  assert.deepEqual([g.origin, g.w, g.h, [...g.art]], [[5, 0, 5], 0.8, 1.8, [W, H]], 'on the sprite\'s quad, in its pixels');
  assert.deepEqual(g.right, cardRight([5, 0, 5], eye, [0, 0, 0]), 'facing the eye');
  const up = r.textures.get(g.key);
  assert.equal([...up.colors].filter(Boolean).length, 20, 'the weapon\'s pixels alone');
  assert.ok(up.colors[(H - 1 - 40) * W + 10], 'the top row last, as the upload lies');
  forge.frameStart();
  forge.frame('p1', entryAt(-0.8), peerWith(drawn), eye);
  const m = forge.glowsDrawn()[0];
  assert.equal(m.key, `488_0#0${HELD_MIRROR_SUFFIX}`, 'mirrored: its own picture');
  assert.equal(m.w, 0.8);
  assert.ok(r.textures.get(m.key).colors[(H - 1 - 40) * W + (W - 1 - 10)], 'mirrored as the sprite');
  for (const [why, peer, veil] of [['sheathed', peerWith({ wd: 0 }), null], ['gathering', peerWith({ wd: 1, ga: 1 }), null],
    ['concealed', peerWith(drawn), { named: true }], ['unglowing', peerWith(drawn, [{ ...SHOCK, glow: undefined }]), null]]) {
    forge.frameStart();
    forge.frame('p1', entryAt(0.8), peer, eye, veil);
    assert.equal(forge.glowsDrawn().length, 0, why);
  }
  forge.frameStart();
  forge.frame('p2', { ...entryAt(0.8), archive: 210 }, peerWith(drawn), eye);
  assert.equal(forge.glowsDrawn().length, 0, 'a picture the forge did not draw');
  assert.equal(forge.poseOf('p2'), null);
  clearHeld();
});

test('FG6: a forge-drawn class sprite\'s points stand at its feet, on its picture as big as it is drawn; a peer not placed this frame has none', async () => {
  forgePointsTable('male', () => MALE);
  await new Promise((r) => setTimeout(r, 0));
  const grown = recordCanvas(LOOKS, 488, 0), r = recorder();
  r.drawnQuad = (key) => (key === '488_0#0' ? grown.quad : null);   // the texture's own, as the renderer keeps it
  const forge = createPeerForge(r), entry = entryAt(0.8);
  forge.frameStart();
  forge.frame('p1', entry, peerWith({ wd: 0 }), [5, 1.6, 0]);
  const got = forge.poseOf('p1');
  assert.equal(got.at, entry.batch.origin, 'at the sprite\'s feet, as they move');
  assert.deepEqual([got.src.w, got.src.h], grown.canvas, 'the record\'s forge canvas');
  assert.ok(grown.quad && grown.canvas[0] > 71, 'grown past Daggerfall\'s 71');
  assert.ok(Math.abs(got.src.mpp - 0.8 / 71) < 1e-9, 'a pixel as wide as the record\'s');
  forge.frameStart();
  assert.equal(forge.poseOf('p1'), null, 'not placed this frame: none');
  forge.frameStart();
  forge.frame('p1', entry, peerWith({ wd: 0 }), [5, 1.6, 0]);
  assert.ok(forge.poseOf('p1'), 'placed again');
});
