// @ts-check
// Stone's Throw: a Destruction effect of the port's own (47,255), made in the Spell Maker with a magnitude and a
// number of stones. Its cast tears its stones out of the ground in front of the caster, raises them to eye height, and
// throws them one after another at the crosshair; each lands the whole spell as Damage Health. Each stone is as big
// as its magnitude. The client draws the volley, and the game server flies it by the same law.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { effectByKey, spellMakerGroups, portEffectDescription } from '../../src/systems/spell/spellEffects.js';
import { allowedTargetsOf, allowedElementsOf, updateAllowedButtons, blankEffectSettings, spinnerRange, buildCustomSpell, editedEffectCost, TARGET_FLAGS, ELEMENT_FLAGS, effectJoins, groupsOfferedBeside, STONE_THROWS_PER_SPELL_MAX, SPELLBOOK_TEMPLATE_INDEX } from '../../src/systems/spell/spellMaker.js';
import { EFFECT_COST_TABLE, effectSchool, calculateCastCost } from '../../src/systems/spellcost.js';
import { SKILLS } from '../../src/systems/skills.js';
import { applySpell } from '../../src/systems/effects.js';
import { isDamageHealthEffect, MISSILE_SPEED } from '../../src/systems/spellcast.js';
import { STONE_THROW_TYPE, STONE_THROW_KEY, STONE_COUNT_FIELD, STONE_COUNT_MIN, STONE_COUNT_MAX, isStoneThrowEffect, throwsStone, stoneCountOf, stonesThrownBy } from '../../src/systems/spell/stoneEffect.js';
import { stoneVolley, stoneVolleyOf, stoneSizeOf, stoneAimPoint, STONE_RISE_S, STONE_THROW_GAP_S, STONE_AIM_MAX_M, STONE_SIZE_MIN_M, STONE_SIZE_MAX_M, STONE_SIZE_DEFAULT_M, CENTIMETRES_PER_METRE } from '../../src/systems/spell/stoneThrow.js';
import { madeByMaker, madeSpellHeld, madeStonesOk } from '../../src/systems/spell/madeSpell.js';
import { madeRows } from '../../src/systems/spell/spellActs.js';
import { spellKey, readGsStone, GS_CAST_N_MAX, GS_LOOT_NUMBER_MAX } from '../../src/net/gsWire.js';
import { duelSpellOf, DUEL_SPELL_TYPES } from '../../src/combat/duelCombat.js';
import { pvpFirstEffect } from '../../src/combat/siegeCombat.js';
import { validPose, slimPose, stonePoseFields, stonesOfPose, POSE_DEFAULTS, POSE_STONES_MAX, POSE_STONE_CM_MAX } from '../../src/net/wire.js';
import { lerpPose } from '../../src/net/online.js';
import { dragonWireCast } from '../../src/systems/staffDragon.js';
import { Flights, VS_FOES, FLIGHTS_PER_OWNER_MAX } from '../../game-server/src/missiles.js';
import { spellFlight } from '../../game-server/src/spellFlight.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { createStoneThrowFx, loadStoneArt, STONE_ART_FOLDER, STONE_ART_FILES, STONE_TEXTURE, STONE_BURIED_SHARE } from '../../src/scenes/stoneThrowFx.js';
import { readGltf, bakeGltf } from '../../src/poi/gltfImport.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';
import { SpellMakerWindow, SPELL_MAKER_RECTS } from '../../src/ui/spell/spellMakerWindow.js';

/** A Stone's Throw effect of magnitude `size`, or another effect of the same settings. */
const effectOf = (size, type = STONE_THROW_TYPE, subType = 255) => ({
  type,
  subType,
  magnitudeBaseLow: size,
  magnitudeBaseHigh: size,
  magnitudeLevelBase: 0,
  magnitudeLevelHigh: 0,
  magnitudePerLevel: 1,
  durationBase: 0,
  durationMod: 0,
  durationPerLevel: 1,
  chanceBase: 0,
  chanceMod: 0,
  chancePerLevel: 1,
});
/** A Stone's Throw of magnitude `size` that throws `stones`. */
const stonesOf = (size, stones) => ({ ...effectOf(size), [STONE_COUNT_FIELD]: stones });
/** A made spell, Single Target at Range, Magic. */
const spellOf = (effect) => ({ name: 'Made', element: 4, rangeType: 2, icon: 0, index: -1, effects: [effect] });
/** A foe with no wards. */
const target = () => ({ maxMagicka: 0, magicka: 0, level: 1, skills: new Array(40).fill(50), stats: { intelligence: 50, willpower: 50 } });
/** A caster with middling magic skills. */
const caster = () => ({ level: 10, skills: new Array(40).fill(50), stats: { intelligence: 50, willpower: 50 }, career: {}, activeEffects: [] });
/** The length of a vector. */
const lengthOf = (vector) => Math.hypot(vector[0], vector[1], vector[2]);
/** Whether two points stand within a millimetre. */
const near = (a, b) => a.every((value, axis) => Math.abs(value - b[axis]) < 1e-3);
/** A stone's bearing from the eye in degrees, right of an aim due north positive. */
const bearingOf = (eye, from) => (Math.atan2(from[0] - eye[0], from[2] - eye[2]) * 180) / Math.PI;
/** The point a throw from `from` along `dir` reaches where it crosses the plane z = `z`. */
const atDepth = (from, dir, z) => from.map((value, axis) => value + dir[axis] * ((z - from[2]) / dir[2]));
const TICK_S = 0.05;

