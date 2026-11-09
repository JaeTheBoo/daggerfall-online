// A pupil outside the rooms a game server runs (server/src/pupilNear.js, server/src/gsKin.js pupilNearInternal): the
// page names its room, the home asks that room once, and the room answers from the sockets that stand in it and one
// ask of the hub for the pupil's party, at the levels the tokens sign.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRoom } from '../fakeRoom.mjs';
import { nearAsked, nearMentor, roomNamed, PUPIL_NEAR_PATH, NEAR_ASK_MS, NEAR_WAIT_MS } from '../../server/src/pupilNear.js';
import { NEAR_HUB_MS, pupilNearInternal } from '../../server/src/gsKin.js';
import { CELL_DIRECTORY, cellTreeCache } from '../../server/src/cellNodes.js';
import { SEAT_QUIET_MS, seatPlays } from '../../src/net/realm/ownSeats.js';
import { GATE_INTERNAL_PARTY, SOCIAL_ROOM, LAYERS_MAX } from '../../src/net/wire.js';

const ANN = `r${'a'.repeat(20)}`;
const ALT = `r${'b'.repeat(20)}`;
const BEN = `r${'c'.repeat(20)}`;
const CYD = `r${'d'.repeat(20)}`;
const EVE = `r${'e'.repeat(20)}`;
const DAN = `r${'f'.repeat(20)}`;
const FAY = `r${'1'.repeat(20)}`;
const CELL = 'world:10,20';
const ARMS = [5, 0];
const T = 1_800_000_000_000;

/** Real rooms over one fake binding: the hub's parties answered from `parties`, the cell directory down (the fine key). */
function world(parties) {
  const made = new Map();
  const hub = [];
  const room = (name) => {
    if (!made.has(name)) made.set(name, fakeRoom(name, { ROOMS }));
    return made.get(name);
  };
  const ROOMS = {
    idFromName: (n) => n,
    get: (id) => ({
      fetch: async (req) => {
        const path = new URL(req.url).pathname;
        if (id === CELL_DIRECTORY) return new Response('{}', { status: 503 });
        if (id === SOCIAL_ROOM && path === GATE_INTERNAL_PARTY) {
          const { as } = await req.json();
          hub.push(as);
          return Response.json({ ms: as.map((a) => parties.get(a) ?? null) });
        }
        return room(id).room.fetch(req);
      },
    }),
  };
  return { ROOMS, room, hub };
}
/** A realm character's socket in room `r`, its token signing level `cl` (and arms, unless `judged` is false). */
async function stand(r, peer, ci, sub, cl, { judged = true } = {}) {
  const ws = r.connect();
  await r.hello(ws, peer, null, { tokenSub: sub, rc: 1, ci, charLevel: cl, ...(judged ? { wa: ARMS } : {}) });
  return ws;
}
const askRoom = async (r, body) => {
  const res = await r.room.fetch(new Request(`https://relay.internal${PUPIL_NEAR_PATH}`, { method: 'POST', body: JSON.stringify(body) }));
  return { status: res.status, body: await res.json() };
};

test("pupil near: the room finds the pupil's socket and the highest partner of its party there who mentors it, at the levels the tokens sign; the hub is asked once (mutants: a level no judge signed; a stranger; the cell unread)", async () => {
  cellTreeCache.reset();
  const W = world(new Map([['acct-ann', ['acct-ann', 'acct-ben', 'acct-eve']]]));
  const r = W.room(CELL);
  await stand(r, 'peer-ann', ANN, 'acct-ann', 3);
  await stand(r, 'peer-ben', BEN, 'acct-ben', 40);
  await stand(r, 'peer-cyd', CYD, 'acct-cyd', 50);
  await stand(r, 'peer-eve', EVE, 'acct-eve', 45, { judged: false });
  assert.deepEqual((await askRoom(r, { ci: ANN, wr: CELL })).body, { ok: true, here: true, pl: 3, ml: 40 });
  assert.deepEqual(W.hub, [['acct-ann']], "one ask of the hub, for the pupil's party");
  assert.deepEqual((await askRoom(r, { ci: ANN, wr: 'world:10,21' })).body, { ok: true, here: false, ml: 0 }, 'another cell: not here');
  assert.deepEqual((await askRoom(r, { ci: DAN, wr: CELL })).body, { ok: true, here: false, ml: 0 }, 'a character with no socket here');
  assert.deepEqual((await askRoom(r, { ci: EVE, wr: CELL })).body, { ok: true, here: false, ml: 0 }, 'a pupil whose level no judge signed');
  assert.equal((await askRoom(r, { ci: 'not a character', wr: CELL })).status, 400);
  assert.equal((await askRoom(r, { ci: ANN })).status, 400, 'no room named');
  assert.equal(W.hub.length, 1, 'none of those asked the hub');
  // the home's ask, through the cell's door, lands on the same answer
  const h = { id: ANN, owned: {} };
  await nearAsked({ ROOMS: W.ROOMS }, h, { t: 'ck', wr: CELL });
  assert.equal(nearMentor(h.owned), 40);
});

