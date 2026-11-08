// A person drawn in what they wear: a class foe's forge sprite in its rolled armour, each piece its own metal, the
// clothes under it and its own weapon (forgeDressed.js), in an archive pair of its own, used once its look is whole.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { heldWeaponLayer, dressedLook, dressedWhole, dressedArchive, dressedKey, forgetDressed, _resetDressed } from '../../../src/systems/studioArt/forgeDressed.js';
import { layerPath } from '../../../src/systems/studioArt/forgeLayers.js';
import { metalDye } from '../../../src/systems/studioArt/forgeWardrobe.js';
import { isForgeArchive } from '../../../src/systems/studioArt/forgePoints.js';
import { DRESSED_ARCHIVE, isDressedArchive, forgeMovesArchive, isForgeMovesArchive, forgeMovesScale, hasForgeMove, FORGE_MOVES_SCALE } from '../../../src/systems/studioArt/forgeMoves.js';
import { wieldForgedWeapon, standingTexture, sweepDressed, dressedHeld } from '../../../src/characters/enemy/foeWeapon.js';
import { foeSpriteDress, FOE_RACES } from '../../../src/characters/foeBodies.js';
import { makeEnemyEntity } from '../../../src/characters/enemy/enemyEntity.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { equipEnemy } from '../../../src/scenes/hostCombat.js';
import { corpseFlatOf } from '../../../src/scenes/corpseMarker.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';

const IRON_PLATE = 0x0200, STEEL_PLATE = 0x0201;
const helm = { templateIndex: 107, material: IRON_PLATE }, cuirass = { templateIndex: 102, material: STEEL_PLATE };
const longsword = { templateIndex: 120, material: 0 }, waraxe = { templateIndex: 128, material: 1 };
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);

test('FD1: a weapon is held as its metal\'s own layer where the body has it, else its kind\'s class layer; a bow has none', () => {
  const drawn = { sword_iron: ['walk'], dagger_iron: ['walk'], mace_iron: ['walk'], flail_iron: ['walk'] };
  assert.equal(heldWeaponLayer(longsword, drawn), 'sword_iron');
  assert.equal(heldWeaponLayer({ ...longsword, material: 9 }, drawn), 'sword', 'no daedric sword layer yet: the class sword');
  assert.equal(heldWeaponLayer({ templateIndex: 113, material: 0 }, drawn), 'dagger_iron');
  assert.equal(heldWeaponLayer({ templateIndex: 122, material: 0 }, drawn), 'sword_iron', 'a claymore as the sword');
  assert.equal(heldWeaponLayer(waraxe, drawn), 'axe');
  assert.equal(heldWeaponLayer({ templateIndex: 124, material: 0 }, drawn), 'mace_iron', 'a mace in its own metal');
  assert.equal(heldWeaponLayer({ templateIndex: 125, material: 0 }, drawn), 'flail_iron', 'a flail in its own metal');
  assert.equal(heldWeaponLayer({ templateIndex: 126, material: 0 }, drawn), 'axe', 'a warhammer with no layer: the class axe, held in both hands');
  assert.equal(heldWeaponLayer({ templateIndex: 124, material: 9 }, drawn), 'sword', 'a mace with no layer: the class sword, held in one hand');
  assert.equal(heldWeaponLayer({ templateIndex: 129, material: 0 }, drawn), null, 'a bow is held as a bow');
  assert.equal(heldWeaponLayer(null, drawn), null);
});

