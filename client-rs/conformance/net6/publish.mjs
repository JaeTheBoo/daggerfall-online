// dfo-net world_publish: scenes/world.js `worldPublish` (the room's memory out, from its host). It lives inside
// world.js's boot closure, so its body is read from the source and run over a fake session; a change to the JS changes
// the fixture. Each step sets the session (host, status, room, welcomes, whether its send goes) and publishes a memory
// at a time, forced or not; the answer and what was sent are kept. Writes publish/steps.json, read by
// crates/dfo-net/tests/net6_publish.rs.
import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

export default async function publish(dir) {
  const src = readFileSync(new URL('../../../src/scenes/world.js', import.meta.url), 'utf8');
  const m = src.match(/const worldPublish = \(now, force = false\) => \{[\s\S]*?\n  \};/);
  if (!m) throw new Error('world.js: worldPublish not found');
  const { WORLD_PUBLISH_MS, WORLD_REPUBLISH_MS } = await import('../../../src/net/online.js');
  const { isWorldRoom } = await import('../../../src/net/wire.js');
  const make = new Function('online', 'modes', 'isWorldRoom', 'WORLD_PUBLISH_MS', 'WORLD_REPUBLISH_MS', 'console',
    `let _worldPublishedAt = -Infinity; let _worldSaid = null, _worldSaidAt = -Infinity, _worldSaidKey = null; ${m[0]} return worldPublish;`);
  const sent = [];
  const online = { host: 'me', id: 'me', status: 'open', room: 'dungeon:m7', welcomes: 1, goes: true,
    isHost() { return this.host === this.id; }, sendWorld(data, { final = false } = {}) { sent.push({ data, final }); return this.goes; } };
  let shared = { world: { loot: [{ k: 'find:3', taken: 1 }] } };
  const modes = { placeSharedWorld: () => shared };
  const worldPublish = make(online, modes, isWorldRoom, WORLD_PUBLISH_MS, WORLD_REPUBLISH_MS, { warn() {} });
  const steps = [];
  const go = (now, force = false, set = {}) => {
    Object.assign(online, set);
    if ('shared' in set) shared = set.shared;
    sent.length = 0;
    const ok = worldPublish(now, force);
    const { shared: _s, ...rest } = set;
    steps.push({ now, force, set: rest, shared, ok, sent: [...sent] });
  };
  go(0);
  go(1000);   // inside WORLD_PUBLISH_MS
  go(16_000);   // the same memory: the room holds it
  go(17_000, true);   // a farewell goes whatever
  go(40_000, false, { shared: { world: { loot: [{ k: 'find:3', taken: 2 }] } } });
  go(60_000, false, { welcomes: 2 });   // a new welcome: said again
  go(80_000, false, { host: 'bo' });   // not the host
  go(100_000, false, { host: 'me', status: 'connecting' });
  go(120_000, false, { status: 'open', room: 'cell:3,4' });   // not a world room
  go(140_000, false, { room: 'dungeon:m7', shared: null });   // no place stands
  go(160_000, false, { shared: { world: { doors: [1] } }, goes: false });   // a send that did not go is not remembered
  go(176_000, false, { goes: true });
  go(176_000 + WORLD_REPUBLISH_MS, false);   // the same memory past WORLD_REPUBLISH_MS
  writeFileSync(join(dir, 'steps.json'), JSON.stringify({ steps }));
}
