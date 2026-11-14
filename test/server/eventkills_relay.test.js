// A staff event's ledger credited from the game server's kills (server/src/eventKills.js, staffEvents.js
// staffEventKills) by the relay's setting `eventKills`: `page` as it always was, `log` beside the page's word and
// logged where the two differ, `server` in its place. Stand-in rooms as test/server/staffevent_relay.test.js's, with
// the kills door; and the whole road once, from a held foe's death on a real game server room through the home
// feed's batch to the event's cell.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { takeStaffEventOrder, staffEventWord, staffBookInternal, staffTellInternal, staffCallInternal, SEV_INTERNAL_BOOK, SEV_INTERNAL_TELL, SEV_INTERNAL_CALL } from '../../server/src/staffEvents.js';
import { tellEventKills, eventKillsInternal, EVENT_KILLS_INTERNAL } from '../../server/src/eventKills.js';
import { eventKillsForget, eventKillsMode } from '../../server/src/eventKillsMode.js';
import { SOCIAL_ROOM, worldRoom, PIXEL_UNITS } from '../../src/net/wire.js';
import { staffEventKey } from '../../src/net/staffEvent/staffEventLaw.js';
import { EVENT_ROLE_PACK, EVENT_ROLE_CHIEF, EVENT_KILL_GRACE_MS } from '../../src/net/eventKillLaw.js';
import { RELAY_INTERNAL_CFG } from '../../src/net/relayCfg.js';
import { openGsEvs, GS_EV_SIG_HEADER, gsEvValid } from '../../src/net/gsEvLaw.js';
import { createHomeFeed } from '../../game-server/src/homeFeed.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { readGsStand } from '../../src/net/gsWire.js';

const EV = Object.freeze({ id: 'ab12cd34ef', rg: 17, loc: 0, px: 207, py: 213, nm: 'Daggerfall', ct: 1, mt: [7, 12], n: 6, m: 3, b: 24, bs: 200, bh: 10, hp: 0, at: Date.now(), ue: 0, eb: 1, fb: 0, by: 'Admin' });
const TAG = staffEventKey(EV.id);
const CELL = worldRoom(EV.px, EV.py);
const CI = `r${'0a'.repeat(10)}`;
const poseOn = (px, py) => ({ x: px * PIXEL_UNITS + PIXEL_UNITS / 2, z: (499 - py) * PIXEL_UNITS + PIXEL_UNITS / 2 });

/** Stand-in rooms reached through env.ROOMS by name, each answering the staff event's doors and the kills door; the
 *  hub answers the settings with `cfg` when one is given. */
function relay(vars = {}, cfg = null) {
  const rooms = new Map();
  const ROOMS = { idFromName: (n) => n, get: (n) => rooms.get(n) ?? room(n) };
  const env = { ROOMS, ...vars };
  function room(key) {
    const store = new Map();
    const socks = new Map();
    const r = {
      key, env, junked: 0,
      state: { storage: { get: async (k) => structuredClone(store.get(k)), put: async (k, v) => { store.set(k, structuredClone(v)); }, delete: async (k) => store.delete(k) } },
      store, _all: () => socks.entries(), _send: (ws, s) => { ws.got.push(JSON.parse(s)); return true; }, _junk: () => { r.junked++; },
      join(id, extra = {}) { const ws = { got: [] }; socks.set(ws, { id, key, ...extra }); return { ws, a: socks.get(ws) }; },
      async fetch(req) {
        const p = new URL(req.url).pathname;
        if (p === SEV_INTERNAL_BOOK) return staffBookInternal(r);
        if (p === SEV_INTERNAL_TELL) return staffTellInternal(r, req);
        if (p === SEV_INTERNAL_CALL) return staffCallInternal(r, req);
        if (p === EVENT_KILLS_INTERNAL) return eventKillsInternal(r, req);
        if (p === RELAY_INTERNAL_CFG && key === SOCIAL_ROOM && cfg) return Response.json(cfg);
        return new Response('no', { status: 404 });
      },
    };
    rooms.set(key, r);
    return r;
  }
  return { env, hub: room(SOCIAL_ROOM), room: (k) => rooms.get(k) ?? room(k) };
}

