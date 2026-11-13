// The guns in the forge's looks (src/systems/studioArt/forgeGuns.js; tools/sprite-forge/guns3p.py, gunplay.py,
// sheaths.py): the Thunderlock and the Pistolet held as their own layers, in each finish and each hand; their moves
// played in place of a class record's walk, idle and attack; a brace's left gun; the reload among the own moves;
// a record grown to hold a gun aimed; each hand's gun worn at the body.
//
//   - the names: the layer a gun is held and worn as, the moves and their frames, each one the forge makes
//   - the hold: a rifle, a Pistolet, a brace, or no gun in the right hand
//   - the look: its records' moves, its weapon and its left gun, the reload, the holsters, whole only when drawn
//   - the canvas: a record that plays a gun's move grows to hold its cell, and the picture stands as much bigger
import '../../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE } from '../../../src/characters/thunderlockIds.js';
import { EQUIP_SLOTS } from '../../../src/systems/equip.js';
import { GUN_MOVES, GUN_MOVE_FRAMES, GUN_RELOAD_RECORD, forgeGunLayerOf, forgeGunHoldOf, gunMoveOf, gunGrow, offAnims } from '../../../src/systems/studioArt/forgeGuns.js';
import { dressedLook, dressedWhole, dressedKey, heldWeaponLayer } from '../../../src/systems/studioArt/forgeDressed.js';
import { layersOf, layerPath, recordCanvas, composeFrame } from '../../../src/systems/studioArt/forgeLayers.js';
import { FORGE_MOVES } from '../../../src/systems/studioArt/forgeMoves.js';

const root = join(dirname(fileURLToPath(import.meta.url)), '..', '..', '..');
const forge = (/** @type {string} */ file) => readFileSync(join(root, 'tools/sprite-forge', file), 'utf8');
const gun = (/** @type {number} */ templateIndex, extra = {}) => ({ templateIndex, material: 4, ...extra });
const slotsOf = (/** @type {Record<number, any>} */ pieces) => Object.assign([], pieces);
const sword = { templateIndex: 120, material: 1 };

test('GN1: a gun is held as its kind in its finish, the left fist a Pistolet alone; nothing else is a gun', () => {
  assert.equal(forgeGunLayerOf(gun(THUNDERLOCK_TEMPLATE)), 'thunderlock');
  assert.equal(forgeGunLayerOf(gun(THUNDERLOCK_TEMPLATE, { rarity: 'gilded' })), 'thunderlock_gilded', 'the Hourlock');
  assert.equal(forgeGunLayerOf(gun(PISTOLET_TEMPLATE)), 'pistolet');
  assert.equal(forgeGunLayerOf(gun(PISTOLET_TEMPLATE, { rarity: 'gilded' }), true), 'pistolet_gilded_l', 'the Sovereign\'s, left');
  assert.equal(forgeGunLayerOf(gun(THUNDERLOCK_TEMPLATE), true), null, 'two hands: never the left fist\'s');
  assert.equal(forgeGunLayerOf(gun(PISTOLET_TEMPLATE, { rarity: 'legendary' })), 'pistolet', 'only gold is gilded');
  assert.equal(forgeGunLayerOf(sword), null);
  assert.equal(forgeGunLayerOf(null), null);
  assert.equal(heldWeaponLayer(gun(PISTOLET_TEMPLATE), { pistolet: ['pistolshot'] }), 'pistolet');
  assert.equal(heldWeaponLayer(gun(THUNDERLOCK_TEMPLATE), { sword: ['walk'], axe: ['walk'] }), null, 'never a class weapon');
});

test('GN2: the hands hold a rifle, a Pistolet alone or a brace; a gun in the left fist alone is no hold', () => {
  assert.equal(forgeGunHoldOf(gun(THUNDERLOCK_TEMPLATE), null), 'rifle');
  assert.equal(forgeGunHoldOf(gun(PISTOLET_TEMPLATE), null), 'pistol');
  assert.equal(forgeGunHoldOf(gun(PISTOLET_TEMPLATE), sword), 'pistol', 'a Pistolet and a blade');
  assert.equal(forgeGunHoldOf(gun(PISTOLET_TEMPLATE), gun(PISTOLET_TEMPLATE)), 'brace');
  assert.equal(forgeGunHoldOf(sword, gun(PISTOLET_TEMPLATE)), null, 'the blade swings; the left gun is worn');
  assert.equal(forgeGunHoldOf(null, null), null);
  assert.equal(gunMoveOf('walk', 'rifle'), 'gunwalk');
  assert.equal(gunMoveOf('attack_axe', 'pistol'), 'pistolshot');
  assert.equal(gunMoveOf('attack_sword', 'brace'), 'braceshot');
  assert.equal(gunMoveOf('idle_staff', 'rifle'), 'gunready', 'a mage\'s too');
  assert.equal(gunMoveOf('hurt_staff', 'rifle'), 'hurt');
  for (const anim of ['hurt', 'bow', 'spell']) assert.equal(gunMoveOf(anim, 'pistol'), anim);
});

