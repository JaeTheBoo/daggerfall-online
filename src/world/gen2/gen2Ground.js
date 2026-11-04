// @ts-check
// WG2 THE SEAM: the published regions' ground, asked by the
// world's own readers before their own law - tamrielGround.js's byte and climate, landforms.js's shaper, terrainGen.js's
// water paint. Every thread installs the same bakes (the 'tamriel' message carries them to the workers), so a pixel
// built anywhere is one ground. With none installed every answer is undefined and the world is as it was.
import { decodeBake } from './bakeCodec.js';
import { regionSampler, kernelUnits } from './regionSampler.js';

/** The far views' height of each WOODS byte, metres over the sea: geology.js byteMetres, the table the seam blends a
 *  region's byte in on every thread (most never load the landforms that make it). Its rows are written by
 *  `node tools/wg2Bake.mjs --byte-law`, and wg2_seam.test.js holds them to byteMetres. byte -> metres. */
export const BYTE_METRES = Object.freeze([
  0, 0, 0, 13.69999904632568, 29.599999046325678, 45.49999904632568, 61.399999046325675, 77.29999904632567,
  93.19999904632567, 109.09999904632568, 124.99999904632567, 140.89999904632566, 156.79999904632567, 172.6999990463257, 188.59999904632565, 204.49999904632568,
  220.39999904632566, 236.2999990463257, 252.19999904632567, 268.0999990463257, 283.9999990463257, 299.89999904632566, 315.79999904632564, 331.6999990463257,
  347.59999904632565, 363.4999990463257, 379.3999990463257, 395.2999990463257, 411.1999990463256, 427.0999990463257, 442.9999990463257, 458.95972012189964,
  475.10633770207454, 491.4592149207335, 508.03398942219127, 524.8456539994506, 541.9085565942028, 559.2364002968268, 576.8422433463895, 594.738499130646,
  612.9369361860395, 631.4486781977014, 650.2842039994507, 669.4533475737946, 688.9652980519287, 708.8285997137364, 729.0511519877889, 749.6402094513456,
  770.6023818303544, 791.9436339994506, 813.669285981958, 835.784012949888, 858.2918452239405, 881.1961682735032, 904.4997227166518, 928.2046043201502,
  952.3122639994506, 976.8235078186926, 1001.7384969907043, 1027.0567478770017, 1052.777131987789, 1078.897875981958, 1105.4165616670891, 1132.3301259994505,
  1159.6348610839987, 1187.3264141743778, 1215.3997876729202, 1243.849339130646, 1272.6687812472642, 1301.8511818711709, 1331.3889639994504, 1361.2739057778763,
  1391.4971405009082, 1422.0491566116953, 1452.9197977020747, 1484.0982625125703, 1515.5731049323954, 1547.3322339994506, 1579.362913900325, 1611.6517639702963,
  1644.1847586933281, 1676.9472277020745, 1709.9238557778765, 1743.0986828507628, 1776.4551039994508, 1809.9758694513457, 1839.5555845825413, 1869.2632099178177,
  1899.0795611306457, 1928.9848090431826, 1958.958479626273, 1988.9794539994505, 2019.0259684309376, 2049.0756143376434, 2079.105338285165, 2109.091441987789,
  2139.0095823084885, 2168.8347712589257, 2198.541375999451, 2228.1031188391007, 2257.493077235602, 2286.6836837953692, 2315.646726273503, 2344.3533475737945,
  2372.7740457487216, 2400.8786739994507, 2428.6364406758357, 2456.015909276419, 2482.9849984484304, 2509.510981987789, 2527.568411374312, 2545.115348166083,
  2562.1171316050845, 2578.538456081987, 2594.3433711361486, 2609.495281455616, 2623.9569468771247, 2637.6904823860973, 2650.696301863227, 2663.516724398438,
  2676.3371469336494, 2689.1575694688613, 2701.9779920040723, 2714.798414539283, 2727.6188370744944, 2740.439259609706, 2753.2596821449174, 2766.080104680129,
  2775.50052721534, 2784.9209497505512, 2794.341372285762, 2803.7617948209736, 2813.182217356185, 2822.6026398913964, 2832.023062426607, 2841.443484961819,
  2850.86390749703, 2860.284330032241, 2869.7047525674525, 2879.1251751026634, 2888.5455976378753, 2897.9660201730867, 2907.3864427082976, 2916.806865243509,
  2926.22728777872, 2935.6477103139314, 2945.068132849143, 2954.488555384354, 2963.9089779195647, 2973.3294004547765, 2982.749822989988, 2992.170245525199,
  3001.5906680604103, 3011.011090595621, 3020.431513130833, 3029.8519356660445, 3039.2723582012554, 3048.692780736467, 3058.113203271678, 3067.5336258068887,
  3076.9540483421006, 3086.374470877312, 3095.7948934125225, 3105.2153159477343, 3114.6357384829457, 3124.0561610181567, 3133.4765835533676, 3142.897006088579,
  3152.317428623791, 3161.7378511590014, 3171.158273694213, 3180.5786962294246, 3189.9991187646356, 3199.419541299847, 3208.8399638350584, 3218.2603863702698,
  3227.6808089054803, 3237.101231440692, 3246.5216539759035, 3255.9420765111145, 3265.3624990463254, 3265.3624990463254, 3265.3624990463254, 3265.3624990463254,
  3265.3624990463254, 3265.3624990463254, 3265.3624990463254, 3265.3624990463254, 3265.3624990463254, 3265.3624990463254, 3265.3624990463254, 3269.1124990463254,
  3279.1124990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
  3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
  3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
  3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
  3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
  3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
  3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
  3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254, 3282.8624990463254,
]);
/** The lowest byte whose far height is nearest `metres`. The table never falls; the sea's bytes share one height.
 *  @param {number} metres */
