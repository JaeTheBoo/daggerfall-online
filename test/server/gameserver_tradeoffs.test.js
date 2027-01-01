// The trade-offs on a game server's count of a seat (game-server/src/seatDues.js, castPayment.js, seatGuards.js and
// seatVitals.js): what each may keep off a blow, the health Long Fuse and Blood Casting owe, and the heals they lessen.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { SeatDues, HEALTH_DUE_MS, HEALTH_PREPAID_MS } from '../../game-server/src/seatDues.js';
import { castPayment, payCast } from '../../game-server/src/castPayment.js';
import { guardBookOf, guardState, allow, GUARD, GUARD_CARRY } from '../../game-server/src/seatGuards.js';
import { careerHeal } from '../../game-server/src/careerHeal.js';
import { poolBookOf } from '../../game-server/src/poolCount.js';
import { stockSheet } from '../../game-server/src/character.js';
import { GS_DOOR_STEP } from '../../src/net/gsWire.js';
import { payFuse } from '../../src/systems/loot/tradeoffPowers.js';
import { forgetTradeoffMemory } from '../../src/systems/loot/tradeoffMemory.js';
import { giveCastBack } from '../../src/systems/spell/bloodCasting.js';
import { hero, online, table } from './doorRoom.mjs';
import { tradeoffPiece, wearTradeoffs } from '../tradeoffPieces.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const { fuse: FUSE, shield: SHIELD } = GS_DOOR_STEP;
/** A damage spell, and one that heals. */
const BOLT = { name: 'Bolt', effects: [{ type: 4, subType: 0 }] };
const HEAL = { name: 'Heal', effects: [{ type: 10, subType: 8 }] };

/** A record of 100 health and magicka that wears a piece for each trade-off of `ids`. */
function recordWith(...ids) {
  const sheet = Object.assign(stockSheet(), { isPlayer: true, servedPlayer: true, level: 5, items: [] });
  Object.assign(sheet, { maxHealth: 100, health: 100, maxMagicka: 100, magicka: 100 });
  wearTradeoffs(sheet, ...ids);
  return sheet;
}
const bookWith = (...ids) => guardBookOf(recordWith(...ids));
/** A blow the server rolled: 40 at a count of 100, by a foe or, with `spell`, its spell. */
const blowOf = (more = {}) => ({
  w: 1,
  d: 40,
  raw: 40,
  foe: 'f1',
  at: 10_000,
  hp: 100,
  max: 100,
  ev: 0,
  sworn: false,
  ...more,
});
/** What the book allows of one claim on a blow. */
const kept = (book, code, points, blow = blowOf()) => allow(guardState(), book, blow, [[code, points]], []).kept;

/** A room that counts one seat wearing `ids`, no bank kept, with a foe near so that no rest pays. */
function roomWith(...ids) {
  const lines = [];
  const room = { log: (line) => lines.push(line), key: 'dungeon:test', nowMs: 0, rest: new Map(), bodies: [] };
  room.foes = [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }];
  room.vitals = new RoomVitals(room, { mode: 'all', bank: 'off' });
  const sent = [];
  const seat = {
    account: 'acct-a',
    ci: 'r1',
    name: 'Hero',
    rid: 'relay0001',
    sheet: recordWith(...ids),
    sheetFrom: 'record',
  };
  Object.assign(seat, { level: 5, send: (frame) => sent.push(frame), shadow: { motor: { pos: [0, 0, 0] } } });
  room.vitals.join(seat, { vt: true, signed: 5 }, 0);
  let count = 0;
  const report = (word, health, atMs, more = {}) =>
    room.vitals.report(
      seat,
      { n: ++count, w: word, h: health, hm: 100, m: null, mm: null, f: null, fm: null, u: [], g: [], ...more },
      atMs,
    );
  report(0, 100, 0);
  return { room, vitals: room.vitals, seat, sent, lines, report, ledger: seat.vitals };
}

afterEach(() => forgetTradeoffMemory());