/** A tagged kill as the game server's batch carries it. */
const killEv = (s, more = {}) => ({ s, ci: CI, k: 'kill', t: 7, l: 3, e: TAG, r: EVENT_ROLE_PACK, q: CELL, a: 'acctA', h: 40, w: [], ...more });
const word = (n, more = {}) => ({ k: 'w', id: EV.id, px: EV.px, py: EV.py, n, s: 1, bu: 0, bk: 0, fb: 0, h: n, ...more });

async function staged(mode, ev = EV) {
  eventKillsForget();
  const R = relay(mode ? { EVENT_KILLS: mode } : {});
  await takeStaffEventOrder(R.hub, { o: 'sevent', op: 'start', ev }, Date.now());
  const cell = R.room(CELL);
  const ann = cell.join('ann', { sub: 'acctA', name: 'Ann', pose: poseOn(ev.px, ev.py) });
  return { R, cell, ann, led: () => cell._sevLed?.get(ev.id) };
}

test('event kills: the setting is the hub’s word over the var, and page with neither', async () => {
  eventKillsForget();
  assert.equal(await eventKillsMode(relay().env), 'page');
  eventKillsForget();
  assert.equal(await eventKillsMode(relay({ EVENT_KILLS: 'server' }).env), 'server');
  eventKillsForget();
  assert.equal(await eventKillsMode(relay({ EVENT_KILLS: 'server' }, { eventKills: 'log' }).env), 'log', 'the hub’s word stands over the var');
  eventKillsForget();
  assert.equal(await eventKillsMode(relay({ EVENT_KILLS: 'loud' }).env), 'page', 'a word that is no mode');
});

test('staff event under page: the kills door hands nothing on, and the page’s word credits as it always did', async () => {
  const { R, cell, ann, led } = await staged(null);
  assert.equal(await tellEventKills(R.env, 'p1', [killEv(1), killEv(2)]), 0);
  await staffEventWord(cell, ann.ws, ann.a, word(3), Date.now());
  assert.deepEqual([led().n, led().sk], [3, undefined]);
});

test('staff event under server: the page’s word credits no death and no fall, and the game server’s kills move the meter, call the boss and fell it', async () => {
  const { R, cell, ann, led } = await staged('server');
  const far = cell.join('far', { sub: 'acctB', name: 'Bo', pose: poseOn(EV.px, EV.py) });
  const t0 = Date.now();
  // a changed page says the whole event was killed and its boss fell
  await staffEventWord(cell, ann.ws, ann.a, word(6, { bu: 1, bk: 1 }), t0);
  assert.deepEqual([led().n, led().bd, led().bk, led().a.acctA.h], [0, 0, 0, 0], 'a word is who is here, and nothing more');
  // the server's kills: two of Ann's, one of a foe of no kind of the event's, one in another cell, one no blow gave
  const told = await tellEventKills(R.env, 'p1', [killEv(1), killEv(2), killEv(3, { t: 99 }), killEv(4, { q: worldRoom(EV.px + 64, EV.py) }), killEv(5, { nb: 1 })]);
  assert.equal(told, 5, 'each kill handed to the cell it fell in');
  assert.deepEqual([led().n, led().a.acctA.h, led().a.acctA.n], [3, 2, 2], 'the meter by every death of the event’s, the killer’s count by its own');
  assert.equal(led().bd, 1, 'the meter called the boss');
  assert.equal(far.ws.got.at(-1).n, 3, 'said to the place');
  assert.equal(R.hub._sevLive.get(EV.id).n, 3, 'told to the hub');
  // the batch sent again counts nothing twice
  await tellEventKills(R.env, 'p1', [killEv(1), killEv(2)]);
  assert.equal(led().n, 3);
  // the page says its boss stood; a foe its page calls the chief, of the boss's kind, is no fall
  await staffEventWord(cell, ann.ws, ann.a, word(0, { bu: 1 }), t0 + 1000);
  assert.equal(led().bu, 1);
  await tellEventKills(R.env, 'p1', [killEv(6, { t: EV.b, r: 2, h: 900 })]);
  assert.equal(led().bk, 0);
  // Ann's third kill earns her the reward; Bo fells the boss by the server's own mark
  await tellEventKills(R.env, 'p1', [killEv(7)]);
  await tellEventKills(R.env, 'p1', [killEv(1, { ci: `r${'0b'.repeat(10)}`, a: 'acctB', t: EV.b, r: EVENT_ROLE_CHIEF, h: 900 })]);
  assert.equal(R.hub._sevBook.length, 0, 'its fall ended the event');
  assert.deepEqual(ann.ws.got.find((m) => m.k === 'bd')?.top, [['Ann', 3, 0]], 'the board by the server’s kills');
  assert.ok(ann.ws.got.some((m) => m.k === 'rc'), 'and Ann’s receipt');
});

