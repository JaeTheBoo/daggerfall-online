// The road's cell as a seat (server/src/homeSeats.js): a realm character's pose in a world cell's room tells its home
// the cell it stands in, from the socket whose cover holds it, once a change and at most once each SEAT_CELL_MS. A
// tell names the cell the socket told before, which the home lets go, and the socket's leave unseats the cell it
// told. The home keeps the cell of each socket the page holds, and a journey sets out from the one that holds its
// origin. Each map pixel a pose stands in is told as well, for its gathering nodes. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { tellCell, tellSeat, seatFor, seatHoldingPixel, seatRoomOk, cellSeatOk, SEAT_CELL_MS, SEAT_CELLS_MAX } from '../../server/src/homeSeats.js';
import { cellRoomOfWire, PIXEL_UNITS } from '../../src/net/wire.js';
import { nodeAt } from '../../src/net/cellTree.js';
import { inCover } from '../../server/src/cellNodes.js';

const CI = 'r0123456789abcdef0123';

/** A relay room whose homes write down every seat they are told, and apart from them each map pixel stood in. */
function relay() {
  const asks = /** @type {any[]} */ ([]);
  const stands = /** @type {any[]} */ ([]);
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: 'vault-key',
    CHARACTERS: {
      idFromName: (/** @type {string} */ n) => n,
      get: (/** @type {string} */ n) => ({
        fetch: async (/** @type {Request} */ req) => {
          const told = { ci: n, ...(await req.json()) };
          (told.t === 'stand' ? stands : asks).push(told);
          return Response.json({ ok: true });
        },
      }),
    },
  };
  return { room: { env }, asks, stands };
}
/** The wire's pose at map pixel (px, py). @param {number} px @param {number} py */
const poseAt = (px, py) => ({ x: px * PIXEL_UNITS + 100, z: (499 - py) * PIXEL_UNITS + 100 });
const settle = () => new Promise((r) => setTimeout(r, 0));

for (const [where, px, py, cell] of /** @type {const} */ ([
  ['in the Bay', 50, 70, 'world:3,4'],
  ['past the Bay, west', -40, 70, 'world:-3,4'],
  ['past the Bay, north', 50, -20, 'world:3,-2'],
])) {
  test(`cell seats ${where}: the pose's cell is told once, a change waits SEAT_CELL_MS and names the cell before it, the leave unseats it (mutants: cell seat)`, async () => {
    const { room, asks } = relay();
    const ws = {};
    const [cx, cy] = cell.slice(6).split(',').map(Number);
    // a coarse node's socket covers four cells a side: its pose walks between them in the one room
    const a = { key: cell, nd: nodeAt(2, cx, cy), ci: CI };
    const west = cellRoomOfWire(poseAt(px - 16, py).x, poseAt(px - 16, py).z);
    assert.equal(cellRoomOfWire(poseAt(px, py).x, poseAt(px, py).z), cell, 'the pose stands in the cell');
    assert.notEqual(west, cell);
    tellCell(room, ws, a, poseAt(px, py), 1000);
    tellCell(room, ws, a, poseAt(px, py), 1500);
    await settle();
    assert.deepEqual(asks, [{ ci: CI, t: 'seat', room: cell, on: true }], 'one ask for the cell, none for the same cell again');
    tellCell(room, ws, a, poseAt(px - 16, py), 1000 + SEAT_CELL_MS - 1);
    await settle();
    assert.equal(asks.length, 1, 'a change within the wait is not told');
    tellCell(room, ws, a, poseAt(px - 16, py), 1000 + SEAT_CELL_MS);
    await settle();
    assert.deepEqual(asks.at(-1), { ci: CI, t: 'seat', room: west, on: true, was: cell }, 'past the wait, the cell it stands in now is told, with the cell it leaves');
    tellCell(room, ws, a, poseAt(px - 16, py), 1000 + 3 * SEAT_CELL_MS);
    await settle();
    assert.equal(asks.length, 2, 'a page standing in its cell tells it no more, however long it stands');
    tellCell(room, ws, a, poseAt(px + 160, py), 1000 + 4 * SEAT_CELL_MS);
    await settle();
    assert.equal(asks.length, 2, 'a cell outside the cover is never told');
    tellSeat(room, a, false, ws);
    await settle();
    assert.deepEqual(asks.at(-1), { ci: CI, t: 'seat', room: west, on: false }, 'the leave unseats the cell the socket told last');
    tellSeat(room, a, false, ws);
    await settle();
    assert.equal(asks.length, 3, 'once');
  });
}

