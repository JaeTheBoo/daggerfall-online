// A raid's, a serpent's and a region's Renown while a realm character's Renown is the server's (OWN_MODE
// skills:server). A raid pays its Renown on a receipt whose part the game server saw (server/src/raidKills.js
// raidStrikeSeen, server-account/src/raids.js); a serpent's receipt is its fight's own record, the relay's; and a
// kill names the region it was earned in (game-server/src/killRegion.js), where a war guild's seat counts it.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { fakeRooms } from '../fakeRoom.mjs';
import { standService } from '../accountDb.mjs';
import { regionOfLevel } from '../../game-server/src/killRegion.js';
import { tellEventKills } from '../../server/src/eventKills.js';
import { eventKillsForget } from '../../server/src/eventKillsMode.js';
import { raidLedgerId, raidDaySlots, RAID_PARTY_KINDS } from '../../src/net/raid/raidLaw.js';
import { mintRaidReceipt, readRaidReceipt, raidReceiptValid } from '../../src/net/raid/raidReceipt.js';
import { mintSerpentReceipt } from '../../src/net/serpent/serpentReceipt.js';
import { importReceiptKey } from '../../src/net/gate/gateReceipt.js';
import { EVENT_ROLE_PACK } from '../../src/net/eventKillLaw.js';
import { killRenownOk, killRegionsOk, killRenownOf } from '../../src/net/realm/killRenown.js';
import { renownRaidXp } from '../../src/net/renown.js';
import { raidLedgerKey, worldRoom, wallMsForClassicMinutes, PIXEL_UNITS, WORLD_CELL } from '../../src/net/wire.js';

const { subtle } = globalThis.crypto;
const PX = 207;
const PY = 213;
const CELL = worldRoom(PX, PY);

test('a kill names its room\'s region: a cell by the map at its middle, a place keyed by its region, a place\'s row, none past what a seat stands in (mutants: the cell\'s middle; the row read)', () => {
  const asked = [];
  const maps = { getRegionIndexAt: (x, y) => (asked.push([x, y]), 21) };
  assert.equal(regionOfLevel({ roomKey: 'world:12,27', maps, location: { field: true, regionIndex: 0 } }), 21);
  assert.deepEqual(asked, [[12 * WORLD_CELL + WORLD_CELL / 2, 27 * WORLD_CELL + WORLD_CELL / 2]], 'read at the cell\'s middle');
  assert.equal(regionOfLevel({ roomKey: 'dungeon:m1234', location: { regionIndex: 17 } }), 17, 'a dungeon\'s row');
  assert.equal(regionOfLevel({ roomKey: 'town:65.anvil', location: null }), 65, 'a town past the Bay, keyed by its region');
  assert.equal(regionOfLevel({ roomKey: 'world:90,10', maps: { getRegionIndexAt: () => 64 } }), 64, 'a cell past the Bay');
  assert.equal(regionOfLevel({ roomKey: 'town:99.nowhere' }), null, 'no seat stands past the last region');
  assert.equal(regionOfLevel({ roomKey: 'interior:m5', location: { field: true, regionIndex: 0 } }), null, 'a field\'s row names no region');
  // the event law takes a region a seat stands in, and the home tells -1 for none
  assert.equal(killRenownOk({ k: 'kill', rg: 21 }), true);
  assert.equal(killRenownOk({ k: 'kill', rg: 99 }), false, 'a region no seat stands in is no event');
  assert.equal(killRenownOk({ k: 'kill', rg: '21' }), false);
  assert.equal(killRenownOf({ k: 'kill', l: 3 }).g, -1);
  assert.equal(killRegionsOk([21, -1], 2), true);
  assert.equal(killRegionsOk([21], 2), false, 'one for each kill');
  assert.equal(killRegionsOk([99, -1], 2), false);
});

/** A raid on the town at (PX, PY) in its window, the cell's sockets of Ann and Cato said from the town's pixel. */
async function raidAt(mode) {
  const D = 600;
  const [st, tg, ty] = [...raidDaySlots(D)].map((x) => x.split('.').map(Number))[0];
  const key = `3:7:${D}`;
  let clock = wallMsForClassicMinutes(st + 10);
  const realNow = Date.now;
  Date.now = () => clock;
  eventKillsForget();
  const R = fakeRooms({ now: () => clock, vars: { EVENT_KILLS: mode } });
  const cell = R.room(CELL);
  const on = { x: PX * PIXEL_UNITS + PIXEL_UNITS / 2, y: 0, z: (499 - PY) * PIXEL_UNITS + PIXEL_UNITS / 2, yaw: 0, pitch: 0 };
  const ann = cell.connect();
  await cell.hello(ann, 'anna', on, { tokenSub: 'acctA' });
  const cato = cell.connect();
  await cell.hello(cato, 'cato', on, { tokenSub: 'acctC' });
  const word = (ws, n) => cell.raw(ws, JSON.stringify({ t: 'raid', k: 'w', key, st, tg, ty, px: PX, py: PY, n, s: 1 }));
  const ledger = () => cell.store.get(raidLedgerKey(raidLedgerId({ key, st, tg, ty, px: PX, py: PY })));
  const kill = (s, a) => ({ s, ci: `r${'0a'.repeat(10)}`, k: 'kill', t: RAID_PARTY_KINDS[ty][0], l: 3, e: key, r: EVENT_ROLE_PACK, q: CELL, a, h: 40, w: [] });
  const env = { ROOMS: R.ROOMS, EVENT_KILLS: mode };
  const later = (ms) => { clock += ms; };
  return { tg, word, ledger, kill, env, ann, cato, later, done: () => { Date.now = realNow; } };
}

