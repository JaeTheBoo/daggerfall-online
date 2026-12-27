// @ts-check
// The card tables players place, played at (src/scenes/homeCardTables.js): every client gives a table the same place in
// the room, the place is one the relay deals at, and the list follows the decorator as pieces come, move and go.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import {
  createHomeCardTables,
  homeTablePlaces,
  isHomeTable,
  purseTable,
  relayKeepsTables,
  FIRST_HOME_TABLE,
  HOME_TABLES_MAX,
} from '../../src/scenes/homeCardTables.js';
import { HOME_CARD_TABLE_MODEL } from '../../src/world/card/homeCardTable.js';
import { createDecorRoom } from '../../src/scenes/decor/decorRoom.js';
import { mintDecorId } from '../../src/net/decorLaw.js';
import {
  HOLDEM_FIRST_MS,
  HOLDEM_GOLD_TABLE,
  HOLDEM_TABLES_MAX,
  validHoldemIn,
} from '../../src/net/holdemTable.js';
import { validIliacIn } from '../../src/net/iliac/iliacTable.js';
import { validGambitIn } from '../../src/net/gambit/gambitTable.js';
import { indoorDecorHover } from '../../src/systems/worldTooltips.js';
import { fakeRoom } from '../fakeRoom.mjs';

/** A placed card table. @param {string} id @param {object} [change] */
const cardTable = (id, change = {}) => ({
  id,
  model: HOME_CARD_TABLE_MODEL,
  flat: null,
  pos: [0, 0, 0],
  rot: [0, 0, 0],
  scale: 1,
  storage: false,
  station: null,
  ...change,
});

/** A room, its placed pieces and the player in it, with everything the module told the host to do. */
function standIn(/** @type {any[]} */ pieces, /** @type {any[]} */ tavernTables = []) {
  const told = {
    said: /** @type {string[]} */ ([]),
    forgot: /** @type {number[]} */ ([]),
    stoodUp: 0,
  };
  const state = {
    room: /** @type {{ tables: any[] } | null} */ ({ tables: [...tavernTables] }),
    pieces,
    stamp: 1,
    seatedAt: /** @type {number | null} */ (null),
    decorating: false,
    seats: 6,
  };
  const tables = createHomeCardTables({
    room: () => state.room,
    decor: { live: () => state.pieces, stamp: () => state.stamp },
    origin: () => [0, 0, 0],
    seats: () => Array.from({ length: state.seats }, () => ({})),
    seatedAt: () => state.seatedAt,
    sit: (table) => {
      state.seatedAt = table;
    },
    stand: () => {
      told.stoodUp++;
      state.seatedAt = null;
    },
    forget: (table) => told.forgot.push(table),
    decorating: () => state.decorating,
    say: (text) => told.said.push(text),
  });
  /** The decorator changed the room's pieces, and a frame ran. @param {any[]} next */
  const redecorate = (next) => {
    state.pieces = next;
    state.stamp++;
    tables.frame();
  };
  /** Where a piece's table stands in the room's list, or -1. @param {string} id */
  const placeOf = (id) => state.room?.tables.findIndex((table) => table?.pieceId === id) ?? -1;
  return { tables, state, told, redecorate, placeOf };
}

test("a table's place comes from the pieces' ids alone, is never a tavern's own, and no two share one", () => {
  const ids = Array.from({ length: HOME_TABLES_MAX + 3 }, () => mintDecorId());
  const places = homeTablePlaces(ids);
  assert.equal(places.size, HOME_TABLES_MAX, 'the rest of the tables the relay keeps, and no more');
  assert.equal(new Set(places.values()).size, HOME_TABLES_MAX);
  for (const place of places.values()) {
    assert.ok(place >= FIRST_HOME_TABLE && place < HOLDEM_TABLES_MAX);
    assert.notEqual(place, HOLDEM_GOLD_TABLE, 'a placed table plays for chips online');
  }
  assert.deepEqual([...homeTablePlaces([...ids].reverse())].sort(), [...places].sort(), 'in whatever order they load');
});

test('the relay deals all three games at every place a table can take', () => {
  for (let table = FIRST_HOME_TABLE; table < HOLDEM_TABLES_MAX; table++) {
    for (const reads of [validHoldemIn, validIliacIn, validGambitIn]) {
      assert.deepEqual(reads({ op: 'look', table }), { op: 'look', table });
    }
    assert.ok(validHoldemIn({ op: 'sit', table, chair: 5, chairs: 6, bb: 2 }), 'and seats six at it');
  }
});

