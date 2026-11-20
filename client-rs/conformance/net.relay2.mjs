// The relay session's second half, recorded off the real JS: OnlineSession (src/net/online.js) on a fake socket and a
// fake clock, through the halo rooms, a node's cover, the badge's rehello, the lease, the yard push, the look, the card
// tables, the chat gate and items, and each peer's play-out. Each step records every frame, socket and
// minter call, what the session told the game, and its state. Also samples the smoothing's pure functions. Writes
// fixtures/net/relay2.json; crates/dfo-net/tests/net_relay2.rs replays it against the Rust machine.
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
const { SEEDS: PEER_SEEDS } = await import('./relay.laws.seeds.peers.mjs');
const { SEEDS: TABLE_SEEDS } = await import('./relay.laws.seeds.tables.mjs');

function recordedRand(seed) {
  let s = seed >>> 0 || 1;
  const drawn = [];
  const rand = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const v = s / 2 ** 32; drawn.push(v); return v; };
  return { rand, drawn };
}

const flush = () => new Promise((r) => setImmediate(r));
const NO_CHAT = 'bad';

async function run({ name, config = {}, minter = null, mayChat = false, seed = 11, steps }) {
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
    url: 'wss://relay.example', name: 'Ada', id: 'peer-me-1', secret: 'secret-me-0001', look: { race: 'Breton', gender: 'female', faceIndex: 2, items: [] },
    WebSocketImpl: FakeSocket, now: () => clock, rand, wave, mintToken, ...config,
  });
  if (mayChat) s.mayChat = (line) => !line.includes(NO_CHAT);
  const told = [];
  s.onChat = (line) => told.push({ ev: 'chat', line });
  s.onHost = (id, mine) => told.push({ ev: 'host', id, mine });
  s.onSuperseded = () => told.push({ ev: 'superseded' });
  s.onPeerDeath = (p, pose, room, how) => told.push({ ev: 'death', id: p.id, room, intro: !!how?.intro });
  s.onLaw = (v) => told.push({ ev: 'law', kind: 'law', value: v });
  s.onFrozen = (v) => told.push({ ev: 'law', kind: 'frozen', value: v });
  s.onLease = (l) => told.push({ ev: 'lease', l });
  yard.onYardWords((words) => told.push({ ev: 'yard', words }));
  const sock = (n) => { if (!sockets[n - 1]) throw new Error(`relay2 ${name}: no socket ${n}`); return sockets[n - 1]; };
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
      case 'chat': ret = s.sendChat(step.text, { ch: step.ch ?? null, me: !!step.me, items: step.items ?? null }); break;
      case 'death': ret = s.sendDeath(); break;
      case 'halo': s.setHalo(step.rooms); break;
      case 'crosses': ret = [s.crossesNow(step.room), s.inRoom(step.room), s.coverOf(step.room)]; break;
      case 'rehello': ret = s.rehello(); break;
      case 'lease': ret = s.sendLease(step.l); break;
      case 'yard': ret = yard.carryYardOrder(step.order, clock); break;
      case 'look': ret = s.setLook(step.look); break;
      case 'table': ret = step.game === 'holdem' ? s.sendHoldem(step.word) : step.game === 'iliac' ? s.sendIliac(step.word) : s.sendGambit(step.word); break;
      case 'world': ret = s.sendWorld(step.data, { final: !!step.final }); break;
      case 'sopen': await sock(step.sock).onopen(); break;
      case 'msg': sock(step.sock).onmessage({ data: typeof step.data === 'string' ? step.data : JSON.stringify(step.data) }); break;
      case 'close': sock(step.sock).onclose({ code: step.code, reason: step.reason ?? '' }); break;
      case 'error': sock(step.sock).onerror(); break;
      default: throw new Error(`relay2: unknown step ${step.op}`);
    }
    await flush(); await flush();
    records.push({ step, ret, out: [...out], told: JSON.parse(JSON.stringify(told)), state: snapshot(s) });
  }
  return { name, config, minter, mayChat, rands: drawn, records };
}

