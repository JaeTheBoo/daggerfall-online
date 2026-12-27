// A player's own buffs count on the server whoever lands a foe's spell (game-server/src/spells.js keepsSeats): its own
// cast, an area cast on its caster, a mate's gift, a bottle, what a worn piece casts while held, and a Fortify its
// record saved, held to what the record casts on itself (seatBuffs.js savedBuffs). And the pace a record moves at is
// read under the Fortify its page told (character.js recordStats).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openRoom, skip, ARENA2, CELL, CEMETERY } from './spellSeats.mjs';
import { characterSave } from '../../tools/lib/playStage.mjs';
import { recordStats, recordPace, stockSheet } from '../../game-server/src/character.js';
import { SeatMagic, LEFT_KEPT_MS } from '../../game-server/src/seatMagic.js';
import { heldBuffs, savedBuffs, toldOff } from '../../game-server/src/seatBuffs.js';
import { ownSwing } from '../../game-server/src/swingWatch.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { concealOf } from '../../game-server/src/seatConceal.js';
import { spellKey } from '../../src/net/gsWire.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { equipItem } from '../../src/systems/equip.js';
import { EQUIP_SLOTS } from '../../src/characters/paperdoll/paperdoll.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { liveStat, liveStatTotal } from '../../src/systems/statMods.js';

const FEET_OF_NOTORGO = 86;
const ORC_STRENGTH = 82;
const SPEED = 6;
const STRENGTH = 0;
const HOUR_MS = 3_600_000;

/** A made spell of one Fortify of `points` on attribute `subType`, for `rounds` rounds, cast at `rangeType`. */
const fortifySpell = (name, { points = 30, rounds = 60, subType = SPEED, rangeType = 0 } = {}) => ({
  name, element: 4, rangeType, icon: 1, custom: true,
  effects: [{
    type: 9, subType, durationBase: rounds, durationMod: 0, durationPerLevel: 1, chanceBase: 100, chanceMod: 0, chancePerLevel: 1,
    magnitudeBaseLow: points, magnitudeBaseHigh: points, magnitudeLevelBase: 0, magnitudeLevelHigh: 0, magnitudePerLevel: 1,
  }],
});
const HASTE = fortifySpell('Haste');
const PARTY_HASTE = fortifySpell('Party Haste', { rangeType: 3 });

const RING_UID = '00000000000000a7';
/** A ring that casts the stock spell `index` while it is worn. */
const ringOf = (index) => Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), { uid: RING_UID, enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: index }] });

const book = async () => (await magicFiles({ arena2: ARENA2 })).spellsByIndex;
/** A record's sheet, its page's told effects taken off as a read record's are. */
function recordSheet({ spells = [], told = [] } = {}) {
  const sheet = Object.assign(stockSheet(), { level: 10, items: [], spells, activeEffects: told });
  toldOff(sheet);
  return sheet;
}
/** A Fortify Speed as a save tells one its character cast on itself. */
const toldHaste = (points, rounds, more = {}) => ({ kind: 'fortifyAttribute', stat: 'speed', settingsKey: 'k', magnitude: points, roundsRemaining: rounds, bundleSelfCast: true, ...more });
/** The key an effect's settings are kept by, read off the entry a cast of `spell` lands. */
async function keyOfCast(spell) {
  const magic = magicOf(await book());
  const seat = seatOf(recordSheet());
  magic.selfCast(seat, spell, 10, 0);
  return magic.targetOf(seat).activeEffects[0].settingsKey;
}
const magicOf = (std, more = {}) => new SeatMagic({ rolls: () => 0.5, std: () => std, openedOf: () => 0, vitals: null, roundMs: ROUND_MS, ...more });
const seatOf = (sheet, carry = {}) => ({ account: 'acct', ci: 'r1', name: 'Ann', sheet, sheetFrom: 'record', events: { carry }, send() {} });

