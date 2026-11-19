// The sprite forge's mage and staffs: Daggerfall's mage (TEXTURE.486, 485) is forged on the two bodies with a staff
// of its own, walking with it as a walking stick, sweeping it in two hands and casting with the other hand. Each
// metal's staff is a layer of its own, and a forged foe draws the staff it carries - its class archive composed with
// that staff, in an archive of its own beside the class archive's.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import {
  FORGE_STAFFS_ARCHIVE, FORGE_STAFFS_LAST, FORGE_STAFF_LAYERS, forgeStaffArchive, forgeStaffDye, forgeStaffLayerOf,
  isForgeStaffArchive,
} from '../../../src/systems/studioArt/forgeStaffs.js';
import { FORGE_BOWS_LAST, isForgeBowArchive } from '../../../src/systems/studioArt/forgeBows.js';
import { forgeLookEntries, layerPath, layersOf } from '../../../src/systems/studioArt/forgeLayers.js';
import { forgedWeaponArchive, wieldForgedWeapon } from '../../../src/characters/enemy/foeWeapon.js';
import { WEAPONS, WEAPON_MATERIALS } from '../../../src/characters/weapons.js';
import { DYE_COLORS } from '../../../src/characters/dyes.js';
import { MATERIAL_NAMES } from '../../../src/systems/item/itemInfo.js';
import { PSEUDO_ARCHIVES } from '../../../src/world/eliteGates/pseudoArchives.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const STAFF_ANIMS = ['walk_staff', 'attack_staff', 'hurt_staff', 'idle_staff', 'spell'];
const arm = (templateIndex, metal) => ({ templateIndex, material: WEAPON_MATERIALS[metal] });

test('FS1: a staff names its layer by its metal, and each class archive drawn with each staff has an archive of its own, past the bows\'', () => {
  assert.equal(forgeStaffLayerOf(arm(WEAPONS.Staff, 'Ebony')), 'staff_ebony');
  assert.equal(forgeStaffLayerOf(arm(WEAPONS.Staff, 'Iron')), 'staff_iron');
  assert.equal(forgeStaffLayerOf(arm(WEAPONS.Long_Bow, 'Iron')), null, 'a bow is no staff');
  assert.equal(forgeStaffLayerOf(null), null);
  assert.deepEqual(FORGE_STAFF_LAYERS, MATERIAL_NAMES.map((m) => `staff_${m.toLowerCase()}`), 'a staff of each weapon material, in its order');
  assert.equal(FORGE_STAFFS_ARCHIVE, FORGE_BOWS_LAST + 1);
  assert.equal(forgeStaffArchive(486, 'staff_iron'), FORGE_STAFFS_ARCHIVE + 486);
  assert.equal(forgeStaffArchive(485, 'staff_daedric'), FORGE_STAFFS_ARCHIVE + 9 * 512 + 485);
  assert.equal(forgeStaffArchive(486, 'staff'), null, 'the class staff is the class archive');
  assert.equal(forgeStaffArchive(0, 'staff_iron'), null);
  assert.equal(forgeStaffArchive(512, 'staff_iron'), null);
  const all = FORGE_STAFF_LAYERS.flatMap((layer) => Array.from({ length: 511 }, (_, a) => forgeStaffArchive(a + 1, layer)));
  assert.equal(new Set(all).size, all.length, 'no two meet');
  assert.ok(all.every(isForgeStaffArchive) && !all.some(isForgeBowArchive), 'all in the range, none a bow\'s');
  assert.equal(Math.max(...all), FORGE_STAFFS_LAST);
  const row = PSEUDO_ARCHIVES.find((p) => p.name === 'FORGE_STAFFS_ARCHIVE');
  assert.deepEqual([row?.from, row?.to], [FORGE_STAFFS_ARCHIVE, FORGE_STAFFS_LAST], 'registered over the whole range');
  assert.equal(forgeStaffDye('staff_daedric'), DYE_COLORS.Daedric);
  assert.equal(forgeStaffDye('staff_steel'), DYE_COLORS.Steel, 'steel grey too, on its own ramp');
  assert.equal(forgeStaffDye('staff'), null);
  assert.equal(forgedWeaponArchive(486, arm(WEAPONS.Staff, 'Ebony')), forgeStaffArchive(486, 'staff_ebony'));
  assert.equal(forgedWeaponArchive(486, arm(WEAPONS.Dagger, 'Ebony')), null, 'a dagger is drawn as the class staff');
});

test('FS2: a look stacks the staff it names where its body draws it, else the class staff', () => {
  const index = { bodies: { male: { anims: {}, layers: { body: ['walk_staff', 'bow'], staff: ['walk_staff'], staff_iron: ['walk_staff'] } } } };
  const look = { body: 'male', gear: [], weapon: 'staff' };
  assert.deepEqual(layersOf({ ...look, staff: 'staff_iron' }, 'walk_staff', index), ['body', 'staff_iron']);
  assert.deepEqual(layersOf({ ...look, staff: 'staff_ebony' }, 'walk_staff', index), ['body', 'staff'], 'a staff the body has none of');
  assert.deepEqual(layersOf(look, 'walk_staff', index), ['body', 'staff']);
});

