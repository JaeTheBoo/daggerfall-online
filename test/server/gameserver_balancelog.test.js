// The balance log (game-server/src/balanceLog.js): each blow followed from its roll to the health it took, summed by
// source into a line a kill, a death and a visit. The first tests drive the module with stand-in rooms, foes and
// seats; the last lands blows through a real room's foes, and needs the game files.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { registerFormulaOverride, calculateAttackDamage, noteBlowStep } from '../../src/combat/formulas.js';
import { applySpell } from '../../src/systems/effects.js';
import { templateByIndex } from '../../src/systems/item/itemTemplates.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { GS_DOOR_STEP } from '../../src/net/gsWire.js';
import { SKILLS } from '../../src/systems/skills.js';
import { renownKillXp, renownPartyXp } from '../../src/net/renown.js';
import { stockSheet } from '../../game-server/src/character.js';
import { loadGameFiles, dungeonLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { rollAtSeat } from '../../game-server/src/seatRolls.js';
import { colliderOfPlace } from '../../game-server/src/places.js';
import { standInRoom, standInFoe, standInSeat } from '../balanceStandIns.mjs';
import {
  BALANCE_LINE,
  FIGHT_GAP_MS,
  HARM_LINES_MOST,
  sourceOf,
  noteFoeStruck,
  noteFelledBlow,
  noteSeatStruck,
  noteGuarded,
  noteSeatDied,
  noteVisitEnded,
  withSpellLanding,
  noteSeatRose,
  noteHealthRegained,
  noteHealed,
  noteUsed,
  noteItemUsed,
  noteSpent,
  noteSkillUse,
  noteLooted,
  noteRoomStood,
} from '../../game-server/src/balanceLog.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

/** Every roll of the attack formula answers `damage`, noting `rolled`, a `backstab` step when one is given, and an
 *  armour step down to `damage`. */
function pinnedRoll(t, rolled, damage, { critical = false, backstab = 0 } = {}) {
  registerFormulaOverride('calculateAttackDamage', (_attacker, _target, opts) => {
    opts.notes.rolled = rolled;
    opts.notes.hit = damage > 0;
    opts.notes.critical = critical;
    opts.notes.backstab = backstab > 0;
    noteBlowStep(opts.notes, 'backstab', rolled, rolled + backstab);
    noteBlowStep(opts.notes, 'armour', rolled + backstab, damage);
    return damage;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
}

test('balance log: a blow is named by what struck it', () => {
  const longsword = { group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 7 };
  assert.deepEqual(sourceOf({ kind: 'melee', weapon: longsword }, null), { how: 'melee', with: templateByIndex(WEAPONS.Longsword).name, metal: 'Ebony' });
  assert.deepEqual(sourceOf({ kind: 'melee', weapon: null }, null), { how: 'melee', with: 'Hand-to-Hand' });
  const bow = { group: 'Weapons', templateIndex: WEAPONS.Long_Bow, material: 0 };
  assert.deepEqual(sourceOf({ kind: 'arrow' }, { weapon: bow }), { how: 'arrow', with: templateByIndex(WEAPONS.Long_Bow).name, metal: 'Iron' }, 'a shaft names its bow');
  assert.deepEqual(sourceOf({ kind: 'melee' }, { companion: 7 }), { how: 'companion', with: 'Orc', attack: 'melee' });
  assert.deepEqual(sourceOf({ kind: 'spell' }, { power: 'Chain Lightning' }), { how: 'power', with: 'Chain Lightning' });
  assert.deepEqual(sourceOf({ kind: 'spell', element: 3 }, { round: true }), { how: 'spellRound', element: 'shock' });
  assert.deepEqual(sourceOf({ kind: 'spell' }, { told: 'world' }), { how: 'told', with: 'spell', why: 'world' });
  const spell = { name: 'Fireball', element: 0, effects: [{ type: 4, subType: 0 }] };
  const named = sourceOf({ kind: 'spell', element: 0 }, { spell, via: 'cast' });
  assert.deepEqual([named.how, named.with, named.element, named.via, named.effects.length], ['spell', 'Fireball', 'fire', 'cast', 1]);
});

test('balance log: a kill writes the foe, what struck it, each step from the roll and what landed', (t) => {
  pinnedRoll(t, 14, 10, { critical: true });
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  calculateAttackDamage(seat.sheet, foe.entity, {});
  noteFoeStruck(room, foe, seat, { dmg: 12, how: { kind: 'melee', weapon: null }, source: null, struck: 12, taken: 12, spared: false, reached: 12, killed: false }, 1000);
  noteFoeStruck(room, foe, seat, { dmg: 30, how: { kind: 'spell' }, source: { power: 'Hammerfall' }, struck: 24, taken: 24, spared: false, reached: 24, killed: true }, 2500);
  const [kill] = balance();
  assert.equal(kill.kind, 'kill');
  assert.deepEqual([kill.foe.kind, kill.foe.level, kill.foe.damageScale, kill.foe.place], ['Orc', 6, 1.25, 2]);
  assert.equal(kill.seconds, 1.5, 'from its first blow to its last');
  assert.deepEqual(kill.killer, { id: 'r0123456789abcdef0123', name: 'Tester', level: 5, renown: 3, health: 60 }, 'its realm character id joins it to the relay\'s lines');
  assert.deepEqual(kill.killedBy, { how: 'power', with: 'Hammerfall' });
  assert.deepEqual(kill.fighters, ['Tester']);
  const [power, melee] = kill.taken;
  assert.deepEqual(melee, { how: 'melee', with: 'Hand-to-Hand', blows: 1, hits: 1, misses: 0, crits: 1, rolled: 14, steps: { armour: -4, technique: 2 }, landed: 12, most: 12, kills: 0 }, 'the roll, the armour the formula noted, the technique after it');
  assert.deepEqual([power.rolled, power.steps, power.landed, power.kills], [30, { boss: -6 }, 24, 1], 'a boss\'s ward is a step of its own');
});

test('balance log: a backstab is a step of its own, and a tally counts the blows that took one', (t) => {
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  pinnedRoll(t, 14, 70, { backstab: 80 });
  calculateAttackDamage(seat.sheet, foe.entity, {});
  noteFoeStruck(room, foe, seat, { dmg: 70, how: { kind: 'melee', weapon: null }, source: null, struck: 40, taken: 40, spared: false, reached: 40, killed: false }, 1000);
  pinnedRoll(t, 14, 10);
  calculateAttackDamage(seat.sheet, foe.entity, {});
  noteFoeStruck(room, foe, seat, { dmg: 10, how: { kind: 'melee', weapon: null }, source: null, struck: 10, taken: 10, spared: false, reached: 10, killed: false }, 1500);
  noteFoeStruck(room, foe, seat, { dmg: 10, how: { kind: 'spell' }, source: { power: 'Hammerfall' }, struck: 10, taken: 10, spared: false, reached: 10, killed: true }, 2000);
  const [kill] = balance();
  const melee = kill.taken.find((tally) => tally.how === 'melee');
  const power = kill.taken.find((tally) => tally.how === 'power');
  assert.deepEqual([melee.blows, melee.backstabs, melee.rolled, melee.steps.backstab], [2, 1, 28, 80], 'the roll before the backstab, the backstab after it');
  assert.equal(Object.hasOwn(power, 'backstabs'), false, 'a tally with no backstab says no count');
});

test('balance log: a blow whose foe fell to what rode its roll counts in its striker\'s visit, and in no kill', (t) => {
  pinnedRoll(t, 14, 10);
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  calculateAttackDamage(seat.sheet, foe.entity, {});
  noteFoeStruck(room, foe, seat, { dmg: 40, how: { kind: 'spell' }, source: { power: 'Quick Cut' }, struck: 40, taken: 40, spared: false, reached: 40, killed: true }, 1000);
  noteFelledBlow(foe, seat, { dmg: 12, how: { kind: 'melee', weapon: null } }, 1000);
  const helper = { ...standInSeat(), ci: 'r1111111111111111111', name: 'Helper' };
  noteFelledBlow(foe, helper, { dmg: 12, how: { kind: 'melee', weapon: null }, ally: true }, 1000);
  noteVisitEnded(room, seat, 2000);
  noteVisitEnded(room, helper, 2000);
  const [kill, visit, ...rest] = balance();
  assert.deepEqual(kill.taken.map((tally) => tally.how), ['power'], 'the foe took none of the blow');
  const melee = visit.dealt.find((tally) => tally.how === 'melee');
  const expected = { how: 'melee', with: 'Hand-to-Hand', blows: 1, hits: 1, misses: 0, crits: 0, rolled: 14, landed: 0, most: 0, kills: 0 };
  assert.deepEqual(melee, { ...expected, steps: { armour: -4, technique: 2, felledFirst: -12 }, outcomes: { felledFirst: 1 } }, 'the roll and its steps, cut to nothing by the fall');
  assert.equal(visit.damageDealt, 40, 'what the visit dealt is still the health it took');
  assert.deepEqual(rest, [], 'a seat\'s ally is no foe the balance weighs');
});

test('balance log: a foe\'s blow at a seat, the guards allowed after it, the death and the visit', (t) => {
  pinnedRoll(t, 11, 8);
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  noteFoeStruck(room, foe, seat, { dmg: 5, how: { kind: 'melee', weapon: null }, source: { charge: true }, struck: 5, taken: 5, spared: false, reached: 5, killed: false }, 1000);
  // the server rolls a foe's blow with its scale held out, and its count scales it (seatRolls.js rollAtSeat)
  rollAtSeat(foe.entity, seat, () => calculateAttackDamage(foe.entity, seat.sheet, {}));
  const counted = {};
  noteSeatStruck(room, seat, foe, { dmg: 9, raw: 11.25, counted: 11.25, attack: 'melee', spell: false, countedBlow: counted }, 2000);
  noteSeatStruck(room, seat, foe, { dmg: 0, raw: 0, counted: 0, attack: 'arrow', spell: false, countedBlow: null }, 2100);
  noteGuarded(counted, { steps: [[1, 4], [GS_DOOR_STEP.evade, 0]], back: 4, raised: 0 });
  noteSeatDied(room, seat, { why: 'its own', count: -2, max: 60 }, 2200);
  noteVisitEnded(room, seat, 9000);
  noteVisitEnded(room, seat, 9500);
  const [death, visit, harm, ...more] = balance();
  assert.equal(more.length, 0, 'a visit is written once, and what hurt it after it');
  assert.deepEqual([death.source, death.attack, death.rank, death.landed], ['Orc', 'melee', 'plain', 7.25], 'what took the most health before the death');
  assert.deepEqual(harm, { kind: 'harm', room: 'dungeon:1', where: 'dungeon', id: 'r0123456789abcdef0123', playerLevel: 5, source: 'Orc', attack: 'melee', rank: 'plain', hits: 1, blows: 1, landed: 7.25, most: 11.25, share: 0.121, mostShare: 0.188, visits: 1 }, 'the arrow that missed took nothing, so it has no line');
  assert.deepEqual([death.kind, death.why, death.count, death.who.name, death.who.career], ['death', 'its own', -2, 'Tester', 'Warrior']);
  const [blow, miss] = death.blows;
  assert.deepEqual([blow.how, blow.foe.kind, blow.rolled, blow.landed], ['melee', 'Orc', 11, 7.25]);
  assert.deepEqual(blow.steps, { armour: -3, partyAndTelegraph: 1, foeScale: 2.25, lootPowers: -4 }, 'the roll\'s armour, the room\'s weights, the foe\'s scale and the guard its claim was allowed');
  assert.deepEqual([miss.how, miss.hit, miss.landed], ['arrow', false, 0]);
  assert.deepEqual([visit.kind, visit.kills, visit.deaths, visit.damageDealt, visit.damageTaken], ['visit', 0, 1, 5, 7.25]);
  assert.equal(visit.fightSeconds, 1.1, `quiets under ${FIGHT_GAP_MS} ms count as the fight`);
  assert.equal(visit.secondsFromFirstBlow, 8);
  assert.deepEqual(visit.dealt.map((tally) => tally.how), ['charge']);
  const taken = visit.taken.find((tally) => tally.how === 'melee');
  assert.deepEqual([taken.foe, taken.blows, taken.landed, taken.steps.lootPowers], ['Orc', 1, 7.25, -4]);
});

test('balance log: a seat\'s Dodging is counted on the blows it turned, a dodge and a graze, and the graze is a step', (t) => {
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  /** A foe's blow at the seat whose roll of `rolled` the seat's Dodging turned (`dodged` or `grazed`), as noted. */
  const turnedBlow = (/** @type {string} */ outcome, /** @type {number} */ rolled, /** @type {number} */ nowMs) => {
    registerFormulaOverride('calculateAttackDamage', (_attacker, _target, opts) => {
      opts.notes.rolled = rolled;
      opts.notes.hit = rolled > 0;
      opts.notes[outcome] = true;
      return rolled;
    });
    const dmg = rollAtSeat(foe.entity, seat, () => calculateAttackDamage(foe.entity, seat.sheet, {}));
    noteSeatStruck(room, seat, foe, { dmg, raw: dmg, counted: dmg, attack: 'melee', spell: false, countedBlow: null }, nowMs);
    return dmg;
  };
  assert.equal(turnedBlow('dodged', 0, 1000), 0);
  assert.equal(turnedBlow('grazed', 10, 1100), 5, 'the formula\'s tail grazes the core\'s roll');
  noteVisitEnded(room, seat, 5000);
  const [visit] = balance();
  const taken = visit.taken.find((/** @type {any} */ tally) => tally.how === 'melee');
  assert.deepEqual([taken.blows, taken.hits, taken.misses, taken.landed], [2, 1, 1, 5]);
  assert.deepEqual(taken.outcomes, { dodged: 1, grazed: 1 });
  assert.equal(taken.steps.graze, -5);
});

test('balance log: a spell landing is one blow, its roll the magnitudes before the target\'s save', () => {
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  const damage = { type: 4, subType: 0, magnitudeBaseLow: 20, magnitudeBaseHigh: 20, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1, durationBase: 0, durationMod: 0, durationPerLevel: 1, chanceBase: 0, chanceMod: 0, chancePerLevel: 1 };
  const spell = { name: 'Test Bolt', element: 0, rangeType: 2, effects: [damage] };
  const target = { career: {}, maxMagicka: 100, magicka: 0, level: 1, health: 500, maxHealth: 500, skills: new Array(40).fill(50), stats: { intelligence: 50, willpower: 50 } };
  const answer = withSpellLanding(
    room,
    { seat, target: null, foe, spell, via: 'foe' },
    () =>
      applySpell(spell, 1, target, {
        hurt: (n) => noteSeatStruck(room, seat, foe, { dmg: n, raw: n, counted: n, attack: 'spell', spell: true, countedBlow: null }, 0),
      }, () => 0.9),
    (landed) => ({ landed: !!landed }),
  );
  assert.ok(answer, 'the landing answers what the spell answered');
  noteSeatDied(room, seat, { why: 'its own', count: 0, max: 60 }, 0);
  const [{ blows }] = balance();
  assert.equal(blows.length, 1, 'one landing, one blow');
  const [bolt] = blows;
  assert.deepEqual([bolt.how, bolt.with, bolt.element, bolt.foe.kind, bolt.rolled], ['spell', 'Test Bolt', 'fire', 'Orc', 20]);
  const stepped = bolt.rolled + Object.values(bolt.steps).reduce((sum, change) => sum + change, 0);
  assert.equal(stepped, bolt.landed, 'the roll and its steps come to what landed');
});

test('balance log: a room\'s own landing writes a kill with the blows its foe took', { skip }, async () => {
  const lines = [];
  const level = dungeonLevel(loadGameFiles(ARENA2), 'dungeon:m131233');
  const foes = new RoomFoes({ level, rolls: () => 0.5, log: (line) => lines.push(line) });
  await foes.stand(5);
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  foes.level = { ...foes.level, collider: colliderOfPlace({ v: 1, room: 'dungeon:m131233', buckets: [{ key: 'floor', tris: floor }] }) };
  const f = foes.foes[0];
  const seat = { rid: 'seat0001', name: 'Tester', level: 5, sheet: stockSheet(), shadow: { anchored: true, motor: { pos: [0, 0, 0] } } };
  for (let k = 0; k < 400 && !f.dead; k++) foes._land(f, seat, 5, 1000 + k * 100, { kind: 'melee', weapon: null });
  assert.ok(f.dead, 'the foe fell');
  const kill = lines.filter((line) => line.startsWith(BALANCE_LINE)).map((line) => JSON.parse(line.slice(BALANCE_LINE.length))).find((line) => line.kind === 'kill');
  assert.ok(kill, 'its kill is written');
  assert.equal(kill.room, foes.key);
  assert.equal(kill.foe.type, f.t);
  const [melee] = kill.taken;
  assert.equal(melee.how, 'melee');
  assert.equal(melee.kills, 1);
  assert.ok(melee.landed >= f.entity.maxHealth, 'what landed felled it');
});

test('balance log: a kill says what it paid its killer - its Renown with the party\'s bonus, the Tribute and the mark', () => {
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  noteFoeStruck(room, foe, seat, { dmg: 50, how: { kind: 'melee', weapon: null }, source: { charge: true }, struck: 50, taken: 50, spared: false, reached: 50, killed: true, paid: { l: 6, p: 2, tg: 15, hm: 1 } }, 1000);
  noteVisitEnded(room, seat, 2000);
  const [kill, visit] = balance();
  const renown = renownPartyXp(renownKillXp(6, 3), 2);
  assert.deepEqual(kill.pays, { renown, party: 2, tribute: 15, huntersMark: true });
  assert.equal(visit.renownFromKills, renown, 'the visit sums its kills\' Renown');
  const { room: other, balance: unpaid } = standInRoom();
  noteFoeStruck(other, standInFoe(), standInSeat(), { dmg: 50, how: { kind: 'melee' }, source: null, struck: 50, taken: 50, spared: false, reached: 50, killed: true }, 1000);
  assert.equal(unpaid()[0].pays, null, 'a kill no home heard pays nothing the log can name');
});

test('balance log: a visit sums what kept the seat going and what it earned - heals by cause, drinks, pools, skill uses and loot', () => {
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  noteHealthRegained(seat, 30);
  noteHealthRegained(seat, 12.5);
  noteHealed(seat, 'leech', 4);
  noteHealed(seat, 'leech', 1);
  noteHealed(seat, 'potion', 0);
  noteUsed(seat, 'potion', 'health');
  noteUsed(seat, 'potion', 'health');
  noteItemUsed(seat, WEAPONS.Dagger);
  noteSpent(seat, 'm', 12);
  noteSpent(seat, 'f', 3.5);
  noteSkillUse(seat, SKILLS.LongBlade, 2);
  noteLooted(seat, foe, { gold: 40, item: null, worth: 40 });
  noteLooted(seat, foe, { gold: 0, item: { rarity: 'magic' }, worth: 120 });
  noteLooted(seat, null, { gold: 0, item: { name: 'a pile\'s piece' }, worth: 5 });
  noteFoeStruck(room, foe, seat, { dmg: 5, how: { kind: 'melee' }, source: null, struck: 5, taken: 5, spared: false, reached: 5, killed: false }, 1000);
  noteVisitEnded(room, seat, 1500);
  const [visit] = balance();
  assert.equal(visit.healthRegained, 42.5);
  assert.deepEqual(visit.heals, { leech: 5 }, 'a heal the count had no room for is no heal');
  assert.deepEqual(visit.used, { potion: { health: 2 }, item: { [templateByIndex(WEAPONS.Dagger).name]: 1 } });
  assert.deepEqual(visit.spent, { magicka: 12, fatigue: 3.5 });
  assert.deepEqual(visit.skillUses, { LongBlade: 2 }, 'a skill by its code name, the same in every language');
  assert.deepEqual([visit.goldLooted, visit.worthLooted], [40, 165]);
  assert.deepEqual(visit.looted, [
    { from: 'Orc', marks: [], gold: 40, pieces: 1, worth: 160, rarities: { magic: 1 } },
    { from: 'a pile', marks: [], gold: 0, pieces: 1, worth: 5, rarities: { common: 1 } },
  ]);
  const { room: quiet, balance: none } = standInRoom();
  const walker = standInSeat();
  noteSkillUse(walker, SKILLS.Running, 4);
  noteVisitEnded(quiet, walker, 1000);
  assert.equal(none().length, 0, 'a seat that neither fought nor died there writes no visit');
});

test('balance log: a visit says how each death went - how it rose, how long it lay, how soon it fought again, and when it left', () => {
  const { room, balance } = standInRoom();
  const foe = standInFoe();
  const seat = standInSeat();
  noteFoeStruck(room, foe, seat, { dmg: 5, how: { kind: 'melee' }, source: null, struck: 5, taken: 5, spared: false, reached: 5, killed: false }, 1000);
  noteSeatDied(room, seat, { why: 'its own', count: -4, max: 60 }, 2000);
  noteSeatRose(seat, 'the starting dungeon', 30, 5000);
  noteSeatRose(seat, 'joined again', 30, 5500);
  noteFoeStruck(room, foe, seat, { dmg: 5, how: { kind: 'melee' }, source: null, struck: 5, taken: 5, spared: false, reached: 5, killed: false }, 7000);
  noteSeatDied(room, seat, { why: 'its own', count: 0, max: 60 }, 9000);
  noteVisitEnded(room, seat, 9500);
  const visit = balance().find((line) => line.kind === 'visit');
  assert.equal(visit.deaths, 2);
  assert.deepEqual(visit.afterDeaths, [
    { secondsIn: 1, rose: 'the starting dungeon', roseAtHealth: 30, secondsDown: 3, secondsToFightAgain: 2 },
    { secondsIn: 8, rose: null, roseAtHealth: null, secondsDown: null, secondsToFightAgain: null },
  ], 'a death rises once; the last one never rose here');
  assert.equal(visit.secondsFromLastDeathToLeave, 0.5);
});

test('balance log: a visit\'s harm lines are summed by foe, attack and rank, and count each foe\'s visit once', () => {
  const { room, balance } = standInRoom();
  const seat = standInSeat();
  const elite = standInFoe(1);
  elite.entity.eliteFoe = true;
  const hit = (/** @type {any} */ foe, /** @type {string} */ attack, /** @type {number} */ took) => noteSeatStruck(room, seat, foe, { dmg: took, raw: took, counted: took, attack, spell: false, countedBlow: null }, 1000);
  hit(standInFoe(), 'melee', 6);
  hit(standInFoe(2), 'melee', 9);
  hit(standInFoe(), 'arrow', 3);
  hit(elite, 'melee', 30);
  noteVisitEnded(room, seat, 2000);
  const harms = balance().filter((line) => line.kind === 'harm');
  assert.deepEqual(harms.map((harm) => [harm.source, harm.attack, harm.rank, harm.hits, harm.landed, harm.most, harm.share, harm.visits]), [
    ['Orc', 'melee', 'elite', 1, 30, 30, 0.5, 1],
    ['Orc', 'melee', 'plain', 2, 15, 9, 0.25, 0],
    ['Orc', 'arrow', 'plain', 1, 3, 3, 0.05, 0],
  ], 'a share is in whole health bars, and the first line of a foe counts its visit');
  for (const harm of harms) assert.ok(Object.values(harm).every((value) => value === null || typeof value !== 'object'), 'every field is one value');
});

test('balance log: one visit writes so many harm lines at most, the most damage first', () => {
  const { room, balance } = standInRoom();
  const seat = standInSeat();
  for (let type = 0; type < HARM_LINES_MOST + 5; type++) {
    noteSeatStruck(room, seat, { ...standInFoe(type), t: type }, { dmg: type + 1, raw: type + 1, counted: type + 1, attack: 'melee', spell: false, countedBlow: null }, 1000);
  }
  noteVisitEnded(room, seat, 2000);
  const harms = balance().filter((line) => line.kind === 'harm');
  assert.equal(harms.length, HARM_LINES_MOST);
  assert.deepEqual(harms.map((harm) => harm.landed), harms.map((_, place) => HARM_LINES_MOST + 5 - place), 'the least are the ones left out');
});

test('balance log: a harm line says where in the world its room is', () => {
  const placed = (/** @type {string} */ key, /** @type {any} */ level) => {
    const { room, balance } = standInRoom();
    Object.assign(room, { key, level });
    const seat = standInSeat();
    noteSeatStruck(room, seat, standInFoe(), { dmg: 5, raw: 5, counted: 5, attack: 'melee', spell: false, countedBlow: null }, 1000);
    noteVisitEnded(room, seat, 2000);
    return balance().find((line) => line.kind === 'harm').where;
  };
  assert.equal(placed('dungeon:m12', { location: {} }), 'dungeon');
  assert.equal(placed('dungeon:m12', { location: { wildHall: { ring: 2 } } }), 'Cyrodiil', 'a hall of Cyrodiil is Cyrodiil\'s');
  assert.equal(placed('interior:m12', { location: {} }), 'building');
  assert.equal(placed('world:3,4', { field: true, location: null }), 'open world', 'a cell of the Bay\'s ground');
});

test('balance log: a room\'s line names what it stood, for whom, and its hero threat', () => {
  const { room, balance } = standInRoom();
  room.playerLevel = 14;
  const orc = standInFoe(0);
  const dead = { ...standInFoe(1), dead: true };
  const elite = { t: 7, i: 2, entity: { level: 6, maxHealth: 200, damageScale: 3.75, eliteFoe: true } };
  noteRoomStood(room, standInSeat(), [orc, dead, elite], { hero: { damage: 1.31, health: 1.17, missCut: 6, level: 4, renown: 0 }, standing: 0.5 });
  const [line] = balance();
  assert.deepEqual([line.kind, line.level, line.for.name, line.standing], ['room', 14, 'Tester', 0.5]);
  assert.deepEqual(line.hero, { damage: 1.31, health: 1.17, missCut: 6, level: 4, renown: 0 });
  assert.deepEqual(line.foes, [
    { kind: 'Orc', level: 6, marks: [], count: 2, dead: 1, health: 40, damageScale: 1.25 },
    { kind: 'Orc', level: 6, marks: ['elite'], count: 1, dead: 0, health: 200, damageScale: 3.75 },
  ]);
  assert.equal(line.far, 0, 'near a city, or in no dungeon');
  noteRoomStood(room, null, [], null);
  assert.equal(balance().length, 1, 'a room with no foes of its own writes nothing');
  noteRoomStood({ ...room, farGrade: 2 }, null, [orc], null);
  assert.equal(balance()[1].far, 2, 'a dungeon far from a city says its grade');
});
