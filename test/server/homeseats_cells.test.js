// The road's cell as a seat (server/src/homeSeats.js): a realm character's pose in a world cell's room tells its home
// the cell it stands in, from the socket whose cover holds it, once a change and at most once each SEAT_CELL_MS; its
// leave unseats the cell it told. The home keeps one cell, the last told, beside its place rooms. In the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { tellCell, tellSeat, seatFor, seatRoomOk, cellSeatOk, SEAT_CELL_MS } from '../../server/src/homeSeats.js';
import { cellRoomOfWire, PIXEL_UNITS } from '../../src/net/wire.js';
import { nodeAt } from '../../src/net/cellTree.js';

const CI = 'r0123456789abcdef0123';

/** A relay room whose homes write down every ask they hear. */
function relay() {
  const asks = /** @type {any[]} */ ([]);
  const env = {
    CHAR_HOME: 'on',
    VAULT_KEY: 'vault-key',
    CHARACTERS: {
      idFromName: (/** @type {string} */ n) => n,
      get: (/** @type {string} */ n) => ({
        fetch: async (/** @type {Request} */ req) => {
          asks.push({ ci: n, ...(await req.json()) });
          return Response.json({ ok: true });
        },
      }),
    },
  };
  return { room: { env }, asks };
}
/** The wire's pose at map pixel (px, py). @param {number} px @param {number} py */
const poseAt = (px, py) => ({ x: px * PIXEL_UNITS + 100, z: (499 - py) * PIXEL_UNITS + 100 });
const settle = () => new Promise((r) => setTimeout(r, 0));

for (const [where, px, py, cell] of /** @type {const} */ ([
  ['in the Bay', 50, 70, 'world:3,4'],
  ['past the Bay, west', -40, 70, 'world:-3,4'],
  ['past the Bay, north', 50, -20, 'world:3,-2'],
])) {
  test(`cell seats ${where}: the pose's cell is told once, a change waits SEAT_CELL_MS, the leave unseats it (mutants: cell seat)`, async () => {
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
    assert.deepEqual(asks.at(-1), { ci: CI, t: 'seat', room: west, on: true }, 'past the wait, the cell it stands in now is told');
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
  assert.equal(seatFor(['world:3,4'], 'town'), null);
  assert.equal(seatFor(rooms, 'nowhere'), null);
  assert.ok(cellSeatOk('world:-3,-4') && seatRoomOk('world:-3,-4') && !cellSeatOk('town:Daggerfall') && !seatRoomOk('chat:x'));
});
