// The client's sessions, recorded off the real JS: OnlineSession (src/net/online.js) driven over a fake socket and a
// fake clock through scripted scenarios. Each step records every frame the session sends, every socket it opens or
// closes, every minter hook it calls, what it told the game, and its state after. Writes fixtures/net/relay.json;
// crates/dfo-net/tests/net.rs feeds its own machine the same steps and must match each record exactly.
// The game server's session and the account client are recorded by net.gs.mjs and net.account.mjs (imported below).
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

const realInfo = console.info, realWarn = console.warn, realError = console.error, realNow = Date.now;
console.info = () => {}; console.warn = () => {}; console.error = () => {};
const WALL = 1_790_000_000_000;
Date.now = () => WALL;

const { OnlineSession } = await import('../../src/net/online.js');
const { reconnectWave } = await import('../../src/net/reconnectWave.js');

/** A fixed random source whose every draw is recorded, so the Rust machine is handed the same numbers in order. */
function recordedRand(seed) {
  let s = seed >>> 0 || 1;
  const drawn = [];
  const rand = () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const v = s / 2 ** 32; drawn.push(v); return v; };
  return { rand, drawn };
}

const flush = () => new Promise((r) => setImmediate(r));

/** One scenario: a session on a fake socket and clock, the steps run in order. */
async function run({ name, config = {}, minter = null, seed = 7, steps }) {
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
  // the wave draws from the page's own source; one source here, shared as the Rust test shares it
  const wave = reconnectWave({ rand, online: () => true });
  let mintToken = null;
  const mints = [];
  if (minter) {
    let i = 0;
    mintToken = Object.assign(async (room) => {
      const m = minter.answers[Math.min(i++, minter.answers.length - 1)];
      mintToken.lastWhy = m.tok ? null : m.why;
      mints.push(m);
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
  const s = new OnlineSession({
    url: 'wss://relay.example', name: 'Ada', id: 'peer-me-1', secret: 'secret-me-0001', look: { race: 'Breton', gender: 'female', faceIndex: 2, items: [] },
    WebSocketImpl: FakeSocket, now: () => clock, rand, wave, mintToken, ...config,
  });
  const told = [];
  s.onChat = (line) => told.push({ ev: 'chat', line });
  s.onHost = (id, mine) => told.push({ ev: 'host', id, mine });
  s.onSuperseded = () => told.push({ ev: 'superseded' });
  s.onPeerDeath = (p, pose, room, how) => told.push({ ev: 'death', id: p.id, room, intro: !!how?.intro });
  s.onLaw = (v) => told.push({ ev: 'law', kind: 'law', value: v });
  s.onBanned = (v) => told.push({ ev: 'law', kind: 'banned', value: v });
  s.onSlowed = (v) => told.push({ ev: 'law', kind: 'slowed', value: v });
  const sock = (n) => { const k = n === 'last' ? sockets.length : n; if (!sockets[k - 1]) throw new Error(`net fixture ${name}: no socket ${n} (${JSON.stringify(snapshot(s))})`); return sockets[k - 1]; };
  const records = [];
  for (const step of steps) {
    clock = step.at;
    if (step.sock === 'last') step.sock = sockets.length;
    out.length = 0; told.length = 0;
    let ret = null;
    switch (step.op) {
      case 'join': s.join(step.room, step.pose ?? null); break;
      case 'leave': s.leave(); break;
      case 'tick': s.tick(); break;
      case 'pose': ret = s.sendPose(step.pose); break;
      case 'chat': ret = s.sendChat(step.text, { ch: step.ch ?? null, me: !!step.me }); break;
      case 'death': ret = s.sendDeath(); break;
      case 'supersede': s.supersede(); break;
      case 'resume': s.resume({ claim: !!step.claim }); break;
      case 'claim': s.claim = true; break;
      case 'rejoin': ret = s.rejoin(step.room, step.after); break;
      case 'sopen': await sock(step.sock).onopen(); break;
      case 'msg': sock(step.sock).onmessage({ data: typeof step.data === 'string' ? step.data : JSON.stringify(step.data) }); break;
      case 'close': sock(step.sock).onclose({ code: step.code, reason: step.reason ?? '' }); break;
      case 'error': sock(step.sock).onerror(); break;
      default: throw new Error(`net fixture: unknown step ${step.op}`);
    }
    await flush(); await flush();
    records.push({ step, ret, out: [...out], told: JSON.parse(JSON.stringify(told)), state: snapshot(s) });
  }
  return { name, config, minter, rands: drawn, records };
}

function snapshot(s) {
  return {
    status: s.status, error: s.error, terminal: s.terminal, terminalAt: s.terminalAt, room: s.room, retryAt: s._retryAt,
    backoff: s._backoff, host: s.host, roomCount: s.roomCount, superseded: s.superseded, barred: s.barred, layer: s.layer,
    peers: [...s.peers.values()].map((p) => [p.id, p.name, !!p.told]),
    sent: s.stats.sent, poses: s.stats.poses, received: s.stats.received, reconnects: s.stats.reconnects, chats: s.stats.chats,
    chatsDropped: s.stats.chatsDropped,
  };
}

// ── the scripts ─────────────────────────────────────────────────────
const CELL = 'world:100,-3';   // TAMRIEL-WIDE: a cell past the Bay's map, negative row
const pose = (x, z, extra = {}) => ({ x, y: 2, z, yaw: 0.5, pitch: 0, mv: 1, ...extra });
const peer = (id, name, x = 10, z = 10, extra = {}) => ({ id, name, look: { race: 'Nord', gender: 'male', faceIndex: 0, items: [] }, pose: pose(x, z, { ts: 100 }), ...extra });

/** Walking: a pose every frame at 60 Hz for `ms`, moving along x. */
function walk(from, ms, x0 = 0) {
  const steps = [];
  for (let t = 0, i = 0; t <= ms; t += 16, i++) steps.push({ at: from + t, op: 'pose', pose: pose(x0 + i * 0.1, 5) });
  return steps;
}
const ticks = (from, to, every = 100) => { const l = []; for (let t = from; t <= to; t += every) l.push({ at: t, op: 'tick' }); return l; };

const scenarios = [];
scenarios.push(await run({
  name: 'cell: welcome, roster, poses at speed, strangers asked, chat both ways, w2 batches, a drop and its reconnect',
  config: { wire2: true },
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 5) },
    { at: 30, op: 'sopen', sock: 1 },
    { at: 40, op: 'pose', pose: pose(0.5, 5) },
    { at: 80, op: 'msg', sock: 1, data: { t: 'welcome', v: 'world350', host: null, now: WALL + 5000, gs: 'wss://gs.example:8790', gp: 'pass.sig', peers: [peer('peer-aa-1', 'Bo'), peer('peer-bb-2', 'Cy', 20, 20)] } },
    ...walk(100, 1200),
    { at: 1400, op: 'msg', sock: 1, data: { t: 'join', id: 'peer-cc-3', name: 'Di', look: null, pose: pose(1, 1) } },
    { at: 1420, op: 'pose', pose: pose(30, 5) },
    { at: 1500, op: 'msg', sock: 1, data: { t: 'pose', id: 'peer-zz-9', p: pose(3, 3, { ts: 900 }) } },
    { at: 1510, op: 'msg', sock: 1, data: { t: 'poses', l: [['peer-yy-8', pose(4, 4)], ['peer-aa-1', pose(11, 10)], 'junk'] } },
    { at: 1520, op: 'msg', sock: 1, data: { t: 'fb', f: [{ t: 'leave', id: 'peer-bb-2' }, { t: 'poses', l: [['peer-xx-7', pose(5, 5)]] }, 7, { t: 'fb', f: [] }, { t: 'trade', id: 'peer-aa-1', data: {} }] } },
    ...ticks(1600, 2600),
    { at: 2700, op: 'chat', text: 'hello there' },
    { at: 2701, op: 'chat', text: 'again' },
    { at: 2702, op: 'chat', text: 'and again' },
    { at: 2703, op: 'chat', text: '   ' },
    { at: 2704, op: 'chat', text: 'party line', ch: 'party' },
    { at: 3300, op: 'chat', text: 'later' },
    ...Array.from({ length: 24 }, (_, i) => ({ at: 3400 + i, op: 'msg', sock: 1, data: { t: 'chat', id: 'peer-aa-1', name: 'Bo', text: `line ${i}`, at: 5 } })),
    { at: 3500, op: 'msg', sock: 1, data: { t: 'chat', id: 'peer-me-1', name: 'Ada', text: 'mine back', me: true } },
    { at: 3600, op: 'msg', sock: 1, data: { t: 'pose', id: 'peer-aa-1', p: pose(11, 10, { dd: 1, ts: 300 }) } },
    { at: 3610, op: 'msg', sock: 1, data: { t: 'host', id: 'peer-cc-3' } },
    { at: 3620, op: 'msg', sock: 1, data: '{not json' },
    ...ticks(3700, 9000, 500),
    { at: 9100, op: 'error', sock: 1 },
    { at: 9101, op: 'close', sock: 1, code: 1006 },
    ...ticks(9200, 13000, 200),
    { at: 13100, op: 'sopen', sock: 2 },
    { at: 13150, op: 'msg', sock: 2, data: { t: 'welcome', v: 'world350', host: 'peer-cc-3', peers: [peer('peer-cc-3', 'Di')], n: 3 } },
    ...ticks(13200, 14000, 400),
    { at: 14100, op: 'leave' },
  ],
}));