test("Stone's Throw is a Destruction effect the Spell Maker offers, set by its magnitude and its stones, with its own book text", () => {
  const row = effectByKey(STONE_THROW_KEY);
  assert.ok(row, 'in the registry');
  assert.equal(row.name, "Stone's Throw");
  assert.deepEqual([row.magnitude, row.duration, row.chance, row.stones], [true, false, false, true], 'its magnitude and its stones, nothing else');
  assert.equal(effectByKey('4,0')?.stones, false, 'no other effect throws stones');
  assert.deepEqual([row.craftable, row.ported], [true, true]);
  assert.ok(spellMakerGroups().includes("Stone's Throw"), 'in the group picker');
  assert.equal(portEffectDescription(STONE_THROW_KEY)?.[0], "Stone's Throw");
  assert.equal(effectSchool({ type: 47, subType: 255 }), SKILLS.Destruction);
  assert.deepEqual(EFFECT_COST_TABLE[STONE_THROW_KEY], EFFECT_COST_TABLE['4,0'], 'priced as Damage Health, which it lands as');
});

test("Stone's Throw is cast at a single target at range, and saves as Magic", () => {
  assert.equal(allowedTargetsOf(47, 255), TARGET_FLAGS.SingleTargetAtRange);
  assert.equal(allowedElementsOf(47, 255), ELEMENT_FLAGS.Magic);
  assert.deepEqual(updateAllowedButtons([{ type: 47, subType: 255 }]), { targets: TARGET_FLAGS.SingleTargetAtRange, elements: ELEMENT_FLAGS.Magic, forced: false });
  assert.equal(updateAllowedButtons([{ type: 47, subType: 255 }, { type: 4, subType: 0 }]).targets, TARGET_FLAGS.SingleTargetAtRange, 'beside Damage Health, still one target at range');
  assert.equal(updateAllowedButtons([{ type: 47, subType: 255 }, { type: 46, subType: 255 }]).targets, 0, 'never with a caster-only effect');
});

test('a stone deals its magnitude as Damage Health does, and a bigger magnitude deals more', () => {
  const dealt = (effect) => applySpell(spellOf(effect), 1, target(), { hurt: () => {} }, () => 0.99, { name: 'caster' }).damage;
  assert.equal(dealt(effectOf(20)), dealt(effectOf(20, 4, 0)), 'the same as Damage Health of the same magnitude');
  assert.ok(dealt(effectOf(20)) > 0);
  assert.ok(dealt(effectOf(60)) > dealt(effectOf(20)), 'the magnitude sets the damage');
  assert.equal(isDamageHealthEffect(effectOf(20)), true);
  assert.equal(isStoneThrowEffect(effectOf(20)), true);
  assert.equal(isStoneThrowEffect(effectOf(20, 4, 0)), false);
  assert.equal(throwsStone(spellOf(effectOf(20))), true);
  assert.equal(throwsStone(spellOf(effectOf(20, 4, 0))), false);
  assert.equal(throwsStone(null), false);
});

test('a stone harms another player as Damage does, in a duel and on a battlefield', () => {
  assert.ok(DUEL_SPELL_TYPES.has(STONE_THROW_TYPE));
  assert.equal(duelSpellOf(spellOf(effectOf(20)))?.effects.length, 1);
  assert.equal(pvpFirstEffect(spellOf(effectOf(20)))?.type, STONE_THROW_TYPE);
});

