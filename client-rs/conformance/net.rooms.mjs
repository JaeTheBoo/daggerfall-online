// What a room's key says, recorded off the real JS predicates the sessions read (wire.js, hubShards.js,
// privateInterior.js, siegeRef.js, gateLaw.js, roomLease.js, seatLive.js) over keys of every kind, past the Bay's
// cells and near-misses included. Writes fixtures/net/rooms.json. Imported by net.fixture.mjs.
import { writeFileSync, mkdirSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net');
mkdirSync(OUT, { recursive: true });

const wire = await import('../../src/net/wire.js');
const shards = await import('../../src/net/hubShards.js');
const { privateInteriorOf } = await import('../../src/net/privateInterior.js');
const { isBattleRoom } = await import('../../src/net/siege/siegeRef.js');
const { isGateRoom } = await import('../../src/net/gate/gateLaw.js');
const { leaseRoom } = await import('../../src/net/roomLease.js');
const { seatStreams } = await import('../../src/net/seatLive.js');

const PREDICATES = {
  isCellRoom: wire.isCellRoom, isWorldRoom: wire.isWorldRoom, isChatRoom: wire.isChatRoom, isRegionRoom: wire.isRegionRoom,
  isSocialRoom: wire.isSocialRoom, isBattleRoom, nativePoseRoom: wire.nativePoseRoom, isLayered: wire.isLayered,
  groundRoom: wire.groundRoom, streamsFoes: wire.streamsFoes, lootRoom: wire.lootRoom, leaseRoom, isGateRoom,
  isChannelShard: shards.isChannelShard, seatStreams,
};

const OWNER = 'a'.repeat(32), CHAR = 'b'.repeat(16), INST = '.i0123456789abcdef.89abcdef';
const keys = [
  '', 'world:100,-3', 'world:-5,999', 'world:-999,-999', 'world:1000,2', 'world:1,2,3', 'World:1,2', 'world:01,2', 'world: 1,2',
  'dungeon:m123', 'dungeon:m0', 'dungeon:m123.m', 'dungeon:m123.s.c2', 'dungeon:m123.c1000', `dungeon:m77${INST}`, 'dungeon:m12345678901',
  'interior:m55.3', 'interior:m55.0', `interior:m55.3${INST}`, 'interior:m55',
  'chat:world', 'chat:world.0', 'chat:world.3', 'chat:world.15', 'chat:world.16', 'chat:world.03',
  'chat:region.0', 'chat:region.5', 'chat:region.61', 'chat:region.62', 'chat:region.70', 'chat:region.71', 'chat:region.62.2', 'chat:region.62.4', 'chat:region.5.1',
  'chat:lang.en', 'chat:lang.ko', 'chat:lang.xx', 'chat:guild.abc', 'chat:party.abc',
  'siege:0:0', 'siege:12:345', 'siege:01:1', 'royal:7:2', 'royal:7:1234567',
  `owned:${OWNER}.${CHAR}:55.3`, `owned:${OWNER}.${CHAR}:55.0`, `owned:${OWNER}.${CHAR}:4294967296.1`, `owned:${OWNER}.${CHAR}:boat.42`, `owned:${OWNER}.${CHAR}:boat.0`,
  `caravan:${'c'.repeat(24)}`, `caravan:${'c'.repeat(23)}`,
  'gate:0', 'gate:20251', 'gate:20251.1', 'gate:20251.15', 'gate:20251.16', 'gate:20251#2', 'gate:20251.3#7',
  'hub', 'lobby', 'duel:1', 'world:\u0663,\u0664', 'chat:world.\u0663', 'siege:\u0661:0',
];
const answers = keys.map((key) => ({
  key,
  is: Object.fromEntries(Object.entries(PREDICATES).map(([n, f]) => [n, !!f(key)])),
  busOf: shards.busOf(key) ?? null,
  channelOf: shards.channelOf(key),
  privateInterior: !!privateInteriorOf(key),
}));
const urls = ['wss://relay.example', 'wss://relay.example/', 'ws://localhost:8787', 'ws://127.0.0.1:8787', 'ws://relay.example', 'https://relay.example', 'nonsense', '', 'wss://h:\u0663'];
const relayUrls = urls.map((url) => ({ url, out: wire.relayUrl(url) ?? null }));
writeFileSync(join(OUT, 'rooms.json'), JSON.stringify({ answers, relayUrls }));
