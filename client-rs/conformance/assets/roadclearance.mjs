// Road clearance as the JS reads it (src/world/road/roadClearance.js), over Basic Roads' own network and a layer past the
// Bay built from three crossings (arenaRoads.js joinLayer) and a hand-laid track: the layer itself, the path bytes on
// and past the table, the segment clip, the box and point tests, and the WoD site laws. Floats are hashed.
import { readFileSync } from 'node:fs';
import { fnv } from './_util.mjs';

const { waterOffPaths, MOD_ROADS } = await import('../../../src/world/roadsProducer.js');
const ar = await import('../../../src/world/arenaRoads.js');
const pd = await import('../../../src/world/road/pathData.js');
const rc = await import('../../../src/world/road/roadClearance.js');

/** Three crossings out of the Bay (north, east, west) and a track past it: the Rust test lays the same. */
export const JOINS = [
  { meet: [500, 3], gate: [497, -20] },
  { meet: [996, 250], gate: [1030, 263] },
  { meet: [2, 100], gate: [-25, 111] },
];
export const TRACKS = [
  [-40, 300, 0x88],
  [-40, 299, 0x88],
  [-40, 301, 0x88],
];
export function installLayer() {
  const layer = ar.joinLayer(JOINS);
  ar.mergeArenaRoads(layer, { roads: new Map(), tracks: new Map(TRACKS.map(([x, y, b]) => [ar.beyondKey(x, y), b])) });
  ar.setArenaRoads(layer);
  return layer;
}
export function modRoads() {
  const read = (u) => new Uint8Array(readFileSync(new URL(u)));
  return waterOffPaths({
    roads: read(MOD_ROADS.roads),
    tracks: read(MOD_ROADS.tracks),
    rivers: read(MOD_ROADS.rivers),
    streams: read(MOD_ROADS.streams),
  });
}
export const lcg = (s) => (Math.imul(s, 1664525) + 1013904223) >>> 0;
const sorted = (m) => [...m].sort((a, b) => a[0] - b[0]);

export default async function () {
  const layer = installLayer();
  const net = modRoads();
  const bytes = [];
  for (let y = -30; y < 530; y += 3) for (let x = -50; x < 1050; x += 3) bytes.push(pd.pathsDataPoint(net, x, y), pd.roadsDataPoint(net, x, y), pd.tablePathsDataPoint(net, x, y));
  for (const [x, y] of [[497, -20], [-40, 300], [1030, 263], [-25, 111], [500, 0], [999, 250]])
    bytes.push(pd.pathsDataPoint(net, x, y), pd.dataPoint(net, pd.PATH_RIVERS, x, y), ar.arenaJoinByte(x, y), ar.arenaRoadCorners('roads', x, y));
  let s = 5;
  const seg = [];
  for (let i = 0; i < 20000; i++) {
    const v = [];
    for (let k = 0; k < 8; k++) {
      s = lcg(s);
      v.push((s >>> 20) - 2048);
    }
    if (i % 5 === 0) v[2] = v[0];
    if (i % 7 === 0) v[3] = v[1];
    seg.push(rc.segmentHitsRect(v[0], v[1], v[2], v[3], Math.min(v[4], v[6]), Math.min(v[5], v[7]), Math.max(v[4], v[6]), Math.max(v[5], v[7])) ? 1 : 0);
  }
  // boxes about pixels on the Bay, on its edges and past it
  const boxes = [];
  const pixels = [];
  for (let i = 0; i < 400; i++) {
    s = lcg(s);
    pixels.push([(s >>> 8) % 1000, (s >>> 18) % 500]);
  }
  pixels.push([0, 0], [999, 499], [500, 0], [996, 250], [2, 100], [-40, 300], [1030, 263], [-25, 111], [1200, -300]);
  for (const [px, py] of pixels)
    for (let k = 0; k < 6; k++) {
      s = lcg(s);
      const x = ((s >>> 8) / 16777216) * 98304 - 32768;
      s = lcg(s);
      const z = ((s >>> 8) / 16777216) * 98304 - 32768;
      s = lcg(s);
      const w = ((s >>> 8) / 16777216) * (k === 5 ? 200000 : 6000);
      s = lcg(s);
      const c = ((s >>> 8) / 16777216) * 1200;
      boxes.push(rc.boxNearPath(net, px, py, x, z, x + w, z + w * 0.6, c) ? 1 : 0, rc.pointNearPath(net, px, py, x, z, c) ? 1 : 0);
    }
  const names = ['WOD_Rocks_01', 'WOD_Rocks_Cave_02', 'WOD_Mountain_03', 'WOD_Camp_04', 'wod_Rocks_01', 'WOD_Rocks_', 'WOD_Mountain', 'X_WOD_Rocks_1', 'WOD_Rocks_Caves', ''];
  const piece = names.map((n) => rc.wodPiecewise(n));
  const sites = [];
  for (let i = 0; i < 300; i++) {
    const objs = [];
    s = lcg(s);
    const n = s >>> 29;
    for (let k = 0; k < n; k++) {
      s = lcg(s);
      const ox = ((s >>> 8) / 16777216) * 80 - 20;
      s = lcg(s);
      objs.push({ pos: { x: ox, z: ((s >>> 8) / 16777216) * 80 - 40 } });
    }
    s = lcg(s);
    const rect = { x: (s >>> 8) % 128, y: (s >>> 16) % 128, width: 1 + (s >>> 24) % 6, height: 1 + (s >>> 28) };
    const [px, py] = pixels[i % pixels.length];
    const f = rc.wodSiteFootprint({ obj: objs }, rect);
    sites.push({
      objs: objs.map((o) => [o.pos.x, o.pos.z]),
      rect,
      px,
      py,
      foot: [f.xMin, f.xMax, f.yMin, f.yMax],
      clear: rc.wodSiteClear(net, px, py, i % 9 === 0 ? 'WOD_Rocks_01' : 'WOD_Camp_01', { obj: objs }, rect),
    });
  }
  return {
    layer: { roads: sorted(layer.roads), tracks: sorted(layer.tracks), join: sorted(layer.join) },
    consts: [rc.PATH_HALF_WIDTH, rc.UNITS_PER_METRE, rc.WOD_PIECE_ROAD_CLEAR].map(String),
    bytes: fnv(Uint8Array.from(bytes)),
    seg: fnv(Uint8Array.from(seg)),
    pixels,
    boxes: fnv(Uint8Array.from(boxes)),
    piece,
    sites,
  };
}
