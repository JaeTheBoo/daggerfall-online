// The bard's instruments played on a forged class body (tools/sprite-forge/playing.py `PLAY`), in an archive of its own
// beside the class archive's, and another player with an instrument up drawn holding it.
//
//   - the number: a registered block past TEXTURE.511; a record an instrument's view, its mirror as the classic tables
//   - the stack: a playing animation holds the instrument, never the weapon; a look plays only fully dressed
//   - the archive: each instrument a look plays whole, composed in five views of its frames
//   - the looks: the forge's five fully drawn looks play all four; the mages' robes are not drawn playing yet
//   - the peer: standing still with an instrument up, a forged class sprite plays it - a song strummed, a free note a
//     stroke, at rest the first frame - and a walk, a seat or a class the forge has not drawn is drawn as before
//
// The pictures the tests make are their own: no game data.
import '../../modsOff.js';
import '../../chargenDom.mjs';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import {
  FORGE_PLAYING_ARCHIVE, FORGE_PLAYING_LAST, PLAYING_VIEWS, forgePlayingArchive, forgePlayingView, isForgePlayingArchive,
  playingAnim, playingLayerOf, lookPlays, hasForgePlaying,
} from '../../../src/systems/studioArt/forgePlaying.js';
import { forgeLookEntries, layerPath, layersOf } from '../../../src/systems/studioArt/forgeLayers.js';
import { forgeMoveView, FORGE_MOVES } from '../../../src/systems/studioArt/forgeMoves.js';
import { pseudoArchiveOwner } from '../../../src/world/eliteGates/pseudoArchives.js';
import { INSTRUMENT_KINDS } from '../../../src/systems/instruments/instrumentIds.js';
import { createPeerPlaying, playingFrame, PEER_STRUM_FPS, PLAYING_FRAMES } from '../../../src/net/peer/peerPlaying.js';
import { PeerMusic } from '../../../src/net/peer/peerMusic.js';
import { RemotePlayers } from '../../../src/net/remotePlayers.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const STEP = 1000 / PEER_STRUM_FPS;

test('FP1: each class archive has a playing archive at 60416 plus its number, registered; a record an instrument\'s view, mirrored as the classic tables', () => {
  assert.equal(forgePlayingArchive(482), FORGE_PLAYING_ARCHIVE + 482);
  assert.equal(forgePlayingArchive(0), null);
  assert.equal(forgePlayingArchive(512), null);
  const all = Array.from({ length: 511 }, (_, a) => forgePlayingArchive(a + 1));
  assert.ok(all.every(isForgePlayingArchive) && Math.max(...all) === FORGE_PLAYING_LAST);
  assert.ok(!isForgePlayingArchive(482) && !isForgePlayingArchive(FORGE_PLAYING_LAST + 1));
  assert.deepEqual([pseudoArchiveOwner(FORGE_PLAYING_ARCHIVE + 482)?.name, pseudoArchiveOwner(FORGE_PLAYING_LAST)?.owner],
    ['FORGE_PLAYING_ARCHIVE', 'systems/studioArt/forgePlaying.js'], 'registered, every number of it');
  assert.deepEqual(forgePlayingView('lute', 0), { record: 0, flip: false });
  assert.deepEqual(forgePlayingView('tambourine', 4), { record: 3 * PLAYING_VIEWS + 4, flip: false }, 'the back');
  for (let o = 0; o < 8; o++) {
    const moved = forgeMoveView('parry', o);
    assert.deepEqual(forgePlayingView('flute', o), { record: PLAYING_VIEWS + moved.record - FORGE_MOVES.parry, flip: moved.flip }, `orientation ${o}: the moves' views`);
  }
  assert.equal(forgePlayingView('lyre', 0), null);
  assert.deepEqual(INSTRUMENT_KINDS.map(playingAnim), ['play_lute', 'play_flute', 'play_recorder', 'play_tambourine']);
  assert.deepEqual(INSTRUMENT_KINDS.map((k) => playingLayerOf(playingAnim(k))), INSTRUMENT_KINDS);
  assert.equal(playingLayerOf('walk'), null);
  assert.equal(playingLayerOf('play_lyre'), null);
});

