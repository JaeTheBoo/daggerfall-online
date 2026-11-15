// A cast's light, one set of colours an element in either view (src/combat/castLight.js): the first-person hands'
// light is drawn on its element's ramp (tools/sprite-forge/specs/CAST-elements.json), and the third-person pictures
// of a cast - the worn-armour body's burst and the forge dress's spark - take their colours off the same ramp.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { readPng } from '../../tools/pngIO.mjs';
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { castLightRamp, castLightRgb } from '../../src/combat/castLight.js';
import { CAST_LIGHTS, CAST_RECORDS, castFrameFile } from '../../src/combat/castForge.js';
import { ELEMENT_TYPES } from '../../src/combat/fpsSpellCasting.js';
import { SPELL_COLOURS, BURST_SHARES } from '../../src/player/eyeOfTheBeholder/layeredSpell.js';
import { dressedSprite, decodeDressedSprite, dyeCastLight } from '../../src/player/eyeOfTheBeholder/eotbDressed.js';
import { createDressState } from '../../src/player/eyeOfTheBeholder/eotbDressState.js';
import { spriteFor } from '../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { keepHeld, heldKept, clearHeld } from '../../src/systems/studioArt/forgeHeld.js';
import { composeFrame, buildKeptHeld, layerPath, forgeLayerPaths, SPARK_LAYER } from '../../src/systems/studioArt/forgeLayers.js';
import { dressedArchive, _resetDressed } from '../../src/systems/studioArt/forgeDressed.js';
import { personDressLook } from '../../src/systems/studioArt/forgePersonLook.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';

const root = new URL('../../', import.meta.url);
const ELEMENTS = Object.values(ELEMENT_TYPES);
const TABLE = JSON.parse(readFileSync(new URL('tools/sprite-forge/specs/CAST-elements.json', root), 'utf8'));

/** How far a colour lies from an element's ramp: its distance to the nearest point on the line through its colours. */
function offRamp(colour, element) {
  const ramp = /** @type {number[][]} */ (castLightRamp(element));
  let best = Infinity;
  for (let i = 0; i + 1 < ramp.length; i++) {
    const from = ramp[i], step = ramp[i + 1].map((v, k) => v - from[k]);
    const along = Math.max(0, Math.min(1, step.reduce((t, v, k) => t + v * (colour[k] - from[k]), 0) / (step.reduce((t, v) => t + v * v, 0) || 1)));
    best = Math.min(best, Math.hypot(...colour.map((v, k) => v - (from[k] + step[k] * along))));
  }
  return best;
}

test('CAST-LIGHT the ramp is the table the hands\' light is drawn from, element by element; no element, none', () => {
  for (const element of ELEMENTS) {
    const ramp = TABLE[CAST_LIGHTS[element]].rgb;
    assert.deepEqual(castLightRamp(element), ramp);
    assert.deepEqual(castLightRgb(element, 1), ramp.at(-1).map(Math.round), `${CAST_LIGHTS[element]}: its brightest`);
    assert.deepEqual(castLightRgb(element, 0), ramp[0].map(Math.round), `${CAST_LIGHTS[element]}: its dimmest`);
  }
  for (const none of [null, undefined, -1, 5, 1.5, NaN]) assert.equal(castLightRgb(none, 0.5), null, String(none));
});

test('CAST-LIGHT the first-person hands\' light lies on its own element\'s ramp, and not on another\'s', () => {
  for (const element of ELEMENTS) {
    const texels = new Map();   // each colour drawn, and how many texels draw it
    for (let record = 0; record < CAST_RECORDS.length; record++) {
      const pic = readPng(readFileSync(new URL(`public/${castFrameFile(record, CAST_LIGHTS[element])}`, root)));
      for (let i = 0; i < pic.width * pic.height; i++) {
        const colour = pic.data[i * 4 + 3] ? pic.data.subarray(i * 4, i * 4 + 3).join() : null;
        if (colour) texels.set(colour, (texels.get(colour) ?? 0) + 1);
      }
    }
    const all = [...texels.values()].reduce((t, n) => t + n, 0);
    const on = (/** @type {number} */ ramp) =>
      [...texels].reduce((t, [colour, n]) => t + (offRamp(colour.split(',').map(Number), ramp) <= 2 ? n : 0), 0) / all;
    // magic's stars take its archive's spark colours, off the ramp
    assert.ok(on(element) > 0.9, `${CAST_LIGHTS[element]}: ${on(element)} of its light on its ramp`);
    for (const other of ELEMENTS) if (other !== element) assert.ok(on(other) < 0.5, `${CAST_LIGHTS[element]} on ${CAST_LIGHTS[other]}'s ramp: ${on(other)}`);
  }
});

test('CAST-LIGHT the worn-armour body\'s burst wears the hands\' colours: each part its share of the ramp', () => {
  for (const element of ELEMENTS) {
    for (const [part, share] of Object.entries(BURST_SHARES)) {
      assert.deepEqual(SPELL_COLOURS[element][part], castLightRgb(element, share), `${CAST_LIGHTS[element]} ${part}`);
      assert.ok(offRamp(SPELL_COLOURS[element][part], element) <= 1, `${CAST_LIGHTS[element]} ${part}: on the ramp`);
    }
    assert.deepEqual(SPELL_COLOURS[element].core, castLightRgb(element, 1), 'the heart the light\'s brightest');
  }
});

/** A forge picture 3 x 2 (rows bottom first): a dim, a middling and a bright spark texel along the top row, the body's
 *  under them. */
const pictureOf = () => ({ width: 3, height: 2, colors: Uint8Array.from([
  40, 30, 20, 255, 40, 30, 20, 255, 40, 30, 20, 255,
  130, 110, 5, 255, 215, 205, 0, 255, 255, 246, 103, 255,
]) });
const SPARK = Uint8Array.from([1, 1, 1, 0, 0, 0]);   // top row first

