// The tier a served foe teaches a seat at past 100 (game-server/src/seatChallenge.js): the tier of the seat's own
// page copy, built at the seat's level and scaled by its standing, the dungeon and the place, as the page's build
// scales it (enemyEntity.js applyProgressionScaling). So a blow past 100 weighs the same on the page and the server.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openSeatEvents, tallyUse, noteChallenge } from '../../game-server/src/seatEvents.js';
import { copyChallengeLevel, roomChallenge, seatScaleOf } from '../../game-server/src/seatChallenge.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatLeave } from '../../game-server/src/seats.js';
import { dungeonLevel } from '../../game-server/src/levels.js';
import { heroThreat } from '../../src/systems/heroThreat.js';
import { skip, files, PARITY, seeded } from './gsLootSeats.mjs';
import { SKILLS, SKILL_COUNT, tallySkill } from '../../src/systems/skills.js';
import { progressionScaling, combatStanding, dungeonShare, foeShare, placeVeteran, challengeTier, noteSkillChallenge } from '../../src/systems/skillSoftcap.js';
import { applyProgressionScaling } from '../../src/characters/enemy/enemyEntity.js';
import { dungeonRarityTier } from '../../src/systems/loot/lootRarity.js';
import { ENEMY_BASICS } from '../../src/characters/enemy/enemyBasics.js';
import { applyWildFoe, TIER_GROUND, WILD_RINGS } from '../../src/systems/wild/wildZone.js';
import { promoteEliteFoe } from '../../src/systems/eliteFoes.js';
import { foeMarkStrength } from '../../src/systems/foeStrength.js';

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

test("past 100: a foe its marks stand stronger teaches the seat as its page copy does, at its level times its strength, the seat's own scaling left out", () => {
  const { page, seat } = pair(150, 16);
  const marks = (entity) => {
    promoteEliteFoe(entity, { checkLevel: false });
    applyWildFoe(entity, { ring: WILD_RINGS, ground: TIER_GROUND.cyrodiil });
    return entity;
  };
  const copy = marks(pageCopy(page, KNIGHT, 16));
  const f = { t: KNIGHT, entity: marks({ level: 16, isClass: true, maxHealth: 100, health: 100 }), src: {} };
  const strength = foeMarkStrength(f.entity);
  assert.ok(strength > 5, `an elite of the heart stands over five times its kind (${strength})`);
  assert.ok(Math.abs(foeMarkStrength(copy) - strength) < 1e-9, "the seat's copy, scaled by its standing, reads the same strength");
  const terms = roomChallenge(ROOM.level.location);
  assert.equal(copyChallengeLevel(seat.events, f, terms), copy.challengeLevel * strength);
  const T = 2_000_000;
  noteChallenge(seat, f, T, ROOM);
  noteSkillChallenge(page, copy, T);
  assert.ok(Math.abs(seat.events.tally._skillChallenge.tier - page._skillChallenge.tier) < 1e-9, 'the seat and the page weigh the same tier');
  const named = { t: KNIGHT, entity: marks({ level: 9, isClass: true }), src: { level: 9 } };
  assert.equal(copyChallengeLevel(seat.events, named, terms), 9 * foeMarkStrength(named.entity), 'a record that names its level is not scaled, but its marks still stand');
});

// ---- the build itself: a served dungeon's foes are scaled as the page's build scales them (foes.js _build) ----
/** What a foe's build left of its scaling. */
const scaledOf = (e) => ({ maxHealth: e.maxHealth, health: e.health, skills: e.skills, damageScale: e.damageScale ?? 1, healthMult: e.healthMult ?? 1, heroAccuracy: e.heroAccuracy ?? 0, challengeLevel: e.challengeLevel, progression: e.progression ?? null });
/** `plain`, an unscaled build, with `scaling` laid on a copy of it as the build lays it. */
const scaledBy = (plain, scaling) => scaledOf(applyProgressionScaling({ maxHealth: plain.maxHealth, health: plain.health, skills: plain.skills, level: plain.level, isClass: plain.isClass, damageScale: plain.damageScale, healthMult: plain.healthMult }, scaling));

