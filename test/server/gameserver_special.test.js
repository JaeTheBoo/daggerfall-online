// The special foes of the street on the game server: a raid's leader, the season's Colossus, a hunter's mark and a
// staff event's mini boss. Each is a mark its page's ask names (src/net/gsWire.js readGsStand). The server wears the
// sheet by the rule its page's promoters use (src/systems/dungeon/foeMarks.js wearStreetMarks), holds its health,
// and takes a mini boss's blows by the rule of its page's own door.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsStand, GS_STAND_BOSS_HP_MAX } from '../../src/net/gsWire.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { wearStreetMarks } from '../../src/systems/dungeon/foeMarks.js';
import { ELITE_FOE_HEALTH_MULT, COLOSSUS_HEALTH, STAFF_BOSS_HIT_SHARE, STAFF_BOSS_SPELL_TAKEN, promoteRaidLeader, promoteColossus, promoteStaffBoss, staffBossTaken, staffBossHit } from '../../src/systems/eliteFoes.js';
import { bossTraitMask, giveBossTraits } from '../../src/systems/bossTraits.js';
import { COLOSSUS_TRAITS } from '../../src/scenes/seasonHost.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const RAT = 0;
const HERE = [40000, 12, 90000];
const TWO = ['warded', 'stoneskin'];

const seatAt = (pos, account) => {
  const sent = [];
  const shadow = new FieldBody({});
  shadow.push({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
  shadow.step(0);
  return { rid: `rid-${account}`, account, name: account, level: 7, sheet: null, shadow, send: (f) => sent.push(f), sent };
};
const ask = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, ...more });
async function room() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  return foes;
}
/** A fresh foe's sheet, as a build leaves it before any mark. */
const fresh = () => ({ level: 10, maxHealth: 100, health: 100, items: [] });
/** What of a sheet a blow or a bar reads. */
const sheetOf = (e) => ({ max: e.maxHealth, health: e.health, mult: e.healthMult, blows: e.damageScale, elite: e.eliteFoe === true, traits: e.bossTraits ?? [], leader: !!e.raidLeader, colossus: e.colossus === true, boss: !!e.staffBoss });

test('gs wire: an ask names a raid’s leader, the Colossus and a hunter’s mark on an elite alone, and a mini boss by the health it stands on', () => {
  const frame = { t: 'stand', n: 1, m: 0, p: [0, 0, 0], ld: 1 };
  const read = (more) => readGsStand({ ...frame, ...more });
  assert.deepEqual([read({ z: 1, bt: 3, rl: 1 }).leader, read({ z: 1, bt: 7, rl: 2 }).leader, 'leader' in read({ z: 1 })], [1, 2, false]);
  assert.deepEqual([read({ z: 1, rl: 1, hm: 1 }).ownDrop, 'ownDrop' in read({ z: 1, rl: 1 })], [true, false]);
  assert.deepEqual([read({ sb: 1, hp: 1 }).boss, read({ sb: 1, hp: GS_STAND_BOSS_HP_MAX }).boss, 'boss' in read({})], [{ hp: 1 }, { hp: GS_STAND_BOSS_HP_MAX }, false]);
  assert.equal(read({ sb: 1, hp: 40, q: 1 }).quest, true, 'beside any other mark');
  const bad = [{ rl: 1 }, { cp: 1, rl: 1 }, { z: 1, rl: 3 }, { z: 1, rl: 0 }, { z: 1, hm: 1 }, { z: 1, rl: 2, hm: 1 }, { z: 1, rl: 1, hm: 2 }];
  const badBoss = [{ sb: 1 }, { hp: 50 }, { sb: 1, hp: 0 }, { sb: 1, hp: 1.5 }, { sb: 1, hp: GS_STAND_BOSS_HP_MAX + 1 }, { sb: 2, hp: 50 }, { sb: 1, hp: 50, z: 1 }, { sb: 1, hp: 50, cp: 1 }];
  for (const marks of [...bad, ...badBoss]) assert.equal(read(marks), null, JSON.stringify(marks));
});