test("pupil near: the account's own other character mentors none, nor a socket hidden or closed (mutants: the account unread; the hidden; the closed)", async () => {
  const hub = [];
  const env = {
    ROOMS: {
      idFromName: (n) => n,
      get: () => ({
        fetch: async (req) => {
          hub.push((await req.json()).as);
          return Response.json({ ms: [['acct-ann', 'acct-ben', 'acct-cyd']] });
        },
      }),
    },
  };
  const at = (ci, sub, cl, more = {}) => ({ key: CELL, sub, ci, cl, wa: ARMS, ...more });
  const ann = at(ANN, 'acct-ann', 3);
  const sockets = new Map([
    [{}, ann],
    [{}, at(ALT, 'acct-ann', 60)],
    [{}, at(BEN, 'acct-ben', 50, { hid: 1 })],
    [{ closed: true }, at(CYD, 'acct-cyd', 70)],
    [{}, at(EVE, 'acct-ben', 20)],
  ]);
  const room = { env, _dead: new Set([...sockets.keys()].filter((ws) => ws.closed)), *_reals() { yield* sockets; } };
  const ask = async () => (await pupilNearInternal(room, new Request('https://relay.internal', { method: 'POST', body: JSON.stringify({ ci: ANN, wr: CELL }) }))).json();
  assert.deepEqual(await ask(), { ok: true, here: true, pl: 3, ml: 20 }, 'only the partner who stands there in plain sight');
  assert.deepEqual(hub, [['acct-ann']]);
});

test('pupil near: with nobody there high enough to mentor, the room answers none without asking the hub (mutants: the hub asked for every pupil)', async () => {
  cellTreeCache.reset();
  const W = world(new Map([['acct-dan', ['acct-dan', 'acct-fay']]]));
  const r = W.room(CELL);
  await stand(r, 'peer-dan', DAN, 'acct-dan', 3);
  await stand(r, 'peer-fay', FAY, 'acct-fay', 5);
  assert.deepEqual((await askRoom(r, { ci: DAN, wr: CELL })).body, { ok: true, here: true, pl: 3, ml: 0 });
  assert.deepEqual(W.hub, [], 'the hub unasked');
  assert.ok(NEAR_HUB_MS < NEAR_WAIT_MS, "the room's wait on the hub fits in the home's on the room");
});

/** A binding that records each ask and answers it `says(name, body)`. */
function recorded(says = () => Response.json({ ok: true, ml: 20 })) {
  const asks = [];
  const ROOMS = {
    idFromName: (n) => n,
    get: (id) => ({
      fetch: async (req) => {
        if (id === CELL_DIRECTORY) return new Response('{}', { status: 503 });
        const body = await req.json();
        asks.push({ name: id, path: new URL(req.url).pathname, body });
        return says(id, body);
      },
    }),
  };
  return { env: { ROOMS }, asks };
}

test("pupil near: the home asks the room the frame names - a place's own object, a cell's node - at most once each NEAR_ASK_MS, and the answer holds SEAT_QUIET_MS (mutants: the floor; the hold; the layer unread)", async () => {
  cellTreeCache.reset();
  const R = recorded();
  const h = { id: ANN, owned: {} };
  await nearAsked(R.env, h, { t: 'ck', wr: 'interior:m5.3', ly: 2 }, T);
  assert.deepEqual(R.asks, [{ name: 'interior:m5.3#2', path: PUPIL_NEAR_PATH, body: { ci: ANN, wr: 'interior:m5.3' } }]);
  assert.equal(nearMentor(h.owned, T), 20);
  await nearAsked(R.env, h, { t: 'ck', wr: CELL, ly: 1 }, T + NEAR_ASK_MS - 1);
  assert.equal(R.asks.length, 1, 'not again within NEAR_ASK_MS');
  await nearAsked(R.env, h, { t: 'ck', wr: CELL, ly: 1 }, T + NEAR_ASK_MS);
  assert.deepEqual(R.asks.at(-1), { name: `${CELL}#1`, path: PUPIL_NEAR_PATH, body: { ci: ANN, wr: CELL } }, "a cell's layer");
  const at = T + NEAR_ASK_MS;
  assert.equal(nearMentor(h.owned, at + SEAT_QUIET_MS), 20);
  assert.equal(nearMentor(h.owned, at + SEAT_QUIET_MS + 1), 0, 'held no longer than a quiet seat holds its state');
  assert.deepEqual(roomNamed({ wr: CELL, ly: LAYERS_MAX }), { wr: CELL, ly: 0 }, 'a layer past the last is the place itself');
});

