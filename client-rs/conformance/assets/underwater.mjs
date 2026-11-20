// The seafloor's decorations and the underwater look (dfo_terrain::underwater::{decorations, look}):
// underwaterDecorations.js's pools, stream, passes, spacing, placement over a made-up heightmap and floor, the trim
// and the edge flood; underwaterLook.js's refraction and uniforms. Procedural. Matched by
// crates/dfo-terrain/tests/underwater.rs.
import './_worldpins.mjs';
import * as D from '../../../src/world/underwater/underwaterDecorations.js';
import * as L from '../../../src/world/underwater/underwaterLook.js';
import { DW_OCEAN_LOCAL_Y } from '../../../src/world/deepWater/deepWatersPixel.js';
import { fnv } from './_util.mjs';
import { f64s } from './_mesh.mjs';

const f32 = Math.fround;
// Made-up ground and floor, written the same in the Rust test.
export function mapData() {
  const samples = new Float32Array(129 * 129);
  for (let b = 0; b < 129; b++) for (let a = 0; a < 129; a++) samples[b * 129 + a] = (a * 3 + b * 5) % 17 < 13 ? 0 : 1;
  return { samples };
}
export function floor() {
  const vertexLocalY = new Float32Array(65 * 65);
  for (let i = 0; i < 65; i++) for (let j = 0; j < 65; j++) vertexLocalY[i * 65 + j] = DW_OCEAN_LOCAL_Y - 6 - ((i * 3 + j * 5) % 40) * 0.6;
  const floorQuadWater = new Uint8Array(64 * 64);
  for (let i = 0; i < 64; i++) for (let j = 0; j < 64; j++) floorQuadWater[i * 64 + j] = (i + j) % 7 !== 0 ? 1 : 0;
  return { vertexLocalY, floorQuadWater };
}
export const visualHeight = (r) => ((r.archive * 7 + r.record * 3) % 11 === 0 ? 0 : r.record % 13 === 0 ? 30 : 0.5 + ((r.archive + r.record) % 5) * 0.4);
export const PIXELS = [[0, 0], [10, 20], [-3, 7], [500, 400], [1000, 1500]];
export const CLIMATES = [223, 229, 228, 231, 230, 224, 0];
export const FREQS = [0, 0.3, 1, 2.6];
export const CAPS = [2304, 50];
const SEEDS = [0, 1, -1, 123456789, -987654321];
const placed = (ps) => (ps ? [ps.length, f64s(ps.flatMap((p) => [p.archive, p.record, ...p.local]))] : null);

