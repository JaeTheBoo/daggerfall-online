// A full block of the forge's archives gives its least wanted archive to the next look (forgeRecycle.js): a dressed
// look's a forgotten one first, then one no person and no foe holds; a placed person's the one least recently asked
// with no picture on the GPU. Everything keyed by the archive goes with the old look - its masks, its depth, its points,
// its pictures on the GPU - and the frames the old look had past the new one's answer nothing, so an old look never
// shows under a new one. With no GPU keeper set, a full block gives nothing away, as before.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { dressedArchive, dressedLookOf, forgetDressed, holdDressed, _resetDressed } from '../../../src/systems/studioArt/forgeDressed.js';
import { standingArchive, _resetStanding, STANDING_IDLE_MS } from '../../../src/systems/studioArt/forgeStanding.js';
import { DRESSED_ARCHIVE, DRESSED_KEPT } from '../../../src/systems/studioArt/forgeMoves.js';
import { FORGE_PEOPLE_ARCHIVE, FORGE_PEOPLE_LAST } from '../../../src/systems/studioArt/forgePeopleIds.js';
import { setForgeGpu, rendererForgeGpu, forgeRecycled, onForgeRecycled, _resetForgeRecycle } from '../../../src/systems/studioArt/forgeRecycle.js';
import { keepHeld, heldKept, clearHeld } from '../../../src/systems/studioArt/forgeHeld.js';
import { keepDepth, depthKept, clearDepth } from '../../../src/systems/studioArt/forgeDepth.js';
import { addVendorTextures, clearVendorTextures, vendorFrameCount, vendorRecordCount } from '../../../src/systems/textureReplacement.js';
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';

/** One body drawn in an idle, nothing else: every look of it is whole. */
const LOOKS = { bodies: { male: { anims: { idle: { frames: 3, cell: [2, 2], root: [1, 1] } }, layers: { body: ['idle'] } } },
  looks: { 488: { body: 'male', gear: [], weapon: null, records: [], own: [] } } };
const listed = new Set([layerPath('male', 'body', 'idle'), layerPath('male', 'body', 'idle', true)]);
const strips = { listed, strip: async () => null };
/** A dressed look of the test's own, told apart by `n`, with `frames` frames in each of `records` records. */
const dressedOf = (n, frames = 1, records = 1) => ({ base: 488, body: 'male', gear: [], dyes: { n }, weapon: null, person: true,
  records: Array.from({ length: records }, () => ({ anim: 'idle', view: 0, frames, canvas: [2, 2], place: [1, 1] })), own: [] });
/** A placed person's look of the test's own. */
const personOf = (n, frames = 1) => ({ body: 'male', race: 'breton', gear: [], dyes: { n }, weapon: null, anim: 'idle', frames, keys: null });
/** A GPU keeper that holds `shown` and records what it was told to let go. */
const gpu = (shown = new Set()) => ({ evicted: /** @type {number[]} */ ([]), shown: () => shown, evict(a) { this.evicted.push(a); } });

function reset() {
  _resetDressed(); _resetStanding(); _resetForgeRecycle(); clearHeld(); clearDepth(); clearVendorTextures();
}

test('FR1: a full block of dressed looks gives a forgotten archive first, else the least recently asked that nobody holds, with as many records; its masks, depth and pictures go, and the old look\'s extra frames answer nothing', () => {
  reset();
  try {
    const io = { strips, register: addVendorTextures, looks: LOOKS };
    for (let n = 0; n < DRESSED_KEPT; n++) assert.equal(dressedArchive(dressedOf(n, n === 7 ? 3 : 1), io), DRESSED_ARCHIVE + 2 * n);
    assert.equal(dressedArchive(dressedOf(-1), io), null, 'full, and no GPU keeper: nothing given away');
    const keeper = gpu();
    setForgeGpu(keeper);
    const first = DRESSED_ARCHIVE, seventh = DRESSED_ARCHIVE + 14, ninth = DRESSED_ARCHIVE + 18;
    assert.equal(dressedArchive(dressedOf(0), io), first, 'asked: the newest now');
    forgetDressed(seventh, () => 0);
    forgetDressed(ninth, () => 0);
    keepHeld(seventh, 0, 0, new Uint8Array(4), 2, 2);
    keepDepth(seventh, 0, 0, new Uint8Array(4), 2, 2);
    assert.equal(vendorFrameCount(seventh, 0), 3, 'the old look\'s three frames');
    const got = dressedArchive(dressedOf(-1), io);
    assert.equal(got, seventh, 'the forgotten one asked longest ago');
    assert.deepEqual(keeper.evicted, [seventh, seventh + 1], 'its records\' pictures and its own moves\' let go from the GPU');
    assert.equal(heldKept(seventh, 0, 0), null, 'its weapon masks');
    assert.equal(depthKept(seventh, 0, 0), null, 'its depth');
    assert.equal(dressedLookOf(seventh).dyes.n, -1, 'the new look');
    assert.equal(vendorFrameCount(seventh, 0), 1, 'the old look\'s frames past the new one\'s answer nothing');
    assert.equal(vendorRecordCount(seventh), 1);
    assert.equal(dressedArchive(dressedOf(7, 3), io), ninth, 'the old look asked again: another archive');
    holdDressed('a peer', [DRESSED_ARCHIVE + 2]);
    assert.equal(dressedArchive(dressedOf(-2), io), DRESSED_ARCHIVE + 4, 'none forgotten: the least recently asked nobody holds');
    assert.equal(dressedArchive(dressedOf(-3, 1, 2), io), null, 'no archive of its records\' count');
  } finally { reset(); }
});

