// The relay session's edges, recorded off the real JS: OnlineSession (src/net/online.js) on a fake socket and a fake
// clock, driven onto each threshold of the halo and its cover (the crossing's wait, the stuck socket, every close code,
// the rehello's swap and its promotion), each peer's play-out (the snap per room, the cadence's bounds, the source's
// lead and silence, the send time's wrap and resync, the backlog, the hold), and the held renown order (its gate, its
// resend, its keep, each socket's own word). Each step records every frame and socket, what the session told the game,
// and its state, the play-out's cursor and path among it. Also samples the smoothing's pure functions on their bounds.
// Writes fixtures/net/relay4.json; crates/dfo-net/tests/net_relay4.rs replays it against the Rust machine.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

// A day past the other net fixtures' clock: a step word an earlier module said (stepSay.js) has run out by then.
const WALL = 1_790_086_400_000;
Date.now = () => WALL;

const online = await import('../../src/net/online.js');
const { OnlineSession } = online;
const { reconnectWave } = await import('../../src/net/reconnectWave.js');
const yard = await import('../../src/net/yardPush.js');
const wire = await import('../../src/net/wire.js');
const { C2R } = await import('./relay.samples.mjs');

function recordedRand(seed) {
  let s = seed >>> 0 || 1;
  const drawn = [];
  const rand = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const v = s / 2 ** 32; drawn.push(v); return v; };
  return { rand, drawn };
}

const flush = () => new Promise((r) => setImmediate(r));
const ME = 'peer-me-1';

async function run({ name, minter = null, seed = 13, steps }) {
  let clock = 0;
  const out = [];
  const sockets = [];
  class FakeSocket {
    constructor(url) {
      this.id = sockets.length + 1;
      sockets.push(this);
      out.push({ op: 'open', sock: this.id, url });
    }
    send(text) { out.push({ op: 'send', sock: this.id, text }); }
    close(code, reason) { out.push({ op: 'close', sock: this.id, code, reason }); }
  }
  const { rand, drawn } = recordedRand(seed);
  const wave = reconnectWave({ rand, online: () => true });
  let mintToken = null;
  if (minter) {
    let i = 0;
    mintToken = Object.assign(async (room) => {
      const m = minter.answers[Math.min(i++, minter.answers.length - 1)];
      mintToken.lastWhy = m.tok ? null : m.why;
      out.push({ op: 'mint', room, tok: m.tok, why: m.tok ? null : m.why });
      return m.tok;
    }, {
      lastWhy: null,
      coolMs: () => minter.cool ?? 0,
      holds: () => !!minter.holds,
      opened: (room, tok) => out.push({ op: 'opened', room, tok }),
      unopened: (room, tok) => out.push({ op: 'unopened', room, tok }),
    });
  }
  yard._resetYardPush();
  const s = new OnlineSession({
    url: 'wss://relay.example', name: 'Ada', id: ME, secret: 'secret-me-0001', look: { race: 'Breton', gender: 'female', faceIndex: 2, items: [] },
    WebSocketImpl: FakeSocket, now: () => clock, rand, wave, mintToken,
  });
  const told = [];
  s.onChat = (line) => told.push({ ev: 'chat', line });
  s.onHost = (id, mine) => told.push({ ev: 'host', id, mine });
  s.onPeerDeath = (p, pose, room, how) => told.push({ ev: 'death', id: p.id, room, intro: !!how?.intro });
  s.onSocial = (f) => told.push({ ev: 'feat', on: 'onSocial', args: [f] });
  const sock = (n) => { if (!sockets[n - 1]) throw new Error(`relay4 ${name}: no socket ${n}`); return sockets[n - 1]; };
  const records = [];
  for (const step of steps) {
    clock = step.at;
    out.length = 0; told.length = 0;
    let ret = null;
    switch (step.op) {
      case 'join': s.join(step.room, step.pose ?? null); break;
      case 'leave': s.leave(); break;
      case 'tick': s.tick(); break;
      case 'pose': ret = s.sendPose(step.pose); break;
      case 'halo': s.setHalo(step.rooms); break;
      case 'crosses': ret = [s.crossesNow(step.room), s.inRoom(step.room), s.coverOf(step.room)]; break;
      case 'rehello': ret = s.rehello(); break;
      case 'renown': ret = s.sendRenownOrder(step.order, step.lv); break;
      case 'duel': ret = s.sendDuel(step.data, { room: step.room }); break;
      case 'sopen': await sock(step.sock).onopen(); break;
      case 'msg': sock(step.sock).onmessage({ data: JSON.stringify(step.data) }); break;
      case 'close': sock(step.sock).onclose({ code: step.code, reason: step.reason ?? '' }); break;
      default: throw new Error(`relay4: unknown step ${step.op}`);
    }
    await flush(); await flush();
    if (ret === undefined) ret = null;
    records.push({ step, ret, out: [...out], told: JSON.parse(JSON.stringify(told)), state: snapshot(s, clock) });
  }
  return { name, minter, rands: drawn, records };
}