scenarios.push(await run({
  name: 'hub link: account, claim, channel heartbeats, counts, the seat taken (4000), resume and rejoin',
  config: { presence: false, acct: 'acct-0001', asecret: 'asecret-0001' },
  steps: [
    { at: 0, op: 'claim' },
    { at: 1, op: 'join', room: 'chat:world' },
    { at: 20, op: 'sopen', sock: 1 },
    { at: 50, op: 'msg', sock: 1, data: { t: 'welcome', v: 'world350', peers: [{ id: 'peer-aa-1', name: 'Bo', sub: 'acct-aa01' }], n: 600 } },
    { at: 60, op: 'msg', sock: 1, data: { t: 'n', n: 650 } },
    { at: 70, op: 'msg', sock: 1, data: { t: 'join', id: 'peer-dd-4', name: 'Ed' } },
    { at: 80, op: 'msg', sock: 1, data: { t: 'leave', id: 'peer-aa-1', n: 640 } },
    { at: 90, op: 'chat', text: 'guild words', ch: 'guild' },
    { at: 95, op: 'chat', text: 'waves', me: true },
    ...ticks(100, 45_000, 5000),
    { at: 45_100, op: 'msg', sock: 1, data: { t: 'law', order: 'o.1' } },
    { at: 45_110, op: 'msg', sock: 1, data: { t: 'slowed', ms: 3000 } },
    { at: 45_120, op: 'msg', sock: 1, data: { t: 'chat', ch: 'staff', sl: 9 } },
    { at: 45_200, op: 'close', sock: 1, code: 4000 },
    ...ticks(45_300, 47_000, 500),
    { at: 47_100, op: 'rejoin', room: 'chat:world', after: 1000 },
    { at: 47_200, op: 'resume', claim: true },
    { at: 47_300, op: 'rejoin', room: 'chat:world', after: 1000 },
    { at: 47_350, op: 'join', room: 'chat:world' },
    { at: 47_400, op: 'sopen', sock: 2 },
  ],
}));

