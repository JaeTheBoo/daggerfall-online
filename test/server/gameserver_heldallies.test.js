// One held foe's blow at another on the game server (game-server/src/heldBlows.js), and the foes it frees: an ally,
// a summon and a town's defender stand on their page's ask (`al`) on their asker's side. The page that leads a
// swinger says when its blow comes due and at which held foe (`swing` with `at`); the server rolls it on its own two
// sheets, lands it, and answers `maul`. An ally's blow is its asker's: the kill and the body's loot.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readGsStand, readGsSwing, readGsMaul, GS_HIT_DMG_MAX } from '../../src/net/gsWire.js';
import { FOE_LEVEL_MAX } from '../../src/net/wire.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { FieldBody } from '../../game-server/src/fieldBody.js';
import { LED_REACH_M, LED_UP_M, LED_SWING_S } from '../../game-server/src/ledFoes.js';
import { heldSide, heldAlly, allyRecord, heldOnSide, HELD_SHAFT_M } from '../../game-server/src/heldBlows.js';
import { wearAllyTeam, allyLevelOf } from '../../src/systems/dungeon/foeMarks.js';
import { bossTraitMask } from '../../src/systems/bossTraits.js';
import { foeFighters } from '../../src/systems/party/partyScale.js';
import { LED_NUMBERS } from '../../src/systems/ledDoor.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { caster, castOf, HOLD } from './spellRoom.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const CELL = 'world:12,27';
const RAT = 0;
const WATCHMAN = 146;
const ARCHER = 138;
const HERE = [40000, 12, 90000];

const seatAt = (pos, account, level = 7) => {
  const sent = [];
  const shadow = new FieldBody({});
  shadow.push({ frames: [[0.05, 1.5, 0, 1, 0, 0]], pos: [...pos], water: null, free: false, anchor: false, turn: null, fix: 0, jumps: null, phase: null, sheathed: false });
  shadow.step(0);
  return { rid: `rid-${account}`, account, name: account, level, sheet: null, shadow, send: (f) => sent.push(f), sent };
};
const ask = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, ...more });
const beside = (k) => [HERE[0] + 1 + k, HERE[1], HERE[2]];
async function room() {
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  return foes;
}
/** A seat with an ally and a hostile rat a metre apart, both its own. */
async function pair(seat = seatAt(HERE, 'acct-1')) {
  const foes = await room();
  const ally = await foes.askStand(seat, ask(1, beside(0), { ally: true }), 1000).stood;
  const rat = await foes.askStand(seat, ask(2, beside(1)), 1000).stood;
  return { foes, seat, ally, rat };
}
/** Every roll of a blow answers `dmg` until the test ends, and `seen` keeps what each was rolled on. */
const rollsAre = (t, dmg, seen = []) => {
  registerFormulaOverride('calculateAttackDamage', (attacker, target, opts) => {
    seen.push({ attacker, target, weapon: opts.weapon });
    return typeof dmg === 'function' ? dmg(attacker, target, opts) : dmg;
  });
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  return seen;
};

test('gs wire: a swing may name the held foe it is at, never itself, and a maul is the verdict on one', () => {
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3, at: 4 }), { i: 3, at: 4 });
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3 }), { i: 3 }, 'with no target it is a blow at its seat');
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3, at: 4, sh: 1 }), { i: 3, at: 4, shaft: true }, 'a shaft that met it');
  assert.deepEqual(readGsSwing({ t: 'swing', i: 3, sh: 1 }), { i: 3 }, 'a shaft at a seat is the room’s own to fly');
  for (const bad of [{ i: 3, at: 3 }, { i: 3, at: 0 }, { i: 3, at: 1.5 }, { i: 0, at: 2 }, { i: 3, at: 'x' }, { at: 2 }, { i: 3, at: 4, sh: 0 }, { i: 3, at: 4, sh: true }]) assert.equal(readGsSwing(bad), null, JSON.stringify(bad));
  assert.deepEqual(readGsMaul({ t: 'maul', i: 3, at: 4, d: 7 }), { i: 3, at: 4, d: 7, far: false });
  assert.deepEqual(readGsMaul({ t: 'maul', i: 3, at: 4, d: 0, far: 1 }), { i: 3, at: 4, d: 0, far: true });
  assert.equal(readGsMaul({ i: 3, at: 4, d: GS_HIT_DMG_MAX + 5 }).d, GS_HIT_DMG_MAX);
  for (const bad of [{ i: 3, at: 3, d: 1 }, { i: 0, at: 4, d: 1 }, { i: 3, at: 0, d: 1 }, { i: 3, d: 1 }, { i: 3, at: 4 }, { i: 3, at: 4, d: -1 }, { i: 3, at: 4, d: NaN }, null])
    assert.equal(readGsMaul(bad), null, JSON.stringify(bad));
});

