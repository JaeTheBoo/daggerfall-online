// The server's fields written into the live character (src/systems/serverFields.js), each as the save's restore reads
// it (src/systems/save/save.js restorePlayer): every field the table names has a setter, a key it does not name is
// skipped, and a change to the class, a path or a mastery folds the mods. A clock the home tells only moves the page's
// forward, a night told never opens one again, and a held clock told sets the waits alone.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { SERVER_FIELDS } from '../../src/net/realm/saveOwners.js';
import { applyServerFields, FIELD_SETTERS } from '../../src/systems/serverFields.js';
import { PATHS } from '../../src/systems/arcanePaths.js';
import { MARTIAL_PATHS } from '../../src/systems/martialPaths.js';
import { setSharedClock, setOwnMinutes, ownMinutes, worldMinutesToSave } from '../../src/systems/worldTick.js';
import { heldWaitMs, forgetHeldWaits } from '../../src/systems/heldWaits.js';
import { resurrectionSpell } from '../../src/systems/resurrect.js';
import { SKILLS } from '../../src/systems/skills.js';

const ARCANE = PATHS[0].id;
const MARTIAL = MARTIAL_PATHS[0].id;
afterEach(() => {
  setSharedClock(null);
  forgetHeldWaits();
});

test('every server field has a setter, and no setter writes a field the table does not name', () => {
  assert.deepEqual(Object.keys(FIELD_SETTERS).sort(), Object.keys(SERVER_FIELDS).sort());
  for (const key of Object.keys(SERVER_FIELDS)) assert.equal(typeof FIELD_SETTERS[key], 'function', key);
});

test("the class lands without the save's path mirrors, a fresh copy; a set with no class keeps the live one", () => {
  const e = { career: { name: 'Old' } };
  const sent = { name: 'Spellsword', primarySkills: [1, 2], martialMirror: { path: MARTIAL }, arcaneMirror: { path: null } };
  assert.deepEqual(applyServerFields(e, { career: sent }), ['career']);
  assert.deepEqual(e.career, { name: 'Spellsword', primarySkills: [1, 2] });
  assert.notEqual(e.career, sent);
  assert.ok(sent.martialMirror, "the answer's own record is left as it came");
  for (const none of [null, 7, 'x', [1]]) {
    applyServerFields(e, { career: none });
    assert.deepEqual(e.career, { name: 'Spellsword', primarySkills: [1, 2] }, String(none));
  }
});

test('the lists a swap gave up keep their shape: three lists of 3, 3 and 6 skill ids, else none', () => {
  const e = {};
  const lists = [[0, 1, 2], [3, 4, 5], [6, 7, 8, 9, 10, 11]];
  assert.deepEqual(applyServerFields(e, { swappedFrom: [lists, [[1], [2], [3]], 'x'] }), ['swappedFrom']);
  assert.deepEqual(e.swappedFrom, [lists]);
  applyServerFields(e, { swappedFrom: null });
  assert.deepEqual(e.swappedFrom, []);
});

test('masteries keep their whole numbers; a path is a known id or none; the two asks are true or false', () => {
  const e = {};
  applyServerFields(e, { masteredSkills: [3, 'x', 4.5, 7, null], arcanePath: ARCANE, martialPath: MARTIAL });
  assert.deepEqual([e.masteredSkills, e.arcanePath, e.martialPath], [[3, 7], ARCANE, MARTIAL]);
  applyServerFields(e, { masteredSkills: 'all', arcanePath: 'nonsense', martialPath: 12 });
  assert.deepEqual([e.masteredSkills, e.arcanePath, e.martialPath], [[], null, null]);
  applyServerFields(e, { pathPrompted: true, martialPrompted: 'yes' });
  assert.deepEqual([e.pathPrompted, e.martialPrompted], [true, false]);
  applyServerFields(e, { pathPrompted: null, martialPrompted: true });
  assert.deepEqual([e.pathPrompted, e.martialPrompted], [false, true]);
});