test('FD2: a dressed look wears each piece in its own metal and holds its own weapon, swung as its own kind swings in the class\'s attack records', () => {
  const look = dressedLook(488, slotsOf({ [EQUIP_SLOTS.Head]: helm, [EQUIP_SLOTS.ChestArmor]: cuirass, [EQUIP_SLOTS.RightHand]: longsword }), { race: 'nord' });
  assert.ok(look);
  for (const layer of ['face_iron', 'helm_iron', 'cuirass_steel', 'under_steel']) assert.ok(look.gear.includes(layer), layer);
  assert.equal(look.dyes.helm_iron, metalDye('iron'));
  assert.equal(look.dyes.cuirass_steel, metalDye('steel'));
  assert.deepEqual([look.body, look.base, look.race, look.weapon], ['male', 488, 'nord', 'sword_iron']);
  const attacks = look.records.filter((rec) => rec.anim.startsWith('attack_')).map((rec) => rec.anim);
  assert.ok(attacks.length && attacks.every((anim) => anim === 'attack_sword'), 'the sword\'s swing');
  assert.deepEqual(look.records.map((rec) => [rec.canvas, rec.place]), LOOKS.looks[488].records.map((rec) => [rec.canvas, rec.place]), 'in the class archive\'s canvases');
  const archer = dressedLook(482, slotsOf({ [EQUIP_SLOTS.RightHand]: waraxe }));
  assert.equal(archer.weapon, 'axe_steel', 'the steel war axe in its own metal');
  const swings = archer.records.filter((rec) => rec.anim.startsWith('attack_')).map((rec) => rec.anim);
  assert.ok(swings.length && swings.every((anim) => anim === 'attack_axe'), 'the axe\'s swing, the axe in hand');
  assert.deepEqual(archer.records.map((rec) => [rec.canvas, rec.place]), LOOKS.looks[482].records.map((rec) => [rec.canvas, rec.place]), 'in the archer\'s own canvases');
  const bowman = dressedLook(482, slotsOf({ [EQUIP_SLOTS.RightHand]: { templateIndex: 130, material: 7 } }));
  assert.equal(bowman.bow, 'bow_long_ebony');
  assert.equal(bowman.weapon, LOOKS.looks[482].weapon, 'the class weapon in the hand between shots');
  assert.equal(dressedLook(210, []), null, 'no class look');
});

/** An index of the test's own: one body in one animation of two keyed frames, the forge's own one frame. */
const TINY = {
  bodies: { male: { anims: { idle: { frames: 2, cell: [4, 3], root: [2, 2] } }, layers: { body: ['idle'], helm_iron: ['idle'], face_iron: ['idle'], axe: ['idle'], sword_iron: ['idle'], sheath_axe: [] } } },
  looks: { 488: { body: 'male', gear: [], weapon: 'axe', records: [{ anim: 'idle', view: 0, frames: 2, canvas: [3, 3], place: [1, 2], keys: [1, 0] }], own: [{ anim: 'idle', view: 1, frames: 1 }] } },
  dye: [], metal: ['helm_iron'],
};
const listedFor = (/** @type {string[]} */ layers) => new Set(layers.flatMap((layer) => [layerPath('male', layer, 'idle'), layerPath('male', layer, 'idle', true)]));

test('FD3: a dressed look is whole only where every layer it draws - its body, each piece, the weapon in hand - is listed in every animation it plays; a worn weapon is drawn only where it is by design', () => {
  const look = dressedLook(488, slotsOf({ [EQUIP_SLOTS.Head]: helm }), { looks: TINY });
  assert.deepEqual(look.gear, ['face_iron', 'helm_iron']);
  assert.equal(dressedWhole(look, listedFor(['body', 'face_iron', 'helm_iron', 'axe']), TINY), true);
  assert.equal(dressedWhole(look, listedFor(['body', 'face_iron', 'axe']), TINY), false, 'the helm\'s strip missing');
  assert.equal(dressedWhole(look, listedFor(['body', 'face_iron', 'helm_iron']), TINY), false, 'the axe\'s');
  assert.equal(dressedWhole({ ...look, gear: [...look.gear, 'sheath_axe'] }, listedFor(['body', 'face_iron', 'helm_iron', 'axe']), TINY), true, 'a worn weapon');
  const cat = { ...look, race: 'khajiit' };
  const withCat = { ...TINY, bodies: { male: { ...TINY.bodies.male, layers: { ...TINY.bodies.male.layers, body_khajiit: [] } } } };
  assert.equal(dressedWhole(cat, listedFor(['body', 'face_iron', 'helm_iron', 'axe']), withCat), false, 'a beast race\'s body missing');
});