export function byteNearest(metres) {
  let lo = 0, hi = 255;
  while (lo < hi) {
    const mid = (lo + hi) >> 1;
    if (BYTE_METRES[mid] < metres) lo = mid + 1;
    else hi = mid;
  }
  const over = BYTE_METRES[lo] >= metres;
  if (over && (lo === 0 || BYTE_METRES[lo] - metres < metres - BYTE_METRES[lo - 1])) return lo;
  let below = over ? lo - 1 : lo;
  while (below > 0 && BYTE_METRES[below - 1] === BYTE_METRES[below]) below--;
  return below;
}

/** @type {import('./regionSampler.js').RegionSampler[]} */
let _regions = [];
/** @type {Uint8Array[]} */
let _bytes = [];
let _stamp = '';
/** The side of the cells the installed regions are filed by, world pixels. */
const FILE_PX = 32;
/** The installed regions' indices, filed under every cell their rectangle reaches, each cell's in the order installed -
 *  so a hook walks only the regions near its point, and sums their shares in the same order as over them all. */
let _filed = new Map();
/** @type {readonly number[]} */
const NONE = Object.freeze([]);
const fileKey = (/** @type {number} */ cellX, /** @type {number} */ cellY) => (cellX + 4096) * 8192 + (cellY + 4096);
/** The installed regions whose rectangle may hold a world point. @param {number} x @param {number} y */
const near = (x, y) => _filed.get(fileKey(Math.floor(x / FILE_PX), Math.floor(y / FILE_PX))) ?? NONE;

/**
 * Install the published bakes on this thread. A bake made against another fit than the live one is refused (its
 * pixels would not be the world's) and told once. Answers the regions installed. Passing none clears them.
 * @param {Uint8Array[]} bakes @param {?{ ox: number, oy: number, ppu: number }} fit the live fit
 */
