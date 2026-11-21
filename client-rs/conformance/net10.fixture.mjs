// The game server's frames as the world frame's hosts read them (WorldSource::gs_rows, crates/dfo-net intent.rs),
// recorded off the real JS. Writes fixtures/net10/gs.json: createGsShadowHost (src/scenes/gsShadowHost.js) over a fake
// socket, its six feature hosts swapped for recorders (net10/gs_hook.mjs): each frame in, and which hosts it reached.
// Held by crates/dfo-net tests/net10_seams.rs.
import { register } from 'node:module';
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

register('./net10/gs_hook.mjs', import.meta.url);

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net10');
mkdirSync(OUT, { recursive: true });
const flush = () => new Promise((r) => setImmediate(r));
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// ---------------------------------------------------------------- the game server's frames

const { PlayerMotor } = await import('../../src/player/motor.js');
const { colliderOfPlace } = await import('../../game-server/src/places.js');
const { createGsShadowHost } = await import('../../src/scenes/gsShadowHost.js');

async function gsRun() {
  const calls = globalThis.__gsCalls;
  let clock = 0;
  const sockets = [];
  class FakeSocket {
    constructor() { sockets.push(this); }
    send() {}
    close() {}
  }
  const floor = (room) => colliderOfPlace({ v: 1, room, buckets: [{ key: 'floor', tris: [-600, 0, -600, 600, 0, -600, 600, 0, 600, -600, 0, -600, 600, 0, 600, -600, 0, 600] }] });
  const motor = new PlayerMotor(floor('dungeon:m123'), { speed: 50, running: 30, swimming: 30 });
  motor.spawn(0, 0, 0);
  const mintToken = Object.assign(async () => 'tok-1', { lastWhy: null, coolMs: () => 0, opened: () => {} });
  const session = { room: 'dungeon:m123', id: 'peer-me-1', gsPass: null, mintToken, askGsPass: () => true };
  const modes = { mode: 'dungeon', dungeonCtx: { actions: { collectSaveData: () => [], applyRemote: () => {} } } };
  createGsShadowHost(motor, () => session, modes, { url: 'ws://127.0.0.1:8790', WebSocketImpl: FakeSocket, now: () => clock, log: () => {}, rand: () => 0.5 }, null);
  const update = async () => { motor.update(1 / 60, { forward: 0, strafe: 0 }, 0, 0); await flush(); await flush(); };
  const records = [];
  const msg = async (sock, data) => {
    calls.length = 0;
    sockets[sock - 1].onmessage({ data: JSON.stringify(data) });
    await flush();
    records.push({ room: session.room, sock, data, calls: calls.filter(([, m]) => m !== 'pump').map((c) => [...c]) });
  };
  await update();
  sockets[0].onopen();
  const FRAMES = [
    { t: 'welcome', foes: true, loot: 'k1', lb: 1, vt: 1, enforce: false, stats: { speed: 50, running: 30, swimming: 30 } },
    { t: 'foes', data: { f: [] } },
    { t: 'stood', k: 3, f: [] },
    { t: 'loot', k: 'k1', l: [] },
    { t: 'blow', f: 2, d: 4 },
    { t: 'maul', f: 2, d: 1 },
    { t: 'harm', d: 3, f: 2 },
    { t: 'vit', h: 40, hm: 50 },
    { t: 'gain', h: 3 },
    { t: 'fx', r: [] },
    { t: 'spell', ok: 1 },
    { t: 'calm', f: 2 },
    { t: 'worn', w: [] },
    { t: 'kit', k: [] },
    { t: 'fu' },
    { t: 'flag', why: 'speed', metres: 3, at: [1, 2, 3] },
    { t: 'stats', stats: { speed: 60, running: 30, swimming: 30 } },
    { t: 'id', ok: 1 },
    { t: 'fix', n: 1, p: [5, 0, 5] },
    { t: 'zzz' },
  ];
  for (const f of FRAMES) { clock += 10; await msg(1, f); }
  // the room moves on: a frame the old socket still delivers is an old scene's
  session.room = 'dungeon:m777';
  clock += 100;
  await update();
  await msg(1, { t: 'vit', h: 1, hm: 50 });
  sockets[1].onopen();
  await msg(2, { t: 'welcome', foes: false, stats: { speed: 50, running: 30, swimming: 30 } });
  await msg(2, { t: 'vit', h: 2, hm: 50 });
  return records;
}
const gs = await gsRun();
writeFileSync(join(OUT, 'gs.json'), JSON.stringify(gs));
console.log(`net10: ${gs.length} gs frames`);