/** An index of the test's own: one body, an instrument, a shirt drawn playing and a robe that is not. */
const TINY = {
  bodies: { male: { anims: { play_lute: { frames: 2, cell: [2, 1], root: [0, 0] }, idle: { frames: 1, cell: [2, 1], root: [0, 0] } },
    layers: { body: ['idle', 'play_lute'], lute: ['play_lute'], sword: ['idle'], shirt: ['idle', 'play_lute'], robe: ['idle'], spark: ['idle'] } } },
  looks: {
    482: { body: 'male', gear: ['shirt'], weapon: 'sword', records: [{ anim: 'idle', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] }], own: [] },
    486: { body: 'male', gear: ['robe'], weapon: 'sword', records: [{ anim: 'idle', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] }], own: [] },
    485: { body: 'male', gear: ['shirt', 'spark'], weapon: 'staff', records: [{ anim: 'idle', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] }], own: [] },
  },
};

test('FP2: a playing animation stacks the instrument, never the weapon; a look plays only where every piece it wears is drawn playing, the staff\'s spark aside', () => {
  assert.deepEqual(layersOf(TINY.looks[482], 'play_lute', TINY), ['body', 'shirt', 'lute']);
  assert.deepEqual(layersOf(TINY.looks[482], 'idle', TINY), ['body', 'shirt', 'sword'], 'the sword out of the playing');
  assert.equal(lookPlays(TINY.looks[482], 'play_lute', TINY), true);
  assert.equal(lookPlays(TINY.looks[486], 'play_lute', TINY), false, 'a robe not drawn playing: never half dressed');
  assert.equal(lookPlays(TINY.looks[485], 'play_lute', TINY), true, 'the spark goes with the staff');
  assert.equal(lookPlays(TINY.looks[482], 'play_flute', TINY), false, 'no flute drawn');
});

/** 5 views of one 2 x 1 cell, every texel `rgb`; its depth every texel `d` (nearer smaller). */
const strip = (rgb, frames = 2) => ({ width: 2 * frames, height: 5, data: Uint8Array.from({ length: 40 * frames }, (_, i) => [rgb[0], rgb[1], rgb[2], 255][i % 4]) });
const depthStrip = (d, frames = 2) => ({ width: 2 * frames, height: 5, data: Uint8Array.from({ length: 40 * frames }, (_, i) => [d >> 8, d & 255, 0, 255][i % 4]) });
const STRIPS = {
  [layerPath('male', 'body', 'idle')]: strip([10, 10, 10], 1), [layerPath('male', 'body', 'idle', true)]: depthStrip(30000, 1),
  [layerPath('male', 'shirt', 'idle')]: strip([20, 20, 20], 1), [layerPath('male', 'shirt', 'idle', true)]: depthStrip(20000, 1),
  [layerPath('male', 'sword', 'idle')]: strip([30, 30, 30], 1), [layerPath('male', 'sword', 'idle', true)]: depthStrip(100, 1),
  [layerPath('male', 'robe', 'idle')]: strip([40, 40, 40], 1), [layerPath('male', 'robe', 'idle', true)]: depthStrip(20000, 1),
  [layerPath('male', 'spark', 'idle')]: strip([50, 50, 50], 1), [layerPath('male', 'spark', 'idle', true)]: depthStrip(100, 1),
  [layerPath('male', 'body', 'play_lute')]: strip([10, 10, 10]), [layerPath('male', 'body', 'play_lute', true)]: depthStrip(30000),
  [layerPath('male', 'shirt', 'play_lute')]: strip([20, 20, 20]), [layerPath('male', 'shirt', 'play_lute', true)]: depthStrip(20000),
  [layerPath('male', 'lute', 'play_lute')]: strip([90, 60, 30]), [layerPath('male', 'lute', 'play_lute', true)]: depthStrip(100),
};