function snapshot(s) {
  const st = yard.yardPushState();
  return {
    status: s.status, error: s.error, terminal: s.terminal, room: s.room, retryAt: s._retryAt, backoff: s._backoff,
    host: s.host, roomCount: s.roomCount, layer: s.layer, cover: s._cover ?? null,
    halo: [...s._halo].map(([room, h]) => [room, h.status, h.retryAt ?? null, h.backoff, h.cover ?? null, h.ly ?? 0]),
    peers: [...s.peers.values()].map((p) => [p.id, p.name, !!p.told, p.shown ?? null, p.pose ?? null, p.src ?? null]),
    sent: s.stats.sent, poses: s.stats.poses, received: s.stats.received, reconnects: s.stats.reconnects,
    chats: s.stats.chats, chatsDropped: s.stats.chatsDropped, haloThinned: s.stats.haloThinned, yard: [st.healthy, st.epoch],
  };
}

const CELL = 'world:100,-3';
const EAST = 'world:101,-3', WEST = 'world:99,-3';
const HUB = wire.SOCIAL_ROOM;
const pose = (x, z, extra = {}) => ({ x, y: 2, z, yaw: 0.5, pitch: 0, mv: 1, ...extra });
const peer = (id, name, x = 10, z = 10, extra = {}) => ({ id, name, look: { race: 'Nord', gender: 'male', faceIndex: 0, items: [] }, pose: pose(x, z, { ts: 100 }), ...extra });
const walk = (from, ms, x0 = 0, every = 16) => { const l = []; for (let t = 0, i = 0; t <= ms; t += every, i++) l.push({ at: from + t, op: 'pose', pose: pose(x0 + i * 0.1, 5) }); return l; };
const ticks = (from, to, every = 100) => { const l = []; for (let t = from; t <= to; t += every) l.push({ at: t, op: 'tick' }); return l; };
const V = 'world350';

const scenarios = [];
scenarios.push(await run({
  name: 'halo: thinned poses, a death everywhere, its own pings, drops and retries, a crossing waited for and promoted',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, data: { t: 'welcome', v: V, peers: [], n: 1 } },
    { at: 30, op: 'halo', rooms: [EAST, WEST, 'dungeon:m5'] },
    { at: 40, op: 'sopen', sock: 2 },
    { at: 50, op: 'msg', sock: 2, data: { t: 'welcome', v: V, peers: [], n: 1 } },
    { at: 60, op: 'sopen', sock: 3 },
    ...walk(100, 500),
    { at: 650, op: 'msg', sock: 3, data: { t: 'welcome', v: V, rf: 1, ly: 2, peers: [peer('peer-hh-1', 'Bo', 1, 5)], n: 2 } },
    ...walk(700, 400, 5),
    { at: 1150, op: 'msg', sock: 2, data: { t: 'pose', id: 'peer-ee-2', p: pose(2, 5, { ts: 1100 }) } },
    ...walk(1200, 300, 9),
    { at: 1600, op: 'crosses', room: EAST },
    ...ticks(1700, 7000, 500),
    { at: 7100, op: 'death' },
    { at: 7200, op: 'pose', pose: pose(20, 5) },
    { at: 7300, op: 'close', sock: 3, code: 1006 },
    ...ticks(7400, 10000, 400),
    { at: 10100, op: 'close', sock: 2, code: wire.CLOSE_SAME_ROOM },
    ...ticks(10200, 19000, 1000),
    { at: 19050, op: 'crosses', room: EAST },
    { at: 19100, op: 'join', room: EAST, pose: pose(30, 5) },
    { at: 19200, op: 'sopen', sock: 5 },
    { at: 19300, op: 'msg', sock: 5, data: { t: 'welcome', v: V, peers: [peer('peer-ee-2', 'Ed', 3, 5)], n: 2 } },
    { at: 19400, op: 'join', room: EAST, pose: pose(31, 5) },
    { at: 19500, op: 'pose', pose: pose(32, 5) },
    { at: 19600, op: 'crosses', room: CELL },
    { at: 19700, op: 'close', sock: 1, code: wire.CLOSE_BUSY, reason: 'busy' },
    ...ticks(19800, 30000, 1000),
    { at: 30100, op: 'halo', rooms: [] },
    { at: 30200, op: 'close', sock: 5, code: wire.CLOSE_REPLACED },
    { at: 30300, op: 'leave' },
  ],
}));