for (const [where, py] of /** @type {const} */ ([['in the Bay', 70], ['past the Bay, north', -20]])) {
  test(`cell seats ${where}: two sockets side by side each keep the cell they told, so a player who walks back needs no tell (mutants: the other socket's cell let go)`, async () => {
    const { room, asks } = relay();
    const [s1, s2] = [{}, {}];
    const A = cellRoomOfWire(poseAt(50, py).x, poseAt(50, py).z);
    const B = cellRoomOfWire(poseAt(66, py).x, poseAt(66, py).z);
    const [ax, ay] = A.slice(6).split(',').map(Number);
    const [bx, by] = B.slice(6).split(',').map(Number);
    // two coarse nodes side by side: the page's primary socket in each, the other kept open as its halo
    const a1 = { key: A, nd: nodeAt(2, ax, ay), ci: CI };
    const a2 = { key: B, nd: nodeAt(2, bx, by), ci: CI };
    assert.ok(inCover(a1, A) && !inCover(a1, B) && inCover(a2, B) && !inCover(a2, A), 'each node covers its own cell alone');
    tellCell(room, s1, a1, poseAt(50, py), 1000);
    tellCell(room, s1, a1, poseAt(66, py), 1100);
    tellCell(room, s2, a2, poseAt(66, py), 1100);
    await settle();
    assert.deepEqual(asks.map((x) => [x.room, x.on, x.was]), [[A, true, undefined], [B, true, undefined]], 'each node tells its own cell, and names no cell of the other');
    // back into A, alone: the first socket hears a pose at last, and the home holds its cell already
    tellCell(room, s1, a1, poseAt(50, py), 1000 + 3 * SEAT_CELL_MS);
    tellCell(room, s2, a2, poseAt(50, py), 1000 + 3 * SEAT_CELL_MS);
    await settle();
    assert.equal(asks.length, 2, 'nothing more is told');
    tellSeat(room, a2, false, s2);
    await settle();
    assert.deepEqual(asks.at(-1), { ci: CI, t: 'seat', room: B, on: false }, 'the other socket unseats only the cell it told');
  });

  test(`cell seats ${where}: a cell crossed within the wait is told by the next pose past it, and a crossing undone tells nothing (mutants: the wait)`, async () => {
    const { room, asks } = relay();
    const ws = {};
    const A = cellRoomOfWire(poseAt(50, py).x, poseAt(50, py).z);
    const W = cellRoomOfWire(poseAt(34, py).x, poseAt(34, py).z);
    const [ax, ay] = A.slice(6).split(',').map(Number);
    const a = { key: A, nd: nodeAt(2, ax, ay), ci: CI };
    assert.ok(W !== A && inCover(a, W), 'the next cell west, in the same node');
    tellCell(room, ws, a, poseAt(50, py), 1000);
    tellCell(room, ws, a, poseAt(34, py), 1500);
    await settle();
    assert.deepEqual(asks.map((x) => x.room), [A], 'nothing within the wait');
    // the page says its place before an act that reads it: that pose, past the wait, tells the cell
    tellCell(room, ws, a, poseAt(34, py), 1000 + SEAT_CELL_MS);
    await settle();
    assert.deepEqual(asks.at(-1), { ci: CI, t: 'seat', room: W, on: true, was: A });
    const t0 = 1000 + 6 * SEAT_CELL_MS;
    tellCell(room, ws, a, poseAt(50, py), t0);
    tellCell(room, ws, a, poseAt(34, py), t0 + 100);
    tellCell(room, ws, a, poseAt(50, py), t0 + 200);
    tellCell(room, ws, a, poseAt(50, py), t0 + 2 * SEAT_CELL_MS);
    await settle();
    assert.deepEqual(asks.map((x) => x.room), [A, W, A], 'a crossing undone within the wait');
  });
}

for (const [where, px, py] of /** @type {const} */ ([['in the Bay', 50, 70], ['past the Bay, west', -40, 70], ['past the Bay, north', 50, -20]])) {
  test(`stood pixels ${where}: each map pixel a pose stands in is told once, a change waits SEAT_CELL_MS, and a pixel outside the cover is never told (mutants: stand tell)`, async () => {
    const { room, stands } = relay();
    const ws = {};
    const cell = cellRoomOfWire(poseAt(px, py).x, poseAt(px, py).z);
    const [cx, cy] = cell.slice(6).split(',').map(Number);
    const a = { key: cell, nd: nodeAt(2, cx, cy), ci: CI };
    tellCell(room, ws, a, poseAt(px, py), 1000);
    tellCell(room, ws, a, poseAt(px, py), 1000 + 5 * SEAT_CELL_MS);
    await settle();
    assert.deepEqual(stands, [{ ci: CI, t: 'stand', at: [px, py] }], 'one tell for the pixel, however long the pose stands in it');
    // the next pixel east is in the same cell: no seat changes, but the pixel is told
    tellCell(room, ws, a, poseAt(px + 1, py), 1000 + 5 * SEAT_CELL_MS + 1);
    await settle();
    assert.deepEqual(stands.at(-1), { ci: CI, t: 'stand', at: [px + 1, py] }, 'a new pixel inside the cell is told');
    tellCell(room, ws, a, poseAt(px + 2, py), 1000 + 6 * SEAT_CELL_MS);
    await settle();
    assert.equal(stands.length, 2, 'a change within the wait is not told');
    tellCell(room, ws, a, poseAt(px + 2, py), 1000 + 6 * SEAT_CELL_MS + 1);
    await settle();
    assert.deepEqual(stands.at(-1), { ci: CI, t: 'stand', at: [px + 2, py] }, 'the pixel stood in after the wait is told');
    tellCell(room, ws, a, poseAt(px + 160, py), 1000 + 9 * SEAT_CELL_MS);
    await settle();
    assert.equal(stands.length, 3, 'a pixel outside the cover is never told');
    tellCell(room, ws, { ...a, ci: 'not a realm character' }, poseAt(px + 3, py), 1000 + 12 * SEAT_CELL_MS);
    await settle();
    assert.equal(stands.length, 3, 'a socket of no realm character tells no home');
  });
}