// A pose in brief: where, which way, whether moving, its send time.
const brief = (p) => (p ? [p.x, p.y, p.z, p.yaw, p.pitch, p.mv ?? null, p.ts ?? null] : null);
const held = (s, now) => { const h = s.heldRenown(now); return h ? [h.order, h.lv] : null; };
function snapshot(s, now) {
  return {
    status: s.status, error: s.error ?? null, terminal: s.terminal, room: s.room, retryAt: s._retryAt, backoff: s._backoff, layer: s.layer, cover: s._cover ?? null,
    halo: [...s._halo].map(([room, h]) => [room, h.status, h.retryAt ?? null, h.backoff, h.cover ?? null, h.ly ?? 0]),
    swap: [...s._swap].map(([room, w]) => [room, w.since]),
    peers: [...s.peers.values()].map((p) => [p.id, brief(p.shown), brief(p.pose), p.src ?? null, p.lv ?? null,
      p.cur ?? null, p.rate ?? null, p.gap ?? null, p.path ? p.path.map((w) => w.c) : null]),
    sent: s.stats.sent, poses: s.stats.poses, reconnects: s.stats.reconnects, haloThinned: s.stats.haloThinned,
    lv: s.lv ?? 0, held: held(s, now),
  };
}

const CELL = 'world:100,-3';
const EAST = 'world:101,-3', WEST = 'world:99,-3', NORTH = 'world:100,-4';
const V = 'world350';
const OLD = 'world100';
const U = wire.PIXEL_UNITS;
const pose = (x, z, extra = {}) => ({ x, y: 2, z, yaw: 0.5, pitch: 0, mv: 1, ...extra });
const intro = (id, name, p) => ({ id, name, look: { race: 'Nord', gender: 'male', faceIndex: 0, items: [] }, pose: p });
const ticks = (from, to, every = 100) => { const l = []; for (let t = from; t <= to; t += every) l.push({ at: t, op: 'tick' }); return l; };
const welcome = (sock, at, extra = {}) => ({ at, op: 'msg', sock, data: { t: 'welcome', v: V, peers: [], n: 1, ...extra } });
const opened = (sock, at, extra = {}) => [{ at, op: 'sopen', sock }, welcome(sock, at + 5, extra)];
const posed = (sock, at, id, p) => ({ at, op: 'msg', sock, data: { t: 'pose', id, p } });

const scenarios = [];

// ── the halo and its cover ─────────────────────────────────────────
scenarios.push(await run({
  name: 'halo: the crossing wait to its bound, the stuck socket to its bound, a halo outside a cell, every halo close',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    ...opened(1, 10),
    { at: 20, op: 'halo', rooms: [EAST, WEST, NORTH, EAST, 'dungeon:m5'] },
    { at: 30, op: 'crosses', room: EAST },
    { at: 40, op: 'crosses', room: '' },
    { at: 50, op: 'crosses', room: 'world:1,1' },
    { at: 7999, op: 'crosses', room: EAST },
    { at: 8000, op: 'tick' },
    { at: 8020, op: 'crosses', room: EAST },
    { at: 8020, op: 'tick' },
    { at: 8021, op: 'tick' },
    { at: 8022, op: 'crosses', room: WEST },
    { at: 8022, op: 'join', room: WEST, pose: pose(1, 5) },
    { at: 8023, op: 'tick' },
    { at: 8030, op: 'sopen', sock: 2 },
    { at: 8031, op: 'tick' },
    ...ticks(8100, 12100, 500),
    { at: 12200, op: 'halo', rooms: [EAST, WEST, NORTH] },
    { at: 12210, op: 'sopen', sock: 5 },
    ...opened(6, 12220),
    ...opened(7, 12230),
    { at: 12300, op: 'crosses', room: NORTH },
    { at: 12400, op: 'close', sock: 5, code: wire.CLOSE_REPARTITION },
    { at: 12500, op: 'close', sock: 6, code: wire.CLOSE_POLICY, reason: 'nope' },
    { at: 12600, op: 'close', sock: 7, code: wire.CLOSE_BUSY, reason: 'busy' },
    ...ticks(12700, 17700, 500),
    { at: 17800, op: 'join', room: 'dungeon:m5', pose: pose(2, 5) },
    { at: 17900, op: 'halo', rooms: [EAST] },
    { at: 18000, op: 'crosses', room: 'dungeon:m5' },
    { at: 18100, op: 'leave' },
  ],
}));