test('FP3: a look that plays an instrument whole is composed in its playing archive, five views of its frames, the instrument in its hands', async () => {
  const io = { bytes: async (p) => p, decode: async (p) => STRIPS[p] };
  const entries = forgeLookEntries(Object.keys(STRIPS), io, TINY);
  const playing = entries.filter((e) => isForgePlayingArchive(e.archive));
  assert.deepEqual([...new Set(playing.map((e) => e.archive))].sort(), [forgePlayingArchive(482), forgePlayingArchive(485)],
    'the robed look plays nothing');
  const mine = playing.filter((e) => e.archive === forgePlayingArchive(482));
  assert.deepEqual(mine.map((e) => `${e.record}#${e.frame}`), Array.from({ length: 5 }, (_, v) => [`${v}#0`, `${v}#1`]).flat(), 'the lute\'s five views, two frames each');
  assert.ok(mine.every((e) => e.standIn && e.studio), 'no TEXTURE file: its pictures are the archive');
  const pic = await mine[0].build();
  assert.deepEqual([...pic.data.subarray(0, 3)], [90, 60, 30], 'the lute over the shirt and the body');
  assert.ok(pic.scale, 'as big as the class records');
  const missing = forgeLookEntries(Object.keys(STRIPS).filter((p) => !p.includes('lute_play_lute')), io, TINY);
  assert.equal(missing.some((e) => isForgePlayingArchive(e.archive)), false, 'no instrument listed: no playing');
  assert.ok(missing.some((e) => e.archive === 482), 'the class archive as before');
});

test('FP4: a look plays every instrument where every layer it wears is drawn playing, their strips in the studio', () => {
  const plays = (num) => INSTRUMENT_KINDS.every((k) => lookPlays(LOOKS.looks[num], playingAnim(k), LOOKS));
  for (const [num, look] of Object.entries(LOOKS.looks)) {
    const drawn = LOOKS.bodies[look.body].layers;
    const all = INSTRUMENT_KINDS.every((k) => ['body', ...look.gear.filter((g) => g !== 'spark')]   // the spell's light, not played
      .every((layer) => drawn[layer]?.includes(playingAnim(k))));
    assert.equal(plays(num), all, `${num}: plays only drawn whole`);
    if (!all) continue;
    for (const kind of INSTRUMENT_KINDS) {
      for (const layer of layersOf(look, playingAnim(kind), LOOKS)) {
        for (const depth of [false, true]) assert.ok(existsSync(join(root, 'public/art/studio', layerPath(look.body, layer, playingAnim(kind), depth))), `${num} ${layer} ${kind}`);
      }
    }
  }
});

test('FP5: a peer\'s frame - a song strummed round, a free note one stroke through the frames, at rest the first', () => {
  assert.deepEqual(Array.from({ length: 6 }, (_, i) => playingFrame(true, -Infinity, i * STEP)), [0, 1, 2, 3, 0, 1]);
  assert.deepEqual(Array.from({ length: 6 }, (_, i) => playingFrame(false, 1000, 1000 + i * STEP)), [1, 2, 3, 0, 0, 0]);
  assert.equal(playingFrame(false, -Infinity, 5000), 0, 'no note struck');
  assert.equal(playingFrame(false, 2000, 1000), 0, 'a stroke to come');
  assert.equal(PLAYING_FRAMES, LOOKS.bodies.male.anims.play_lute.frames);
});

test('FP6: a peer\'s playing picture - its class\'s playing archive once it has loaded, the instrument it holds, by the view; nothing with none up or a class the forge has not drawn playing', async () => {
  const at = forgePlayingArchive(482);
  const loads = [];
  const tex = { archive: at };
  const playing = createPeerPlaying({ getTexture: async (a) => { loads.push(a); return tex; }, paints: () => [{ archive: at, record: forgePlayingView('flute', 0).record }] });
  assert.equal(playing.frameOf(482, {}, 0, -Infinity, 0), null, 'no instrument up');
  assert.equal(playing.frameOf(482, { ik: 1 }, 0, -Infinity, 0), null, 'the lute: not drawn for this class');
  assert.equal(playing.frameOf(476, { ik: 2 }, 0, -Infinity, 0), null, 'a class the forge has not drawn');
  assert.equal(playing.frameOf(482, { ik: 2 }, 0, -Infinity, 0), null, 'its archive loading: the class sprite stands');
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual(loads, [at], 'asked once');
  assert.deepEqual(playing.frameOf(482, { ik: 2 }, 6, -Infinity, 0), { archive: at, tex, record: forgePlayingView('flute', 6).record, frame: 0, flip: true });
  assert.equal(playing.frameOf(482, { ik: 2, ps: 3 }, 0, -Infinity, STEP).frame, 1, 'a song strummed');
  assert.equal(playing.frameOf(482, { ik: 2 }, 0, 0, STEP).frame, 2, 'a free note\'s stroke');
  assert.equal(hasForgePlaying(482, 'flute', [{ archive: at, record: PLAYING_VIEWS }]), true);
  assert.equal(hasForgePlaying(482, 'flute', [{ archive: 482, record: PLAYING_VIEWS }]), false);
});