test('CAST-LIGHT the forge dress\'s spark takes the element\'s light, share for share; the body and the door\'s picture are left as they are', async () => {
  clearHeld();
  try {
    const door = pictureOf(), was = door.colors.slice();
    keepHeld(70001, 3, 2, new Uint8Array(6), 3, 2, SPARK);
    const read = async () => door;
    for (const element of ELEMENTS) {
      const got = new Uint8Array((await decodeDressedSprite(`FD:70001:3:2:${element}`, /** @type {any} */ (read))).colors.buffer);
      const sparks = [12, 16, 20].map((byte) => [...got.subarray(byte, byte + 3)]);
      for (const colour of sparks) assert.ok(offRamp(colour, element) <= 1, `${CAST_LIGHTS[element]}: ${colour} on the ramp`);
      assert.deepEqual(sparks, [1 / 6, 3 / 6, 5 / 6].map((share) => castLightRgb(element, share)), `${CAST_LIGHTS[element]}: dim to bright`);
      assert.deepEqual([...got.subarray(0, 12)], [...was.subarray(0, 12)], 'the body under it untouched');
    }
    assert.deepEqual([...door.colors], [...was], 'the door\'s own picture is never dyed');
    const plain = new Uint8Array((await decodeDressedSprite('FD:70001:3:2', /** @type {any} */ (read))).colors.buffer);
    assert.deepEqual([...plain], [...was], 'no element named: Daggerfall\'s yellow');
    assert.equal(dyeCastLight(door, SPARK, 9), door.colors, 'no element: the bytes themselves');
  } finally {
    clearHeld();
  }
});

test('CAST-LIGHT a composed frame marks where its spark shows, and the door\'s build keeps it with the weapon', async () => {
  const looks = { bodies: { male: { anims: { cast: { frames: 1, cell: [3, 1], root: [1, 0] } },
    layers: { body: ['cast'], [SPARK_LAYER]: ['cast'] } } } };
  const depth = (/** @type {number} */ d) => [d >> 8, d & 255, 0, 255];
  const strip = (/** @type {(x: number) => number[]} */ fill) => {
    const data = new Uint8Array(3 * 5 * 4);
    for (let i = 0; i < 15; i++) data.set(fill(i % 3), i * 4);
    return { width: 3, height: 5, data };
  };
  const strips = {
    [layerPath('male', 'body', 'cast')]: strip(() => [10, 20, 30, 255]),
    [layerPath('male', 'body', 'cast', true)]: strip(() => depth(30000)),
    // the spark before the body at x 1, behind it at x 2
    [layerPath('male', SPARK_LAYER, 'cast')]: strip((x) => (x ? [255, 246, 103, 255] : [0, 0, 0, 0])),
    [layerPath('male', SPARK_LAYER, 'cast', true)]: strip((x) => (x === 1 ? depth(20000) : x === 2 ? depth(40000) : [0, 0, 0, 0])),
  };
  const look = { body: 'male', gear: [SPARK_LAYER], weapon: null };
  const pending = composeFrame(look, 'cast', 0, 0, [3, 1], [1, 0], async (path) => strips[path] ?? null, looks);
  clearHeld();
  try {
    const pic = await buildKeptHeld(70003, 0, 0, pending);
    assert.deepEqual([...pic.light], [0, 1, 0], 'the spark where it is nearest, never behind the body');
    assert.deepEqual([...heldKept(70003, 0, 0).light], [0, 1, 0]);
    const bare = await composeFrame({ body: 'male', gear: [], weapon: null }, 'cast', 0, 0, [3, 1], [1, 0], async (path) => strips[path] ?? null, looks);
    assert.equal(bare.light, undefined, 'no spark drawn: no light');
  } finally {
    clearHeld();
  }
});

test('CAST-LIGHT the dress names its cast\'s element on the cast\'s pictures alone, kept to the cast\'s end', () => {
  _resetDressed();
  try {
    const kit = Object.assign([], { [EQUIP_SLOTS.RightHand]: { templateIndex: 120, material: 0 } });
    const io = { strips: { listed: new Set(forgeLayerPaths(LOOKS)), strip: async () => null }, register: () => 0, looks: LOOKS };
    const archive = dressedArchive(personDressLook(488, kit), io);
    const at = (/** @type {string} */ table, /** @type {any} */ cast) => dressedSprite(table, 2, 1, 4, archive, 488, false, { sheathed: true, cast });
    for (const element of ELEMENTS) {
      assert.match(at('AttackSpell', element).key, new RegExp(`^FD:${archive + 1}:\\d+:\\d+:${element}$`));
      assert.match(at('AttackSpell', element).rec, new RegExp(`!${element}$`), 'its own texture an element');
    }
    assert.match(at('AttackSpell', null).key, /^FD:\d+:\d+:\d+$/, 'no element: Daggerfall\'s spark');
    assert.match(at('AttackSpell', 7).key, /^FD:\d+:\d+:\d+$/, 'nor one that is no element');
    assert.equal(at('Idle', 1).key, at('Idle', null).key, 'the idle has no spark');
    const look = { dressed: archive, dressedBase: 488, dressSheathed: true, dressCast: ELEMENT_TYPES.Cold };
    assert.match(spriteFor('AttackSpell', 0, 1, look).key, /:1$/, 'the flat field reaches the dress');
    const dress = createDressState(() => 0);
    dress.step({ castElement: ELEMENT_TYPES.Shock });
    dress.step({ castElement: null });
    assert.equal(dress.state({}).cast, ELEMENT_TYPES.Shock, 'the hands\' cast is done: the body\'s plays on in its colours');
  } finally {
    _resetDressed();
  }
});
