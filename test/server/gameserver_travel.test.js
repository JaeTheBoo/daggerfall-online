// A fast journey through the open world as the game server sees it. A long placement that ends on the line of the
// journey the body walks, within its pace, is a step of it (game-server/src/fieldBody.js _tripStep, seatTrip.js
// onTripLine). A body that moves lets its account ask a room with no walls for more foes in a window
// (restEncounters.js asksAllowed). The last two tests run a real room and a real seat.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { FieldBody, FIELD_PLACE_M, FIELD_SLACK_M, TRIP_CAUSE } from '../../game-server/src/fieldBody.js';
import { PlaceCauses } from '../../game-server/src/placeCause.js';
import { tripFrame, onTripLine } from '../../game-server/src/seatTrip.js';
import { carryIn } from '../../game-server/src/seatEvents.js';
import { stockSheet } from '../../game-server/src/character.js';
import { asksAllowed, ASKED_PER_WINDOW, LED_ASKED_PER_WINDOW, ASKED_WINDOW_MS, ASKED_RENEW_M, ASKED_MOVING_SETS, LED_ASKED_STANDING_MAX } from '../../game-server/src/restEncounters.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { RoomTable } from '../../game-server/src/rooms.js';
import { seatPlayer, seatFrame } from '../../game-server/src/seats.js';
import { JOURNEY_LANE_M } from '../../src/net/gsTripLaw.js';
import { ENCOUNTER_CULL_DISTANCE, MAX_ACTIVE_ENCOUNTER_FOES, WILD_PACK_MULT } from '../../src/scenes/exteriorFoes.js';

const CELL = 'world:12,27';
/** A spot of the Bay's cell, and one past the Bay, in the room's frame. */
const BAY = [10_000, 0, 21_800];
const PAST_BAY = [-100_000, 0, 50];
const RAT = 0;
const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);

/**
 * A cell's body under the pace law `law` and the placement law `place`, standing at `at`, whose journey's line
 * `on` says it is on.
 * @param {{ law?: string, place?: string, on?: boolean, at?: number[], pace?: number }} [o]
 */
function walker({ law = 'journey', place = 'log', on = true, at = BAY, pace = 1 } = {}) {
  const b = new FieldBody({ level: { roomKey: CELL, field: true } });
  const lines = [];
  const sheet = stockSheet();
  Object.assign(b, { cellPace: law, placeLaw: place, sheetOf: () => sheet, tripOn: () => on, tripOf: () => pace, said: (/** @type {string} */ l) => lines.push(l) });
  b.causes = new PlaceCauses({ level: { roomKey: CELL, field: true }, room: CELL, carry: {} });
  b.t = 1000;
  b.push({ frames: [[0.05, 0, 0, 1, 0, 0]], pos: [...at], anchor: true, at: b.t });
  b.step(b.t);
  return { b, lines };
}

/** The page places the body `dx` metres on along x, `ms` after its last batch. @param {FieldBody & { t: number }} b */
function placed(b, dx, ms) {
  b.t += ms;
  const pos = [b.told.pos[0] + dx, b.told.pos[1], b.told.pos[2]];
  b.push({ frames: [[ms / 1000, 0, 0, 1, 0, 0]], pos, anchor: true, at: b.t });
  b.step(b.t);
  return pos;
}

test('travel: a long placement on the line of the journey the body walks, within its pace, is a step of it; off the line or past the pace it is said', () => {
  for (const at of [BAY, PAST_BAY]) {
    const on = walker({ at });
    const to = placed(on.b, 25, 500);
    assert.deepEqual([on.b.caused, on.b.uncaused, on.lines, on.b.motor.pos[0]], [1, 0, [], to[0]], `a step of the journey at ${at}`);
    // a short placement is asked nothing, a journey or none
    placed(on.b, FIELD_PLACE_M, 50);
    assert.equal(on.b.caused, 1);
    // no journey walked: the same placement has no cause
    const off = walker({ at, on: false });
    placed(off.b, 25, 500);
    assert.deepEqual([off.b.caused, off.b.uncaused], [0, 1]);
    assert.match(off.lines[0], /^placed with no cause the server knows 25\.0 m at /);
    // on the line, but further than its pace carries the body since its last batch
    const fast = walker({ at });
    const most = fast.b.mps(fast.b.t + 500) * 0.5 + FIELD_SLACK_M;
    placed(fast.b, most + 1, 500);
    assert.deepEqual([fast.b.caused, fast.b.uncaused], [0, 1], `past ${most.toFixed(0)} m`);
    placed(fast.b, 25, 500);
    assert.deepEqual([fast.b.caused, fast.b.uncaused], [1, 1], 'and the next within it is a step again');
  }
  assert.equal(TRIP_CAUSE, 'trip');
});