test("pupil near: a seat that plays the character wins - none asked, and the answer held says nothing - and an act no mentor goes with asks none (mutants: the seat unread at the ask; at the read; the act's kind)", async () => {
  const R = recorded();
  const h = { id: ANN, owned: {} };
  await nearAsked(R.env, h, { t: 'do', k: 'raise', wr: 'interior:m5.3' }, T);
  assert.equal(R.asks.length, 0, 'a raise names no mentor');
  await nearAsked(R.env, h, { t: 'do', k: 'lesson', wr: 'interior:m5.3' }, T);
  assert.equal(nearMentor(h.owned, T), 20, 'a lesson does');
  h.owned.seat = { n: '0011223344556677', at: 0 };
  h.owned.heard = T;
  assert.equal(seatPlays(h.owned, T), true);
  assert.equal(nearMentor(h.owned, T), 0, "the seat's own state wins");
  await nearAsked(R.env, h, { t: 'ck', wr: 'interior:m5.3' }, T + NEAR_ASK_MS);
  assert.equal(R.asks.length, 1, 'and no ask while it plays');
  assert.equal(seatPlays(h.owned, T + SEAT_QUIET_MS), true, 'heard within SEAT_QUIET_MS');
  const quiet = T + SEAT_QUIET_MS + 1;
  assert.equal(seatPlays(h.owned, quiet), false, 'a seat quiet past SEAT_QUIET_MS plays no more');
  await nearAsked(R.env, h, { t: 'ck', wr: 'interior:m5.3' }, quiet);
  assert.equal(R.asks.length, 2);
  assert.equal(nearMentor(h.owned, quiet), 20);
  // the seat's leave: the page stepped out of the dungeon, and its room speaks at once
  h.owned.seat = null;
  h.owned.heard = quiet + NEAR_ASK_MS;
  assert.equal(seatPlays(h.owned, quiet + NEAR_ASK_MS), false, 'a seat gone plays no more');
  await nearAsked(R.env, h, { t: 'ck', wr: 'interior:m5.3' }, quiet + NEAR_ASK_MS);
  assert.equal(R.asks.length, 3);
});

test('pupil near: a frame that names no room a pupil may stand in leaves no answer; an answer out of bounds or a room down is none (mutants: the bounds; the room unchecked)', async () => {
  const R = recorded();
  const h = { id: ANN, owned: {} };
  await nearAsked(R.env, h, { t: 'ck', wr: 'interior:m5.3' }, T);
  assert.equal(nearMentor(h.owned, T), 20);
  for (const [i, wr] of [undefined, 'town:x', SOCIAL_ROOM, 'world:abc', 7].entries()) {
    await nearAsked(R.env, h, { t: 'ck', wr }, T + (i + 1) * NEAR_ASK_MS);
    assert.equal(nearMentor(h.owned, T + (i + 1) * NEAR_ASK_MS), 0, String(wr));
  }
  assert.equal(R.asks.length, 1, 'none of them asked');
  const answers = [
    () => Response.json({ ok: true, ml: 1001 }),
    () => Response.json({ ok: true, ml: '9' }),
    () => Response.json({ ok: true, ml: 0.5 }),
    () => Response.json({ ok: true, ml: 20 }, { status: 500 }),
    () => {
      throw new Error('down');
    },
  ];
  for (const says of answers) {
    const B = recorded(says);
    const g = { id: ANN, owned: {} };
    await nearAsked(B.env, g, { t: 'ck', wr: 'interior:m5.3' }, T);
    assert.equal(B.asks.length, 1);
    assert.equal(nearMentor(g.owned, T), 0, String(says));
  }
  assert.equal(nearMentor(null), 0);
  await nearAsked(R.env, { id: ANN, owned: null }, { t: 'ck', wr: 'interior:m5.3' }, T);
  assert.equal(R.asks.length, 1, 'a home with no owned copy asks none');
});

test('pupil near: a room that never answers holds the home NEAR_WAIT_MS at most, and is none (mutants: the wait unbounded)', async (t) => {
  t.mock.timers.enable({ apis: ['setTimeout'] });
  const ROOMS = { idFromName: (n) => n, get: () => ({ fetch: () => new Promise(() => {}) }) };
  const h = { id: ANN, owned: {} };
  let done = false;
  void nearAsked({ ROOMS }, h, { t: 'ck', wr: 'interior:m5.3' }, T).then(() => {
    done = true;
  });
  const settle = async () => {
    for (let i = 0; i < 20 && !done; i++) await new Promise((r) => setImmediate(r));
  };
  await settle();
  t.mock.timers.tick(NEAR_WAIT_MS - 1);
  await settle();
  assert.equal(done, false);
  t.mock.timers.tick(1);
  await settle();
  assert.equal(done, true, 'settled once NEAR_WAIT_MS passed');
  assert.equal(nearMentor(h.owned, T), 0);
});