/** Two seats of a room whose pages land a foe's spell: a caster with `spells` beside a mate. */
async function paged(t, { spells = [], edit = null, roomKey = CELL } = {}) {
  const R = await openRoom(roomKey, { foeSpells: 'page' });
  t.after(() => R.close());
  const ana = await R.enter('Ana', { character: { spells: [FEET_OF_NOTORGO] }, edit: (snap) => { snap.spells.push(...spells); edit?.(snap); } });
  const bran = await R.enter('Bran');
  ana.stand(R.spot(0));
  bran.stand(R.spot(2));
  for (let k = 0; k < 3; k++) R.step(250);
  /** Ana's page says she cast the spell of that name, as the page's own frame says it. */
  const cast = (n, name, more = {}) => {
    const k = ana.seat.sheet.spells.findIndex((s) => s.name === name);
    ana.say({ t: 'cast', n, k, h: spellKey(ana.seat.sheet.spells[k]), d: [0, 0, 1], ...more });
    const answer = ana.heard.filter((f) => f.t === 'spell').at(-1);
    assert.equal(answer?.no, undefined, `the cast stands: ${JSON.stringify(answer)} | ${R.lines.join(' | ')}`);
  };
  return { R, ana, bran, cast };
}

test('a room whose pages land a foe’s spell: a Fortify Speed the seat casts on itself quickens the swing the server times', { skip }, async (t) => {
  const { R, ana, cast } = await paged(t);
  assert.equal(R.foes.spells.landsFoes, false);
  const [speed, swing] = [liveStat(ana.seat.sheet, 'speed'), ownSwing(ana.seat, null, R.clock.now).seconds];
  cast(1, 'Feet of Notorgo');
  assert.ok(liveStat(ana.seat.sheet, 'speed') > speed, `the sheet every roll reads: ${speed} -> ${liveStat(ana.seat.sheet, 'speed')}`);
  assert.ok(ownSwing(ana.seat, null, R.clock.now).seconds < swing);
  // its rounds run in the room's, with no foe's spell to wake them
  for (let k = 0; k < 40 && liveStat(ana.seat.sheet, 'speed') > speed; k++) R.step(ROUND_MS);
  assert.equal(liveStat(ana.seat.sheet, 'speed'), speed, 'and it ends');
});

test('an area cast of gifts stands on its caster at the cast, and on the mate its page says it reached', { skip }, async (t) => {
  const { ana, bran, cast } = await paged(t, { spells: [PARTY_HASTE] });
  const before = [ana, bran].map((who) => liveStat(who.seat.sheet, 'speed'));
  cast(1, PARTY_HASTE.name);
  assert.deepEqual([ana, bran].map((who) => liveStat(who.seat.sheet, 'speed') > before[bran === who ? 1 : 0]), [true, false], 'its caster alone, until a gift is said');
  const own = liveStat(ana.seat.sheet, 'speed');
  ana.say({ t: 'gift', n: 1, as: [bran.rid] });
  assert.ok(liveStat(bran.seat.sheet, 'speed') > before[1]);
  assert.equal(liveStat(ana.seat.sheet, 'speed'), own, 'and the caster holds it once');
});

test('a room whose pages land a foe’s spell still names the spell alone, and the server lands none of it', { skip }, async (t) => {
  const { R, ana } = await paged(t, { roomKey: CEMETERY });
  const f = R.foes.foes.find((x) => !x.dead);
  const shock = R.foes.spells.book.get(8);
  const hp = ana.seat.vitals.hp;
  R.foes.spells._harm(ana.seat, f, shock);
  const said = ana.heard.filter((x) => x.t === 'harm').at(-1);
  assert.deepEqual([said.dmg, said.sp, said.sl, said.sv, ana.seat.vitals.hp], [0, 8, f.entity.level, undefined, hp]);
});