test("the Spell Maker sets 1 to 10 stones on a Stone's Throw alone; a spell made before stones throws one", () => {
  assert.deepEqual([STONE_COUNT_MIN, STONE_COUNT_MAX], [1, 10]);
  assert.equal(blankEffectSettings(STONE_THROW_KEY)[STONE_COUNT_FIELD], 1, "a new Stone's Throw throws one");
  assert.equal(STONE_COUNT_FIELD in blankEffectSettings('4,0'), false);
  assert.deepEqual(spinnerRange(STONE_COUNT_FIELD, STONE_THROW_KEY), [1, 10]);
  const made = buildCustomSpell({ slots: [{ type: 47, subType: 255, settings: { [STONE_COUNT_FIELD]: 4 } }], rangeType: 2, index: -7 });
  assert.equal(made.effects[0][STONE_COUNT_FIELD], 4);
  const bolt = buildCustomSpell({ slots: [{ type: 4, subType: 0, settings: { [STONE_COUNT_FIELD]: 4 } }], rangeType: 2, index: -8 });
  assert.equal(STONE_COUNT_FIELD in bolt.effects[0], false, 'Damage Health carries no stones');
  assert.deepEqual([stoneCountOf(effectOf(20)), stoneCountOf(stonesOf(20, 0)), stoneCountOf(stonesOf(20, 99)), stoneCountOf(stonesOf(20, 3.7))], [1, 1, 10, 3]);
  assert.deepEqual([stonesThrownBy(spellOf(stonesOf(20, 6))), stonesThrownBy(spellOf(effectOf(20, 4, 0))), stonesThrownBy(null)], [6, 0, 0]);
});

test('each stone carries the whole spell, so the spell and its effect cost as much again for each stone', () => {
  const one = calculateCastCost(spellOf(stonesOf(20, 1)), caster(), { online: false });
  const four = calculateCastCost(spellOf(stonesOf(20, 4)), caster(), { online: false });
  assert.ok(one.sp > 0 && one.gold > 0);
  assert.deepEqual([four.gold, four.sp], [one.gold * 4, one.sp * 4]);
  assert.deepEqual(calculateCastCost(spellOf(effectOf(20)), caster(), { online: false }), one, 'no stones named is one');
  const label = (stones) => editedEffectCost({ type: 47, subType: 255, settings: { magnitudeBaseLow: 20, magnitudeBaseHigh: 20, [STONE_COUNT_FIELD]: stones } }, caster());
  assert.deepEqual([label(3).gold, label(3).sp], [label(1).gold * 3, label(1).sp * 3], "the effect editor's own label too");
});

test('a made spell carries its stones on the act, in its key and on the server, and a stone count out of range is refused', () => {
  const spell = buildCustomSpell({ slots: [{ type: 47, subType: 255, settings: { [STONE_COUNT_FIELD]: 5 } }], rangeType: 2, index: -9 });
  const [row] = madeRows(spell);
  assert.equal(row.length, 14, 'the 13 numbers, and the stones');
  assert.equal(row[13], 5);
  assert.equal(madeRows(buildCustomSpell({ slots: [{ type: 4, subType: 0 }], rangeType: 2, index: -10 }))[0].length, 13, 'another effect sends 13');
  assert.equal(madeByMaker(spell), true);
  for (const bad of [0, 11, 2.5, '3']) assert.equal(madeByMaker({ ...spell, effects: [{ ...spell.effects[0], [STONE_COUNT_FIELD]: bad }, ...spell.effects.slice(1)] }), false, String(bad));
  assert.equal(madeStonesOk({ ...effectOf(20, 4, 0), [STONE_COUNT_FIELD]: 2 }), false, "stones only on a Stone's Throw");
  assert.equal(madeStonesOk(effectOf(20, 4, 0)), true);
  assert.equal(madeSpellHeld(spell)?.effects[0][STONE_COUNT_FIELD], 5, 'the server keeps them');
  const withStones = (stones) => spellKey({ ...spell, effects: [{ ...spell.effects[0], [STONE_COUNT_FIELD]: stones }] });
  assert.notEqual(withStones(2), withStones(3), 'a cast names its stones');
});

test("a spell holds one Stone's Throw: the maker's list offers no second, the act refuses one, and a saved spell keeps its first", () => {
  const stone = { type: STONE_THROW_TYPE, subType: 255 };
  const damage = { type: 4, subType: 0 };
  assert.equal(STONE_THROWS_PER_SPELL_MAX, 1);
  assert.ok(groupsOfferedBeside([null, null, null]).includes("Stone's Throw"));
  assert.ok(groupsOfferedBeside([damage, null, null]).includes("Stone's Throw"));
  assert.deepEqual(groupsOfferedBeside([stone, null, null]), spellMakerGroups().filter((group) => group !== "Stone's Throw"), 'every other group stays');
  assert.equal(effectJoins(damage, [damage, stone]), true, 'another effect may repeat, as in DFU');

  const stoneSlot = (stones) => ({ type: 47, subType: 255, settings: { [STONE_COUNT_FIELD]: stones } });
  const twice = buildCustomSpell({ slots: [stoneSlot(2), stoneSlot(7)], rangeType: 2, index: -11 });
  assert.equal(madeByMaker(twice), false, 'the spellMake act refuses a second');
  assert.equal(madeByMaker(buildCustomSpell({ slots: [stoneSlot(2), { type: 4, subType: 0 }], rangeType: 2, index: -12 })), true, 'beside another effect it stands');
  assert.deepEqual(madeSpellHeld(twice)?.effects.filter(isStoneThrowEffect).map((effect) => effect[STONE_COUNT_FIELD]), [2], 'a saved spell keeps its first');

  const maker = new SpellMakerWindow({ entity: { name: 'S', level: 1, stats: {}, skills: [50], maxMagicka: 40, goldPieces: 100000, items: [{ group: 'MiscItems', templateIndex: SPELLBOOK_TEMPLATE_INDEX }], spells: [] } });
  const pressAddEffect = () => maker.click(SPELL_MAKER_RECTS.addEffect[0] + 1, SPELL_MAKER_RECTS.addEffect[1] + 1);
  pressAddEffect();
  maker.picker.selectedIndex = maker.picker.items.indexOf("Stone's Throw");
  maker.picker.input('Enter');
  assert.ok(isStoneThrowEffect(maker.slots[0]) && maker.editor, "the first Stone's Throw goes into its editor");
  maker.editor = null;
  pressAddEffect();
  assert.equal(maker.picker.items.includes("Stone's Throw"), false, 'the window offers no second');
  assert.ok(maker.picker.items.includes('Damage'));
});

