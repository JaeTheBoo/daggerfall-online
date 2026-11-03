// The bot fleet at scale (tools/loadFleet.mjs and tools/lib/fleet*.mjs): its plan, its threads, its guests, its ways
// to the services, its bodies on the game server and its report. The honest walker is replayed against the server's
// own judgement where the game files are (ARENA2_PATH).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { spawnSync } from 'node:child_process';
import { pathToFileURL, fileURLToPath } from 'node:url';

import { SOCKETS_MAX, isCellRoom, worldPixelOk, worldRoom } from '../../src/net/wire.js';
import { inBay } from '../../src/world/tamriel/tamrielFrame.js';
import {
  planFleet,
  threadsFor,
  rampOf,
  guestsOf,
  guestLine,
  nextWindowMs,
  stepRow,
  fleetTable,
  costOf,
  CROWD_SIZE,
} from '../../tools/lib/fleetPlan.mjs';
import { countryPastBay } from '../../tools/lib/fleetPlaces.mjs';
import {
  accountWay,
  signUp,
  gsSocket,
  gsTally,
  freshCharacter,
  statsOf,
  saveOf,
  startBody,
  Walker,
  WALK,
  LOAD_KEY_HEADER,
  LOAD_IP_HEADER,
} from '../../tools/lib/fleetBot.mjs';
import { parseFleetArgs, autoThreads, treeCpuSeconds } from '../../tools/loadFleet.mjs';
import { LOAD_SERVICE } from '../../tools/loadHarness.mjs';

const ROOT = fileURLToPath(new URL('../../', import.meta.url));

/** Places enough for a fleet of 2,000, none read from the game files: towns in the Bay and cells past it too. */
function places() {
  const towns = Array.from({ length: 30 }, (_, i) => ({ px: 20 + i * 30, py: 200, mapId: 1000 + i, region: 17 }));
  const country = [
    ...Array.from({ length: 30 }, (_, i) => ({ px: 20 + i * 30, py: 260, mapId: null, region: 17 })),
    ...countryPastBay(12),
  ];
  const dungeons = Array.from({ length: 80 }, (_, i) => ({ room: `dungeon:m${5000 + i}`, px: 300, py: 300, region: 17 }));
  const interiors = Array.from({ length: 100 }, (_, i) => ({
    room: `interior:m${1000 + (i % 30)}.${65792 + i}`,
    px: 100,
    py: 200,
    mapId: 1000 + (i % 30),
    region: 17,
  }));
  return { towns, country, dungeons, interiors };
}

test('every step of the ramp holds the shares, and the crowds go past one layer', () => {
  const plan = planFleet(2000, places());
  const kinds = ['crowd', 'town', 'country', 'dungeon', 'interior'];
  const share = Object.fromEntries(kinds.map((k) => [k, plan.filter((b) => b.kind === k).length / plan.length]));
  for (const step of [100, 500, 1000, 2000]) {
    for (const k of kinds) {
      const n = plan.slice(0, step).filter((b) => b.kind === k).length;
      assert.ok(Math.abs(n - share[k] * step) <= 1, `${k} at ${step}: ${n}, not ${share[k] * step}`);
    }
  }
  const crowds = new Map();
  for (const b of plan) if (b.kind === 'crowd') crowds.set(b.room, (crowds.get(b.room) ?? 0) + 1);
  assert.equal(crowds.size, 2);
  for (const n of crowds.values()) assert.ok(n > SOCKETS_MAX && n === CROWD_SIZE);
  assert.ok(Math.abs(plan.filter((b) => b.gs).length / 2000 - 0.3) < 0.01);
});

test('the open country goes past the Bay, each cell a cell the world has', () => {
  const plan = planFleet(2000, places());
  const past = plan.filter((b) => b.kind === 'country' && !inBay(b.px, b.py));
  assert.ok(past.length > 0, 'some bots stand past the Bay');
  for (const b of past) {
    assert.ok(worldPixelOk(b.px) && worldPixelOk(b.py), `${b.px},${b.py}`);
    assert.ok(isCellRoom(b.room) && b.room === worldRoom(b.px, b.py));
  }
  for (const c of countryPastBay(12)) assert.ok(c.region >= 0 && c.region <= 70, `region ${c.region}`);
});

test('a kind with nowhere to stand gives its share to the towns', () => {
  const plan = planFleet(100, { towns: places().towns, country: places().country }, { crowds: 0 });
  assert.ok(plan.every((b) => !b.gs));
  assert.equal(plan.filter((b) => b.kind === 'town').length, 80);
});

