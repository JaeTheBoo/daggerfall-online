// @ts-check
// The card table a player places at home (src/world/card/homeCardTable.js): the author's model baked, a stool under every
// seat, every game's cards on the cloth and never on the rim, and where the decorator offers it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { bakePokerTable, listJson, CREDIT, OUT_JSON, SOURCE_MESH } from '../../../tools/bakePokerTable.mjs';
import {
  homeCardTableModel,
  homeTableFault,
  homeTableOf,
  isHomeCardTable,
  registerHomeCardTable,
  HOME_CARD_TABLE_ARCHIVE,
  HOME_CARD_TABLE_ENTRY,
  HOME_CARD_TABLE_MODEL,
  HOME_CARD_TABLE_RECORDS,
  HOME_TABLE_SCALE,
  HOME_TABLE_SEATS_DEG,
  HOME_TABLE_TOP,
} from '../../../src/world/card/homeCardTable.js';
import { cardTableSeats, tableFrame } from '../../../src/world/card/cardTables.js';
import { tablePlaces } from '../../../src/world/card/cardScene.js';
import { onTable } from '../../../src/world/card/cardHand.js';
import { iliacPlaces } from '../../../src/world/iliacCloth.js';
import { gambitPlaces } from '../../../src/world/gambitCloth.js';
import { customModelFor } from '../../../src/world/customModels.js';
import { vendorRecordCount } from '../../../src/systems/textureReplacement.js';
import { decorRoomEntries } from '../../../src/systems/decor/decorCatalogue.js';
import { standInRadius } from '../../../src/systems/decor/decorScan.js';
import { decorPieceOf, decorPrice } from '../../../src/net/decorLaw.js';
import { ILIAC_ROOM } from '../../../src/net/iliac/iliacHand.js';
import { CREDITS } from '../../../src/ui/credits.js';

/** @param {string} path */
const readText = (path) => readFileSync(new URL(`../../../${path}`, import.meta.url), 'utf8');
const TABLE = JSON.parse(readText(OUT_JSON));
const RADIANS = Math.PI / 180;

/** Where rooms stand in the world: a Bay room's frame, and one far past the Bay's edge. */
const ORIGINS = [
  [10, 1, 20],
  [812_345.5, 210.25, -655_120.75],
];
/** Turns a table may stand at, in degrees: square to the room, a little off, and on the diagonal. */
const TURNS = [0, 17, 45, 90, 200];
const SCALES = [HOME_TABLE_SCALE.least, 1, HOME_TABLE_SCALE.most];

/** A placed table. @param {object} [change] */
const placed = (change = {}) => ({
  id: 'table-one',
  model: HOME_CARD_TABLE_MODEL,
  flat: null,
  pos: [3, 0, -2],
  rot: [0, 0, 0],
  scale: 1,
  storage: false,
  station: null,
  ...change,
});

/** Every table the tests lay cards on, with its piece and the room's origin. */
const tables = ORIGINS.flatMap((origin) =>
  TURNS.flatMap((turn) =>
    SCALES.map((scale) => {
      const piece = placed({ rot: [turn, 0, 0], scale });
      const table = homeTableOf(piece, origin);
      assert.ok(table);
      return { piece, origin, table, seats: cardTableSeats(table, () => true), frame: tableFrame(table) };
    }),
  ),
);

/** Whether a point in the world lies over the table's green cloth, by the cloth's own triangles.
 *  @param {number[]} point @param {any} piece @param {number[]} origin */
function onFelt(point, piece, origin) {
  const [dx, dz] = [point[0] - origin[0] - piece.pos[0], point[2] - origin[2] - piece.pos[2]];
  const turn = piece.rot[0] * RADIANS;
  // the table's own frame: the world turned back by the piece's turn, at the model's own size
  const x = (dx * Math.cos(turn) - dz * Math.sin(turn)) / piece.scale;
  const z = (dx * Math.sin(turn) + dz * Math.cos(turn)) / piece.scale;
  for (let i = 0; i < TABLE.felt.length; i += 3) {
    const corners = [0, 1, 2].map((k) => TABLE.felt[i + k] * 3).map((at) => [TABLE.vertices[at], TABLE.vertices[at + 2]]);
    const sides = corners.map(([ax, az], k) => {
      const [bx, bz] = corners[(k + 1) % 3];
      return (bx - ax) * (z - az) - (bz - az) * (x - ax);
    });
    if (sides.every((side) => side >= -1e-6) || sides.every((side) => side <= 1e-6)) return true;
  }
  return false;
}