test('gs wire: an ask names an ally, always led, with the level its maker named and no mark of any other foe', () => {
  const frame = { t: 'stand', n: 1, m: 0, p: [1, 2, 3], y: 0.5, g: 1, ld: 1, al: 1 };
  assert.deepEqual(readGsStand(frame), { n: 1, t: 0, p: [1, 2, 3], y: 0.5, gender: 'female', passive: false, led: true, ally: true });
  assert.deepEqual(readGsStand({ ...frame, g: 0, pc: 1, lv: 12, q: 1 }), { n: 1, t: 0, p: [1, 2, 3], y: 0.5, gender: 'male', passive: true, led: true, ally: true, level: 12, quest: true });
  assert.deepEqual([readGsStand({ ...frame, g: undefined, y: undefined }).gender, readGsStand({ ...frame, y: undefined }).y], ['unspecified', null]);
  assert.deepEqual([readGsStand({ ...frame, lv: 1 }).level, readGsStand({ ...frame, lv: FOE_LEVEL_MAX }).level], [1, FOE_LEVEL_MAX]);
  assert.equal('ally' in readGsStand({ ...frame, al: undefined }), false);
  const bad = [{ al: 2 }, { al: 0 }, { ld: undefined }, { z: 1 }, { bt: 1 }, { cp: 2 }, { rl: 1 }, { hm: 1 }, { sb: 1 }, { hp: 50 }, { wl: 1 }, { cy: 1 }, { q: 2 }, { lv: 0 }, { lv: 1.5 }, { lv: FOE_LEVEL_MAX + 1 }];
  for (const more of bad) assert.equal(readGsStand({ ...frame, ...more }), null, JSON.stringify(more));
  // the shape before the mark is still read first
  assert.equal(readGsStand({ ...frame, n: 0 }), null);
});

test('held allies: the one rule turns both of a foe’s own teams, and an ally’s level is its maker’s, never over its asker’s', () => {
  const e = { team: 'Vermin', mobileTeam: 'Vermin', basics: Object.freeze({ team: 'Vermin' }) };
  wearAllyTeam(e);
  assert.deepEqual([e.team, e.mobileTeam, e.basics.team], ['PlayerAlly', 'PlayerAlly', 'Vermin']);
  assert.doesNotThrow(() => wearAllyTeam(null));
  assert.deepEqual([allyLevelOf(3, 7), allyLevelOf(7, 7), allyLevelOf(20, 7), allyLevelOf(null, 7), allyLevelOf(undefined, 7), allyLevelOf(0, 7), allyLevelOf(2.5, 7)], [3, 7, 7, 7, 7, 7, 7]);
  assert.deepEqual([heldSide({ entity: e }), heldAlly({ entity: e }), heldSide({ entity: {} }), heldAlly({ entity: {} }), heldSide(null)], ['PlayerAlly', true, 'PlayerEnemy', false, 'PlayerEnemy']);
  const record = { mobileType: 0, street: { wilds: {} } };
  assert.deepEqual(allyRecord(record, { level: 4 }), { mobileType: 0, ally: true, allyLevel: 4 });
  assert.deepEqual(allyRecord({ mobileType: 0 }, {}), { mobileType: 0, ally: true });
});

