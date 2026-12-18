// @ts-check
// The whole of Tamriel on the lore land's grid (tamrielFrame.js: map squares, 12.66 km each): the provinces' rings,
// the mountains, the rivers, the seas and the cities. The rings are baked from the lore land (loreRingsData.js, by
// tools/loreTamriel/bakeLoreRings.mjs), built with the help of Transbot9's All Tamriel Heightmap; they stand in for
// the trace before it loads and draw the intro's continent. A border is the run of NAMED vertices two rings share, so
// an edge in one ring is coast, in two a border, in three a mistake (`classifyEdges`). The Bay's rectangle is
// WOODS.WLD's: the rings run through it so they close, and the ink clips at its edge. x east, y south.

import { LORE_RINGS } from './loreRingsData.js';
import { segmentDistance } from '../segment.js'; // a point's distance to a segment - ONE home, a module that imports nothing (the terrain worker reads this one)

/** @typedef {{ x: number, y: number }} Pt */

/** The vertex table: the corners the rings run through. `c` the mainland's coast in order, an island's its own
 *  name's, `j` where three pieces meet inland, `b` a border's bends. */
export const V = LORE_RINGS.vertices;

/** The mainland's outer coast, closed (the first vertex is not repeated). */
export const COAST = LORE_RINGS.coast;

/** The island coasts, each closed: the lore's by name, the rest numbered by size. */
export const ISLANDS = LORE_RINGS.islands;

/** The borders, each a run of vertices from one end to the other; `between` names the two provinces. A border's
 *  ends are where three pieces meet, the sea among them on a coast. */
export const BORDERS = LORE_RINGS.borders;

/** The run of the outer coast from one vertex to another, inclusive, in the coast's own order (wrapping). */
export function coastRun(from, to) {
  const i = COAST.indexOf(from),
    j = COAST.indexOf(to);
  if (i < 0 || j < 0) throw new Error(`coastRun: ${from} or ${to} is not on the coast`);
  const out = [];
  for (let k = i; ; k = (k + 1) % COAST.length) {
    out.push(COAST[k]);
    if (k === j) break;
  }
  return out;
}

/**
 * THE NINE PROVINCES. `key` is TAMRIEL2's race word where there is one and `Imperial` for the ninth
 * (ui/provinceMap.js INERT_REGION); `name` is the picture's own label, SUMURSET and all (its PROVINCE_NAMES);
 * `climate` is the CLIMATE.PAK value the raster lays on the province's ground (formats/mapsTables.js CLIMATES);
 * `label` where the name sits; `rings` the land.
 */
export const PROVINCES = Object.freeze([
  Object.freeze({
    key: 'HighRock',
    name: 'High Rock',
    race: 'Breton',
    climate: 231,
    label: [105.02, 74.06],
    rings: LORE_RINGS.rings.HighRock,
  }),
  Object.freeze({
    key: 'Hammerfell',
    name: 'Hammerfell',
    race: 'Redguard',
    climate: 224,
    label: [126.8, 118.06],
    rings: LORE_RINGS.rings.Hammerfell,
  }),
  Object.freeze({
    key: 'Skyrim',
    name: 'Skyrim',
    race: 'Nord',
    climate: 226,
    label: [162.73, 83.58],
    rings: LORE_RINGS.rings.Skyrim,
  }),
  Object.freeze({
    key: 'Morrowind',
    name: 'Morrowind',
    race: 'DarkElf',
    climate: 230,
    label: [219.12, 118.5],
    rings: LORE_RINGS.rings.Morrowind,
  }),
  Object.freeze({
    key: 'Imperial',
    name: 'Imperial Province',
    race: null,
    climate: 231,
    label: [155.36, 125.35],
    rings: LORE_RINGS.rings.Imperial,
  }),
  Object.freeze({
    key: 'BlackMarsh',
    name: 'Black Marsh',
    race: 'Argonian',
    climate: 228,
    label: [215.45, 165.18],
    rings: LORE_RINGS.rings.BlackMarsh,
  }),
  Object.freeze({
    key: 'Elsweyr',
    name: 'Elsweyr',
    race: 'Khajiit',
    climate: 225,
    label: [169.99, 166.21],
    rings: LORE_RINGS.rings.Elsweyr,
  }),
  Object.freeze({
    key: 'Valenwood',
    name: 'Valenwood',
    race: 'WoodElf',
    climate: 227,
    label: [133.5, 165.81],
    rings: LORE_RINGS.rings.Valenwood,
  }),
  Object.freeze({
    key: 'Sumurset',
    name: 'Sumurset Isle',
    race: 'HighElf',
    climate: 229,
    label: [76, 179.51],
    rings: LORE_RINGS.rings.Sumurset,
  }),
]);