export function gen2Install(bakes, fit) {
  _regions = []; _bytes = []; _stamp = '';
  const townIds = new Set();
  for (const b of bakes ?? []) {
    try {
      const decoded = decodeBake(b), bakedFit = decoded.header.fit;
      if (!fit || bakedFit.ox !== fit.ox || bakedFit.oy !== fit.oy || bakedFit.ppu !== fit.ppu) {
        console.warn(`[wg2] ${decoded.header.id} was baked on another fit; the world's own ground stands there`);
        continue;
      }
      if (_regions.some((region) => overlaps(region.rect, decoded.header.rect) && !(region.tiling && region.tiling === decoded.header.tiling && overlaps(region.header.core, decoded.header.core) === false))) { console.warn(`[wg2] ${decoded.header.id} overlaps a region; left out`); continue; }   // tiles of one tiling overlap in their bands alone
      // two regions' towns under one map id would share every home key: the later region is left out
      const ids = (decoded.header.towns ?? []).map((town) => town.mapId);
      if (ids.some((id) => townIds.has(id))) { console.warn(`[wg2] ${decoded.header.id} holds a town whose map id another region's holds; left out`); continue; }
      ids.forEach((id) => townIds.add(id));
      _regions.push(regionSampler(decoded));
      _bytes.push(b);
    } catch (e) { console.warn('[wg2] a bake failed to read:', /** @type {Error} */ (e)?.message ?? e); }
  }
  _stamp = _regions.map((region) => `${region.id}:${region.print}`).join('+');
  _filed = new Map();
  _regions.forEach(({ rect }, i) => {
    for (let cellY = Math.floor(rect.y / FILE_PX); cellY <= Math.floor((rect.y + rect.h - 1) / FILE_PX); cellY++) for (let cellX = Math.floor(rect.x / FILE_PX); cellX <= Math.floor((rect.x + rect.w - 1) / FILE_PX); cellX++) {
      const k = fileKey(cellX, cellY), list = _filed.get(k);
      if (list) list.push(i); else _filed.set(k, [i]);
    }
  });
  return _regions;
}
const overlaps = (a, b) => a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
/** The installed regions. */
export const gen2Regions = () => _regions;

/** While set, gen2Climate answers nothing and the bytes are read without gen2Byte (tamrielGround.js): the ground's readers
 *  answer the world's own ground. */
let _beneath = false;
/** A read of the world's own ground under the regions, with no region's byte or climate in it. Such a read keeps its
 *  answers apart from the ground's own (gen2Hidden). @template T @param {() => T} read @returns {T} */
export function gen2Beneath(read) {
  const was = _beneath;
  _beneath = true;
  try {
    return read();
  } finally {
    _beneath = was;
  }
}
/** Is a read under the regions running? */
export const gen2Hidden = () => _beneath;
/** The installed bakes' bytes, to post to a worker (copies: a post must not detach this thread's). */
export const gen2Shipped = () => _bytes.map((b) => b.slice());
/** What the installed regions are, for a cache's key: '' for none. */
export const gen2Stamp = () => _stamp;

/** The region whose rectangle holds a world point and whose share there is the greatest, or null. @param {number} x @param {number} y */
export function gen2At(x, y) {
  let best = null, bestWeight = 0;
  for (const i of near(x, y)) { const region = _regions[i]; if (!region.owns(x, y)) continue; const w = region.weight(x, y); if (!best || w > bestWeight) { best = region; bestWeight = w; } }
  return best;
}
/** Does any region reach a world pixel (its square)? @param {number} px @param {number} py */
export const gen2Touches = (px, py) => gen2Reaches(px, py, 1, 1);
/** Does any region reach the box of world pixels [x, x + w) x [y, y + h)? @param {number} x @param {number} y @param {number} w @param {number} height */
export function gen2Reaches(x, y, w, height) {
  for (const region of _regions) if (overlaps(region.rect, { x, y, w, h: height })) return true;
  return false;
}
/** The world's own `law` with every region's value `of(r)` laid over it by its share - a lone region eased in across its
 *  band, tiles of one tiling crossfaded where they overlap (their shares sum to 1 there). undefined where none reaches. */
function blended(x, y, law, of) {
  let sum = 0, share = 0;
  for (const i of near(x, y)) {
    const region = _regions[i];
    if (!region.owns(x, y)) continue;
    const w = region.weight(x, y);
    if (w > 0) { sum += w * of(region); share += w; }
  }
  if (share <= 0) return undefined;
  return share >= 1 ? sum / share : law * (1 - share) + sum;
}

/** A pixel's WOODS byte: the regions' eased over the world's own (`law`) across their bands, by the shares at the byte's
 *  node (its south-east corner, where the kernel stands it) and in the far views' metres (BYTE_METRES), so the far ground
 *  eases in as the near ground does. undefined where no region holds a share of the node.
 *  @param {number} px @param {number} py @param {number} law */
