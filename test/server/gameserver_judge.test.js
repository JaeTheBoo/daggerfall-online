// The game server judges each shaft and spell a seat looses in a dungeon it runs, not the seat's client: the Spell
// Reflection roll, the rounds a shaft may lodge, the draw, the room's cap before any cost, a flight that throws, and
// the book's never-sold and signature spells. The client drops what a dead player would be given.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsShot, readGsCast, readGsHarm, carriedPart, spellKey } from '../../src/net/gsWire.js';
import { applySpell, chanceValue, isSpellReflectionEffect } from '../../src/systems/effects.js';
import { ENCHANTMENT_TYPES } from '../../src/systems/enchantments.js';
import { registerFormulaOverride } from '../../src/combat/formulas.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { equipItem } from '../../src/systems/equip.js';
import { mintCondition } from '../../src/systems/item/itemTemplates.js';
import { ammoCountFor } from '../../src/systems/inventory.js';
import { techniqueLineOf } from '../../src/systems/loot/lootRarity.js';
import { soldInShops } from '../../src/systems/spell/spellMaker.js';
import { signatureSpell } from '../../src/systems/signatureSpells.js';
import { PATHS, PATH_BY_ID, isSignatureSpell } from '../../src/systems/arcanePaths.js';
import * as RL from '../../src/systems/roomLoot.js';
import { stockSheet } from '../../game-server/src/character.js';
import { magicFiles } from '../../game-server/src/magicFiles.js';
import { heldBook, carriedSpell, bookKey } from '../../game-server/src/spellBook.js';
import * as SP from '../../game-server/src/spells.js';
import { SHOT_BANK, SHOT_CLOCK_SLACK_MS } from '../../game-server/src/shots.js';
import { Flights, VS_FOES } from '../../game-server/src/missiles.js';
import { ARENA2, skip, seeded, room, caster, castOf, clientRig, walled, fx, ROT } from './spellRoom.mjs';
import { roomFoes, seatAt as lootSeatAt, claimOf, REALM, CEMETERY } from './gsLootSeats.mjs';

const LONG_BOW = 130;
const ARROWS = 131;
const DAGGER = 113;
const SHOCK = 8;

/** A seat on its record whose pack holds `items`, with a body the server believes at `pos`, its eye 1.6 m up. */
function archer(pos, items, rid = 'seat0001') {
  const motor = { pos: [...pos], height: 1.8, crouching: false, get eye() { return [this.pos[0], this.pos[1] + 1.6, this.pos[2]]; } };
  const sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items });
  return { rid, name: rid, sheet, sheetFrom: 'record', shadow: { anchored: true, motor } };
}
/** A shot from the seat's eye at `at`, as the client frames it. */
function shotAt(n, seat, at, { dr = 1000, s = 0 } = {}) {
  const o = seat.shadow.motor.eye;
  const d = [at[0] - o[0], at[1] - o[1], at[2] - o[2]];
  const l = Math.hypot(d[0], d[1], d[2]);
  return readGsShot({ t: 'shot', n, o, d: d.map((v) => v / l), dr, w: [LONG_BOW, 0], ...(s ? { s } : {}) });
}
const quiverOf = (n) => Object.assign(createWeapon(ARROWS, 0, () => 0.5), { stackCount: n });
const bodiesOf = (seats) => seats.map((seat) => ({ seat, feet: seat.shadow.motor.pos, height: 1.8 }));
const flyShots = (foes, seats) => {
  for (let k = 0; k < 60 && foes.shots.flights.size; k++) foes.shots.step(0.05, bodiesOf(seats));
};
/** A seat that casts from its record, its sheet the player's own and online. */
const ownCaster = (pos, spells, rid) => {
  const seat = caster(pos, spells, rid);
  Object.assign(seat.sheet, { servedPlayer: true, _online: true });
  return seat;
};
const harms = (seat) => seat.sent.filter((f) => f.t === 'harm');