test('two players in one home sit at the same placed table, and the relay deals each their own cards', async (context) => {
  context.mock.timers.enable({ apis: ['Date'], now: 1e12 });
  const pieces = ['table-a', 'table-b', 'table-c'].map((id) => cardTable(id));
  const relay = fakeRoom('interior:m100.200');
  /** A player whose room loaded `loaded`, sat on the chair they pressed for. */
  const sitDown = async (/** @type {string} */ name, /** @type {any[]} */ loaded, /** @type {number} */ chair) => {
    const home = standIn(loaded);
    assert.equal(home.tables.press(pieces[1]), true);
    const socket = relay.connect();
    await relay.hello(socket, `peer-${name}`, null, { name });
    socket.sent.length = 0;
    const word = { t: 'holdem', op: 'sit', table: home.state.seatedAt, chair, chairs: 6, bb: 2 };
    await relay.raw(socket, JSON.stringify(word));
    return { table: home.state.seatedAt, heard: () => socket.sent.filter((/** @type {any} */ m) => m.t === 'holdem') };
  };
  const host = await sitDown('Ann', pieces, 0);
  const guest = await sitDown('Bob', [...pieces].reverse(), 5);
  assert.equal(host.table, guest.table);
  assert.equal(isHomeTable(host.table), true);
  context.mock.timers.setTime(1e12 + HOLDEM_FIRST_MS);
  await relay.fire();
  const [hosts, guests] = [host, guest].map((player) => player.heard().filter((/** @type {any} */ m) => m.hole));
  assert.equal(hosts.length, 1);
  assert.equal(guests.length, 1);
  assert.equal(hosts[0].table, host.table);
  assert.notDeepEqual(hosts[0].hole.cards, guests[0].hole.cards);
  assert.ok(![...host.heard(), ...guest.heard()].some((m) => m.error));
});

test('the relay keeps tables in shared buildings alone', () => {
  assert.equal(relayKeepsTables('interior:123:456'), true);
  for (const room of ['owned:9:1', 'caravan:7', 'dungeon:4', 'cell:1:2', '', null, undefined]) {
    assert.equal(relayKeepsTables(room), false, `${room}`);
  }
  const world = readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8');
  for (const game of ['cardOnline', 'gambitOnline', 'iliacOnline']) {
    assert.match(world, new RegExp(`${game}: \\{ ok: \\(\\) => [^,]*&& relayKeepsTables\\(online\\.room\\)`), game);
  }
});

test("a placed table joins the room's list after the tavern's, and leaves it when it is taken away", () => {
  const chips = { chips: true };
  const gold = { gold: true };
  const { state, told, redecorate, placeOf, tables } = standIn([cardTable('a')], [chips, gold]);
  tables.frame();
  assert.deepEqual(state.room?.tables.slice(0, 2), [chips, gold], "the tavern's own are left alone");
  assert.ok(placeOf('a') >= FIRST_HOME_TABLE);
  redecorate([cardTable('a'), cardTable('b'), { ...cardTable('chair'), model: 41000 }]);
  assert.ok(placeOf('b') >= FIRST_HOME_TABLE);
  assert.equal(placeOf('chair'), -1, 'other furniture is no card table');
  const wasAt = placeOf('b');
  redecorate([cardTable('a')]);
  assert.equal(placeOf('b'), -1);
  assert.deepEqual(told.forgot, [wasAt], 'what was watched at it is let go');
  let visited = 0;
  state.room?.tables.forEach(() => visited++);
  assert.equal(visited, 3, 'the empty places are no tables to the host that walks the list');
});

test('a table moved or taken away stands up whoever sits at it; one left alone keeps its game', () => {
  const { state, told, redecorate, placeOf, tables } = standIn([cardTable('a'), cardTable('b')]);
  tables.press(state.pieces[0]);
  assert.equal(state.seatedAt, placeOf('a'));
  redecorate([cardTable('a'), cardTable('b', { pos: [4, 0, 0] })]);
  assert.equal(told.stoodUp, 0, 'the other table moved');
  redecorate([cardTable('a', { pos: [0.1, 0, 0] }), cardTable('b')]);
  assert.equal(told.stoodUp, 1);
  tables.press(state.pieces[0]);
  redecorate([cardTable('b')]);
  assert.equal(told.stoodUp, 2);
  tables.press(cardTable('b'));
  state.decorating = true;
  tables.frame();
  assert.equal(told.stoodUp, 3, 'nobody stays seated while they decorate');
});

