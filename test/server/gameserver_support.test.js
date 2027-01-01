// The affixes that add no damage on a game server's count of a seat (game-server/src/seatGuards.js, seatRecovery.js,
// seatVitals.js): what each worn guard may keep off a blow, what Recovery gives back, the potions and heals that gear
// helps, the scales a hello may claim, and that an honest page is never cut for wearing them.
import { test, afterEach } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { readSeatStats, stockSheet } from '../../game-server/src/character.js';
import { GUARD, allow, foesNear, guardBookOf, guardState, struck } from '../../game-server/src/seatGuards.js';
import { SeatRecovery } from '../../game-server/src/seatRecovery.js';
import { RoomVitals } from '../../game-server/src/seatVitals.js';
import { DECLARE } from '../../src/net/wild/pvpVitals.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { SUPPORT_MOST } from '../../src/systems/loot/supportAffixes.js';
import { GEM_EFFECTS } from '../../src/systems/specialGems/effectNumbers.js';
import { _resetSupportGuardsForTests, payRecovery } from '../../src/systems/loot/supportGuards.js';
import '../../src/systems/loot/supportPowers.js';
import { RECOVERY_S, WARD_BACK_S } from '../../src/systems/loot/supportRules.js';
import { playerDoor, setPlayerDoor } from '../../src/systems/playerDoor.js';
import { _resetPlayerHealForTests } from '../../src/systems/playerHeal.js';
import { ATHLETICISM_RUN_SCALE } from '../../src/systems/skills.js';
import { affix, supportPiece, wearSupport } from '../supportPieces.mjs';
import { hero, online, table } from './doorRoom.mjs';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;

/** A record of 100 health and magicka that wears a piece for each affix. @param {...any} lines */
function recordWith(...lines) {
  const sheet = Object.assign(stockSheet(), { isPlayer: true, servedPlayer: true, level: 5, items: [] });
  Object.assign(sheet, { maxHealth: 100, health: 100, maxMagicka: 100, magicka: 100 });
  wearSupport(sheet, ...lines.map((line) => [line]));
  computeEntityMods(sheet);
  return sheet;
}
const bookWith = (...lines) => guardBookOf(recordWith(...lines));
/** `count` pieces with one affix each. */
const times = (count, ...line) => Array.from({ length: count }, () => affix(...line));
/** A blow the server rolled: 40 at a count of 100. */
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
/** What the book allows of a claim of the loot's guards on a blow. */
const kept = (book, points, blow = blowOf(), state = guardState()) =>
  allow(state, book, blow, [[GUARD.loot, points]], []).kept;

/** A room that counts one seat wearing `lines`, no bank kept, with a foe near so that no rest pays. */
function roomWith(...lines) {
  const room = { log() {}, key: 'dungeon:test', nowMs: 0, rest: new Map(), bodies: [] };
  room.foes = [{ dead: false, ai: { isHostile: true, feet: [1, 0, 0] } }];
  room.vitals = new RoomVitals(room, { mode: 'all', bank: 'off' });
  const sent = [];
  const sheet = recordWith(...lines);
  sheet.items.push({ group: 'UselessItems1', templateIndex: 83, name: 'Potion of Healing', stackCount: 5 });
  const seat = { account: 'acct-a', ci: 'r1', name: 'Hero', rid: 'relay0001', sheet, sheetFrom: 'record' };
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
  return { room, vitals: room.vitals, seat, sent, report, ledger: seat.vitals };
}

afterEach(() => {
  setPlayerDoor(null);
  _resetSupportGuardsForTests();
});

test('Bracing keeps its share of the part of a blow past a quarter of the maximum, and nothing under it', () => {
  const book = bookWith(...times(2, 'bracing', 15));
  assert.equal(
    kept(book, 40, blowOf({ d: 85, raw: 85 })),
    19,
    '30% of what is past the line, whose slack is a tenth of it',
  );
  assert.equal(kept(book, 40, blowOf({ d: 20, raw: 20 })), 0);
  assert.equal(kept(bookWith(), 40, blowOf({ d: 85, raw: 85 })), 0, 'and none without it');
});