scenarios.push(await run({
  name: 'tokens: a mint per hello, a tokenless refusal asked again, busy with the token unread, a policy close',
  config: {},
  minter: { cool: 1500, holds: false, answers: [{ tok: 'tok-1' }, { tok: null, why: 'offline' }, { tok: 'tok-2' }, { tok: 'tok-2' }, { tok: null, why: 'no-session' }] },
  steps: [
    { at: 0, op: 'join', room: 'dungeon:m187853213', pose: pose(1, 1) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 40, op: 'msg', sock: 1, data: { t: 'welcome', v: 'world300', host: 'peer-me-1', peers: [] } },
    { at: 50, op: 'close', sock: 1, code: 1006 },
    ...ticks(100, 2500, 300),
    { at: 2600, op: 'sopen', sock: 2 },
    { at: 2700, op: 'close', sock: 2, code: 1008, reason: 'no token' },
    ...ticks(2800, 9000, 400),
    { at: 9100, op: 'sopen', sock: 3 },
    { at: 9200, op: 'close', sock: 3, code: 1013, reason: 'busy, token unread' },
    ...ticks(9300, 16000, 500),
    { at: 16100, op: 'sopen', sock: 4 },
    { at: 16200, op: 'msg', sock: 4, data: { t: 'error', m: 'old ground' } },
    { at: 16210, op: 'close', sock: 4, code: 1008, reason: 'old ground' },
    ...ticks(16300, 18000, 500),
    { at: 18100, op: 'rejoin', room: 'dungeon:m187853213', after: 1000 },
    { at: 18200, op: 'sopen', sock: 5 },
    { at: 18300, op: 'close', sock: 5, code: 1008, reason: 'no token' },
    ...ticks(18400, 20000, 800),
  ],
}));