test('reflect: the server rolls a seat\'s Spell Reflection at its chance, says its verdict on the harm, and takes the word only for one it reflected', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  const weak = { name: 'Weak mirror', element: 4, rangeType: 0, custom: true, effects: [fx(21, 255, { chanceBase: 1, chanceMod: 0, durationBase: 60 })] };
  assert.ok(isSpellReflectionEffect(weak.effects[0]));
  const seat = ownCaster([0, 0, 0], [weak]);
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, weak, f), 1000), { landed: 0 });
  foes.rolls = seeded(11);
  let landed = 0;
  for (let k = 0; k < 50; k++) {
    foes.nowMs = 2000 + k * 100;
    foes.spells._harm(seat, f, book.get(SHOCK));
    if (foes.spells.reflect(seat, { i: f.i, sp: SHOCK }, foes.nowMs)) landed++;
  }
  const sent = harms(seat);
  assert.ok(sent.every((h) => h.rf === 0 || h.rf === 1), 'each harm carries the server\'s verdict');
  assert.equal(landed, sent.filter((h) => h.rf === 1).length, 'a word stands only for a reflection the server rolled');
  assert.ok(landed <= 3, `a 1% reflection reflects about one spell in a hundred (${landed} of 50)`);
});

test('reflect: a Spell Reflection the record saved runs out with the rounds it had left, from when the server first saw the sheet, held to what its book casts', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  foes.rolls = () => 0;
  const mirror = { name: 'Mirror', element: 4, rangeType: 0, custom: true, effects: [fx(21, 255, { chanceBase: 100, chanceMod: 0, durationBase: 60 })] };
  const seat = ownCaster([0, 0, 0], [mirror]);
  seat.sheet.activeEffects = [{ kind: 'spellReflection', chance: 100, roundsRemaining: 1, ended: false }];
  foes.nowMs = 1000;
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.equal(harms(seat).at(-1).rf, 1, 'in its round it reflects');
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: SHOCK }, 1000), true);
  foes.nowMs = 1000 + SP.ROUND_MS;
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.equal(harms(seat).at(-1).rf, undefined, 'past it the server sees no reflection');
  assert.equal(foes.spells.reflect(seat, { i: f.i, sp: SHOCK }, foes.nowMs), false);
  const forger = ownCaster([0, 0, 0], [], 'seat0002');
  forger.sheet.activeEffects = [{ kind: 'spellReflection', chance: 100, roundsRemaining: 1e9, ended: false }];
  foes.spells._harm(forger, f, book.get(SHOCK));
  assert.equal(harms(forger).at(-1).rf, undefined, 'a book that casts no reflection holds none');
});

test('reflect: a character that joins again keeps the reflection it cast, and a room keeps a bounded few characters', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  const mirror = [...book.values()].find((sp) => sp.rangeType === 0 && sp.effects.some((e) => e.type >= 0 && isSpellReflectionEffect(e)));
  const seat = Object.assign(ownCaster([0, 0, 0], [mirror]), { account: 'acct0001', ci: 'char0001' });
  assert.deepEqual(foes.spells.cast(seat, castOf(seat, mirror, f), 1000), { landed: 0 });
  const again = { ...caster([0, 0, 0], [mirror]), account: 'acct0001', ci: 'char0001', sheet: seat.sheet };
  foes.rolls = () => 0;
  foes.nowMs = 2000;
  foes.spells._harm(again, f, book.get(SHOCK));
  assert.equal(harms(again).at(-1).rf, 1, 'the new socket\'s character still holds its reflection');
  assert.equal(foes.spells.reflect(again, { i: f.i, sp: SHOCK }, 2000), true);
  for (let k = 0; k < SP.SPELL_MEMORY_MOST + 8; k++) foes.spells.cast({ ...caster([0, 0, 0], [ROT]), account: `a${k}`, ci: 'c' }, { k: 0, h: 0 }, 3000);
  assert.ok(foes.spells.seats.size <= SP.SPELL_MEMORY_MOST, `bounded (${foes.spells.seats.size})`);
});