test('a stone is as wide as its magnitude: a quarter metre at the least, a metre at 100, never past 1.2 m, in whole centimetres', () => {
  assert.deepEqual([stoneSizeOf(0), stoneSizeOf(14), stoneSizeOf(100), stoneSizeOf(10000)], [STONE_SIZE_MIN_M, 0.5, 1, STONE_SIZE_MAX_M]);
  for (let magnitude = 1; magnitude < 200; magnitude++) {
    const size = stoneSizeOf(magnitude);
    assert.ok(size >= stoneSizeOf(magnitude - 1), `bigger or the same at ${magnitude}`);
    assert.equal(Math.round(size * CENTIMETRES_PER_METRE), Math.round(size * CENTIMETRES_PER_METRE * 1e6) / 1e6, `whole centimetres at ${magnitude}`);
  }
  assert.deepEqual(stoneVolleyOf(spellOf(stonesOf(14, 3)), 1), { count: 3, size: 0.5 });
  const growing = { ...stonesOf(4, 1), magnitudeLevelBase: 10, magnitudeLevelHigh: 10 };
  assert.ok(/** @type {any} */ (stoneVolleyOf(spellOf(growing), 20)).size > /** @type {any} */ (stoneVolleyOf(spellOf(growing), 1)).size, 'a caster of more levels throws bigger stones');
  assert.equal(stoneVolleyOf(spellOf(effectOf(20, 4, 0)), 1), null);
});

test('the first stone rises right of the aim and the second as far left, at eye height, thrown one after the other at the point under the crosshair', () => {
  const eye = [10, 1.6, -4];
  const [first, second] = stoneVolley(eye, [0, 0, 2], null, { count: 2, size: 0.5 });
  assert.deepEqual([first.from[1], second.from[1]], [1.6, 1.6], 'at eye height');
  assert.ok(Math.abs(bearingOf(eye, first.from) - 20) < 1e-6 && Math.abs(bearingOf(eye, second.from) + 20) < 1e-6, `${bearingOf(eye, first.from)}, ${bearingOf(eye, second.from)}`);
  assert.ok(Math.abs(lengthOf(first.from.map((value, axis) => value - eye[axis])) - 1.5) < 1e-9, 'three of its widths out');
  assert.deepEqual([first.hold, second.hold], [STONE_RISE_S, STONE_RISE_S + STONE_THROW_GAP_S]);
  const aimed = [10, 1.6, -4 + STONE_AIM_MAX_M];
  for (const launch of [first, second]) {
    assert.ok(Math.abs(lengthOf(launch.dir) - 1) < 1e-9, 'a unit throw');
    assert.ok(near(atDepth(launch.from, launch.dir, aimed[2]), aimed), 'at the point the aim names, in open air');
  }
  // A wall 6 m ahead: each stone is thrown at the point on it under the crosshair.
  const wall = { raycast: (/** @type {number[]} */ origin, /** @type {number[]} */ dir) => (dir[2] > 0 ? (2 - origin[2]) / dir[2] : Infinity) };
  for (const launch of stoneVolley([0, 1.6, -4], [0, 0, 1], wall, { count: 3, size: 0.5 })) assert.ok(near(atDepth(launch.from, launch.dir, 2), [0, 1.6, 2]));
});