test('travel: under GS_PLACES=on a journey’s step stands whole and is flagged nothing; past its pace it is held to it', () => {
  const flags = [];
  const on = walker({ place: 'on' });
  on.b.flagged = (why, m) => flags.push([why, m]);
  const to = placed(on.b, 25, 500);
  assert.deepEqual([on.b.motor.pos[0], on.b.far, flags], [to[0], 0, []]);
  const fast = walker({ place: 'on' });
  fast.b.flagged = (why, m) => flags.push([why, m]);
  const most = fast.b.mps(fast.b.t + 500) * 0.5 + FIELD_SLACK_M;
  const far = placed(fast.b, most * 2, 500);
  assert.deepEqual([fast.b.far, flags.map(([why]) => why)], [1, ['placed', 'speed']]);
  assert.ok(far[0] - fast.b.motor.pos[0] > most * 0.9, 'held to its pace');
});

test('travel: the own law asks a journey’s step no cause, its pace judges it; the log law’s measure of the own law judges it alike', () => {
  // the own law with the journey's pace counted along its line: the step is within it, and no cause is asked
  const paced = walker({ law: 'own', pace: 100 });
  placed(paced.b, 25, 500);
  assert.deepEqual([paced.b.caused, paced.b.uncaused, paced.b.far], [0, 0, 0]);
  // the own law at the character's own pace: a jump of 25 m in half a second is past it, and the journey is no cause
  const own = walker({ law: 'own' });
  placed(own.b, 25, 500);
  assert.deepEqual([own.b.caused, own.b.uncaused], [0, 1]);
  // the log law moves the body as the journey law, a step of the journey, and counts what the own law would hold:
  // under GS_PLACES=on, a jump past its own pace with no cause the own law knows
  const log = walker({ law: 'log', place: 'on' });
  placed(log.b, 25, 500);
  assert.deepEqual([log.b.caused, log.b.uncaused, log.b.far, log.b.dry.held], [1, 0, 0, 1]);
});

test('travel: a body walks its journey while one runs, on its line, alive and not held; past the Bay as in it', () => {
  for (const at of [BAY, PAST_BAY]) {
    const seat = { name: 'Rae', roomKey: CELL, events: { carry: carryIn({}) }, vitals: { dead: false }, shadow: { anchored: true, motor: { pos: [...at] }, held: () => false } };
    const rooms = new Map([[CELL, { level: { field: true } }]]);
    const ahead = [at[0] + 5000, at[2]];
    assert.equal(onTripLine(seat, 0, at), false, 'no journey named');
    tripFrame(rooms, seat, { t: 'trip', w: [ahead] });
    assert.equal(onTripLine(seat, 0, [at[0] + 2500, 0, at[2]]), true, 'halfway along its line');
    assert.equal(onTripLine(seat, 0, [at[0] + 2500, 0, at[2] + JOURNEY_LANE_M]), true, 'at the lane’s edge');
    assert.equal(onTripLine(seat, 0, [at[0] + 2500, 0, at[2] + JOURNEY_LANE_M + 1]), false, 'past it');
    seat.shadow.held = () => true;
    assert.equal(onTripLine(seat, 0, at), false, 'a held body');
    seat.shadow.held = () => false;
    seat.vitals.dead = true;
    assert.equal(onTripLine(seat, 0, at), false, 'a dead one');
    seat.vitals.dead = false;
    tripFrame(rooms, seat, { t: 'trip' });
    assert.equal(onTripLine(seat, 0, at), false, 'the journey over');
  }
});

test('travel: a room with no walls lets a body that moved ask for a whole standing set more each time it leaves its foes behind, up to ASKED_MOVING_SETS sets a window', () => {
  // the page lets its foes go this far behind its player, and the most it stands at once is the server's most
  assert.equal(ASKED_RENEW_M, ENCOUNTER_CULL_DISTANCE);
  assert.ok(LED_ASKED_STANDING_MAX >= MAX_ACTIVE_ENCOUNTER_FOES * WILD_PACK_MULT, 'a tiered ground’s pool fits');
  for (const at of [BAY, PAST_BAY]) {
    const asked = (dx) => [{ at: 0, feet: [...at] }, { at: 1, feet: [at[0] + dx / 2, 0, at[2]] }];
    const now = (dx) => [at[0] + dx, at[1], at[2]];
    assert.equal(asksAllowed(true, [], now(0)), LED_ASKED_PER_WINDOW, 'no ask yet');
    assert.equal(asksAllowed(true, asked(0), now(0)), LED_ASKED_PER_WINDOW, 'a body that stands still');
    assert.equal(asksAllowed(true, asked(0), now(ASKED_RENEW_M)), LED_ASKED_PER_WINDOW + LED_ASKED_STANDING_MAX);
    assert.equal(asksAllowed(true, asked(0), now(ASKED_RENEW_M / 2)), LED_ASKED_PER_WINDOW + LED_ASKED_STANDING_MAX / 2);
    const most = LED_ASKED_PER_WINDOW + ASKED_MOVING_SETS * LED_ASKED_STANDING_MAX;
    assert.equal(asksAllowed(true, asked(0), now(ASKED_MOVING_SETS * ASKED_RENEW_M)), most);
    assert.equal(asksAllowed(true, asked(0), now(100 * ASKED_RENEW_M)), most, 'a body placed 12 km on earns no more');
    assert.equal(asksAllowed(true, asked(0), [at[0], at[1] + 500, at[2]]), LED_ASKED_PER_WINDOW, 'a climb crosses no ground');
    assert.equal(asksAllowed(true, [{ at: 0, feet: null }, ...asked(0)], now(ASKED_RENEW_M)), LED_ASKED_PER_WINDOW + LED_ASKED_STANDING_MAX, 'from the first ask that knew where it stood');
    assert.equal(asksAllowed(true, asked(ASKED_RENEW_M), now(0)), LED_ASKED_PER_WINDOW, 'back where it began');
    assert.equal(asksAllowed(true, asked(0), null), LED_ASKED_PER_WINDOW, 'a body not told');
    assert.equal(asksAllowed(false, asked(0), now(10 * ASKED_RENEW_M)), ASKED_PER_WINDOW, 'a room with walls');
  }
});

