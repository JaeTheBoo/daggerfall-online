// Online a body carries its own parts and its ground's herb, and no random plant or creature part; a dungeon pile's
// plants are its ground's herbs. Offline both keep Daggerfall Unity's loot. Rolled through the room's own roll
// (scenes/roomBaseRoll.js), which the game server and every page share.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { rollContainerBase, lootPlace } from '../../src/scenes/roomBaseRoll.js';
import { generateRandomLoot, DUNGEON_LOOT_KEYS } from '../../src/systems/loot/loot.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { makeEnemyEntity } from '../../src/characters/enemy/enemyEntity.js';
import { spawnEnemyLoot } from '../../src/scenes/hostCombat.js';
import { MOBILE_TYPES as M } from '../../src/characters/mobile/mobileTypes.js';
import { regionOfTheatre, CLIMATES } from '../../src/formats/mapsTables.js';
import { herbTableAt } from '../../src/net/nodeLaw.js';
import { REGIONAL_DEFAULTS } from '../../src/net/regionalNodes.js';

const ROOM_LEVEL = 20;
const BODIES = 60;
const CORKBULB = 745;
const MORROWIND = regionOfTheatre(4);
/** A dungeon under Morrowind's swamps, and the herbs that grow there. */
const SWAMP = { climate: CLIMATES.Swamp, region: MORROWIND };
const SWAMP_HERBS = new Set((herbTableAt(CLIMATES.Swamp, MORROWIND, true) ?? []).map((entry) => entry.herb));
const CREATURE_GROUPS = new Set(['CreatureIngredients1', 'CreatureIngredients2', 'CreatureIngredients3']);
const PLANT_GROUPS = new Set(['PlantIngredients1', 'PlantIngredients2']);
const RANDOM_GROUPS = new Set([...CREATURE_GROUPS, ...PLANT_GROUPS]);
const career = () => ({ strength: 50, intelligence: 50, willpower: 50, agility: 50, endurance: 50, personality: 50, speed: 50, luck: 50, attackModifierFlags: 0 });
const roomTerms = { g: 1, lv: ROOM_LEVEL, n: 1, tm: 1_800_000_000_000 };
/** A dungeon type whose piles roll plants (key N: P1 and P2 at 5 a level). */
const PLANT_DUNGEON = DUNGEON_LOOT_KEYS.indexOf('N');

/** Runs `run` as an online page. @template T @param {() => T} run @returns {T} */
function online(run) {
  const had = Object.getOwnPropertyDescriptor(globalThis, 'location');
  Object.defineProperty(globalThis, 'location', { value: { search: '?online' }, configurable: true, writable: true });
  try {
    return run();
  } finally {
    if (had) Object.defineProperty(globalThis, 'location', had);
    else delete globalThis.location;
  }
}

/** The room's place on `ground`, its tables the code's own, each time it asks them kept in `asked`.
 *  @param {any} ground @param {number[]} [asked] */
const placeOn = (ground, asked = []) => ({
  ...lootPlace({ location: { regionIndex: MORROWIND, mapTableData: { dungeonType: PLANT_DUNGEON } } }),
  ground,
  tablesAt: (/** @type {number} */ ms) => (asked.push(ms), REGIONAL_DEFAULTS),
});

/** Every item of BODIES bodies of `kind` rolled as the room on `ground`. @param {number} kind @param {any} ground */
function bodies(kind, ground) {
  const place = placeOn(ground);
  const items = [];
  for (let i = 0; i < BODIES; i++) {
    const entity = makeEnemyEntity(kind, ENEMY_BASICS[kind], career(), ROOM_LEVEL, () => 0.5);
    items.push(...rollContainerBase(place, { foe: { entity, mobileType: kind, src: {} } }, `body:${kind}:${i}`, roomTerms).items);
  }
  return items;
}

/** Every item of BODIES piles rolled as the room on `ground`. @param {any} ground */
function piles(ground, asked = []) {
  const place = placeOn(ground, asked);
  const items = [];
  for (let i = 0; i < BODIES; i++) items.push(...rollContainerBase(place, { pile: { stopKey: null } }, `pile:${i}`, roomTerms).items);
  return items;
}

const randomParts = (items) => items.filter((item) => RANDOM_GROUPS.has(item.group));
const ofTemplate = (items, template) => items.filter((item) => item.templateIndex === template);
/** The herbs of the swamp's among `items`. */
const swampHerbs = (items) => items.filter((item) => SWAMP_HERBS.has(item.templateIndex));
/** The plants among `items` that are no herb of the swamp's: a random plant. */
const otherPlants = (items) => items.filter((item) => PLANT_GROUPS.has(item.group) && !SWAMP_HERBS.has(item.templateIndex));