test('a full volley of the biggest stones stands within 75 degrees of the aim, each clear of the next, thrown in turn', () => {
  const size = STONE_SIZE_MAX_M;
  const volley = stoneVolley([0, 1.6, 0], [1, 0, 0], null, { count: STONE_COUNT_MAX, size });
  assert.equal(volley.length, STONE_COUNT_MAX);
  volley.forEach((launch, order) => {
    const bearing = (Math.atan2(-launch.from[2], launch.from[0]) * 180) / Math.PI;
    assert.ok(Math.abs(bearing) <= 75 + 1e-6, `stone ${order} at ${bearing} degrees`);
    assert.equal(Math.sign(bearing), order % 2 === 0 ? 1 : -1, 'right, then left, in turn');
    assert.equal(launch.from[1], 1.6);
    assert.ok(Math.abs(launch.hold - (STONE_RISE_S + order * STONE_THROW_GAP_S)) < 1e-9);
    for (const other of volley.slice(order + 1)) assert.ok(lengthOf(launch.from.map((value, axis) => value - other.from[axis])) >= size * 1.25 - 1e-6, 'a stone and a quarter apart');
  });
});

test('a stone rises short of a wall nearer than its place, and a look at the feet throws it down at them', () => {
  const close = { raycast: () => 1 };
  const [risen] = stoneVolley([0, 1.6, 0], [0, 0, 1], close, { count: 1, size: 0.5 });
  assert.ok(Math.abs(Math.hypot(risen.from[0], risen.from[2]) - (1 - 0.35)) < 1e-9, 'kept off the wall by half its width and a hand');
  assert.equal(risen.from[1], 1.6, 'at eye height');
  const floor = { raycast: (/** @type {number[]} */ origin, /** @type {number[]} */ dir) => (dir[1] < 0 ? origin[1] / -dir[1] : Infinity) };
  const [launch] = stoneVolley([0, 1.6, 0], [0, -1, 0.2], floor, { count: 1, size: 0.5 });
  const landsAt = launch.from.map((value, axis) => value + launch.dir[axis] * (launch.from[1] / -launch.dir[1]));
  assert.ok(near(landsAt, [0, 0, 0.32]), `down onto the floor under the crosshair (${landsAt})`);
});

test('a volley meets at the body under the crosshair, the nearest of them, and never at one beside the aim, behind it or past a wall', () => {
  const eye = [0, 1.6, 0];
  const foe = (z, x = 0) => ({ dead: false, ai: { feet: [x, 0, z], height: 1.8, radius: 0.4 } });
  assert.ok(near(stoneAimPoint(eye, [0, 0, 1], null, [foe(12), foe(6)]), [0, 1.6, 6]), 'the nearer foe');
  assert.ok(near(stoneAimPoint(eye, [0, 0, 1], null, [foe(6, 3)]), [0, 1.6, STONE_AIM_MAX_M]), 'a foe beside the aim is not aimed at');
  assert.ok(near(stoneAimPoint(eye, [0, 0, 1], null, [{ ...foe(6), dead: true }]), [0, 1.6, STONE_AIM_MAX_M]), 'nor a dead one');
  assert.ok(near(stoneAimPoint(eye, [0, 0, -1], null, [foe(6)]), [0, 1.6, -STONE_AIM_MAX_M]), 'nor one behind');
  const wall = { raycast: (/** @type {number[]} */ origin, /** @type {number[]} */ dir) => (dir[2] > 0 ? (4 - origin[2]) / dir[2] : Infinity) };
  assert.ok(near(stoneAimPoint(eye, [0, 0, 1], wall, [foe(6)]), [0, 1.6, 4]), 'a foe behind a wall is not aimed at');
  for (const launch of stoneVolley(eye, [0, 0, 1], null, { count: STONE_COUNT_MAX, size: 1 }, [foe(8)])) assert.ok(near(atDepth(launch.from, launch.dir, 8), [0, 1.6, 8]), 'every stone at the foe');
});

test('the game server holds each stone while it rises, then flies the volley from its risen places by the same law', () => {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const collider = colliderOfPlace({ v: 1, room: 'dungeon:stone', buckets: [{ key: 'floor', tris: floor }] });
  const flights = new Flights({ collider });
  const foe = { dead: false, ai: { feet: [0, 0, 1.5], height: 1.8, radius: 0.45 }, trail: null, trailN: 0 };
  const struck = [];
  const held = flights.launch({ owner: 'seat', from: [0, 1.2, 0], dir: [0, 0, 1], speed: MISSILE_SPEED, vs: VS_FOES, swept: false, hold: STONE_RISE_S, onHit: (_flight, _kind, body) => (struck.push(body), true) });
  for (let tick = 0; tick < 8; tick++) flights.step(TICK_S, [foe], []);
  assert.deepEqual([held.pos, struck.length], [[0, 1.2, 0], 0], 'it waits where it rose, meeting nothing');
  for (let tick = 0; tick < 3; tick++) flights.step(TICK_S, [foe], []);
  assert.deepEqual(struck, [foe], 'then it is thrown, and strikes');
  // The door the room's casts fly through: each stone from its risen place, any other spell from the eye.
  assert.equal(FLIGHTS_PER_OWNER_MAX, STONE_COUNT_MAX, 'a seat may have a full volley in the air');
  const room = new Flights({ collider });
  const door = spellFlight(room);
  const eye = [0, 1.6, -5];
  const bodies = [{ dead: false, ai: { feet: [0, 0, 5], height: 1.8 } }];
  const spell = spellOf(stonesOf(20, 3));
  const first = door.spell({ seat: 'seat', shot: { spell, level: 4, from: eye, dir: [0, 0, 1] }, land: () => {}, bodies });
  const expected = stoneVolley(eye, [0, 0, 1], collider, /** @type {any} */ (stoneVolleyOf(spell, 4)), bodies);
  assert.deepEqual(room.live.map((flight) => [flight.pos, flight.hold]), expected.map((launch) => [launch.from, launch.hold]));
  assert.deepEqual([first?.dir, first?.hold], [expected[0].dir, STONE_RISE_S]);
  const bolt = door.spell({ seat: 'seat', shot: { spell: spellOf(effectOf(20, 4, 0)), from: eye, dir: [0, 0, 1] }, land: () => {} });
  assert.deepEqual([bolt?.from, bolt?.hold], [eye, 0]);
});