test('build: a served dungeon’s layout foe has the health and skill its page’s build gives it for the seat the room stands for; a rest’s encounter the place’s alone; a record that names its level, and a led foe, none', { skip, timeout: 120_000 }, async () => {
  const { page, seat } = pair(140, 25);
  seat.renown = 40;
  const foes = new RoomFoes({ level: dungeonLevel(files, PARITY), rolls: seeded() });
  await foes.stand(25, seat);
  const type = foes.level.location.mapTableData.dungeonType;
  const terms = roomChallenge(foes.level.location);
  assert.ok(terms.share > 0 && terms.place > 0, `this dungeon scales its foes (share ${terms.share}, place ${terms.place})`);
  const hero = heroThreat(25, 40);
  assert.ok(hero.health > 1 && combatStanding(page).edge > 0, 'and this seat has a standing and a threat to scale by');
  assert.deepEqual(foes.scaleFor, { standing: combatStanding(page), hero });
  // a layout foe whose kind takes a share of it
  const of = foes.foes.find((f) => f.src.level == null && foeShare(ENEMY_BASICS[f.t]?.level ?? f.entity.level, f.entity.isClass === true) > 0);
  assert.ok(of, 'the layout holds a foe that scales');
  const fShare = foeShare(ENEMY_BASICS[of.t]?.level ?? of.entity.level, of.entity.isClass === true);
  const build = async (record, led = false) => {
    foes.rolls = seeded(3);
    return (await foes._build(record, 25, null, led)).entity;
  };
  // built as a led foe is, it is plain: that is the build with no scaling, on the same dice
  const plain = await build(of.src, true);
  assert.equal(plain.progression ?? null, null);
  const own = progressionScaling(combatStanding(page), dungeonShare(type), fShare, placeVeteran(dungeonRarityTier(type)), hero);
  const built = scaledOf(await build(of.src));
  assert.deepEqual(built, scaledBy(plain, own));
  assert.ok(built.maxHealth > plain.maxHealth && built.skills > plain.skills, `tougher than the plain build: ${built.maxHealth} health for ${plain.maxHealth}`);
  assert.deepEqual(of.entity.progression, built.progression, 'and the room’s own foe wears it');
  // a rest's encounter, a puppet on every page: the place alone
  const place = progressionScaling(null, 0, fShare, placeVeteran(dungeonRarityTier(type)), null);
  const rest = scaledOf(await build({ ...of.src, encounter: true }));
  assert.deepEqual(rest, scaledBy(plain, place));
  assert.ok(rest.maxHealth < built.maxHealth, 'less than a layout foe built for this seat');
  // an ally answers no hero, a record that names its level is as it was written
  const ally = await build({ ...of.src, allied: true });
  assert.deepEqual(ally.progression.hero, { damage: 1, health: 1, accuracy: 0 });
  const named = await build({ ...of.src, level: 9 });
  assert.equal(named.progression ?? null, null);
  // a layout foe and a rest's encounter are rolled at each struck seat's own accuracy; an ally, a named level and a plain led foe at none
  assert.equal(built.heroAccuracy, hero.accuracy, 'the layout foe carries the accuracy of the seat it was built for');
  const answers = [await build(of.src), await build({ ...of.src, encounter: true }), ally, named, plain].map((entity) => entity.answersHero === true);
  assert.deepEqual(answers, [true, true, false, false, false]);
});