test('FD4: a whole dressed look is registered once, its records at an even archive past DRESSED_ARCHIVE and its own moves beside them, composed when drawn; a look not whole, or no strips, has none', async () => {
  _resetDressed();
  const look = dressedLook(488, slotsOf({ [EQUIP_SLOTS.Head]: helm }), { looks: TINY });
  const fill = (/** @type {number[]} */ rgba) => ({ width: 4, height: 15, data: Uint8Array.from({ length: 4 * 15 * 4 }, (_, i) => rgba[i % 4]) });
  const strip = async (/** @type {string} */ path) => (path.endsWith('_z.png') ? fill([0x75, 0x30, 0, 255]) : fill([100, 100, 100, 255]));
  const strips = { listed: listedFor(['body', 'face_iron', 'helm_iron', 'axe']), strip };
  /** @type {any[]} */
  const got = [];
  const register = (/** @type {any[]} */ entries) => got.push(...entries);
  const archive = dressedArchive(look, { strips, register, looks: TINY });
  assert.equal(archive, DRESSED_ARCHIVE);
  assert.ok(isDressedArchive(archive) && isForgeArchive(archive) && isForgeArchive(archive + 1));
  assert.deepEqual(got.map((e) => [e.archive, e.record, e.frame, e.standIn]), [[archive, 0, 0, true], [archive, 0, 1, true], [archive + 1, 0, 0, true]]);
  const pic = await got[0].build();
  assert.deepEqual([pic.width, pic.height, pic.scale], [3, 3, FORGE_MOVES_SCALE], 'the class record\'s canvas, at the class scale');
  assert.equal(dressedArchive({ ...look }, { strips, register, looks: TINY }), archive, 'the same look: the same archive');
  assert.equal(got.length, 3, 'registered once');
  const other = { ...look, dyes: { ...look.dyes, helm_iron: 3 } };
  assert.notEqual(dressedKey(other), dressedKey(look));
  assert.equal(dressedArchive(other, { strips, register, looks: TINY }), archive + 2, 'another look: the next pair');
  assert.equal(dressedArchive({ ...look, gear: ['helm_steel'] }, { strips, register, looks: TINY }), null, 'not whole');
  assert.equal(dressedArchive({ ...look, race: 'nord' }, { strips: null, register, looks: TINY }), null, 'no strips installed');
  _resetDressed();
});

test('FD5: a dressed archive\'s own moves are the archive beside it, stand in at the class scale, and always hold the fall', () => {
  const at = DRESSED_ARCHIVE + 6;
  assert.equal(isDressedArchive(at), true);
  assert.equal(isDressedArchive(at + 1), false);
  assert.equal(isDressedArchive(39488), false);
  assert.equal(forgeMovesArchive(at), at + 1);
  assert.equal(forgeMovesArchive(488), 39488, 'a class archive\'s as before');
  assert.equal(isForgeMovesArchive(at + 1), true);
  assert.equal(isForgeMovesArchive(at), false);
  assert.equal(forgeMovesScale(at + 1), FORGE_MOVES_SCALE);
  assert.equal(hasForgeMove(at, 'death', []), true);
  assert.equal(hasForgeMove(at, 'dance', []), false);
  assert.equal(hasForgeMove(488, 'death', []), false, 'a class archive still asks the studio');
});

test('FD6: a class foe\'s billboard moves to its dressed archive once loaded, its fall asked with it; undressed, it holds its forged bow as before; nothing where the class look is not composed', async () => {
  const settle = () => new Promise((r) => setTimeout(r, 0));
  /** @type {number[]} */
  const asked = [];
  const getTexture = async (/** @type {number} */ at) => { asked.push(at); return {}; };
  const dressedBatch = { archive: 488 };
  wieldForgedWeapon(dressedBatch, {}, getTexture, () => true, () => DRESSED_ARCHIVE + 4);
  await settle();
  assert.equal(dressedBatch.archive, DRESSED_ARCHIVE + 4);
  assert.deepEqual(asked, [DRESSED_ARCHIVE + 4, DRESSED_ARCHIVE + 5]);
  const bowBatch = { archive: 482 };
  wieldForgedWeapon(bowBatch, { weapon: { templateIndex: 130, material: 7 } }, getTexture, () => true, () => null);
  await settle();
  assert.ok(bowBatch.archive > 40000 && !isDressedArchive(bowBatch.archive), 'the forged bow\'s archive');
  const plain = { archive: 488 };
  wieldForgedWeapon(plain, {}, getTexture, () => false, () => DRESSED_ARCHIVE);
  await settle();
  assert.equal(plain.archive, 488, 'the class look not composed: as it was');
  const missing = { archive: 488 };
  wieldForgedWeapon(missing, {}, async () => null, () => true, () => DRESSED_ARCHIVE);
  await settle();
  assert.equal(missing.archive, 488, 'an archive that did not load: kept');
});