test('held allies: the server stands an ally on its asker’s side, at its maker’s level held to its asker’s, with no mark and no scaling', { skip }, async () => {
  const foes = await room();
  foes.rolls = () => 0;
  const seat = seatAt(HERE, 'acct-1', 7);
  const stand = async (n, more) => foes.askStand(seat, ask(n, beside(n), more), 1000).stood;
  const plain = await stand(1, {});
  const ally = await stand(2, { ally: true });
  const low = await stand(3, { ally: true, level: 3, t: WATCHMAN });
  const high = await stand(4, { ally: true, level: 60, t: WATCHMAN });
  const own = await stand(5, { t: WATCHMAN });
  assert.deepEqual([plain, ally, low, high].map((f) => [f.entity.team, f.entity.mobileTeam, heldAlly(f), f.led]), [['Vermin', 'Vermin', false, true], ['PlayerAlly', 'PlayerAlly', true, true], ['PlayerAlly', 'PlayerAlly', true, true], ['PlayerAlly', 'PlayerAlly', true, true]]);
  // a foe of the wilds is scaled; an ally there wears nothing of the street
  assert.ok(plain.rec.street?.wilds, 'a cell scales its plain foes');
  assert.deepEqual([ally.rec.street, ally.rec.ally, ally.rec.allyLevel, low.rec.allyLevel, ally.entity.progression ?? null, ally.marks ?? null], [undefined, true, undefined, 3, null, null]);
  // a watchman's level rides on the level it is built at: a lower one named stands lower, a higher one at its asker's
  assert.deepEqual([low.entity.level - own.entity.level, high.entity.level - own.entity.level], [3 - 7, 0]);
  assert.deepEqual([low.builtLevel, high.builtLevel], [7, 7], 'what it is carried at is its asker’s level, held again as it stands');
  // an ask's marks of another foe never reach an ally's build
  const marked = await foes.askStand(seat, ask(6, beside(6), { ally: true, elite: true, traits: bossTraitMask(['warded']), champion: 1, boss: { hp: 900 } }), 1000).stood;
  assert.deepEqual([marked.entity.eliteFoe ?? false, marked.entity.champion ?? null, !!marked.entity.staffBoss, marked.rec.street], [false, null, false, undefined]);
});

test('held allies: an ally’s blow at a held foe is the server’s roll on the struck foe’s sheet, told to its page and credited to its asker', { skip }, async (t) => {
  const { foes, seat, ally, rat } = await pair();
  const seen = rollsAre(t, 7);
  const before = rat.entity.health;
  rat.entity.maxHealth = rat.entity.health = before + 100;
  const maul = foes.swing(seat, { i: ally.i, at: rat.i }, 2000);
  assert.deepEqual(maul, { t: 'maul', i: ally.i, at: rat.i, d: 7 });
  assert.equal(rat.by, seat);
  assert.equal(seat.sent.at(-1), maul, 'its page is answered');
  assert.equal(seat.sent.filter((f) => f.t === 'harm').length, 0, 'and no blow at its seat is rolled');
  assert.equal(rat.entity.health, before + 100 - 7);
  assert.deepEqual([seen.length, seen[0].attacker === ally.entity, seen[0].target === rat.entity], [1, true, true], 'the swinger’s sheet on the struck foe’s');
  // the blow is its asker's: the foe is his to have struck, and he fights it
  foes._land(rat, seatAt(HERE, 'acct-9'), 1, 2000);
  assert.deepEqual([rat.by === seat, rat.byMs, foeFighters(rat, 2000), ally.a > 0, ally.ledSwungMs], [false, 2000, 2, true, 2000]);
  // no quicker than a foe swings at one target, and another target has its own time
  assert.equal(foes.swing(seat, { i: ally.i, at: rat.i }, 2000 + (LED_SWING_S * 1000) / 2), null);
  const third = await foes.askStand(seat, ask(3, beside(0.5)), 2100).stood;
  assert.equal(foes.swing(seat, { i: ally.i, at: third.i }, 2000 + (LED_SWING_S * 1000) / 2)?.d, 7);
  assert.equal(foes.swing(seat, { i: ally.i, at: rat.i }, 2000 + LED_SWING_S * 1000 + 1)?.d, 7);
  // the health and the death go out in the records
  const told = foes.frame(3000, true);
  const mine = foes.seatFrame(told, seat).x;
  assert.equal(mine.find((r) => r.i === rat.i).h, before + 100 - 15);
});