test('GN3: every move, layer and frame count the game names is one the forge makes', () => {
  const play = forge('gunplay.py');
  for (const [move, frames] of Object.entries(GUN_MOVE_FRAMES)) assert.match(play, new RegExp(`'${move}': ${frames}\\b`), move);
  for (const hold of Object.values(GUN_MOVES)) for (const move of Object.values(hold)) if (move) assert.ok(move in GUN_MOVE_FRAMES, move);
  assert.match(forge('layers.py'), /^ANIMS = \{[^}]*\*\*gunplay\.GUNPLAY\b/m, 'the layers play them');
  const guns = forge('guns3p.py');
  assert.match(guns, /^FINISH = \{\n\s+'plain': \{/m);
  assert.match(guns, /\n\s+'gilded': \{/);
  assert.match(guns, /^KINDS = \('thunderlock', 'pistolet'\)/m);
  const sheaths = forge('sheaths.py');
  for (const name of ["f'sheath_pistolet{_finish(f)}{h}'", "'scabbard_pistolet', 'scabbard_pistolet_l'", "f'sheath_thunderlock{_finish(f)}'",
    "f'{s}_sword_l'", "f'{s}_dagger_{m.lower()}_l'"]) assert.ok(sheaths.includes(name), name);
  assert.equal(GUN_RELOAD_RECORD, Math.max(...Object.entries(FORGE_MOVES).filter(([move]) => move !== 'run').map(([, at]) => at)) + 5,
    'after every one of the forge\'s own moves a person carries from its class, five views each');
});

/** An index of the test's own: one body, the class records and the guns' moves, each a cell of its own. */
const cellOf = (frames, w, h) => ({ frames, cell: [w, h], root: [Math.floor(w / 2), h - 2] });
const ANIMS = { walk: cellOf(4, 9, 12), idle: cellOf(1, 9, 12), attack_axe: cellOf(6, 11, 13), hurt: cellOf(1, 9, 12), death: cellOf(6, 9, 12),
  ...Object.fromEntries(Object.entries(GUN_MOVE_FRAMES).map(([move, frames]) => [move, cellOf(frames, move.endsWith('shot') ? 31 : 13, 16)])) };
const ALL = Object.keys(ANIMS);
const GUNS = ['thunderlock', 'thunderlock_gilded', 'pistolet', 'pistolet_gilded'];
const TINY = {
  bodies: { male: { anims: ANIMS, layers: {
    body: ALL, axe: ['walk', 'idle', 'attack_axe', 'hurt', 'death'], ...Object.fromEntries(GUNS.map((g) => [g, ALL])),
    pistolet_l: ['braceready', 'bracewalk', 'braceshot'], pistolet_gilded_l: ['braceready', 'bracewalk', 'braceshot'],
    sheath_thunderlock: ['idle', 'walk'], sheath_pistolet: ['idle', 'walk'], scabbard_pistolet: ['idle', 'walk', 'pistolshot'],
    scabbard_pistolet_l: ['braceshot'], sheath_sword_l: ['pistolshot'], sheath_pistolet_l: ['attack_axe'],
  } } },
  looks: { 488: { body: 'male', gear: [], weapon: 'axe', records: [
    { anim: 'walk', view: 0, frames: 4, canvas: [9, 12], place: [4, 10] },
    { anim: 'idle', view: 0, frames: 2, canvas: [9, 12], place: [4, 10], keys: [0, 0] },
    { anim: 'attack_axe', view: 2, frames: 5, canvas: [11, 13], place: [5, 11], keys: [0, 1, 3, 4, 5] },
    { anim: 'hurt', view: 0, frames: 1, canvas: [9, 12], place: [4, 10] }],
  own: [{ anim: 'death', view: 0, frames: 6 }] } },
  grow: { 488: [[0, 0], [0, 0], [1, 2], [0, 0]] },
  dye: [], metal: [],
};
const rightOf = (/** @type {any} */ item, /** @type {any} */ left = null) => slotsOf({ [EQUIP_SLOTS.RightHand]: item, [EQUIP_SLOTS.LeftHand]: left });

test('GN4: a dressed look holding the Thunderlock plays its moves in the class records, keeps their keys within the move\'s, and adds its reload', () => {
  const look = dressedLook(488, rightOf(gun(THUNDERLOCK_TEMPLATE, { rarity: 'gilded' })), { looks: TINY });
  assert.equal(look.weapon, 'thunderlock_gilded');
  assert.equal(look.gun, 'rifle');
  assert.equal(look.off, undefined);
  assert.deepEqual(look.records.map((rec) => rec.anim), ['gunwalk', 'gunready', 'gunshot', 'hurt']);
  assert.deepEqual(look.records[1].keys, [0, 0], 'an idle of two frames plays the ready\'s one');
  assert.deepEqual(look.records[2].keys, [0, 1, 3, 4, 5], 'the guard\'s five-frame attack keeps its keys');
  assert.equal(look.records[3], TINY.looks[488].records[3], 'the hurt as it was');
  assert.deepEqual(look.own.slice(1).map((rec) => [rec.anim, rec.view, rec.frames]), [0, 1, 2, 3, 4].map((view) => ['gunreload', view, 4]));
  assert.equal(look.own.length, 1 + 5, `its reload at record ${GUN_RELOAD_RECORD} of an own archive that holds the forge's five`);
  assert.deepEqual(look.gear, [], 'the gun in the hands: nothing slung');
  const plain = dressedLook(488, rightOf(gun(THUNDERLOCK_TEMPLATE)), { looks: TINY });
  assert.equal(plain.weapon, 'thunderlock');
  assert.notEqual(dressedKey(plain), dressedKey(look), 'the Hourlock is a look of its own');
});

test('GN5: a brace holds a Pistolet in each fist, its holsters empty; a Pistolet and a blade keeps the blade sheathed at the right hip', () => {
  const brace = dressedLook(488, rightOf(gun(PISTOLET_TEMPLATE), gun(PISTOLET_TEMPLATE, { rarity: 'gilded' })), { looks: TINY });
  assert.deepEqual([brace.weapon, brace.off, brace.gun], ['pistolet', 'pistolet_gilded_l', 'brace']);
  assert.deepEqual(brace.records.map((rec) => rec.anim), ['bracewalk', 'braceready', 'braceshot', 'hurt']);
  assert.equal(brace.own.length, 1, 'no reload of a brace\'s own');
  assert.deepEqual(brace.gear.sort(), ['scabbard_pistolet', 'scabbard_pistolet_l']);
  assert.deepEqual(offAnims(brace), ['bracewalk', 'braceready', 'braceshot']);
  assert.ok(layersOf(brace, 'braceshot', TINY).includes('pistolet_gilded_l'), 'the left gun stacked where the left fist holds it');
  assert.ok(!layersOf(brace, 'hurt', TINY).includes('pistolet_gilded_l'));
  const mixed = dressedLook(488, rightOf(gun(PISTOLET_TEMPLATE), sword), { looks: TINY });
  assert.deepEqual([mixed.weapon, mixed.off, mixed.gun], ['pistolet', undefined, 'pistol']);
  assert.deepEqual(mixed.records.map((rec) => rec.anim), ['pistolwalk', 'pistolready', 'pistolshot', 'hurt']);
  assert.deepEqual(mixed.own.slice(1).map((rec) => rec.anim), Array(5).fill('pistolreload'));
  assert.deepEqual(mixed.gear.sort(), ['scabbard_pistolet', 'sheath_sword_l'], 'the right holster empty, the left blade sheathed');
  const blade = dressedLook(488, rightOf(sword, gun(PISTOLET_TEMPLATE)), { looks: TINY });
  assert.equal(blade.gun, undefined);
  assert.deepEqual(blade.gear, ['sheath_pistolet_l'], 'the left Pistolet holstered while the blade swings');
});

test('GN6: a gun look is whole only where its guns are drawn in every move it plays, the left gun in the brace\'s', () => {
  const listed = (/** @type {string[]} */ layers) => new Set(layers.flatMap((layer) => ALL.flatMap((anim) => [layerPath('male', layer, anim), layerPath('male', layer, anim, true)])));
  const rifle = dressedLook(488, rightOf(gun(THUNDERLOCK_TEMPLATE)), { looks: TINY });
  assert.equal(dressedWhole(rifle, listed(['body', 'thunderlock']), TINY), true);
  assert.equal(dressedWhole(rifle, listed(['body', 'thunderlock_gilded']), TINY), false, 'its own finish');
  const brace = dressedLook(488, rightOf(gun(PISTOLET_TEMPLATE), gun(PISTOLET_TEMPLATE)), { looks: TINY });
  assert.equal(dressedWhole(brace, listed(['body', 'pistolet', 'pistolet_l']), TINY), true);
  assert.equal(dressedWhole(brace, listed(['body', 'pistolet']), TINY), false, 'the left gun\'s strips missing');
  assert.notEqual(dressedKey(brace), dressedKey({ ...brace, off: 'pistolet_gilded_l' }));
  const notDrawn = { ...TINY, bodies: { male: { ...TINY.bodies.male, layers: { ...TINY.bodies.male.layers, pistolet: ['hurt'] } } } };
  assert.equal(dressedWhole(dressedLook(488, rightOf(gun(PISTOLET_TEMPLATE)), { looks: notDrawn }), listed(['body', 'pistolet']), notDrawn), false,
    'a gun not drawn in its moves: the class look stays');
});

test('GN7: a record playing a gun\'s move grows to hold its cell, past its own growth, and its picture stands that much bigger', async () => {
  const look = dressedLook(488, rightOf(gun(THUNDERLOCK_TEMPLATE)), { looks: TINY });
  const shot = look.records[2];
  // the shot's cell is 31 wide about its root at 15: 10 past the record's place on the left, 10 on the right
  assert.deepEqual(shot.grow, gunGrow(TINY.looks[488].records[2], { cell: [31, 16], root: [15, 14] }, [1, 2]));
  assert.deepEqual(shot.grow, [10, 3]);
  assert.deepEqual(gunGrow({ canvas: [40, 40], place: [20, 38] }, { cell: [9, 12], root: [4, 10] }, [2, 1]), [2, 1], 'never less than its own');
  const { canvas, place, quad } = recordCanvas(TINY, 488, 2, shot);
  assert.deepEqual([canvas, place], [[31, 16], [15, 14]]);
  assert.deepEqual(quad, [31 / 11, 16 / 13]);
  assert.deepEqual(recordCanvas(TINY, 488, 2).canvas, [13, 15], 'the class record keeps its own growth');
  // composed: the gun's pixel at the cell's edge is on the canvas, and the left fist's gun is the hand's for the glow
  const fill = (/** @type {number} */ w, /** @type {number} */ h, /** @type {number[]} */ rgba) => ({ width: w, height: h, data: Uint8Array.from({ length: w * h * 4 }, (_, i) => rgba[i % 4]) });
  const strip = async (/** @type {string} */ path) => {
    const anim = /_(braceshot|gunshot)(_z)?\.png$/.exec(path);
    const [w, h] = ANIMS[anim?.[1] ?? 'gunshot'].cell;
    return path.endsWith('_z.png') ? fill(w * 6, h * 5, [0x20, 0, 9, 255]) : fill(w * 6, h * 5, [120, 90, 40, 255]);
  };
  const pic = await composeFrame(look, 'gunshot', 2, 0, canvas, place, strip, TINY);
  assert.equal(pic.width, 31);
  assert.ok(pic.data[3] === 255 && pic.data[(31 - 1) * 4 + 3] === 255, 'drawn to both edges: nothing cut');
  const brace = dressedLook(488, rightOf(gun(PISTOLET_TEMPLATE), gun(PISTOLET_TEMPLATE)), { looks: TINY });
  const pair = await composeFrame(brace, 'braceshot', 0, 0, [31, 16], [15, 14], async (path) => (path.includes('/pistolet_l_') ? strip(path) : null), TINY);
  assert.ok(pair.held.some((v) => v === 1), 'the left gun marks the hand\'s pixels');
});
