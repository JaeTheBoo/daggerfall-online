// The tier a served foe teaches a seat at past 100 (game-server/src/seatChallenge.js): the tier of the seat's own
// page copy, built at the seat's level and scaled by its standing, the dungeon and the place, as the page's build
// scales it (enemyEntity.js applyProgressionScaling). So a blow past 100 weighs the same on the page and the server.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openSeatEvents, tallyUse, noteChallenge } from '../../game-server/src/seatEvents.js';
import { copyChallengeLevel, roomChallenge } from '../../game-server/src/seatChallenge.js';
import { SKILLS, SKILL_COUNT, tallySkill } from '../../src/systems/skills.js';
import { progressionScaling, combatStanding, dungeonShare, foeShare, placeVeteran, challengeTier, noteSkillChallenge } from '../../src/systems/skillSoftcap.js';
import { applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import { dungeonRarityTier } from '../../src/systems/loot/lootRarity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';

const CRYPT = 0;
const KNIGHT = 133; // a class foe: it stands at the player's level
const ORC = 7;
const COMBAT = [SKILLS.LongBlade, SKILLS.Axe, SKILLS.BluntWeapon];

/** A page player and a server seat with three combat skills mastered at `value`, at `level`. */
function pair(value, level) {
  const skills = new Array(SKILL_COUNT).fill(40);
  for (const id of COMBAT) skills[id] = value;
  const page = { skillUses: new Array(SKILL_COUNT).fill(0), skills: [...skills], masteredSkills: [...COMBAT], _online: true, level };
  const seat = { account: 'acct-ann', ci: `r${'d'.repeat(20)}`, sheetFrom: 'record', level, sheet: { skills: [...skills], masteredSkills: [...COMBAT], level } };
  openSeatEvents(seat, () => {});
  return { page, seat };
}
/** The page's own copy of a foe of `mobileType`, built at `level` and scaled as the dungeon's build scales it. */
function pageCopy(page, mobileType, level, { puppet = false } = {}) {
  const isClass = mobileType >= 128;
  const entity = { level: isClass ? level : ENEMY_BASICS[mobileType].level, isClass, maxHealth: 100, health: 100 };
  const scaling = progressionScaling(puppet ? null : combatStanding(page), puppet ? 0 : dungeonShare(CRYPT), foeShare(ENEMY_BASICS[mobileType]?.level ?? entity.level, isClass), placeVeteran(dungeonRarityTier(CRYPT)));
  return applyProgressionScaling(entity, scaling);
}
/** Runs `fn` with Date.now() at `ms`: the page's tally reads the wall clock. */
function at(ms, fn) {
  const real = Date.now;
  Date.now = () => ms;
  try {
    return fn();
  } finally {
    Date.now = real;
  }
}
const ROOM = { level: { location: { hasDungeon: true, mapTableData: { dungeonType: CRYPT } } } };

test('past 100: a class foe in a Crypt teaches the seat at the tier its own page copy teaches, scaled by its standing, not at the bare level', () => {
  const { page, seat } = pair(130, 16);
  const copy = pageCopy(page, KNIGHT, 16);
  assert.ok(copy.challengeLevel > 16, `the page's copy is scaled (${copy.challengeLevel})`);
  const f = { t: KNIGHT, entity: { level: 5, isClass: true }, src: {} };
  assert.equal(copyChallengeLevel(seat.events, f, roomChallenge(ROOM.level.location)), copy.challengeLevel, 'whatever level the server built it at');
  const T = 1_000_000;
  noteChallenge(seat, f, T, ROOM);
  noteSkillChallenge(page, copy, T);
  assert.equal(seat.events.tally._skillChallenge.tier, challengeTier(copy));
  for (let i = 0; i < 40; i++) {
    tallyUse(seat, SKILLS.LongBlade, 1, false, T + i * 10);
    at(T + i * 10, () => tallySkill(page, SKILLS.LongBlade, 1));
  }
  const n = seat.events.uses.get(SKILLS.LongBlade) ?? 0;
  assert.ok(n > 0, `a mastered skill learns from the scaled copy (${n})`);
  assert.equal(n, page.skillUses[SKILLS.LongBlade], "the page's count, blow for blow");
});

test("past 100: each seat's copy is its own - a stronger standing scales it higher - and a rest encounter, a puppet on every page, is scaled by the place alone", () => {
  const strong = pair(160, 16);
  const weak = pair(105, 16);
  const f = { t: KNIGHT, entity: { level: 16, isClass: true }, src: {} };
  const terms = roomChallenge(ROOM.level.location);
  assert.equal(copyChallengeLevel(strong.seat.events, f, terms), pageCopy(strong.page, KNIGHT, 16).challengeLevel);
  assert.equal(copyChallengeLevel(weak.seat.events, f, terms), pageCopy(weak.page, KNIGHT, 16).challengeLevel);
  assert.ok(copyChallengeLevel(strong.seat.events, f, terms) > copyChallengeLevel(weak.seat.events, f, terms));
  const enc = { t: ORC, entity: { level: ENEMY_BASICS[ORC].level, isClass: false }, enc: true };
  assert.equal(copyChallengeLevel(strong.seat.events, enc, terms), pageCopy(strong.page, ORC, 0, { puppet: true }).challengeLevel);
  const named = { t: KNIGHT, entity: { level: 9, isClass: true }, src: { level: 9 } };
  assert.equal(copyChallengeLevel(strong.seat.events, named, terms), 9, 'a record that names its level is never scaled');
  assert.equal(copyChallengeLevel(strong.seat.events, f, roomChallenge(null)), pageCopy(strong.page, KNIGHT, 16).level, 'no dungeon, no scaling');
});