test('Spellguard keeps its share of a foe’s spell alone', () => {
  const book = bookWith(...times(3, 'spellguard', 10));
  assert.equal(kept(book, 40, blowOf({ spell: true })), (40 * SUPPORT_MOST.spellguard) / 100);
  assert.equal(kept(book, 40), 0);
});

test('Hold Fast keeps its share for each foe near, up to five, and none with nobody near', () => {
  const book = bookWith(...times(2, 'holdFast', 3));
  const big = (near) => blowOf({ d: 100, raw: 100, near });
  assert.deepEqual(
    [kept(book, 90, big(0)), kept(book, 90, big(1)), kept(book, 90, big(5)), kept(book, 90, big(40))],
    [0, 3, 15, 15],
  );
  const foe = (x, more = {}) => ({ dead: false, ai: { isHostile: true, feet: [x, 0, 0] }, ...more });
  assert.equal(
    foesNear(
      [foe(1), foe(9.9), foe(10.1), foe(2, { dead: true }), { ai: { isHostile: false, feet: [1, 0, 0] } }],
      [0, 0, 0],
    ),
    2,
    'within 8 metres and 2 of slack',
  );
  assert.equal(foesNear([foe(1)], null), 0);
});

test('the Ward keeps its points once, and stands whole again after a time with no hurt', () => {
  const book = bookWith(...times(2, 'ward', 8));
  const state = guardState();
  const hit = (word, atMs) => {
    const blow = blowOf({ w: word, at: atMs });
    struck(state, book, blow);
    return kept(book, 40, blow, state);
  };
  assert.equal(hit(1, 10_000), 16, 'sixteen of a hundred');
  assert.equal(hit(2, 11_000), 0, 'and it is spent');
  assert.equal(hit(3, 11_000 + WARD_BACK_S * 500), 0, 'half the wait is not enough, and it begins again');
  assert.equal(hit(4, 11_000 + WARD_BACK_S * 1000), 0);
  assert.equal(hit(5, 11_000 + WARD_BACK_S * 2000 + 500), 16);
});

test('Recovery owes a share of what a blow took, once its report says it landed, and nothing past it', () => {
  const recovery = new SeatRecovery();
  const ledger = {
    blows: [
      blowOf({ w: 1, d: 40, back: 10, at: 0 }),
      blowOf({ w: 2, d: 50, at: 0, raised: 1 }),
      blowOf({ w: 3, d: 20, at: 0 }),
    ],
  };
  recovery.judge(ledger, 30, 2);
  assert.equal(recovery.due(ledger, (RECOVERY_S * 1000) / 2), 4.5, '30% of 30, half of it due');
  recovery.judge(ledger, 30, 2);
  assert.equal(recovery.due(ledger, RECOVERY_S * 1000), 4.5, 'each blow once, and none that a death save turned');
  recovery.judge(ledger, 30, 3);
  assert.equal(recovery.due(ledger, RECOVERY_S * 1000), 6);
  assert.equal(recovery.due(ledger, 1e9), 0);
});

test('what Recovery still owes goes with the character to its next room, and ends with a death', () => {
  const recovery = new SeatRecovery();
  const ledger = { blows: [blowOf({ d: 40, at: 0 })] };
  recovery.judge(ledger, 25, 1);
  assert.equal(recovery.due(ledger, 2000), 2);
  const parked = recovery.parked(ledger, (ms) => ms + 500_000);
  assert.deepEqual(parked, [{ points: 10, given: 2, from: 500_000 }]);
  const next = new SeatRecovery();
  const there = { blows: [] };
  next.carried(there, JSON.parse(JSON.stringify(parked)), (ms) => ms - 490_000);
  assert.equal(next.due(there, 10_000 + 5000), 3, 'half of the ten, less the two it gave');
  next.drop(there);
  assert.equal(next.due(there, 1e9), 0);
  assert.deepEqual(
    new SeatRecovery().parked({}, (ms) => ms),
    [],
  );
});