test('the amnesty and every gift marker are safe whole numbers, else 0', () => {
  const keys = ['loanAmnesty', 'binderGift', 'walletGift', 'lockpickGift', 'portalGift', 'portalBookGift'];
  const e = {};
  applyServerFields(e, Object.fromEntries(keys.map((k, i) => [k, i + 1])));
  assert.deepEqual(keys.map((k) => e[k]), [1, 2, 3, 4, 5, 6]);
  applyServerFields(e, Object.fromEntries(keys.map((k, i) => [k, [null, '3', 1.5, 2 ** 60, -1, NaN][i]])));
  assert.deepEqual(keys.map((k) => e[k]), [0, 0, 0, 0, -1, 0]);
});

test("the rest are copied as they come, and the character's id only as a name it can play under", () => {
  const e = { characterId: 'c1' };
  const set = {
    race: 'Breton', raceId: 2, careerIndex: 5, reflexes: 1, legacyChoice: { model: 'x' },
    biographyResistDiseaseMod: 1, biographyResistMagicMod: 2, biographyAvoidHitMod: 3,
    biographyResistPoisonMod: 4, biographyFatigueMod: 5, biographyReactionMod: 6,
  };
  applyServerFields(e, set);
  for (const [k, v] of Object.entries(set)) assert.deepEqual(e[k], v, k);
  applyServerFields(e, { characterId: '' });
  applyServerFields(e, { characterId: null });
  assert.equal(e.characterId, 'c1');
  applyServerFields(e, { characterId: 'c2' });
  assert.equal(e.characterId, 'c2');
});

test('a key the table does not name is skipped, and an answer that is not a record writes nothing', () => {
  const e = { goldPieces: 5, skills: [1] };
  assert.deepEqual(applyServerFields(e, { goldPieces: 9e9, skills: [100], raceId: 3 }), ['raceId']);
  assert.deepEqual([e.goldPieces, e.skills, e.raceId], [5, [1], 3]);
  for (const bad of [null, undefined, 'raceId', [['raceId', 1]], 7]) assert.deepEqual(applyServerFields(e, bad), []);
  assert.deepEqual(applyServerFields(null, { raceId: 1 }), []);
});

test('a change to the class, a path or a mastery folds the mods; another field, or the same value again, does not', () => {
  const e = { arcanePath: null, masteredSkills: [3] };
  applyServerFields(e, { loanAmnesty: 2, raceId: 1 });
  assert.equal(e._mods, undefined, 'nothing the folds read');
  applyServerFields(e, { arcanePath: null, masteredSkills: [3] });
  assert.equal(e._mods, undefined, 'the same values: nothing moved');
  assert.deepEqual(applyServerFields(e, { arcanePath: ARCANE }), ['arcanePath']);
  assert.ok(e._mods, 'a path chosen folds at once');
  for (const set of [{ martialPath: MARTIAL }, { masteredSkills: [3, 4] }, { career: { name: 'New' } }]) {
    delete e._mods;
    applyServerFields(e, set);
    assert.ok(e._mods, Object.keys(set)[0]);
  }
});

test('the last made spell\'s index is a whole number below 0 and outside the ready-made bands, else 0', () => {
  const e = {};
  assert.deepEqual(applyServerFields(e, { lastMadeIndex: -7 }), ['lastMadeIndex']);
  assert.equal(e.lastMadeIndex, -7);
  for (const bad of [0, 3, -2.5, '-4', null, NaN, resurrectionSpell().index]) {
    e.lastMadeIndex = -7;
    applyServerFields(e, { lastMadeIndex: bad });
    assert.equal(e.lastMadeIndex, 0, String(bad));
  }
});