test("the committed table is the author's mesh baked, to the byte, and names its author, its license and what was changed", () => {
  const source = JSON.parse(readText(SOURCE_MESH));
  assert.equal(listJson(bakePokerTable(source)), readText(OUT_JSON), 'node tools/bakePokerTable.mjs');
  for (const file of [source, TABLE]) for (const [key, value] of Object.entries(CREDIT)) assert.equal(file[key], value);
  assert.ok(TABLE.changes.length > 0, 'the license asks for the changes to be named');
  const credit = CREDITS.builtOn.find((row) => row.link === CREDIT.link);
  assert.deepEqual([credit?.title, credit?.author], [CREDIT.title, CREDIT.author], 'credited on the About screen');
  assert.match(credit?.terms ?? '', /CC BY 4\.0/);
});

test('the model stands on the floor, every face looks out, and its cloth is level', () => {
  const model = homeCardTableModel();
  const corner = (/** @type {number} */ i) => [...model.positions.slice(i * 3, i * 3 + 3)];
  let lowest = Infinity;
  for (let i = 1; i < model.positions.length; i += 3) lowest = Math.min(lowest, model.positions[i]);
  assert.ok(Math.abs(lowest) < 1e-6, `its feet stand at ${lowest}`);
  for (let i = 0; i < model.indices.length; i += 3) {
    const [a, b, c] = [0, 1, 2].map((k) => corner(model.indices[i + k]));
    const u = b.map((value, k) => value - a[k]);
    const w = c.map((value, k) => value - a[k]);
    const face = [u[1] * w[2] - u[2] * w[1], u[2] * w[0] - u[0] * w[2], u[0] * w[1] - u[1] * w[0]];
    const normal = model.normals.slice(model.indices[i] * 3, model.indices[i] * 3 + 3);
    assert.ok(face[0] * normal[0] + face[1] * normal[1] + face[2] * normal[2] > 0, `triangle ${i / 3} faces its normal`);
  }
  const [wood, felt] = model.subMeshes;
  assert.deepEqual([wood.textureRecord, felt.textureRecord], [HOME_CARD_TABLE_RECORDS.wood, HOME_CARD_TABLE_RECORDS.felt]);
  assert.equal((wood.primitiveCount + felt.primitiveCount) * 3, model.indices.length, 'every triangle wears a picture');
  for (let i = felt.startIndex; i < felt.startIndex + felt.primitiveCount * 3; i++) {
    assert.ok(Math.abs(corner(i)[1] - HOME_TABLE_TOP) < 1e-6);
    assert.ok(model.normals[i * 3 + 1] > 0.999, 'the cloth faces up');
  }
});

test('six sit round it, each over a stool of the model and facing the middle, however it is turned and wherever its room is', () => {
  const model = homeCardTableModel();
  for (const { piece, origin, table, seats } of tables) {
    assert.equal(seats.length, HOME_TABLE_SEATS_DEG.length);
    const middle = piece.pos.map((value, axis) => value + origin[axis]);
    for (const seat of seats) {
      const [dx, dz] = [middle[0] - seat.feet[0], middle[2] - seat.feet[2]];
      const facing = (Math.sin(seat.yaw) * dx + Math.cos(seat.yaw) * dz) / Math.hypot(dx, dz);
      assert.ok(facing > 0.999, 'the sitter faces the middle');
    }
    const spots = table.spots;
    for (const spot of spots) {
      let under = Infinity;
      for (let i = 0; i < model.positions.length; i += 3) {
        const away = Math.hypot(model.positions[i] * piece.scale - spot.lx, model.positions[i + 2] * piece.scale - spot.lz);
        under = Math.min(under, away);
      }
      assert.ok(under < 0.3, `a stool stands under the seat, ${under} m off`);
    }
  }
});

test('a wall beside the table takes the seats behind it, and a table two cannot sit at has none', () => {
  const table = homeTableOf(placed(), [0, 0, 0]);
  const wallAt = (/** @type {number} */ x) => (/** @type {number[]} */ _from, /** @type {number[]} */ to) => to[0] < x;
  assert.equal(cardTableSeats(table, wallAt(3.5)).length, 4, 'the two to the right are behind the wall');
  assert.equal(cardTableSeats(table, () => false).length, 0);
});