test('reflect: a recast onto a live reflection renews its rounds and keeps its chance, as the client\'s landing keeps it', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  const strong = { name: 'Strong mirror', element: 4, rangeType: 0, custom: true, effects: [fx(21, 255, { chanceBase: 100, chanceMod: 0, durationBase: 60 })] };
  const weak = { ...strong, name: 'Weak mirror', effects: [fx(21, 255, { chanceBase: 1, chanceMod: 0, durationBase: 60 })] };
  const seat = ownCaster([0, 0, 0], [strong, weak]);
  foes.spells.cast(seat, castOf(seat, strong, f), 1000);
  foes.spells.cast(seat, castOf(seat, weak, f, 2), 2000);
  foes.rolls = () => 0.5;
  foes.nowMs = 3000;
  foes.spells._harm(seat, f, book.get(SHOCK));
  assert.equal(harms(seat).at(-1).rf, 1, 'the strong one\'s chance stands');
  const saver = ownCaster([0, 0, 0], [strong], 'seat0002');
  saver.sheet.activeEffects = [{ kind: 'spellReflection', chance: 1, roundsRemaining: 30, ended: false }];
  foes.spells.cast(saver, castOf(saver, strong, f), 1000);
  foes.spells._harm(saver, f, book.get(SHOCK));
  assert.equal(harms(saver).at(-1).rf, 0, 'onto the one its record saved, the saved chance stands');
});

test('reflect: a worn item that casts a Spell Reflection while held reflects at its spell\'s chance at the record\'s level', { skip }, async () => {
  const { foes, used: [f], book } = await room([[1.2, 0, 0]]);
  const mirror = [...book.values()].find((sp) => sp.rangeType === 0 && sp.effects.some((e) => e.type >= 0 && isSpellReflectionEffect(e)));
  const chance = chanceValue(mirror.effects.find((e) => e.type >= 0 && isSpellReflectionEffect(e)), 5);
  assert.ok(chance > 1 && chance < 100, `a chance a roll can miss (${chance})`);
  const ring = Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), {
    enchantments: [{ type: ENCHANTMENT_TYPES.CastWhenHeld, param: mirror.index }],
  });
  const holder = ownCaster([0, 0, 0], []);
  holder.sheet.items.push(ring);
  equipItem(holder.sheet, ring);
  foes.nowMs = 1000;
  foes.rolls = () => (chance + 0.5) / 100;
  foes.spells._harm(holder, f, book.get(SHOCK));
  foes.rolls = () => (chance - 0.5) / 100;
  foes.spells._harm(holder, f, book.get(SHOCK));
  assert.deepEqual(harms(holder).map((h) => h.rf), [0, 1]);
});

test('effects: a verdict the server rolled stands in the chain\'s own reflection roll', () => {
  const sinks = { hurt() {}, heal() {}, drainMagicka() {}, restoreMagicka() {}, drainFatigue() {}, restoreFatigue() {} };
  const caster = { entity: stockSheet(), sinks };
  const target = Object.assign(stockSheet(), { activeEffects: [{ kind: 'spellReflection', chance: 100, ended: false }] });
  assert.ok(!applySpell(ROT, 5, target, sinks, () => 0, caster, { reflectVerdict: false })?.reflected, 'a sure reflection the server refused lands');
  target.activeEffects = [{ kind: 'spellReflection', chance: 1, ended: false }];
  assert.equal(applySpell(ROT, 5, target, sinks, () => 0.99, caster, { reflectVerdict: true })?.reflected, 1, 'a 1% one the server rolled reflects');
  assert.equal(applySpell(ROT, 5, target, sinks, () => 0, caster)?.reflected, 1, 'with no verdict the chain rolls its own');
});

