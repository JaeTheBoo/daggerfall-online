// A realm character's home hears where it sits from the relay's own doors: the hello that seats it in a place room
// and the close that unseats it (server/src/index.js, server/src/homeSeats.js tellSeat). Driven through the real Room
// over fake sockets, as a page comes in: the socket is accepted first and says who it is in its hello, so the tell
// must go once the hello has named the character. A home that never hears a building's seat refuses every act with a
// place there: an inn's room, a temple's gift, a trainer's lesson.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRoom } from '../fakeRoom.mjs';
import { seatFor } from '../../server/src/homeSeats.js';

const CI = 'r0123456789abcdef0123';
const settle = async () => {
  for (let n = 0; n < 20; n++) await new Promise((r) => setImmediate(r));
};

/** A room of the relay whose homes are on, with every ask a home hears kept. */
function seatedRoom(key) {
  const asks = [];
  const CHARACTERS = {
    idFromName: (name) => name,
    get: (id) => ({ fetch: async (request) => (asks.push({ ci: id, ...(await request.json()) }), Response.json({ ok: true })) }),
  };
  const R = fakeRoom(key, { vars: { CHAR_HOME: 'on', VAULT_KEY: 'v'.repeat(32), CHARACTERS } });
  return { R, asks, seats: () => asks.filter((m) => m.t === 'seat').map((m) => [m.room, m.on]) };
}

test('home seats: a realm character that says hello in a building is told to its home, in a warm room as in a cold one, and its leave too', async () => {
  for (const warm of [false, true]) {
    const key = 'interior:m233992630.50331914';
    const { R, seats } = seatedRoom(key);
    if (warm) {
      // another player came first, so the room's index stands when the character's socket is accepted
      const other = R.connect();
      await R.hello(other, 'peer-0000', null, { lv: 10 });
      await settle();
      assert.deepEqual(seats(), [], 'a page with no realm character tells nothing (guard)');
    }
    const ws = R.connect();
    await R.hello(ws, 'peer-0001', null, { lv: 10, rc: 1, ci: CI });
    await settle();
    assert.equal(ws.sent.some((m) => m.t === 'welcome'), true, `${warm ? 'warm' : 'cold'}: the hello was taken (guard)`);
    assert.deepEqual(seats(), [[key, true]], `${warm ? 'warm' : 'cold'}: the home hears the seat once`);
    assert.equal(seatFor(seats().filter(([, on]) => on).map(([room]) => room), 'building'), key, 'which an act in a building reads');
    // a later write of the socket's attachment tells nothing again
    await R.pose(ws, { x: 1, y: 0, z: 1, yaw: 0, pitch: 0 });
    await settle();
    assert.deepEqual(seats(), [[key, true]], 'a pose tells no seat');
    // the page back on a new socket before its old one closed: the old one's leave unseats nothing
    const back = R.connect();
    await R.hello(back, 'peer-0001', null, { lv: 10, rc: 1, ci: CI });
    await settle();
    await R.drop(ws);
    await settle();
    assert.deepEqual(seats().filter(([, on]) => !on), [], 'the character still sits here');
    assert.equal(seats().at(-1)[1], true, 'and the newest word its home heard is the seat');
    await R.drop(back);
    await settle();
    assert.deepEqual(seats().at(-1), [key, false], 'its last socket\'s leave unseats it');
  }
});

test('home seats: a town and a dungeon are told as a building is; a chat room and a page with no realm character tell nothing', async () => {
  for (const key of ['town:m233992630', 'dungeon:m187853213']) {
    const { R, seats } = seatedRoom(key);
    const ws = R.connect();
    await R.hello(ws, 'peer-0001', null, { lv: 10, rc: 1, ci: CI });
    await settle();
    assert.deepEqual(seats(), [[key, true]], key);
  }
  const plain = seatedRoom('interior:m233992630.50331914');
  const guest = plain.R.connect();
  await plain.R.hello(guest, 'peer-0002', null, { lv: 10 });
  await settle();
  assert.deepEqual(plain.seats(), [], 'no realm character, no home');
});