/** The mountains: a spine (map squares) and a half-width `w`; `gain` how high the raster lifts the ridge
 *  (1 = the snowline). The Wrothgarians and the Dragontails begin inside the Bay's rectangle, where WOODS.WLD
 *  already stands them; only their reach past its edge is drawn. */
export const MOUNTAIN_RANGES = Object.freeze([
  Object.freeze({
    name: 'Wrothgarian Mountains',
    w: 4,
    gain: 1,
    pts: [
      [92.68, 75.4],
      [105.67, 75.84],
      [115.02, 79.05],
    ],
  }),
  Object.freeze({
    name: 'Dragontail Mountains',
    w: 4,
    gain: 0.95,
    pts: [
      [124, 100],
      [134.82, 109.66],
      [136.33, 116.31],
    ],
  }),
  Object.freeze({
    name: 'Druadach Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [132.53, 64.97],
      [131.33, 71.13],
      [129.04, 77.07],
    ],
  }),
  Object.freeze({
    name: 'The Reach',
    w: 3,
    gain: 0.7,
    pts: [
      [137.26, 74.9],
      [141.41, 82.85],
      [144.55, 88.26],
    ],
  }),
  Object.freeze({
    name: 'Throat of the World',
    w: 4,
    gain: 1,
    pts: [
      [163.07, 94.35],
      [166.9, 96.71],
    ],
  }),
  Object.freeze({
    name: 'Jerall Mountains',
    w: 3.5,
    gain: 1,
    pts: [
      [147.01, 96.3],
      [158.62, 105.22],
      [167.79, 103.59],
      [175.78, 108.32],
      [184, 102.88],
      [190.97, 99.33],
    ],
  }),
  Object.freeze({
    name: 'Velothi Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [183.75, 72.23],
      [188.6, 81.01],
      [191.62, 91.31],
      [192.09, 100.84],
    ],
  }),
  Object.freeze({
    name: 'Valus Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [194.07, 104.95],
      [196.21, 118.19],
      [195.95, 129.55],
      [198.43, 141.01],
    ],
  }),
  Object.freeze({
    name: 'Colovian Highlands',
    w: 3,
    gain: 0.6,
    pts: [
      [141.94, 109.17],
      [151.51, 114.38],
      [148.45, 122.5],
    ],
  }),
  Object.freeze({
    name: 'Red Mountain',
    w: 4,
    gain: 1,
    pts: [
      [217.66, 89.07],
      [221.73, 91.7],
    ],
  }),
  Object.freeze({
    name: 'Eton Nir',
    w: 3,
    gain: 0.8,
    pts: [
      [69.41, 181.67],
      [73.58, 194.77],
    ],
  }),
  Object.freeze({
    name: 'Tenmar Hills',
    w: 2.5,
    gain: 0.4,
    pts: [
      [162.57, 174.82],
      [169.84, 171.65],
    ],
  }),
]);

/** The great rivers, source to mouth. The Bjoulsae is the Bay's own and stands in WOODS.WLD. */
export const RIVERS = Object.freeze([
  Object.freeze({
    name: 'Niben',
    pts: [
      [169.85, 133.55],
      [171.1, 139.62],
      [172.63, 143.95],
      [174.56, 147.81],
      [176.36, 150.63],
      [177.23, 155.33],
      [177.16, 160.05],
      [177.24, 163.27],
      [176.82, 166.18],
      [176.49, 168.92],
      [177.4, 171.04],
      [178, 173.48],
      [177.89, 176.11],
    ],
  }),
  Object.freeze({
    name: 'White River',
    pts: [
      [167.22, 90.72],
      [168.16, 87.58],
      [171.82, 83.07],
      [175.25, 80.23],
      [177.33, 77.69],
    ],
  }),
  Object.freeze({
    name: 'Karth',
    pts: [
      [142.27, 77.2],
      [143.09, 73.2],
      [144.92, 69.32],
      [146.79, 66.79],
    ],
  }),
  Object.freeze({
    name: 'Strid',
    pts: [
      [157.98, 137.59],
      [144.57, 145.44],
      [131.91, 151.17],
    ],
  }),
  Object.freeze({
    name: 'Xylo',
    pts: [
      [137.99, 158.23],
      [142.15, 166.64],
      [147.55, 178.14],
      [149.28, 188.31],
    ],
  }),
  Object.freeze({
    name: 'Thir',
    pts: [
      [227.77, 128.33],
      [234.54, 123.12],
      [243.13, 118.72],
      [253.17, 116.6],
    ],
  }),
]);