test('build: a room is scaled for the seat it first stands for, and a seat that joins after changes nothing', { skip, timeout: 120_000 }, async () => {
  const rooms = new RoomTable({ placeOf: (key) => dungeonLevel(files, key), log: () => {} });
  const seated = (account, level) => {
    const conn = { send: () => {}, close: () => {}, open: () => true };
    return seatPlayer({ rooms, conn, roomKey: PARITY, who: { s: account, n: account, cl: level, wa: [1, 0] }, hello: { tok: 't', vt: 1 }, log: () => {}, clock: () => 1000, foes: true, vitals: 'enforce' });
  };
  const first = seated('acct-first', 30);
  await first.welcomed;
  const room = rooms.get(PARITY);
  await room.foes.ready;
  const stoodFor = room.foes.scaleFor;
  assert.deepEqual(stoodFor, seatScaleOf(first));
  assert.ok(stoodFor.hero?.health > 1, `the first seat’s level pays a hero’s threat (level ${first.level})`);
  const second = seated('acct-second', 1);
  await second.welcomed;
  assert.equal(room.foes.scaleFor, stoodFor);
  seatLeave(rooms, second, 2000, () => {});
  seatLeave(rooms, first, 2000, () => {});
});

test('build: a foe its page stands loose in a served dungeon and leads is scaled for its asker, as that page’s build scales it, whoever the room first stood for; and it is carried out of no dungeon', { skip, timeout: 120_000 }, async () => {
  const { page, seat } = pair(140, 25);
  seat.renown = 40;
  const foes = new RoomFoes({ level: dungeonLevel(files, PARITY), rolls: seeded() });
  // the room stood for nobody's terms: a layout foe of it answers no standing
  await foes.stand(1);
  assert.equal(foes.scaleFor, null);
  const spot = [...foes.foes[0].ai.feet];
  Object.assign(seat, { rid: 'rid-ann', name: 'ann', shadow: { anchored: true, motor: { pos: [...spot] } }, send: () => {} });
  const type = foes.level.location.mapTableData.dungeonType;
  const hero = heroThreat(25, 40);
  const ask = (n, more = {}) => ({ n, t: ORC, p: [...spot], y: null, gender: 'unspecified', passive: false, led: true, ...more });
  const stood = async (a) => {
    foes.rolls = seeded(3);
    return foes.askStand(seat, a, 1000).stood;
  };
  const led = await stood(ask(1));
  assert.ok(led?.led && led.entity.level >= 1);
  // the same kind on the same dice with no scaling: a led foe's build as a building has it
  foes.rolls = seeded(3);
  const plain = (await foes._build({ mobileType: ORC, gender: 'unspecified', x: spot[0], y: spot[1], z: spot[2], spawnDistanceType: 0 }, 25, null, true)).entity;
  assert.equal(plain.progression ?? null, null);
  const fShare = foeShare(ENEMY_BASICS[ORC].level, false);
  const own = progressionScaling(combatStanding(page), dungeonShare(type), fShare, placeVeteran(dungeonRarityTier(type)), hero);
  assert.deepEqual(scaledOf(led.entity), scaledBy(plain, own));
  assert.ok(led.entity.maxHealth > plain.maxHealth, `tougher than the plain build: ${led.entity.maxHealth} health for ${plain.maxHealth}`);
  assert.deepEqual(led.rec.street.dungeon, { standing: combatStanding(page), hero }, 'by its asker’s own terms');
  // a foe the server runs itself for an ask, with no page to lead it, is a rest's encounter's kin: the place alone
  const full = (await stood(ask(2, { led: false }))).entity;
  assert.deepEqual(scaledOf(full), scaledBy(plain, progressionScaling(null, 0, fShare, placeVeteran(dungeonRarityTier(type)), null)));
  // a dungeon is one room: its led foes go with it and ride no carries, and an ask in it finds none a cell left
  led.entity.health = 1;
  assert.equal(foes.ledLeft(seat, true), 1);
  assert.equal(seat.events.carry.foes ?? null, null);
  seat.events.carry.foes = [{ n: 9, rec: { mobileType: ORC }, level: 25, health: 1, maxHealth: 50, dead: false, feet: [...spot], yaw: 0, quest: false, box: null, at: foes.loot.clock() }];
  const fresh = await stood(ask(9));
  assert.deepEqual([fresh.entity.health === fresh.entity.maxHealth, seat.events.carry.foes.length], [true, 1]);
});