scenarios.push(await run({
  name: 'halo: a crossing into a dropped halo, into a connecting one while my own is down, and a banned halo',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    ...opened(1, 10),
    { at: 20, op: 'halo', rooms: [EAST, WEST] },
    ...opened(2, 30),
    { at: 40, op: 'close', sock: 2, code: 1006 },
    { at: 50, op: 'crosses', room: EAST },
    { at: 60, op: 'join', room: EAST, pose: pose(1, 5) },
    ...opened(4, 70),
    { at: 80, op: 'halo', rooms: [CELL, NORTH] },
    { at: 90, op: 'close', sock: 4, code: 1006 },
    { at: 100, op: 'crosses', room: NORTH },
    { at: 110, op: 'join', room: NORTH, pose: pose(2, 5) },
    ...opened(7, 120),
    { at: 130, op: 'halo', rooms: [EAST] },
    { at: 140, op: 'sopen', sock: 8 },
    { at: 150, op: 'close', sock: 8, code: wire.CLOSE_POLICY, reason: 'banned' },
    { at: 160, op: 'crosses', room: EAST },
  ],
}));

scenarios.push(await run({
  name: 'cover: a halo node covering cells, the halo for a cell, a cover lost with my socket',
  steps: [
    { at: 0, op: 'join', room: 'world:4,-3', pose: pose(0, 5) },
    ...opened(1, 10, { cells: [4, -4, 6, -2] }),
    { at: 20, op: 'halo', rooms: ['world:6,-3', 'world:6,-4', 'world:3,-3', 'world:4,-4'] },
    ...opened(2, 30, { cells: [6, -4, 8, -2] }),
    ...opened(3, 40),
    { at: 50, op: 'halo', rooms: ['world:6,-3', 'world:7,-4', 'world:6,-4', 'world:3,-3'] },
    { at: 60, op: 'crosses', room: 'world:7,-3' },
    { at: 61, op: 'crosses', room: 'world:6,-3' },
    { at: 62, op: 'crosses', room: 'world:5,-3' },
    { at: 63, op: 'crosses', room: 'world:3,-3' },
    { at: 64, op: 'crosses', room: 'cell:1:2,-2' },
    { at: 70, op: 'msg', sock: 1, data: { t: 'welcome', v: V, cells: [4, -4, 5, -3], peers: [], n: 1 } },
    { at: 80, op: 'crosses', room: 'world:5,-3' },
    { at: 90, op: 'msg', sock: 1, data: { t: 'welcome', v: V, cells: [0, -8, 16, 8], peers: [], n: 1 } },
    { at: 100, op: 'crosses', room: 'world:5,-3' },
    { at: 110, op: 'msg', sock: 1, data: { t: 'welcome', v: V, cells: [0, -16, 16, 0], peers: [], n: 1 } },
    { at: 120, op: 'crosses', room: 'world:15,-9' },
    { at: 125, op: 'halo', rooms: ['world:6,-3', 'world:7,-4', 'world:16,-3'] },
    ...Array.from({ length: 10 }, (_, i) => ({ at: 126, op: 'msg', sock: 1, data: { t: 'social', k: 'error', m: `e${i}` } })),
    { at: 130, op: 'join', room: 'world:15,-9', pose: pose(1, 5) },
    { at: 131, op: 'msg', sock: 1, data: { t: 'social', k: 'error', m: 'after' } },
    { at: 132, op: 'msg', sock: 1, data: { t: 'social', k: 'error', m: 'again' } },
    { at: 140, op: 'close', sock: 1, code: 1006 },
    { at: 150, op: 'crosses', room: 'world:14,-9' },
    { at: 160, op: 'crosses', room: 'world:15,-9' },
    { at: 170, op: 'join', room: 'world:7,-3', pose: pose(2, 5) },
    { at: 180, op: 'crosses', room: 'world:6,-4' },
  ],
}));

