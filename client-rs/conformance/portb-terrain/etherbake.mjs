// src/world/etherWatersBake.js over the Eltheric's own ground: the planes, floods and queries about a few isles, the
// places' rects and the rect each isle's place blends.
import { write, fnv } from './common.mjs';
import { EtherWatersBake, etherPlaceRects, etherRectAt, waterFrameOf, ETHER_FRAME } from '../../../src/world/etherWatersBake.js';
import { etherWoods, isleOfCell } from '../../../src/world/ethericSea.js';
import { WoodsFile } from '../../../src/formats/woodsFile.js';

const stub = new WoodsFile();
stub.getHeightMapValue = () => 0;
stub.getLargeMapData = () => [0, 1, 2, 3, 4].map(() => [0, 0, 0, 0, 0]);
const woods = etherWoods(stub);

// made templates: towns and ruins by their own rects, no basis
const towns = [{ r: [40, 80, 44, 84] }, { r: [50, 70, 50, 70] }, { r: [20, 100, 30, 90] }];
const havens = [{ r: [56, 72, 56, 72] }];
const ruins = [{ r: [60, 68, 60, 68] }, { r: [10, 30, 10, 30] }];
const rectOf = (t) => ({ xMin: t.r[0], xMax: t.r[1], yMin: t.r[2], yMax: t.r[3] });
const rects = etherPlaceRects({ towns, havens, ruins }, rectOf);
const rectAt = etherRectAt(rects);

// the first isles of each kind along a few rows
const isles = [];
const kinds = new Map();
for (let cy = 20; cy < 400 && isles.length < 6; cy += 7)
  for (let cx = 300; cx < 800 && isles.length < 6; cx += 3) {
    const isle = isleOfCell(cx, cy);
    if (!isle || (kinds.get(isle.kind) ?? 0) >= 2) continue;
    kinds.set(isle.kind, (kinds.get(isle.kind) ?? 0) + 1);
    isles.push(isle);
  }
const veil = isleOfCell(Math.floor((8128 - 16 - 64) / 10) - 4, Math.floor(Math.floor((-2688 + 7680) / 10) / 2));
isles.push(veil);

const plain = new EtherWatersBake({ woods, rects: null });
const placed = new EtherWatersBake({ woods, rects });
const out = [];
for (const isle of isles) {
  const { px, py } = isle;
  const rect = rectAt(px, py);
  const q = [];
  for (const bake of [plain, placed]) {
    bake.prepare(px, py);
    const row = [];
    for (const [dx, dy] of [[0, 0], [1, 0], [-1, 1], [2, -2]]) {
      const x = px + dx, y = py + dy;
      row.push([
        fnv(bake._plane('dist', x, y)), fnv(bake._plane('edge', x, y)), fnv(bake.fineBits(x, y)), fnv(bake.seaBits(x, y)),
        bake.sampleDistanceMeters(x, y, 0.3, 0.7), bake.sampleEdgeDistanceMeters(x, y, 0.81, 0.12),
        bake.isWaterAt(x, y, 0.5, 0.5), bake.isCarvedWater(x, y, 0.21, 0.66), bake.mapPixelHasFineWaterCells(x, y),
        bake.mapPixelHasWaterCells(x, y), bake.mapPixelHasLandCells(x, y), bake.mapPixelOrCardinalNeighborHasWaterCells(x, y),
        bake.holdsSea(x, y),
      ]);
    }
    const rows = bake.exportPlanes(px, py).map((r) => [r.i, r.fine ? fnv(r.fine) : null, r.dist ? fnv(r.dist) : null, r.sea ? fnv(r.sea) : null, r.cls]);
    q.push({ row, rows });
  }
  out.push({ cx: isle.cx, cy: isle.cy, px, py, kind: isle.kind, rect, q });
}
write('etherbake', {
  rects: { towns: rects.towns, havens: rects.havens, ruins: rects.ruins, bases: rects.bases.length },
  isles: out,
  frames: [[100, -5000, true], [100, -5000, false], [10, 10, true]].map(([x, y, e]) => waterFrameOf(x, y, e) === ETHER_FRAME),
});
