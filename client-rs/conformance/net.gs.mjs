// The game server's session, recorded off the real JS: createGsShadowHost (src/scenes/gsShadowHost.js) on a real
// PlayerMotor over a fake socket and clock. Each step records what the page sent, what it asked of the motor (a fix's
// spawn) and the host's state; each motor update also records what the motor said after it (place, jump, step clock),
// which the Rust session is handed as its own motor's report. Writes fixtures/net/gs.json. Imported by net.fixture.mjs.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

const { PlayerMotor } = await import('../../src/player/motor.js');
const { colliderOfPlace } = await import('../../game-server/src/places.js');
const { createGsShadowHost, unmodelled, worldMetres } = await import('../../src/scenes/gsShadowHost.js');
const gsWire = await import('../../src/net/gsWire.js');

const STATS = { speed: 50, running: 30, swimming: 30 };
const IDLE = { forward: 0, strafe: 0 };
const WALK = { forward: 1, strafe: 0 };
const JUMP = { forward: 1, strafe: 0, jump: true };
const floor = (room) => colliderOfPlace({ v: 1, room, buckets: [{ key: 'floor', tris: [-600, 0, -600, 600, 0, -600, 600, 0, 600, -600, 0, -600, 600, 0, 600, -600, 0, 600] }] });
const toWorld = (p) => [p[0] * 40 + 4000, p[1], p[2] * 40 - 200];
const flush = () => new Promise((r) => setImmediate(r));

function recordedRand(seed) {
  let s = seed >>> 0 || 1;
  const drawn = [];
  return { rand: () => { s ^= s << 13; s >>>= 0; s ^= s >>> 17; s ^= s << 5; s >>>= 0; const v = s / 2 ** 32; drawn.push(v); return v; }, drawn };
}

async function run({ name, room, cells = false, mints, cool = 0, steps }) {
  let clock = 0;
  const out = [];
  const sockets = [];
  class FakeSocket {
    constructor(url) { this.id = sockets.length + 1; sockets.push(this); out.push({ op: 'open', sock: this.id, url }); }
    send(text) { out.push({ op: 'send', sock: this.id, text }); }
    close(code, reason) { out.push({ op: 'close', sock: this.id, code, reason }); }
  }
  const motor = new PlayerMotor(floor(room ?? 'dungeon:m123'), STATS);
  motor.spawn(0, 0, 0);
  let mi = 0;
  const mintToken = Object.assign(async (r) => {
    const m = mints[Math.min(mi++, mints.length - 1)];
    mintToken.lastWhy = m.tok ? null : m.why;
    out.push({ op: 'mint', room: r, tok: m.tok, why: m.tok ? null : m.why });
    if (m.throws) throw new Error('down');
    return m.tok;
  }, { lastWhy: null, coolMs: () => cool, opened: (r, tok) => out.push({ op: 'opened', room: r, tok }) });
  const session = { room, id: 'peer-me-1', gsPass: null, mintToken, askGsPass: () => { out.push({ op: 'askGsPass' }); return true; } };
  const modes = cells ? { mode: 'exterior' } : { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [], applyRemote: () => {} } } };
  const { rand, drawn } = recordedRand(11);
  const host = createGsShadowHost(motor, () => session, modes, { url: 'ws://gs.example:8790', WebSocketImpl: FakeSocket, now: () => clock, log: () => {}, rand }, cells ? toWorld : null);
  const spawned = [];
  const ownSpawn = motor.spawn;   // the host's wrapper (a placement anchors)
  motor.spawn = (...p) => { spawned.push(p); return ownSpawn(...p); };
  const records = [];
  for (const step of steps) {
    clock = step.at;
    out.length = 0; spawned.length = 0;
    let after = null;
    switch (step.op) {
      case 'update': {
        const input = step.input ?? IDLE;
        motor.update(step.dt ?? 1 / 60, input, step.yaw ?? 0, step.pitch ?? 0);
        const pos = [...motor.pos];
        after = { pos, jumped: !!motor.jumped, acc: motor._acc ?? 0, water: motor.waterSurfaceY ?? null, unmodelled: unmodelled(motor, STATS), world: cells ? worldMetres(toWorld(pos)) : null };
        break;
      }
      case 'place': motor.spawn(...step.p); break;
      case 'sopen': sockets[(step.sock === 'last' ? sockets.length : step.sock) - 1].onopen(); break;
      case 'msg': sockets[(step.sock === 'last' ? sockets.length : step.sock) - 1].onmessage({ data: JSON.stringify(step.data) }); break;
      case 'close': sockets[(step.sock === 'last' ? sockets.length : step.sock) - 1].onclose({ code: step.code, reason: step.reason ?? '' }); break;
      case 'room': session.room = step.room; break;
      case 'id': session.id = step.id; session.gsPass = step.pass ? { room: session.room, pass: step.pass } : null; break;
      default: throw new Error(`gs fixture: unknown step ${step.op}`);
    }
    if (step.sock === 'last') step.sock = sockets.length;
    await flush(); await flush();
    records.push({ step, after, out: [...out], spawned: [...spawned], state: { room: host.room, open: host.open, enforce: host.enforce, fixN: host.fixN } });
  }
  return { name, room, cells, cool, mints, stats: STATS, rands: drawn, records };
}