test('held allies: a hostile foe’s blow at an ally is the server’s roll too, and is nobody’s', { skip }, async (t) => {
  const { foes, seat, ally, rat } = await pair();
  rollsAre(t, 5);
  const events = [];
  seat.events = { onEvent: (e) => events.push(e.k) };
  const before = ally.entity.health;
  ally.entity.maxHealth = ally.entity.health = before + 50;
  foes._land(ally, seatAt(HERE, 'acct-9'), 1, 2000);
  assert.deepEqual(foes.swing(seat, { i: rat.i, at: ally.i }, 2000), { t: 'maul', i: rat.i, at: ally.i, d: 5 });
  assert.deepEqual([ally.entity.health, ally.by === seat, foeFighters(ally, 2000)], [before + 50 - 6, false, 1]);
  // it falls by the foe's hand: nobody's kill
  ally.entity.health = 3;
  assert.equal(foes.swing(seat, { i: rat.i, at: ally.i }, 3000).d, 5);
  assert.deepEqual([ally.dead, ally.killedBy, ally.killedMs, events], [true, null, 3000, []]);
  assert.equal(foes._record(ally, 3000, true).v, undefined, 'its record names no killer');
});

test('held allies: a swing is judged between the two foes’ reported feet, and only a living held foe of another side is struck', { skip }, async (t) => {
  const { foes, seat, ally, rat } = await pair(Object.assign(caster(HERE, [HOLD]), { level: 7, account: 'acct-1' }));
  const seen = rollsAre(t, 7);
  const health = rat.entity.health;
  const put = (f, p) => f.ai.feet.splice(0, 3, ...p);
  // out of reach: the page is told the blow was far, and nothing is rolled
  put(rat, [ally.ai.feet[0] + LED_REACH_M + 0.5, HERE[1], HERE[2]]);
  assert.deepEqual(foes.swing(seat, { i: ally.i, at: rat.i }, 2000), { t: 'maul', i: ally.i, at: rat.i, d: 0, far: 1 });
  put(rat, [ally.ai.feet[0] + 1, HERE[1] + LED_UP_M + 0.5, HERE[2]]);
  assert.equal(foes.swing(seat, { i: ally.i, at: rat.i }, 3000).far, 1, 'nor over its head');
  assert.deepEqual([seen.length, rat.entity.health, rat.by], [0, health, null]);
  // the seat's own body is nowhere in it: the two foes fight a long way from their asker
  put(ally, [HERE[0] + 200, HERE[1], HERE[2]]);
  put(rat, [HERE[0] + 200 + LED_REACH_M - 0.5, HERE[1], HERE[2]]);
  assert.deepEqual(foes.swing(seat, { i: ally.i, at: rat.i }, 4000), { t: 'maul', i: ally.i, at: rat.i, d: 7 });
  // foes of one side never fight
  const mate = await foes.askStand(seat, ask(3, [...rat.ai.feet]), 4100).stood;
  assert.equal(foes.swing(seat, { i: mate.i, at: rat.i }, 5000), null);
  const friend = await foes.askStand(seat, ask(4, [...ally.ai.feet], { ally: true }), 4100).stood;
  assert.equal(foes.swing(seat, { i: ally.i, at: friend.i }, 5000), null);
  // a foe swings at no copy of itself, at no number the room does not hold, and never when it is not held
  assert.equal(foes.swing(seat, { i: ally.i, at: ally.i }, 6000), null);
  assert.equal(foes.swing(seat, { i: ally.i, at: 77 }, 6000), null);
  assert.equal(foes.swing(seat, { i: 77, at: rat.i }, 6000), null);
  // only a foe its page leads swings so, and only at one a page leads
  mate.led = false;
  assert.deepEqual([foes.swing(seat, { i: mate.i, at: ally.i }, 6000), foes.swing(seat, { i: ally.i, at: mate.i }, 6000)], [null, null]);
  mate.led = true;
  // a swinger the server holds paralysed swings at nobody
  foes.rolls = () => 0.99;
  seat.shadow.motor.pos.splice(0, 3, ally.ai.feet[0] - 1, HERE[1], HERE[2]);
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, HOLD, ally), 6500), { landed: 1 });
  assert.equal(foes.swing(seat, { i: ally.i, at: rat.i }, 7000), null, 'held');
  ally.entity.activeEffects = [];
  // a dead target takes no blow, and a dead foe swings none
  rat.entity.health = 1;
  assert.equal(foes.swing(seat, { i: ally.i, at: rat.i }, 8000).d, 7);
  assert.equal(rat.dead, true);
  assert.equal(foes.swing(seat, { i: ally.i, at: rat.i }, 9000), null, 'a body');
  assert.equal(foes.swing(seat, { i: rat.i, at: ally.i }, 9000), null, 'a body swings at nobody');
  assert.equal(seen.length, 2);
});

