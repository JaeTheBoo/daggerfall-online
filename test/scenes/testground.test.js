// The test ground (scenes/testGround/, `play/?testground`): its wardrobe covers every weapon in every metal and every
// garment the forge draws; its move list covers every move the forge draws; its link parses; its course is a closed set
// of boxes on the ground; its figures' frames follow the records' own layout.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import LOOKS from '../../src/systems/studioArt/forgeLooks.json' with { type: 'json' };
import { WEAPONS_ENUM, ARROW_TEMPLATE } from '../../src/combat/enemyEquipment.js';
import { MATERIAL_NAMES } from '../../src/systems/item/itemInfo.js';
import { CROSSBOW_TEMPLATE, CROSSBOW_METALS } from '../../src/characters/crossbowIds.js';
import { THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE } from '../../src/characters/thunderlockIds.js';
import { GARMENTS_OF_TEMPLATE } from '../../src/systems/studioArt/forgeWardrobe.js';
import { FORGE_MOVES, FORGE_MOVES_ARCHIVE } from '../../src/systems/studioArt/forgeMoves.js';
import { BODY_MOVES } from '../../src/systems/studioArt/forgeBodyMoves.js';
import { GUN_RUNS, CROSSBOW_RUN } from '../../src/systems/studioArt/forgeGuns.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import {
  TG_WEAPONS, TG_ARMOUR_SETS, TG_SHIELDS, TG_ARMOUR, TG_CLOTHING, TG_DYES, TG_RACES, TG_OFF_HANDS,
  mintWeapon, mintAmmo, mintArmour, mintGarment,
} from '../../src/scenes/testGround/testGroundItems.js';
import {
  FIGURE_MOVES, CLASS_MOVES, OWN_ANIMS, ONE_SHOT_REST, moveFrame, movePace, playedOnce, figureSource, figureMoves, figureFrame,
} from '../../src/scenes/testGround/testGroundFigures.js';
import { readTestGround, testGroundPlace, TEST_GROUND_PLACE, courseModel, clearStand, COURSE, COURSE_FOOTPRINT } from '../../src/scenes/testGround/testGroundCourse.js';

test('every weapon template the game makes is in the right hand\'s list, the guns and the crossbow with them', () => {
  const listed = new Set(TG_WEAPONS.map((weapon) => weapon.templateIndex));
  for (const template of Object.values(WEAPONS_ENUM)) {
    if (template === ARROW_TEMPLATE) assert.ok(!listed.has(template), 'an arrow is ammunition, never held');
    else assert.ok(listed.has(template), `weapon template ${template}`);
  }
  for (const template of [CROSSBOW_TEMPLATE, THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE]) assert.ok(listed.has(template), `the port's own ${template}`);
});

test('every weapon comes in every metal it is made in, and each mints as that weapon in that metal', () => {
  for (const weapon of TG_WEAPONS) {
    const want = weapon.templateIndex === CROSSBOW_TEMPLATE ? Object.values(CROSSBOW_METALS)
      : [THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE].includes(weapon.templateIndex) ? [0] : MATERIAL_NAMES.map((_, i) => i);
    assert.deepEqual(weapon.materials.map((metal) => metal.material), want, weapon.name);
    for (const metal of weapon.materials) {
      const item = mintWeapon(weapon.templateIndex, metal.material);
      assert.equal(item?.templateIndex, weapon.templateIndex, `${weapon.name} mints`);
      if (weapon.materials.length > 1) assert.equal(item.material, metal.material, `${weapon.name} in ${metal.name}`);
    }
  }
  assert.equal(mintWeapon(9999, 0), null, 'a template it does not know mints nothing');
  for (const template of [CROSSBOW_TEMPLATE, THUNDERLOCK_TEMPLATE, PISTOLET_TEMPLATE, WEAPONS_ENUM['Long Bow']]) assert.ok(mintAmmo(template)?.stackCount > 1, `ammunition for ${template}`);
  assert.equal(mintAmmo(WEAPONS_ENUM.Longsword), null);
});