scenarios.push(await run({
  name: 'rehello: nothing open, a swap stuck to its bound, a promotion refused by a crossing, a halo swapped with its layer',
  minter: { answers: [{ tok: 'tok-aa' }, { tok: 'tok-bb' }, { tok: 'tok-cc' }, { tok: 'tok-dd' }, { tok: 'tok-ee' }, { tok: 'tok-ff' }, { tok: 'tok-gg' }, { tok: 'tok-hh' }] },
  steps: [
    { at: 0, op: 'rehello' },
    { at: 5, op: 'join', room: CELL, pose: pose(0, 5) },
    { at: 6, op: 'rehello' },
    ...opened(1, 10, { ly: 2 }),
    { at: 20, op: 'halo', rooms: [EAST] },
    ...opened(2, 30, { ly: 4 }),
    { at: 3020, op: 'rehello' },
    { at: 3021, op: 'rehello' },
    { at: 11020, op: 'tick' },
    { at: 11021, op: 'tick' },
    { at: 11030, op: 'sopen', sock: 3 },
    { at: 14100, op: 'tick' },
    { at: 14110, op: 'sopen', sock: 5 },
    { at: 14120, op: 'join', room: EAST, pose: pose(1, 5) },
    { at: 14130, op: 'sopen', sock: 6 },
    { at: 14140, op: 'msg', sock: 5, data: { t: 'welcome', v: V, peers: [], n: 1 } },
    { at: 14150, op: 'close', sock: 6, code: 1006 },
    { at: 17200, op: 'tick' },
    { at: 17210, op: 'close', sock: 2, code: 1006 },
    { at: 17220, op: 'sopen', sock: 7 },
    { at: 17240, op: 'close', sock: 7, code: wire.CLOSE_POLICY, reason: 'nope' },
    ...ticks(17300, 22300, 1000),
    { at: 22400, op: 'leave' },
  ],
}));

scenarios.push(await run({
  name: 'thinning: a halo due by the heartbeat, a pixel, the step and a stop, and alone with a player in range',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(100, 100) },
    ...opened(1, 10, { peers: [intro('peer-cc-3', 'Cy', pose(200, 200))], n: 2 }),
    { at: 20, op: 'halo', rooms: [EAST, WEST] },
    ...opened(2, 30, { peers: [intro('peer-ee-2', 'Ed', pose(100 + 4 * U, 100))], n: 2 }),
    ...opened(3, 40, { peers: [intro('peer-ww-2', 'Wy', pose(-10 * U, 100))], n: 2 }),
    { at: 100, op: 'pose', pose: pose(100, 100) },
    { at: 200, op: 'pose', pose: pose(100 + 319, 100) },
    { at: 300, op: 'pose', pose: pose(100 + 320, 100) },
    { at: 400, op: 'pose', pose: pose(U - 1, 100) },
    { at: 500, op: 'pose', pose: pose(U, 100) },
    { at: 600, op: 'pose', pose: pose(U + 1, 100) },
    { at: 700, op: 'pose', pose: pose(U + 1, 100, { mv: 0 }) },
    { at: 800, op: 'pose', pose: pose(U + 2, 100, { mv: 0 }) },
    { at: 900, op: 'msg', sock: 2, data: { t: 'join', ...intro('peer-ff-4', 'Fi', pose(U + 50, 100)) } },
    { at: 1000, op: 'pose', pose: pose(U + 3, 100) },
    { at: 1100, op: 'msg', sock: 1, data: { t: 'join', ...intro('peer-ff-4', 'Fi', pose(U + 50, 100)) } },
    { at: 1200, op: 'pose', pose: pose(U + 4, 100) },
    { at: 1300, op: 'pose', pose: pose(-1, 100) },
    { at: 1300 + wire.HEARTBEAT_MS, op: 'pose', pose: pose(-1, 100.001) },
    { at: 1301 + wire.HEARTBEAT_MS, op: 'pose', pose: pose(-1, 100.5) },
    // a pose with no `x`: each halo hears it, and a duel's word down a halo then finds it already there (`===`)
    { at: 1400 + wire.HEARTBEAT_MS, op: 'pose', pose: { y: 2, z: 300, yaw: 0.5, pitch: 0, mv: 1 } },
    { at: 1500 + wire.HEARTBEAT_MS, op: 'duel', room: EAST, data: C2R.duel[0].frame.data },
    { at: 1600 + wire.HEARTBEAT_MS, op: 'pose', pose: { y: 2, z: 300, yaw: 0.5, pitch: 0, mv: 0 } },
    { at: 1700 + wire.HEARTBEAT_MS, op: 'duel', room: WEST, data: C2R.duel[1].frame.data },
  ],
}));

