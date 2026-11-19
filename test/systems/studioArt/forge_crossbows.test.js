// The sprite forge's crossbows: each metal's crossbow, the owner's model, is a layer of the forge's own, held in the
// bow's frames on both bodies in its own colours, and a forged foe draws the crossbow it carries - its class archive
// composed with that crossbow, in an archive of its own beside the class archive's.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import {
  FORGE_CROSSBOWS_ARCHIVE, FORGE_CROSSBOWS_LAST, FORGE_CROSSBOW_LAYERS, forgeCrossbowArchive, forgeCrossbowDye,
  forgeCrossbowLayerOf, isForgeCrossbowArchive,
} from '../../../src/systems/studioArt/forgeCrossbows.js';
import { FORGE_BOW_LAYERS, forgeBowArchive, isForgeBowArchive } from '../../../src/systems/studioArt/forgeBows.js';
import { FORGE_STAFF_LAYERS, forgeStaffArchive, isForgeStaffArchive } from '../../../src/systems/studioArt/forgeStaffs.js';
import { forgeLookEntries, layerPath, layersOf, AT_REST } from '../../../src/systems/studioArt/forgeLayers.js';
import { forgedWeaponArchive, wieldForgedWeapon } from '../../../src/characters/enemy/foeWeapon.js';
import { onTheMove } from '../../../src/systems/studioArt/forgeOnTheMove.js';
import { PSEUDO_ARCHIVES } from '../../../src/world/eliteGates/pseudoArchives.js';
import { createCrossbow } from '../../../src/systems/crossbow.js';
import { WEAPONS } from '../../../src/characters/weapons.js';
import { CROSSBOW_RUN } from '../../../src/systems/studioArt/forgeGuns.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const METALS = ['iron', 'steel', 'silver', 'elven', 'dwarven', 'mithril'];

test('FX1: a crossbow names its layer by its metal, and each class archive drawn with each crossbow has an archive of its own, clear of every other block', () => {
  assert.deepEqual(FORGE_CROSSBOW_LAYERS, METALS.map((m) => `crossbow_${m}`), 'the owner\'s six, in their order');
  for (const [i, m] of METALS.entries()) assert.equal(forgeCrossbowLayerOf(createCrossbow({ material: i })), `crossbow_${m}`);
  assert.equal(forgeCrossbowLayerOf(createCrossbow({ material: 9 })), 'crossbow_mithril', 'past its six, its finest');
  assert.equal(forgeCrossbowLayerOf({ templateIndex: 120, material: 0 }), null, 'a sword is no crossbow');
  assert.equal(forgeCrossbowLayerOf(null), null);
  assert.equal(forgeCrossbowArchive(482, 'crossbow_iron'), FORGE_CROSSBOWS_ARCHIVE + 482);
  assert.equal(forgeCrossbowArchive(481, 'crossbow_mithril'), FORGE_CROSSBOWS_ARCHIVE + 5 * 512 + 481);
  assert.equal(forgeCrossbowArchive(482, 'bow'), null);
  assert.equal(forgeCrossbowArchive(0, 'crossbow_iron'), null);
  assert.equal(forgeCrossbowArchive(512, 'crossbow_iron'), null);
  const all = FORGE_CROSSBOW_LAYERS.flatMap((layer) => Array.from({ length: 511 }, (_, a) => forgeCrossbowArchive(a + 1, layer)));
  assert.equal(new Set(all).size, all.length, 'no two meet');
  assert.ok(all.every(isForgeCrossbowArchive) && Math.max(...all) === FORGE_CROSSBOWS_LAST);
  assert.ok(!all.some((a) => isForgeBowArchive(a) || isForgeStaffArchive(a)), 'none a bow\'s or a staff\'s');
  const row = PSEUDO_ARCHIVES.find((r) => r.from === FORGE_CROSSBOWS_ARCHIVE);
  assert.ok(row && row.to === FORGE_CROSSBOWS_LAST && row.name === 'FORGE_CROSSBOWS_ARCHIVE', 'registered at its own value');
  for (const other of PSEUDO_ARCHIVES.filter((r) => r !== row)) {
    assert.ok(other.to < FORGE_CROSSBOWS_ARCHIVE || other.from > FORGE_CROSSBOWS_LAST, `clear of ${other.name}`);
  }
  assert.equal(forgeCrossbowDye('crossbow_dwarven'), null, 'its colours are its own');
});

