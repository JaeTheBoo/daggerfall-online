// The sprite forge's bows: each bow type in each metal is a layer of the forge's own, drawn in the bow's frames on both
// bodies, and a forged foe draws the bow it carries - its class archive composed with that bow, in an archive of its
// own beside the class archive's.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import {
  FORGE_BOWS_ARCHIVE, FORGE_BOWS_LAST, FORGE_BOW_LAYERS, forgeBowArchive, forgeBowDye, forgeBowLayerOf, isForgeBowArchive,
} from '../../../src/systems/studioArt/forgeBows.js';
import { forgeLookEntries, forgeLayerFile, heldLayerOf, layerPath, layersOf, AT_REST, BOW_HOLD, BOW_RUN, LAYER_DIR } from '../../../src/systems/studioArt/forgeLayers.js';
import { bodyMoveDrawn, bodyMovePlays } from '../../../src/systems/studioArt/forgeBodyMoves.js';
import { onTheMove } from '../../../src/systems/studioArt/forgeOnTheMove.js';
import { dressedLook } from '../../../src/systems/studioArt/forgeDressed.js';
import { recordAnims } from '../../../tools/forgeCanvas.mjs';
import { createCrossbow } from '../../../src/systems/crossbow.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { wieldForgedWeapon } from '../../../src/characters/enemy/foeWeapon.js';
import { WEAPONS, WEAPON_MATERIALS } from '../../../src/characters/weapons.js';
import { DYE_COLORS } from '../../../src/characters/dyes.js';
import { MATERIAL_NAMES } from '../../../src/systems/item/itemInfo.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const bow = (templateIndex, metal) => ({ templateIndex, material: WEAPON_MATERIALS[metal] });

test('FB1: a bow names its layer by its type and metal, and each class archive drawn with each bow has an archive of its own', () => {
  assert.equal(forgeBowLayerOf(bow(WEAPONS.Long_Bow, 'Daedric')), 'bow_long_daedric');
  assert.equal(forgeBowLayerOf(bow(WEAPONS.Short_Bow, 'Iron')), 'bow_short_iron');
  assert.equal(forgeBowLayerOf(bow(WEAPONS.Longsword, 'Iron')), null, 'a sword is no bow');
  assert.equal(forgeBowLayerOf(null), null);
  assert.deepEqual(FORGE_BOW_LAYERS, ['long', 'short'].flatMap((k) => MATERIAL_NAMES.map((m) => `bow_${k}_${m.toLowerCase()}`)),
    'a bow of each weapon material, in its order');
  assert.equal(forgeBowArchive(482, 'bow_long_iron'), FORGE_BOWS_ARCHIVE + 482);
  assert.equal(forgeBowArchive(482, 'bow_short_daedric'), FORGE_BOWS_ARCHIVE + 19 * 512 + 482);
  assert.equal(forgeBowArchive(482, 'bow'), null, 'the class bow is the class archive');
  assert.equal(forgeBowArchive(0, 'bow_long_iron'), null);
  assert.equal(forgeBowArchive(512, 'bow_long_iron'), null);
  const all = FORGE_BOW_LAYERS.flatMap((layer) => Array.from({ length: 511 }, (_, a) => forgeBowArchive(a + 1, layer)));
  assert.equal(new Set(all).size, all.length, 'no two meet');
  assert.ok(all.every(isForgeBowArchive), 'all in the range');
  assert.equal(Math.max(...all), FORGE_BOWS_LAST);
  assert.ok(!isForgeBowArchive(482) && !isForgeBowArchive(FORGE_BOWS_LAST + 1));
  assert.equal(forgeBowDye('bow_long_daedric'), DYE_COLORS.Daedric);
  assert.equal(forgeBowDye('bow_short_steel'), DYE_COLORS.Steel, 'steel grey too, on its own ramp');
  assert.equal(forgeBowDye('bow'), null);
});

test('FB2: a look stacks the bow it names in the bow\'s frames where its body draws it, else the class bow', () => {
  const index = { bodies: { male: { anims: {}, layers: { body: ['bow', 'idle'], bow: ['bow'], axe: ['idle'], bow_long_iron: ['bow'] } } } };
  const look = { body: 'male', gear: [], weapon: 'axe' };
  assert.deepEqual(layersOf({ ...look, bow: 'bow_long_iron' }, 'bow', index), ['body', 'bow_long_iron']);
  assert.deepEqual(layersOf({ ...look, bow: 'bow_short_iron' }, 'bow', index), ['body', 'bow'], 'a bow the body has none of');
  assert.deepEqual(layersOf(look, 'bow', index), ['body', 'bow']);
  assert.deepEqual(layersOf({ ...look, bow: 'bow_long_iron' }, 'idle', index), ['body', 'axe'], 'no bow out of its frames');
});