test('threads keep a game-server room whole and share the cost', () => {
  const plan = planFleet(2000, places());
  const lists = threadsFor(plan, 6);
  assert.equal(lists.flat().length, 2000);
  const threadOf = new Map();
  lists.forEach((bots, t) => bots.forEach((n) => threadOf.set(n, t)));
  const roomThread = new Map();
  for (const b of plan.filter((x) => x.gs)) {
    if (!roomThread.has(b.room)) roomThread.set(b.room, threadOf.get(b.n));
    assert.equal(threadOf.get(b.n), roomThread.get(b.room), b.room);
  }
  const costs = lists.map((bots) => bots.reduce((s, n) => s + costOf(plan[n]), 0));
  assert.ok(Math.max(...costs) / Math.min(...costs) < 1.2, costs.join(','));
  assert.equal(autoThreads(plan, 64), Math.ceil(costs.reduce((a, b) => a + b, 0) / 300));
  assert.equal(autoThreads(plan, 4), 2);
});

test('the ramp rises, the kept guests read back, the window turns on the epoch', () => {
  assert.deepEqual(rampOf('100, 500,1000,2000'), [100, 500, 1000, 2000]);
  assert.throws(() => rampOf('100,100'));
  assert.throws(() => rampOf('50,2.5'));
  const base = 'https://accounts.example';
  const text =
    guestLine({ base, n: 1, id: 'g1', secret: 'old' }) +
    'not json\n' +
    guestLine({ base: 'https://other.example', n: 2, id: 'g2', secret: 's' }) +
    guestLine({ base, n: 1, id: 'g1', secret: 'new' }) +
    guestLine({ base, n: 3, id: 'g3' });
  const kept = guestsOf(text, base);
  assert.deepEqual([...kept.keys()], [1]);
  assert.equal(kept.get(1).secret, 'new');
  assert.equal(nextWindowMs(900_000 * 3 + 5, 900), 900_000 * 4);
});

test('the knobs: three addresses or none, and a remote run keeps its guests', () => {
  const remote = parseFleetArgs([
    '--accounts',
    'https://accounts.example',
    '--relay',
    'wss://relay.example',
    '--gs',
    'wss://gs.example',
  ]);
  assert.equal(remote.remote, true);
  assert.match(remote.guests, /guests-accounts\.example\.jsonl$/);
  assert.equal(parseFleetArgs([]).remote, false);
  assert.throws(() => parseFleetArgs(['--accounts', 'https://accounts.example']), /together/);
  assert.throws(() => parseFleetArgs(['--guests', 'g.jsonl']), /already running/);
  assert.throws(
    () => parseFleetArgs(['--accounts', 'http://10.0.0.1:80', '--relay', 'ws://127.0.0.1:1', '--gs', 'ws://127.0.0.1:2']),
    /not an address/,
  );
  assert.throws(() => parseFleetArgs(['--shares', '0.5,0.5']), /four shares/);
});

test('a bot reaches its own account service and nothing else, naming its address only with a key', async () => {
  const seen = [];
  const fetch = async (url, init) => {
    seen.push({ url, headers: init.headers });
    return new Response('{"error":"rate"}', { status: 429, headers: { 'content-type': 'application/json' } });
  };
  const notes = [];
  const keyed = accountWay('https://accounts.example', {
    ip: '10.0.0.7',
    key: 'k',
    fetch,
    note: (...a) => notes.push(a),
  });
  assert.equal(keyed.base, 'https://accounts.example');
  await keyed.fetch('https://accounts.example/v1/auth/guest', { method: 'POST' });
  assert.equal(seen[0].headers[LOAD_KEY_HEADER], 'k');
  assert.equal(seen[0].headers[LOAD_IP_HEADER], '10.0.0.7');
  assert.deepEqual(notes[0].slice(0, 2), ['/v1/auth/guest', '429 rate']);
  await assert.rejects(() => keyed.fetch('https://accounts.daggerfalljs.dev/v1/auth/guest'), /refused/);
  const plain = accountWay('https://accounts.example', { ip: '10.0.0.7', fetch });
  await plain.fetch('https://accounts.example/v1/auth/guest', {});
  assert.equal(seen[1].headers[LOAD_KEY_HEADER], undefined);
  assert.equal(seen[1].headers[LOAD_IP_HEADER], undefined);
  assert.equal(accountWay('http://127.0.0.1:9500', { ip: '10.0.0.7' }).base, LOAD_SERVICE);
  assert.throws(() => accountWay('http://accounts.example', {}), /https/);
});

test('a sign-up waits its place in the line, then for the window to turn', async () => {
  const answers = [
    [503, { error: 'queue', wait: 3000 }],
    [429, { error: 'rate' }],
    [200, { id: 'g1', secret: 's1', name: 'Guest' }],
  ];
  const fetch = async () => {
    const [status, body] = answers.shift();
    return new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
  };
  const waits = [];
  const now = () => 1_000_000;
  const windows = [];
  const made = await signUp(fetch, 'https://accounts.example', {
    wait: async (ms) => waits.push(ms),
    now,
    rand: () => 0,
    onWindow: (until) => windows.push(until),
  });
  assert.equal(made.secret, 's1');
  assert.equal(waits[0], 3000);
  assert.equal(windows[0], nextWindowMs(now()));
  assert.equal(waits[1], nextWindowMs(now()) - now());
});