scenarios.push(await run({
  name: 'a room named "": nothing opened, nothing said again',
  steps: [
    { at: 0, op: 'join', room: '', pose: pose(0, 5) },
    { at: 3020, op: 'rehello' },
    { at: 3030, op: 'tick' },
  ],
}));

// ── the play-out ───────────────────────────────────────────────────
const BO = 'peer-bo-1';
const untimed = [];
{
  let t = 100, x = 10;
  const at = (dt, dx = 0.5, extra = {}) => { t += dt; x += dx; untimed.push(posed(1, t, BO, pose(x, 10, extra)), { at: t + 1, op: 'tick' }); };
  at(0); at(50); at(49); at(1); at(300); at(300); at(300); at(300);
  at(100); at(99); at(300); at(1500); at(2000); at(2001); at(300, 0.5, { mv: 0 }); at(300); at(300);
  untimed.push(...ticks(t + 100, t + 3000, 250));
  t += 3100;
  const sx = x;
  untimed.push(posed(1, t, BO, pose(sx + wire.PIXEL_UNITS / 8, 10)), { at: t + 1, op: 'tick' });
  untimed.push(...ticks(t + 100, t + 2000, 500));
  untimed.push(posed(1, t + 2100, BO, pose(sx + wire.PIXEL_UNITS / 4 + 0.01, 10)), { at: t + 2101, op: 'tick' });
  // a second room ahead of the source: 25 ms, then 24, then three leads in a row
  t += 2200; x = sx + wire.PIXEL_UNITS / 4;
  for (const lead of [25, 24, 30, 30, 30, 30]) {
    x += 0.5;
    untimed.push(posed(2, t, BO, pose(x, 10)), posed(1, t + lead, BO, pose(x, 10)), { at: t + lead + 1, op: 'tick' });
    t += 300;
  }
  // the source silent to its bound and past it
  untimed.push(posed(2, t, BO, pose(x + 0.5, 10)), posed(1, t + 900, BO, pose(x + 1, 10)), posed(2, t + 901, BO, pose(x + 1.5, 10)));
  untimed.push(posed(1, t + 1802, BO, pose(x + 2, 10)), { at: t + 1803, op: 'tick' });
}
scenarios.push(await run({
  name: 'play-out, untimed: the cadence to its bounds, a faster and a slower rate, the snap to its bound, a lead, a silence',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    ...opened(1, 10, { peers: [intro(BO, 'Bo', pose(10, 10))], n: 2 }),
    { at: 20, op: 'halo', rooms: [EAST] },
    ...opened(2, 30),
    ...untimed,
  ],
}));