/** Motor updates at 60 Hz from `from` for `ms`, the clock stepping `step` a frame. */
function updates(from, ms, input = WALK, step = 16) {
  const l = [];
  for (let t = 0; t <= ms; t += step) l.push({ at: from + t, op: 'update', input, yaw: 0.25, pitch: -0.1 });
  return l;
}

const scenarios = [];
scenarios.push(await run({
  name: 'a dungeon: hello, batches every 50 ms, a jump, a fix obeyed, a placement, a burst at one instant, a drop and its retry, no walls',
  room: 'dungeon:m123',
  mints: [{ tok: 'tok-g1' }, { tok: 'tok-g2' }],
  steps: [
    { at: 0, op: 'update', input: IDLE },
    { at: 5, op: 'sopen', sock: 1 },
    { at: 10, op: 'msg', sock: 1, data: { t: 'welcome', stats: STATS, enforce: true, foes: false } },
    ...updates(20, 300),
    { at: 330, op: 'update', input: JUMP },
    ...updates(346, 200),
    { at: 560, op: 'msg', sock: 1, data: { t: 'fix', n: 1, p: [5, 0, 5], why: 'wall' } },
    ...updates(570, 100),
    { at: 700, op: 'place', p: [1, 0, 1] },
    ...updates(710, 100),
    ...Array.from({ length: 70 }, () => ({ at: 900, op: 'update', input: WALK })),
    { at: 950, op: 'msg', sock: 1, data: { t: 'stats', stats: { speed: 60, running: 30, swimming: 30 } } },
    { at: 960, op: 'msg', sock: 1, data: { t: 'foes', data: {} } },
    { at: 1000, op: 'close', sock: 1, code: 1006 },
    ...updates(1100, 3200, IDLE, 400),
    { at: 4400, op: 'sopen', sock: 2 },
    { at: 4410, op: 'msg', sock: 2, data: { t: 'welcome', stats: STATS } },
    ...updates(4420, 100),
    { at: 4600, op: 'close', sock: 2, code: 4004 },
    ...updates(4700, 4000, IDLE, 1000),
  ],
}));

scenarios.push(await run({
  name: 'a mint that fails waits out the retry and the minter, a room change, the id renewed, an old page',
  room: 'interior:m55.3',
  cool: 5000,
  mints: [{ tok: null, why: 'offline' }, { tok: 'tok-g3' }, { tok: 'tok-g4' }],
  steps: [
    { at: 0, op: 'update', input: IDLE },
    ...updates(100, 9000, IDLE, 500),
    { at: 9200, op: 'sopen', sock: 1 },
    { at: 9210, op: 'msg', sock: 1, data: { t: 'welcome', stats: STATS, id: null } },
    { at: 9300, op: 'id', id: 'peer-me-2', pass: 'pass.sig' },
    ...updates(9310, 200),
    { at: 9600, op: 'msg', sock: 1, data: { t: 'id', ok: 1 } },
    { at: 9700, op: 'room', room: 'dungeon:m777' },
    ...updates(9710, 100),
    { at: 9900, op: 'sopen', sock: 2 },
    { at: 9910, op: 'close', sock: 2, code: 4005 },
    ...updates(10000, 4000, IDLE, 1000),
    { at: 14100, op: 'room', room: 'chat:world' },
    ...updates(14200, 100),
  ],
}));

scenarios.push(await run({
  name: 'a cell: joined with the world frame, its reach shut (4003) for the page, then not asked again',
  room: 'world:100,-3',
  cells: true,
  mints: [{ tok: 'tok-g5' }],
  steps: [
    { at: 0, op: 'update', input: IDLE },
    { at: 5, op: 'sopen', sock: 1 },
    { at: 10, op: 'msg', sock: 1, data: { t: 'welcome', stats: STATS } },
    ...updates(20, 200),
    { at: 300, op: 'close', sock: 1, code: 4003 },
    ...updates(400, 4000, IDLE, 1000),
    { at: 4500, op: 'room', room: 'world:101,-3' },
    ...updates(4600, 100),
  ],
}));

writeFileSync(join(OUT, 'gs.json'), JSON.stringify({ constants: { SEND_MS: 50, RETRY_MS: 3000, IN_FRAMES_MAX: gsWire.IN_FRAMES_MAX }, scenarios }));