/** A socket class that records what it was asked and lets a test play the server. */
class FakeSocket {
  constructor(url) {
    this.url = url;
    this.listeners = {};
    this.sent = [];
    FakeSocket.last = this;
  }
  addEventListener(type, fn) {
    (this.listeners[type] ??= []).push(fn);
  }
  emit(type, e = {}) {
    for (const fn of this.listeners[type] ?? []) fn(e);
  }
  send(data) {
    this.sent.push(data);
  }
}

test("the game server's socket goes to its play address only, and counts flags and fixes", () => {
  const tally = gsTally();
  let t = 0;
  const GS = gsSocket({ url: 'wss://gs.example', tally, Base: FakeSocket, now: () => t });
  assert.throws(() => new GS('wss://evil.example/play'), /refused/);
  const ws = new GS('wss://gs.example/play');
  let welcome = null;
  ws.onWelcome = (ms) => {
    welcome = ms;
  };
  t = 40;
  ws.emit('message', { data: '{"t":"welcome","stats":{}}' });
  ws.emit('message', { data: '{"t":"flag","why":"ahead","metres":0.6,"at":[0,0,0]}' });
  ws.emit('message', { data: '{"t":"fix","p":[0,0,0]}' });
  ws.send('{"t":"in","f":[]}');
  ws.emit('close', { code: 1000 });
  assert.equal(welcome, 40);
  assert.deepEqual(tally.flags, { ahead: 1 });
  assert.equal(tally.fixes, 1);
  assert.equal(tally.batches, 1);
  assert.deepEqual(tally.closes, { 1000: 1 });
});

test("a bot's save restores to the stats its body moves with", async () => {
  const { recordStats } = await import('../../game-server/src/character.js');
  const entity = freshCharacter('Load Bot 7');
  const bot = { n: 7, name: 'Load Bot 7', town: { px: 200, py: 200 }, phase: 0, mover: true, speed: 0.5, radius: 0.2 };
  const restored = await recordStats(saveOf(entity, bot, 4, Date.now()));
  const own = statsOf(entity);
  for (const k of Object.keys(own)) assert.equal(restored[k], own[k], k);
});

test('a walker holds its jump a tap long, never one frame', () => {
  const held = [];
  const motor = {
    pos: [0, 0, 0],
    update(dt, input) {
      held.push(input.jump);
      this.pos[2] += dt;
    },
  };
  let seed = 3;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const walker = new Walker({ level: {}, motor, mover: true, rand });
  for (let i = 0; i < 1200; i++) walker.step(0.05);
  const runs = [];
  let run = 0;
  for (const j of held) {
    if (j) run += 1;
    else if (run) {
      runs.push(run);
      run = 0;
    }
  }
  assert.ok(runs.length >= 4, `${runs.length} jumps`);
  assert.ok(WALK.jumpHoldS >= 0.1, 'a person holds a tapped key a tenth of a second or more');
  for (const r of runs) assert.ok((r * 0.05) / 3 >= WALK.jumpHoldS - 1e-9, `a jump held ${r} frames`);
});

test("the servers' CPU is read from /proc, a process and every one under it", () => {
  const proc = mkdtempSync(join(tmpdir(), 'fleet-proc-'));
  try {
    const stat = (pid, ppid, ut, st) => {
      mkdirSync(join(proc, String(pid)));
      writeFileSync(join(proc, String(pid), 'stat'), `${pid} (a (b) c) S ${ppid} 0 0 0 0 0 0 0 0 0 ${ut} ${st} 0 0\n`);
    };
    stat(10, 1, 100, 50);
    stat(11, 10, 30, 20);
    stat(12, 11, 10, 0);
    stat(13, 1, 999, 999);
    mkdirSync(join(proc, 'self'));
    assert.equal(treeCpuSeconds(10, proc), 2.1);
    assert.equal(treeCpuSeconds(null, proc), null);
    assert.equal(treeCpuSeconds(10, join(proc, 'none')), null);
  } finally {
    rmSync(proc, { recursive: true, force: true });
  }
});

test("a bench's server listens on loopback only", () => {
  const preload = pathToFileURL(join(ROOT, 'tools/lib/loopbackOnly.mjs')).href;
  const code =
    "const s = require('node:http').createServer(); s.listen(0, () => { console.log(s.address().address); s.close(); });";
  const r = spawnSync(process.execPath, ['--import', preload, '-e', code], { encoding: 'utf8' });
  assert.equal(r.stdout.trim(), '127.0.0.1', r.stderr);
});