test('gs wire: a foe spell\'s harm carries the server\'s reflection verdict as 0, 1 or 2, and no other harm carries one', () => {
  assert.equal(readGsHarm({ t: 'harm', i: 1, dmg: 0, sp: SHOCK, sl: 3, rf: 1 })?.rf, 1);
  assert.equal(readGsHarm({ t: 'harm', i: 1, dmg: 0, sp: SHOCK, sl: 3, rf: 0 })?.rf, 0);
  assert.equal(readGsHarm({ t: 'harm', i: 1, dmg: 0, sp: SHOCK, sl: 3 })?.rf, undefined);
  assert.equal(readGsHarm({ t: 'harm', i: 1, dmg: 0, sp: SHOCK, sl: 3, rf: 2 })?.rf, 2, 'the Reflect gem\'s');
  assert.equal(readGsHarm({ t: 'harm', i: 1, dmg: 0, sp: SHOCK, sl: 3, rf: 3 }), null);
  assert.equal(readGsHarm({ t: 'harm', i: 1, dmg: 0, bk: 0, bh: 7, sl: 3, rf: 1 }), null, 'not on a seat\'s own spell turned back');
  assert.equal(readGsHarm({ t: 'harm', i: 1, dmg: 4, rf: 1 }), null, 'nor on a blow');
});

test('flights: a flight whose step throws ends alone, counted and logged once, and the others fly on, each once', () => {
  const lines = [];
  const flights = new Flights({ collider: walled(), log: (line) => lines.push(line) });
  const foe = { dead: false, ai: { feet: [-10, 0, 10], height: 1.8, radius: 0.45 }, trail: new Float64Array(30), trailN: 0 };
  let armed = false;
  const a = flights.launch({ owner: 'a', from: [2.5, 1, 0], dir: [1, 0, 0], speed: 33.75, vs: VS_FOES, onHit: () => true });
  const b = flights.launch({ owner: 'b', from: [-18, 1, -10], dir: [0, 0, 1], speed: 10, vs: VS_FOES, onHit: () => true });
  const c = flights.launch({
    owner: 'c', from: [-10, 1, 9.2], dir: [0, 0, 1], speed: 10, vs: VS_FOES,
    onHit: () => {
      if (armed) throw new Error('handler threw');
      return false;
    },
  });
  flights.step(0.05, [], []);
  armed = true;
  assert.doesNotThrow(() => flights.step(0.05, [foe], []));
  assert.deepEqual([a.dead, b.dead, c.dead], [true, false, true], 'the wall ends one, the throw its own');
  assert.equal(flights.live.filter((fl) => fl === b).length, 1, 'the other stands once');
  assert.deepEqual([...flights.owned], [['b', 1]]);
  assert.equal(flights.faults, 1);
  assert.equal(lines.length, 1);
  const z = b.pos[2];
  flights.step(0.05, [], []);
  assert.ok(Math.abs(b.pos[2] - z - 0.5) < 1e-6, 'one step a tick');
});

test('foes: the held effects\' rounds run though the shots\' step throws, and the throw still reaches the room\'s guard', { skip }, async () => {
  const { foes } = await room([[0, 0, -6]]);
  let rounds = 0;
  foes.spells.step = () => rounds++;
  foes.shots.step = () => {
    throw new Error('shots threw');
  };
  assert.throws(() => foes.step(2000, []), /shots threw/);
  assert.equal(rounds, 1);
});

for (const bad of [[null], [7], ['x'], [{ id: 'potency', value: 'NaN' }]]) {
  test(`shots: a worn piece whose lines are no lines (${JSON.stringify(bad)}) does not throw its shaft's step`, { skip }, async () => {
    const { foes } = await room([[0, 0, -6]]);
    foes.rolls = () => 0.1;
    const ring = Object.assign(mintCondition({ group: 'Jewellery', templateIndex: 135, name: 'Ring', flags: 0 }), { rarity: 'magic', affixes: bad });
    const seat = archer([0, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5), quiverOf(5), ring]);
    equipItem(seat.sheet, ring);
    assert.ok(foes.shots.loose(seat, shotAt(1, seat, [0, 0.9, -6]), 1000));
    assert.doesNotThrow(() => flyShots(foes, [seat]));
    assert.equal(foes.shots.flights.size, 0, 'it ended where it struck');
  });
}

