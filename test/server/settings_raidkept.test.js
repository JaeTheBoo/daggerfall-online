// A raid's kills that the game server tells before any player's word from the town has made the raid's ledger
// (server/src/raidKills.js raidKeptFold): kept in the town's cell and counted once the first word makes the ledger,
// never answered and dropped. On real Rooms over fake state (test/fakeRoom.mjs), the kills through the Worker's half
// of the door (eventKills.js tellEventKills), the word through the cell's own socket.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { RAID_KILLS_KEPT_MS } from '../../server/src/raidKills.js';
import { raidLedgerId, raidDaySlots, raidKindOfTuple } from '../../src/net/raid/raidLaw.js';
import { EVENT_ROLE_PACK } from '../../src/net/eventKillLaw.js';
import { raidLedgerKey, worldRoom, wallMsForClassicMinutes, PIXEL_UNITS } from '../../src/net/wire.js';

const PX = 207;
const PY = 213;
const CELL = worldRoom(PX, PY);
const CI = `r${'0a'.repeat(10)}`;
const ORC = 7;
const on = { x: PX * PIXEL_UNITS + PIXEL_UNITS / 2, y: 0, z: (499 - PY) * PIXEL_UNITS + PIXEL_UNITS / 2, yaw: 0, pitch: 0 };

/** A day's raid of orcs whose count is every death, its word, and the wall clock it is live at. */
function orcRaid() {
  for (let day = 600; day < 700; day++) {
    for (const slot of raidDaySlots(day)) {
      const [st, tg, ty] = slot.split('.').map(Number);
      const key = `3:7:${day}`;
      if (ty === 2 && raidKindOfTuple(key, st, tg, ty) !== 'defend') return { word: { t: 'raid', k: 'w', key, st, tg, ty, px: PX, py: PY, n: 0, s: 1 }, clock: wallMsForClassicMinutes(st + 10) };
    }
  }
  throw new Error('no raid of orcs in the days looked at');
}

async function staged(t, mode) {
  const { word, clock } = orcRaid();
  const realNow = Date.now;
  const t0 = realNow();
  Date.now = () => clock + (realNow() - t0);
  t.after(() => {
    Date.now = realNow;
  });
  eventKillsForget();
  const R = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: mode } });
  const cell = R.room(CELL);
  const env = { ROOMS: R.ROOMS, EVENT_KILLS: mode };
  const kill = (s, more = {}) => ({ s, ci: CI, k: 'kill', t: ORC, l: 3, e: word.key, r: EVENT_ROLE_PACK, q: CELL, a: 'acctA', h: 40, w: [], ...more });
  const ledger = () => cell.store.get(raidLedgerKey(raidLedgerId(word)));
  const say = async () => {
    const ws = cell.connect();
    await cell.hello(ws, 'anna', on, { tokenSub: 'acctA' });
    await cell.raw(ws, JSON.stringify(word));
    return ws;
  };
  return { env, cell, kill, ledger, say, word };
}

test('settings, raid kills: kills told before any word made the raid’s ledger are kept, and counted once the first word makes it', async (t) => {
  const { env, kill, ledger, say } = await staged(t, 'server');
  assert.equal(await tellEventKills(env, 'p1', [kill(1), kill(2)]), 2, 'the town’s cell took them');
  assert.equal(ledger(), undefined, 'no ledger yet: nobody has said a word from the town');
  await tellEventKills(env, 'p1', [kill(2)]);
  await say();
  assert.deepEqual([ledger().n, ledger().a.acctA.n], [2, 2], 'both kills counted once, the one sent again too');
  await tellEventKills(env, 'p1', [kill(3)]);
  assert.equal(ledger().n, 3, 'and the kills after it as before');
});

test('settings, raid kills: under log a kept kill is counted beside the words, and one kept past its while is not', async (t) => {
  const { env, kill, ledger, say } = await staged(t, 'log');
  await tellEventKills(env, 'p1', [kill(1)]);
  await say();
  assert.deepEqual([ledger().n, ledger().sk?.n], [0, 1], 'the words’ count, and the server’s kill beside it');
  const late = await staged(t, 'server');
  await tellEventKills(late.env, 'p2', [late.kill(1)]);
  // the kill as it would stand had it waited longer than any raid lasts
  const kept = late.cell.store.get(`raidkills:${late.word.key}`);
  late.cell.store.set(`raidkills:${late.word.key}`, kept.map((e) => ({ ...e, at: e.at - RAID_KILLS_KEPT_MS })));
  await late.say();
  assert.equal(late.ledger().n, 0, 'a kill kept longer than any raid lasts is no kill of this raid');
});