test('held allies: an ally’s kill is its asker’s, and so is the body’s loot', { skip }, async (t) => {
  const { foes, seat, ally, rat } = await pair();
  rollsAre(t, 7);
  const events = [];
  seat.events = { onEvent: (e) => events.push(e.k) };
  rat.entity.health = 4;
  const maul = foes.swing(seat, { i: ally.i, at: rat.i }, 2000);
  assert.equal(maul.d, 7);
  assert.deepEqual([rat.dead, rat.killedBy === seat, rat.killedMs, events], [true, true, 2000, ['kill']]);
  assert.equal(foes._record(rat, 2000, true).v, seat.rid, 'its record names the asker');
  // the body's list is rolled for the one who fought it: the asker
  const box = foes.loot.boxes.get(`enc:${rat.i}`);
  assert.ok(box, 'the body carries the server’s list');
  assert.deepEqual([foeFighters(rat, 2000), box.alive === rat], [1, true]);
});

test('held allies: only the page that leads a foe swings it, at another seat’s held foe as at its own, and no other seat strikes an ally', { skip }, async (t) => {
  const { foes, seat, ally, rat } = await pair();
  rollsAre(t, 7);
  const other = seatAt(HERE, 'acct-2');
  const theirs = await foes.askStand(other, ask(1, beside(0.5)), 1000).stood;
  const health = theirs.entity.health;
  theirs.entity.maxHealth = theirs.entity.health = health + 50;
  // another seat's word swings nobody's foe but its own
  assert.equal(foes.swing(other, { i: ally.i, at: rat.i }, 2000), null);
  assert.equal(foes.swing(other, { i: ally.i, at: theirs.i }, 2000), null);
  assert.equal(other.sent.filter((f) => f.t === 'maul').length, 0);
  // my ally strikes their foe: rolled, landed, mine to have struck, and its asker's page reads it in the records
  assert.deepEqual(foes.swing(seat, { i: ally.i, at: theirs.i }, 3000), { t: 'maul', i: ally.i, at: theirs.i, d: 7 });
  assert.deepEqual([theirs.entity.health, theirs.by === seat], [health + 50 - 7, true]);
  assert.equal(foes.seatFrame(foes.frame(3100, true), other).x.find((r) => r.i === theirs.i).h, health + 50 - 7);
  // their foe strikes my ally on their page's word
  const mine = ally.entity.health;
  ally.entity.maxHealth = ally.entity.health = mine + 50;
  assert.deepEqual(foes.swing(other, { i: theirs.i, at: ally.i }, 4000), { t: 'maul', i: theirs.i, at: ally.i, d: 7 });
  assert.equal(ally.entity.health, mine + 50 - 7);
  // no other seat's own blow reaches an ally: melee, or a number its page declares
  other.shadow.motor.pos.splice(0, 3, ...ally.ai.feet);
  assert.equal(foes.hit(other, { i: ally.i, xs: true, kind: 'melee', dmg: 0 }, 5000), null);
  assert.equal(foes.hit(other, { i: ally.i, xs: true, kind: 'spell', dmg: 40 }, 5000), null);
  assert.deepEqual([ally.entity.health, foes.seats.get(other).refused], [mine + 50 - 7, 2]);
  // its asker's own blow does, as on its page
  seat.shadow.motor.pos.splice(0, 3, ...ally.ai.feet);
  assert.equal(foes.hit(seat, { i: ally.i, xs: true, kind: 'spell', dmg: 3 }, 6000), 3);
});