export function gen2Byte(px, py, law) {
  if (!_regions.length) return undefined;
  const metres = blended(px + 1, py + 1, BYTE_METRES[law], (region) => BYTE_METRES[/** @type {number} */ (region.byteAt(px, py))]);
  return metres === undefined ? undefined : byteNearest(metres);
}
/** The regions' summed share of the ground at a world point. @param {number} x @param {number} y */
const shareAt = (x, y) => { let share = 0; for (const i of near(x, y)) if (_regions[i].owns(x, y)) share += _regions[i].weight(x, y); return share; };
/** The regions' summed share of the ground at a world point, 0 with none installed: how much of it is theirs. @param {number} x @param {number} y */
export const gen2Share = (x, y) => (_regions.length ? shareAt(x, y) : 0);
/** A pixel's climate where the regions hold at least half of it (the greatest share's); undefined else. @param {number} px @param {number} py */
export function gen2Climate(px, py) {
  if (!_regions.length || _beneath) return undefined;
  const region = gen2At(px + 0.5, py + 0.5);
  return region && shareAt(px + 0.5, py + 0.5) >= 0.5 ? region.climateAt(px, py) : undefined;
}
/** The kernel's height (its units) at a world point, eased from the world's own `law`; undefined outside every region.
 *  @param {number} x @param {number} y @param {number} law */
export function gen2Units(x, y, law) {
  if (!_regions.length) return undefined;
  return blended(x, y, law, (region) => kernelUnits(region.heightAt(x, y)));
}

/** How far a world point lies from a region's open water's edge, metres (under 0 in it), where the regions hold the
 *  whole ground; NaN elsewhere, undefined with none installed. @param {number} x @param {number} y */
export function gen2ShoreAt(x, y) {
  if (!_regions.length) return undefined;
  const region = gen2At(x, y);
  return region && region.weight(x, y) >= 0.5 && shareAt(x, y) >= 0.999 ? region.shoreDistance(x, y) : NaN;
}

/** Is a world point in a region's river or lake, where the regions hold the whole ground - the water the paint lays
 *  (paintGen2Waters) and a settlement keeps off (settlement/settlementStand.js pixelWaters). @param {number} x @param {number} y */
export function gen2WaterAt(x, y) {
  if (!_regions.length) return false;
  const region = gen2At(x, y);
  return !!region && region.weight(x, y) >= 0.5 && shareAt(x, y) >= 0.999 && !!region.waterAt(x, y);
}

/**
 * THE WATER'S CORNERS in a region (terrainGen.js, beside the Cyrodiil waters' paint): a pixel's 129 x 129 tile data
 * corners (x east, y north) that stand in a region's river channel or lake are water to the marching squares; a
 * location's rect and a road's tiles keep their ground. Answers how many.
 * @param {Uint8Array} tileData @param {number} px @param {number} py @param {?{ xMin: number, xMax: number, yMin: number, yMax: number }} rect
 * @param {number} tdDim @param {?Uint8Array} paths @param {number} water the tile data's water (terrainTiles.js WATER)
 */
export function paintGen2Waters(tileData, px, py, rect, tdDim, paths, water) {
  if (!_regions.length || !gen2Touches(px, py)) return 0;
  const span = tdDim - 1;
  let n = 0;
  for (let y = 0; y < tdDim; y++) for (let x = 0; x < tdDim; x++) {
    if (rect && x > rect.xMin && x < rect.xMax && y > rect.yMin && y < rect.yMax) continue;
    if (paths && pathAt(paths, x, y, span)) continue;
    if (!gen2WaterAt(px + x / span, py + 1 - y / span)) continue;   // the greatest share's water, where the regions hold the whole ground
    tileData[y * tdDim + x] = water; n++;
  }
  return n;
}
function pathAt(paths, x, y, span) {
  for (let pathY = y - 1; pathY <= y; pathY++) for (let pathX = x - 1; pathX <= x; pathX++) if (pathX >= 0 && pathY >= 0 && pathX < span && pathY < span && paths[pathY * span + pathX]) return true;
  return false;
}