test('FB3: both bodies draw every bow in the bow\'s frames, shot walking, at rest, in its own holds, and let fall in the death and the fall, its metal grey for the weapon tables, its strips in the studio', () => {
  // the two grown bodies: a child draws only the poses the placed children take, and holds no bow (layers.py `anims_of`)
  const moves = ['bow', ...new Set([...Object.values(AT_REST), ...Object.values(BOW_HOLD), BOW_RUN]), 'death', 'fallen', onTheMove('bow')].sort();
  for (const [name, body] of Object.entries(LOOKS.bodies).filter(([n]) => n === 'male' || n === 'female')) {
    for (const layer of FORGE_BOW_LAYERS) {
      assert.deepEqual([...(body.layers[layer] ?? [])].sort(), moves, `${name} ${layer}`);
      for (const anim of moves) {
        for (const depth of [false, true]) assert.ok(existsSync(join(root, 'public/art/studio', layerPath(name, layer, anim, depth))), `${name} ${layer} ${anim}`);
      }
    }
  }
  for (const layer of FORGE_BOW_LAYERS) assert.ok(LOOKS.dye.includes(layer) && LOOKS.metal.includes(layer), `${layer} dyed as metal`);
  const archers = Object.entries(LOOKS.looks).filter(([, l]) => l.records.some((r) => r.anim === 'bow')).map(([n]) => n);
  // a bow where the archive's own records 20-24 are the bow (its classes cast none), or its 25-29 are
  assert.deepEqual(archers.sort(), ['475', '477', '478', '479', '480', '481', '482', '483', '484', '487', '488', '489', '490']);
  assert.match(LAYER_DIR, /^forge\/layers$/);
});

/** An index of the test's own: one body, a body layer and two bows in the bow's frames, one record of one frame. */
const TINY = {
  bodies: { male: { anims: { bow: { frames: 1, cell: [2, 1], root: [0, 0] } },
    layers: { body: ['bow'], bow: ['bow'], bow_long_iron: ['bow'], bow_short_daedric: ['bow'] } } },
  looks: { 482: { body: 'male', gear: [], weapon: 'sword', records: [{ anim: 'bow', view: 0, frames: 1, canvas: [2, 1], place: [0, 0] }], own: [] },
    399: { body: 'male', gear: [], weapon: 'axe', records: [], own: [] } },
};
/** 5 views of one 2 x 1 cell, every texel `rgb`; its depth every texel `d` (nearer smaller). */
const strip = (rgb) => ({ width: 2, height: 5, data: Uint8Array.from({ length: 40 }, (_, i) => [rgb[0], rgb[1], rgb[2], 255][i % 4]) });
const depthStrip = (d) => ({ width: 2, height: 5, data: Uint8Array.from({ length: 40 }, (_, i) => [d >> 8, d & 255, 0, 255][i % 4]) });
const STRIPS = {   // the body far, each bow nearer
  [layerPath('male', 'body', 'bow')]: strip([10, 10, 10]), [layerPath('male', 'body', 'bow', true)]: depthStrip(30000),
  [layerPath('male', 'bow', 'bow')]: strip([90, 60, 30]), [layerPath('male', 'bow', 'bow', true)]: depthStrip(100),
  [layerPath('male', 'bow_long_iron', 'bow')]: strip([1, 2, 3]), [layerPath('male', 'bow_long_iron', 'bow', true)]: depthStrip(100),
};

test('FB4: a look that draws a bow is composed again with each bow the listing holds, whole, in that bow\'s archive', async () => {
  const io = { bytes: async (p) => p, decode: async (p) => STRIPS[p] };
  const entries = forgeLookEntries(Object.keys(STRIPS), io, TINY);
  const iron = forgeBowArchive(482, 'bow_long_iron');
  assert.deepEqual(entries.map((e) => e.archive), [482, iron], 'the class archive and the one bow listed; no bow for a look without one');
  const held = entries.find((e) => e.archive === iron);
  assert.equal(held.standIn, true, 'no TEXTURE file: its pictures are the archive');
  const [cls, own] = await Promise.all([entries[0].build(), held.build()]);
  assert.deepEqual([...cls.data.subarray(0, 3)], [90, 60, 30], 'the class bow in the class archive');
  assert.deepEqual([...own.data.subarray(0, 3)], [1, 2, 3], 'the iron long bow in its own');
  assert.ok(own.scale, 'its records stand as big as the class records');
});

