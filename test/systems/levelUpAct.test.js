// The level-up and Oghma Infinium acts (src/systems/levelUpAct.js). The page runs a rule's check before it asks, and
// the whole rule on the server's yes; the server's judge runs it on its own copy. So each rule reads only the sheet
// and the spread: the level owed from the sums, never a latch; the health from dice seeded by the character and the
// level, never Math.random; and the Oghma Infinium read from a book the pack holds.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createCharacter } from '../../src/systems/chargen.js';
import { SKILLS, levelUpSkillSum } from '../../src/systems/skills.js';
import { STAT_KEYS_ORDER } from '../../src/systems/statMods.js';
import { CLASSIC_GAME_START_TIME } from '../../src/systems/gameDate.js';
import { ARTIFACTS, OGHMA_BONUS_POOL } from '../../src/systems/artifactEffects.js';
import { doItemEnchantmentPayloads, PAYLOAD, ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { ONLINE_BONUS_POOL } from '../../src/systems/levelEven.js';
import { bonusPoolFor, earnedLevel, raiseSkills } from '../../src/systems/advancement.js';
import { heldSum } from '../../src/systems/levelClimb.js';
import { LEVEL_CAP } from '../../src/systems/levelCap.js';
import { LEVELING_CLASSIC, LEVELING_VIRTUE } from '../../src/systems/oblivionLeveling.js';
import { SERVER_FIELDS } from '../../src/net/realm/saveOwners.js';
import { ACT_KINDS } from '../../src/net/realm/actKinds.js';
import {
  levelRolls, levelHealthGain, levelOwed, levelUpRefusal, levelUpAct, holdsOghma, oghmaRefusal, oghmaAct,
  settleRefusal, realmLevelAtLoad,
} from '../../src/systems/levelUpAct.js';

const seq = (...v) => { let i = 0; return () => v[Math.min(i++, v.length - 1)]; };
const career = {
  name: 'W', hitPointsPerLevel: 12, advancementMultiplier: 1.0,
  strength: 60, intelligence: 40, willpower: 45, agility: 55,
  endurance: 60, personality: 40, speed: 50, luck: 50,
  primarySkills: [SKILLS.LongBlade, SKILLS.Axe, SKILLS.CriticalStrike],
  majorSkills: [SKILLS.BluntWeapon, SKILLS.Dodging, SKILLS.Jumping],
  minorSkills: [SKILLS.ShortBlade, SKILLS.Archery, SKILLS.Running, SKILLS.Swimming, SKILLS.Climbing, SKILLS.Medical],
};
const BOOK = () => ({ name: 'Oghma Infinium', currentCondition: 800, maxCondition: 800, enchantments: [{ type: ENCHANTMENT_TYPES.SpecialArtifactEffect, param: ARTIFACTS.OghmaInfinium }] });
/** Five points on the first attribute, as a spread. */
const FIVE = [5, 0, 0, 0, 0, 0, 0, 0];
/** The Oghma's thirty: five on six attributes. */
const THIRTY = [5, 5, 5, 5, 5, 5, 0, 0];

/** An online character owing `owed` levels by its skills, no latch set. */
function hero({ owed = 1, id = 'r-hero' } = {}) {
  const p = { isPlayer: true, reflexes: 2, items: [] };
  createCharacter(p, career, 16, { rolls: seq(0) });
  Object.assign(p, { _online: true, characterId: id });
  while (earnedLevel(p) < p.level + owed) p.skills[SKILLS.LongBlade] += 1;
  return p;
}

/** `fn` run with Math.random refusing to draw: a rule that drew from it would answer differently on each machine. */
function noMathRandom(fn) {
  const real = Math.random;
  Math.random = () => { throw new Error('a rule drew from Math.random'); };
  try { return fn(); } finally { Math.random = real; }
}

/** The server fields of `e` that moved between `before` and now. */
const movedFields = (e, before) => Object.keys(SERVER_FIELDS).filter((k) => JSON.stringify(e[k]) !== before[k]);
const fieldsOf = (e) => Object.fromEntries(Object.keys(SERVER_FIELDS).map((k) => [k, JSON.stringify(e[k])]));

test('the level owed is read from the sums alone: a latch with no sums behind it owes nothing (mutants: the owed check dropped)', () => {
  const owed = hero();
  assert.equal(levelOwed(owed), true);
  assert.equal(levelUpRefusal(owed, { s: FIVE }), null);
  const none = hero({ owed: 0 });
  Object.assign(none, { readyToLevelUp: true, pendingLevel: none.level + 1 });
  assert.equal(levelOwed(none), false);
  assert.equal(levelUpRefusal(none, { s: FIVE }), 'No level is owed yet.');
  assert.deepEqual(levelUpAct(none, { s: FIVE }), { ok: false, text: 'No level is owed yet.' });
  assert.equal(none.level, 1, 'nothing moved');
  const capped = hero();
  capped.level = LEVEL_CAP;
  assert.equal(levelUpRefusal(capped, { s: FIVE }), 'No level is owed yet.', 'none past the cap');
  const virtue = hero();
  virtue.levelingSystem = LEVELING_VIRTUE;
  assert.equal(levelUpRefusal(virtue, { s: FIVE }), 'This character levels up another way.');
});

test('the spread is checked against the online pool of 5: past it, short of it, or past 100 is refused', () => {
  const p = hero();
  assert.equal(levelUpRefusal(p, { s: [6, 0, 0, 0, 0, 0, 0, 0] }), 'You have 5 points to spend.');
  assert.equal(levelUpRefusal(p, { s: [4, 0, 0, 0, 0, 0, 0, 0] }), 'Spend all your points first.');
  assert.equal(levelUpRefusal(p, { s: 'all' }), 'Those points do not add up.');
  p.stats.strength = 98;
  assert.equal(levelUpRefusal(p, { s: FIVE }), 'No attribute can go past 100.');
});

test('the act: one level, the seeded health on the raw maximum, the spread, the held sum stored - and no draw from Math.random (mutants: the roll from Math.random)', () => {
  const p = hero({ owed: 2 });
  const { level, maxHealth } = p;
  const strength = p.stats.strength;
  const gain = levelHealthGain(p);
  const held = heldSum(p);
  assert.ok(held > p.currentLevelUpSkillSum, 'the skills climbed past the stored sum');
  const r = noMathRandom(() => levelUpAct(p, { s: FIVE }));
  assert.deepEqual(r, { ok: true, text: `You are now level ${level + 1}.` });
  assert.equal(p.level, level + 1, 'one level, though two are owed');
  assert.equal(p.maxHealth, maxHealth + gain, 'the health the screen showed');
  assert.equal(p.stats.strength, strength + 5);
  assert.equal(p.currentLevelUpSkillSum, held);
  assert.equal(p.readyToLevelUp, true, 'the next owed level is offered at once');
  assert.equal(p.pendingLevel, level + 2);
});

test('the health roll is the same on every machine for the same character and level, and moves with each', () => {
  const a = hero(), b = hero();
  assert.equal(levelHealthGain(a), levelHealthGain(b));
  assert.deepEqual([levelRolls(a)(), levelRolls(a)()], [levelRolls(b)(), levelRolls(b)()]);
  const rolls = (p) => { const r = levelRolls(p); return [r(), r(), r()]; };
  const other = hero({ id: 'r-other' });
  assert.notDeepEqual(rolls(a), rolls(other), 'another character, other dice');
  const next = hero();
  next.level += 1;
  assert.notDeepEqual(rolls(a), rolls(next), 'another level, other dice');
  for (const p of [a, other, next]) {
    const g = levelHealthGain(p);
    assert.ok(Number.isSafeInteger(g) && g >= 1, String(g));
  }
});

test('each act writes no server field outside its keys', () => {
  const p = hero();
  const before = fieldsOf(p);
  assert.equal(levelUpAct(p, { s: FIVE }).ok, true);
  for (const k of movedFields(p, before)) assert.ok(ACT_KINDS.levelUp.keys.includes(k), `levelUp moved ${k}`);
  const q = hero();
  q.items.push(BOOK());
  const was = fieldsOf(q);
  assert.equal(oghmaAct(q, { s: THIRTY }).ok, true);
  for (const k of movedFields(q, was)) assert.ok(ACT_KINDS.oghma.keys.includes(k), `oghma moved ${k}`);
});

test('the sheet\'s flag says online too: the judge runs in a worker where no page is online (mutants: the pool back on the page alone)', () => {
  assert.equal(bonusPoolFor({ _online: true, pendingBonusPool: null }, () => 0), ONLINE_BONUS_POOL);
  assert.equal(bonusPoolFor({ pendingBonusPool: null }, () => 0), 4, 'offline the 4 to 6 draw');
});

test('online a raise stores no sum: the level and its bar read the held sum, the larger of the stored and the live', () => {
  const p = hero({ owed: 0 });
  const stored = p.currentLevelUpSkillSum;
  p.skillUses[SKILLS.Axe] = 20000;
  raiseSkills(p, CLASSIC_GAME_START_TIME + 500, seq(0), () => {});
  assert.ok(levelUpSkillSum(p) > stored, 'a skill rose');
  assert.equal(p.currentLevelUpSkillSum, stored, 'the stored sum is the server\'s');
  assert.equal(heldSum(p), levelUpSkillSum(p));
  const offline = hero({ owed: 0 });
  offline._online = false;
  offline.skillUses[SKILLS.Axe] = 20000;
  raiseSkills(offline, CLASSIC_GAME_START_TIME + 500, seq(0), () => {});
  assert.equal(offline.currentLevelUpSkillSum, levelUpSkillSum(offline), 'offline it stores, as DFU does');
  const lowered = hero({ owed: 0 });
  lowered._online = false;
  lowered.currentLevelUpSkillSum = levelUpSkillSum(lowered) + 10;   // a swap gave a trained skill up
  const ground = lowered.currentLevelUpSkillSum;
  lowered.skillUses[SKILLS.Axe] = 20000;
  raiseSkills(lowered, CLASSIC_GAME_START_TIME + 500, seq(0), () => {});
  assert.equal(lowered.currentLevelUpSkillSum, ground, 'and never lowers the sum a swap left (mutant: a raise lowering the stored sum)');
  assert.equal(heldSum(lowered), ground);
});

test('the Oghma act: the book\'s 30 spread, no level and no health, the read counted and the book used up; each book held reads (mutants: the book not held)', () => {
  const p = hero({ owed: 0 });
  assert.equal(oghmaRefusal(p, { s: THIRTY }), 'You do not carry the Oghma Infinium.');
  assert.deepEqual(oghmaAct(p, { s: THIRTY }), { ok: false, text: 'You do not carry the Oghma Infinium.' });
  assert.equal(p.oghmaRead, undefined, 'nothing moved');
  p.items.push(BOOK(), BOOK());
  assert.equal(holdsOghma(p), true);
  assert.equal(oghmaRefusal(p, { s: FIVE }), 'Spend all your points first.');
  assert.equal(oghmaRefusal(p, { s: [...THIRTY.slice(0, 7), 1] }), `You have ${OGHMA_BONUS_POOL} points to spend.`);
  const { level, maxHealth } = p;
  const stats = { ...p.stats };
  assert.deepEqual(noMathRandom(() => oghmaAct(p, { s: THIRTY })), { ok: true, text: 'You have read the Oghma Infinium.' });
  assert.deepEqual([p.level, p.maxHealth, p.oghmaRead], [level, maxHealth, 1]);
  STAT_KEYS_ORDER.forEach((k, i) => assert.equal(p.stats[k], stats[k] + THIRTY[i], k));
  assert.equal(p.items.length, 1, 'one book used up');
  assert.deepEqual(oghmaAct(p, { s: THIRTY }), { ok: true, text: 'You have read the Oghma Infinium.' }, 'the second book reads as the first');
  assert.deepEqual([p.oghmaRead, p.items.length], [2, 0]);
  STAT_KEYS_ORDER.forEach((k, i) => assert.equal(p.stats[k], stats[k] + 2 * THIRTY[i], k));
  assert.equal(oghmaRefusal(p, { s: THIRTY }), 'You do not carry the Oghma Infinium.', 'and with none left none is read');
});

test('online the book is not used up at its use, which the act does on the server\'s yes; a character who has read one reads the next; offline the use takes it, as DFU does', () => {
  const p = hero({ owed: 0 });
  const book = BOOK();
  p.items.push(book);
  let opened = 0;
  doItemEnchantmentPayloads(PAYLOAD.Used, book, { entity: p, ctx: { openCharacterSheet: () => opened++ }, collection: p.items });
  assert.deepEqual([p.readyToLevelUp, p.oghmaLevelUp, opened, p.items.length], [true, true, 1, 1]);
  const read = hero({ owed: 0 });
  read.oghmaRead = 1;
  read.items.push(BOOK());
  doItemEnchantmentPayloads(PAYLOAD.Used, read.items[0], { entity: read, ctx: { openCharacterSheet: () => opened++ }, collection: read.items });
  assert.deepEqual([read.readyToLevelUp, read.oghmaLevelUp, opened, read.items.length], [true, true, 2, 1]);
  const offline = hero({ owed: 0 });
  offline._online = false;
  offline.items.push(BOOK());
  doItemEnchantmentPayloads(PAYLOAD.Used, offline.items[0], { entity: offline, ctx: { openCharacterSheet: () => opened++ }, collection: offline.items });
  assert.deepEqual([offline.readyToLevelUp, offline.oghmaLevelUp, offline.items.length], [true, true, 0]);
});

test('after a refusal: a level or a read still owed keeps its latch; one no longer owed is let go, and a level owed under the book offered', () => {
  const owed = hero();
  Object.assign(owed, { readyToLevelUp: true, pendingLevel: owed.level + 1 });
  assert.equal(settleRefusal(owed), true);
  assert.equal(owed.readyToLevelUp, true);
  const none = hero({ owed: 0 });
  Object.assign(none, { readyToLevelUp: true, pendingLevel: 2, pendingBonusPool: 6 });
  assert.equal(settleRefusal(none), false);
  assert.deepEqual([none.readyToLevelUp, none.pendingLevel, none.pendingBonusPool], [false, null, null]);
  const gone = hero();
  Object.assign(gone, { readyToLevelUp: true, oghmaLevelUp: true });
  assert.equal(settleRefusal(gone, true), false, 'no book');
  assert.deepEqual([gone.oghmaLevelUp, gone.readyToLevelUp, gone.pendingLevel], [false, true, gone.level + 1], 'the level under it');
  const book = hero({ owed: 0 });
  book.items.push(BOOK());
  Object.assign(book, { oghmaLevelUp: true, oghmaRead: 3 });
  assert.equal(settleRefusal(book, true), true, 'a book held is still owed, however many were read');
  assert.equal(book.oghmaLevelUp, true);
});

test('a realm load works the latch out from the sums, as the act does; a join\'s record on the Oblivion rules crosses here and says so, a home\'s is the server\'s', () => {
  const HOME = { ok: true, home: () => null };
  const page = {};
  const owed = hero();
  const snap = { ...owed, readyToLevelUp: false, pendingLevel: null, pendingBonusPool: 6 };
  delete snap._online;
  assert.equal(realmLevelAtLoad(snap, page, HOME), false, 'nothing crossed');
  assert.deepEqual([snap.readyToLevelUp, snap.pendingLevel, snap.pendingBonusPool, page._online], [true, owed.level + 1, null, true]);
  assert.equal(snap._online, undefined, 'the save gains no flag');
  const stale = { ...hero({ owed: 0 }), readyToLevelUp: true, pendingLevel: 2 };
  assert.equal(realmLevelAtLoad(stale, null, { ok: true }), false);
  assert.deepEqual([stale.readyToLevelUp, stale.pendingLevel], [false, null]);
  const virtue = () => ({ ...hero({ owed: 0 }), levelingSystem: LEVELING_VIRTUE, readyToLevelUp: true, pendingLevel: 2 });
  const homed = virtue();
  assert.equal(realmLevelAtLoad(homed, null, HOME), false);
  assert.deepEqual([homed.levelingSystem, homed.readyToLevelUp, homed.pendingLevel], [LEVELING_VIRTUE, true, 2], 'the server\'s boot crosses a home\'s');
  const joined = virtue();
  assert.equal(realmLevelAtLoad(joined, null, { ok: true }), true, 'a join\'s crosses here');
  assert.equal(joined.levelingSystem, LEVELING_CLASSIC);
  assert.equal(joined.readyToLevelUp, levelOwed({ ...joined, _online: true }), 'its latch read from its sums');
});