test("the loot roll's own: a body that carries its own parts mints no random plant or creature part, and a pile's plant is its ground's draw (mutants: the creature tiers left open; the plants left open; the draw unread)", () => {
  const matrix = { MinGold: 0, MaxGold: 0, WP: 0, AM: 0, C1: 100, C2: 100, C3: 100, P1: 100, P2: 100, M1: 0, M2: 0, MI: 0, CL: 0, BK: 0, RL: 0 };
  const who = { level: 1, gender: 'male' };
  assert.ok(randomParts(generateRandomLoot(matrix, who, () => 0)).length >= 5, 'every tier mints offline');
  assert.deepEqual(generateRandomLoot(matrix, who, () => 0, { ownParts: true }), []);
  const drawn = generateRandomLoot(matrix, who, () => 0, { plantDraw: () => ({ group: 'UselessItems2', templateIndex: CORKBULB }) });
  assert.deepEqual(
    drawn.filter((item) => item.group.startsWith('Plant') || item.templateIndex === CORKBULB).map((item) => item.templateIndex),
    drawn.filter((item) => item.templateIndex === CORKBULB).map(() => CORKBULB),
  );
  assert.ok(ofTemplate(drawn, CORKBULB).length >= 2, 'both plant tiers drew the ground\'s herb');
  assert.ok(ofTemplate(drawn, CORKBULB).every((item) => item.name === 'Corkbulb Root'), 'minted with its name');
  assert.deepEqual(generateRandomLoot(matrix, who, () => 0, { ownParts: true, plantDraw: () => null }), [], 'a ground with no herb: none');
});

test("online a Ranger's body carries no random plant or creature part, and a herb of its ground about one in ten; offline it keeps Daggerfall's (mutants: the closing offline; a body's ground unread; the herb on every body)", () => {
  const offline = bodies(M.Ranger, SWAMP);
  assert.ok(randomParts(offline).length > 10, `Daggerfall's plants and parts offline (${randomParts(offline).length})`);
  const served = online(() => bodies(M.Ranger, SWAMP));
  assert.deepEqual([...served.filter((item) => CREATURE_GROUPS.has(item.group)), ...otherPlants(served)], []);
  const herbs = swampHerbs(served).length;
  assert.ok(herbs >= 1 && herbs <= 15, `a herb on about one body in ten (${herbs} of ${BODIES})`);
  assert.deepEqual(randomParts(online(() => bodies(M.Ranger, null))), [], 'no ground, no herb');
});

test("online a rat's body carries its meat about two in five; offline never (mutants: the parts rolled offline)", () => {
  assert.equal(ofTemplate(bodies(M.Rat, null), 728).length, 0);
  const meat = ofTemplate(online(() => bodies(M.Rat, null)), 728).length;
  assert.ok(meat >= 12 && meat <= 36, `Rat Meat on about two bodies in five (${meat} of ${BODIES})`);
});

test("online a plain foe at its cap keeps its own part: the cap comes first and grows by the finds (mutants: the finds before the cap)", () => {
  const ORC_BLOOD = 61;
  const player = { level: 5, gender: 'female', stats: { luck: 50 }, activeEffects: [] };
  const orc = { items: [], level: 5, careerIndex: M.Orc, isClass: false, stats: { strength: 50, speed: 50 }, skills: 30 };
  online(() => spawnEnemyLoot(orc, M.Orc, ENEMY_BASICS[M.Orc], player, { rolls: () => 0 }));
  assert.equal(orc.items.length, orc.lootCap, 'at its cap (guard)');
  assert.equal(ofTemplate(orc.items, ORC_BLOOD).length, 1, "its blood, which the cap's own ranks would drop");
});

test("online a dungeon pile's plants are its ground's herbs, none where it has none; offline Daggerfall's (mutants: the pile's plants left open; its ground unread)", () => {
  const offline = piles(SWAMP);
  assert.ok(otherPlants(offline).length > 0, "Daggerfall's plants offline");
  const asked = [];
  const served = online(() => piles(SWAMP, asked));
  assert.deepEqual(otherPlants(served), []);
  assert.ok(swampHerbs(served).length > 5, `the ground's herbs in its plants' place (${swampHerbs(served).length})`);
  assert.ok(swampHerbs(served).some((item) => item.templateIndex >= 700), 'an Alchemy herb among them');
  assert.ok(asked.length > 0 && asked.every((ms) => ms === roomTerms.tm), 'by the tables in force when its terms were minted');
  const bare = online(() => piles(null));
  assert.deepEqual([...otherPlants(bare), ...swampHerbs(bare)], []);
});