test('the armour comes in leather, chain and every plate metal; the shields and each piece mint in each', () => {
  assert.deepEqual(TG_ARMOUR_SETS.map((set) => set.name), ['Leather', 'Chain', ...MATERIAL_NAMES]);
  assert.deepEqual(TG_SHIELDS.map((shield) => shield.templateIndex), [109, 110, 111, 112]);
  for (const piece of [...TG_ARMOUR, ...TG_SHIELDS]) {
    for (const set of TG_ARMOUR_SETS) {
      const item = mintArmour(piece.templateIndex, set.material);
      assert.equal(item.group, 'Armor');
      assert.equal(item.material, set.material, `${piece.name} in ${set.name}`);
    }
  }
  const kinds = new Set(TG_OFF_HANDS.map((hand) => hand.kind));
  assert.deepEqual([...kinds].sort(), ['shield', 'torch', 'weapon'], 'the left hand holds a shield, a torch or a weapon');
});

test('every garment the forge draws is offered in its cuts, and every dye', () => {
  const offered = new Map();
  for (const slots of Object.values(TG_CLOTHING)) for (const list of Object.values(slots)) for (const garment of list) offered.set(garment.templateIndex, garment.variants);
  for (const [template, cuts] of Object.entries(GARMENTS_OF_TEMPLATE)) assert.equal(offered.get(Number(template)), cuts.length, `garment ${template}`);
  assert.equal(TG_DYES.length, new Set(TG_DYES.map((dye) => dye.value)).size);
  const garment = mintGarment(165, 1, TG_DYES[2].value);
  assert.deepEqual([garment.group, garment.variant, garment.dye], ['MensClothing', 1, TG_DYES[2].value]);
  assert.deepEqual(TG_RACES.map((race) => race.name), ['Breton', 'Redguard', 'Nord', 'DarkElf', 'HighElf', 'WoodElf', 'Khajiit', 'Argonian']);
});

test('the move list covers every move the forge draws: a foe\'s own, every body\'s, the runs and the slash', () => {
  const moves = new Set(FIGURE_MOVES);
  assert.equal(moves.size, FIGURE_MOVES.length, 'each move once');
  const want = [...Object.keys(CLASS_MOVES), ...Object.keys(FORGE_MOVES), ...BODY_MOVES, ...Object.values(GUN_RUNS), CROSSBOW_RUN, 'slash',
    ...Object.values(LOOKS.bodies).flatMap((body) => Object.keys(body.anims))];
  for (const move of want) assert.ok(moves.has(move), move);
  for (const move of ['thrust', 'chop', 'swing2h', 'attack', 'gunrun', 'pistolrun', 'bracerun', 'parry', 'warcry', 'breathe', 'death']) assert.ok(moves.has(move), move);
  assert.ok(OWN_ANIMS.every((move) => moves.has(move)));
});

test('a move loops round, or plays once, rests on its last frame and begins again', () => {
  assert.equal(playedOnce('walk'), false);
  assert.equal(playedOnce('gunrun'), false);
  assert.equal(playedOnce('thrust'), true);
  assert.equal(playedOnce('death'), true);
  const pace = movePace('walk');
  assert.equal(moveFrame(4, 'walk', 0), 0);
  assert.equal(moveFrame(4, 'walk', 5 / pace), 1, 'a loop wraps');
  const strike = movePace('thrust');
  assert.equal(moveFrame(6, 'thrust', 5.5 / strike), 5);
  assert.equal(moveFrame(6, 'thrust', 6 / strike + ONE_SHOT_REST / 2), 5, 'held on its last frame');
  assert.equal(moveFrame(6, 'thrust', 6 / strike + ONE_SHOT_REST + 0.01), 0, 'and begun again');
});