test('FP7: a peer\'s free note is stamped when its count moves - never at first sight - whether heard or not', () => {
  let clock = 100;
  const music = new PeerMusic({ play: () => {}, now: () => 0, clock: () => clock });
  music.update('p', { ik: 1, in: 16 + 3 }, [0, 0, 0]);
  assert.equal(music.struckAt('p'), -Infinity, 'first sight');
  clock = 200;
  music.update('p', { ik: 1, in: 32 + 4 }, [0, 0, 0], false);
  assert.equal(music.struckAt('p'), 200, 'out of earshot, still seen');
  clock = 300;
  music.update('p', { ik: 1 }, [0, 0, 0]);
  assert.equal(music.struckAt('p'), 200, 'no note in the pose: no stroke');
  assert.equal(music.struckAt('q'), -Infinity);
});

test('FP8: a peer standing still with an instrument up is drawn from its class\'s playing archive; walking, seated or riding, its class sprite as before', async () => {
  const at = forgePlayingArchive(482);
  const renderer = { createBillboardBatch: (archive, record, size) => ({ archive, record, size }), destroyBillboardBatch() {}, textures: { has: () => false } };
  const uploads = [];
  const rp = new RemotePlayers({ renderer, deps: { fetchBytes: async () => null, palette: null, uploadRecordFrame: (a, r, f) => uploads.push(`${a}_${r}#${f}`) }, compose: async () => null });
  const tex = { archive: at, getSize: () => ({ width: 60, height: 80 }), getScale: () => ({ width: -70, height: -70 }) };
  rp._playing = createPeerPlaying({ getTexture: async () => tex, paints: () => [{ archive: at, record: 0 }] });
  const mobileUnit = { orientation: 0, update: () => ({ record: 1, frame: 2, flip: false }), heldPose: () => ({ record: 7, frame: 3, flip: false }), isPlayingOneShot: () => false };
  const bundle = { mobileUnit, archive: 482, tex: { archive: 482, getSize: () => ({ width: 40, height: 80 }), getScale: () => ({ width: 0, height: 0 }) } };
  const peer = { id: 'p1', shown: null };
  const frame = (o) => { peer.shown = { x: 2, y: 0, z: 3, yaw: 0, mv: 0, an: 0, ...o }; rp._shown = []; rp._syncMobilePeer(peer, bundle, (p) => [p.x, p.y, p.z], 0.016, [0, 1.6, 0]); return rp._batches.get('p1').batch; };
  assert.equal(frame({ ik: 1 }).archive, 482, 'the playing archive still loading');
  await new Promise((r) => setTimeout(r, 0));
  const b = frame({ ik: 1 });
  assert.deepEqual([b.archive, b.record], [at, '0#0'], 'the lute in its hands, at rest');
  assert.ok(uploads.includes(`${at}_0#0`));
  assert.deepEqual([frame({}).archive, frame({}).record], [482, '1#2'], 'lowered: the class sprite');
  assert.equal(frame({ ik: 1, mv: 1 }).archive, 482, 'walking');
  assert.equal(frame({ ik: 1 }).archive, at, 'stopped: playing again');
  assert.equal(frame({ ik: 1, st: 1 }).archive, 482, 'seated');
  assert.equal(frame({ ik: 1, rd: 1 }).archive, 482, 'riding');
});
