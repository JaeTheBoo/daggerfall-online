// The perennial snowline as the JS sets it (src/world/peaks/snowcap.js), on the real land: the continent's trace and
// fit laid as the game lays them (the seafloor part's way), the line read at map corners inside and past the Bay with
// a stub climate (`stubClimate`, the Rust test's same). What the line reads of the land past the Bay (the land layer's
// row, the zone, Red Mountain's lift) is written for each pixel, so the Rust test hands the same in; the lines and the
// laws over heights, faces and days are hashed.
import './_worldpins.mjs';
import { fnv, readArena2 } from './_util.mjs';

const sc = await import('../../../src/world/peaks/snowcap.js');
const { WoodsFile } = await import('../../../src/formats/woodsFile.js');
const { MapsFile } = await import('../../../src/formats/mapsFile.js');
const { DFPalette } = await import('../../../src/formats/dfPalette.js');
const { preloadTamrielTrace } = await import('../../../src/ui/tamrielTrace.js');
const { fitBayToPicture, setTamrielTrace } = await import('../../../src/world/tamriel/tamrielLand.js');
const { setTamrielFit, pictureToBay } = await import('../../../src/world/tamriel/tamrielFrame.js');
const { isWaterPixel } = await import('../../../src/ui/overworldModel.js');
const { tamrielBiomeAt, heartsAnchor, RED_MOUNTAIN } = await import('../../../src/world/tamriel/tamrielBiomes.js');
const { redMountainLiftAt } = await import('../../../src/world/tamriel/redMountain.js');
const { landLayer } = await import('../../../src/world/land/landLayer.js');
const { bayEdgeDistance, SEAM_PX } = await import('../../../src/world/tamriel/tamrielGround.js');
const f64 = (v) => fnv(Float64Array.from(v));
/** A double's bits as hex: the Rust test's JSON reader can part from V8 by an ulp on a decimal. */
const bits = (v) => {
  const d = new DataView(new ArrayBuffer(8));
  d.setFloat64(0, v);
  return d.getBigUint64(0).toString(16).padStart(16, '0');
};

export const stubClimate = (px, py) => 223 + (((px * 7 + py * 3) & 15) % 10);
/** The corners read: a coarse grid over the continent's frame, and the Bay's own rows. */
export function corners() {
  const out = [];
  for (let y = -1500; y <= 1500; y += 89) for (let x = -1500; x <= 2500; x += 97) out.push([x, y]);
  for (let y = 0; y < 500; y += 37) for (let x = 0; x < 1000; x += 71) out.push([x, y]);
  return out;
}

export default async function (arena2) {
  const bytes = (n) => readArena2(arena2, n);
  const woods = new WoodsFile();
  if (!woods.load(bytes('WOODS.WLD'))) throw new Error('WOODS.WLD did not load');
  const pal = new DFPalette();
  pal.load(bytes('ART_PAL.COL'), 'ART_PAL.COL');
  const trace = await preloadTamrielTrace({ fetchBytes: async (n) => bytes(n), palette: pal, indexedDBRef: null });
  const maps = new MapsFile();
  maps.load(bytes('MAPS.BSA'), bytes('CLIMATE.PAK'), bytes('POLITIC.PAK'));
  const fitAt = fitBayToPicture({ bayLand: (x, y) => !isWaterPixel(maps.getClimateIndex(x, y), woods.getHeightMapValue(x, y)), trace });
  setTamrielTrace(trace);
  setTamrielFit({ ox: fitAt.ox * fitAt.ppu, oy: fitAt.oy * fitAt.ppu, ppu: fitAt.ppu });
  try {
    const land = {};
    // Red Mountain's cone: a patch of corners about its summit
    const list = corners();
    const red = pictureToBay(...heartsAnchor('Morrowind', RED_MOUNTAIN)).map(Math.round);
    for (let dy = -12; dy <= 12; dy += 3) for (let dx = -12; dx <= 12; dx += 3) list.push([red[0] + dx, red[1] + dy]);
    const lines = [],
      ash = [];
    for (const [cx, cy] of list) {
      for (const [x, y] of [
        [cx - 1, cy - 1],
        [cx, cy - 1],
        [cx - 1, cy],
        [cx, cy],
      ]) {
        if (bayEdgeDistance(x, y) <= SEAM_PX || land[`${x},${y}`]) continue;
        const z = tamrielBiomeAt(x, y);
        land[`${x},${y}`] = { row: landLayer().climateAt(x, y) ?? null, zone: z ? [z.key, z.climate] : null, lift: bits(redMountainLiftAt(x, y)) };
      }
      lines.push(sc.capLineAt(cx, cy, stubClimate), sc.capLineOfPixel(cx, cy, stubClimate));
      ash.push(sc.ashShareAt(cx, cy));
    }
    const laws = [],
      packs = [],
      white = [];
    for (let i = 0; i < 40; i++) {
      const line = i % 7 === 0 ? sc.CAP_NONE : 600 + i * 61.3,
        h = 300 + i * 97.1,
        ny = (i % 11) / 10,
        day = i * 9.25;
      laws.push(sc.capCover(h, line), sc.faceRock(h, ny, line), sc.capShare(h, ny, line), sc.winterness(day), sc.seasonalLine(line, day));
      const p = [line - 100 + i, line + i * 3, line + 400];
      sc.mergeCapLine(p, line - 50);
      sc.bareLine(p, (i % 5) / 4, sc.CAP_NONE);
      packs.push(...p, ...sc.capSnowline(line));
      const c = new Uint8Array([i * 6, 255 - i * 5, 128]);
      sc.whiten(c, 0, (i % 9) / 8);
      white.push(...c);
    }
    return { red, land, count: lines.length, lines: f64(lines), ash: f64(ash), laws: f64(laws), packs: f64(packs), white: fnv(Uint8Array.from(white)) };
  } finally {
    setTamrielTrace(null);
    setTamrielFit(null);
  }
}