test('a debt is paid by the falls a page reports, by the credit a heal hid it in, and is overdue past its time', () => {
  const dues = new SeatDues();
  const ledger = { credit: 0, creditAt: 0 };
  dues.fuse(ledger, 12, 0);
  dues.settle(ledger, 2, 1000);
  dues.settle(ledger, 0, 2000);
  assert.deepEqual(dues.overdue(2000 + HEALTH_DUE_MS), [], 'the second part waits its whole time');
  assert.deepEqual(dues.overdue(2001 + HEALTH_DUE_MS), [{ ledger, points: 2 }], 'and is then taken');
  ledger.credit = 5;
  dues.settle(ledger, 0, 3000);
  assert.equal(ledger.credit, 3, 'a heal the count credited hid the third part');
  dues.settle(ledger, 8, 6000);
  assert.equal(ledger.credit, 5, 'the fall that came after pays the last three, and gives the credit back');
  assert.deepEqual([dues.overdue(60_000), dues.owing.size], [[], 0]);
});

test('a spell’s health is paid by the fall its page told before it, for a short time only', () => {
  const dues = new SeatDues();
  const ledger = { credit: 0, creditAt: 0 };
  dues.settle(ledger, 10, 1000);
  assert.equal(dues.fallen(ledger, 1000 + HEALTH_PREPAID_MS), 10);
  dues.spell(ledger, 10, 1500);
  assert.equal(dues.owing.size, 0, 'paid ahead');
  dues.settle(ledger, 10, 5000);
  dues.spell(ledger, 10, 5001 + HEALTH_PREPAID_MS);
  assert.equal(dues.owing.size, 1, 'an old fall pays for none');
  dues.drop(ledger);
  assert.deepEqual(dues.overdue(1e9), [], 'a death ends the debt');
});

test('the guard book allows each trade-off its share of a blow and of a foe’s spell, and no more', () => {
  const heavy = bookWith('heavySet');
  assert.equal(kept(heavy, GUARD.loot, 30), 3, '20% of the part of 40 past the line, whose slack is a tenth of it');
  assert.equal(kept(heavy, GUARD.loot, 30, blowOf({ raw: 22, d: 22 })), 0, 'a blow under the line loses nothing');
  const oath = bookWith('bloodOath');
  assert.equal(kept(oath, GUARD.loot, 30), 0, 'with no sworn Revenant on the record');
  assert.equal(kept(oath, GUARD.loot, 30, blowOf({ sworn: true })), 8);
  assert.equal(kept(oath, GUARD.loot, 30, blowOf({ sworn: true, spell: true })), 8);
  const fuse = allow(guardState(), bookWith('longFuse'), blowOf(), [[FUSE, 40]], []);
  assert.deepEqual([fuse.kept, fuse.fused, fuse.refused], [12 + GUARD_CARRY, 12 + GUARD_CARRY, 27]);
  assert.equal(kept(bookWith('gambler'), FUSE, 12), 0, 'without it no part of a blow waits');
  assert.equal(kept(bookWith('gambler'), SHIELD, 12), 0);
});

test('Blood Price doubles the leech and stops every natural heal, and Long Fuse lessens each', () => {
  const price = recordWith('bloodPrice');
  const career = { regeneration: 1, rapidHealing: 1 };
  const plain = Object.assign(recordWith(), { career });
  assert.ok(careerHeal(plain, 100, 0, 60_000, -Infinity) > 0);
  assert.equal(careerHeal(Object.assign(price, { career }), 100, 0, 60_000, -Infinity), 0);
  assert.deepEqual({ ...poolBookOf(price).round.h }, { pct: 0, low: 0 });
  const { vitals, seat, sent, ledger } = roomWith('longFuse');
  ledger.hp = 40;
  vitals.heal(seat, 10, 100);
  assert.equal(ledger.credit, 8, 'four fifths of a heal land');
  vitals.healSent(seat, 10, 100);
  assert.deepEqual(
    [sent.at(-1), ledger.credit],
    [{ t: 'gain', h: 8 }, 16],
    'the page is sent what lands, and it is credited whole',
  );
  vitals._creditFor(ledger, seat, 10, 100, 'rest');
  assert.equal(ledger.credit, 26, 'a rest heals in full');
});

test('a page that lets Long Fuse’s part go loses it on the count, and one that takes it is never cut', () => {
  for (const honest of [true, false]) {
    const { vitals, seat, sent, report, ledger } = roomWith('longFuse');
    const word = vitals.harm(seat, { i: 0, entity: {} }, 40, 1000);
    let health = 72;
    report(word, health, 1050, { g: [[word, FUSE, 12]] });
    assert.equal(Math.round(ledger.hp), 72, '12 of the 40 wait');
    for (let second = 1; second <= 20; second++) {
      if (honest && second <= 6) health -= 2;
      report(word, health, 1050 + second * 1000);
      vitals.step(1100 + second * 1000);
    }
    const cut = sent.filter((frame) => frame.t === 'vit').reduce((sum, frame) => sum + frame.c, 0);
    assert.deepEqual([cut, Math.round(ledger.hp)], honest ? [0, 60] : [12, 60], honest ? 'honest' : 'forged');
  }
});