test('shots: a room full of others\' flights refuses a shot and a cast before either spends a thing', { skip }, async () => {
  const { foes, used: [f] } = await room([[0, 0, -6]]);
  foes.shots.flights.perRoom = 1;
  const other = archer([0, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5), quiverOf(5)], 'seat0002');
  assert.ok(foes.shots.loose(other, shotAt(1, other, [0, 0.9, -6]), 1000));
  const bow = Object.assign(createWeapon(LONG_BOW, 0, () => 0.5), { affixes: [{ id: 'technique', param: 'pierce', value: 10 }] });
  assert.equal(techniqueLineOf(bow)?.param, 'pierce');
  const seat = archer([0, 0, 0], [bow, quiverOf(5)]);
  assert.equal(foes.shots.loose(seat, { ...shotAt(1, seat, [0, 0.9, -6]), technique: { id: 'pierce' } }, 1000), null);
  assert.equal(foes.shots.loose(seat, shotAt(2, seat, [0, 0.9, -6]), 1000), null);
  const s = foes.shots.seats.get(seat);
  assert.deepEqual([s.bank.n, s.ready.size, s.drawnMs, s.stacks, s.spent, s.flown, s.refused], [SHOT_BANK, 0, -Infinity, 0, 0, 0, 2], 'nothing spent, both counted');
  assert.equal(foes.shots.flights.refused, 2, 'the flights count them');
  const bolt = { ...ROT, rangeType: 2, element: 0 };
  const mage = caster([0, 0, 0], [bolt], 'seat0003');
  assert.deepEqual(foes.spells.cast(mage, castOf(mage, bolt, f), 1000), { refused: 'a room full of missiles' });
  const m = foes.spells.seats.get(mage);
  const pool = mage.vitals.m;
  assert.deepEqual([m.bank.n, m.cast, m.refused, pool.v, pool.short, pool.heard], [SP.CAST_BANK, 0, 1, 0, 0, false], 'no cast taken from the bank, and nothing off the magicka count');
  assert.equal(pool.castN, castOf(mage, bolt, f).n, 'the count knows the cast it refused, so the page\'s next report settles');
});

test('shots: a technique has no draw, and starts the draw\'s clock again for the shot after it', { skip }, async () => {
  const { foes } = await room([[0, 0, -6]]);
  const bow = Object.assign(createWeapon(LONG_BOW, 0, () => 0.5), { affixes: [{ id: 'technique', param: 'pierce', value: 10 }] });
  const seat = archer([0, 0, 0], [bow, quiverOf(5)]);
  const pierce = foes.shots.loose(seat, { ...shotAt(1, seat, [0, 0.9, -6], { dr: 5000 }), technique: { id: 'pierce' } }, 1000);
  assert.equal(pierce.data.drawMs, 0, 'the claimed draw is no draw');
  const next = foes.shots.loose(seat, shotAt(2, seat, [0, 0.9, -6], { dr: 5000 }), 1400);
  assert.equal(next.data.drawMs, 400 + SHOT_CLOCK_SLACK_MS, 'drawn from the technique\'s loose');
});