const timed = [];
{
  let t = 100, ts = 1000, x = 10;
  const at = (dt, dts, dx = 0.5, extra = {}, sock = 1) => {
    t += dt; ts = (ts + dts) % wire.POSE_TS_MOD; x += dx;
    timed.push(posed(sock, t, BO, pose(x, 10, { ts, ...extra })), { at: t + 1, op: 'tick' });
  };
  at(0, 100); at(100, 100); at(100, 100); at(5, 0, 0); at(100, 50); at(100, 49); at(100, 2000); at(100, 2001);
  at(100, 100, 0.5, { mv: 0 }); at(1500, 1500); at(100, 100);
  for (let i = 0; i < 11; i++) at(i ? 0 : 100, 100);
  timed.push(...ticks(t + 50, t + 1500, 150));
  t += 1500;
  ts = wire.POSE_TS_MOD - 150;
  at(100, 0); at(100, 100); at(100, 100); at(100, 100);
  at(2000, -300); at(1, -300, 0.5, {}, 2); at(1, -300);
  at(100, 100, 0.5, { ts: undefined });
  timed.push(posed(1, t + 100, BO, pose(x + 0.5, 10)), { at: t + 101, op: 'tick' });
  t += 200;
  at(0, 100); at(100, 100);
  timed.push(...ticks(t + 50, t + 650, 50));
}
scenarios.push(await run({
  name: 'play-out, timed: an introduction timed, a copy, the pause to its bounds, a stand, a backlog, the wrap, the resync',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    ...opened(1, 10, { peers: [intro(BO, 'Bo', pose(10, 10, { ts: 1000 }))], n: 2 }),
    { at: 20, op: 'halo', rooms: [EAST] },
    ...opened(2, 30),
    ...timed,
  ],
}));

const SIEGE = 'siege:17:5';
const still = (room) => [
  { at: 0, op: 'join', room, pose: pose(0, 5) },
  ...opened(1, 10, { peers: [intro(BO, 'Bo', pose(10, 10, { mv: 1 }))], n: 2 }),
  ...ticks(20, 300, 10),
  posed(1, 400, BO, pose(40, 10)), ...ticks(401, 420, 1),
  posed(1, 500, BO, pose(70.01, 10)), ...ticks(501, 1000, 83),
  posed(1, 1100, BO, pose(70.01 + 4096, 10, { mv: 0 })), { at: 1101, op: 'tick' },
  posed(1, 1200, BO, pose(70.01 + 8192.01, 10, { mv: 0 })), { at: 1201, op: 'tick' },
];
scenarios.push(await run({ name: 'play-out in a dungeon: the scene snap to its bound, the hold to its bound', steps: still('dungeon:m5') }));
scenarios.push(await run({ name: 'play-out in a battle: the world snap in its own units', steps: still(SIEGE) }));

// ── the renown order ───────────────────────────────────────────────
const R = (at, order, lv) => ({ at, op: 'renown', order, lv });
const rn = (sock, at, lv, id = ME) => ({ at, op: 'msg', sock, data: { t: 'renown', id, lv } });
scenarios.push(await run({
  name: 'renown: held before a welcome, each socket its own word and gate, the resend and the keep to their bounds',
  steps: [
    R(0, 'r-1', 5),
    { at: 5, op: 'join', room: CELL, pose: pose(0, 5) },
    R(6, 'r-2', 6),
    ...opened(1, 10, { peers: [intro(BO, 'Bo', pose(10, 10)), intro('peer-cc-3', 'Cy', pose(11, 10))], n: 3 }),
    R(100, 'r-low', 4),
    R(200, 'r-same', 6),
    R(300, 'x'.repeat(1025), 9),
    R(310, '€'.repeat(1024), 3),
    R(320, '', 9),
    R(330, 'r-str', '7'),
    R(340, 'r-frac', 7.5),
    R(350, 'r-zero', 0),
    R(360, 'r-neg', -2),
    R(370, 'r-big', 2 ** 53),
    R(380, 'r-null', null),
    { at: 3014, op: 'tick' },
    { at: 3015, op: 'tick' },
    { at: 3020, op: 'halo', rooms: [EAST, WEST, NORTH] },
    { at: 3030, op: 'sopen', sock: 2 },
    welcome(2, 3040, { v: OLD }),
    ...opened(3, 3050),
    { at: 3060, op: 'sopen', sock: 4 },
    R(3500, 'r-3', 8),
    R(3600, 'r-4', 9),
    welcome(4, 3700),
    { at: 4499, op: 'tick' },
    { at: 4500, op: 'tick' },
    rn(1, 4600, 9),
    rn(3, 4700, 8),
    rn(1, 4800, 7, BO), rn(1, 4810, 5, BO), rn(1, 4820, 'x', BO), rn(1, 4830, 3, 'peer-zz-9'),
    ...ticks(6600, 7800, 600),
    rn(3, 7900, 9),
    { at: 8000, op: 'join', room: EAST, pose: pose(1, 5) },
    R(8100, 'r-5', 12),
    { at: 8200, op: 'rehello' },
    { at: 8210, op: 'sopen', sock: 5 },
    { at: 8220, op: 'sopen', sock: 6 },
    { at: 8230, op: 'sopen', sock: 7 },
    welcome(6, 8240),
    welcome(7, 8250, { v: OLD }),
    ...ticks(11300, 14300, 1000),
    { at: 58099, op: 'tick' },
    { at: 58100, op: 'tick' },
    R(58200, 'r-6', 3),
    { at: 58300, op: 'leave' },
    R(58400, 'r-7', 13),
  ],
}));

