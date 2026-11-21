// More of the small files' rules against the Rust (crates/dfo-rulesj): src/world/capitalWalks.js,
// src/world/spawnGroundPlace.js over stub handles, src/world/dryGround.js over a stub WOODS, and src/scenes/caravanRoom.js
// parkedCaravanAt, caravanStandsAt, caravanTurnOf, caravanDescriptorAt and its access's canRestore.
import { carveCapitalWalks, capitalWalkShut } from '../../../src/world/capitalWalks.js';
import { CAPITALS } from '../../../src/world/tamrielCapitals.js';
import { createSpawnGroundPlace } from '../../../src/world/spawnGroundPlace.js';
import { pathFreePixel } from '../../../src/world/spawnedDungeons.js';
import { createDryGround } from '../../../src/world/dryGround.js';
import { parkedCaravanAt, caravanStandsAt, caravanTurnOf, caravanDescriptorAt, createCaravanAccess } from '../../../src/scenes/caravanRoom.js';
import { rulesjCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesjCases();
const rng = mulberry32(191);
const ri = (n) => Math.floor(rng() * n);
const pick = (a) => a[ri(a.length)];
const fnv = (a) => { let h = 0x811c9dc5; for (const v of a) { h ^= v & 0xff; h = Math.imul(h, 0x01000193) >>> 0; } return h; };

// ── capitalWalks ──
add('capitalShut', [], CAPITALS.map((c) => [c.key, c.anchor, capitalWalkShut(c)]));
for (let k = 0; k < 14; k++) {
  const W = 64 * (4 + ri(3)), H = 64 * (3 + ri(3)), seed = ri(1e9);
  const r = mulberry32(seed), grid = Uint8Array.from({ length: W * H }, () => (r() < 0.8 ? 1 + Math.floor(r() * 255) : 0));
  const nav = { width: W, height: H, grid, inBounds: (x, y) => x >= 0 && y >= 0 && x < W && y < H };
  const capK = pick([3, 3, 3, 0, 1, null]);
  const s = pick([undefined, 0, 1, 2]);
  const h = pick([undefined, 8, 6, 12]);
  const loc = capK == null ? {} : { capital: { k: capK, ...(s === undefined ? {} : { s }) }, ...(h === undefined ? {} : { exterior: { exteriorData: { height: h } } }) };
  const n = carveCapitalWalks(nav, loc);
  add('carveCapitalWalks', [W, H, seed, capK, s ?? null, h ?? null], [n, fnv(grid)]);
}

// ── spawnGroundPlace over stub handles ──
const hsh = (x, y, s) => ((Math.imul(x | 0, 2654435761) ^ Math.imul(y | 0, 40503) ^ Math.imul(s, 97)) >>> 0) % 100;
for (const online of [true, false]) for (const etherSea of [true, false]) for (const roadsIn of [true, false]) for (const withPlace of [true, false]) {
  const asked = [];
  const g = createSpawnGroundPlace({
    maps: { getClimateIndex: (x, y) => (hsh(x, y, 1) < 10 ? 223 : 230) },
    online, etherSea,
    plateauDry: (x, y) => hsh(x, y, 2) >= 10,
    terrainGen: { roads: () => (roadsIn ? { tag: 1 } : null) },
    cloneAt: (x, y) => { asked.push(['clone', x, y]); return { at: [x, y] }; },
    spawnGone: (x, y) => hsh(x, y, 3) < 15,
    zoneMask: () => null,
    ...(withPlace ? { placeAt: (x, y) => hsh(x, y, 4) < 20 } : {}),
  });
  const px = [];
  for (let k = 0; k < 40; k++) px.push([ri(2600) - 300, ri(1600) - 300]);
  px.push([1950, 70], [2040, 30]);
  const out = px.map(([x, y]) => [g.spawnAt(x, y)?.at ?? null, g.spawnAt(x, y, { clocks: false })?.at ?? null, g.groundLocationAt(x, y, null)?.at ?? null, g.groundLocationAt(x, y, { s: 1 })]);
  // the host's own path answer on the stub network, so the Rust host hands back the same
  const free = px.map(([x, y]) => (roadsIn ? pathFreePixel({ tag: 1 }, x, y) : null));
  add('spawnGround', [online, etherSea, roadsIn, withPlace, px, free], out);
}

// ── dryGround over a stub WOODS ──
{
  const byte = (x, y, s) => ((Math.imul(x, 73856093) ^ Math.imul(y, 19349663) ^ s) >>> 0) % 256;
  const woods = {
    getHeightMapValuesRange1Dim(x0, y0, dim) { const d = new Uint8Array(dim * dim); for (let y = 0; y < dim; y++) for (let x = 0; x < dim; x++) d[x + y * dim] = (x0 + x + y0 + y) % 3 ? byte(x0 + x, y0 + y, 1) % 4 : byte(x0 + x, y0 + y, 1) >> 2; return d; },
    getLargeHeightMapValuesRange(x0, y0, dim) { const side = dim * 3, d = new Uint8Array(side * side); for (let i = 0; i < d.length; i++) d[i] = byte(x0 * 31 + i, y0, 7) % 16; return d; },
  };
  const dry = createDryGround(woods, 3);
  const qs = [];
  for (let k = 0; k < 60; k++) qs.push([ri(6) + 100, ri(4) + 200, rng() * 1.2 - 0.1, rng() * 1.2 - 0.1]);
  add('dryGround', [qs], qs.map(([px, py, fx, fz]) => dry(px, py, fx, fz)));
}

// ── caravanRoom's scene rules ──
for (const st of [null, { Mode: 2, WorldX: 10, WorldZ: -5 }, { Mode: 2, WorldX: 10, WorldZ: 5, HeadingX: 1, HeadingZ: 0 }, { Mode: 2, WorldX: 1, WorldZ: 2, HeadingX: 0, HeadingZ: 0 }, { Mode: 1, WorldX: 1, WorldZ: 2 }, { Mode: 2, WorldX: NaN, WorldZ: 2 }, { Mode: 2, WorldX: 3, WorldZ: 4, HeadingX: -0.3, HeadingZ: -0.9 }])
  add('parkedCaravanAt', [st], parkedCaravanAt(st));
for (let k = 0; k < 30; k++) {
  const room = rng() < 0.1 ? null : { origin: [rng() * 200, 0, rng() * 200], turn: rng() * 360 - 180 };
  const at = rng() < 0.1 ? null : [rng() * 200, rng() * 200, pick([null, NaN, rng() * 360, room ? room.turn + rng() * 30 - 15 : 0])];
  add('caravanStandsAt', [room, at], caravanStandsAt(room, at));
}
for (let k = 0; k < 12; k++) {
  const a = rng() * Math.PI * 2, ax = [rng() - 0.5, rng() - 0.5, rng() - 0.5], l = Math.hypot(...ax), s = Math.sin(a / 2);
  const q = [ax[0] / l * s, ax[1] / l * s, ax[2] / l * s, Math.cos(a / 2)];
  add('caravanTurnOf', [q], caravanTurnOf(q));
  const at = { position: [rng() * 50, rng() * 3, rng() * 50], rotation: q, step: [rng() * 50, 0, rng() * 50], yaw: k % 4 === 3 ? 'x' : rng() * 360 };
  const toNative = (p) => [p[0] * 39.0625 + 1000, p[1] * 39.0625, -p[2] * 39.0625 + 2000];
  add('caravanDescriptorAt', [at], caravanDescriptorAt(at, toNative));
}
for (let k = 0; k < 16; k++) {
  const saved = k % 5 === 4 ? { v: 1 } : { v: 2, kind: 'caravan', origin: [100, 0, 100], turn: 30, step: [90, 0, 90], yaw: 210 };
  const available = k % 3 !== 2, owns = k % 4 !== 3;
  const at = pick([undefined, null, [100, 100, 31], [100, 100, 80], [400, 100, null], [101, 99]]);
  const acc = createCaravanAccess({ available: () => available, ownsCaravan: () => owns, parkedAt: () => at });
  add('canRestore', [saved, available, owns, at === undefined ? '#undefined' : at], acc.canRestore(saved));
}
console.log(`dfo-rulesj j_more: ${write('j_more.json')} cases`);
