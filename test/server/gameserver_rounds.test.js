// A seat's rounds on the server, with no game files: a Volley pays a round a shaft and counts a use for each one paid,
// conjured rounds are an allowance of their own, and a real shaft that ends on a wall comes back when its body is near.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsShot } from '../../src/net/gsWire.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { createPistolet } from '../../src/systems/pistolet.js';
import { createPellets } from '../../src/systems/thunderlock.js';
import { techniqueLineOf } from '../../src/systems/loot/lootRarity.js';
import { STUCK_ARROWS_MAX } from '../../src/combat/arrowFlight.js';
import { SKILLS } from '../../src/systems/skills.js';
import { stockSheet } from '../../game-server/src/character.js';
import { RoomShots, conjuredRoundsOf, realRoundsOf } from '../../game-server/src/shots.js';
import { ACT_REACH_M } from '../../game-server/src/acts.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { colliderOfPlace } from '../../game-server/src/places.js';

const LONG_BOW = 130;
const ARROWS = 131;
const PISTOLET = 562;
const TICK_S = 0.05;

/** A floor 40 m square at y 0 and a wall across x = 3. */
function walled() {
  const floor = [-20, 0, -20, 20, 0, -20, 20, 0, 20, -20, 0, -20, 20, 0, 20, -20, 0, 20];
  const wall = [3, 0, -20, 3, 4, -20, 3, 4, 20, 3, 0, -20, 3, 4, 20, 3, 0, 20];
  const back = [3, 0, -20, 3, 4, 20, 3, 4, -20, 3, 0, -20, 3, 0, 20, 3, 4, 20];
  return colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'floor', tris: floor }, { key: 'wall', tris: [...wall, ...back] }] });
}

/** A room with no foes, its walls, its clock and its log: all RoomShots reads of one. */
function roomOf() {
  const room = { key: 'dungeon:m1', nowMs: 1000, rolls: () => 0.5, foes: [], rest: new Map(), level: { collider: walled() }, lines: [] };
  room.log = (/** @type {string} */ line) => room.lines.push(line);
  room.shots = new RoomShots(/** @type {any} */ (room));
  return room;
}

let made = 0;
/** A seat on its record at `pos`, whose pack holds `items`, its uses counted: a character of its own each. */
function seatAt(pos, items) {
  const motor = { pos: [...pos], height: 1.8, crouching: false, get eye() { return [this.pos[0], this.pos[1] + 1.6, this.pos[2]]; } };
  const sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items });
  const seat = { account: 'acct-ann', ci: `r${String(++made).padStart(20, 'c')}`, nonce: '0123456789abcdef', name: 'Ann', sheet, sheetFrom: 'record', shadow: { anchored: true, motor } };
  openSeatEvents(seat, () => {});
  return /** @type {any} */ (seat);
}
const usesOf = (seat) => Object.fromEntries(seat.events.uses);
/** A seat's rounds as the room keeps them, by its character. */
const roundsOf = (room, seat) => room.shots.seats.get([seat.account, seat.ci].join(String.fromCharCode(10)));
const quiverOf = (n, conjured = false) => Object.assign(createWeapon(ARROWS, 0, () => 0.5), { stackCount: n }, conjured ? { timeForItemToDisappear: 123 } : {});
function volleyBow() {
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  bow.affixes = [{ id: 'technique', param: 'volley', value: 20 }];
  assert.equal(techniqueLineOf(bow)?.param, 'volley', 'the line stands');
  return bow;
}

/** A shot from the seat's eye at `at`, as the client frames it. */
function shotAt(n, seat, at, weapon = [LONG_BOW, 0]) {
  const o = seat.shadow.motor.eye;
  const d = [at[0] - o[0], at[1] - o[1], at[2] - o[2]];
  const l = Math.hypot(d[0], d[1], d[2]);
  return readGsShot({ t: 'shot', n, o, d: d.map((v) => v / l), dr: 1000, w: weapon });
}
const volleyAt = (n, centre, conjured = 0) =>
  readGsShot({ t: 'shot', n, o: [centre[0], centre[1] + 16, centre[2]], d: [0, -1, 0], dr: 0, w: [LONG_BOW, 0], tc: { i: 'volley', c: centre, n: 6, r: 0.4, m: conjured } });

/** Every shot in the air flown out, the bodies standing at their feet. */
function fly(room, bodies) {
  for (let k = 0; k < 200 && room.shots.flights.size; k++) {
    room.nowMs += TICK_S * 1000;
    room.shots.step(TICK_S, bodies);
  }
}

test('rounds: a record counts its real and its conjured rounds apart, each for its own bow', () => {
  const items = [quiverOf(5), quiverOf(3, true), createPellets(4), Object.assign(quiverOf(9), { questItem: true })];
  const bow = createWeapon(LONG_BOW, 0, () => 0.5);
  assert.equal(realRoundsOf(items, bow), 5);
  assert.equal(conjuredRoundsOf(items, bow), 3, 'never a real or a quest round');
  assert.equal(realRoundsOf(items, createPistolet()), 4, "a gun's pellets");
  assert.equal(conjuredRoundsOf(items, createPistolet()), 0);
  assert.equal(conjuredRoundsOf([Object.assign(quiverOf(3, true), { stackCount: NaN })], bow), 0, 'a stack with no whole count');
});