test('travel: a room with no walls takes a moving body’s asks past the window’s own count, and refuses one that stands still', { skip }, async () => {
  const room = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await room.stand(5);
  const seat = { rid: 'rid-1', account: 'acct-1', ci: 'r0123456789abcdef0123', name: 'Rae', sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...BAY] } }, send: () => {} };
  let n = 0;
  const askAt = (ms) => room.askStand(seat, { n: ++n, t: RAT, p: [...seat.shadow.motor.pos], y: null, gender: 'unspecified', passive: false, led: true }, ms);
  /** Asks `count` foes at `ms`, each answered; each one stood is killed, so the standing count never refuses. */
  const asks = async (count, ms) => {
    const said = [];
    for (let k = 0; k < count; k++) {
      const a = askAt(ms);
      said.push(a.refused ?? 'stood');
      if (a.stood) await a.stood;
      for (const f of room.rest.values()) Object.assign(f, { dead: true, told: true, killedMs: ms });
    }
    return said;
  };
  assert.deepEqual(await asks(LED_ASKED_PER_WINDOW + 1, 1000), [...Array(LED_ASKED_PER_WINDOW).fill('stood'), 'too many asks'], 'standing still');
  seat.shadow.motor.pos[0] += ASKED_RENEW_M;
  assert.deepEqual(await asks(LED_ASKED_STANDING_MAX + 1, 2000), [...Array(LED_ASKED_STANDING_MAX).fill('stood'), 'too many asks'], `${ASKED_RENEW_M} m on`);
  // still there when the asks made before it moved age out: the window's first ask stood where it stands now
  assert.deepEqual(await asks(1, 1000 + ASKED_WINDOW_MS), ['too many asks'], 'the window kept its moving asks');
  assert.deepEqual(await asks(1, 2000 + ASKED_WINDOW_MS), ['stood'], 'and they age out too');
  // a body placed far on in a window earns ASKED_MOVING_SETS sets, however far: its page takes its foes down at will
  const later = 5000 + 2 * ASKED_WINDOW_MS;
  assert.deepEqual(await asks(1, later), ['stood']);
  seat.shadow.motor.pos[0] -= 10 * ASKED_RENEW_M;
  const most = LED_ASKED_PER_WINDOW + ASKED_MOVING_SETS * LED_ASKED_STANDING_MAX - 1;
  assert.deepEqual(await asks(most + 1, later + 1), [...Array(most).fill('stood'), 'too many asks'], `${10 * ASKED_RENEW_M} m on`);
});

test('travel: a real seat on a journey in a cell steps along its line without a word of a cause; with the journey over the same jump is said', { skip }, async () => {
  const lines = [];
  const rooms = new RoomTable({ placeOf: (key) => fieldLevel(files, key), log: (l) => lines.push(l) });
  let now = 1000;
  const conn = { send: () => {}, close: () => {}, open: () => true };
  const seat = seatPlayer({ rooms, conn, roomKey: CELL, who: { s: 'acct', n: 'Rae' }, hello: { tok: 't' }, log: (l) => lines.push(l), clock: () => now, foes: true });
  await seat.welcomed;
  const room = rooms.get(CELL);
  const say = (frame) => seatFrame(rooms, seat, JSON.stringify(frame));
  const at = [...BAY];
  say({ t: 'in', f: [[0.05, 0, 0, 1, 0, 0]], p: [...at] });
  room.step((now += 50));
  say({ t: 'trip', w: [[at[0] + 5000, at[2]]] });
  const jump = (dx) => {
    at[0] += dx;
    say({ t: 'in', f: [[0.5, 0, 0, 1, 0, 0]], p: [...at], anchor: true });
    room.step((now += 500));
  };
  jump(25);
  assert.deepEqual([seat.shadow.motor.pos[0], seat.shadow.caused, lines.filter((l) => /placed with no cause/.test(l))], [at[0], 1, []]);
  say({ t: 'trip' });
  jump(25);
  assert.deepEqual(lines.filter((l) => /placed with no cause/.test(l)), [`shadow: Rae in ${CELL} placed with no cause the server knows 25.0 m at ${at.map((v) => v.toFixed(1)).join(',')}`]);
});