test('Blood Casting pays with health on the count, never the last of it, and never for a heal', () => {
  const { vitals, seat, sent, report, ledger } = roomWith('bloodCasting');
  const most = seat.sheet.maxMagicka;
  Object.assign(ledger.m, { heard: true, v: 10, max: most, credit: 0, at: 1000 });
  assert.deepEqual(castPayment(vitals, seat, BOLT, 10, 1000), { magicka: 10, health: 0 });
  const payment = castPayment(vitals, seat, BOLT, 30, 1000);
  assert.deepEqual(payment, { magicka: 10, health: Math.ceil((20 / most) * 100) });
  assert.equal(castPayment(vitals, seat, HEAL, 30, 1000), null);
  assert.equal(castPayment(vitals, seat, BOLT, 10 + most * 2, 1000), null, 'it would take the last health');
  payCast(vitals, seat, 30, payment, 1000);
  assert.deepEqual([ledger.m.v, ledger.m.lastCost, ledger.m.short], [0, 30, 0]);
  report(0, 100 - payment.health, 1200);
  vitals.step(20_000);
  assert.deepEqual(
    sent.filter((frame) => frame.t === 'vit'),
    [],
    'the page took it: nothing is owed',
  );
  Object.assign(ledger.m, { v: 0, credit: 0, at: 20_000 });
  payCast(vitals, seat, 10, { magicka: 0, health: 10 }, 20_000);
  vitals.step(20_001 + HEALTH_DUE_MS);
  assert.equal(sent.filter((frame) => frame.t === 'vit').at(-1)?.c, 10, 'a page that kept its health is cut');
});

test('a cast the server refused gives its magicka and its health back, on the page and on the count', () => {
  const player = { health: 80, maxHealth: 100, magicka: 0, maxMagicka: 80 };
  giveCastBack(player, { magicka: 10, health: 15 });
  assert.deepEqual([player.health, player.magicka], [95, 10]);
  giveCastBack(Object.assign(player, { health: 0 }), { magicka: 10, health: 15 });
  assert.equal(player.health, 0, 'the dead take nothing back');
  const { vitals, seat, sent, report } = roomWith('bloodCasting');
  report(0, 85, 1000);
  vitals.castRefused(seat, 1200);
  report(0, 100, 1400);
  assert.deepEqual(
    sent.filter((frame) => frame.t === 'vit'),
    [],
  );
});

test('an honest client’s own door under Heavy Set, Long Fuse and Blood Price is never cut', { skip }, async () => {
  const realNow = performance.now;
  for (const pair of [
    ['heavySet', 'longFuse'],
    ['bloodPrice', 'glassEdge'],
    ['longFuse', 'gambler'],
  ]) {
    const gear = pair.map((id, index) => tradeoffPiece(id, [133, 135][index]));
    const { p, sheet } = await online(() => hero({ gear: ['wall-of-daggerfall', ...gear] }));
    const { room, seat, lines, blow, report } = table(p, sheet, { bank: 'off' });
    let clock = 0;
    performance.now = () => clock;
    try {
      report(0);
      for (let turn = 0; turn < 200 && p.health > 0; turn++) {
        clock = 1000 + turn * 1000;
        blow(1 + ((turn * 7) % Math.ceil(p.maxHealth / 2)), clock);
        for (const later of [300, 600]) {
          clock = 1000 + turn * 1000 + later;
          payFuse(p);
          if (later === 300 && p.health > 0 && p.health < p.maxHealth * 0.7) {
            room.vitals.healSent(seat, 0.4 * p.maxHealth, clock);
          }
          report(clock);
        }
      }
    } finally {
      performance.now = realNow;
    }
    assert.ok(seat.vitals.blows.length > 40, `${pair}: the fight went on`);
    assert.deepEqual([seat.vitals.cuts, seat.vitals.claimsPastN, lines], [0, 0, []], `${pair}`);
  }
});