test('rounds: a Volley pays a round a shaft, conjured from their own allowance, and counts a use for each round paid', () => {
  const room = roomOf();
  const seat = seatAt([0, 0, 0], [volleyBow(), quiverOf(3), quiverOf(2, true)]);
  const first = room.shots.loose(seat, volleyAt(1, [-8, 0, -8], 0b11), 1000);
  assert.ok(first, 'the Volley flies');
  const rounds = [first.data.round, ...room.shots.falling.map((f) => f.data.round)];
  assert.deepEqual(rounds, ['conjured', 'conjured', 'real', 'real', 'real', null], 'two conjured as named, three real, one past the count');
  assert.deepEqual(usesOf(seat), { [SKILLS.Archery]: 5, [SKILLS.CriticalStrike]: 5 }, 'a use for each of the five paid');
  assert.equal(seat.events.sw, 1, 'on one credit');
  assert.equal(room.lines.filter((l) => /shot past the 3 rounds its record holds/.test(l)).length, 1, 'the shaft past the count is told');

  const more = seatAt([0, 0, 0], [volleyBow(), quiverOf(6), quiverOf(1, true)]);
  room.shots.loose(more, volleyAt(1, [-8, 0, -8], 0b111111), 1000);
  const claimed = [room.shots.falling.length, roundsOf(room, more)];
  assert.equal(claimed[1].conjuredSpent, 1, 'one conjured round, all its record holds');
  assert.equal(claimed[1].spent, 0, 'a conjured claim past its own never spends a real round');
  assert.deepEqual(usesOf(more), { [SKILLS.Archery]: 1, [SKILLS.CriticalStrike]: 1 });
  assert.equal(room.shots.loose(more, shotAt(2, more, [-6, 1.6, 0]), 3000).data.summoned, false, 'its real rounds still stand');
});

test('rounds: a Volley that pays nothing earns nothing', () => {
  const room = roomOf();
  const seat = seatAt([0, 0, 0], [volleyBow()]);
  assert.ok(room.shots.loose(seat, volleyAt(1, [-8, 0, -8], 0b101), 1000), 'still flown');
  assert.deepEqual(usesOf(seat), {});
  assert.equal(seat.events.sw, 0);
});

test('rounds: a real shaft that ends on a wall stays there, and comes back when its own body is within reach of it', () => {
  const room = roomOf();
  const seat = seatAt([-15, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5), quiverOf(1)]);
  const feet = [-15, 0, 0];
  const bodies = [{ seat, feet, height: 1.8 }];
  assert.equal(room.shots.loose(seat, shotAt(1, seat, [10, 1.6, 0]), room.nowMs).data.summoned, false, 'its one real round');
  fly(room, bodies);
  const s = roundsOf(room, seat);
  assert.equal(s.stuck.length, 1, 'stuck in the wall at x 3');
  const at = s.stuck[0];
  assert.ok(Math.abs(at[0] - 3) < 0.5, `on the wall: ${at}`);
  assert.equal(room.shots.loose(seat, shotAt(2, seat, [10, 1.6, 0]), room.nowMs + 1000).data.summoned, true, 'past its rounds');
  room.nowMs += 1000;
  fly(room, bodies);
  assert.equal(s.stuck.length, 1, 'a shot past the count is flown as conjured and never sticks');

  const other = seatAt([0, 0, 0], []);
  room.shots.step(TICK_S, [...bodies, { seat: other, feet: [...at], height: 1.8 }]);
  assert.equal(s.stuck.length, 1, "another character's body takes none");
  feet.splice(0, 3, at[0] - (ACT_REACH_M + 0.1), at[1], at[2]);
  room.shots.step(TICK_S, bodies);
  assert.equal(s.stuck.length, 1, 'past reach');
  const joinAgain = () => (seat.sheet = Object.assign(stockSheet(), { servedPlayer: true, _online: true, items: [seat.sheet.items[0]] }));
  joinAgain();
  feet.splice(0, 3, at[0] - (ACT_REACH_M - 0.1), at[1], at[2]);
  room.shots.step(TICK_S, bodies);
  assert.equal(s.stuck.length, 0, 'within reach, taken back on the sheet it joined again with');
  assert.equal(room.shots.stuckKeys.size, 0, 'the room looks at no one');
  room.nowMs += 1000;
  assert.equal(room.shots.loose(seat, shotAt(3, seat, [10, 1.6, 0]), room.nowMs).data.summoned, false, 'a real round again');

  feet.splice(0, 3, -15, 0, 0);
  fly(room, bodies);
  assert.equal(s.stuck.length, 1, 'stuck again');
  joinAgain();
  room.nowMs += 1000;
  assert.equal(room.shots.loose(seat, shotAt(4, seat, [10, 1.6, 0]), room.nowMs).data.summoned, true, 'the sheet joined again holds no arrow');
  fly(room, bodies);
  assert.equal(s.stuck.length, 1, 'its shaft in the wall stays');
  feet.splice(0, 3, ...at);
  room.shots.step(TICK_S, bodies);
  room.nowMs += 1000;
  assert.equal(room.shots.loose(seat, shotAt(5, seat, [10, 1.6, 0]), room.nowMs).data.summoned, false, 'and is a round once taken back');

  const given = seatAt([-15, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5)]);
  room.shots.gained(given, 1);
  assert.equal(room.shots.loose(given, shotAt(1, given, [10, 1.6, 0]), room.nowMs).data.summoned, false, 'a round the room granted before the first shot');

});

