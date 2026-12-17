// @ts-check
// Stone's Throw: a Destruction effect of the port's own (47,255), made in the Spell Maker with a magnitude. Its cast
// tears a stone out of the ground beside the caster, raises it to eye height, and throws it at the crosshair; it
// lands as Damage Health. The client draws it, and the game server flies it by the same launch law.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { effectByKey, spellMakerGroups, portEffectDescription } from '../../src/systems/spell/spellEffects.js';
import { allowedTargetsOf, allowedElementsOf, updateAllowedButtons, TARGET_FLAGS, ELEMENT_FLAGS } from '../../src/systems/spell/spellMaker.js';
import { EFFECT_COST_TABLE, effectSchool } from '../../src/systems/spellcost.js';
import { SKILLS } from '../../src/systems/skills.js';
import { applySpell } from '../../src/systems/effects.js';
import { STONE_THROW_TYPE, isStoneThrowEffect, throwsStone, isDamageHealthEffect, MISSILE_SPEED } from '../../src/systems/spellcast.js';
import { stoneLaunch, stoneRisePoint, STONE_RISE_S, STONE_AHEAD_M, STONE_SIDE_M, STONE_WALL_GAP_M, STONE_AIM_MAX_M } from '../../src/systems/spell/stoneThrow.js';
import { duelSpellOf, DUEL_SPELL_TYPES } from '../../src/combat/duelCombat.js';
import { pvpFirstEffect } from '../../src/combat/siegeCombat.js';
import { validPose, slimPose, POSE_DEFAULTS } from '../../src/net/wire.js';
import { lerpPose } from '../../src/net/online.js';
import { dragonWireCast } from '../../src/systems/staffDragon.js';
import { Flights, VS_FOES } from '../../game-server/src/missiles.js';
import { spellFlight } from '../../game-server/src/spellFlight.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { createStoneThrowFx, loadStoneArt, STONE_ART_FOLDER, STONE_ART_FILES, STONE_TEXTURE, STONE_SIZE_M } from '../../src/scenes/stoneThrowFx.js';
import { readGltf, bakeGltf } from '../../src/poi/gltfImport.js';
import { createPlayerMagic } from '../../src/scenes/hostMagic.js';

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
/** A made spell, Single Target at Range, Magic. */
const spellOf = (effect) => ({ name: 'Made', element: 4, rangeType: 2, icon: 0, index: -1, effects: [effect] });
/** A foe with no wards. */
const target = () => ({ maxMagicka: 0, magicka: 0, level: 1, skills: new Array(40).fill(50), stats: { intelligence: 50, willpower: 50 } });
/** The length of a vector. */
const lengthOf = (vector) => Math.hypot(vector[0], vector[1], vector[2]);
/** Whether two points stand within a millimetre. */
const near = (a, b) => a.every((value, axis) => Math.abs(value - b[axis]) < 1e-3);
const TICK_S = 0.05;

test("Stone's Throw is a Destruction effect the Spell Maker offers, set by its magnitude alone, with its own book text", () => {
  const row = effectByKey('47,255');
  assert.ok(row, 'in the registry');
  assert.equal(row.name, "Stone's Throw");
  assert.deepEqual([row.magnitude, row.duration, row.chance], [true, false, false], 'its magnitude, nothing else');
  assert.deepEqual([row.craftable, row.ported], [true, true]);
  assert.ok(spellMakerGroups().includes("Stone's Throw"), 'in the group picker');
  assert.equal(portEffectDescription('47,255')?.[0], "Stone's Throw");
  assert.equal(effectSchool({ type: 47, subType: 255 }), SKILLS.Destruction);
  assert.deepEqual(EFFECT_COST_TABLE['47,255'], EFFECT_COST_TABLE['4,0'], "priced as Damage Health, which it lands as");
});

test("Stone's Throw is cast at a single target at range, and saves as Magic", () => {
  assert.equal(allowedTargetsOf(47, 255), TARGET_FLAGS.SingleTargetAtRange);
  assert.equal(allowedElementsOf(47, 255), ELEMENT_FLAGS.Magic);
  assert.deepEqual(updateAllowedButtons([{ type: 47, subType: 255 }]), { targets: TARGET_FLAGS.SingleTargetAtRange, elements: ELEMENT_FLAGS.Magic, forced: false });
  assert.equal(updateAllowedButtons([{ type: 47, subType: 255 }, { type: 4, subType: 0 }]).targets, TARGET_FLAGS.SingleTargetAtRange, 'beside Damage Health, still one target at range');
  assert.equal(updateAllowedButtons([{ type: 47, subType: 255 }, { type: 46, subType: 255 }]).targets, 0, 'never with a caster-only effect');
});