test('FS3: the mage is forged on both bodies: its staff animations, its robes, the class staff and each metal\'s, the spark in the spell', () => {
  for (const [num, body] of [['486', 'male'], ['485', 'female']]) {
    const look = LOOKS.looks[num];
    assert.equal(look.body, body);
    assert.equal(look.weapon, 'staff');
    assert.deepEqual([...new Set(look.records.map((r) => r.anim))], STAFF_ANIMS, `${num}: Daggerfall's records, played with the staff`);
    assert.equal(look.records.length, 25);
    assert.ok(look.gear.includes('spark'), 'the spell\'s light');
    for (const layer of Object.keys(look.dyes ?? {})) assert.ok(LOOKS.dye.includes(layer) && look.gear.includes(layer), `${num} dyes ${layer}`);
    for (const layer of Object.keys(look.shade ?? {})) assert.ok(look.dyes?.[layer] != null, `${num} shades ${layer}, a dyed layer`);
    const drawn = LOOKS.bodies[body].layers;
    assert.deepEqual([...drawn.spark].sort(), ['cast', 'castwalk', 'spell'], 'the spark in the spell and the player\'s cast, standing and on the move, alone');
    for (const layer of ['staff', ...FORGE_STAFF_LAYERS]) {
      for (const anim of STAFF_ANIMS) assert.ok(drawn[layer]?.includes(anim), `${body} ${layer} ${anim}`);
      assert.ok(!drawn[layer].includes('walk') && !drawn[layer].includes('bow'), `${layer} only where a staff is held`);
    }
    for (const layer of FORGE_STAFF_LAYERS) assert.ok(LOOKS.dye.includes(layer) && LOOKS.metal.includes(layer), `${layer} dyed as metal`);
    for (const anim of new Set(look.records.map((r) => r.anim))) {
      for (const layer of layersOf(look, anim)) {
        for (const depth of [false, true]) assert.ok(existsSync(join(root, 'public/art/studio', layerPath(body, layer, anim, depth))), `${body} ${layer}_${anim}`);
      }
    }
  }
  const spell = LOOKS.looks['485'].records.filter((r) => r.anim === 'spell');
  assert.ok(spell.every((r) => r.frames === 5 && r.keys.join() === '0,1,2,3,3'), 'her five-frame spell holds its last pose');
  assert.ok(LOOKS.looks['486'].records.filter((r) => r.anim === 'spell').every((r) => r.frames === 4 && !r.keys));
});

/** An index of the test's own: one body, a body layer, the class staff and one metal's, one record of one frame. */
const TINY = {
  bodies: { male: { anims: { walk_staff: { frames: 1, cell: [2, 1], root: [0, 0] } },
    layers: { body: ['walk_staff'], staff: ['walk_staff'], staff_ebony: ['walk_staff'] } } },
  looks: { 486: { body: 'male', gear: [], weapon: 'staff', records: [{ anim: 'walk_staff', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] }], own: [] },
    482: { body: 'male', gear: [], weapon: 'sword', records: [{ anim: 'walk_staff', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] }], own: [] } },
};
const strip = (rgb) => ({ width: 2, height: 5, data: Uint8Array.from({ length: 40 }, (_, i) => [rgb[0], rgb[1], rgb[2], 255][i % 4]) });
const depthStrip = (d) => ({ width: 2, height: 5, data: Uint8Array.from({ length: 40 }, (_, i) => [d >> 8, d & 255, 0, 255][i % 4]) });
const STRIPS = {   // the body far, each staff nearer
  [layerPath('male', 'body', 'walk_staff')]: strip([10, 10, 10]), [layerPath('male', 'body', 'walk_staff', true)]: depthStrip(30000),
  [layerPath('male', 'staff', 'walk_staff')]: strip([90, 60, 30]), [layerPath('male', 'staff', 'walk_staff', true)]: depthStrip(100),
  [layerPath('male', 'staff_ebony', 'walk_staff')]: strip([1, 2, 3]), [layerPath('male', 'staff_ebony', 'walk_staff', true)]: depthStrip(100),
};

test('FS4: a look that carries a staff is composed again with each staff the listing holds, whole, in that staff\'s archive', async () => {
  const io = { bytes: async (p) => p, decode: async (p) => STRIPS[p] };
  const entries = forgeLookEntries(Object.keys(STRIPS), io, TINY);
  const ebony = forgeStaffArchive(486, 'staff_ebony');
  assert.deepEqual(entries.map((e) => e.archive).sort((a, b) => a - b), [482, 486, ebony], 'no staff for a look that carries none');
  const held = entries.find((e) => e.archive === ebony);
  assert.equal(held.standIn, true, 'no TEXTURE file: its pictures are the archive');
  const [cls, own] = await Promise.all([entries.find((e) => e.archive === 486).build(), held.build()]);
  assert.deepEqual([...cls.data.subarray(0, 3)], [90, 60, 30], 'the class staff in the class archive');
  assert.deepEqual([...own.data.subarray(0, 3)], [1, 2, 3], 'the ebony staff in its own');
  assert.ok(own.scale, 'its records stand as big as the class records');
});

test('FS5: a mage\'s billboard draws its class archive with the staff it carries once that archive has loaded', async () => {
  const ebony = { weapon: arm(WEAPONS.Staff, 'Ebony') };
  const want = forgeStaffArchive(486, 'staff_ebony');
  const loads = [];
  const batch = { archive: 486 };
  assert.equal(wieldForgedWeapon(batch, ebony, async (a) => { loads.push(a); return {}; }, (a) => a === want), batch);
  assert.equal(batch.archive, 486, 'the class archive until the staff\'s has loaded');
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual([batch.archive, loads], [want, [want]]);
  const dagger = { archive: 486 };
  wieldForgedWeapon(dagger, { weapon: arm(WEAPONS.Dagger, 'Ebony') }, async () => ({}), () => true);
  await new Promise((r) => setTimeout(r, 0));
  assert.equal(dagger.archive, 486, 'a mage with a dagger keeps the class staff');
});
