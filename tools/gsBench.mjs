#!/usr/bin/env node
// The game server's bench: bots seated across rooms on a real game server, run once for each room
// worker count asked, each bot walking its room as an honest client does - frames the client's own
// PlayerMotor took, replayed from a recording. The server runs as its own process, as on the box,
// and the bench reads its log lines: each worker's tick, how late its ticks began and how busy it
// was, and the main thread's loop.
//
//   node tools/gsBench.mjs                                    400 bots in 40 rooms, at 1 and 4 workers
//   node tools/gsBench.mjs --bots 2000 --rooms 200 --workers 1,8,16,32 --seconds 40
//   node tools/gsBench.mjs --json out.json                    every figure, for a machine
//
// With ARENA2_PATH set the rooms are real dungeons, which the server builds as it builds them for
// players; without it they are flat walled rooms from place files. A stub answers the server's seat
// reads, as the account service does for a character with no record.
import { spawn } from 'node:child_process';
import { createServer } from 'node:http';
import { mkdtempSync, writeFileSync, rmSync, existsSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseArgs } from 'node:util';
import { Worker, isMainThread, parentPort, workerData } from 'node:worker_threads';
import { WebSocket } from 'ws';
import { isMain } from './lib/isMain.mjs';
import { mintToken } from '../src/net/identityToken.js';
import { PlayerMotor } from '../src/player/motor.js';
import { encodeFrame, placeFileName } from '../src/net/gsWire.js';
import { roomKeyFor } from '../src/net/online.js';
import { dungeonLocationFor, dungeonRoomSize } from '../src/world/smallerDungeons.js';
import { colliderOfPlace } from '../game-server/src/places.js';
import { loadGameFiles, dungeonLevel, bayLocationOf } from '../game-server/src/levels.js';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const { subtle } = globalThis.crypto;
/** The motor stats every bot claims and walks on. */
export const STATS = Object.freeze({ speed: 50, running: 30, swimming: 30 });
/** The client sends a batch every 50 ms of three 60 Hz frames. */
const SEND_MS = 50;
const FRAMES_A_BATCH = 3;
/** Bots send in this many phases of the 50 ms, so a fleet is not one drum beat. */
const PHASES = 10;
/** How far under the surface the capsule's middle must be to swim, as the dungeon host has it. */
const SWIM_DEPTH = 50 * 0.025 - 0.95;
/** The server's log window: a line covers the REPORT_MS before it. */
const REPORT_MS = 10_000;
const WALKS_A_ROOM = 2;
const WALK = { forward: 1, strafe: 0, run: false, autoRun: false, back: false, sneak: false, jump: false, up: false, down: false, crouch: false };

const OPTIONS = {
  bots: { type: 'string', default: '400' },
  rooms: { type: 'string', default: '40' },
  workers: { type: 'string', default: '1,4' },
  seconds: { type: 'string', default: '30' },
  'walk-seconds': { type: 'string', default: '20' },
  ramp: { type: 'string', default: '400' },
  clients: { type: 'string', default: '2' },
  port: { type: 'string' },
  json: { type: 'string' },
  verbose: { type: 'boolean', default: false },
  help: { type: 'boolean', default: false },
};