test("a stone's landing in a cell or a building names its throw and the held foe it reached; anything else is refused", () => {
  assert.deepEqual(readGsStone({ t: 'stone', n: 3, i: 7 }), { n: 3, i: 7 });
  assert.deepEqual(readGsStone({ t: 'stone', n: GS_CAST_N_MAX, i: GS_LOOT_NUMBER_MAX }), { n: GS_CAST_N_MAX, i: GS_LOOT_NUMBER_MAX });
  for (const bad of [{ n: GS_CAST_N_MAX + 1, i: 1 }, { n: 1, i: GS_LOOT_NUMBER_MAX + 1 }, { n: -1, i: 1 }, { n: 1, i: 1.5 }, { n: 1 }, { i: 1 }, null]) assert.equal(readGsStone(bad), null, JSON.stringify(bad));
});

test("a pose carries a cast's stones as `cs` and their width as `cz`, left out when there are none; the saddle's cannons throw none", () => {
  assert.equal(POSE_STONES_MAX, STONE_COUNT_MAX, "the wire's own bound is the Spell Maker's");
  assert.equal(POSE_STONE_CM_MAX, STONE_SIZE_MAX_M * CENTIMETRES_PER_METRE);
  const base = { x: 0, y: 0, z: 0, yaw: 0, pitch: 0 };
  const thrown = { ...base, ...stonePoseFields({ count: 3, size: 0.64 }) };
  assert.deepEqual([validPose(thrown)?.cs, validPose(thrown)?.cz], [3, 64]);
  assert.deepEqual(stonePoseFields(null), { cs: 0, cz: 0 });
  assert.deepEqual([validPose(base)?.cs, validPose(base)?.cz], [0, 0], 'an older pose: no stones');
  assert.deepEqual([validPose({ ...base, cs: 11 })?.cs, validPose({ ...base, cz: 121 })?.cz, validPose({ ...base, cs: 1.5 })?.cs], [10, 120, 1], 'held to the bounds, in whole numbers');
  assert.deepEqual([validPose({ ...base, cs: -1 })?.cs, validPose({ ...base, cz: 'x' })?.cz], [0, 0], 'a broken one is none');
  assert.deepEqual([POSE_DEFAULTS.cs, POSE_DEFAULTS.cz], [0, 0]);
  const slim = slimPose(validPose(base) ?? {});
  assert.equal('cs' in slim || 'cz' in slim, false, 'no stones are left off the second wire');
  assert.deepEqual(slimPose(validPose(thrown) ?? {}), { ...slim, cs: 3, cz: 64 });
  const drawn = lerpPose(validPose(base), validPose(thrown), 0.5);
  assert.deepEqual([drawn.cs, drawn.cz], [3, 64], 'drawn whole');
  assert.deepEqual(stonesOfPose(validPose(thrown)), { count: 3, size: 0.64 });
  assert.deepEqual(stonesOfPose({ cs: 2, cz: 0 }), { count: 2, size: null }, 'a pose with no width: the engine picks one');
  assert.equal(stonesOfPose(validPose(base)), null);
  const volley = { count: 2, size: 0.5 };
  assert.equal(dragonWireCast({ n: 3, rangeType: 2, element: 4, stone: volley }).stone, volley);
  assert.equal(dragonWireCast({ n: 3, rangeType: 2, element: 4 }).stone, null);
});

/** The stone's shipped files, read from public/. */
const shipped = async (/** @type {string} */ path) => new Uint8Array(readFileSync(new URL(`../../public/${path}`, import.meta.url)));
/** A colour map decoded to two by two: the test reads no JPEG. */
const decodedTwoByTwo = async () => ({ width: 2, height: 2, data: new Uint8Array(16).fill(128) });