test('a raid\'s cleanse marks the receipt of each earner the game server saw strike one of its party: under log by the kills it heard, under server every earner; a part the page alone said carries no mark (mutants: the strikers kept under log; the mark minted)', async (t) => {
  const r = await raidAt('log');
  t.after(r.done);
  await r.word(r.ann, 1);
  // the game server saw Ann strike an orc of the party; Cato's part is his page's word alone
  assert.equal(await tellEventKills(r.env, '00aa11bb22cc33dd', [r.kill(1, 'acctA')]), 1);
  assert.deepEqual(r.ledger().sk.s, { acctA: 1 });
  for (let n = 2; !r.ledger().cl && n <= r.tg + 1; n++) {
    r.later(2_000);
    await r.word(r.ann, 1);
    await r.word(r.cato, n);
  }
  const led = r.ledger();
  assert.ok(led.cl, `cleansed: ${led.n} of ${r.tg}`);
  assert.equal(readRaidReceipt(led.rc.acctA)?.v, 1, 'Ann\'s part the server saw');
  assert.equal(readRaidReceipt(led.rc.acctC)?.v, undefined, 'Cato\'s part the page alone said');
  assert.equal(raidReceiptValid({ ...readRaidReceipt(led.rc.acctA), signed: undefined, v: 2 }), false, 'a mark is 1 or none');
});

test('skills:server: a raid pays its Renown only on a part the server saw, the rest of the claim stands; under page every receipt pays as before; a serpent\'s receipt, the relay\'s own record, pays; a forged receipt pays nothing (mutants: the mark read; the realm character alone)', async (t) => {
  const realNow = Date.now;
  t.after(() => { Date.now = realNow; });
  for (const mode of ['skills:server', null]) {
    const svc = await standService(mode ? { OWN_MODE: mode } : {});
    const nowS = Math.floor(Date.now() / 1000);
    const gm = await svc.seated(mode ? 'Raider' : 'Raidpage');
    const claim = async (w, v) => svc.call('/v1/raid/claim', { receipt: await mintRaidReceipt({ w, s: gm.id, c: 7, y: 2, ...(v ? { v } : {}) }, svc.gateKey, { subtle, nowS }), character: gm.character }, gm.secret);
    const seen = await claim('3:7:600', 1);
    assert.deepEqual([seen.status, seen.body.recorded, seen.body.renown?.credited], [200, true, renownRaidXp(1)], `the server saw this part: ${JSON.stringify(seen.body)}`);
    const said = await claim('3:8:600', null);
    assert.equal(said.body.recorded, true, 'the cleanse is the account\'s either way');
    if (mode) assert.equal(said.body.renown?.credited ?? 0, 0, 'a part the page alone said pays no Renown');
    else assert.ok(said.body.renown?.credited > 0, 'under page it pays as before');
    // the serpent: a ship's part in the relay's own fight
    const fell = await svc.call('/v1/serpent/claim', { receipt: await mintSerpentReceipt({ d: 363, b: 'sethrakul', s: gm.id, c: 99, x: 'dealt', h: 4, l: 20 }, svc.gateKey, { subtle, nowS }), character: gm.character }, gm.secret);
    assert.equal(fell.status, 200, JSON.stringify(fell.body));
    assert.ok(fell.body.renown?.credited > 0, `the serpent pays its Renown: ${JSON.stringify(fell.body.renown)}`);
    // a cheat signs its own receipts
    const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const own = await importReceiptKey(Buffer.from(new Uint8Array(await subtle.exportKey('pkcs8', kp.privateKey))).toString('base64'), { subtle });
    const forged = await svc.call('/v1/raid/claim', { receipt: await mintRaidReceipt({ w: '3:9:600', s: gm.id, c: 8, y: 2, v: 1 }, own, { subtle, nowS }), character: gm.character }, gm.secret);
    assert.deepEqual([forged.status, forged.body.error], [400, 'receipt']);
    const sea = await svc.call('/v1/serpent/claim', { receipt: await mintSerpentReceipt({ d: 365, b: 'sethrakul', s: gm.id, c: 9, x: 'dealt', h: 4, l: 20 }, own, { subtle, nowS }), character: gm.character }, gm.secret);
    assert.deepEqual([sea.status, sea.body.error], [400, 'receipt']);
  }
});