test('FD9: a dressed look no billboard draws lets its pictures go, and is registered afresh when asked again; a foe loading its look to stand holds it', async () => {
  _resetDressed();
  const look = dressedLook(488, slotsOf({ [EQUIP_SLOTS.Head]: helm }), { looks: TINY });
  const fill = (/** @type {number[]} */ rgba) => ({ width: 4, height: 15, data: Uint8Array.from({ length: 4 * 15 * 4 }, (_, i) => rgba[i % 4]) });
  const strips = { listed: listedFor(['body', 'face_iron', 'helm_iron', 'axe']), strip: async (/** @type {string} */ p) => fill(p.endsWith('_z.png') ? [0x75, 0x30, 0, 255] : [100, 100, 100, 255]) };
  /** @type {any[][]} */
  const registered = [];
  const register = (/** @type {any[]} */ entries) => registered.push(entries);
  const archive = /** @type {number} */ (dressedArchive(look, { strips, register, looks: TINY }));
  /** @type {number[]} */
  const released = [];
  assert.equal(forgetDressed(archive, (a) => { released.push(a); return 1; }), 2);
  assert.deepEqual(released, [archive, archive + 1], 'its records and its own moves');
  assert.equal(forgetDressed(archive, () => 1), 0, 'once');
  assert.equal(forgetDressed(488, () => 1), 0, 'a class archive is never forgotten');
  assert.equal(dressedArchive(look, { strips, register, looks: TINY }), archive, 'asked again: the same archive');
  assert.equal(registered.length, 2, 'registered afresh');
  assert.notEqual(registered[1][0].fileName, registered[0][0].fileName, 'a source of its own, so its frames are composed together again');
  // the sweep: a billboard holds its look until it is gone; a foe loading its look to stand holds it too
  const at = DRESSED_ARCHIVE + 40, getTexture = async () => ({}), forgot = /** @type {number[]} */ ([]);
  const batch = { archive: 488, _dead: false };
  wieldForgedWeapon(batch, {}, getTexture, () => true, () => at);
  await new Promise((r) => setTimeout(r, 0));
  sweepDressed((a) => forgot.push(a));
  assert.deepEqual(forgot, [], 'drawn: kept');
  assert.equal(dressedHeld(at), true);
  const foe = {};
  let land = () => {};
  const standing = standingTexture(488, foe, (a) => (a === at + 2 ? new Promise((r) => { land = () => r({}); }) : Promise.resolve({ a })), () => true, () => at + 2);
  batch._dead = true;
  sweepDressed((a) => forgot.push(a));
  assert.deepEqual(forgot, [at], 'its billboard gone: let go');
  assert.equal(dressedHeld(at + 2), true, 'a look loading to stand is held');
  await new Promise((r) => setTimeout(r, 0));
  land();
  assert.equal((await standing).a, 488, 'the class archive\'s file, read alone');
  const stood = { archive: 488 };
  wieldForgedWeapon(stood, foe, getTexture, () => true, () => at + 2);
  assert.equal(stood.archive, at + 2, 'its look loaded at its stand: drawn at once');
  _resetDressed();
});

test('FD7: a dressed foe falls in its own dress', () => {
  const foe = { archive: 488, batch: { archive: DRESSED_ARCHIVE + 2 }, mobile: { drivenAt: 0, orientation: 0 } };
  const flat = corpseFlatOf(foe, 100, []);
  assert.equal(flat.archive, DRESSED_ARCHIVE + 3);
  assert.equal(flat.oneShot, true);
});

test('FD8: a class foe from the game\'s own spawn is dressed in its rolled pieces, our clothes under what its armour leaves bare, a race of the Bay\'s; the same foe the same way twice; no monster', () => {
  let seed = 11;
  const rolls = () => (seed = (seed * 1103515245 + 12345) >>> 0) / 4294967296;
  const career = { strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, hitPointsPerLevel: 8 };
  for (const mobileType of [144, 145, 141]) {
    const entity = makeEnemyEntity(mobileType, ENEMY_BASICS[mobileType], career, 12, rolls);
    equipEnemy(entity, mobileType, 12, rolls);
    const dress = foeSpriteDress(entity, 'male');
    assert.ok(dress, `${mobileType}`);
    assert.ok(FOE_RACES.some(([name]) => name === dress.race), dress.race);
    const covered = (/** @type {number[]} */ ...slots) => slots.some((slot) => dress.slots[slot]);
    assert.ok(covered(EQUIP_SLOTS.ChestArmor, EQUIP_SLOTS.ChestClothes), 'the chest covered');
    assert.ok(covered(EQUIP_SLOTS.LegsArmor, EQUIP_SLOTS.LegsClothes), 'the legs covered');
    assert.ok(covered(EQUIP_SLOTS.Feet), 'the feet covered');
    assert.ok(dress.slots[EQUIP_SLOTS.RightHand], 'its weapon');
    assert.deepEqual(foeSpriteDress(entity, 'male'), dress, 'the same foe, the same dress');
  }
  assert.equal(foeSpriteDress({ isClass: false }, 'male'), null);
});
