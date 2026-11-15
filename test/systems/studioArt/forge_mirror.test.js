// A mirrored view of a right-handed look (forgeMirror.js): each hip piece at its own hip again where a twin can draw
// it, and the forge's dress never flipped by Beholder's Mirror string after a swing.
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { hipTwin, mirroredLook, mirrorTwinOf, MIRRORED_VIEWS } from '../../../src/systems/studioArt/forgeMirror.js';
import { personDressLook, personMove } from '../../../src/systems/studioArt/forgePersonLook.js';
import { layerPath, lookAs } from '../../../src/systems/studioArt/forgeLayers.js';
import { personArchive } from '../../../src/systems/studioArt/forgePeople.js';
import { _resetDressed, dressedLookOf } from '../../../src/systems/studioArt/forgeDressed.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { spriteFor } from '../../../src/player/eyeOfTheBeholder/eotbSprite.js';
import { MIRRORED } from '../../../src/player/eyeOfTheBeholder/eotbBillboard.js';

const longsword = { templateIndex: 120, material: 0 }, dagger = { templateIndex: 113, material: 0 };
const longbow = { templateIndex: 130, material: 0 }, kite = { templateIndex: 111, material: 0 };
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const everyStrip = (/** @type {string} */ body) => Object.entries(LOOKS.bodies[body].layers)
  .flatMap(([layer, anims]) => anims.flatMap((anim) => [layerPath(body, layer, anim), layerPath(body, layer, anim, true)]));
const io = { strips: { listed: new Set([...everyStrip('male'), ...everyStrip('female')]), strip: async () => null }, register: (/** @type {any[]} */ entries) => entries.length };

test('MIRROR1: a hip piece\'s twin hangs at the other hip; a piece on the back or the spine has none', () => {
  assert.equal(hipTwin('sheath_sword'), 'sheath_sword_l');
  assert.equal(hipTwin('scabbard_dagger_iron_l'), 'scabbard_dagger_iron');
  assert.equal(hipTwin('sheath_pistolet_gilded'), 'sheath_pistolet_gilded_l');
  for (const layer of ['quiver', 'sheath_greatsword', 'sheath_crossbow_iron', 'slung_shield_kite_iron', 'sword_steel']) assert.equal(hipTwin(layer), null, layer);
});

test('MIRROR2: a look with nothing in hand wears its hip pieces swapped for a mirrored view; anything in hand, a torch or a piece with no twin keeps the plain mirror', () => {
  const worn = { body: 'male', gear: ['cuirass_iron', 'sheath_sword', 'slung_shield_kite_iron'], dyes: { cuirass_iron: 3 }, weapon: null };
  const mirrored = mirroredLook(worn, 'idle');
  assert.deepEqual(mirrored?.gear, ['cuirass_iron', 'sheath_sword_l', 'slung_shield_kite_iron'], 'the sword\'s sheath at the other hip, the shield flat on the back as it was');
  assert.deepEqual(mirrored?.dyes, { cuirass_iron: 3 });
  assert.equal(mirroredLook({ ...worn, weapon: 'sword_steel' }, 'idle'), null, 'a sword in hand: the body swings it left-handed, so the sheath stays with it');
  assert.equal(mirroredLook({ ...worn, gear: [...worn.gear, 'quiver'] }, 'idle'), null, 'the quiver has no twin');
  assert.equal(mirroredLook({ ...worn, gear: [...worn.gear, 'torch_l'] }, 'walk_bow'), null, 'a torch in the fist');
  assert.equal(mirroredLook({ ...worn, gear: ['cuirass_iron'] }, 'idle'), null, 'no hip piece: no twin');
  assert.equal(mirroredLook(worn, 'gunrun'), null, 'a move the twin is not drawn in');
});