test('shots: only a shaft that spent a round the record holds lodges, so a quiver of nothing grants no arrows', { skip }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 1);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const grants = [];
  const lines = [];
  const { foes } = await roomFoes(CEMETERY, { onGrant: (g) => grants.push(g), log: (l) => lines.push(l) });
  const collider = walled();
  foes.level = { ...foes.level, collider };
  const f = foes.foes[0];
  for (const other of foes.foes) other.dead = other !== f;
  f.ai.collider = collider;
  f.trailN = 0;
  foes.rolls = () => 0.1;
  f.entity.health = 1e6;
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const volley = (seat, n, first, opts) => {
    let now = first;
    for (let k = 1; k <= n; k++) {
      now += 5000;
      foes.nowMs = now;
      f.ai.feet.splice(0, 3, 0, 0, -6);
      assert.ok(foes.shots.loose(seat, shotAt(k, seat, [0, 0.9, -6], opts), now), `shot ${k} flies`);
      flyShots(foes, [seat]);
    }
    return now;
  };
  const lodged = () => ammoCountFor(f.entity.items, bow);
  const base = lodged();
  const empty = Object.assign(lootSeatAt([0, 0, 0], { ci: REALM.ci }), archer([0, 0, 0], [bow]));
  let now = volley(empty, 40, 1000);
  assert.equal(lodged(), base, 'a quiver of nothing lodges nothing');
  assert.equal(lines.filter((l) => /past the 0 rounds/.test(l)).length, 1, 'told once');
  const three = Object.assign(lootSeatAt([0, 0, 0], { account: 'acct0002', rid: 'seat0002', ci: REALM.ci }), archer([0, 0, 0], [bow, quiverOf(3)], 'seat0002'));
  now = volley(three, 10, now);
  assert.ok(lodged() > base && lodged() <= base + 3, `three rounds lodge three at most (${lodged() - base})`);
  const conjured = Object.assign(lootSeatAt([0, 0, 0], { account: 'acct0003', rid: 'seat0003', ci: REALM.ci }), archer([0, 0, 0], [bow, quiverOf(3)], 'seat0003'));
  const before = lodged();
  now = volley(conjured, 6, now, { s: 1 });
  assert.equal(lodged(), before, 'a conjured shaft never lodges');
  assert.equal(foes.shots.seats.get(`acct0003\n${REALM.ci}`).spent, 0, 'nor spends a round');
  const third = lodged() - base;
  f.entity.health = 1;
  foes._land(f, empty, 5, now);
  assert.ok(f.dead);
  const canon = `corpse:${f.i}`;
  const word = foes.loot.word(foes.loot.boxes.get(canon));
  empty.shadow.motor.pos = [...f.ai.feet];
  foes.loot.claim(empty, claimOf(foes, canon, { q: word.si.map((sp, i) => ({ id: RL.roomClaimId(empty.rid, 'st', i + 1), sp, n: 999, tm: 0 })) }));
  const arrows = grants.filter((g) => g.item?.templateIndex === ARROWS).reduce((n, g) => n + (g.item.stackCount ?? 1), 0);
  assert.ok(arrows <= base + third, `no arrow past the ones the records held (${arrows})`);
});

test('shots: arrows the room grants a seat off a body are its rounds at once, so a record that held none lodges up to the three it took', { skip }, async (t) => {
  registerFormulaOverride('calculateAttackDamage', () => 1);
  t.after(() => registerFormulaOverride('calculateAttackDamage', null));
  const grants = [];
  const { foes } = await roomFoes(CEMETERY, { onGrant: (g) => grants.push(g) });
  const collider = walled();
  foes.level = { ...foes.level, collider };
  const [f, donor] = foes.foes;
  for (const other of foes.foes) other.dead = other !== f && other !== donor;
  f.ai.collider = collider;
  f.trailN = 0;
  foes.rolls = () => 0.1;
  f.entity.health = 1e6;
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  const lodged = () => ammoCountFor(f.entity.items, bow);
  const base = lodged();
  // Three arrows and a dagger reached the donor alive, so its body holds them as stored pieces.
  donor.ai.feet.splice(0, 3, 0, 0, 6);
  donor.entity.items.push(quiverOf(3), createWeapon(DAGGER, 0, () => 0.5));
  donor.entity.health = 1;
  const seat = Object.assign(lootSeatAt([0, 0, 0], { account: 'acct0009', rid: 'seat0009', ci: REALM.ci }), archer([0, 0, 0], [bow], 'seat0009'));
  foes.nowMs = 1000;
  foes._land(donor, seat, 5, 1000);
  assert.ok(donor.dead);
  const canon = `corpse:${donor.i}`;
  const word = foes.loot.word(foes.loot.boxes.get(canon));
  seat.shadow.motor.pos = [...donor.ai.feet];
  foes.loot.claim(seat, claimOf(foes, canon, { q: word.si.map((sp, i) => ({ id: RL.roomClaimId(seat.rid, 'st', i + 1), sp, n: 999, tm: 0 })) }));
  const taken = grants.filter((g) => g.item?.templateIndex === ARROWS).reduce((n, g) => n + g.item.stackCount, 0);
  assert.equal(taken, 3, 'the seat took the three arrows off the body (guard)');
  assert.ok(grants.some((g) => g.item?.templateIndex === DAGGER), 'and the dagger, which is no round (guard)');
  seat.shadow.motor.pos = [0, 0, 0];
  let now = 1000;
  for (let k = 1; k <= 10; k++) {
    now += 5000;
    foes.nowMs = now;
    f.ai.feet.splice(0, 3, 0, 0, -6);
    assert.ok(foes.shots.loose(seat, shotAt(k, seat, [0, 0.9, -6]), now), `shot ${k} flies`);
    flyShots(foes, [seat]);
  }
  assert.ok(lodged() > base && lodged() <= base + 3, `the three it took lodge, and no more (${lodged() - base})`);
  const s = foes.shots.seats.get(`acct0009\n${REALM.ci}`);
  assert.deepEqual([s.arrows, s.kept, s.spent], [0, 3, 3], 'none in the record, three granted, three spent');
});

