// The seat an act is asked at (server/src/homeSeats.js actSeatOf). The Item Maker's enchant and the Spell Maker's spell
// are a station's acts: the Mages Guild's makers stand in a building, and a station opens them in a private house, a
// caravan or a ship's cabin, rooms the relay never seats; at sea the cabin rides its cell. So with no seat, or a cell,
// they are asked with no place, where a building's act waits for its room, and a spell made there costs the plain
// price (homeActs.js actArgs). A dungeon or a street is no place for them, in the Bay and past it.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { actSeatOf, seatRoomOk } from '../../server/src/homeSeats.js';
import { actArgs } from '../../server/src/homeActs.js';
import { SEAT_OF } from '../../src/net/realm/actKinds.js';
import { worldRoom } from '../../src/net/wire.js';
import { caravanRoomOf, privateInteriorRoom, privateBoatRoom } from '../../src/net/privateInterior.js';

/** Charing's guild hall, a town and a dungeon (tools/lib/redCrafts.mjs, redDoors.mjs). */
const HALL = 'interior:m4326545.132107';
const TOWN = 'town:m233992630';
const DUNGEON = 'dungeon:m187853213';
/** The road's cells, in the Bay and past it to the west. */
const CELLS = [worldRoom(200, 200), worldRoom(-40, 70)];
/** A realm character's id. */
const CI = 'r0123456789abcdef0123';

test("station seats: a caravan's room, a private house's and a boat's are no seat the relay tells, so a station there leaves the home none", () => {
  const prefix = `owned:${'a'.repeat(32)}.${'b'.repeat(16)}`;
  const rooms = [caravanRoomOf('c'.repeat(24)), privateInteriorRoom(prefix, 4326545, 132107), privateBoatRoom(prefix, 7)];
  for (const room of rooms) {
    assert.equal(typeof room, 'string');
    assert.equal(seatRoomOk(room), false, room);
  }
  assert.equal(seatRoomOk(HALL), true, "a guild hall's room is a seat");
});

test("station seats: the enchant and the spell maker are a station's acts, and the Reforge's works and a spell's sale stay the hall's", () => {
  assert.deepEqual([SEAT_OF.enchant, SEAT_OF.spellMake], ['station', 'station']);
  assert.deepEqual([SEAT_OF.hone, SEAT_OF.reforge, SEAT_OF.spellBuy], ['building', 'building', 'building']);
});

test("station seats: with no seat told, the enchant and the spell maker are asked with none, while a building's act waits for its room (mutants: a station's act asked again; every act let in unseated)", () => {
  assert.deepEqual(actSeatOf('enchant', [], undefined), { at: null }, 'a private house, a caravan');
  assert.deepEqual(actSeatOf('spellMake', [], undefined), { at: null });
  assert.deepEqual(actSeatOf('spellBuy', [], undefined), { why: 'again' });
  assert.deepEqual(actSeatOf('hone', [], undefined), { why: 'again' }, "the hall's room not told yet");
  assert.deepEqual(actSeatOf('train', [], undefined), { why: 'again' });
});

test("station seats: the enchant in a building reads its seat; a ship's cell at sea is none; in a dungeon or a street it is refused, past the Bay too (mutants: a hall read as none; a ship's station refused; a street taken for a station)", () => {
  assert.deepEqual(actSeatOf('enchant', [CELLS[0], HALL], undefined), { at: HALL });
  assert.deepEqual(actSeatOf('spellMake', [HALL], undefined), { at: HALL });
  for (const cell of CELLS) {
    assert.deepEqual(actSeatOf('enchant', [cell], undefined), { at: null }, cell);
    assert.deepEqual(actSeatOf('spellMake', [HALL, cell], undefined), { at: null }, 'the newest seat is read');
    assert.deepEqual(actSeatOf('hone', [cell], undefined), { why: 'seat' }, "the road is no hall's");
  }
  for (const room of [DUNGEON, TOWN]) {
    assert.deepEqual(actSeatOf('enchant', [room], undefined), { why: 'seat' }, room);
    assert.deepEqual(actSeatOf('spellMake', [CELLS[1], room], undefined), { why: 'seat' }, room);
    assert.deepEqual(actSeatOf('hone', [room], undefined), { why: 'seat' }, room);
  }
});

test("station seats: a spell made at a station costs the plain price whatever band or hall the page names; in a hall the hall's band is the judge's to check (mutants: the page's band kept at a station)", async () => {
  const e = [[4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]];
  const page = { e, r: 2, l: 0, m: 'M', c: 1, f: 0.8, g: 'MagesGuild', i: '00000000000000a1' };
  const station = await actArgs({}, CI, 'spellMake', page, { ts: 0, at: null });
  assert.deepEqual([station.f, 'g' in station, 'at' in station], [1, false, false]);
  const hall = await actArgs({}, CI, 'spellMake', page, { ts: 0, at: HALL });
  assert.deepEqual([hall.f, hall.g, hall.at], [0.8, 'MagesGuild', HALL]);
  const buy = await actArgs({}, CI, 'spellBuy', { s: 8, q: 12, f: 0.8, i: page.i }, { ts: 0, at: null });
  assert.equal(buy.f, 0.8, "a spell's sale is no station's");
});

test('station seats: an act with no place reads no seat, and a journey sets out from the cell under its pixel', () => {
  assert.deepEqual(actSeatOf('raise', [], undefined), { at: null });
  assert.deepEqual(actSeatOf('raise', [DUNGEON], undefined), { at: null });
  const [older, newer] = [worldRoom(-40, 70), worldRoom(-24, 70)];
  assert.deepEqual(actSeatOf('journey', [older, newer], [-40, 70]), { at: older });
  assert.deepEqual(actSeatOf('journey', [], [-40, 70]), { why: 'again' });
});