test("a stone deals its magnitude as Damage Health does, and a bigger magnitude deals more", () => {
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

test('the stone rises ahead and right of the eye at eye height, and is thrown at the point under the crosshair', () => {
  const eye = [10, 1.6, -4];
  const launch = stoneLaunch(eye, [0, 0, 2], null);
  assert.ok(near(launch.from, [10 + STONE_SIDE_M, 1.6, -4 + STONE_AHEAD_M]), JSON.stringify(launch.from));
  assert.equal(launch.hold, STONE_RISE_S);
  const target = [10, 1.6, -4 + STONE_AIM_MAX_M];
  const toTarget = target.map((value, axis) => value - launch.from[axis]);
  assert.ok(near(launch.dir, toTarget.map((value) => value / lengthOf(toTarget))), 'at the point the aim names, in open air');
  assert.ok(Math.abs(lengthOf(launch.dir) - 1) < 1e-9, 'a unit throw');
  // A wall 6 m ahead: the stone is thrown at the point on it under the crosshair.
  const wall = { raycast: (/** @type {number[]} */ origin, /** @type {number[]} */ dir) => (dir[2] > 0 ? (2 - origin[2]) / dir[2] : Infinity) };
  const atWall = stoneLaunch([0, 1.6, -4], [0, 0, 1], wall);
  const hit = [0, 1.6, 2];
  const seen = hit.map((value, axis) => atWall.from[axis] + atWall.dir[axis] * ((2 - atWall.from[2]) / atWall.dir[2]));
  assert.ok(near(seen, hit), `the throw meets the wall at the crosshair (${seen})`);
});

test('the stone rises short of a wall nearer than its place, and a look at the feet throws it down at them', () => {
  const close = { raycast: () => 1 };
  const risen = stoneRisePoint([0, 1.6, 0], [0, 0, 1], close);
  assert.ok(Math.abs(Math.hypot(risen[0], risen[2]) - (1 - STONE_WALL_GAP_M)) < 1e-9, 'kept off the wall');
  assert.equal(risen[1], 1.6, 'at eye height');
  const floor = { raycast: (/** @type {number[]} */ origin, /** @type {number[]} */ dir) => (dir[1] < 0 ? origin[1] / -dir[1] : Infinity) };
  const down = [0, -1, 0.2];
  const launch = stoneLaunch([0, 1.6, 0], down, floor);
  const landsAt = launch.from.map((value, axis) => value + launch.dir[axis] * (launch.from[1] / -launch.dir[1]));
  assert.ok(near(landsAt, [0, 0, 0.32]), `down onto the floor under the crosshair (${landsAt})`);
});

test('the game server holds a stone while it rises, then flies it from its risen place by the same law', () => {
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
  // The door the room's casts fly through: a stone from its risen place, any other spell from the eye.
  const door = spellFlight(new Flights({ collider }));
  const eye = [0, 1.6, -5];
  const stone = door.spell({ seat: 'seat', shot: { spell: spellOf(effectOf(20)), from: eye, dir: [0, 0, 1] }, land: () => {} });
  const expected = stoneLaunch(eye, [0, 0, 1], collider);
  assert.deepEqual([stone?.from, stone?.dir, stone?.hold], [expected.from, expected.dir, STONE_RISE_S]);
  const bolt = door.spell({ seat: 'seat', shot: { spell: spellOf(effectOf(20, 4, 0)), from: eye, dir: [0, 0, 1] }, land: () => {} });
  assert.deepEqual([bolt?.from, bolt?.hold], [eye, 0]);
});

test("a pose carries a cast's stone as `cs`, left out when there is none; the saddle's cannons throw none", () => {
  const base = { x: 0, y: 0, z: 0, yaw: 0, pitch: 0 };
  assert.equal(validPose({ ...base, cs: 1 })?.cs, 1);
  assert.equal(validPose(base)?.cs, 0, 'an older pose: no stone');
  assert.equal(validPose({ ...base, cs: 2 })?.cs, 0, 'only 1 is a stone');
  assert.equal(POSE_DEFAULTS.cs, 0);
  assert.equal('cs' in slimPose(validPose(base) ?? {}), false, 'no stone is left off the second wire');
  assert.equal(slimPose(validPose({ ...base, cs: 1 }) ?? {}).cs, 1);
  assert.equal(lerpPose(validPose(base), validPose({ ...base, cs: 1 }), 0.5).cs, 1, 'drawn whole');
  assert.equal(dragonWireCast({ n: 3, rangeType: 2, element: 4, stone: true }).stone, true);
  assert.equal(dragonWireCast({ n: 3, rangeType: 2, element: 4 }).stone, false);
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

test('the stone rises out of the ground, is drawn while it rises and flies, and breaks into chips where it lands', async () => {
  const drawn = [];
  const renderer = {
    uploadTexture: () => {},
    createMesh: (/** @type {any} */ mesh) => ({ mesh }),
    drawMesh: (/** @type {any} */ mesh, /** @type {Float32Array} */ matrix) => drawn.push([matrix[12], matrix[13], matrix[14], matrix[0]]),
  };
  const stones = createStoneThrowFx({ renderer, audio: null, collider: null, groundUnder: () => 0, fetchBytes: shipped, decodeImage: decodedTwoByTwo, random: () => 0.5 });
  const missile = { age: 0, dead: false, ...stones.launchOf([0, 1.6, 0], [0, 0, 1]) };
  assert.ok(near(missile.pos, [STONE_SIDE_M, 1.6, STONE_AHEAD_M]));
  assert.equal(missile.hold, STONE_RISE_S);
  assert.equal(missile.stone.ground[1], -STONE_SIZE_M * 0.6, 'torn from under the ground');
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

test("a cast of Stone's Throw holds its stone while it rises, then throws it at the foe under the crosshair, and hurts it", () => {
  const foe = { dead: false, ai: { feet: [0, 0, 8] }, entity: { level: 1, health: 400, maxHealth: 400, magicka: 0, maxMagicka: 0, skills: new Array(40).fill(30), stats: { willpower: 30 }, career: {}, activeEffects: [] } };
  const player = { isPlayer: true, level: 10, health: 500, maxHealth: 500, maxMagicka: 500, magicka: 500, skills: new Array(40).fill(50), skillUses: new Array(40).fill(0), stats: { intelligence: 50, willpower: 50, endurance: 50 }, career: {}, activeEffects: [] };
  const sinks = { heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
  let hurt = 0;
  const magic = createPlayerMagic({
    renderer: { createBillboardBatch: () => ({ origin: null }), destroyBillboardBatch: () => {} },
    audio: { playOneShot() {}, play3d() {}, playOneShotId() {}, play3dId() {} },
    getTexture: async () => ({ getSize: () => ({ width: 16, height: 16 }), getScale: () => ({ width: 0, height: 0 }), recordCount: 8, getFrameCount: () => 1 }),
    uploadRecord: () => {}, uploadRecordFrame: () => {}, collider: { raycast: () => Infinity, heightAt: () => 0 }, playerEntity: player,
    playerSinks: { ...sinks, hurt() {}, say() {} }, say: () => {}, surfacePlayer() {},
    foes: () => [foe], foeSinks: () => ({ ...sinks, hurt: (/** @type {number} */ n) => { hurt += n; } }),
    absorbCtx: () => ({ inside: false, day: true }), rolls: () => 0.99,
  });
  magic.setReadied(spellOf(effectOf(30)));
  magic.castInput([0, 1.6, 0], [0, 0, 1]);
  assert.equal(magic.missileCount(), 1, 'the stone is up');
  for (let t = 0; t < STONE_RISE_S - TICK_S; t += 1 / 60) magic.update(1 / 60, [0, 0, 0]);
  assert.equal(hurt, 0, 'it meets nothing while it rises');
  for (let t = 0; t < 1 && magic.missileCount() > 0; t += 1 / 60) magic.update(1 / 60, [0, 0, 0]);
  assert.equal(magic.missileCount(), 0, 'thrown, it struck');
  assert.ok(hurt > 0, 'and hurt the foe');
  magic.destroy();
});