test('FX2: a foe carrying a crossbow draws its class archive with it; a bow or a staff keeps its own', () => {
  assert.equal(forgedWeaponArchive(482, createCrossbow({ material: 4 })), forgeCrossbowArchive(482, 'crossbow_dwarven'));
  assert.equal(forgedWeaponArchive(482, { templateIndex: WEAPONS.Short_Bow, material: 7 }), forgeBowArchive(482, FORGE_BOW_LAYERS[17]));
  assert.equal(forgedWeaponArchive(486, { templateIndex: WEAPONS.Staff, material: 0 }), forgeStaffArchive(486, FORGE_STAFF_LAYERS[0]));
  assert.equal(forgedWeaponArchive(482, { templateIndex: WEAPONS.Dagger, material: 0 }), null, 'a dagger is drawn as the class weapon');
});

test('FX3: both bodies hold every crossbow in the bow\'s frames, shot walking, at rest, let fall in the death and the fall and carried at a sprint, undyed, its strips in the studio', () => {
  // the two grown bodies: a child draws only the poses the placed children take, and holds no bow (layers.py `anims_of`)
  const moves = ['bow', ...new Set(Object.values(AT_REST)), 'death', 'fallen', CROSSBOW_RUN, onTheMove('bow')].sort();
  for (const [name, body] of Object.entries(LOOKS.bodies).filter(([n]) => n === 'male' || n === 'female')) {
    for (const layer of FORGE_CROSSBOW_LAYERS) {
      assert.deepEqual([...(body.layers[layer] ?? [])].sort(), moves, `${name} ${layer}`);
      for (const anim of moves) {
        for (const depth of [false, true]) assert.ok(existsSync(join(root, 'public/art/studio', layerPath(name, layer, anim, depth))), `${name} ${layer} ${anim}`);
      }
    }
  }
  for (const layer of FORGE_CROSSBOW_LAYERS) assert.ok(!LOOKS.dye?.includes(layer) && !LOOKS.metal?.includes(layer), `${layer} keeps its colours`);
});

/** An index of the test's own: one body, the class bow and two crossbows in the bow's frames, one record of one frame. */
const TINY = {
  bodies: { male: { anims: { bow: { frames: 1, cell: [2, 1], root: [0, 0] } },
    layers: { body: ['bow'], bow: ['bow'], sword: ['idle'], crossbow_iron: ['bow'], crossbow_dwarven: ['bow'] } } },
  looks: { 482: { body: 'male', gear: [], weapon: 'sword', records: [{ anim: 'bow', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] }], own: [] } },
};
const strip = (rgb) => ({ width: 2, height: 5, data: Uint8Array.from({ length: 40 }, (_, i) => [rgb[0], rgb[1], rgb[2], 255][i % 4]) });
const depthStrip = (d) => ({ width: 2, height: 5, data: Uint8Array.from({ length: 40 }, (_, i) => [d >> 8, d & 255, 0, 255][i % 4]) });
const STRIPS = {
  [layerPath('male', 'body', 'bow')]: strip([10, 10, 10]), [layerPath('male', 'body', 'bow', true)]: depthStrip(30000),
  [layerPath('male', 'bow', 'bow')]: strip([90, 60, 30]), [layerPath('male', 'bow', 'bow', true)]: depthStrip(100),
  [layerPath('male', 'crossbow_dwarven', 'bow')]: strip([200, 150, 40]), [layerPath('male', 'crossbow_dwarven', 'bow', true)]: depthStrip(100),
};

test('FX4: a look that draws a bow is composed again with each crossbow the listing holds, in that crossbow\'s archive, its own colours', async () => {
  assert.deepEqual(layersOf({ ...TINY.looks[482], bow: 'crossbow_iron' }, 'bow', TINY), ['body', 'crossbow_iron']);
  assert.deepEqual(layersOf({ ...TINY.looks[482], bow: 'crossbow_iron' }, 'idle', TINY), ['sword'], 'no crossbow out of the bow\'s frames');
  const io = { bytes: async (p) => p, decode: async (p) => STRIPS[p] };
  const entries = forgeLookEntries(Object.keys(STRIPS), io, TINY);
  const dwarven = forgeCrossbowArchive(482, 'crossbow_dwarven');
  assert.deepEqual(entries.map((e) => e.archive), [482, dwarven], 'the class archive and the one crossbow listed');
  const held = entries.find((e) => e.archive === dwarven);
  assert.equal(held.standIn, true);
  const own = await held.build();
  assert.ok(own.scale, 'its records stand as big as the class records');
  const [r, g, b] = own.data.subarray(0, 3);
  assert.ok(r > g && g > b && r > 120, `the dwarven crossbow's own brass, undyed (${r}, ${g}, ${b})`);
});

test('FX5: a foe\'s billboard draws its class archive with the crossbow it carries once that archive has loaded', async () => {
  const want = forgeCrossbowArchive(482, 'crossbow_elven');
  const batch = { archive: 482 };
  wieldForgedWeapon(batch, { weapon: createCrossbow({ material: 3 }) }, async () => ({}), (a) => a === want);
  assert.equal(batch.archive, 482);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(batch.archive, want);
});