test('held allies: a blade’s dose rides the roll onto the struck foe, and a blade no metal of which bites is left for bare hands', { skip }, async (t) => {
  const { foes, seat, ally, rat } = await pair();
  const seen = rollsAre(t, (_attacker, _target, opts) => {
    opts.onInflictPoison?.(null, null, 133);
    return 2;
  });
  const dosed = [];
  foes._dose = (f, by, poison) => dosed.push([f, by, poison]);
  rat.entity.maxHealth = rat.entity.health = 100;
  ally.entity.maxHealth = ally.entity.health = 100;
  ally.entity.weapon = { material: 2, group: 'Weapons', templateIndex: 113 };
  rat.entity.weapon = null;
  assert.equal(foes.swing(seat, { i: ally.i, at: rat.i }, 2000).d, 2);
  assert.deepEqual(dosed, [[rat, seat, 133]], 'an ally’s dose is its asker’s to have laid');
  assert.equal(foes.swing(seat, { i: rat.i, at: ally.i }, 2000).d, 2);
  assert.deepEqual(dosed[1], [ally, null, 133], 'a foe’s is nobody’s');
  // a foe that only better metal bites: the blade is dropped for the kind's own blow
  rat.entity.minMetalToHit = 5;
  foes.swing(seat, { i: ally.i, at: rat.i }, 4000);
  assert.equal(seen.at(-1).weapon, null);
});

test('held allies: a foe’s blow at a seat and at a held foe are one roll of the room', { skip }, async (t) => {
  const { foes, seat, ally, rat } = await pair();
  rollsAre(t, 7);
  const rolled = [];
  const roll = foes.blowRoll.bind(foes);
  foes.blowRoll = (f, sheet, weapon, hooks) => {
    rolled.push([f, sheet]);
    return roll(f, sheet, weapon, hooks);
  };
  rat.ai.feet.splice(0, 3, HERE[0] + 1, HERE[1], HERE[2]);
  const harm = foes.swing(seat, { i: rat.i }, 2000);
  assert.deepEqual([harm.t, harm.dmg > 0], ['harm', true]);
  const landed = [];
  const land = foes._land.bind(foes);
  foes._land = (f, by, dmg, nowMs, how) => (landed.push(how.kind), land(f, by, dmg, nowMs, how));
  foes.swing(seat, { i: ally.i, at: rat.i }, 3000);
  assert.deepEqual(landed, ['melee'], 'a blade’s blow, for the struck foe’s traits');
  assert.deepEqual(rolled.map(([f, sheet]) => [f === rat, f === ally, sheet === seat.sheet, sheet === rat.entity]), [[true, false, true, false], [false, true, false, true]]);
  // the room's own dice are the roll's
  let dice = null;
  registerFormulaOverride('calculateAttackDamage', (_a, _t, opts) => ((dice = opts.rolls), 1));
  foes.rolls = () => 0.5;
  foes.swing(seat, { i: ally.i, at: rat.i }, 5000);
  assert.equal(dice, foes.rolls);
});