test("the stone is Poly Haven's Moon Rock 02 as shipped, centred, a unit wide, its texture rows the port's", async () => {
  const art = await loadStoneArt(shipped, decodedTwoByTwo);
  const { positions, uvs, indices, subMeshes } = art.mesh;
  const low = [Infinity, Infinity, Infinity];
  const high = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < positions.length; i++) {
    low[i % 3] = Math.min(low[i % 3], positions[i]);
    high[i % 3] = Math.max(high[i % 3], positions[i]);
  }
  assert.ok(low.every((value, axis) => Math.abs(value + high[axis]) < 1e-6), 'centred on its middle');
  assert.ok(Math.abs(Math.max(...high.map((value, axis) => value - low[axis])) - 1) < 1e-6, 'a unit wide');
  assert.equal(indices.length, 9912);
  assert.ok(indices instanceof Uint32Array);
  assert.deepEqual([subMeshes[0].textureArchive, subMeshes[0].textureRecord, subMeshes[0].primitiveCount], [STONE_TEXTURE.archive, STONE_TEXTURE.record, 3304]);
  const files = new Map([[STONE_ART_FILES.geometry, await shipped(`${STONE_ART_FOLDER}${STONE_ART_FILES.geometry}`)]]);
  for (const map of ['textures/moon_rock_02_nor_gl_1k.jpg', 'textures/moon_rock_02_arm_1k.jpg', STONE_ART_FILES.colourMap]) files.set(map, new Uint8Array(0));
  const [baked] = bakeGltf(readGltf(await shipped(`${STONE_ART_FOLDER}${STONE_ART_FILES.gltf}`), { files }), { split: 'whole' });
  assert.ok(Math.abs(uvs[1] - (1 - (baked.mesh?.uvs[1] ?? NaN))) < 1e-6, "the glTF's v turned to the port's bottom-up rows");
  assert.deepEqual([art.colours.width, art.colours.height], [2, 2]);
});

/** Where a baked file's header holds its channels, its rate and its bits (tools/sndify.mjs writeWav8). */
const WAV_CHANNELS_AT = 22;
const WAV_RATE_AT = 24;
const WAV_BITS_AT = 34;

test("each stone sound is a Freesound take baked to DAGGER.SND's format, and one under CC BY is credited on the About screen", async () => {
  const { STONE_SOUND_PICKS } = await import('../../tools/stoneSfxInstall.mjs');
  const { CREDITS } = await import('../../src/ui/credits.js');
  assert.deepEqual(STONE_SOUND_PICKS.map((pick) => pick.file), ['stone-rise.wav', 'stone-throw.wav', 'stone-crack.wav', 'stone-crumble.wav']);
  const sources = readFileSync(new URL('../../public/sfx/SOURCES.md', import.meta.url), 'utf8');
  for (const pick of STONE_SOUND_PICKS) {
    assert.ok(['CC0', 'CC BY 4.0'].includes(pick.license), `${pick.file}: a license the game can carry`);
    const sourceRow = sources.split('\n').find((line) => line.startsWith(`| \`${pick.file}\` |`));
    assert.ok(sourceRow?.includes(pick.page) && sourceRow.includes(pick.author), `${pick.file}: its SOURCES.md row names its page and author`);
    const wave = readFileSync(new URL(`../../public/sfx/${pick.file}`, import.meta.url));
    assert.deepEqual([wave.readUInt16LE(WAV_CHANNELS_AT), wave.readUInt32LE(WAV_RATE_AT), wave.readUInt16LE(WAV_BITS_AT)], [1, 11025, 8], `${pick.file}: 11025 Hz 8-bit mono`);
    if (pick.license === 'CC0') continue;
    const credit = CREDITS.builtOn.find((row) => row.link === pick.page);
    assert.ok(credit, `${pick.file}: the About screen does not credit ${pick.page}`);
    assert.equal(credit.author, pick.author);
    assert.match(credit.terms, /CC BY 4\.0/);
  }
});

/** A stone engine on a renderer that records each mesh it draws: its place, and its scale (its matrix's first column). */
function drawnStones() {
  const drawn = [];
  const renderer = {
    uploadTexture: () => {},
    createMesh: (/** @type {any} */ mesh) => ({ mesh }),
    drawMesh: (/** @type {any} */ mesh, /** @type {Float32Array} */ matrix) => drawn.push([matrix[12], matrix[13], matrix[14], Math.hypot(matrix[0], matrix[1], matrix[2])]),
  };
  const stones = createStoneThrowFx({ renderer, audio: null, collider: null, groundUnder: () => 0, fetchBytes: shipped, decodeImage: decodedTwoByTwo, random: () => 0.5 });
  return { drawn, stones };
}