// The smoothing's pure functions on their bounds: each its arguments and what the JS answered
const samples = [];
const sample = (fn, ...args) => samples.push({ fn, args, out: online[fn](...JSON.parse(JSON.stringify(args))) ?? null });
for (const l of [[50], [2000, 50], [7, 7, 7, 7, 7, 7], [1e-9, 3, 2]]) sample('cadenceOf', l);
for (const [l, c] of [[[100], 100], [[300, 0], 100], [[50, 150], 100], [[1000], 10]]) sample('cushionOf', l, c);
for (const a of [[50, 300, false], [49.999, 300, false], [100, 300, true], [99.999, 300, true], [150, 300, true], [600, 300, true],
  [2000, 300, true], [2000, 300, false], [50, 150, true], [0, 100, true], [-5, 100, true]]) sample('segmentFor', ...a);
for (const a of [[100, 0, 100, 100], [100, 0, 100, 101], [1000, 0, 100, 100], [1000, 0, 100, 150], [10, 50, 100, 100], [175, 25, 100, 100], [0, 0, 0, 0], [5, 5, 0, 0]]) sample('rateFor', ...a);
const A = pose(0, 0, { yaw: 3.1, pitch: 0.2, st: 1 }), B = pose(10.3, -4.1, { yaw: -3.1, pitch: -0.1, mv: 0 });
for (const t of [-0.5, 0.5, 1.5]) sample('lerpPose', A, B, t);
sample('lerpPose', B, B, 0.3);
const path = [{ pose: A, c: 100 }, { pose: B, c: 100 }, { pose: pose(20, 3), c: 260 }, { pose: pose(30, 3), c: 260 }];
for (const c of [99, 100, 101, 259.999, 260]) sample('poseAlong', path, c);
const L0 = { x: -1, z: -1, mv: 1, at: 1000 };
for (const [last, p, now] of [[L0, pose(-1, -1), 1000 + wire.HEARTBEAT_MS - 1], [L0, pose(-1, -1), 1000 + wire.HEARTBEAT_MS], [L0, pose(0, -1), 1001],
  [L0, pose(-1 - 319, -1), 1001], [L0, pose(-1, -1 + 320), 1001], [{ ...L0, mv: 0 }, pose(-1, -1, { mv: 0 }), 1001], [{ ...L0, mv: 0 }, pose(-1, -1, { mv: 2 }), 1001],
  [{ ...L0, x: U - 5 }, pose(U - 5, -1, { mv: 0 }), 1001], [{ ...L0, x: U - 5 }, pose(U + 5, -1), 1001]]) sample('haloPoseDue', last, p, now);
const OWNED = `owned:${'a'.repeat(32)}.${'b'.repeat(16)}`;
for (const k of [SIEGE, 'royal:3:1', 'dungeon:m5', 'world:0,0', 'chat:region.7', `caravan:${'c'.repeat(24)}`, `caravan:${'c'.repeat(23)}`,
  `${OWNED}:5.4294967295`, `${OWNED}:5.4294967296`, `${OWNED}:4294967296.7`, `${OWNED}:5.0`, `${OWNED}:boat.9007199254740991`,
  `${OWNED}:boat.9007199254740992`, `${OWNED}:boat.0`]) sample('snapUnitsFor', k);

const text = JSON.stringify({ wall: WALL, me: ME, scenarios, samples });
writeFileSync(join(OUT, 'relay4.json'), text);
console.log(`relay4: ${scenarios.length} scenarios, ${scenarios.reduce((n, s) => n + s.records.length, 0)} steps, ${text.length} bytes`);
if (text.length > 300_000) throw new Error(`relay4.json is ${text.length} bytes`);