test("cell seats: a ping that reaches the room is answered and tells nothing: the runtime answers the page's ping in the room's sleep", () => {
  const relaySrc = readFileSync(new URL('../../server/src/index.js', import.meta.url), 'utf8');
  assert.match(relaySrc, /if \(m\.t === 'ping'\) \{ this\._send\(ws, '\{"t":"pong"\}'\); return; \}/);
  assert.match(relaySrc, /if \(posed\) tellCell\(this, ws, a, m\.p, now\);/, 'a pose is what tells the cell');
});

test('cell seats: a cell socket tells nothing as it sits down, a halo socket never tells, a page with no realm character tells nothing', async () => {
  const { room, asks } = relay();
  tellSeat(room, { key: 'world:3,4', ci: CI }, true, {});
  tellCell(room, {}, { key: 'world:4,4', ci: CI }, poseAt(50, 70), 1000);
  tellCell(room, {}, { key: 'world:3,4', ci: 'guest' }, poseAt(50, 70), 1000);
  tellCell(room, {}, { key: 'town:Daggerfall', ci: CI }, poseAt(50, 70), 1000);
  tellSeat(room, { key: 'town:Daggerfall', ci: CI }, true, {});
  await settle();
  assert.deepEqual(asks, [{ ci: CI, t: 'seat', room: 'town:Daggerfall', on: true }]);
});

test("cell seats: a seat's kind reads the newest room of its kind, a cell one of them, past the Bay too", () => {
  const rooms = ['town:Daggerfall', 'interior:m12.3', 'world:-3,4'];
  assert.equal(seatFor(rooms, 'town'), 'interior:m12.3');
  assert.equal(seatFor(rooms, 'building'), 'interior:m12.3');
  assert.equal(seatFor(rooms, 'indoors'), 'interior:m12.3');
  assert.equal(seatFor(rooms, 'any'), 'world:-3,4');
  assert.equal(seatFor(rooms, 'street'), 'world:-3,4', "a town's street is the road's cell");
  assert.equal(seatFor(['world:3,4', 'interior:m12.3'], 'street'), 'interior:m12.3');
  assert.equal(seatFor(['world:3,4', 'dungeon:m7'], 'street'), 'world:3,4', 'a dungeon is no street');
  assert.equal(seatFor(['world:3,4'], 'town'), null);
  assert.equal(seatFor(rooms, 'nowhere'), null);
  assert.ok(cellSeatOk('world:-3,-4') && seatRoomOk('world:-3,-4') && !cellSeatOk('town:Daggerfall') && !seatRoomOk('chat:x'));
});

test("cell seats: a journey sets out from the seated cell that holds its origin, on the road alone; else from the newest seat (mutants: the origin's cell unread; a place overridden)", () => {
  // the page holds two sockets on the road: the home keeps each one's cell, the newest last
  const road = ['town:Daggerfall', 'world:3,4', 'world:4,4'];
  assert.equal(seatHoldingPixel(road, [50, 70]), 'world:3,4', 'the older cell holds the origin');
  assert.equal(seatHoldingPixel(road, [66, 70]), 'world:4,4');
  assert.equal(seatHoldingPixel(road, [-40, 70]), 'world:4,4', 'an origin in no seated cell: the newest, which the judge asks again on');
  assert.equal(seatHoldingPixel(['world:-3,4', 'world:3,-2'], [-40, 70]), 'world:-3,4', 'past the Bay');
  for (const o of [null, undefined, [50], [50.5, 70], ['50', 70], 'x']) assert.equal(seatHoldingPixel(road, o), 'world:4,4', JSON.stringify(o));
  // in a town the newest seat is the place: a cell the page left its socket open in never stands over it
  assert.equal(seatHoldingPixel(['world:3,4', 'town:Daggerfall'], [50, 70]), 'town:Daggerfall');
  assert.equal(seatHoldingPixel([], [50, 70]), null);
  // the watch's acts read a street the same way: the cell that holds the page's pixel, never a dungeon
  assert.equal(seatHoldingPixel(road, [50, 70], 'street'), 'world:3,4');
  assert.equal(seatHoldingPixel(['world:-3,4', 'world:3,-2'], [-40, 70], 'street'), 'world:-3,4', 'a street past the Bay');
  assert.equal(seatHoldingPixel(['world:3,4', 'interior:m12.3'], [50, 70], 'street'), 'interior:m12.3', 'in a building the building');
  assert.equal(seatHoldingPixel(['dungeon:m7'], [50, 70], 'street'), null);
  assert.ok(SEAT_CELLS_MAX >= 2, 'room for the page\'s own cell and a neighbour\'s');
});