test('book: a carried made spell that does what a never-sold spell does is never cast as it', { skip }, async () => {
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const never = [...spellsByIndex.values()].filter((sp) => !soldInShops(sp));
  assert.ok(never.length > 0);
  const got = new Map();
  for (const sp of never) {
    const h = spellKey(sp);
    const cast = readGsCast({ t: 'cast', n: 1, k: 0, h, e: null, d: [0, 0, 1], ...carriedPart({ ...sp, custom: true }) });
    const spell = cast && carriedSpell(cast, h, spellsByIndex, null);
    assert.notEqual(spell, sp, `${sp.index} ${sp.name}`);
    if (spell) assert.equal(spell.custom, true, `${sp.index} is held as a made spell`);
    got.set(sp.index, spell ?? null);
  }
  assert.equal(got.get(92), null, 'the maker makes no Lycanthropy');
  assert.equal(got.get(500), null, 'nor Blood Leech');
});

test('book: a record\'s spell is a path\'s signature only as that path\'s own known one', { skip }, async () => {
  const { spellsByIndex } = await magicFiles({ arena2: ARENA2 });
  const [own, other] = PATHS;
  const stock = spellsByIndex.get(SHOCK);
  const copy = (sp) => JSON.parse(JSON.stringify(sp));
  const forged = copy({ ...stock, path: own.id, index: PATH_BY_ID[own.id].spell.index, custom: true });
  assert.ok(isSignatureSpell(forged), 'a forged mark reads as a signature');
  const { book } = heldBook([forged, copy(signatureSpell(own.id)), copy(signatureSpell(other.id))], spellsByIndex, { arcanePath: own.id });
  assert.equal(book.length, 3);
  assert.equal(isSignatureSpell(book[0]), false, 'a stock spell with a path\'s mark is the stock spell');
  assert.equal(bookKey(book[0]), spellKey(forged), 'its key stands, so a cast still names it');
  assert.ok(isSignatureSpell(book[1]) && book[1].path === own.id, 'its own path\'s signature stands');
  assert.equal(isSignatureSpell(book[2]), false, 'another path\'s is no signature here');
});

test('gain: a gain that comes after the player died gives it nothing', () => {
  const rig = clientRig({ live: () => true });
  try {
    rig.magic.update(0.016, [0, 0, -6]);
    rig.player.health = 0;
    rig.host.gain({ t: 'gain', h: 12, r: 'battlemage', rn: 24 });
    assert.deepEqual(rig.given, []);
    assert.equal(rig.player.activeEffects.filter((a) => !a.ended).length, 0, 'nor casts its rider');
  } finally {
    rig.host.stop();
  }
});