test('a worn piece that casts a Fortify while held counts from the set the server lays, and is off with the piece', { skip }, async (t) => {
  const { R, ana } = await paged(t, { edit: (snap) => snap.items.push(ringOf(ORC_STRENGTH)) });
  const strength = liveStat(ana.seat.sheet, 'strength');
  const at = () => liveStat(ana.seat.sheet, 'strength');
  ana.say({ t: 'wear', q: 1, worn: [[RING_UID, EQUIP_SLOTS.Ring0]] });
  assert.deepEqual(ana.heard.filter((f) => f.t === 'worn').at(-1), { t: 'worn', q: 1, ok: 1 });
  const lifted = at();
  assert.ok(lifted > strength, `worn: ${strength} -> ${lifted}`);
  R.step(ROUND_MS);
  assert.equal(at(), lifted, 'and it runs out of no rounds');
  ana.say({ t: 'wear', q: 2, worn: [] });
  assert.equal(at(), strength, 'taken off');
});

test('what worn pieces cast while held: at its most, beside a spell’s Fortify, and nothing of a broken piece', { skip }, async () => {
  const std = await book();
  const sheet = recordSheet();
  const ring = ringOf(FEET_OF_NOTORGO);
  sheet.items.push(ring);
  assert.deepEqual(heldBuffs(sheet, std), [], 'carried and not worn');
  equipItem(sheet, ring);
  // 1 to 10, and 3 a level at level 10
  assert.deepEqual(heldBuffs(sheet, std).map((a) => [a.stat, a.magnitude, a.permanent]), [['speed', 40, true]]);
  const base = liveStatTotal(sheet, 'speed');
  const magic = magicOf(std);
  const seat = seatOf(sheet);
  magic.of(seat, 0);
  assert.equal(liveStatTotal(sheet, 'speed'), base + 40, 'read as the sheet is');
  magic.selfCast(seat, HASTE, 10, 0);
  assert.equal(liveStatTotal(sheet, 'speed'), base + 40 + 30, 'a spell’s beside it adds, as on the page');
  ring.currentCondition = 0;
  magic.step(ROUND_MS);
  assert.equal(liveStatTotal(sheet, 'speed'), base + 30);
});

test('a Fortify the record saved counts for no more than the record casts on itself, less the rounds since it was read', { skip }, async () => {
  const std = await book();
  const key = await keyOfCast(HASTE);
  const seen = (sheet, nowMs = 0) => savedBuffs(sheet, 0, nowMs, std, ROUND_MS).map((a) => [a.stat, a.magnitude, a.roundsRemaining]);
  const own = (told) => recordSheet({ spells: [HASTE], told: [{ ...told, settingsKey: key }] });
  assert.deepEqual(seen(own(toldHaste(30, 40))), [['speed', 30, 40]], 'as told');
  assert.deepEqual(seen(own(toldHaste(5000, 9999))), [['speed', 30, 60]], 'a forged one: the book’s most');
  assert.deepEqual(seen(own(toldHaste(30, 40)), 15 * ROUND_MS), [['speed', 30, 25]]);
  assert.deepEqual(seen(own(toldHaste(30, 40)), 40 * ROUND_MS), []);
  assert.deepEqual(seen(recordSheet({ told: [toldHaste(30, 40)] })), [], 'a record that casts none');
  assert.deepEqual(seen(own({ ...toldHaste(30, 40), stat: 'strength' })), [], 'nor one of another attribute');
  // a bottle and a dish run on the world's clock, and the server heard each itself
  for (const more of [{ bundlePotion: true }, { onePotion: true }, { ended: true }]) assert.deepEqual(seen(own(toldHaste(30, 40, more))), []);
  // it stands on the seat's sheet from its read, and a piece that casts it when used is the record's own cast too
  const sheet = own(toldHaste(30, 40));
  const base = liveStatTotal(sheet, 'speed');
  magicOf(std).of(seatOf(sheet), 0);
  assert.equal(liveStatTotal(sheet, 'speed'), base + 30);
  const user = recordSheet({ told: [toldHaste(12, 5)] });
  user.items.push(Object.assign(ringOf(0), { enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenUsed, param: FEET_OF_NOTORGO }] }));
  assert.deepEqual(seen(user), [['speed', 12, 5]]);
});