test('FR2: a full block of placed people gives the archive least recently asked, not asked a while and with no picture on the GPU; the old look\'s extra frames answer nothing', () => {
  reset();
  try {
    const io = (now) => ({ strips, register: addVendorTextures, looks: LOOKS, now });
    const size = FORGE_PEOPLE_LAST - FORGE_PEOPLE_ARCHIVE + 1;
    for (let n = 0; n < size; n++) assert.equal(standingArchive(personOf(n, n === 2 ? 3 : 1), io(0)), FORGE_PEOPLE_ARCHIVE + n);
    assert.equal(vendorFrameCount(FORGE_PEOPLE_ARCHIVE + 2, 0), 3);
    const later = STANDING_IDLE_MS + 1;
    assert.equal(standingArchive(personOf(-1), io(later)), null, 'full, and no GPU keeper: nothing given away');
    const keeper = gpu(new Set([FORGE_PEOPLE_ARCHIVE + 1]));
    setForgeGpu(keeper);
    assert.equal(standingArchive(personOf(-1), io(1000)), null, 'every look asked a moment ago: none');
    assert.equal(standingArchive(personOf(0), io(later)), FORGE_PEOPLE_ARCHIVE, 'asked again: its own, the newest now');
    assert.equal(standingArchive(personOf(-1), io(later)), FORGE_PEOPLE_ARCHIVE + 2, 'the oldest on the GPU is passed over');
    assert.deepEqual(keeper.evicted, [FORGE_PEOPLE_ARCHIVE + 2]);
    assert.equal(vendorFrameCount(FORGE_PEOPLE_ARCHIVE + 2, 0), 1, 'the old look\'s three frames: one now');
    assert.equal(standingArchive(personOf(2, 3), io(later)), FORGE_PEOPLE_ARCHIVE + 3, 'the old look: another archive');
  } finally { reset(); }
});

test('FR3: the GPU keeper of the world\'s renderer - the forge archives it holds a picture of, and every picture and light map of one let go; a keeper that throws stops no other', () => {
  reset();
  const evicted = [];
  const renderer = {
    textures: new Map([['70004_3#1', 1], ['70004_0', 1], ['700040_1', 1], ['61003_0#0', 1], ['233_5', 1], ['img_hud', 1]]),
    emissionTextures: new Map([['70004_3#1', 1]]),
    evictTexture(key) { evicted.push(key); this.textures.delete(key); },
    evictEmissionTexture(key) { evicted.push(`e:${key}`); this.emissionTextures.delete(key); },
  };
  const keeper = rendererForgeGpu(renderer, FORGE_PEOPLE_ARCHIVE);
  assert.deepEqual([...keeper.shown()].sort(), [61003, 70004, 700040], 'past the first forge archive');
  keeper.evict(70004);
  assert.deepEqual(evicted, ['70004_3#1', '70004_0', 'e:70004_3#1'], 'its pictures alone, never another archive\'s that starts alike');
  const heard = [];
  const stop = onForgeRecycled(() => { throw new Error('a keeper that fails'); });
  const stop2 = onForgeRecycled((a) => heard.push(a));
  try {
    setForgeGpu(keeper);
    forgeRecycled(61003);
    assert.deepEqual(heard, [61003]);
    assert.equal(renderer.textures.has('61003_0#0'), false, 'the GPU let it go');
  } finally { stop(); stop2(); reset(); }
});

test('FR4: a peer drawn in a recycled archive glows round the new look\'s weapon, never the old look\'s mask it kept', async () => {
  reset();
  const { createPeerForge } = await import('../../../src/net/peer/peerForge.js');
  const { addForgeArchive } = await import('../../../src/systems/studioArt/forgePoints.js');
  const archive = DRESSED_ARCHIVE + 2 * 4090;
  addForgeArchive(archive, { base: 488, body: 'male', records: [], own: [] }, false);
  const renderer = { textures: new Map(), uploadTexture(a, rec, img) { this.textures.set(`${a}_${rec}`, img); } };
  const forge = createPeerForge(renderer);
  const SHOCK = { templateIndex: 120, group: 'Weapons', equipSlot: 19, material: 1, glow: 'shock3' };
  const peer = { id: 'p1', look: { gender: 'male', race: 'Breton', items: [SHOCK] }, ak: null, shown: { wd: 1, ga: 0 } };
  const entry = { archive, frameKeys: { record: 0, frame: 0, rkey: '0#0', textureKey: `${archive}_0#0` }, batch: { origin: [5, 0, 5], size: { w: 0.8, h: 1.8 } } };
  const drawn = () => { forge.frameStart(); forge.frame('p1', entry, peer, [5, 1.6, 0]); return forge.glowsDrawn()[0]; };
  try {
    keepHeld(archive, 0, 0, Uint8Array.from([1, 0, 0, 0]), 2, 2);
    assert.deepEqual([...drawn().art], [2, 2], 'the old look\'s weapon');
    forgeRecycled(archive);
    keepHeld(archive, 0, 0, Uint8Array.from([1, 0, 0, 0, 0, 0]), 3, 2);
    assert.deepEqual([...drawn().art], [3, 2], 'the new look\'s');
  } finally { forge.destroy(); reset(); }
});