scenarios.push(await run({
  name: 'cover: a node socket, a crossing inside it renamed, a halo the node or another halo covers never opened',
  steps: [
    { at: 0, op: 'join', room: 'world:4,-3', pose: pose(0, 5) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, data: { t: 'welcome', v: V, cells: [4, -4, 6, -2], peers: [peer('peer-aa-1', 'Bo')], n: 2 } },
    { at: 30, op: 'halo', rooms: ['world:5,-4', 'world:6,-3'] },
    { at: 40, op: 'sopen', sock: 2 },
    { at: 50, op: 'msg', sock: 2, data: { t: 'welcome', v: V, cells: [6, -4, 8, -2], peers: [], n: 1 } },
    { at: 60, op: 'halo', rooms: ['world:6,-3', 'world:7,-3', 'world:8,-3'] },
    { at: 70, op: 'crosses', room: 'world:7,-4' },
    { at: 80, op: 'join', room: 'world:5,-4', pose: pose(1, 5) },
    { at: 90, op: 'pose', pose: pose(2, 5) },
    { at: 100, op: 'crosses', room: 'world:4,-3' },
    { at: 110, op: 'msg', sock: 1, data: { t: 'leave', id: 'peer-aa-1' } },
    { at: 120, op: 'join', room: 'world:6,-3', pose: pose(3, 5) },
    { at: 130, op: 'crosses', room: 'world:7,-3' },
    { at: 140, op: 'msg', sock: 2, data: { t: 'welcome', v: V, cells: [7, -4, 9, -2], peers: [], n: 1 } },
    { at: 150, op: 'leave' },
  ],
}));

scenarios.push(await run({
  name: 'rehello: a fresh socket for each open room, promoted at its hello, the old one retired, a stuck one let go',
  minter: { answers: [{ tok: 'tok-aa' }, { tok: 'tok-bb' }, { tok: 'tok-cc' }, { tok: 'tok-dd' }, { tok: 'tok-ee' }] },
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, data: { t: 'welcome', v: V, ly: 3, peers: [], n: 1 } },
    { at: 30, op: 'halo', rooms: [EAST] },
    { at: 40, op: 'sopen', sock: 2 },
    { at: 50, op: 'msg', sock: 2, data: { t: 'welcome', v: V, peers: [], n: 1 } },
    { at: 1000, op: 'rehello' },
    { at: 1010, op: 'sopen', sock: 3 },
    { at: 1020, op: 'sopen', sock: 4 },
    { at: 1030, op: 'pose', pose: pose(1, 5) },
    { at: 1040, op: 'msg', sock: 3, data: { t: 'welcome', v: V, peers: [], n: 1 } },
    { at: 1050, op: 'close', sock: 4, code: 1006 },
    { at: 2000, op: 'rehello' },
    ...ticks(2100, 4500, 400),
    ...ticks(5000, 13000, 1000),
    { at: 13100, op: 'leave' },
    { at: 13200, op: 'rehello' },
  ],
}));