/** The seas, where their names sit. */
export const SEAS = Object.freeze([
  Object.freeze({ name: 'Eltheric Ocean', at: [43.06, 106.12] }),
  Object.freeze({ name: 'Sea of Ghosts', at: [162.72, 57.01] }),
  Object.freeze({ name: 'Padomaic Ocean', at: [263.07, 151.05] }),
  Object.freeze({ name: 'Abecean Sea', at: [105.27, 152.26] }),
  Object.freeze({ name: 'Topal Bay', at: [176.32, 182.41] }),
  Object.freeze({ name: 'Inner Sea', at: [238.99, 80.99] }),
]);

/** The cities beyond the Bay: each province's capital and great towns, at most sixteen a province, in map squares on
 *  the lore land. Each stands where UESP's copy of Oblivion's codex map sets it (Morthal, which the codex lacks, where
 *  Skyrim sets it), carried with the land onto ESO's coasts, or where ESO's zone maps set it (Summerset, Vvardenfell,
 *  Stros M'Kai and many coastal towns). Each is moved onto its own province's land where a coast or a border lies
 *  otherwise, and out of the Bay's rectangle, whose land and cities are MAPS.BSA's: Skaven and Dragonstar stand past
 *  its edge. A province's order is its cities' place ids, so a new city goes last. `capital` marks the seat the
 *  continent shows at any zoom; `port` a city the lore sets on the sea, which stands on its shore. */
