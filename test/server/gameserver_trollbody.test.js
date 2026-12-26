// @ts-check
// A Troll its page runs gets up again unless a spell burns its body, so on the game server its fall is no kill yet
// (game-server/src/killPay.js): the kill is told, once, as a seat's missile burns the body, and a body that rose is told
// nothing. A quest's Troll, a world event's and a dungeon's own count as they fall.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readGsCast, spellKey } from '../../src/net/gsWire.js';
import { applySpell } from '../../src/systems/effects.js';
import { EXPLOSION_RADIUS } from '../../src/systems/spellcast.js';
import { TROLL_BODY_MIDDLE_M } from '../../src/systems/enemyExpansion/trollBody.js';
import { fieldLevel } from '../../game-server/src/levels.js';
import { BALANCE_LINE } from '../../game-server/src/balanceLog.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { bodyRises } from '../../game-server/src/killPay.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { ROUND_MS } from '../../game-server/src/spells.js';
import { caster, castOf, EYE, files, fly, fx, room as walledRoom, skip } from './spellRoom.mjs';

const TROLL = 272;
const RAT = 0;
const HERE = [40000, 12, 90000];
/** The highest roll, which no save and no chance passes. */
const NO_SAVE = () => 0.99;
/** Effect type 4, sub type 0: a missile's damage to health, all of it as it lands. */
const BOLT = { name: 'Bolt', element: 4, rangeType: 2, custom: true, effects: [fx(4, 0, { durationBase: 0 })] };
const BLAST = { ...BOLT, name: 'Blast', rangeType: 4 };
const TOUCH = { ...BOLT, name: 'Touch', rangeType: 1 };
/** Nothing as it lands beyond a paralysis: a missile that does a body no harm. */
const STILL = { name: 'Still', element: 4, rangeType: 2, custom: true, effects: [fx(0, -1, { durationBase: 5 })] };

/** A seat at `pos` that plays a realm character on its record, whose home's events land in `heard`. */
function player(/** @type {number[]} */ pos, /** @type {string} */ account, /** @type {any[]} */ heard, /** @type {Map<any, any>|null} */ store = null) {
  const seat = /** @type {any} */ (caster(pos, [BOLT, BLAST, TOUCH, STILL], `rid-${account}`));
  Object.assign(seat, { account, name: account, level: 7, ci: `r${account.slice(-1).repeat(20)}`, sheetFrom: 'record' });
  openSeatEvents(seat, (event) => heard.push(event), store);
  return seat;
}

/** A cell's room with the seats of `accounts` in it, and what their homes heard. */
async function cell(accounts = ['acct-a'], store = null) {
  const lines = /** @type {string[]} */ ([]);
  const heard = /** @type {any[]} */ ([]);
  const foes = /** @type {any} */ (new RoomFoes({ level: fieldLevel(files, 'world:12,27'), log: (/** @type {string} */ line) => lines.push(line), rolls: NO_SAVE }));
  await foes.stand(5);
  const seats = accounts.map((account) => player(HERE, account, heard, store));
  foes.bodies = seats.map((seat) => ({ seat, feet: seat.shadow.motor.pos }));
  foes.nowMs = 1000;
  const kills = () => heard.filter((event) => event.k === 'kill');
  const burns = () => lines.filter((line) => line.startsWith(BALANCE_LINE)).map((line) => JSON.parse(line.slice(BALANCE_LINE.length))).filter((line) => line.kind === 'burn');
  return { foes, seats, heard, kills, burns, lines };
}

/** The held foe `seat`'s page asks for as its number `n`, `dx` metres from it. */
const stand = (/** @type {any} */ foes, /** @type {any} */ seat, n = 1, dx = 20, more = {}) =>
  foes.askStand(seat, { n, t: TROLL, p: [HERE[0] + dx, HERE[1], HERE[2]], y: null, gender: 'unspecified', passive: false, led: true, ...more }, 1000).stood;

/** `seat` fells `foe` with one blow. */
function fell(/** @type {any} */ foes, /** @type {any} */ seat, /** @type {any} */ foe, nowMs = 2000) {
  foes.nowMs = nowMs;
  foes._land(foe, seat, 100_000, nowMs);
  assert.equal(foe.dead, true);
}

let casts = 0;
/** `seat`'s page says its missile of `spell` met the held foes `on`; each cast comes long after the last. */
function reached(/** @type {any} */ foes, /** @type {any} */ seat, /** @type {any} */ spell, /** @type {any[]} */ on) {
  casts++;
  foes.nowMs = 3000 + casts * 20;
  const frame = readGsCast({ t: 'cast', n: casts, k: seat.sheet.spells.indexOf(spell), h: spellKey(spell), d: [0, 0, 1], on: on.map((foe) => foe.i) });
  return foes.spells.cast(seat, frame, 100_000 * casts);
}