test('the level fields: a level is a whole number from 1, the sums and the bar finite, else the value stands', () => {
  const e = { level: 3, startingLevelUpSkillSum: 200, currentLevelUpSkillSum: 250, levelProgress: 4, levelRollUp: 1 };
  assert.deepEqual(applyServerFields(e, { level: 4, startingLevelUpSkillSum: 201.5, currentLevelUpSkillSum: 260, levelProgress: 0, levelRollUp: 0 }),
    ['level', 'startingLevelUpSkillSum', 'currentLevelUpSkillSum', 'levelProgress', 'levelRollUp']);
  assert.deepEqual([e.level, e.startingLevelUpSkillSum, e.currentLevelUpSkillSum, e.levelProgress, e.levelRollUp], [4, 201.5, 260, 0, 0]);
  for (const bad of [0, -2, 2.5, '5', null, NaN]) applyServerFields(e, { level: bad });
  assert.equal(e.level, 4);
  applyServerFields(e, { startingLevelUpSkillSum: null, currentLevelUpSkillSum: Infinity, levelProgress: '9', levelRollUp: undefined });
  assert.deepEqual([e.startingLevelUpSkillSum, e.currentLevelUpSkillSum, e.levelProgress, e.levelRollUp], [201.5, 260, 0, 0]);
  const system = { name: 'classic' };
  applyServerFields(e, { levelingSystem: system });
  assert.equal(e.levelingSystem, system);
});

test('the stats land as a fresh copy and fold the mods; the Oghma\'s reads are a safe whole number, else 0', () => {
  const sent = { strength: 55, agility: 50 };
  const e = { stats: { strength: 50, agility: 50 } };
  assert.deepEqual(applyServerFields(e, { stats: sent }), ['stats']);
  assert.deepEqual(e.stats, sent);
  assert.notEqual(e.stats, sent);
  assert.ok(e._mods, 'the attributes fold at once');
  for (const bad of [null, 7, [55, 50]]) applyServerFields(e, { stats: bad });
  assert.deepEqual(e.stats, sent);
  applyServerFields(e, { oghmaRead: 1 });
  assert.equal(e.oghmaRead, 1);
  applyServerFields(e, { oghmaRead: 'yes' });
  assert.equal(e.oghmaRead, 0);
});

test('the maximum health is written raw, under the live property, and the health stays under it', () => {
  const e = { maxHealth: 80, health: 75 };
  let raw = 80;
  Object.defineProperty(e, 'maxHealth', { configurable: true, enumerable: true, get: () => raw + 10, set: (v) => { raw = v; } });
  assert.deepEqual(applyServerFields(e, { maxHealth: 60 }), ['maxHealth']);
  assert.deepEqual([raw, e.maxHealth, e.health], [60, 70, 70]);
  applyServerFields(e, { maxHealth: 'x' });
  assert.equal(raw, 60);
  const plain = { maxHealth: 50, health: 20 };
  applyServerFields(plain, { maxHealth: 55 });
  assert.deepEqual([plain.maxHealth, plain.health], [55, 20], 'a health under it is left');
});

test("a clock told moves the page's own forward, online only; the world's is the lowest minute a save stamps", () => {
  const offline = ownMinutes();
  assert.deepEqual(applyServerFields({}, { classicMinutes: offline + 500, worldMinutes: offline + 500 }), []);
  assert.equal(ownMinutes(), offline, 'offline the one clock is the page\'s alone');
  assert.equal(worldMinutesToSave(), Math.floor(offline));
  setSharedClock(() => 5_000_000);
  setOwnMinutes(400_000);
  const e = {};
  assert.deepEqual(applyServerFields(e, { classicMinutes: 400_500 }), [], 'a clock, not a field of the character');
  assert.equal(ownMinutes(), 400_500);
  for (const v of [400_100, -1, 2 ** 31, NaN, '400600', null]) {
    applyServerFields(e, { classicMinutes: v });
    assert.equal(ownMinutes(), 400_500, String(v));
  }
  assert.equal(e.classicMinutes, undefined);
  assert.equal(worldMinutesToSave(), 5_000_000);
  applyServerFields(e, { worldMinutes: 5_000_100.7 });
  assert.equal(worldMinutesToSave(), 5_000_100, "the home's minute");
  for (const v of [4_000_000, NaN, '5000200', null]) {
    applyServerFields(e, { worldMinutes: v });
    assert.equal(worldMinutesToSave(), 5_000_100, String(v));
  }
  assert.equal(e.worldMinutes, undefined);
  setSharedClock(() => 5_000_000);
  assert.equal(worldMinutesToSave(), 5_000_000, 'a new session starts with no floor');
});