test("rounds: a conjured shaft and a gun's pellet never stick, and a seat keeps its newest STUCK_ARROWS_MAX", () => {
  const room = roomOf();
  const archer = seatAt([-15, 0, 0], [createWeapon(LONG_BOW, 0, () => 0.5), quiverOf(1, true)]);
  const gunner = seatAt([-15, 0, 2], [createPistolet(), createPellets(3)]);
  const conjured = room.shots.loose(archer, readGsShot({ ...rawShot(archer), s: 1 }), room.nowMs);
  assert.equal(conjured.data.summoned, true, 'a conjured round, as the client says');
  assert.equal(roundsOf(room, archer).conjuredSpent, 1);
  const pellet = room.shots.loose(gunner, shotAt(1, gunner, [10, 1.6, 2], [PISTOLET, 4]), room.nowMs);
  assert.equal(pellet.data.summoned, false, 'a real pellet');
  fly(room, []);
  assert.equal(room.shots.stuckKeys.size, 0);

  const many = seatAt([-15, 0, 0], []);
  for (let i = 0; i < STUCK_ARROWS_MAX + 5; i++) room.shots._stuck({ data: { seat: many } }, [3, 1, -10 + i * 0.1]);
  const s = roundsOf(room, many);
  assert.equal(s.stuck.length, STUCK_ARROWS_MAX);
  assert.equal(s.stuck[0][2], -10 + 5 * 0.1, 'the oldest let go');
  room.shots.step(TICK_S, [{ seat: many, feet: [0, 0, -8], height: 1.8 }]);
  assert.equal(s.kept, STUCK_ARROWS_MAX, 'each taken back is a real round');
  room.shots._stuck({ data: { seat: Object.assign(seatAt([0, 0, 0], []), { left: true }) } }, [3, 1, 0]);
  assert.equal(room.shots.stuckKeys.size, 0, 'a seat that left leaves none');
});

/** The wire frame of a shot at the wall from the seat's eye. */
function rawShot(seat) {
  const o = seat.shadow.motor.eye;
  const d = [10 - o[0], 0, 0 - o[2]];
  const l = Math.hypot(d[0], d[1], d[2]);
  return { t: 'shot', n: 1, o, d: d.map((v) => v / l), dr: 1000, w: [LONG_BOW, 0] };
}

test('rounds: a Volley whose shafts its page flies pays every round as its first shaft is told, conjured from their own allowance, on one credit', () => {
  const room = roomOf();
  // a held foe's body: a shaft that met it lands nothing, so the room needs no foe to roll on
  room.rest.set(4, { i: 4, enc: true, led: true, dead: true, ai: { feet: [0, 0, -9] } });
  const seat = seatAt([0, 0, 0], [volleyBow(), quiverOf(3), quiverOf(2, true)]);
  const sent = [];
  seat.send = (f) => sent.push(f);
  const shaft = (n, k) => readGsShot({ t: 'shot', n, o: [0, 1, -9], d: [0, -1, 0], dr: 0, w: [LONG_BOW, 0], on: 4, tc: { i: 'volley', v: 1, k, n: 6, m: 0b11 } });
  assert.equal(room.shots.loose(seat, shaft(1, 3), 1000), true);
  const s = roundsOf(room, seat);
  assert.deepEqual(s.volley.rounds, ['conjured', 'conjured', 'real', 'real', 'real', null], 'two conjured as named, three real, one past the count');
  assert.deepEqual([s.spent, s.conjuredSpent], [3, 2]);
  assert.deepEqual(usesOf(seat), { [SKILLS.Archery]: 5, [SKILLS.CriticalStrike]: 5 }, 'a use for each of the five paid');
  assert.equal(seat.events.sw, 1, 'on one credit');
  // the shafts that follow pay nothing more and earn nothing more
  assert.equal(room.shots.loose(seat, shaft(2, 0), 1100), true);
  assert.equal(room.shots.loose(seat, shaft(3, 5), 1200), true);
  assert.deepEqual([s.spent, s.conjuredSpent, seat.events.sw, sent.map((f) => [f.sh, f.d])], [3, 2, 1, [[1, 0], [2, 0], [3, 0]]]);
  assert.deepEqual(usesOf(seat), { [SKILLS.Archery]: 5, [SKILLS.CriticalStrike]: 5 });
});
