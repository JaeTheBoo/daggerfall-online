// A town raid under the relay's setting `eventKills` = `server`, from end to end: the raid's ledger made by a player's
// word from the town on a real cell Room (test/fakeRoom.mjs), the raiders and their leader held and killed on a real
// game server room, each kill told through the real home feed to the relay's real event door (characterHome.js
// gsEvDoor), handed to the town's cell and folded into the raid's count until the town is cleansed. The town's cell
// does not answer the first kills it is handed: they are kept and sent again, and none is counted twice.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { gsEvDoor } from '../../server/src/characterHome.js';
import { EVENT_KILLS_INTERNAL } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { raidLedgerId, raidKindOfTuple, raidDaySlots } from '../../src/net/raid/raidLaw.js';
import { RAID_LEADER_KINDS } from '../../src/systems/raidKinds.js';
import { raidLedgerKey, worldRoom, wallMsForClassicMinutes, PIXEL_UNITS } from '../../src/net/wire.js';
import { createHomeFeed } from '../../game-server/src/homeFeed.js';
import { openSeatEvents } from '../../game-server/src/seatEvents.js';
import { loadGameFiles, fieldLevel } from '../../game-server/src/levels.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { readGsStand } from '../../src/net/gsWire.js';

const ARENA2 = process.env.ARENA2_PATH;
const files = ARENA2 ? loadGameFiles(ARENA2) : null;
const PX = 207;
const PY = 213;
const CELL = worldRoom(PX, PY);
const CI = `r${'0a'.repeat(10)}`;
const ORCS = 2;
const ORC = 7;
const LEADER = RAID_LEADER_KINDS[ORCS];

/** A day's raid of orcs whose count is every death (no Standard's), and the classic minute it is live at. */
function orcRaid() {
  for (let day = 600; day < 700; day++) {
    for (const slot of raidDaySlots(day)) {
      const [st, tg, ty] = slot.split('.').map(Number);
      const key = `3:7:${day}`;
      if (ty === ORCS && tg <= 25 && raidKindOfTuple(key, st, tg, ty) !== 'defend') return { key, st, tg, ty };
    }
  }
  throw new Error('no raid of orcs in the days looked at');
}

/** Waits, in real time, until `fn` holds. */
async function until(fn, ms = 8000) {
  const end = performance.now() + ms;
  while (!fn()) {
    if (performance.now() > end) throw new Error(`timed out waiting for ${fn}`);
    await new Promise((resolve) => setTimeout(resolve, 10));
  }
}

test('settings, event kills: a town raid under the server’s count is cleansed by the kills of its raiders and leader on the game server, the ones its cell missed sent again', { skip: !files }, async (t) => {
  const raid = orcRaid();
  const realNow = Date.now;
  const t0 = realNow();
  const clock = wallMsForClassicMinutes(raid.st + 10);
  Date.now = () => clock + (realNow() - t0);
  t.after(() => {
    Date.now = realNow;
  });
  eventKillsForget();
  const R = fakeRooms({ now: () => Date.now(), vars: { EVENT_KILLS: 'server' } });
  const cell = R.room(CELL);
  const ws = cell.connect();
  const on = { x: PX * PIXEL_UNITS + PIXEL_UNITS / 2, y: 0, z: (499 - PY) * PIXEL_UNITS + PIXEL_UNITS / 2, yaw: 0, pitch: 0 };
  await cell.hello(ws, 'anna', on, { tokenSub: 'acctA' });
  await cell.raw(ws, JSON.stringify({ t: 'raid', k: 'w', key: raid.key, ...raid, px: PX, py: PY, n: 0, s: 1 }));
  const ledger = () => cell.store.get(raidLedgerKey(raidLedgerId({ ...raid, px: PX, py: PY })));
  assert.equal(ledger()?.n, 0, 'the raid’s ledger stands, made by Ann’s word from the town');

  // the town's cell takes no kills at first: both of the door's tries fail
  let down = 2;
  const ROOMS = {
    idFromName: R.ROOMS.idFromName,
    get: (id) => ({
      fetch: async (req) => {
        if (new URL(req.url).pathname === EVENT_KILLS_INTERNAL && down > 0) {
          down--;
          throw new Error('the cell is down');
        }
        return R.ROOMS.get(id).fetch(req);
      },
    }),
  };
  const homes = [];
  const CHARACTERS = {
    idFromName: (n) => n,
    get: () => ({
      fetch: async (req) => {
        const ask = await req.json();
        homes.push(...ask.evs.map((e) => e.s));
        return Response.json({ ok: true, applied: ask.evs.length });
      },
    }),
  };
  const kp = await globalThis.crypto.subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(new Uint8Array(await globalThis.crypto.subtle.exportKey('raw', kp.publicKey))).toString('base64url');
  const env = { ROOMS, CHARACTERS, CHAR_HOME: 'on', VAULT_KEY: 'a-vault-key', GS_GRANT_PUBLIC_KEY: pub, GS_GRANT_AUDIENCE: 'beta', EVENT_KILLS: 'server' };
  const feed = createHomeFeed({ url: 'http://relay', key: kp.privateKey, audience: 'beta', fetch: (url, init) => gsEvDoor(new Request(url, init), env), log: () => {}, waitMs: 5, reportMs: 0, retryMs: 20 });
  t.after(() => feed.close(10));

  const foes = new RoomFoes({ level: fieldLevel(files, CELL), log: () => {} });
  await foes.stand(5);
  const at = [10000, -3, 21800];
  const seat = { rid: 'rid-ann', account: 'acctA', ci: CI, roomKey: CELL, name: 'Ann', sheet: null, level: 5, shadow: { anchored: true, motor: { pos: [...at] } }, send: () => {} };
  openSeatEvents(seat, (ev) => feed.push(ev), new Map());
  const fell = async (n, more) => {
    const f = await foes.askStand(seat, readGsStand({ t: 'stand', n, p: [...at], ld: 1, ek: raid.key, ...more }), 1000 + n).stood;
    assert.ok(f, `raider ${n} is held`);
    f.entity.health = 0.001;
    // the server rolls each blow, and a seat with no sheet seldom lands one on the raid's leader: tries enough for it
    for (let k = 0; !f.dead && k < 2000; k++) foes.hit(seat, { i: f.i, kind: 'melee', dmg: 0, xs: true }, 4000 + n * 10_000_000 + k * 1000);
    assert.equal(f.dead, true, `raider ${n} fell to Ann’s blow`);
  };
  await fell(1, { m: ORC });
  await until(() => down === 0 && homes.length >= 1);
  for (let n = 2; n < raid.tg; n++) await fell(n, { m: ORC });
  await fell(raid.tg, { m: LEADER, z: 1, rl: 1, bt: 0 });
  await until(() => !!ledger()?.cl);
  assert.equal(ledger().n, raid.tg, 'every raider counted once, the first one too, which the cell missed and was sent again');
  assert.equal(ledger().a.acctA.n, raid.tg, 'each of them Ann’s');
  assert.ok(homes.filter((s) => s === homes[0]).length >= 2, 'the first kill went to its home twice, which applies it once');
  assert.ok(ws.sent.some((m) => m.t === 'raid' && m.k === 'cl'), 'the cleanse said to the town');
});