test('staff event under log: the page’s word credits as it always did, the server’s kills are counted beside it, and a place that differs is logged once', async (t) => {
  const lines = [];
  t.mock.method(console, 'log', (s) => lines.push(String(s)));
  const { R, cell, ann, led } = await staged('log');
  const t0 = Date.now();
  await staffEventWord(cell, ann.ws, ann.a, word(2), t0);
  await tellEventKills(R.env, 'p1', [killEv(1), killEv(2)]);
  assert.deepEqual([led().n, led().sk.n], [2, 2], 'the two agree');
  // the page says one more than the server killed: logged once the feed’s lag has passed
  await staffEventWord(cell, ann.ws, ann.a, word(3), t0 + 1000);
  assert.equal(lines.length, 0, 'the kill may still be on its way');
  await staffEventWord(cell, ann.ws, ann.a, word(3), t0 + 1000 + EVENT_KILL_GRACE_MS);
  assert.deepEqual(lines, [`[event kills] staff event ${EV.id}: meter: the page's word credited 3, the game server's kills 2`]);
  await staffEventWord(cell, ann.ws, ann.a, word(3), t0 + 2000 + EVENT_KILL_GRACE_MS);
  assert.equal(lines.length, 1, 'once an event and place');
  assert.equal(led().n, 3, 'and the page’s word is what was credited');
  await tellEventKills(R.env, 'p1', [3, 4, 5, 6, 7, 8].map((s) => killEv(s)));
  assert.equal(led().sk.n, EV.n, 'the server’s count, too, stops at the event’s total');
});

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;

test('event kills, the whole road: a staff event’s foe held and killed on the game server reaches the event’s meter through the home feed', { skip: !files }, async (t) => {
  const { R, led } = await staged('server', { ...EV, n: 30, m: 12 });
  // the home feed's batch goes to a door that opens it and hands it on as the relay's event door does
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const fetch = async (url, init) => {
    const opened = await openGsEvs(init.body, init.headers[GS_EV_SIG_HEADER], kp.publicKey, { subtle: globalThis.crypto.subtle, nowMs: Date.now(), audience: 'beta' });
    assert.ok(opened.ok, opened.error);
    await tellEventKills(R.env, opened.batch.p, opened.batch.evs.filter(gsEvValid));
    return Response.json({ ok: true, homes: 1, applied: opened.batch.evs.length, unheld: 0, bad: 0 });
  };
  const feed = createHomeFeed({ url: 'http://relay', key: kp.privateKey, audience: 'beta', fetch, log: () => {}, waitMs: 5, reportMs: 0, retryMs: 5 });
  t.after(() => feed.close(10));
  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  const at = [10000, -3, 21800];
  const seat = { rid: 'rid-ann', account: 'acctA', ci: CI, roomKey: CELL, name: 'Ann', sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...at] } }, send: () => {} };
  openSeatEvents(seat, (ev) => feed.push(ev), new Map());
  for (let n = 1; n <= 2; n++) {
    const f = await foes.askStand(seat, readGsStand({ t: 'stand', n, m: 7, p: [...at], ld: 1, ek: TAG }), 1000 + n).stood;
    f.entity.health = 0.001;
    for (let k = 0; !f.dead && k < 60; k++) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, 4000 + k * 1000);
    assert.equal(f.dead, true);
  }
  await feed.flush();
  assert.deepEqual([led()?.n, led()?.a.acctA.h], [2, 2], 'the meter moved by the server’s two kills');
});