scenarios.push(await run({
  name: 'hub: the lease asked and heard, a freeze asks once more, the yard push both ways, the chat gate and items',
  mayChat: true,
  steps: [
    { at: 0, op: 'join', room: HUB },
    { at: 10, op: 'yard', order: 'yard-order-0' },
    { at: 20, op: 'sopen', sock: 1 },
    { at: 30, op: 'msg', sock: 1, data: { t: 'welcome', v: V, ldo: 1, yd: 1, peers: [], n: 1 } },
    { at: 100, op: 'tick' },
    { at: 200, op: 'msg', sock: 1, data: { t: 'lease', l: 'lease-one.sig' } },
    { at: 300, op: 'msg', sock: 1, data: { t: 'lease', l: '' } },
    { at: 400, op: 'msg', sock: 1, data: { t: 'frozen', until: 5 } },
    ...ticks(500, 6500, 1000),
    { at: 7000, op: 'yard', order: 'yard-order-1' },
    { at: 7100, op: 'yard', order: 'yard-order-2' },
    { at: 7200, op: 'msg', sock: 1, data: { t: 'yard', l: [[7, 3, 1], [9, 0, 2]] } },
    { at: 7300, op: 'msg', sock: 1, data: { t: 'yard', l: [[0, 3, 1]] } },
    { at: 8000, op: 'chat', text: 'a bad word' },
    { at: 8100, op: 'chat', text: 'look at this', items: PEER_SEEDS.validChatItems[0] },
    { at: 9000, op: 'chat', text: 'and these', items: PEER_SEEDS.validChatItems[1] },
    { at: 10000, op: 'chat', text: 'too big', items: PEER_SEEDS.validChatItems[2] },
    { at: 11000, op: 'chat', text: 'not items', items: [7] },
    { at: 12000, op: 'close', sock: 1, code: 1006 },
    { at: 12100, op: 'yard', order: 'yard-order-3' },
  ],
}));

scenarios.push(await run({
  name: 'a lease room: the lease handed once ahead of the next frame, a newer one after the gap, the look and the tables',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'lease', l: 'lease-early.sig' },
    { at: 30, op: 'msg', sock: 1, data: { t: 'welcome', v: V, peers: [peer('peer-aa-1', 'Bo')], n: 2 } },
    { at: 40, op: 'lease', l: 'lease-one.sig' },
    { at: 50, op: 'chat', text: 'first' },
    { at: 1050, op: 'chat', text: 'second' },
    { at: 2000, op: 'lease', l: 'lease-two.sig' },
    { at: 3000, op: 'pose', pose: pose(1, 5) },
    { at: 7000, op: 'pose', pose: pose(2, 5) },
    { at: 7100, op: 'look', look: { race: 'Nord', gender: 'male', faceIndex: 1, items: [] } },
    { at: 7200, op: 'look', look: { race: 'Nord', gender: 'male', faceIndex: 1, items: [] } },
    { at: 7300, op: 'look', look: { race: 'Nord', gender: 'male', faceIndex: 3, items: [] } },
    ...ticks(7400, 10000, 600),
    { at: 10100, op: 'table', game: 'holdem', word: TABLE_SEEDS.validHoldemIn[0] },
    { at: 10101, op: 'table', game: 'holdem', word: { op: 'nope' } },
    { at: 10102, op: 'table', game: 'gambit', word: TABLE_SEEDS.validGambitIn[0] },
    { at: 10103, op: 'world', data: { a: 1 } },
    { at: 300100, op: 'pose', pose: pose(3, 5) },
    { at: 300200, op: 'chat', text: 'old lease' },
  ],
}));

