// A town raid's ledger credited from the game server's kills (server/src/raidKills.js) by the relay's setting
// `eventKills`, on real Rooms over fake state (test/fakeRoom.mjs): the kills reach the raided town's cell through the
// Worker's half of the door (eventKills.js tellEventKills), as the game server's batch does.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { raidKillsCompared } from '../../server/src/raidKills.js';
import { newRaidLedger, raidLedgerId, raidKindOfTuple, raidDaySlots, RAID_START_LAST, RAID_DAY_MINUTES } from '../../src/net/raid/raidLaw.js';
import { EVENT_ROLE_PACK, EVENT_ROLE_CHIEF, EVENT_KILL_GRACE_MS } from '../../src/net/eventKillLaw.js';
import { raidLedgerKey, sharedClassicMinutes, worldRoom, wallMsForClassicMinutes, PIXEL_UNITS } from '../../src/net/wire.js';

const PX = 207;
const PY = 213;
const CELL = worldRoom(PX, PY);
const CI = `r${'0a'.repeat(10)}`;
const ORC = 7;

/** A live raid of orcs on the town at (PX, PY), its ledger already made by Ann's word from the town. */
function raidNow(now = Date.now()) {
  const g = Math.floor(sharedClassicMinutes(now));
  const day = Math.floor(g / RAID_DAY_MINUTES);
  let st = Math.min(g - 5, day * RAID_DAY_MINUTES + RAID_START_LAST);
  // a raid of any kind but the Standard's, whose count is every third death (eventkill_law.test.js)
  while (raidKindOfTuple(`3:7:${day}`, st, 3, 2) === 'defend') st--;
  const led = newRaidLedger({ key: `3:7:${day}`, st, tg: 3, ty: 2, px: PX, py: PY }, now, 'acctA');
  led.a.acctA = { nm: 'Ann', n: 0, s: 0, last: now };
  return led;
}

async function staged(mode) {
  eventKillsForget();
  const R = fakeRooms({ vars: mode ? { EVENT_KILLS: mode } : {} });
  const cell = R.room(CELL);
  const led = raidNow();
  const id = raidLedgerId(led);
  cell.store.set(raidLedgerKey(id), led);
  const ws = cell.connect();
  await cell.hello(ws, 'anna', null, { tokenSub: 'acctA' });
  const env = { ROOMS: R.ROOMS, ...(mode ? { EVENT_KILLS: mode } : {}) };
  const kill = (s, more = {}) => ({ s, ci: CI, k: 'kill', t: ORC, l: 3, e: led.key, r: EVENT_ROLE_PACK, q: CELL, a: 'acctA', h: 40, w: [], ...more });
  return { R, cell, ws, env, kill, ledger: () => cell.store.get(raidLedgerKey(id)) };
}

test('raid under page: no kill is handed on, and the ledger is the words’ alone', async () => {
  const { env, kill, ledger } = await staged(null);
  assert.equal(await tellEventKills(env, 'p1', [kill(1), kill(2)]), 0);
  assert.deepEqual([ledger().n, ledger().sk], [0, undefined]);
});

test('raid under server: the game server’s kills of the party move the count, strike their strikers, and cleanse the town at the target', async () => {
  const { env, kill, ledger, ws } = await staged('server');
  await tellEventKills(env, 'p1', [kill(1, { w: ['acctB'] }), kill(2, { t: 145 }), kill(3, { q: worldRoom(PX + 64, PY) })]);
  assert.deepEqual([ledger().n, ledger().a.acctA.n, ledger().a.acctA.s, ledger().a.acctB.s], [1, 1, 1, 1], 'an orc of the party counts; a knight, and a kill in another cell, do not');
  assert.equal(ws.sent.filter((m) => m.t === 'raid' && m.k === 'st').at(-1)?.n, 1, 'the count said to the cell');
  await tellEventKills(env, 'p1', [kill(1, { w: ['acctB'] })]);
  assert.equal(ledger().n, 1, 'a batch sent again counts nothing twice');
  // the leader falls by a mate's blow, and a raider by no blow at all: the target, and the cleanse
  await tellEventKills(env, 'p1', [kill(4, { t: 24, r: EVENT_ROLE_CHIEF, a: 'acctB', ci: `r${'0b'.repeat(10)}` }), kill(5, { nb: 1 })]);
  assert.equal(ledger().n, 3);
  assert.ok(ledger().cl, 'cleansed');
  assert.deepEqual(ledger().cl.top, ['Ann'], 'Ann struck and stood in the town; Bo struck and never said she stood there');
  assert.ok(ws.sent.some((m) => m.t === 'raid' && m.k === 'cl'), 'the cleanse said to the cell');
  await tellEventKills(env, 'p1', [kill(6)]);
  assert.equal(ledger().n, 3, 'nothing after the cleanse');
});

test('raid under server: a word from the town says who is here, and no death and no strike of its own', async () => {
  const D = 600;
  const slot = [...raidDaySlots(D)].map((x) => x.split('.').map(Number))[0];
  const [st, tg, ty] = slot;
  const on = { x: PX * PIXEL_UNITS + PIXEL_UNITS / 2, y: 0, z: (499 - PY) * PIXEL_UNITS + PIXEL_UNITS / 2, yaw: 0, pitch: 0 };
  const word = { t: 'raid', k: 'w', key: `3:7:${D}`, st, tg, ty, px: PX, py: PY, n: 3, s: 1 };
  const realNow = Date.now;
  const clock = wallMsForClassicMinutes(st + 10);
  Date.now = () => clock;
  try {
    const said = async (mode) => {
      eventKillsForget();
      const cell = fakeRooms({ now: () => clock, vars: mode ? { EVENT_KILLS: mode } : {} }).room(CELL);
      const ws = cell.connect();
      await cell.hello(ws, 'anna', on, { tokenSub: 'acctA' });
      await cell.raw(ws, JSON.stringify(word));
      const led = cell.store.get(raidLedgerKey(raidLedgerId(word)));
      return [led.n, led.a.acctA.n, led.a.acctA.s];
    };
    assert.deepEqual(await said(null), [3, 3, 1], 'the page’s word credits under page');
    assert.deepEqual(await said('server'), [0, 0, 0], 'and is who is here under server');
  } finally {
    Date.now = realNow;
  }
});

test('raid under log: the game server’s kills are counted beside the words, and a count that differs is logged once', async (t) => {
  const lines = [];
  t.mock.method(console, 'log', (s) => lines.push(String(s)));
  const { env, kill, ledger } = await staged('log');
  await tellEventKills(env, 'p1', [kill(1), kill(2), kill(3, { t: 145 })]);
  assert.deepEqual([ledger().n, ledger().sk.n], [0, 2], 'the count is the words’; the server’s two orcs beside it');
  const led = ledger();
  raidKillsCompared(led, Date.now() + EVENT_KILL_GRACE_MS + 1000);
  raidKillsCompared(led, Date.now() + EVENT_KILL_GRACE_MS + 2000);
  assert.deepEqual(lines.filter((s) => s.startsWith('[event kills]')), [`[event kills] raid ${led.key}: count: the page's word credited 0, the game server's kills 2`]);
  await tellEventKills(env, 'p1', [kill(4), kill(5), kill(6)]);
  assert.equal(ledger().sk.n, 3, 'the server’s count, too, stops at the target');
});
