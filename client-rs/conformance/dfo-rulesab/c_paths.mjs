// pathFreePixel (src/world/spawnedDungeons.js) against crates/dfo-rulesab spawn_ground: a made-up Bay network (the
// four arrays) and a made-up road layer past the Bay. The first case lists the bytes set, the Rust builds the same.
import * as S from '../../../src/world/spawnedDungeons.js';
import { setArenaRoads, beyondKey } from '../../../src/world/arenaRoads.js';
import { cases } from './cases.mjs';

const { add, write } = cases();
const W = 1000, H = 500;
const net = { roads: new Uint8Array(W * H), tracks: new Uint8Array(W * H), rivers: new Uint8Array(W * H), streams: new Uint8Array(W * H) };
// [array, x, y, byte]: one of each kind on the Bay, and the layer's roads and tracks past it (and one on the Bay)
const bay = [['roads', 10, 10, 0x11], ['tracks', 11, 10, 0x44], ['rivers', 12, 10, 0x01], ['streams', 13, 10, 0x80], ['roads', 999, 499, 0x02]];
const past = [['roads', -5, 10, 0x11], ['tracks', 1005, 10, 0x40], ['roads', 14, 10, 0x08], ['tracks', 500, -3, 0x04]];
for (const [k, x, y, b] of bay) net[k][x + y * W] = b;
const layer = { roads: new Map(), tracks: new Map(), join: new Map() };
for (const [k, x, y, b] of past) layer[k].set(beyondKey(x, y), b);
setArenaRoads(layer);
add('network', [bay, past], null);
const pts = [...bay, ...past].map(([, x, y]) => [x, y]);
for (const [x, y] of [...pts, ...pts.map(([x, y]) => [x + 1, y + 1]), [0, 0], [-1, 0], [1000, 499], [999, 500], [-300, -50], [1200, 600]])
  add('pathFree', [x, y], S.pathFreePixel(net, x, y));
console.log(`dfo-rulesab c_paths: ${write('c_paths.json')} cases`);