test("Hold'em's cards, chips and board lie on the cloth, never on the rim", () => {
  for (const { piece, origin, seats, frame } of tables) {
    const places = tablePlaces(frame, seats, seats.map((_, i) => i));
    const spots = [
      ...places.seats.flatMap((seat) => [...seat.holes, seat.bet, seat.stack, seat.deck]),
      ...places.board,
      places.burn,
      places.muck,
      places.pot,
    ];
    for (const spot of spots) {
      assert.ok(onFelt(spot, piece, origin), `${spot} at a turn of ${piece.rot[0]} and a size of ${piece.scale}`);
      assert.ok(onTable(spot, frame), 'and the hand reads it as the cloth');
    }
  }
  const { frame, table } = tables[1];
  const rim = [table.aabb.max[0] - 0.05, frame.centre[1], frame.centre[2]];
  assert.equal(onTable(rim, frame), false, 'a chip let go over the rim is no bet');
});

test("Iliac Hand's holdings, sides and thrown cards lie on the cloth from every pair of chairs", () => {
  for (const { piece, origin, seats, frame } of tables) {
    for (const mine of seats) {
      for (const theirs of seats.filter((seat) => seat !== mine)) {
        const places = iliacPlaces(frame, mine.feet, theirs.feet);
        for (const player of [0, 1]) {
          assert.ok(onFelt(places.edge(player), piece, origin));
          for (const holding of [0, 1, 2]) {
            assert.ok(onFelt(places.holding(holding), piece, origin));
            assert.ok(onFelt(places.side(holding, player, ILIAC_ROOM - 1), piece, origin));
          }
        }
      }
    }
  }
});

test("The King's Gambit's board lies whole on the cloth from every chair, the same way for a chair that stands on the diagonal on every client", () => {
  for (const { piece, origin, seats, frame } of tables) {
    for (const seat of seats) {
      const board = gambitPlaces(frame, seat.feet);
      for (const corner of board.corners) assert.ok(onFelt(corner, piece, origin), `a corner at ${corner}`);
      assert.equal(board.end, false, 'nobody sits at an end of this table');
      const nudged = [seat.feet[0] + 0.002, seat.feet[1], seat.feet[2] - 0.002];
      assert.equal(gambitPlaces(frame, nudged).end, false, 'nor does a hair of rounding move them to one');
    }
  }
});

test('a table much bigger or smaller than it is made, or not level, seats nobody and says which', () => {
  assert.equal(homeTableFault(placed()), null);
  assert.equal(homeTableFault(placed({ scale: 1.5 })), 'size');
  assert.equal(homeTableFault(placed({ scale: 0.5 })), 'size');
  assert.equal(homeTableFault(placed({ rot: [40, 8, 0] })), 'lean');
  assert.equal(homeTableFault(placed({ rot: [40, 0, -8] })), 'lean');
  assert.equal(homeTableOf(placed({ scale: 1.5 }), [0, 0, 0]), null);
  assert.equal(isHomeCardTable(placed()), true);
  assert.equal(isHomeCardTable(placed({ storage: true })), false, 'one made a chest is a chest');
  assert.equal(isHomeCardTable(placed({ station: 'alchemy' })), false);
  assert.equal(isHomeCardTable(placed({ model: 41000 })), false);
  assert.equal(isHomeCardTable(null), false);
});

test('a table the service saved is the same card table when the room loads again, in the Bay and past it', () => {
  const kept = decorPieceOf(placed({ id: 'abcdefgh1234', rot: [30, 0, 0], scale: 1.05, paid: 212 }));
  assert.ok(kept, 'the service takes it');
  const loaded = decorPieceOf(JSON.parse(JSON.stringify(kept)));
  assert.equal(isHomeCardTable(loaded), true);
  for (const origin of ORIGINS) {
    const table = homeTableOf(/** @type {any} */ (loaded), origin);
    assert.deepEqual(table, homeTableOf(/** @type {any} */ (kept), origin));
    assert.equal(cardTableSeats(/** @type {any} */ (table), () => true).length, HOME_TABLE_SEATS_DEG.length);
  }
});

test('the decorator sells it for a room by its size, and never for a yard; its model and pictures stand on their doors', () => {
  registerHomeCardTable();
  assert.ok(customModelFor(HOME_CARD_TABLE_MODEL)?.positions.length);
  assert.equal(vendorRecordCount(HOME_CARD_TABLE_ARCHIVE), Object.keys(HOME_CARD_TABLE_RECORDS).length);
  const offered = (/** @type {any} */ room) => decorRoomEntries([HOME_CARD_TABLE_ENTRY], room, false)?.length;
  assert.equal(offered({}), 1, 'a home');
  assert.equal(offered({ hall: true }), 1, "a guild's hall");
  assert.equal(offered({ yard: true }), 0);
  assert.equal(offered({ yard: true, hall: true }), 0);
  assert.equal(HOME_CARD_TABLE_ENTRY.name, 'Card Table');
  assert.equal(decorPrice(standInRadius(HOME_CARD_TABLE_MODEL) ?? 0), 212);
});