/** A small seeded stream, so a room's walks are the same every run. */
function stream(seed) {
  let s = seed >>> 0;
  return () => {
    s = (s + 0x6d2b79f5) >>> 0;
    let t = Math.imul(s ^ (s >>> 15), 1 | s);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

/** A flat room 60 m square with walls round it and four pillars, as a place file holds it. */
function flatPlace(room) {
  const quad = (a, b, c, d) => [...a, ...b, ...c, ...a, ...c, ...d];
  const wall = (x0, z0, x1, z1) => [...quad([x0, 0, z0], [x0, 4, z0], [x1, 4, z1], [x1, 0, z1]), ...quad([x0, 0, z0], [x1, 0, z1], [x1, 4, z1], [x0, 4, z0])];
  const floor = [-30, 0, -30, 30, 0, -30, 30, 0, 30, -30, 0, -30, 30, 0, 30, -30, 0, 30];
  const walls = [wall(-30, -30, 30, -30), wall(30, -30, 30, 30), wall(30, 30, -30, 30), wall(-30, 30, -30, -30)];
  for (const [x, z] of [[-10, -10], [10, -10], [10, 10], [-10, 10]]) walls.push(wall(x - 1, z, x + 1, z), wall(x, z - 1, x, z + 1));
  return { v: 1, room, buckets: [{ key: 'floor', tris: floor }, { key: 'walls', tris: walls.flat() }] };
}

/** `count` dungeon room keys the server builds, spread over every size the Bay holds. */
function dungeonRooms(files, count) {
  const found = [];
  for (let region = 0; region < files.maps.regionCount; region++) {
    for (const mapId of files.maps.getRegion(region)?.mapIdLookup?.keys() ?? []) {
      const location = bayLocationOf(files.maps, mapId);
      if (location?.hasDungeon) found.push([location.dungeon.blocks.length, mapId >>> 0, location]);
    }
  }
  found.sort((a, b) => a[0] - b[0] || a[1] - b[1]);
  const step = found.length / count;
  return Array.from({ length: Math.min(count, found.length) }, (_, i) => {
    const location = found[Math.floor(i * step)][2];
    const built = dungeonLocationFor(location, { online: true });
    return roomKeyFor({ mode: 'dungeon', mapId: location.mapTableData.mapId, size: dungeonRoomSize(built) });
  });
}

/**
 * One honest walk: the client's motor from `start`, forward at a heading that turns when the body
 * is held up and now and then besides, its frames batched as the client sends them.
 */
export function recordWalk(level, start, seed, seconds) {
  const rng = stream(seed);
  const motor = new PlayerMotor(level.collider, STATS);
  motor.spawn(start[0], start[1], start[2]);
  let yaw = rng() * 2 * Math.PI;
  const batches = [];
  for (let b = 0; b < Math.round((seconds * 1000) / SEND_MS); b++) {
    const from = motor.pos.slice();
    const f = [];
    for (let i = 0; i < FRAMES_A_BATCH; i++) {
      const surf = level.waterSurfaceYAt ? level.waterSurfaceYAt(motor.pos[0], motor.pos[2]) : null;
      motor.waterSurfaceY = surf;
      motor.isPlayerSwimming = motor.swimming = surf != null && motor.pos[1] + motor.height / 2 + SWIM_DEPTH < surf;
      motor.update(1 / 60, WALK, yaw, 0);
      f.push(encodeFrame(1 / 60, WALK, yaw, 0));
    }
    const moved = Math.hypot(motor.pos[0] - from[0], motor.pos[2] - from[2]);
    if (moved < 0.05 || rng() < 0.03) yaw += Math.PI / 2 + rng() * Math.PI;
    batches.push(JSON.stringify({ t: 'in', f, p: [...motor.pos], w: motor.waterSurfaceY ?? null, free: false, anchor: b === 0 }));
  }
  return batches;
}

/** The rooms and their walks: real dungeons when `arena2` is set, else flat rooms written to `placesDir`. */
function roomsAndWalks({ arena2, placesDir, count, walkSeconds }) {
  const out = [];
  if (arena2) {
    const files = loadGameFiles(arena2);
    for (const [i, room] of dungeonRooms(files, count).entries()) {
      const level = dungeonLevel(files, room);
      const m = level.dungeon.startMarker;
      out.push({ room, walks: Array.from({ length: WALKS_A_ROOM }, (_, w) => recordWalk(level, [m.x, m.y, m.z], i * 31 + w, walkSeconds)) });
    }
    return out;
  }
  for (let i = 0; i < count; i++) {
    const room = `dungeon:m${1000 + i}`;
    const place = flatPlace(room);
    writeFileSync(join(placesDir, placeFileName(room)), JSON.stringify(place));
    const level = { collider: colliderOfPlace(place), waterSurfaceYAt: null };
    out.push({ room, walks: Array.from({ length: WALKS_A_ROOM }, (_, w) => recordWalk(level, [0, 0, -20], i * 31 + w, walkSeconds)) });
  }
  return out;
}

/** A free port on this machine. */
function freePort() {
  return new Promise((resolve) => {
    const s = createServer().listen(0, '127.0.0.1', () => {
      const { port } = /** @type {import('node:net').AddressInfo} */ (s.address());
      s.close(() => resolve(port));
    });
  });
}

/** The account service as the game server sees it for a character with no record. */
async function seatStub(port) {
  let asked = 0;
  const server = createServer((req, res) => {
    asked++;
    req.resume();
    req.on('end', () => res.writeHead(200, { 'content-type': 'application/json' }).end('{"seq":null}'));
  });
  await new Promise((resolve) => server.listen(port, '127.0.0.1', resolve));
  const { port: at } = /** @type {import('node:net').AddressInfo} */ (server.address());
  return { url: `http://127.0.0.1:${at}`, asked: () => asked, close: () => new Promise((resolve) => server.close(resolve)) };
}

const WORKER_LINE = /^worker (\d+): rooms (\d+) seats (\d+) ticks (\d+) p50 ([\d.]+) ms p99 ([\d.]+) ms late p99 ([\d.]+) ms busy (\d+)% heap (\d+) MB/;
const MAIN_LINE = /^main: seats (\d+) workers (\d+)\/(\d+) loop p50 ([\d.]+) ms p99 ([\d.]+) ms max ([\d.]+) ms busy (\d+)% rss (\d+) MB/;
const LOCAL_LINE = /^rooms (\d+) ticks (\d+) p50 ([\d.]+) ms p99 ([\d.]+) ms/;

/** Starts the game server's own CLI with `env`; resolves once it listens, with its log lines as they come. */
function startServer(env) {
  const child = spawn(process.execPath, ['game-server/src/gameServer.js'], { cwd: ROOT, env: { ...process.env, ...env }, stdio: ['ignore', 'pipe', 'pipe'] });
  const lines = [];
  let rest = '';
  let errors = '';
  const listening = new Promise((resolve, reject) => {
    child.stdout.on('data', (chunk) => {
      const text = rest + chunk;
      const parts = text.split(/\r?\n/);
      rest = parts.pop();
      for (const line of parts) {
        lines.push({ at: performance.now(), line });
        if (line.startsWith('game server listening')) resolve(undefined);
      }
    });
    child.stderr.on('data', (chunk) => {
      errors += chunk;
    });
    child.on('exit', (code) => reject(new Error(`the game server exited with ${code}: ${errors.slice(-2000)}`)));
  });
  return { child, lines, listening, errors: () => errors };
}

/** Runs the bots of one client thread; the main thread asks for their counts with 'count' and ends them with 'stop'. */
function runBots({ port, bots, walks, rampPerS, offset, clients }) {
  const welcomed = [];
  const flags = {};
  const closes = {};
  const live = [];
  let sent = 0;
  let opened = 0;
  const open = (bot, i) => {
    const ws = new WebSocket(`ws://127.0.0.1:${port}/play`);
    const me = { ws, walk: walks[bot.room][bot.walk], at: 0, phase: (i * clients + offset) % PHASES, on: false, dueAt: 0 };
    const t0 = performance.now();
    ws.on('open', () => ws.send(JSON.stringify({ t: 'hello', tok: bot.tok, room: bot.room, stats: STATS })));
    ws.on('message', (data) => {
      const frame = JSON.parse(String(data));
      if (frame.t === 'welcome') {
        welcomed.push(performance.now() - t0);
        me.on = true;
        me.dueAt = performance.now() + (me.phase * SEND_MS) / PHASES;
      } else if (frame.t === 'flag') flags[frame.why] = (flags[frame.why] ?? 0) + 1;
    });
    ws.on('close', (code) => {
      me.on = false;
      closes[code] = (closes[code] ?? 0) + 1;
    });
    ws.on('error', () => {});
    live.push(me);
  };
  const ramp = setInterval(() => {
    const until = Math.min(bots.length, opened + Math.max(1, Math.ceil(rampPerS / clients / 20)));
    for (; opened < until; opened++) open(bots[opened], opened);
    if (opened >= bots.length) clearInterval(ramp);
  }, 50);
  // Each bot keeps its own 50 ms beat, so a coarse timer (Windows fires one each 15.6 ms) sends late, never less.
  const pump = setInterval(() => {
    const now = performance.now();
    for (const me of live) {
      if (!me.on || me.dueAt > now) continue;
      me.ws.send(me.walk[me.at]);
      me.at = (me.at + 1) % me.walk.length;
      sent++;
      me.dueAt = now - me.dueAt > SEND_MS ? now + SEND_MS : me.dueAt + SEND_MS;
    }
  }, SEND_MS / PHASES);
  parentPort.on('message', (m) => {
    if (m === 'stop') {
      clearInterval(ramp);
      clearInterval(pump);
      for (const me of live) me.ws.terminate();
    }
    parentPort.postMessage({ welcomed, flags, closes, sent });
  });
}

/** Asks every client thread for its counts. */
const countsOf = (clients, what = 'count') =>
  Promise.all(clients.map((c) => new Promise((resolve) => {
    c.once('message', resolve);
    c.postMessage(what);
  })));

/** Folds the client threads' counts into one. */
function merged(counts) {
  const welcomed = counts.flatMap((c) => c.welcomed).sort((a, b) => a - b);
  const sum = (key) => counts.reduce((o, c) => {
    for (const [k, v] of Object.entries(c[key])) o[k] = (o[k] ?? 0) + v;
    return o;
  }, {});
  return { welcomed, flags: sum('flags'), closes: sum('closes'), sent: counts.reduce((s, c) => s + c.sent, 0) };
}

/** One run: the server at `workers`, the bots seated, then `seconds` measured. */
async function runOnce({ workers, rooms, bots, seconds, rampPerS, clientCount, arena2, placesDir, keys, basePort }) {
  const port = basePort ?? (await freePort());
  const stub = await seatStub(basePort ? basePort + 1 : 0);
  const env = { IDENTITY_PUBLIC_KEY: keys.publicB64, GS_PORT: String(port), GS_HOST: '127.0.0.1', GS_WORKERS: String(workers), GS_ACCOUNT_URL: stub.url, GS_PLACES: placesDir, ARENA2_PATH: arena2 ?? '' };
  const server = startServer(env);
  await server.listening;
  const nowS = Math.floor(Date.now() / 1000);
  const seats = await Promise.all(Array.from({ length: bots }, async (_, i) => ({
    tok: await mintToken({ s: `bench${String(i).padStart(5, '0')}`, n: `Bench ${i}`, k: 'linked' }, keys.privateKey, { subtle, nowS }),
    room: rooms[i % rooms.length].room,
    walk: Math.floor(i / rooms.length) % WALKS_A_ROOM,
  })));
  const walks = Object.fromEntries(rooms.map((r) => [r.room, r.walks]));
  const t0 = performance.now();
  const clients = Array.from({ length: clientCount }, (_, c) => new Worker(new URL(import.meta.url), {
    workerData: { role: 'gsBenchBots', port, bots: seats.filter((_, i) => i % clientCount === c), walks, rampPerS, offset: c, clients: clientCount },
  }));
  let seatedMs = null;
  for (let waited = 0; waited < 120_000; waited += 250) {
    await new Promise((r) => setTimeout(r, 250));
    if (merged(await countsOf(clients)).welcomed.length >= bots) {
      seatedMs = performance.now() - t0;
      break;
    }
  }
  const sentBefore = merged(await countsOf(clients)).sent;
  const from = performance.now();
  await new Promise((r) => setTimeout(r, seconds * 1000));
  const end = merged(await countsOf(clients, 'stop'));
  // Below the client's 20 a second, the bots could not keep up and the server was asked less than a fleet asks.
  const inputPerS = (end.sent - sentBefore) / bots / ((performance.now() - from) / 1000);
  await Promise.all(clients.map((c) => c.terminate()));
  const exited = new Promise((resolve) => server.child.once('exit', resolve));
  server.child.kill();
  await exited;
  await stub.close();
  const window = server.lines.filter((l) => l.at - REPORT_MS >= from - 250).map((l) => l.line);
  const perWorker = new Map();
  for (const line of window) {
    const m = WORKER_LINE.exec(line);
    if (!m) continue;
    const [, w, roomsN, seatsN, ticks, p50, p99, late, busy, heap] = m.map(Number);
    perWorker.set(w, { worker: w, rooms: roomsN, seats: seatsN, ticks, p50, p99, lateP99: late, busy, heapMb: heap });
  }
  const local = window.map((l) => LOCAL_LINE.exec(l)).filter(Boolean).at(-1);
  if (local) perWorker.set(0, { worker: 0, rooms: Number(local[1]), seats: bots, ticks: Number(local[2]), p50: Number(local[3]), p99: Number(local[4]), lateP99: null, busy: null, heapMb: null });
  const main = window.map((l) => MAIN_LINE.exec(l)).filter(Boolean).at(-1);
  return {
    workers,
    bots,
    rooms: rooms.length,
    seatedS: seatedMs === null ? null : Math.round(seatedMs) / 1000,
    welcomed: end.welcomed.length,
    welcomeP50Ms: Math.round(end.welcomed[Math.floor(end.welcomed.length * 0.5)] ?? 0),
    welcomeP99Ms: Math.round(end.welcomed[Math.floor(end.welcomed.length * 0.99)] ?? 0),
    sent: end.sent,
    inputPerS: Math.round(inputPerS * 10) / 10,
    flags: end.flags,
    closes: end.closes,
    seatReads: stub.asked(),
    perWorker: [...perWorker.values()].sort((a, b) => a.worker - b.worker),
    main: main && { loopP50: Number(main[4]), loopP99: Number(main[5]), loopMax: Number(main[6]), busy: Number(main[7]), rssMb: Number(main[8]) },
    errors: server.errors().slice(-2000),
    lines: server.lines.map((l) => `${((l.at - from) / 1000).toFixed(1)} s ${l.line}`),
  };
}

/** One run's lines for a person. */
function printRun(r) {
  const w = r.perWorker;
  const most = (k) => Math.max(...w.map((x) => x[k] ?? 0));
  console.log(`\n${r.workers} worker(s): ${r.bots} bots in ${r.rooms} rooms, ${r.welcomed} welcomed in ${r.seatedS ?? 'over 120'} s (hello to welcome p50 ${r.welcomeP50Ms} ms, p99 ${r.welcomeP99Ms} ms)`);
  console.log('  worker  rooms  seats  tick p50  tick p99  late p99  busy  heap');
  for (const x of w) {
    const pad = (v, n) => String(v ?? '-').padStart(n);
    console.log(`  ${pad(x.worker, 6)}  ${pad(x.rooms, 5)}  ${pad(x.seats, 5)}  ${pad(x.p50.toFixed(2), 8)}  ${pad(x.p99.toFixed(2), 8)}  ${pad(x.lateP99?.toFixed(2), 8)}  ${pad(x.busy === null ? null : `${x.busy}%`, 4)}  ${pad(x.heapMb === null ? null : `${x.heapMb} MB`, 7)}`);
  }
  if (w.length) console.log(`  the slowest worker: tick p99 ${most('p99').toFixed(2)} ms, late p99 ${most('lateP99').toFixed(2)} ms`);
  if (r.main) console.log(`  main: loop p50 ${r.main.loopP50} ms p99 ${r.main.loopP99} ms max ${r.main.loopMax} ms, busy ${r.main.busy}%, rss ${r.main.rssMb} MB`);
  console.log(`  input ${r.inputPerS} batches a second a bot (a client sends ${1000 / SEND_MS}), frames sent ${r.sent}, flags ${JSON.stringify(r.flags)}, closes ${JSON.stringify(r.closes)}, seat reads ${r.seatReads}`);
  if (r.errors) console.log(`  server stderr: ${r.errors}`);
}

async function main() {
  const { values: o } = parseArgs({ options: OPTIONS });
  if (o.help) {
    console.log('node tools/gsBench.mjs [--bots 400] [--rooms 40] [--workers 1,4] [--seconds 30] [--walk-seconds 20] [--ramp 400] [--clients 2] [--port P] [--json out.json] [--verbose]');
    console.log('  --port P: the server listens on 127.0.0.1:P and the seat stub on P+1; a free port each when unset');
    return;
  }
  const arena2 = process.env.ARENA2_PATH && existsSync(process.env.ARENA2_PATH) ? process.env.ARENA2_PATH : null;
  const placesDir = mkdtempSync(join(tmpdir(), 'gs-bench-'));
  try {
    const t = performance.now();
    const rooms = roomsAndWalks({ arena2, placesDir, count: Number(o.rooms), walkSeconds: Number(o['walk-seconds']) });
    console.log(`${rooms.length} ${arena2 ? 'dungeons' : 'flat rooms'}, ${WALKS_A_ROOM} walks each, recorded in ${((performance.now() - t) / 1000).toFixed(1)} s`);
    const kp = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
    const keys = { privateKey: kp.privateKey, publicB64: Buffer.from(new Uint8Array(await subtle.exportKey('raw', kp.publicKey))).toString('base64url') };
    const runs = [];
    for (const workers of o.workers.split(',').map(Number)) {
      const basePort = o.port ? Number(o.port) : null;
      const r = await runOnce({ workers, rooms, bots: Number(o.bots), seconds: Number(o.seconds), rampPerS: Number(o.ramp), clientCount: Number(o.clients), arena2, placesDir, keys, basePort });
      printRun(r);
      if (o.verbose) console.log(r.lines.map((l) => `    ${l}`).join('\n'));
      runs.push(r);
    }
    if (o.json) writeFileSync(o.json, JSON.stringify({ arena2: !!arena2, runs }, null, 2));
  } finally {
    rmSync(placesDir, { recursive: true, force: true });
  }
}

if (!isMainThread && workerData?.role === 'gsBenchBots') runBots(workerData);
else if (isMain(import.meta.url)) await main();