test('held allies: a bow foe’s shaft its page saw meet a held foe is rolled on the bow, as far as a shaft flies, whatever side it met', { skip }, async (t) => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  const seen = rollsAre(t, 6);
  const archer = await foes.askStand(seat, ask(1, beside(0), { ally: true, t: ARCHER }), 1000).stood;
  const rat = await foes.askStand(seat, ask(2, beside(30)), 1000).stood;
  const friend = await foes.askStand(seat, ask(3, beside(20), { ally: true }), 1000).stood;
  rat.entity.maxHealth = rat.entity.health = 100;
  const bow = { material: 0, group: 'Weapons', templateIndex: 130 };
  archer.entity.weapon = bow;
  rat.entity.minMetalToHit = 5;
  // far past a blade's reach, the shaft lands: rolled on the bow itself, and named a shaft for the foe's traits
  const landed = [];
  const land = foes._land.bind(foes);
  foes._land = (f, by, dmg, nowMs, how) => (landed.push(how), land(f, by, dmg, nowMs, how));
  assert.deepEqual(foes.swing(seat, { i: archer.i, at: rat.i, shaft: true }, 2000), { t: 'maul', i: archer.i, at: rat.i, d: 6 });
  assert.deepEqual([rat.entity.health, seen.at(-1).weapon, landed.at(-1), rat.by === seat], [94, bow, { kind: 'arrow', weapon: bow }, true]);
  // the same swing with no shaft is a blade's, out of reach
  assert.equal(foes.swing(seat, { i: archer.i, at: rat.i }, 3000).far, 1);
  // a shaft that strays into a foe of its own side lands too, as its page's shaft does
  assert.equal(foes.swing(seat, { i: archer.i, at: friend.i, shaft: true }, 3000).d, 6);
  assert.equal(friend.by, null, 'and is nobody’s blow');
  assert.equal(foes.swing(seat, { i: archer.i, at: friend.i }, 4000), null, 'a blade is never swung at its own side');
  // no further than a shaft flies
  assert.equal(HELD_SHAFT_M, 70);
  rat.ai.feet.splice(0, 3, archer.ai.feet[0] + HELD_SHAFT_M + 1, HERE[1], HERE[2]);
  assert.deepEqual(foes.swing(seat, { i: archer.i, at: rat.i, shaft: true }, 5000), { t: 'maul', i: archer.i, at: rat.i, d: 0, far: 1 });
  rat.ai.feet.splice(0, 3, archer.ai.feet[0] + HELD_SHAFT_M - 1, HERE[1], HERE[2]);
  assert.equal(foes.swing(seat, { i: archer.i, at: rat.i, shaft: true }, 6000).d, 6);
  // a shaft meets no copy of the foe that loosed it
  assert.equal(foes.swing(seat, { i: archer.i, at: archer.i, shaft: true }, 6500), null);
  // a foe with no bow looses none
  assert.equal(foes.swing(seat, { i: rat.i, at: archer.i, shaft: true }, 7000), null);
  assert.equal(landed.filter((how) => how.kind === 'melee').length, 0);
});

test('held allies: a town’s defender is a watchman on his asker’s side: the raider he fells is his asker’s, and his own body carries nothing for a foe’s hand', { skip }, async (t) => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  rollsAre(t, 9);
  // the watch's pool asks in its own numbers, which is how a body is known for a watchman's
  const defender = await foes.askStand(seat, ask(LED_NUMBERS + 1, beside(0), { ally: true, t: WATCHMAN }), 1000).stood;
  const raider = await foes.askStand(seat, ask(2, beside(1)), 1000).stood;
  assert.deepEqual([defender.t, heldAlly(defender), heldSide(raider)], [WATCHMAN, true, 'Vermin']);
  raider.entity.maxHealth = raider.entity.health = 12;
  defender.entity.health = 5;
  assert.equal(foes.swing(seat, { i: defender.i, at: raider.i }, 2000).d, 9);
  assert.equal(raider.by, seat);
  assert.equal(foes.swing(seat, { i: raider.i, at: defender.i }, 2000).d, 9);
  assert.deepEqual([defender.dead, defender.killedBy], [true, null]);
  const body = foes.loot.boxes.get(`enc:${defender.i}`);
  assert.deepEqual([body.only, body.bare], ['acct-1', true]);
  // turned back by a crime, his page asks for him again as the watch: a foe of the watch's own side
  const watch = await foes.askStand(seat, ask(LED_NUMBERS + 1, beside(2), { t: WATCHMAN }), 3000).stood;
  assert.deepEqual([heldAlly(watch), heldSide(watch)], [false, 'CityWatch']);
});