test('FB5: a foe\'s billboard draws its class archive with the bow it carries once that archive has loaded, never before, never another', async () => {
  const daedric = { weapon: bow(WEAPONS.Short_Bow, 'Daedric') };
  const want = forgeBowArchive(482, 'bow_short_daedric');
  const loads = [];
  const getTexture = async (a) => { loads.push(a); return {}; };
  const batch = { archive: 482 };
  assert.equal(wieldForgedWeapon(batch, daedric, getTexture, (a) => a === want), batch);
  assert.equal(batch.archive, 482, 'the class archive until the bow\'s has loaded');
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual([batch.archive, loads], [want, [want]]);
  const none = { archive: 482 };
  wieldForgedWeapon(none, daedric, getTexture, () => false);
  wieldForgedWeapon(none, { weapon: bow(WEAPONS.Longsword, 'Daedric') }, getTexture, () => true);
  const lone = { archive: 482 };   // its bow not composed, and nothing asked after it
  wieldForgedWeapon(lone, daedric, getTexture, () => false);
  const failed = { archive: 482 };
  wieldForgedWeapon(failed, daedric, async () => { throw new Error('no'); }, () => true);
  const moved = { archive: 482 };
  wieldForgedWeapon(moved, daedric, async () => ({}), () => true);
  moved.archive = 481;   // the billboard re-pointed meanwhile (a respawn)
  await new Promise((r) => setTimeout(r, 0));
  assert.deepEqual([none.archive, lone.archive, failed.archive, moved.archive], [482, 482, 482, 481]);
});