test('a held Troll that falls pays nothing, and pays its feller once as a bolt burns its body', { skip }, async () => {
  const { foes, seats: [ann], kills, burns } = await cell();
  const healed = /** @type {any[]} */ ([]);
  foes.vitals.killed = (/** @type {any} */ seat) => healed.push(seat);
  const troll = await stand(foes, ann);
  fell(foes, ann, troll);
  assert.deepEqual([kills(), healed, burns()], [[], [], []], 'its fall is no kill yet');
  assert.equal(foes._record(troll, foes.nowMs, true).bu, undefined);
  assert.deepEqual(reached(foes, ann, BOLT, [troll]), { landed: 1 });
  assert.deepEqual(kills().map((event) => [event.ci, event.t, event.as]), [[ann.ci, TROLL, undefined]]);
  assert.deepEqual([healed, foes._record(troll, foes.nowMs, true).bu], [[ann], 1], 'and the powers that answer a kill answer it now');
  const [burn] = burns();
  assert.deepEqual([burns().length, burn.killer.name, burn.burner, burn.foe.kind], [1, 'acct-a', 'acct-a', 'Troll']);
  assert.ok(burn.pays.renown > 0);
  // a burnt body takes no more spells, and pays no more
  assert.deepEqual(reached(foes, ann, BOLT, [troll]), { landed: 0 });
  assert.equal(kills().length, 1);
});

test('a Troll whose body rises pays nothing, and neither does the next until it burns', { skip }, async () => {
  const { foes, seats: [ann], kills } = await cell();
  const first = await stand(foes, ann, 1);
  fell(foes, ann, first);
  foes.ledGone(ann, { i: first.i });
  assert.deepEqual(reached(foes, ann, BOLT, [first]), { landed: 0 }, 'the body its page took away');
  const risen = await stand(foes, ann, 2);
  fell(foes, ann, risen, 9000);
  assert.deepEqual(kills(), []);
  reached(foes, ann, BLAST, [risen]);
  assert.equal(kills().length, 1);
});

test('only a missile that harms burns a body', { skip }, async () => {
  const { foes, seats: [ann], kills } = await cell();
  const troll = await stand(foes, ann);
  fell(foes, ann, troll);
  assert.deepEqual(reached(foes, ann, TOUCH, [troll]), { landed: 0 });
  assert.deepEqual(reached(foes, ann, STILL, [troll]), { landed: 1 });
  assert.equal(foes._land(troll, ann, 100, 4000), 0, 'and no weapon meets one');
  assert.deepEqual([kills(), troll.down.burnt], [[], false]);
  // one past a missile's whole flight, though the page names it
  ann.shadow.motor.pos[0] += 5000;
  assert.deepEqual(reached(foes, ann, BOLT, [troll]), { landed: 0 });
  assert.equal(troll.down.burnt, false);
});

test('a mate who burns the body leaves the kill to its feller, and is paid as one who fought it', { skip }, async () => {
  const { foes, seats: [ann, bob], kills, burns } = await cell(['acct-a', 'acct-b', 'acct-c']);
  const troll = await stand(foes, ann);
  fell(foes, ann, troll);
  reached(foes, bob, BOLT, [troll]);
  assert.deepEqual(kills().map((event) => [event.ci, event.as]), [[ann.ci, undefined], [bob.ci, 1]]);
  assert.deepEqual([burns()[0].killer.name, burns()[0].burner], ['acct-a', 'acct-b']);
});

test('the burner has the kill of a Troll no seat felled, or whose feller left', { skip }, async () => {
  const { foes, seats: [ann, bob], kills } = await cell(['acct-a', 'acct-b']);
  const byFoe = await stand(foes, ann, 1);
  fell(foes, null, byFoe);
  reached(foes, bob, BOLT, [byFoe]);
  assert.deepEqual(kills().map((event) => [event.ci, event.as]), [[bob.ci, undefined]]);
  const left = await stand(foes, bob, 2);
  fell(foes, ann, left);
  ann.left = true;
  foes.bodies = foes.bodies.filter((/** @type {any} */ body) => body.seat !== ann);
  reached(foes, bob, BOLT, [left]);
  assert.deepEqual(kills().slice(1).map((event) => [event.ci, event.as]), [[bob.ci, undefined]]);
});

test('a quest’s Troll and a world event’s count as they fall, and their bodies burn for no more', { skip }, async () => {
  const { foes, seats: [ann], kills } = await cell();
  for (const [n, mark] of [{ quest: true }, { evt: { k: 'star:1:2:3', r: 0 } }].entries()) {
    const troll = Object.assign(await stand(foes, ann, n + 1), mark);
    fell(foes, ann, troll);
    assert.equal(kills().length, n + 1, 'its quest or its event has it dead now');
    assert.deepEqual(reached(foes, ann, BOLT, [troll]), { landed: 1 });
    assert.equal(foes._record(troll, foes.nowMs, true).bu, 1, 'its body burns as any does');
    assert.equal(kills().length, n + 1);
  }
});

test('any other held foe pays as it falls, and so does a dungeon’s own Troll', { skip }, async () => {
  const { foes, seats: [ann], kills } = await cell();
  const rat = await stand(foes, ann, 1, 20, { t: RAT });
  fell(foes, ann, rat);
  assert.deepEqual([kills().length, rat.down], [1, undefined]);
  assert.deepEqual([bodyRises({ t: TROLL, led: true }), bodyRises({ t: TROLL }), bodyRises({ t: RAT, led: true })], [true, false, false]);
});