test('the count credits what Recovery and a helped potion give, and no more of either without the gear', () => {
  const credited = (...lines) => {
    const { vitals, seat, report, ledger } = roomWith(...lines);
    const word = vitals.harm(seat, { i: 0, entity: {} }, 60, 1000);
    report(word, 40, 1050);
    report(word, 40, 1000 + RECOVERY_S * 1000);
    const recovered = ledger.credit;
    Object.assign(ledger.m, { heard: true, v: 10, max: 1000, credit: 0 });
    vitals._declare(ledger, seat, DECLARE.mpPotion, 1100 + RECOVERY_S * 1000);
    return [recovered, ledger.m.credit];
  };
  const [none, potion] = credited();
  const [recovered, helped] = credited(affix('recovery', 15), affix('recovery', 15), affix('apothecary', 20));
  assert.equal(Math.round(recovered - none), 18, '30% of 60');
  assert.equal(helped, Math.round(potion * 1.2), `over ${potion}`);
});

test('a hello’s run may claim Long Stride’s most and Wayfinder’s, its walk Long Stride’s, and no more', () => {
  const claimed = readSeatStats({ speed: 50, running: 30, swimming: 20, jump: 1, stride: 9, walkStride: 9 });
  assert.equal(claimed.stride, ATHLETICISM_RUN_SCALE + (SUPPORT_MOST.longStride + GEM_EFFECTS.wayfinder.speed) / 100);
  assert.equal(claimed.walkStride, 1 + SUPPORT_MOST.longStride / 100);
  assert.equal(readSeatStats({ speed: 50, walkStride: 0.2 }).walkStride, 1);
  assert.equal('walkStride' in readSeatStats({ speed: 50 }), false, 'an older page claims none');
});

test('an honest page that wears the guards, the Ward and Recovery is never cut', { skip }, async () => {
  const realNow = performance.now;
  for (const lines of [
    [affix('bracing', 20), affix('spellguard', 10), affix('ward', 8)],
    [affix('holdFast', 3), affix('ward', 8), affix('recovery', 15)],
    [affix('bracing', 20), affix('holdFast', 3), affix('recovery', 15)],
  ]) {
    _resetPlayerHealForTests();
    const gear = lines.map((line, index) => supportPiece([line], [133, 135, 134][index]));
    const { p, sheet } = await online(() => hero({ gear: ['wall-of-daggerfall', ...gear] }));
    const { room, seat, lines: said, blow, report } = table(p, sheet, { bank: 'off' });
    const foes = Array.from({ length: 4 }, (_, index) => ({
      dead: false,
      entity: {},
      ai: { isHostile: true, feet: [index + 1, 0, 0] },
    }));
    room.spells = { _live: () => foes };
    setPlayerDoor({ ...playerDoor(), foes: () => foes });
    let clock = 0;
    performance.now = () => clock;
    _resetSupportGuardsForTests(() => clock / 1000);
    try {
      report(0);
      for (let turn = 0; turn < 160 && p.health > 0; turn++) {
        clock = 1000 + turn * 3000;
        payRecovery(p); // as each of a page's frames does
        blow(1 + ((turn * 7) % Math.ceil(p.maxHealth / 2)), clock);
        for (const later of [700, 1400, 2100]) {
          clock = 1000 + turn * 3000 + later;
          payRecovery(p);
          if (later === 700 && p.health > 0 && p.health < p.maxHealth * 0.7)
            room.vitals.healSent(seat, 0.4 * p.maxHealth, clock);
          report(clock);
        }
      }
    } finally {
      performance.now = realNow;
    }
    const names = lines.map(({ id }) => id).join(', ');
    assert.ok(seat.vitals.blows.length > 40, `${names}: the fight went on`);
    assert.deepEqual([seat.vitals.cuts, seat.vitals.claimsPastN, said], [0, 0, []], names);
  }
});