test('a night told never opens one the page slept, nor lowers its stamp', () => {
  setSharedClock(() => 5_000_000);
  setOwnMinutes(400_000);
  const slept = { restNightAt: 399_950 };
  for (const v of [399_900, 400_100, -1, 399_960.5, '399990', null]) {
    applyServerFields(slept, { restNightAt: v });
    assert.equal(slept.restNightAt, 399_950, String(v));
  }
  assert.deepEqual(applyServerFields(slept, { restNightAt: 399_980 }), ['restNightAt'], 'a later one that keeps it shut');
  assert.equal(slept.restNightAt, 399_980);
  const owed = { restNightAt: 399_000 };
  applyServerFields(owed, { restNightAt: 399_950 });
  assert.equal(owed.restNightAt, 399_950, 'a later one where a night was owed');
  const none = {};
  applyServerFields(none, { restNightAt: 399_950 });
  assert.equal(none.restNightAt, 399_950);
});

test('a held clock told sets the waits alone, and the character keeps none', () => {
  const e = {};
  const held = { minutes: 100, seconds: 300, raise: null, train: null, night: 0 };
  assert.deepEqual(applyServerFields(e, { held }), []);
  assert.equal(e.held, undefined);
  const night = heldWaitMs('night');
  assert.ok(night > 290_000 && night <= 300_000, String(night));
  assert.equal(heldWaitMs('raise'), 0);
  for (const bad of [{ minutes: -1, seconds: 0 }, { minutes: 1, seconds: 1, night: 5 }, 'held', null]) {
    applyServerFields(e, { held: bad });
    assert.ok(heldWaitMs('night') > 290_000, `${JSON.stringify(bad)} tells nothing`);
  }
});

test("a checkpoint's skill lists write the server's slots alone; an act's write each slot it holds (mutants: every slot at a checkpoint)", () => {
  const RUN = SKILLS.Running;
  const LB = SKILLS.LongBlade;
  const e = { skills: new Array(35).fill(30), skillUses: new Array(35).fill(4), skillProgress: null };
  const told = new Array(35).fill(30);
  told[RUN] = 41;
  told[LB] = 10;
  assert.deepEqual(applyServerFields(e, { skills: told }), ['skills']);
  assert.deepEqual([e.skills[RUN], e.skills[LB]], [41, 30], "the page's own slot stays its own");
  const uses = new Array(35).fill(0);
  uses[RUN] = 7;
  uses[SKILLS.Stealth] = 'x';
  applyServerFields(e, { skillUses: uses });
  assert.deepEqual([e.skillUses[RUN], e.skillUses[SKILLS.Stealth], e.skillUses[LB]], [7, 4, 4], 'a slot told no count stays');
  const progress = new Array(35).fill(0);
  progress[RUN] = 0.25;
  applyServerFields(e, { skillProgress: progress });
  assert.equal(e.skillProgress[RUN], 0.25, 'a list the character had none of is made');
  assert.deepEqual(applyServerFields(e, { skills: told }, { all: true }), ['skills']);
  assert.equal(e.skills[LB], 10, "an act's answer writes the page's slots too");
  assert.deepEqual(applyServerFields(e, { skills: told }, { all: true }), [], 'nothing moved, nothing said');
});
