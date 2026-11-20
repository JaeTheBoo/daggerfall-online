// The water a map pixel draws, as the JS builds it: generatePixelTerrain's bed (world/water/waterBed.js: the carved
// ground, the sheet's depths, the halo across a near grid's seams) and the sheet's own quads
// (render/waterSurface.js buildWaterIndices), for the terrain part's pixels inside the Bay and past each side of it, at
// stride 1 and 4. Also the corner tables, the frame's water uniforms, and the underwater state and fog laws
// (world/deepWater/deepWaterSwim.js, deepWaterLook.js) over a sweep of inputs.
import { WoodsFile } from '../../../src/formats/woodsFile.js';
import { generatePixelTerrain } from '../../../src/world/terrain/terrainGen.js';
import { bedNearEdge } from '../../../src/world/water/waterBed.js';
import { WATER_MASK_TABLE, WATER_DRAW_MASK_TABLE } from '../../../src/world/water/waterCorners.js';
import { buildWaterIndices, waterUniforms } from '../../../src/render/waterSurface.js';
import {
  DeepWaterSwimState,
  headUnderwater,
  headClearOfSurface,
  swimCheckY,
  worldYToBlockWaterLevel,
  forgedSwimWaterLineY,
  surfaceAscentCeiling,
  presentationWaterLineForFog,
} from '../../../src/world/deepWater/deepWaterSwim.js';
import {
  underwaterVisionDistance,
  underwaterFogDensityMax,
  daylightFactor,
  underwaterFogColor,
} from '../../../src/world/deepWater/deepWaterLook.js';
import { MapsFile } from '../../../src/formats/mapsFile.js';
import { DFPalette } from '../../../src/formats/dfPalette.js';
import { preloadTamrielTrace } from '../../../src/ui/tamrielTrace.js';
import { fitBayToPicture, setTamrielTrace } from '../../../src/world/tamriel/tamrielLand.js';
import { setTamrielFit } from '../../../src/world/tamriel/tamrielFrame.js';
import { isWaterPixel } from '../../../src/ui/overworldModel.js';
import { groundWoods, dropGroundCache } from '../../../src/world/tamriel/tamrielGround.js';
import { fnv, readArena2 } from './_util.mjs';
import { PIXELS } from './terrain.mjs';

/** Coasts past the Bay on the continent's ground (groundWoods, fitted as world.mjs fits it), and the west seam. */
export const PAST_BAY = [
  [1335, -412],
  [1344, -418],
  [-1, 250],
];

function pixelWater(woods, px, py, stride) {
  const t = generatePixelTerrain({ woods, px, py, stride, tilemap: new Uint8Array(128 * 128), climateType: 300, bed: true });
  const idx = buildWaterIndices(t.tilemapBytes, stride);
  const b = t.bed;
  return {
    px,
    py,
    stride,
    indices: idx ? { count: idx.length, hash: fnv(idx) } : null,
    halo: stride === 1 && bedNearEdge(t.tilemapBytes),
    bed: b ? { carve: fnv(b.depths), sheetDepths: fnv(b.sheetDepths), positions: fnv(b.positions), normals: fnv(b.normals) } : null,
  };
}

export default async function (arena2) {
  const bytes = (n) => readArena2(arena2, n);
  const woods = new WoodsFile();
  if (!woods.load(bytes('WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const pixels = [];
  for (const [px, py] of PIXELS) for (const stride of [1, 4]) pixels.push(pixelWater(woods, px, py, stride));
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), woods.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  setTamrielFit({ ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu });
  const past = [];
  try {
    const ground = groundWoods(woods);
    for (const [px, py] of PAST_BAY) for (const stride of [1, 4]) past.push(pixelWater(ground, px, py, stride));
  } finally {
    setTamrielTrace(null);
    setTamrielFit(null);
    dropGroundCache();
  }
  // the underwater laws' numbers hashed as f64 bits (a JSON number may not parse back to the same bits); the Rust side
  // makes the same inputs by the same arithmetic
  const ys = [];
  for (let i = -40; i <= 40; i++) ys.push(i * 0.137);
  const swim = {
    flags: ys.map((c) => [headUnderwater(c, 0.3), headClearOfSurface(c, 0.3)]),
    levels: ys.map((c) => worldYToBlockWaterLevel(c)),
    lines: fnv(Float64Array.from(ys.flatMap((c) => [swimCheckY(c), forgedSwimWaterLineY(0.3, false, c), forgedSwimWaterLineY(0.3, true, c), presentationWaterLineForFog(0.3, c), surfaceAscentCeiling(c)]))),
  };
  // a dive and a climb out: the state machine's answers frame by frame
  const st = new DeepWaterSwimState();
  const steps = [];
  for (let i = 0; i < 60; i++) {
    const centre = Math.abs(i - 30) * 0.15 - 3; // from 1.5 down to -3, then back up
    const r = st.step({
      now: i * 0.1,
      oceanY: 0,
      centreY: centre,
      cameraY: centre + 0.7,
      descend: i > 10 && i < 25,
      ascend: i > 35,
      onShore: i > 55,
      grounded: i > 50,
      usableColumnHere: i < 50,
    });
    steps.push([r.inWater, r.swimming, r.headSubmerged, r.underwater, r.onShore]);
  }
  const vs = [0, 0.1, 0.25, 0.5, 0.75, 0.9, 1];
  const look = fnv(Float64Array.from(vs.flatMap((v) => [
    underwaterVisionDistance(v),
    underwaterFogDensityMax(v, 1 - v),
    daylightFactor({ night: false, daylightScale: v, weatherScale: 0.9 }),
    ...underwaterFogColor(v),
  ])));
  const uniforms = [null, [0, 0], [0.01, 0.02], [-0.03, 0.004], [0.2, -0.1]].map((wind) => {
    const u = waterUniforms({ seconds: 12.5, wind, rain: 0.4 });
    return { wind, windDir: u.windDir, windStrength: u.windStrength };
  });
  return {
    tables: { law: fnv(Uint8Array.from(WATER_MASK_TABLE)), drawn: fnv(Uint8Array.from(WATER_DRAW_MASK_TABLE)) },
    pixels,
    past,
    swim,
    steps,
    look,
    uniforms,
  };
}