scenarios.push(await run({
  name: 'smoothing: timed and untimed poses played out, a second room heard, a pause and a jump',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, data: { t: 'welcome', v: V, peers: [peer('peer-aa-1', 'Bo', 10, 10)], n: 2 } },
    { at: 30, op: 'halo', rooms: [EAST] },
    { at: 40, op: 'sopen', sock: 2 },
    { at: 50, op: 'msg', sock: 2, data: { t: 'welcome', v: V, peers: [], n: 1 } },
    ...Array.from({ length: 30 }, (_, i) => [
      { at: 100 + i * 100, op: 'msg', sock: 1, data: { t: 'pose', id: 'peer-aa-1', p: pose(10 + i * 0.7, 10, { ts: 200 + i * 100 + (i % 3) * 7 }) } },
      { at: 130 + i * 100 + (i % 4) * 9, op: 'msg', sock: 1, data: { t: 'pose', id: 'peer-bb-2', p: pose(20 - i * 0.5, 12, { yaw: 3.1 - i * 0.3 }) } },
      ...(i % 5 === 2 ? [{ at: 150 + i * 100, op: 'msg', sock: 2, data: { t: 'pose', id: 'peer-aa-1', p: pose(10 + i * 0.7 + 0.2, 10, { ts: 230 + i * 100 }) } }] : []),
      { at: 160 + i * 100, op: 'tick' },
      { at: 190 + i * 100, op: 'tick' },
    ]).flat(),
    ...ticks(3200, 6000, 250),
    { at: 6100, op: 'msg', sock: 1, data: { t: 'pose', id: 'peer-aa-1', p: pose(900, 10, { ts: 6100, mv: 0 }) } },
    ...ticks(6150, 6600, 50),
    { at: 6700, op: 'msg', sock: 2, data: { t: 'pose', id: 'peer-aa-1', p: pose(901, 10, { ts: 6650 }) } },
    { at: 6750, op: 'tick' },
    { at: 6800, op: 'msg', sock: 1, data: { t: 'leave', id: 'peer-aa-1' } },
    { at: 6850, op: 'tick' },
  ],
}));

// The smoothing's pure functions, sampled: each its arguments and what the JS answered
const samples = [];
const sample = (fn, ...args) => samples.push({ fn, args, out: online[fn](...JSON.parse(JSON.stringify(args))) ?? null });
for (const l of [[], [100], [120, 80, 100], [50, 1000, 60, 70, 2000], [33, 33, 34, 33.5]]) sample('cadenceOf', l);
for (const [l, c] of [[[], 100], [[90, 130], 100], [[10, 20, 400, 30], 50]]) sample('cushionOf', l, c);
for (const a of [[null, 100, false], [50, 100, true], [400, 100, false], [3000, 100, true], [20, 1000, true]]) sample('segmentFor', ...a);
for (const a of [[100, 30, 100, 100], [500, 30, 100, 100], [0, 30, 100, 100], [200, 30, 100, 300]]) sample('rateFor', ...a);
const A = pose(0, 0, { yaw: 3.0, pitch: 0.2 }), B = pose(10.3, -4.1, { yaw: -3.0, pitch: -0.1, mv: 0, wd: 1 });
for (const t of [0, 0.25, 0.5, 0.999, 1]) sample('lerpPose', A, B, t);
sample('lerpPose', null, B, 0.5);
const path = [{ pose: A, c: 100 }, { pose: B, c: 200 }, { pose: pose(20, 3), c: 260 }];
for (const c of [50, 100, 150, 210, 259, 300]) sample('poseAlong', path, c);
for (const [last, p, now] of [[null, A, 0], [{ x: 0, z: 0, mv: 1, at: 0 }, A, 100], [{ x: 0, z: 0, mv: 1, at: 0 }, A, 30000], [{ x: 0, z: 0, mv: 1, at: 0 }, pose(0, 0, { mv: 0 }), 100], [{ x: 0, z: 0, mv: 1, at: 0 }, pose(9999, 0), 100], [{ x: 0, z: 0, mv: 1, at: 0 }, pose(300, 0), 100]]) sample('haloPoseDue', last, p, now);
for (const k of [CELL, 'dungeon:m5', HUB]) sample('snapUnitsFor', k);

const text = JSON.stringify({ wall: WALL, scenarios, samples });
writeFileSync(join(OUT, 'relay2.json'), text);
if (text.length > 1_000_000) throw new Error(`relay2.json is ${text.length} bytes`);