test('special foes: the one rule wears a leader, the Colossus and a mini boss as their page’s promoters do, with no loot laid on', () => {
  // a raid's leader: an elite with its two traits, where a plain elite keeps one
  const page = fresh();
  promoteRaidLeader(page, { name: 'Orc Warlord' });
  giveBossTraits(page, TWO);
  const leader = fresh();
  wearStreetMarks(leader, { eliteFoe: true, traits: bossTraitMask(TWO), leader: 1 });
  assert.deepEqual(sheetOf(leader), sheetOf(page));
  assert.deepEqual([sheetOf(leader).mult, sheetOf(leader).traits, leader.items, page.items.length > 0], [ELITE_FOE_HEALTH_MULT, TWO, [], true]);
  const elite = fresh();
  wearStreetMarks(elite, { eliteFoe: true, traits: bossTraitMask(TWO) });
  assert.deepEqual([sheetOf(elite).traits, sheetOf(elite).leader], [['warded'], false]);
  // the Colossus: a leader on COLOSSUS_HEALTH times the health, with its three
  const giant = fresh();
  promoteColossus(giant, { name: 'the Colossus' });
  giveBossTraits(giant, [...COLOSSUS_TRAITS]);
  const colossus = fresh();
  wearStreetMarks(colossus, { eliteFoe: true, traits: bossTraitMask(COLOSSUS_TRAITS), leader: 2 });
  assert.deepEqual(sheetOf(colossus), sheetOf(giant));
  assert.deepEqual([colossus.maxHealth, sheetOf(colossus).mult, sheetOf(colossus).traits.length, colossus.items], [100 * ELITE_FOE_HEALTH_MULT * COLOSSUS_HEALTH, ELITE_FOE_HEALTH_MULT * COLOSSUS_HEALTH, 3, []]);
  promoteColossus(giant, { name: 'the Colossus' });
  assert.equal(giant.maxHealth, colossus.maxHealth, 'crowned once');
  // a leader's mark is an elite's alone, and no other number is one
  for (const e of [{ leader: 1 }, { eliteFoe: true, leader: 3 }]) {
    const none = fresh();
    wearStreetMarks(none, e);
    assert.deepEqual([sheetOf(none).leader, sheetOf(none).colossus], [false, false], JSON.stringify(e));
  }
  // a mini boss: on the health its page stood it on, never under its kind's own, with an elite's blows
  const staffs = fresh();
  promoteStaffBoss(staffs, { healthX: 10 });
  const boss = fresh();
  wearStreetMarks(boss, { boss: { hp: staffs.maxHealth } });
  assert.deepEqual(sheetOf(boss), sheetOf(staffs));
  assert.deepEqual([boss.maxHealth, boss.minMetalToHit, boss.armor, boss.items, staffs.items.length > 0], [1000, staffs.minMetalToHit, staffs.armor, [], true]);
  const weak = fresh();
  wearStreetMarks(weak, { boss: { hp: 1 } });
  assert.deepEqual([weak.maxHealth, weak.health, sheetOf(weak).boss], [100, 100, true]);
});

test('special foes: a blow on a mini boss is a tenth of a spell, then its share of a hundredth of the boss’s health among those fighting it', () => {
  assert.equal(staffBossTaken(4000, 5000, 1), 5000 * STAFF_BOSS_HIT_SHARE);
  assert.equal(staffBossTaken(4000, 5000, 2), 25);
  assert.equal(staffBossTaken(7, 5000, 1), 7, 'a small hit lands whole');
  assert.equal(staffBossTaken(300, 5000, 1, true), 300 * STAFF_BOSS_SPELL_TAKEN);
  assert.equal(staffBossTaken(4000, 5000, 1, true), staffBossHit(400, 5000, 1));
  assert.equal(staffBossTaken(3, 5000, 1, true), 1, 'a spell takes one at the least');
  assert.deepEqual([staffBossTaken(0, 5000, 1, true), staffBossTaken(0, 5000, 1)], [0, 0], 'and nothing of nothing');
});

