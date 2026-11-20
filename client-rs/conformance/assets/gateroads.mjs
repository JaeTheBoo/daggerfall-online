// A town's gate roads as the JS lays them (src/world/road/gateRoads.js): synthetic pixels with a painter's roads, a
// walled town (its houses, flats, streets, gates), a pond and tiles of water, laid with and without the arms taken up,
// and a yard. The inputs ship in the fixture (synthetic, no game bytes) and the outputs are hashed.
import { fnv } from './_util.mjs';
import { lcg } from './roadclearance.mjs';

const gr = await import('../../../src/world/road/gateRoads.js');
const D = 128;
const b64 = (a) => Buffer.from(a).toString('base64');

function pixel(seed) {
  const tilemap = new Uint8Array(D * D),
    paths = new Uint8Array(D * D),
    tileData = new Uint8Array(129 * 129).fill(2),
    blocked = new Uint8Array(D * D),
    inside = new Uint8Array(D * D),
    ground = new Uint8Array(D * D);
  const at = (x, y) => x + y * D;
  let s = seed;
  // the painter's roads: an east-west road and a north-south one through the town, a diagonal track
  for (let x = 0; x < D; x++) {
    tilemap[at(x, 20)] = 46;
    paths[at(x, 20)] = 1;
  }
  for (let y = 0; y < D; y++) {
    tilemap[at(64 + (seed & 1), y)] = y % 9 === 0 ? 47 : 46;
    paths[at(64 + (seed & 1), y)] = 1;
  }
  for (let k = 0; k < 30; k++) {
    tilemap[at(100 + (k >> 1), 100 + k - (k >> 1))] = 11 | ((k & 3) << 6);
    paths[at(100 + (k >> 1), 100 + k - (k >> 1))] = 1;
  }
  // a pond on the corner kinds and tiles of water by record
  for (let y = 25; y < 33; y++) for (let x = 10; x < 22; x++) tileData[x + y * 129] = 0;
  for (let y = 30; y < 34; y++) for (let x = 90; x < 96; x++) tilemap[at(x, y)] = 0xff;
  // the wall, its inside and the town's ground
  for (let y = 36; y < 93; y++)
    for (let x = 36; x < 93; x++) {
      ground[at(x, y)] = 1;
      if (x >= 40 && x <= 88 && y >= 40 && y <= 88) {
        if (x === 40 || x === 88 || y === 40 || y === 88) blocked[at(x, y)] = 1;
        else inside[at(x, y)] = 1;
      }
    }
  // streets inside, not the painter's
  for (let x = 41; x < 88; x++) tilemap[at(x, 70)] = 46;
  for (let y = 41; y < 88; y++) tilemap[at(50, y)] = 55;
  // houses (hard) and flats (soft), in and out of the wall
  for (let k = 0; k < 40; k++) {
    s = lcg(s);
    const x0 = (s >>> 8) % 120,
      y0 = (s >>> 16) % 120,
      w = 2 + ((s >>> 24) & 3),
      h = 2 + ((s >>> 28) & 3);
    for (let y = y0; y < y0 + h; y++) for (let x = x0; x < x0 + w; x++) if (!blocked[at(x, y)]) blocked[at(x, y)] = k % 3 ? 1 : 2;
  }
  // the gate openings in the wall
  const gates = [
    { x: 64.5, y: 40.5, ox: 0, oy: -1, half: 2 },
    { x: 88.5, y: 60.5, ox: 1, oy: 0, half: 3 },
    { x: 70.5, y: 88.5, ox: 0, oy: 2 },
    { x: 40.5, y: 75.5, ox: -1, oy: 0.2, half: 1 },
    { x: 40.5, y: 40.5, ox: -0.7, oy: -0.7, half: 2 },
    { x: 5.5, y: 5.5, ox: 0, oy: 0 },
  ];
  for (const g of gates)
    for (let t = -1; t <= 1; t++) {
      const x = Math.floor(g.x - g.oy * t),
        y = Math.floor(g.y + g.ox * t);
      if (x >= 0 && y >= 0 && x < D && y < D && blocked[at(x, y)] === 1 && (x === 40 || x === 88 || y === 40 || y === 88))
        blocked[at(x, y)] = 0;
    }
  return { tilemap, paths, tileData, blocked, inside, ground, gates };
}

export default async function () {
  const cases = [];
  for (const seed of [3, 8]) {
    const p = pixel(seed);
    const town = { gates: p.gates, blocked: p.blocked, inside: p.inside };
    const run = (withArms) => {
      const tm = Uint8Array.from(p.tilemap),
        pa = Uint8Array.from(p.paths);
      const laid = gr.layGateRoads(tm, pa, p.tileData, withArms ? town : { gates: p.gates, blocked: p.blocked }, withArms ? p.ground : null);
      return { laid, tilemap: fnv(tm), paths: fnv(pa) };
    };
    const yard = gr.yardRoads(p.tilemap, p.paths, p.tileData, { yard: { gates: p.gates.slice(0, 3), blocked: p.blocked } });
    const tm = Uint8Array.from(p.tilemap),
      pa = Uint8Array.from(p.paths);
    const cut = gr.takeUpArms(tm, pa, p.inside, p.ground);
    const way = gr.gateWay(64 + 20 * D, (i) => (p.blocked[i] === 1 ? Infinity : p.blocked[i] === 2 ? 6 : 1), (i) => i === 70 + 50 * D);
    cases.push({
      seed,
      input: Object.fromEntries(['tilemap', 'paths', 'tileData', 'blocked', 'inside', 'ground'].map((k) => [k, b64(p[k])])),
      gates: p.gates,
      arms: run(true),
      plain: run(false),
      yard: yard && fnv(yard),
      cut: fnv(cut),
      cutTiles: fnv(tm),
      way,
    });
  }
  return cases;
}
