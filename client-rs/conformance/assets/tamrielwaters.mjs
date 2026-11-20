// The rivers and lakes past the Bay (dfo_terrain::tamriel_waters) against src/world/tamriel/tamrielWaters.js: the law
// compiled over the real trace at the world host's fit (world.mjs sets them up the same way and bakes the continent the
// Rust reads), then every query at made points. Hashes and numbers only. Matched by crates/dfo-terrain/tests/tamrielwaters.rs.
import './_worldpins.mjs';
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { MapsFile } from '../../../src/formats/mapsFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { preloadTamrielTrace } from '../../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit, pictureToBay } from '../../../src/world/tamriel/tamrielFrame.js';
import { isWaterPixel } from '../../../src/ui/overworldModel.js';
import { fnv, readArena2 } from './_util.mjs';

const f64h = (a) => fnv(new Uint8Array(Float64Array.from(a).buffer));
const f32h = (a) => fnv(new Uint8Array(Float32Array.from(a).buffer));

export default async function (arena2) {
  const W = await import('../../../src/world/tamriel/tamrielWaters.js');
  const bytes = (n) => readArena2(arena2, n);
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const bay = new WoodsFile();
  bay.load(bytes('WOODS.WLD'));
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), bay.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  const fit = { ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu };
  setTamrielFit(fit);
  const law = W.tamrielWaters();
  const rivers = law.rivers.map((r) => ({ key: r.key, n: r.n, pts: f64h(r.pts), width: f32h(r.width), level: f32h(r.level) }));
  const lakes = law.lakes.map((l) => ({ key: l.key, ring: f64h(l.ring), level: l.level, shore: l.shore, box: l.box }));
  // made points over Cyrodiil's picture box, a few near every lake and on every river's line
  const pts = [];
  for (let py = 84; py <= 160; py += 1.9) for (let px = 165; px <= 216; px += 1.7) pts.push(pictureToBay(px, py));
  for (const l of law.lakes) for (let i = 0; i < 24; i++) pts.push([l.at[0] + (i % 5) * 1.3 - 2.6, l.at[1] + Math.floor(i / 5) * 1.1 - 2.2]);
  for (const r of law.rivers) for (let i = 0; i < r.n; i += 37) pts.push([r.pts[2 * i] + 0.004 * (i % 7), r.pts[2 * i + 1] - 0.003 * (i % 5)]);
  const water = pts.map(([x, y]) => W.waterAt(x, y));
  const near = pts.map(([x, y]) => W.riverAt(x, y));
  const runs = [];
  for (let i = 0; i + 1 < pts.length; i += 13) runs.push([...pts[i], ...pts[(i * 7 + 5) % pts.length]]);
  const crossings = runs.map(([ax, ay, bx, by]) => W.riverCrossings(ax, ay, bx, by));
  const keys = [...law.pixels.keys()].sort((a, b) => a - b);
  const pixelKeys = keys.filter((_, i) => i % 41 === 0).map((k) => [Math.floor(k / 65536), k - Math.floor(k / 65536) * 65536]);
  const riverPixels = pixelKeys.map(([x, y]) => W.riverPixel(x, y));
  const [bx0, by0] = pictureToBay(165, 84).map(Math.floor), [bx1, by1] = pictureToBay(216, 160).map(Math.ceil);
  const rr = W.riverRaster(bx0, by0, bx1 - bx0, by1 - by0);
  const raster = { x0: bx0, y0: by0, w: bx1 - bx0, h: by1 - by0, dir: fnv(rr.dir), width: fnv(new Uint8Array(rr.width.buffer)) };
  raster.lake0 = fnv(W.lakeRaster(bx0, by0, raster.w, raster.h));
  raster.lake2 = fnv(W.lakeRaster(bx0, by0, raster.w, raster.h, 2));
  const boxes = runs.slice(0, 40).map(([ax, ay, bx, by]) => [Math.min(ax, bx), Math.min(ay, by), Math.min(ax, bx) + 6, Math.min(ay, by) + 5]);
  const within = boxes.map((b) => W.watersIn(...b));
  // the carve and the paint on a pixel of every 12th river pixel and every lake's centre pixel
  const span = 128;
  const carvePixels = [...pixelKeys.filter((_, i) => i % 3 === 0), ...law.lakes.map((l) => l.at.map(Math.floor))];
  const carves = carvePixels.map(([px, py]) => {
    const s = W.tamrielWatersShaper(px, py, span);
    if (!s) return null;
    const out = [];
    for (let j = 0; j <= span; j += 8) for (let i = 0; i <= span; i += 8) {
      const gx = px * span + i, gy = (500 - py) * span + j;
      out.push(s.carve(gx, gy, 300 + (i % 17) * 3, 40 + (j % 11) * 5));
    }
    const tile = new Uint8Array(129 * 129).fill(3);
    const n = W.paintTamrielWaters(tile, px, py);
    const tile2 = new Uint8Array(129 * 129).fill(3), paths = new Uint8Array(128 * 128);
    for (let k = 0; k < paths.length; k += 9) paths[k] = 1;
    const n2 = W.paintTamrielWaters(tile2, px, py, { xMin: 20, xMax: 60, yMin: 30, yMax: 90 }, 129, paths);
    return { carve: f64h(out), paint: [n, fnv(tile), n2, fnv(tile2)] };
  });
  setTamrielTrace(null);
  setTamrielFit(null);
  return { fit, rivers, lakes, pts, water, near, runs, crossings, pixelKeys, riverPixels, raster, boxes, within, carvePixels, carves };
}