test('what lasts of a spell burns a body on a later round, unless its page took the body away', { skip }, async () => {
  // continuous damage to health: nothing as it lands on a save half made, and more on each round after
  const { foes, seats: [ann], kills } = await cell();
  const [burning, gone] = [await stand(foes, ann, 1), await stand(foes, ann, 2, 22)];
  for (const troll of [burning, gone]) {
    fell(foes, ann, troll);
    reached(foes, ann, STILL, [troll]);
    const { entity } = troll.down;
    applySpell({ ...BOLT, effects: [fx(1, 0, { durationBase: 5 })] }, 5, entity, { hurt() {} }, NO_SAVE, { entity: ann.sheet, sinks: {} });
    assert.ok(entity.activeEffects.length > 0 && entity.health === 1);
  }
  foes.ledGone(ann, { i: gone.i });
  foes.spells.step(foes.spells.roundAt, 0);
  assert.deepEqual([burning.down.burnt, gone.down.burnt, kills().length], [true, false, 1]);
  foes.spells.step(foes.spells.roundAt + 5 * ROUND_MS, 0);
  assert.deepEqual([kills().length, foes.spells.held.size], [1, 0]);
});

test('a Troll’s body gives nothing, down or burnt', { skip }, async () => {
  const { foes, seats: [ann] } = await cell();
  const troll = await stand(foes, ann);
  fell(foes, ann, troll);
  assert.equal(foes.loot.boxes.get(`enc:${troll.i}`).bare, true);
});

test('a body carried over a cell’s edge pays as it burns in the next', { skip }, async () => {
  const store = new Map();
  const first = await cell(['acct-a'], store);
  const [ann] = first.seats;
  const troll = await stand(first.foes, ann);
  fell(first.foes, ann, troll);
  first.foes.ledLeft(ann, true);
  assert.deepEqual([ann.events.carry.foes.length, ann.events.carry.foes[0].down], [1, true]);
  assert.deepEqual(structuredClone(ann.events.carry.foes), ann.events.carry.foes, 'plain data, for any thread');
  const next = await cell(['acct-a'], store);
  const [there] = next.seats;
  const body = await stand(next.foes, there, 1, 20, { carry: true });
  assert.deepEqual([body.dead, next.kills()], [true, []]);
  reached(next.foes, there, BOLT, [body]);
  assert.deepEqual([next.kills().length, body.down.burnt], [1, true]);
  // and a burnt one is carried as a body that is done
  next.foes.ledLeft(there, true);
  assert.equal(there.events.carry.foes[0]?.down, undefined);
});

/** A walled room where a dungeon's page stood a Troll loose: `led`, felled, its body at `at`. */
async function dungeonBody(/** @type {number[][]} */ at) {
  const { foes: room, used } = await walledRoom(at, NO_SAVE);
  const foes = /** @type {any} */ (room);
  const heard = /** @type {any[]} */ ([]);
  const ann = player([0, 0, -8], 'acct-a', heard);
  foes.bodies = [{ seat: ann, feet: ann.shadow.motor.pos }];
  foes.nowMs = 1000;
  const [body] = /** @type {any[]} */ (used);
  Object.assign(body, { t: TROLL, led: true, i: 900 });
  foes.rest.byId.set(body.i, body);
  fell(foes, ann, body);
  return { foes, used, ann, body, kills: () => heard.filter((event) => event.k === 'kill').length };
}

test('in a dungeon the server flies the missile: a bolt and a blast burn the body they meet, and a touch meets none', { skip }, async () => {
  for (const [spell, burnt] of /** @type {[any, boolean][]} */ ([[BOLT, true], [BLAST, true], [TOUCH, false]])) {
    const { foes, ann, body, kills } = await dungeonBody([[0, 0, 0]]);
    const aim = [body.ai.feet[0] - 0, TROLL_BODY_MIDDLE_M - EYE, body.ai.feet[2] + 8];
    foes.spells.cast(ann, castOf(ann, spell, null, 1, aim.map((v) => v / Math.hypot(...aim))), 200_000);
    fly(foes);
    assert.deepEqual([body.down.burnt, kills()], [burnt, burnt ? 1 : 0], spell.name);
  }
});

test('a blast that goes off on the foe beside a body leaves the body whole', { skip }, async () => {
  const { foes, used: [body, orc], ann, kills } = await dungeonBody([[0, 0, 0], [2.4, 0, 0]]);
  const aim = [orc.ai.feet[0], 1 - EYE, 8];
  foes.spells.cast(ann, castOf(ann, BLAST, null, 1, aim.map((v) => v / Math.hypot(...aim))), 200_000);
  fly(foes);
  assert.ok(orc.entity.health < 500);
  assert.ok(EXPLOSION_RADIUS > orc.ai.feet[0], 'the body lies within the blast');
  assert.deepEqual([body.down.burnt, kills()], [false, 0]);
});