export default async function () {
  const md = mapData(), fl = floor();
  const pools = [D.WATER_BIOME.OpenOcean, D.WATER_BIOME.Tropical, D.WATER_BIOME.Temperate, D.WATER_BIOME.Swamp, D.WATER_BIOME.Cold, D.WATER_BIOME.Desert, 0, 0x3f]
    .map((b) => { const p = D.poolForBiome(b); return [p.length, f64s(p.flatMap((r) => [r.archive, r.record]))]; });
  const streams = SEEDS.map((s) => {
    const r = D.seededUnityRandom(s);
    const out = [];
    for (let i = 0; i < 20; i++) out.push(r.value(), r.range(0, 3), r.range(5, 5), r.range(-4, 900));
    return f64s(out);
  });
  const rolls = FREQS.concat([-1, 5.999]).map((f) => {
    const r = D.seededUnityRandom(77);
    return Array.from({ length: 8 }, () => D.rollDecorationPasses(f, r));
  });
  const passes = [0, 1, 2, 3, 7, 20].map((p) => CLIMATES.map((c) => D.decorationPassesForBiome(p, c)));
  const grid = new Map();
  const spacing = [[1, 0, 1], [3, 0, 4], [6.1, 0, 1], [-2, 0, -2], [4.99, 0, 4.99], [10, 0, 10], [14.9, 0, 10]].map((p) => D.canPlaceDecoration(p, grid));
  const R = (archive, record) => ({ archive, record });
  const recs = [R(106, 2), R(106, 7), R(106, 0), R(211, 9), R(305, 1), R(502, 31)];
  const authored = [
    recs.map((r) => D.authoredVisualHeight(r, { scaledSize: () => null })),
    recs.map((r) => D.authoredVisualHeight(r, { scaledSize: (q) => ({ w: 1, h: q.record * 0.3 }), replacementSize: (q) => ({ w: 1, h: q.archive / 100 }) })),
    recs.map((r) => D.authoredVisualHeight(r, { scaledSize: () => ({ w: 1, h: 2.2 }), replacementSize: () => null })),
  ];
  const place = [];
  for (const [x, y] of PIXELS) for (const c of CLIMATES) for (const f of FREQS)
    place.push(placed(D.placeTileDecorations({ mapPixelX: x, mapPixelY: y, mapData: md, floor: fl, climateIndex: c, frequency: f, cap: 2304, visualHeight })));
  place.push(placed(D.placeTileDecorations({ mapPixelX: 10, mapPixelY: 20, mapData: md, floor: fl, climateIndex: 223, frequency: 2.6, cap: 50, visualHeight })));
  place.push(placed(D.placeTileDecorations({ mapPixelX: 10, mapPixelY: 20, mapData: md, floor: null, climateIndex: 223, frequency: 2.6, cap: 50, visualHeight })));
  const trims = [0, 3, 10].map((cap) => {
    const ps = Array.from({ length: 10 }, (_, i) => ({ archive: i, record: 0, local: [i, 0, 0] }));
    D.trimDecorationPositions(ps, cap, D.seededUnityRandom(5));
    return ps.map((p) => p.archive);
  });
  const caps = [-5, 0, 0.9, 1, 63.7, 2304, 5000, NaN, 4294967297].map((v) => [D.decorationCap(v), D.populateRadius(v)]);
  const floods = [[6, 5], [1, 1], [4, 1], [1, 4]].map(([w, h]) => {
    const data = new Uint8Array(w * h * 4);
    for (let i = 0; i < w * h; i++) {
      const k = (i * 37) % 11;
      data.set(k < 3 ? [0, 0, 0, 255] : k < 5 ? [200, 10, 10, 8] : k < 7 ? [12, 12, 13, 255] : [90, 120, 40, 255], i * 4);
    }
    const changed = D.clearEdgeBlackPixels({ width: w, height: h, data });
    return [changed, fnv(data)];
  });
  const suns = [[0, 1, 0], [0.6, 0.8, 0], [0.3, 0.1, -0.948683], [0, -0.2, 0.979796], [0, 0, 1], [1e-7, 1, 0]];
  const look = [];
  for (const toSun of suns) for (const depth of [-1, 0, 3, 40, 90]) for (const [daylight, sunScale] of [[1, 1], [0.3, 0.5], [0, 1], [1.5, -2]])
    look.push(L.underwaterLookUniforms({ depth, daylight, toSun, sunColor: [1, 0.9, 0.8], sunScale }));
  look.push(L.underwaterLookUniforms({ depth: 5, daylight: 0.7, toSun: suns[1], sunColor: [0.5], sunScale: 1 }));
  return {
    biomes: Array.from({ length: 240 }, (_, i) => D.climateToBiome(i)).join(','),
    pools,
    streams,
    rolls,
    passes,
    spacing,
    authored: f64s(authored.flat()),
    clearance: recs.map((r) => [D.seafloorClearance(r), D.framesPerSecondOf(r.archive), D.usesArchiveAnimation(r)]),
    seeds: PIXELS.map(([x, y]) => D.tileDecorationSeed(x, y)),
    place,
    trims,
    caps,
    floods,
    refracted: f64s(suns.flatMap((s) => L.refractedSun(s) ?? [9, 9, 9])),
    look: f64s(look.flatMap((u) => [...u.keep, ...u.body, ...u.sunW, ...u.shaft])),
  };
}