/** @type {ReadonlyArray<Readonly<{ name: string, province: string, at: number[], capital?: boolean, port?: boolean }>>} */
export const CITIES = Object.freeze(
  [
    // High Rock, north of the Bay
    { name: 'Northpoint', province: 'HighRock', at: [104.57, 65.44], port: true },
    { name: 'Farrun', province: 'HighRock', at: [122.56, 68.19] },
    { name: 'Jehanna', province: 'HighRock', at: [128.35, 67.72], port: true },
    { name: 'Shornhelm', province: 'HighRock', at: [97.79, 73.5] },
    { name: 'Evermore', province: 'HighRock', at: [119.6, 78.48] },
    // Hammerfell, south and east of the Bay
    { name: 'Hegathe', province: 'Hammerfell', at: [85.22, 124.04], capital: true, port: true },
    { name: 'Elinhir', province: 'Hammerfell', at: [148.51, 96.93] },
    { name: 'Dragonstar', province: 'Hammerfell', at: [133.08, 88.77] },
    { name: 'Skaven', province: 'Hammerfell', at: [119.67, 114.26] },
    { name: 'Taneth', province: 'Hammerfell', at: [111.69, 119.07], port: true },
    { name: 'Gilane', province: 'Hammerfell', at: [97.38, 120.39], port: true },
    { name: 'Rihad', province: 'Hammerfell', at: [118.5, 129.66], port: true },
    { name: "Stros M'Kai", province: 'Hammerfell', at: [78.6, 142.9], port: true },
    // Skyrim
    { name: 'Solitude', province: 'Skyrim', at: [147.69, 66.44], capital: true, port: true },
    { name: 'Windhelm', province: 'Skyrim', at: [178.56, 78.69], port: true },
    { name: 'Whiterun', province: 'Skyrim', at: [168.11, 87.24] },
    { name: 'Riften', province: 'Skyrim', at: [186.44, 98.49] },
    { name: 'Winterhold', province: 'Skyrim', at: [168.94, 72.31], port: true },
    { name: 'Markarth', province: 'Skyrim', at: [142.89, 78.29] },
    { name: 'Falkreath', province: 'Skyrim', at: [152.06, 97.22] },
    { name: 'Dawnstar', province: 'Skyrim', at: [160.69, 70.69], port: true },
    { name: 'Morthal', province: 'Skyrim', at: [153.88, 74.08] },
    { name: 'Raven Rock', province: 'Skyrim', at: [196.56, 74.06], port: true },
    // Morrowind
    { name: 'Mournhold', province: 'Morrowind', at: [230.76, 124.73], capital: true },
    { name: 'Blacklight', province: 'Morrowind', at: [188.94, 80.81] },
    { name: 'Necrom', province: 'Morrowind', at: [251.81, 105.06], port: true },
    { name: 'Ebonheart', province: 'Morrowind', at: [217.56, 107.56], port: true },
    { name: 'Tear', province: 'Morrowind', at: [241.42, 144.39] },
    { name: "Ald'ruhn", province: 'Morrowind', at: [214.31, 89.06] },
    { name: 'Vivec', province: 'Morrowind', at: [220.31, 106.81], port: true },
    { name: 'Balmora', province: 'Morrowind', at: [214.31, 97.31] },
    { name: 'Sadrith Mora', province: 'Morrowind', at: [234.77, 90.99], port: true },
    { name: 'Narsis', province: 'Morrowind', at: [222.81, 134.19] },
    // the Imperial Province
    { name: 'Imperial City', province: 'Imperial', at: [167.58, 130.66], capital: true },
    { name: 'Anvil', province: 'Imperial', at: [122.14, 146.86], port: true },
    { name: 'Kvatch', province: 'Imperial', at: [137.61, 138.79] },
    { name: 'Skingrad', province: 'Imperial', at: [158.34, 130.9] },
    { name: 'Chorrol', province: 'Imperial', at: [154.19, 115.55] },
    { name: 'Bruma', province: 'Imperial', at: [166, 103.98] },
    { name: 'Cheydinhal', province: 'Imperial', at: [189.2, 113.84] },
    { name: 'Bravil', province: 'Imperial', at: [175.62, 144.15] },
    { name: 'Leyawiin', province: 'Imperial', at: [179.65, 173.93], port: true },
    // Black Marsh
    { name: 'Helstrom', province: 'BlackMarsh', at: [215.26, 170.44], capital: true },
    { name: 'Stormhold', province: 'BlackMarsh', at: [218.38, 148.95] },
    { name: 'Gideon', province: 'BlackMarsh', at: [194.93, 178.39] },
    { name: 'Blackrose', province: 'BlackMarsh', at: [212.58, 193.24] },
    { name: 'Lilmoth', province: 'BlackMarsh', at: [220.24, 200.16], port: true },
    { name: 'Soulrest', province: 'BlackMarsh', at: [195.51, 200.17], port: true },
    { name: 'Archon', province: 'BlackMarsh', at: [230.17, 186.43], port: true },
    { name: 'Thorn', province: 'BlackMarsh', at: [233, 149.24] },
    // Elsweyr
    { name: 'Torval', province: 'Elsweyr', at: [163.93, 180.91], capital: true, port: true },
    { name: 'Senchal', province: 'Elsweyr', at: [171.56, 193.69], port: true },
    { name: 'Riverhold', province: 'Elsweyr', at: [168.42, 139.92] },
    { name: 'Dune', province: 'Elsweyr', at: [159.1, 145.64] },
    { name: 'Rimmen', province: 'Elsweyr', at: [173.97, 153.04] },
    { name: 'Orcrest', province: 'Elsweyr', at: [168.71, 149.76] },
    { name: 'Corinthe', province: 'Elsweyr', at: [171.07, 176.21] },
    // Valenwood
    { name: 'Falinesti', province: 'Valenwood', at: [128.34, 155.97], capital: true },
    { name: 'Elden Root', province: 'Valenwood', at: [147.71, 174.75] },
    { name: 'Silvenar', province: 'Valenwood', at: [137.72, 157.81] },
    { name: 'Haven', province: 'Valenwood', at: [162.96, 190.47], port: true },
    { name: 'Woodhearth', province: 'Valenwood', at: [119.72, 175.34], port: true },
    { name: 'Southpoint', province: 'Valenwood', at: [149.31, 191.51], port: true },
    { name: 'Arenthia', province: 'Valenwood', at: [156.06, 140.8] },
    { name: 'Greenheart', province: 'Valenwood', at: [132.34, 183.44] },
    // Sumurset Isle
    { name: 'Alinor', province: 'Sumurset', at: [57.5, 195], capital: true, port: true },
    { name: 'Cloudrest', province: 'Sumurset', at: [67.5, 177] },
    { name: 'Dusk', province: 'Sumurset', at: [80.7, 202.9], port: true },
    { name: 'Lillandril', province: 'Sumurset', at: [53.6, 185.4], port: true },
    { name: 'Shimmerene', province: 'Sumurset', at: [77.1, 186.1], port: true },
    { name: 'Sunhold', province: 'Sumurset', at: [67.1, 202.5], port: true },
    { name: 'Firsthold', province: 'Sumurset', at: [84.3, 161.4], port: true },
    { name: 'Skywatch', province: 'Sumurset', at: [96.4, 174.6], port: true },
  ].map((c) => Object.freeze(c)),
);