scenarios.push(await run({
  name: 'room changes, a layer kept across a drop, a node moved (4003), a ban, a seat asked of a silent host',
  steps: [
    { at: 0, op: 'join', room: 'world:12,7', pose: pose(0, 0) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, data: { t: 'welcome', v: 'world300', ly: 2, peers: [peer('peer-aa-1', 'Bo')] } },
    { at: 30, op: 'close', sock: 1, code: 1001 },
    ...ticks(100, 2500, 300),
    { at: 2600, op: 'sopen', sock: 2 },
    { at: 2650, op: 'msg', sock: 2, data: { t: 'welcome', v: 'world300', ly: 2, peers: [] } },
    { at: 2700, op: 'close', sock: 2, code: 4003 },
    ...ticks(2800, 6000, 300),
    { at: 6100, op: 'join', room: 'dungeon:m123', pose: pose(5, 5) },
    { at: 6110, op: 'sopen', sock: 4 },
    { at: 6120, op: 'msg', sock: 4, data: { t: 'welcome', v: 'world300', host: 'peer-aa-1', peers: [peer('peer-aa-1', 'Bo')] } },
    ...walk(6200, 300, 5),
    ...ticks(6600, 16000, 1000),
    { at: 16100, op: 'msg', sock: 4, data: { t: 'foes', id: 'peer-aa-1', data: { a: 1 } } },
    ...ticks(16200, 20000, 1000),
    { at: 20100, op: 'join', room: 'gate:12.3' },
    { at: 20200, op: 'close', sock: 5, code: 1006 },
    ...ticks(20300, 23000, 500),
    { at: 23100, op: 'sopen', sock: 6 },
    { at: 23200, op: 'close', sock: 6, code: 1008, reason: 'banned' },
    { at: 23300, op: 'join', room: CELL },
    { at: 23400, op: 'tick' },
  ],
}));

scenarios.push(await run({
  name: 'lone sleep: alone in a cell the pose waits; a fight move holds the rate up; a join wakes it; death and the hello after',
  steps: [
    { at: 0, op: 'join', room: CELL, pose: pose(0, 0) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, data: { t: 'welcome', v: 'world300', peers: [] } },
    ...walk(100, 500),
    { at: 700, op: 'pose', pose: pose(9, 9, { wd: 1 }) },
    ...walk(800, 300, 9),
    ...walk(6000, 200, 20),
    { at: 61_000, op: 'pose', pose: pose(40, 9) },
    { at: 61_050, op: 'msg', sock: 1, data: { t: 'join', id: 'peer-aa-1', name: 'Bo', pose: pose(41, 9) } },
    ...walk(61_100, 300, 40),
    { at: 62_000, op: 'death' },
    { at: 62_100, op: 'close', sock: 1, code: 1006 },
    ...ticks(62_200, 64_500, 300),
    { at: 64_600, op: 'sopen', sock: 2 },
  ],
}));

scenarios.push(await run({
  name: 'a crowd: the pose rate falls with the peers held',
  steps: [
    { at: 0, op: 'join', room: 'interior:m55.3', pose: pose(0, 0) },
    { at: 10, op: 'sopen', sock: 1 },
    { at: 20, op: 'msg', sock: 1, data: { t: 'welcome', v: 'world300', peers: Array.from({ length: 60 }, (_, i) => peer(`peer-c${String(i).padStart(3, '0')}`, `P${i}`, i, i)) } },
    ...walk(100, 2000),
  ],
}));

scenarios.push(await run({
  name: 'a shard that never opens, twice, falls back to the hub',
  config: { presence: false },
  steps: [
    { at: 0, op: 'join', room: 'chat:world.3' },
    { at: 10, op: 'close', sock: 1, code: 1006 },
    ...ticks(100, 2500, 300),
    { at: 2600, op: 'close', sock: 2, code: 1006 },
    { at: 2700, op: 'sopen', sock: 3 },
  ],
}));

scenarios.push(await run({
  name: 'a relay address that is not wss',
  config: { url: 'http://relay.example' },
  steps: [{ at: 0, op: 'join', room: CELL }, { at: 10, op: 'tick' }],
}));

writeFileSync(join(OUT, 'relay.json'), JSON.stringify({ wall: WALL, scenarios }, null, 0));

await import('./net.gs.mjs');
await import('./net.account.mjs');
await import('./net.rooms.mjs');
await import('./net.relay2.mjs');
await import('./net.relay3.mjs');
await import('./net.relay4.mjs');
await import('./net.account2.mjs');
await import('./net.gshosts.mjs');
await import('./net.sky.mjs');

console.info = realInfo; console.warn = realWarn; console.error = realError; Date.now = realNow;