test('a stone rises out of the ground, is drawn while it rises and flies, and breaks into chips where it lands', async () => {
  const { drawn, stones } = drawnStones();
  const [flight] = stones.volleyOf([0, 1.6, 0], [0, 0, 1], { count: 1, size: STONE_SIZE_DEFAULT_M });
  const missile = { age: 0, dead: false, ...flight };
  assert.equal(missile.pos[1], 1.6);
  assert.equal(missile.hold, STONE_RISE_S);
  assert.equal(missile.stone.ground[1], -STONE_SIZE_DEFAULT_M * STONE_BURIED_SHARE, 'torn from under the ground');
  for (let wait = 0; wait < 50 && stones.draw([missile]) === 0; wait++) await new Promise((resolve) => setTimeout(resolve, 10));
  drawn.length = 0;
  assert.equal(stones.draw([missile]), 6, 'the stone and the five chips torn up with it');
  assert.ok(drawn[0][1] < 0, 'at the start of its rise, under the ground');
  missile.age = STONE_RISE_S;
  stones.step(TICK_S, [missile]);
  assert.equal(missile.stone.thrown, true, 'thrown once it has risen');
  drawn.length = 0;
  stones.draw([missile]);
  assert.ok(near(drawn[0].slice(0, 3), missile.pos), 'then drawn where it flies');
  stones.shatter(missile, [0, 1, 9]);
  assert.equal(stones.draw([missile]), 14, 'broken: no stone, nine chips more');
  for (let tick = 0; tick < 60; tick++) stones.step(TICK_S, [missile]);
  assert.equal(stones.draw([missile]), 0, 'the chips are gone in time');
  stones.clear();
});

test('a volley tears up each of its stones, drawn at its own width, each held for its turn; a bigger stone tears up more chips', async () => {
  const { drawn, stones } = drawnStones();
  const missiles = stones.volleyOf([0, 1.6, 0], [0, 0, 1], { count: 3, size: 1 }).map((flight) => ({ age: STONE_RISE_S, dead: false, ...flight }));
  assert.deepEqual(missiles.map((missile) => missile.hold), [0, 1, 2].map((order) => STONE_RISE_S + order * STONE_THROW_GAP_S));
  assert.equal(missiles[0].stone.ground[1], -STONE_BURIED_SHARE, 'a metre-wide stone is torn from deeper');
  for (let wait = 0; wait < 50 && stones.draw(missiles) === 0; wait++) await new Promise((resolve) => setTimeout(resolve, 10));
  drawn.length = 0;
  assert.equal(stones.draw(missiles), 3 + 3 * 10, 'three stones, and ten chips torn up with each: twice the chips of a stone half as wide');
  assert.ok(drawn.slice(0, 3).every((stone) => Math.abs(stone[3] - 1) < 1e-6), 'each a metre wide');
  stones.step(TICK_S, missiles);
  assert.deepEqual(missiles.map((missile) => missile.stone.thrown), [true, false, false], 'the first thrown, the rest still held');
  stones.clear();
});

test("a cast of Stone's Throw raises its stones, then throws each at the foe under the crosshair, and each hurts it", () => {
  const foe = { dead: false, ai: { feet: [0, 0, 8] }, entity: { level: 1, health: 4000, maxHealth: 4000, magicka: 0, maxMagicka: 0, skills: new Array(40).fill(30), stats: { willpower: 30 }, career: {}, activeEffects: [] } };
  const player = { isPlayer: true, level: 10, health: 500, maxHealth: 500, maxMagicka: 5000, magicka: 5000, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0), stats: { intelligence: 50, willpower: 50, endurance: 50 }, career: {}, activeEffects: [] };
  const sinks = { heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
  const hurts = [];
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({ origin: null }), destroyBillboardBatch: () => {} },
    audio: { playOneShot() {}, play3d() {}, playOneShotId() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => ({ width: 16, height: 16 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 }),
    uploadRecord: () => {}, uploadRecordFrame: () => {}, collider: { raycast: () => Infinity, heightAt: () => 0 }, playerEntity: player,
    playerSinks: { ...sinks, hurt() {}, say() {} }, say: () => {}, surfacePlayer() {},
    foes: () => [foe], foeSinks: () => ({ ...sinks, hurt: (/** @type {number} */ n) => { hurts.push(n); } }),
    absorbCtx: () => ({ inside: false, day: true }), rolls: () => 0.99,
  });
  magic.setReadied(spellOf(stonesOf(30, 3)));
  magic.castInput([0, 1.6, 0], [0, 0, 1]);
  assert.equal(magic.missileCount(), 3, 'the three stones are up');
  for (let t = 0; t < STONE_RISE_S - TICK_S; t += 1 / 60) magic.update(1 / 60, [0, 0, 0]);
  assert.equal(hurts.length, 0, 'they meet nothing while they rise');
  for (let t = 0; t < 2 && magic.missileCount() > 0; t += 1 / 60) magic.update(1 / 60, [0, 0, 0]);
  assert.equal(magic.missileCount(), 0, 'thrown, each struck');
  assert.equal(hurts.length, 3, 'and each hurt the foe');
  magic.destroy();
});