/** THE WATERFRONT CANAL: the Imperial City's harbour on its south edge below the Waterfront, cut through to the lake,
 *  so ships sail up the Niben to the city. `city` the city it serves (CITIES' entry, the province's capital),
 *  `span` its pixels a side (world/imperialCity.js IMPERIAL_SPAN - IC-GRAND's twenty-five, pinned equal; this module reads
 *  no city's plan), `half` the canal's pixels either side of the city's middle column, `reach` the most pixels it runs
 *  south of the city's edge to the water. */
export const WATERFRONT_CANAL = Object.freeze({
  city: CITIES.find((c) => c.capital && c.province === 'Imperial'),
  span: 25,
  half: 1,
  reach: 24,
});

// ── THE TOPOLOGY ─────────────────────────────────────────────────

/** A vertex's point. Throws on a name the table lacks - a misspelt ring is a hole in the continent. */
export function pt(name) {
  const p = V[name];
  if (!p) throw new Error(`tamrielGeography: no vertex ${name}`);
  return { x: p[0], y: p[1] };
}
/** A run of names as points. */
export const pts = (names) => names.map(pt);
/** A ring as points, CLOSED (the first point repeated last) - the shape a chain painter and a scanline fill want. */
export const closedRing = (names) => {
  const r = pts(names);
  r.push({ ...r[0] });
  return r;
};

/** A province by its key, or null. */
export const provinceByKey = (key) => PROVINCES.find((p) => p.key === key) ?? null;

/**
 * Every edge of every ring, classified: the undirected edge `a|b` with the keys of the provinces whose rings carry
 * it. An edge of ONE ring is coast, of TWO a border; anything else is an authoring error, and the pins say so.
 * @returns {{ coast: Map<string, string>, border: Map<string, string[]>, bad: string[] }}
 */
export function classifyEdges(provinces = PROVINCES) {
  /** @type {Map<string, string[]>} */
  const owners = new Map();
  for (const p of provinces) {
    for (const r of p.rings) {
      for (let i = 0; i < r.length; i++) {
        const a = r[i],
          b = r[(i + 1) % r.length];
        const k = a < b ? `${a}|${b}` : `${b}|${a}`;
        if (!owners.has(k)) owners.set(k, []);
        owners.get(k).push(p.key);
      }
    }
  }
  const coast = new Map(),
    border = new Map(),
    bad = [];
  for (const [k, o] of owners) {
    if (o.length === 1) coast.set(k, o[0]);
    else if (o.length === 2 && o[0] !== o[1]) border.set(k, o);
    else bad.push(`${k}: ${o.join(',')}`);
  }
  return { coast, border, bad };
}

/** Point in a closed ring (even-odd), picture units. */
export function inRing(ring, x, y) {
  let inside = false;
  for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
    const a = ring[i],
      b = ring[j];
    if (a.y > y !== b.y > y && x < ((b.x - a.x) * (y - a.y)) / (b.y - a.y) + a.x) inside = !inside;
  }
  return inside;
}