test('FB6: both scenes wrap a foe\'s billboard so, and draw its frames from the billboard\'s archive', () => {
  for (const file of ['src/scenes/dungeonContext.js', 'src/scenes/exteriorFoes.js']) {
    const src = readFileSync(join(root, file), 'utf8');
    assert.match(src, /wieldForgedWeapon\(setupFoeLook\(renderer\.createBillboardBatch\(archive, 0,[^\n]*, entity, getTexture\)/, file);
    assert.match(src, /renderer\.textures\.has\(`\$\{f\.batch\.archive\}_\$\{rkey\}`\)\) uploadRecordFrame\(f\.batch\.archive,/, file);
  }
});

/** An index of the test's own: the man in each animation a bow is carried in at rest, its twin and the class's. */
const REST = Object.values(AT_REST).filter((anim, at, all) => all.indexOf(anim) === at);
const restIndex = (/** @type {string[]} */ bowAnims) => {
  const anims = ['walk', 'idle', 'hurt', 'bow', 'attack_sword', 'death', 'parry', ...REST];
  return {
    bodies: { male: { anims: Object.fromEntries(anims.map((a) => [a, { frames: 1, cell: [4, 3], root: [2, 2] }])),
      layers: { body: anims, sword: ['walk', 'idle', 'hurt', 'attack_sword', 'death', 'parry'], bow_long_ebony: bowAnims,
        crossbow_steel: bowAnims, quiver: ['walk', 'idle', 'bow', 'walk_bow', 'idle_bow'], sheath_bow_long_ebony: ['walk', 'idle'] } } },
    looks: { 482: { body: 'male', gear: [], weapon: 'sword', own: [{ anim: 'death', view: 0, frames: 1 }, { anim: 'parry', view: 0, frames: 1 }],
      records: ['walk', 'idle', 'hurt', 'attack_sword', 'bow'].map((anim) => ({ anim, view: 0, frames: 1, canvas: [3, 3], place: [1, 2] })) } },
  };
};

test('FB7: a bow or a crossbow in hand is held at rest in the left fist: walk, idle, hurt and the own moves play their twins where the body draws it so, it falls with the body, the class weapon keeps its swing and the bow sheathed is not worn', () => {
  const index = restIndex(['bow', 'death', 'fallen', ...REST]);
  for (const right of [bow(130, 'Ebony'), createCrossbow({ material: 1 })]) {
    const held = right.templateIndex === 130 ? 'bow_long_ebony' : 'crossbow_steel';
    const look = dressedLook(482, Object.assign([], { [EQUIP_SLOTS.RightHand]: right }), { looks: index });
    assert.equal(look.bow, held);
    assert.deepEqual(look.records.map((/** @type {any} */ rec) => rec.anim), ['walk_bow', 'idle_bow', 'hurt_bow', 'attack_sword', 'bow']);
    assert.deepEqual(look.own.map((/** @type {any} */ rec) => rec.anim), ['death', 'parry_bow']);
    assert.ok(!look.gear.some((/** @type {string} */ layer) => layer.startsWith('sheath_bow_')), 'no bow sheathed while one is in hand');
    for (const anim of [...REST, 'death', 'bow']) assert.equal(heldLayerOf(look, anim, index), held, anim);
    assert.equal(heldLayerOf(look, 'attack_sword', index), 'sword', 'the class weapon\'s swing');
    assert.deepEqual(layersOf(look, 'walk_bow', index), ['body', ...(held.startsWith('bow') ? ['quiver'] : []), held], 'the quiver stays');
    assert.deepEqual(layersOf(look, 'hurt_bow', index), ['body', held]);
  }
  const unrest = dressedLook(482, Object.assign([], { [EQUIP_SLOTS.RightHand]: bow(130, 'Ebony') }), { looks: restIndex(['bow']) });
  assert.deepEqual(unrest.records.map((/** @type {any} */ rec) => rec.anim), ['walk', 'idle', 'hurt', 'attack_sword', 'bow'], 'a body with no bow at rest carries the class weapon as before');
  assert.equal(heldLayerOf({ ...index.looks[482], bow: 'bow_long_ebony' }, 'walk', index), 'sword', 'a class look keeps Daggerfall\'s sword between shots');
  assert.equal(forgeLayerFile('forge/layers/male/body_walk_bow.png', index)?.anim, 'walk_bow', 'a twin\'s strip, not the bow\'s');
  assert.deepEqual(recordAnims({ weapon: 'sword' }, { anim: 'walk' }), ['walk', 'walk_bow', 'bowwalk'], 'a record\'s canvas holds its twins');
});

test('FB8: a bow, not a crossbow, is held in both hands in its own hold, walk and sprint where its whole look is drawn there, else at rest', () => {
  const OWN = [...new Set(Object.values(BOW_HOLD))];
  const index = restIndex(['bow', 'death', 'fallen', ...REST, ...OWN, BOW_RUN]);
  const male = index.bodies.male;
  for (const anim of [...OWN, BOW_RUN, 'run']) male.anims[anim] = { frames: 1, cell: [4, 3], root: [2, 2] };
  male.layers.body = [...male.layers.body, ...OWN, BOW_RUN, 'run'];
  male.layers.crossbow_steel = ['bow', 'death', 'fallen', ...REST];
  male.layers.quiver = [...male.layers.quiver, ...OWN, BOW_RUN];
  const slots = (/** @type {any} */ right) => Object.assign([], { [EQUIP_SLOTS.RightHand]: right });
  const look = dressedLook(482, slots(bow(130, 'Ebony')), { looks: index });
  assert.deepEqual(look.records.map((/** @type {any} */ rec) => rec.anim), ['bowwalk', 'bowready', 'hurt_bow', 'attack_sword', 'bow']);
  for (const anim of [...OWN, BOW_RUN]) assert.equal(heldLayerOf(look, anim, index), 'bow_long_ebony', anim);
  assert.deepEqual(layersOf(look, 'bowwalk', index), ['body', 'quiver', 'bow_long_ebony'], 'the quiver stays');
  const crossbow = dressedLook(482, slots(createCrossbow({ material: 1 })), { looks: index });
  assert.deepEqual(crossbow.records.map((/** @type {any} */ rec) => rec.anim), ['walk_bow', 'idle_bow', 'hurt_bow', 'attack_sword', 'bow'], 'a crossbow keeps the bow at rest');
  // a layer of the look not yet drawn in the hold keeps the bow at rest, so no look is left half drawn
  male.layers.quiver = male.layers.quiver.filter((anim) => !OWN.includes(anim));
  const half = dressedLook(482, slots(bow(130, 'Ebony')), { looks: index });
  assert.deepEqual(half.records.map((/** @type {any} */ rec) => rec.anim), ['walk_bow', 'idle_bow', 'hurt_bow', 'attack_sword', 'bow']);
  // held, a bow's run is its own sprint; put away it is the run
  assert.equal(bodyMoveDrawn(look, 'run', false), BOW_RUN);
  assert.equal(bodyMoveDrawn(look, 'run', true), 'run');
  assert.equal(bodyMoveDrawn(crossbow, 'run', false), 'xbowrun');
  const listed = new Set(['body', 'quiver', 'bow_long_ebony'].flatMap((layer) => [layerPath('male', layer, BOW_RUN), layerPath('male', layer, BOW_RUN, true)]));
  assert.ok(bodyMovePlays(look, 'run', false, listed, index), 'a bow held plays its own sprint once drawn');
  assert.ok(!bodyMovePlays(look, 'run', false, new Set(), index), 'and not before its strips are listed');
});