test('a carried Fortify keeps the rounds its page kept while its player was away, and never more than it left with', { skip }, async () => {
  const std = await book();
  const key = await keyOfCast(HASTE);
  /** Ann casts it, leaves, and comes back `awayMs` later with a record that tells `told`. */
  const back = (awayMs, told, { ally = false } = {}) => {
    const carry = {};
    const here = magicOf(std);
    const sheet = recordSheet();
    here.selfCast(seatOf(sheet, carry), HASTE, 10, 0, ally);
    here.park(seatOf(sheet, carry), 0);
    assert.equal(carry.buffs[0].roundsRemaining, 59);
    const seat = seatOf(recordSheet({ told }), carry);
    const there = magicOf(std);
    there.arrive(seat, awayMs, 0);
    return there.targetOf(seat).activeEffects.map((a) => a.roundsRemaining);
  };
  const told = (rounds, more = {}) => [{ ...toldHaste(30, rounds, more), settingsKey: key }];
  assert.deepEqual(back(20 * ROUND_MS, told(57)), [57], 'the page’s rounds stood still');
  assert.deepEqual(back(8 * HOUR_MS, told(57)), [57], 'over a night too');
  assert.deepEqual(back(20 * ROUND_MS, told(500)), [59], 'a forged count: what it left with');
  assert.deepEqual(back(20 * ROUND_MS, told(3)), [39], 'a told count behind the wall clock’s changes nothing');
  assert.deepEqual(back(20 * ROUND_MS, []), [39], 'none told: it ran on');
  assert.deepEqual(back(8 * HOUR_MS, []), []);
  // a mate's gift is told as a gift, and the character's own word keeps none of it
  const gift = { bundleSelfCast: false, bundleAlly: true };
  assert.deepEqual(back(8 * HOUR_MS, told(57, gift), { ally: true }), [57]);
  assert.deepEqual(back(8 * HOUR_MS, told(57), { ally: true }), []);
});

test('a cast that renews a Fortify the record saved makes it the server’s own, which goes with the character', { skip }, async () => {
  const std = await book();
  const told = [{ ...toldHaste(30, 10), settingsKey: await keyOfCast(HASTE) }];
  const carry = {};
  const seat = seatOf(recordSheet({ spells: [HASTE], told }), carry);
  const magic = magicOf(std);
  magic.of(seat, 0);
  magic.park(seat, 0);
  assert.deepEqual(carry.buffs, [], 'the record’s word alone goes nowhere: it is read again');
  const again = seatOf(seat.sheet, carry);
  magic.selfCast(again, HASTE, 10, 0);
  const [entry, ...more] = magic.targetOf(again).activeEffects;
  assert.deepEqual([more.length, entry.roundsRemaining > 10, entry.saved], [0, true, undefined], 'one entry, renewed');
  magic.park(again, 0);
  assert.equal(carry.buffs.length, 1);
});

test('a character that comes back to a room reads its record’s buffs again, and the seat it left wears and strips nothing', { skip }, async () => {
  const std = await book();
  const key = await keyOfCast(HASTE);
  const sheet = recordSheet({ spells: [HASTE], told: [{ ...toldHaste(30, 40), settingsKey: key }] });
  const base = liveStatTotal(sheet, 'speed');
  const here = magicOf(std);
  const seat = seatOf(sheet);
  here.of(seat, 0);
  assert.equal(liveStatTotal(sheet, 'speed'), base + 30);
  const leaves = (/** @type {any} */ room, /** @type {any} */ who) => room.park(Object.assign(who, { left: true }), 0);
  leaves(here, seat);
  assert.equal(liveStatTotal(sheet, 'speed'), base, 'off the sheet as it left');
  // back in the room at once, on the same record
  const again = seatOf(sheet);
  here.arrive(again, 0, 0);
  assert.equal(liveStatTotal(sheet, 'speed'), base + 30);
  // the same record in the character's next room: the room it left, where a hold still runs, keeps its hands off it
  leaves(here, again);
  here.targetOf(again).activeEffects.push({ kind: 'silenced', roundsRemaining: 5 });
  here._wake(0);
  const there = magicOf(std);
  there.of(seatOf(sheet), 0);
  here.step(ROUND_MS);
  assert.equal(here.silenced(again), true);
  assert.equal(liveStatTotal(sheet, 'speed'), base + 30);
});