test('a step reports its joins, its failures apart from refusals, and bots that were saturated', () => {
  const byRoute = new Map([
    ['/v1/homes/yards/cells', { n: 10, statuses: { 200: 4, '429 rate': 6 }, ms: [] }],
    ['/v1/prof/state', { n: 3, statuses: { '403 prof-need-account': 3 }, ms: [] }],
    ['/v1/auth/token', { n: 2, statuses: { offline: 1, 200: 1 }, ms: [] }],
  ]);
  const row = stepRow({
    step: 100,
    bots: 100,
    fresh: 100,
    joins: [
      { gs: false, relayMs: 50 },
      { gs: true, relayMs: 70, gsMs: 30 },
      { gs: true, relayMs: null, gsMs: null },
    ],
    relay: { closes: { 4001: 3 }, refusals: {}, poseMs: [10, 20, 30] },
    poseSeen: 3,
    gs: { batches: 9, flags: { up: 1 }, fixes: 2, closes: {} },
    account: { byRoute },
    threads: [
      { cpu: 0.5, loopP99Ms: 12, held: 2, layered: 0 },
      { cpu: 0.95, loopP99Ms: 30, held: 0, layered: 0 },
    ],
    box: 0.4,
    process: 1.5,
  });
  assert.deepEqual([row.relay.welcomed, row.relay.of, row.gs.welcomed, row.gs.of], [2, 3, 1, 2]);
  assert.equal(row.gs.flags, 1);
  assert.deepEqual(row.account.errors, {
    '/v1/homes/yards/cells': { '429 rate': 6 },
    '/v1/auth/token': { offline: 1 },
  });
  assert.deepEqual(row.account.refusals, { '/v1/prof/state': { '403 prof-need-account': 3 } });
  assert.equal(row.cpu.saturated, true);
  const lines = fleetTable([row]);
  assert.match(lines[1], /^ {3}100 +2\/3 +50\/70 +1\/2/);
  assert.match(lines[1], / 7 +95%/);
  assert.match(lines[2], /SATURATED/);
});

const ARENA2 = process.env.ARENA2_PATH;

/**
 * The server's judgement of one honest walker, on virtual time: the server ticks every 50 ms, and the client's frames
 * come 50 ms apart, 20 ms either way, and stall 300 ms each second, as a browser's do.
 */
async function walkJudged(levelOf, room, seed0) {
  const { MovementShadow } = await import('../../game-server/src/shadow.js');
  const { readInputBatch } = await import('../../src/net/gsWire.js');
  const stats = statsOf(freshCharacter('Load Bot 1'));
  const flags = [];
  const shadow = new MovementShadow({ level: await levelOf(room), stats, report: (f) => flags.push(f) });
  let t = 0;
  let socket = null;
  class Sock {
    constructor() {
      socket = this;
      setTimeout(() => this.onopen?.(), 0);
    }
    send(s) {
      const m = JSON.parse(s);
      if (m.t === 'in') shadow.push(readInputBatch(m));
    }
    close() {}
  }
  let seed = seed0;
  const rand = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const session = { room, mintToken: async () => 'tok' };
  const body = startBody({
    level: await levelOf(room),
    stats,
    mover: true,
    url: 'ws://gs',
    session: () => session,
    WebSocketImpl: Sock,
    rand,
    now: () => t,
  });
  body.walker.step(0.016);
  await new Promise((r) => setTimeout(r, 5));
  socket.onmessage({ data: JSON.stringify({ t: 'welcome', stats }) });
  let nextServer = 50;
  let nextClient = 0;
  let lastClient = 0;
  let nextStall = 1000;
  for (let i = 0; i < 2400; i++) {
    if (nextServer <= nextClient) {
      t = nextServer;
      shadow.step(t);
      nextServer += 50;
      continue;
    }
    t = nextClient;
    body.walker.step((t - lastClient) / 1000);
    lastClient = t;
    nextClient = t + 50 + (rand() - 0.5) * 40;
    if (t >= nextStall) {
      nextClient += 300;
      nextStall += 1000;
    }
  }
  return { flags, shadow };
}

test(
  "an honest walker in a dungeon draws no flag from the server's judgement, stalls and all",
  { skip: !ARENA2 && 'ARENA2_PATH names the game files' },
  async () => {
    const { createLevelSource } = await import('../../game-server/src/levels.js');
    const levelOf = createLevelSource(ARENA2);
    // seeds on which a jump tapped for one frame is flagged: the motor's physics steps can fall either side of it
    for (const seed of [7, 18]) {
      const { flags, shadow } = await walkJudged(levelOf, 'dungeon:m9570447', seed);
      assert.ok(shadow.judged > 500, shadow.summary());
      assert.deepEqual(flags, [], `seed ${seed}: ${shadow.summary()}`);
    }
  },
);
