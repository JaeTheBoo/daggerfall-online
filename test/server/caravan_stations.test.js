// @ts-check
// A station in another player's caravan (server/src/caravanStations.js): the caravan's room answers a visitor's home
// whether the visitor's character sits there and the owner's pieces hold the station. The room is a fake with the
// relay Room's socket index and storage; the pieces go through the page's own caravan document.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  CARAVAN_STATION_PATH,
  caravanDocHoldsStation,
  caravanHoldsStation,
  caravanStationInternal,
} from '../../server/src/caravanStations.js';
import { caravanDecorDoc } from '../../src/systems/caravanVisit.js';
import { CARAVAN_DECOR_KEY, PARK_TTL_MS } from '../../src/net/wire.js';
import { caravanRoomOf } from '../../src/net/privateInterior.js';
import { STATION_FEES } from '../../src/net/stationLaw.js';

const VISITOR = 'r0123456789abcdef0123';
const OWNER = 'rfedcba9876543210fedc';
const PARK_KEY = '0123456789abcdef01234567';

/** A placed piece as the owner's save keeps it, made `station` where one is named. */
const piece = (id, station = null) => ({
  id,
  model: 41000,
  flat: null,
  pos: [1, 0, 2],
  rot: [0, 0, 0],
  scale: 1,
  light: null,
  storage: false,
  paid: 100,
  ...(station ? { station } : {}),
});

/** The owner's document as the caravan's room stores it, said `ageMs` ago. */
const keptDoc = (pieces, ageMs = 0) => ({ at: Date.now() - ageMs, d: caravanDecorDoc(pieces) });

/**
 * A caravan's room: `seated` the realm characters with a socket past its hello, `kept` its stored document.
 * `gone` names characters whose socket is closing.
 */
function caravanRoom({ seated = [], gone = [], kept = null } = {}) {
  const sockets = new Map();
  const goneSockets = new Set();
  for (const ci of [...seated, ...gone]) {
    const ws = { ci };
    sockets.set(ws, { id: `peer-${ci}`, ci, key: caravanRoomOf(PARK_KEY) });
    if (gone.includes(ci)) goneSockets.add(ws);
  }
  return {
    _all: () => sockets,
    _gone: goneSockets,
    _dead: new Set(),
    state: { storage: { get: async (key) => (key === CARAVAN_DECOR_KEY ? kept : undefined) } },
  };
}

/** The room's answer to a home's ask `body`. @param {any} room @param {unknown} body */
async function askRoom(room, body) {
  const request = new Request(`https://relay.internal${CARAVAN_STATION_PATH}`, { method: 'POST', body: JSON.stringify(body) });
  const res = await caravanStationInternal(room, request);
  return { status: res.status, body: await res.json() };
}

/** The relay's rooms as a home reaches them, each caravan room by its name; `asked` names each room asked. */
function roomsOf(/** @type {Record<string, any>} */ byName) {
  const asked = [];
  return {
    asked,
    idFromName: (/** @type {string} */ name) => name,
    get: (/** @type {string} */ name) => ({
      fetch: async (/** @type {Request} */ request) => {
        asked.push(name);
        if (!byName[name]) throw new Error('no such object');
        return caravanStationInternal(byName[name], request);
      },
    }),
  };
}

test('caravan stations: the room says yes only where the visitor sits in it and the owner placed the station (mutants: any visitor, any piece)', async () => {
  const kept = keptDoc([piece('p1'), piece('p2', 'alchemy'), piece('p3', 'jeweller')]);
  const room = caravanRoom({ seated: [VISITOR, OWNER], kept });
  assert.deepEqual(await askRoom(room, { ci: VISITOR, f: 'alchemy' }), { status: 200, body: { ok: true, here: true } });
  assert.equal((await askRoom(room, { ci: VISITOR, f: 'jewel' })).body.here, true, "the jeweller's bench by its station name");
  assert.equal((await askRoom(room, { ci: VISITOR, f: 'forge' })).body.here, false, 'no forge placed');
  const stranger = 'r00000000000000000000';
  assert.equal((await askRoom(room, { ci: stranger, f: 'alchemy' })).body.here, false, 'a character with no socket here');
  const leaving = caravanRoom({ gone: [VISITOR], kept });
  assert.equal((await askRoom(leaving, { ci: VISITOR, f: 'alchemy' })).body.here, false, 'a socket already gone');
  const empty = caravanRoom({ seated: [VISITOR] });
  assert.equal((await askRoom(empty, { ci: VISITOR, f: 'alchemy' })).body.here, false, 'no document said');
  for (const body of [{ ci: 'Aldric', f: 'alchemy' }, { ci: VISITOR, f: 'fire' }, null])
    assert.equal((await askRoom(room, body)).status, 400, JSON.stringify(body));
});

test('caravan stations: a document past its park time, or one no page made, holds no station', () => {
  const now = Date.now();
  const pieces = [piece('p1', 'forge')];
  assert.equal(caravanDocHoldsStation(keptDoc(pieces), 'forge', now), true);
  assert.equal(caravanDocHoldsStation(keptDoc(pieces, PARK_TTL_MS + 1), 'forge', now), false, 'the alarm is about to forget it');
  assert.equal(caravanDocHoldsStation({ at: now, d: { v: 99, p: pieces } }, 'forge', now), false, 'another version');
  assert.equal(caravanDocHoldsStation({ at: now, d: { v: 1, p: [{ id: 'p1', station: 'forge' }] } }, 'forge', now), false, 'no piece the decor law reads');
  assert.equal(caravanDocHoldsStation(null, 'forge', now), false);
  for (const station of Object.keys(STATION_FEES)) {
    const named = station === 'jewel' ? 'jeweller' : station;
    assert.equal(caravanDocHoldsStation(keptDoc([piece('p1', named)]), station, now), true, station);
  }
});

test("caravan stations: a home asks the caravan's own room, and a key no caravan has, a room that fails and no rooms at all are a no", async () => {
  const roomName = /** @type {string} */ (caravanRoomOf(PARK_KEY));
  const rooms = roomsOf({ [roomName]: caravanRoom({ seated: [VISITOR], kept: keptDoc([piece('p1', 'loom')]) }) });
  assert.equal(await caravanHoldsStation({ ROOMS: rooms }, PARK_KEY, VISITOR, 'loom'), true);
  assert.deepEqual(rooms.asked, [roomName]);
  assert.equal(await caravanHoldsStation({ ROOMS: rooms }, PARK_KEY, VISITOR, 'mason'), false);
  assert.equal(await caravanHoldsStation({ ROOMS: rooms }, 'not-a-key', VISITOR, 'loom'), false);
  assert.equal(rooms.asked.length, 2, 'a key no caravan has asks no room');
  const broken = roomsOf({});
  assert.equal(await caravanHoldsStation({ ROOMS: broken }, PARK_KEY, VISITOR, 'loom'), false, 'the room failed');
  assert.equal(await caravanHoldsStation({}, PARK_KEY, VISITOR, 'loom'), false, 'no rooms bound');
});