test('MIRROR3: a person with a sword sheathed has a twin of each worn record seen from a mirrored view, last of its own; the plain records keep their numbers', () => {
  const plain = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }));
  const twins = plain.own.filter((/** @type {any} */ rec) => rec.mirror);
  assert.ok(twins.length > 0, 'twins made');
  assert.ok(twins.every((/** @type {any} */ rec) => rec.worn === 'sheath' && MIRRORED_VIEWS.includes(rec.view)));
  const first = plain.own.findIndex((/** @type {any} */ rec) => rec.mirror);
  assert.ok(plain.own.slice(first).every((/** @type {any} */ rec) => rec.mirror), 'after every plain record');
  const idle = personMove(plain, 'idle', 2, true);
  assert.ok(idle >= 0 && !plain.own[idle].mirror, 'a move is found by its plain record');
  const twin = mirrorTwinOf(plain, idle);
  assert.notEqual(twin, idle);
  assert.deepEqual([plain.own[twin].anim, plain.own[twin].view, plain.own[twin].record], [plain.own[idle].anim, 2, plain.own[idle].record]);
  assert.ok(lookAs(plain, plain.own[twin]).gear.includes('sheath_sword_l'), 'drawn with the sheath at the right hip');
  assert.ok(lookAs(plain, plain.own[idle]).gear.includes('sheath_sword'), 'the plain record as it was');
  assert.equal(mirrorTwinOf(plain, personMove(plain, 'idle', 0, true)), personMove(plain, 'idle', 0, true), 'the front is never mirrored');
  const archer = personDressLook(482, slotsOf({ [EQUIP_SLOTS.RightHand]: longbow }));
  assert.ok(!archer.own.some((/** @type {any} */ rec) => rec.mirror), 'a bow on the back and a quiver: none');
  const knight = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: dagger, [EQUIP_SLOTS.LeftHand]: kite }));
  assert.ok(knight.own.some((/** @type {any} */ rec) => rec.mirror), 'a dagger sheathed beside a slung shield');
  const rider = personDressLook(488, slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }), { mounted: true });
  assert.ok(rider.own.some((/** @type {any} */ rec) => rec.mirror && /^horse/.test(rec.anim)), 'the rider too');
});

test('MIRROR4: on Beholder\'s wheel a mirrored view of the sheathed idle draws its twin; the drawn weapon keeps the plain mirror', () => {
  _resetDressed();
  try {
    const got = personArchive({ gender: 'male', race: 'Nord', slots: slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }) }, io);
    assert.ok(got);
    const look = dressedLookOf(got.archive);
    const at = { dressed: got.archive, dressedBase: got.base, dressSheathed: true };
    const mirrored = MIRRORED.indexOf(true), plainSide = 8 - mirrored;
    const seenMirrored = spriteFor('Idle', mirrored, 0, at), seenPlain = spriteFor('Idle', plainSide, 0, at);
    assert.equal(seenMirrored.mirror, true);
    assert.equal(look.own[seenMirrored.record].mirror, true, 'the twin');
    assert.equal(seenPlain.mirror, false);
    assert.ok(!look.own[seenPlain.record].mirror, 'the same view unmirrored: the plain record');
    assert.notEqual(seenMirrored.key, seenPlain.key, 'pictures of their own');
    const drawn = spriteFor('IdleMelee', mirrored, 0, { ...at, dressSheathed: false });
    assert.deepEqual([drawn.archive, drawn.mirror], [got.archive, true], 'the class record, mirrored as before');
  } finally {
    _resetDressed();
  }
});

test('MIRROR5: the Mirror string\'s flip after a swing turns Beholder\'s own art, never the forge\'s dress; a flip of the view itself still turns both', () => {
  _resetDressed();
  try {
    const got = personArchive({ gender: 'male', race: 'Nord', slots: slotsOf({ [EQUIP_SLOTS.RightHand]: longsword }) }, io);
    const dressed = { dressed: got?.archive, dressedBase: got?.base };
    const back = MIRRORED.indexOf(false, 1);   // the back: never mirrored by the wheel
    assert.equal(spriteFor('IdleMelee', back, 0, dressed, { flip: true, stringFlip: true }).mirror, false, 'the dress: right-handed after the swing');
    assert.equal(spriteFor('IdleMelee', back, 0, {}, { flip: true, stringFlip: true }).mirror, true, 'the mod\'s own set: mirrored, as the mod draws it');
    assert.equal(spriteFor('IdleMelee', back, 0, dressed, { flip: true }).mirror, true, 'the first-person billboard seen from behind: still turned');
  } finally {
    _resetDressed();
  }
});