test('special foes: the server stands each on its page’s ask, a hunter’s mark’s body is its kind’s own drop, and a mini boss takes its share', { skip }, async () => {
  const foes = await room();
  const at = (k) => [HERE[0] + 1 + k * 0.2, HERE[1], HERE[2]];
  const stand = async (k, more) => {
    const seat = seatAt(HERE, `acct-${k}`);
    return { seat, foe: await foes.askStand(seat, ask(1, at(k), more), 1000).stood };
  };
  const two = bossTraitMask(TWO);
  const { foe: elite } = await stand(1, { elite: true, traits: two });
  const { foe: leader } = await stand(2, { elite: true, traits: two, leader: 1 });
  const { foe: colossus } = await stand(3, { elite: true, traits: bossTraitMask(COLOSSUS_TRAITS), leader: 2 });
  const { foe: mark } = await stand(4, { elite: true, traits: two, leader: 1, ownDrop: true });
  assert.deepEqual([elite, leader, colossus, mark].map((f) => [f.entity.eliteFoe, f.entity.bossTraits.length, !!f.entity.raidLeader, f.entity.colossus === true]), [[true, 1, false, false], [true, 2, true, false], [true, 3, true, true], [true, 2, true, false]]);
  assert.deepEqual([leader.entity.healthMult / elite.entity.healthMult, colossus.entity.healthMult / elite.entity.healthMult], [1, COLOSSUS_HEALTH]);
  // an elite's body carries an elite's pieces; a hunter's mark's carries its kind's own
  assert.deepEqual([elite, leader, colossus, mark].map((f) => f.marks.elite), [true, true, true, false]);
  assert.deepEqual([leader.rec.street.leader, colossus.rec.street.leader, mark.rec.street.ownDrop, leader.rec.street.ownDrop], [1, 2, true, false]);
  // a mini boss stands on the health its page named
  const { seat, foe: boss } = await stand(5, { boss: { hp: 5000 } });
  assert.deepEqual([boss.entity.maxHealth, boss.entity.health, !!boss.entity.staffBoss, boss.entity.eliteFoe, boss.marks.elite, boss.rec.street.boss], [5000, 5000, true, true, true, { hp: 5000 }]);
  // on a town's own ground nothing scales a foe, and a mini boss is worn all the same
  foes.level.field = false;
  const { foe: inTown } = await stand(7, { boss: { hp: 700 } });
  foes.level.field = true;
  assert.deepEqual([inTown.rec.street.wilds, inTown.entity.maxHealth, !!inTown.entity.staffBoss], [null, 700, true]);
  const { foe: plain } = await stand(6, {});
  assert.deepEqual([plain.rec.street?.leader ?? 0, plain.rec.street?.boss ?? null, plain.entity.staffBoss], [0, null, undefined]);
  // every hit on it is held to its share, among the seats fighting it, and a spell is a tenth first
  assert.equal(foes._land(boss, seat, 4000, 2000, { kind: 'melee', weapon: null }), 50);
  assert.equal(foes._land(boss, seat, 300, 2100, { kind: 'spell' }), 30);
  const second = seatAt(HERE, 'acct-other');
  assert.equal(foes._land(boss, second, 4000, 2200, { kind: 'melee', weapon: null }), 25, 'two fight it now');
  assert.equal(boss.entity.health, 5000 - 50 - 30 - 25);
  // and any other foe takes the blow as it is
  const before = plain.entity.health;
  assert.equal(foes._land(plain, seat, 2, 2300, { kind: 'melee', weapon: null }), 2);
  assert.equal(plain.entity.health, before - 2);
});