/** Each province's rings as points, built once. */
let _provinceRings = null;
export function provinceRings() {
  if (!_provinceRings)
    _provinceRings = PROVINCES.map((p) => ({ key: p.key, name: p.name, rings: p.rings.map((r) => pts(r)) }));
  return _provinceRings;
}
/** How far past a ring's box, picture units, a point is still tested: far beyond the rounding of inRing's crossings. */
const RING_BOX_SLACK = 1e-6;
/** Each province's rings with their boxes, in provinceRings' order, built once. */
let _provinceRingBoxes = null;
function provinceRingBoxes() {
  if (!_provinceRingBoxes) {
    _provinceRingBoxes = [];
    for (const province of provinceRings())
      for (const ring of province.rings) {
        const xs = ring.map((point) => point.x),
          ys = ring.map((point) => point.y);
        _provinceRingBoxes.push({
          province,
          ring,
          minX: Math.min(...xs) - RING_BOX_SLACK,
          maxX: Math.max(...xs) + RING_BOX_SLACK,
          minY: Math.min(...ys),
          maxY: Math.max(...ys),
        });
      }
  }
  return _provinceRingBoxes;
}
/** The province under a picture-grid point, or null at sea. A ring is tested only where its box holds the point: above
 *  or below the box no edge crosses the point's row, and left or right of it every crossing falls on one side, an even
 *  count - inRing's false either way. */
export function provinceAt(x, y) {
  for (const box of provinceRingBoxes()) {
    if (y < box.minY || y >= box.maxY || x < box.minX || x > box.maxX) continue;
    if (inRing(box.ring, x, y)) return box.province;
  }
  return null;
}
/** The sea nearest a picture-grid point - the open water is named by its nearest name. */
export function seaAt(x, y) {
  let best = null,
    bd = Infinity;
  for (const s of SEAS) {
    const d = Math.hypot(s.at[0] - x, s.at[1] - y);
    if (d < bd) {
      bd = d;
      best = s;
    }
  }
  return best;
}
/** The coast's edges as point pairs, built once: every edge of one ring (classifyEdges' coast), the islands' too. */
let _coastEdges = null;
export function coastEdges() {
  if (!_coastEdges) {
    _coastEdges = [];
    for (const k of classifyEdges().coast.keys()) {
      const [a, b] = k.split('|');
      _coastEdges.push([pt(a), pt(b)]);
    }
  }
  return _coastEdges;
}
/** How far a picture-grid point stands from the nearest coast, picture units (15.36 km each). */
export function coastDistance(x, y) {
  let best = Infinity;
  for (const [a, b] of coastEdges()) {
    const d = segmentDistance(x, y, a.x, a.y, b.x, b.y);
    if (d < best) best = d;
  }
  return best;
}
/** The mountains' lift at a picture-grid point: the strongest range whose band holds it, 0..1 (its gain at the
 *  spine, nothing at the band's edge); 0 off every band. */
export function rangeLift(x, y) {
  return rangeLiftBy(x, y);
}
/** TESA-BIOME (AUDIT TESA-BIOME Z6): rangeLift over the ranges `keep` answers true of (by name) - every range without it. */
export function rangeLiftBy(x, y, keep = null) {
  let lift = 0;
  for (const rg of MOUNTAIN_RANGES) {
    if (keep && !keep(rg.name)) continue;
    const d = spineDistance(rg, x, y);
    if (d < rg.w) lift = Math.max(lift, rg.gain * (1 - d / rg.w));
  }
  return lift;
}

/** A picture point's distance (units) to a range's authored spine - its nearest segment. Pure. @param {{ pts: ReadonlyArray<ReadonlyArray<number>> }} rg */
export function spineDistance(rg, x, y) {
  let d = Infinity;
  for (let i = 0; i + 1 < rg.pts.length; i++) {
    const dd = segmentDistance(x, y, rg.pts[i][0], rg.pts[i][1], rg.pts[i + 1][0], rg.pts[i + 1][1]);
    if (dd < d) d = dd;
  }
  return d;
}

/** The bounds of the authored land on the picture grid - the probe and the pins read them. */
export function landBounds() {
  let x0 = Infinity,
    y0 = Infinity,
    x1 = -Infinity,
    y1 = -Infinity;
  for (const p of PROVINCES)
    for (const r of p.rings)
      for (const n of r) {
        const q = pt(n);
        x0 = Math.min(x0, q.x);
        y0 = Math.min(y0, q.y);
        x1 = Math.max(x1, q.x);
        y1 = Math.max(y1, q.y);
      }
  return { x0, y0, x1, y1 };
}