test('held allies: an ally followed over a cell’s edge stands again as an ally at the health it had, and only for an ask that names it one', { skip }, async () => {
  const store = new Map();
  const realm = (account) => {
    const seat = Object.assign(seatAt(HERE, account), { ci: 'r0123456789abcdef0123' });
    openSeatEvents(seat, () => {}, store);
    return seat;
  };
  const first = await room();
  const seat = realm('acct-1');
  const ally = await first.askStand(seat, ask(4, beside(0), { ally: true, level: 3 }), 1000).stood;
  const rat = await first.askStand(seat, ask(5, beside(1)), 1000).stood;
  const whole = ally.entity.maxHealth;
  ally.entity.health = 2;
  rat.entity.health = 1;
  assert.equal(first.ledLeft(seat, true), 2);
  const next = await room();
  const there = realm('acct-1');
  // the same ask finds the ally it carried: on its asker's side, at its maker's level, at the health it had
  const again = await next.askStand(there, ask(4, beside(0), { ally: true, level: 3 }), 1000).stood;
  assert.deepEqual([again.entity.health, again.entity.maxHealth, heldAlly(again), again.rec.allyLevel], [2, whole, true, 3]);
  // a foe carried under a number is no ally for an ask that calls it one: a new ally stands whole in its place
  const turned = await next.askStand(there, ask(5, beside(1), { ally: true }), 1000).stood;
  assert.deepEqual([turned.entity.health === turned.entity.maxHealth, heldAlly(turned)], [true, true]);
  // and an ally carried is no foe for an ask that names none
  next.ledLeft(there, true);
  const third = await room();
  const plain = await third.askStand(realm('acct-1'), ask(4, beside(0)), 1000).stood;
  assert.deepEqual([plain.entity.health === plain.entity.maxHealth, heldAlly(plain)], [true, false]);
});

test('held allies: an asker’s allies are counted apart from its foes, each side to the asker’s most, so a town’s defenders take no raider’s place', { skip }, async () => {
  const foes = await room();
  const seat = seatAt(HERE, 'acct-1');
  // a room with no walls holds an asker's most of its own on each side (restEncounters.js askedMost)
  const most = foes.rest.askedMost;
  // the allies: as many as an asker's most, and no more, an ask still being built among them; each ask a while
  // after the last, inside the room's rate of asks
  const ASK_GAP_MS = 11_000;
  let at = 1000;
  const first = [];
  for (let n = 1; n <= most; n++) first.push(foes.askStand(seat, ask(n, beside(n), { ally: true }), (at += ASK_GAP_MS)));
  assert.equal(foes.askStand(seat, ask(50, beside(0), { ally: true }), (at += ASK_GAP_MS)).refused, 'the asker has its most standing');
  const allies = await Promise.all(first.map((answer) => answer.stood));
  assert.equal(allies.every((f) => heldAlly(f)), true);
  assert.deepEqual([heldOnSide(foes.rest, 'acct-1', true), heldOnSide(foes.rest, 'acct-1', false), heldOnSide(foes.rest, 'acct-2', true)], [most, 0, 0]);
  // its foes stand beside them, to their own most
  for (let n = 1; n <= most; n++) assert.ok(await foes.askStand(seat, ask(100 + n, beside(n)), (at += ASK_GAP_MS)).stood, String(n));
  assert.equal(foes.askStand(seat, ask(150, beside(0)), (at += ASK_GAP_MS)).refused, 'the asker has its most standing');
  assert.equal(foes.askStand(seat, ask(51, beside(0), { ally: true }), (at += ASK_GAP_MS)).refused, 'the asker has its most standing');
  assert.deepEqual([heldOnSide(foes.rest, 'acct-1', true), heldOnSide(foes.rest, 'acct-1', false)], [most, most]);
  // a body whose death a frame told is counted no more: another ally may stand
  allies[0].dead = true;
  assert.equal(heldOnSide(foes.rest, 'acct-1', true), most, 'not yet told');
  allies[0].told = true;
  assert.equal(heldOnSide(foes.rest, 'acct-1', true), most - 1);
  assert.ok(await foes.askStand(seat, ask(52, beside(0), { ally: true }), (at += ASK_GAP_MS)).stood);
});
