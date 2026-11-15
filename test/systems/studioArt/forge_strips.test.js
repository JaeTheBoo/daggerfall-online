// A layer strip that will not load once (a dropped fetch, a decode that failed) costs no frame for good: the strips keep
// no failure, and a frame that stacks a listed strip that would not load fails whole, so the texture door keeps none
// of it and builds it again when it is asked again - never a frame of gear on nobody kept for the session.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { forgeStripsOf, forgeLookEntries, composeFrame, composeGroup, layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { writePng, readPng } from '../../../tools/pngIO.mjs';

/** One body and a helm in an idle of one frame, cells 2 x 2. */
const TINY = {
  bodies: { male: { anims: { idle: { frames: 1, cell: [2, 2], root: [1, 1] } }, layers: { body: ['idle'], helm: ['idle'] } } },
  looks: { 488: { body: 'male', gear: ['helm'], weapon: 'none', records: [{ anim: 'idle', view: 0, frames: 1, canvas: [2, 2], place: [1, 1] }], own: [] } },
};
const strip = (rgba) => {
  const width = 2, height = 2 * 5, data = new Uint8Array(width * height * 4);
  for (let i = 0; i < width * height; i++) data.set(rgba, i * 4);
  return { width, height, data };
};
const STRIPS = {
  [layerPath('male', 'body', 'idle')]: strip([10, 20, 30, 255]),
  [layerPath('male', 'body', 'idle', true)]: strip([117, 48, 0, 255]),   // far
  [layerPath('male', 'helm', 'idle')]: strip([200, 200, 200, 255]),
  [layerPath('male', 'helm', 'idle', true)]: strip([78, 32, 0, 255]),   // near: the helm over the body
};
const HELM = layerPath('male', 'helm', 'idle');

/** A served studio whose helm's bytes fail the first `drops` times they are asked; counts each ask by path. */
function served(drops = 1) {
  const asked = new Map();
  const bytes = async (/** @type {string} */ path) => {
    asked.set(path, (asked.get(path) ?? 0) + 1);
    if (path === HELM && asked.get(path) <= drops) throw new Error('the network dropped it');
    return STRIPS[path] ? writePng(STRIPS[path]) : null;
  };
  return { asked, io: { bytes, decode: async (/** @type {Uint8Array} */ b) => readPng(b) } };
}

test('FS1: a strip that would not load is asked again by the next frame that needs it; a strip never listed is asked of nobody', async () => {
  const { asked, io } = served();
  const strips = forgeStripsOf(Object.keys(STRIPS), io, TINY);
  await assert.rejects(strips.strip(HELM), /dropped/, 'the failure is the frame\'s to see');
  const helm = await strips.strip(HELM);
  assert.equal(helm.width, 2, 'asked again, and it loads');
  assert.equal(await strips.strip(HELM), helm, 'kept once it loaded');
  assert.equal(asked.get(HELM), 2);
  assert.equal(await strips.strip(layerPath('male', 'cape', 'idle')), null);
  assert.equal(asked.has(layerPath('male', 'cape', 'idle')), false, 'not listed: never fetched');
});

test('FS2: a frame that stacks a listed strip that would not load fails whole - never a frame drawn without it; a strip not shipped is left out as before', async () => {
  const look = TINY.looks[488];
  const failing = async (/** @type {string} */ path) => {
    if (path === HELM) throw new Error('the network dropped it');
    return STRIPS[path] ?? null;
  };
  await assert.rejects(composeFrame(look, 'idle', 0, 0, [2, 2], [1, 1], failing, TINY), /dropped/);
  const missing = async (/** @type {string} */ path) => (path === HELM ? null : STRIPS[path] ?? null);
  const bare = await composeFrame(look, 'idle', 0, 0, [2, 2], [1, 1], missing, TINY);
  const whole = await composeFrame(look, 'idle', 0, 0, [2, 2], [1, 1], async (/** @type {string} */ path) => STRIPS[path] ?? null, TINY);
  assert.ok(bare.data[3] && whole.data[3], 'both drawn');
  assert.notDeepEqual([...bare.data], [...whole.data], 'composed without the strip it was never handed');
});

test('FS3: a frame composed with its archive hands its failure over, and is composed again on its own when asked again', async () => {
  const group = composeGroup();
  let tries = 0;
  const build = group.add('idle', async () => {
    tries++;
    if (tries === 1) throw new Error('the network dropped it');
    return { width: 1 };
  });
  const other = group.add('idle', async () => ({ width: 2 }));
  await assert.rejects(build(), /dropped/, 'the door keeps nothing of it');
  assert.deepEqual(await other(), { width: 2 }, 'its neighbours are whole');
  assert.deepEqual(await build(), { width: 1 }, 'asked again: composed again');
  assert.equal(tries, 2);
});

test('FS4: through the texture door\'s entries - a class look\'s frame whose helm dropped is no frame, and the next ask draws it whole with the helm', async () => {
  const { io } = served();
  const [entry] = forgeLookEntries(Object.keys(STRIPS), io, TINY);
  assert.equal(entry.archive, 488);
  await assert.rejects(entry.build(), /dropped/, 'not kept as whole');
  const pic = await entry.build();
  assert.ok(pic?.data, 'built again');
  const at = (1 * 2 + 1) * 4;   // a pixel inside the cell
  assert.ok(pic.data[at] > 100, 'the helm drawn over the body');
});