test('a forged foe\'s figure draws its class records and the forge\'s own moves beside them, view by view', () => {
  const source = figureSource({ kind: 'foe', mobileType: 144, gender: 'male' });
  const base = ENEMY_BASICS[144].maleTexture;
  assert.equal(source.archive, base);
  assert.equal(source.own, FORGE_MOVES_ARCHIVE + base);
  const moves = figureMoves(source);
  for (const move of ['idle', 'walk', 'attack', 'thrust', 'parry', 'warcry', 'breathe', 'death']) assert.ok(moves.includes(move), move);
  const framesOf = () => 4;
  assert.deepEqual(figureFrame(source, 'walk', 0, 0, framesOf), { archive: base, record: 0, frame: 0, flip: false });
  assert.deepEqual(figureFrame(source, 'idle', 2, 0, framesOf), { archive: base, record: CLASS_MOVES.idle + 2, frame: 0, flip: false });
  const thrust = figureFrame(source, 'thrust', 6, 0, framesOf);
  assert.equal(thrust.archive, source.own);
  assert.equal(thrust.record, FORGE_MOVES.thrust + 2, 'the side view, mirrored');
  assert.equal(thrust.flip, true);
  assert.equal(figureFrame(source, 'no-such-move', 0, 0, framesOf), null);
  assert.equal(figureFrame(source, 'walk', 0, 0, () => 0), null, 'a record with no frames draws nothing');
  assert.equal(figureSource({ kind: 'foe', mobileType: 9999 }), null);
  assert.equal(figureSource({ kind: 'person', person: { gender: 'male' } }, () => null), null);
});

test('a test-ground link: parsed, and its place filled in for the router', () => {
  assert.equal(readTestGround(new URLSearchParams('exterior')), null);
  assert.deepEqual(readTestGround(new URLSearchParams('testground')), { ...TEST_GROUND_PLACE, view: 'first', art: null });
  assert.deepEqual(readTestGround(new URLSearchParams('testground&region=Sentinel&loc=Sentinel&view=third&art=off')),
    { region: 'Sentinel', loc: 'Sentinel', view: 'third', art: false });
  assert.equal(readTestGround(new URLSearchParams('testground&art=on')).art, true);
  const params = new URLSearchParams('testground&class=1');
  assert.equal(testGroundPlace(params), true);
  assert.deepEqual([params.get('region'), params.get('loc'), params.has('exterior')], [TEST_GROUND_PLACE.region, TEST_GROUND_PLACE.loc, true]);
  assert.equal(testGroundPlace(new URLSearchParams('dungeon=lab')), false);
});

test('the course is its boxes on the ground, every face laid both ways, its tallest the tall wall', () => {
  const stand = [10, -0.025, 20];
  const model = courseModel(stand, 0);
  assert.equal(model.indices.length, COURSE.length * 5 * 2 * 6);
  assert.equal(model.subMeshes[0].primitiveCount, model.indices.length / 3);
  let low = Infinity, high = -Infinity;
  for (let i = 1; i < model.positions.length; i += 3) { low = Math.min(low, model.positions[i]); high = Math.max(high, model.positions[i]); }
  assert.ok(Math.abs(low - stand[1]) < 1e-6, 'stood on the ground');
  assert.ok(Math.abs(high - stand[1] - Math.max(...COURSE.map((box) => box.h))) < 1e-5);
  assert.ok([...model.positions, ...model.normals, ...model.uvs].every(Number.isFinite));
  const turned = courseModel(stand, Math.PI / 2);
  assert.ok(Math.abs(turned.positions[0] - stand[0] - (model.positions[2] - stand[2])) < 1e-5, 'turned a quarter, ahead becomes east');
});

test('the stand is the open spot nearest the middle, where no model stands', () => {
  const box = { min: [0, 0, 0], max: [102.4, 0, 102.4] };
  const pole = (/** @type {number[]} */ origin) => (Math.hypot(origin[0] - 51.2, origin[2] - 51.2) < 6 ? 25 : 30);
  const spot = clearStand(pole, box, 0);
  assert.ok(spot, 'a spot is found');
  for (let x = COURSE_FOOTPRINT.x0; x <= COURSE_FOOTPRINT.x1; x++) {
    for (let z = COURSE_FOOTPRINT.z0; z <= COURSE_FOOTPRINT.z1; z++) assert.equal(pole([spot[0] + x, 0, spot[2] + z]), 30, 'none of its footprint on the pole');
  }
  assert.deepEqual(clearStand(() => Infinity, box, 0), [51.2, 0, 51.2], 'an empty place: its middle');
  assert.equal(clearStand(() => 1, box, 0), null, 'a place full of models: none');
  assert.equal(clearStand(() => Infinity, { min: [0, 0, 0], max: [10, 0, 10] }, 0), null, 'too small a place: none');
});