test('a room lets go of the characters that left it, once nothing of theirs runs there', { skip }, async () => {
  const magic = magicOf(await book());
  const comer = (n) => Object.assign(seatOf(recordSheet()), { ci: `r${n}` });
  const gone = comer(1);
  magic.of(gone, 0);
  gone.left = true;
  magic.park(gone, 0);
  const stays = comer(2);
  magic.of(stays, 0);
  magic.of(comer(3), LEFT_KEPT_MS);
  assert.equal(magic.seats.size, 3, 'a bottle its page drank as it left may still be told');
  magic.of(comer(4), LEFT_KEPT_MS + 1);
  assert.equal(magic.targetOf(gone), null);
  magic.of(comer(5), 3 * LEFT_KEPT_MS);
  assert.ok(magic.targetOf(stays), 'a seat that is here is kept');
});

test('a death ends what a foe left, and the character’s own buffs and its concealment stand', { skip }, async (t) => {
  const { R, ana, cast } = await paged(t, { spells: [HASTE, { ...HASTE, name: 'Vanish', effects: [{ ...HASTE.effects[0], type: 13, subType: 1 }] }] });
  cast(1, HASTE.name);
  R.step(3000);
  cast(2, 'Vanish');
  const magic = R.foes.spells.magic;
  const list = magic.targetOf(ana.seat).activeEffects;
  list.push({ kind: 'continuousDamageHealth', magnitude: 3, roundsRemaining: 9 });
  assert.equal(concealOf(R.foes, ana.seat, R.clock.now).invisible, true, `hidden: ${JSON.stringify(list)}`);
  const speed = liveStat(ana.seat.sheet, 'speed');
  magic.died(ana.seat, R.clock.now);
  assert.equal(magic.targetOf(ana.seat).activeEffects.some((a) => a.kind === 'continuousDamageHealth'), false);
  assert.equal(liveStat(ana.seat.sheet, 'speed'), speed);
  assert.equal(concealOf(R.foes, ana.seat, R.clock.now + 1).invisible, true);
});

test('a record moves at the pace its told and its worn Fortify give it, held to the largest one a caster could lay', { skip }, async () => {
  const save = JSON.parse(await characterSave(ARENA2, { name: 'Ann', kind: 'fighter', level: 10 }));
  const speedOf = async (change) => {
    const snap = structuredClone(save);
    change(snap);
    const record = await recordStats(JSON.stringify(snap), { arena2: ARENA2 });
    return { moves: record.speed, rolls: liveStat(record.sheet, 'speed') };
  };
  const plain = await speedOf(() => {});
  assert.equal(plain.moves, plain.rolls);
  const told = (points) => speedOf((snap) => (snap.activeEffects = [toldHaste(points, 40)]));
  const hasted = await told(30);
  assert.ok(hasted.moves > plain.moves, `${plain.moves} -> ${hasted.moves}`);
  assert.equal(hasted.rolls, plain.rolls, 'no roll reads the told entry');
  // 100 points, and 30 a level of a caster of level 30
  const most = await told(1000);
  assert.equal((await told(1e9)).moves, most.moves, 'a forged one');
  assert.ok((await told(700)).moves < most.moves);
  const ring = ringOf(FEET_OF_NOTORGO);
  const worn = await speedOf((snap) => snap.items.push(Object.assign(ring, { equipSlot: EQUIP_SLOTS.Ring0 })));
  assert.ok(worn.moves > plain.moves, 'a piece worn as the save says');
  // and the pace the home reads off the record
  const { sheet } = await recordStats(JSON.stringify(save), { arena2: ARENA2 });
  sheet.items.push(ring);
  equipItem(sheet, ring);
  const std = await book();
  const without = recordPace(Object.create(sheet));
  assert.ok(recordPace(Object.create(sheet), null, std).foot > without.foot);
});