test('the free seats are asked again when the furniture changes, and kept while the player sits at them', () => {
  const { state, redecorate, placeOf, tables } = standIn([cardTable('a'), cardTable('b')]);
  tables.frame();
  const list = state.room?.tables ?? [];
  list[placeOf('a')].seats = ['asked'];
  list[placeOf('b')].seats = ['asked'];
  state.seatedAt = placeOf('a');
  redecorate([...state.pieces, { ...cardTable('wardrobe'), model: 41001 }]);
  assert.deepEqual(list[placeOf('a')].seats, ['asked'], 'the game under way keeps its chairs');
  assert.equal(list[placeOf('b')].seats, null);
});

test('a press seats the player, or says why nobody can sit', () => {
  const { state, told, redecorate, tables } = standIn([cardTable('a')]);
  assert.equal(tables.press({ ...cardTable('chair'), model: 41000 }), false, "another piece's press is not this module's");
  assert.equal(tables.press(null), false);
  assert.equal(tables.press(state.pieces[0]), true);
  assert.ok(isHomeTable(state.seatedAt));
  assert.deepEqual(told.said, []);

  const refused = (/** @type {any} */ piece) => {
    state.seatedAt = null;
    told.said.length = 0;
    redecorate([piece]);
    assert.equal(tables.press(piece), true);
    assert.equal(state.seatedAt, null);
    assert.equal(told.said.length, 1);
    return told.said[0];
  };
  const reasons = [refused(cardTable('a', { scale: 2 })), refused(cardTable('a', { rot: [0, 20, 0] }))];
  state.seats = 0;
  reasons.push(refused(cardTable('a')));
  state.seats = 6;
  told.said.length = 0;
  const crowd = Array.from({ length: HOME_TABLES_MAX + 1 }, (_, i) => cardTable(`crowd-${i}`));
  redecorate(crowd);
  const leftOver = crowd.find((piece) => !state.room?.tables.some((table) => table?.pieceId === piece.id));
  tables.press(leftOver);
  reasons.push(...told.said);
  assert.equal(new Set(reasons).size, 4, 'each reason is its own');
});

test('a new room starts its own list, and no room asks nothing', () => {
  const { state, placeOf, tables } = standIn([cardTable('a')]);
  tables.frame();
  state.room = { tables: [] };
  tables.frame();
  assert.ok(placeOf('a') >= FIRST_HOME_TABLE, 'though no piece changed');
  state.room = null;
  tables.frame();
  assert.equal(tables.press(state.pieces[0]), true, 'and a press then is refused, not thrown');
});

test("a home's tables share one evening's purses, a tavern's keep their own, and only a card table is named", () => {
  assert.deepEqual([0, 1, 2, 9, 15].map(purseTable), [0, 1, 2, 2, 2]);
  assert.deepEqual([null, undefined, 0, 1, 2, 15].map(isHomeTable), [false, false, false, false, true, true]);
  const { tables } = standIn([]);
  assert.deepEqual(indoorDecorHover(cardTable('a'), { tableTitle: tables.title(cardTable('a')) }), { title: 'Card Table' });
  assert.equal(tables.title({ ...cardTable('chair'), model: 41000 }), null);
});

test("the decorator's room tells of every piece put, moved, held and taken away", () => {
  const room = createDecorRoom(
    /** @type {any} */ ({
      meshes: { getGpuMesh: async () => null, cpuModels: new Map() },
      renderer: null,
      getTexture: async () => null,
      collider: () => null,
      origin: () => [0, 0, 0],
      later: () => null,
    }),
  );
  let stamp = room.stamp();
  const changes = {
    put: () => room.put(cardTable('a')),
    moved: () => room.put(cardTable('a', { pos: [1, 0, 0] })),
    held: () => room.hold('a', true),
    removed: () => room.remove('a'),
  };
  for (const [change, make] of Object.entries(changes)) {
    make();
    assert.ok(room.stamp() > stamp, change);
    stamp = room.stamp();
  }
  assert.equal(room.stamp(), stamp, 'and of nothing else');
});
