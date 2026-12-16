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
    label: [104, 71],
    rings: LORE_RINGS.rings.HighRock,
  }),
  Object.freeze({
    key: 'Hammerfell',
    name: 'Hammerfell',
    race: 'Redguard',
    climate: 224,
    label: [127, 118],
    rings: LORE_RINGS.rings.Hammerfell,
  }),
  Object.freeze({
    key: 'Skyrim',
    name: 'Skyrim',
    race: 'Nord',
    climate: 226,
    label: [164.2, 75.7],
    rings: LORE_RINGS.rings.Skyrim,
  }),
  Object.freeze({
    key: 'Morrowind',
    name: 'Morrowind',
    race: 'DarkElf',
    climate: 230,
    label: [219.3, 116.8],
    rings: LORE_RINGS.rings.Morrowind,
  }),
  Object.freeze({
    key: 'Imperial',
    name: 'Imperial Province',
    race: null,
    climate: 231,
    label: [147.6, 131.2],
    rings: LORE_RINGS.rings.Imperial,
  }),
  Object.freeze({
    key: 'BlackMarsh',
    name: 'Black Marsh',
    race: 'Argonian',
    climate: 228,
    label: [207.9, 162.4],
    rings: LORE_RINGS.rings.BlackMarsh,
  }),
  Object.freeze({
    key: 'Elsweyr',
    name: 'Elsweyr',
    race: 'Khajiit',
    climate: 225,
    label: [160.4, 166.1],
    rings: LORE_RINGS.rings.Elsweyr,
  }),
  Object.freeze({
    key: 'Valenwood',
    name: 'Valenwood',
    race: 'WoodElf',
    climate: 227,
    label: [130.8, 170.4],
    rings: LORE_RINGS.rings.Valenwood,
  }),
  Object.freeze({
    key: 'Sumurset',
    name: 'Sumurset Isle',
    race: 'HighElf',
    climate: 229,
    label: [78, 184],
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
      [92, 73],
      [105, 74],
      [115, 79],
    ],
  }),
  Object.freeze({
    name: 'Dragontail Mountains',
    w: 4,
    gain: 0.95,
    pts: [
      [124, 100],
      [134, 110],
      [135, 117],
    ],
  }),
  Object.freeze({
    name: 'Druadach Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [132, 56],
      [131, 66],
      [129, 76],
    ],
  }),
  Object.freeze({
    name: 'The Reach',
    w: 3,
    gain: 0.7,
    pts: [
      [137, 70],
      [141, 80],
      [144, 86],
    ],
  }),
  Object.freeze({
    name: 'Throat of the World',
    w: 4,
    gain: 1,
    pts: [
      [163, 91],
      [166.5, 94.5],
    ],
  }),
  Object.freeze({
    name: 'Jerall Mountains',
    w: 3.5,
    gain: 1,
    pts: [
      [146, 95],
      [156, 106],
      [166, 104],
      [174, 110],
      [184, 102],
      [192, 97],
    ],
  }),
  Object.freeze({
    name: 'Velothi Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [188, 60],
      [192, 72],
      [194, 86],
      [193, 99],
    ],
  }),
  Object.freeze({
    name: 'Valus Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [195, 104],
      [197, 118],
      [194, 130],
      [193, 140],
    ],
  }),
  Object.freeze({
    name: 'Colovian Highlands',
    w: 3,
    gain: 0.6,
    pts: [
      [140, 110],
      [147, 117],
      [143, 126],
    ],
  }),
  Object.freeze({
    name: 'Red Mountain',
    w: 4,
    gain: 1,
    pts: [
      [219, 87],
      [222, 90],
    ],
  }),
  Object.freeze({
    name: 'Eton Nir',
    w: 3,
    gain: 0.8,
    pts: [
      [72, 186],
      [76, 198],
    ],
  }),
  Object.freeze({
    name: 'Tenmar Hills',
    w: 2.5,
    gain: 0.4,
    pts: [
      [152, 174],
      [160, 170],
    ],
  }),
]);

/** The great rivers, source to mouth. The Bjoulsae is the Bay's own and stands in WOODS.WLD. */
export const RIVERS = Object.freeze([
  Object.freeze({
    name: 'Niben',
    pts: [
      [163.5, 142],
      [164.5, 147.6],
      [166, 151],
      [168, 153.5],
      [170, 155],
      [170.6, 158],
      [170, 161],
      [169.8, 163],
      [169, 165],
      [168.4, 167],
      [169.5, 168.5],
      [170.2, 170.5],
      [170, 173],
    ],
  }),
  Object.freeze({
    name: 'White River',
    pts: [
      [168, 86],
      [169.5, 81.5],
      [174, 75],
      [178, 71],
      [180.5, 67.5],
    ],
  }),
  Object.freeze({
    name: 'Karth',
    pts: [
      [142, 72],
      [143, 66],
      [145, 60],
      [147, 56],
    ],
  }),
  Object.freeze({
    name: 'Strid',
    pts: [
      [149.7, 145.7],
      [139.6, 150.2],
      [129.7, 154.8],
    ],
  }),
  Object.freeze({
    name: 'Xylo',
    pts: [
      [134.5, 164],
      [137, 172],
      [139.5, 180],
      [141.5, 190],
    ],
  }),
  Object.freeze({
    name: 'Thir',
    pts: [
      [226, 126],
      [233, 121],
      [240, 116],
      [248, 113],
    ],
  }),
]);

/** The seas, where their names sit. */
export const SEAS = Object.freeze([
  Object.freeze({ name: 'Eltheric Ocean', at: [45, 105] }),
  Object.freeze({ name: 'Sea of Ghosts', at: [165, 40] }),
  Object.freeze({ name: 'Padomaic Ocean', at: [262, 150] }),
  Object.freeze({ name: 'Abecean Sea', at: [105, 155] }),
  Object.freeze({ name: 'Topal Bay', at: [168, 180] }),
  Object.freeze({ name: 'Inner Sea', at: [238.5, 75] }),
]);

/** The cities beyond the Bay: each province's capital and great towns, at most sixteen a province, in map squares on
 *  the lore land. Each stands where UESP's copy of Oblivion's codex map sets it, moved onto its own province's land
 *  where the heightmap's coast or a border lies otherwise, and out of the Bay's rectangle, whose land and cities are
 *  MAPS.BSA's: Skaven and Dragonstar stand past its edge. The codex lacks Morthal and Ebonheart; they stand where the
 *  games set them. A province's order is its cities' place ids, so a new city goes last. `capital` marks the seat
 *  the continent shows at any zoom; `port` a city the lore sets on the sea, which stands on its shore
 *  (world/arenaPlaces.js standArenaPixels). */
/** @type {ReadonlyArray<Readonly<{ name: string, province: string, at: number[], capital?: boolean, port?: boolean }>>} */
export const CITIES = Object.freeze(
  [
    // High Rock, north of the Bay
    { name: 'Northpoint', province: 'HighRock', at: [102.4, 57.4], port: true },
    { name: 'Farrun', province: 'HighRock', at: [122.313, 61.688] },
    { name: 'Jehanna', province: 'HighRock', at: [127.813, 61.188], port: true },
    { name: 'Shornhelm', province: 'HighRock', at: [96.7, 69.9] },
    { name: 'Evermore', province: 'HighRock', at: [119.563, 78.313] },
    // Hammerfell, south and east of the Bay
    { name: 'Hegathe', province: 'Hammerfell', at: [85.813, 124.313], capital: true, port: true },
    { name: 'Elinhir', province: 'Hammerfell', at: [147.4, 95.6] },
    { name: 'Dragonstar', province: 'Hammerfell', at: [133.188, 88.438] },
    { name: 'Skaven', province: 'Hammerfell', at: [120, 114] },
    { name: 'Taneth', province: 'Hammerfell', at: [112.1, 118.4], port: true },
    { name: 'Gilane', province: 'Hammerfell', at: [97.188, 120.063], port: true },
    { name: 'Rihad', province: 'Hammerfell', at: [118.438, 130.313], port: true },
    { name: "Stros M'Kai", province: 'Hammerfell', at: [90.813, 139.063], port: true },
    // Skyrim
    { name: 'Solitude', province: 'Skyrim', at: [147.813, 56.063], capital: true, port: true },
    { name: 'Windhelm', province: 'Skyrim', at: [180.9, 68.9], port: true },
    { name: 'Whiterun', province: 'Skyrim', at: [169.5, 81] },
    { name: 'Riften', province: 'Skyrim', at: [187.3, 95.9] },
    { name: 'Winterhold', province: 'Skyrim', at: [172.563, 61.063], port: true },
    { name: 'Markarth', province: 'Skyrim', at: [142.6, 73.4] },
    { name: 'Falkreath', province: 'Skyrim', at: [150.9, 95.6] },
    { name: 'Dawnstar', province: 'Skyrim', at: [161.938, 61.063], port: true },
    { name: 'Morthal', province: 'Skyrim', at: [154.8, 64.6] },
    { name: 'Raven Rock', province: 'Skyrim', at: [206.563, 53.313], port: true },
    // Morrowind
    { name: 'Mournhold', province: 'Morrowind', at: [229.4, 122.5], capital: true },
    { name: 'Blacklight', province: 'Morrowind', at: [191.063, 68.813] },
    { name: 'Necrom', province: 'Morrowind', at: [247.938, 101.688], port: true },
    { name: 'Ebonheart', province: 'Morrowind', at: [211.813, 105.063], port: true },
    { name: 'Tear', province: 'Morrowind', at: [239.688, 142.938] },
    { name: "Ald'ruhn", province: 'Morrowind', at: [210.8, 89.4] },
    { name: 'Vivec', province: 'Morrowind', at: [215.188, 105.938], port: true },
    { name: 'Balmora', province: 'Morrowind', at: [208.563, 100.063] },
    { name: 'Sadrith Mora', province: 'Morrowind', at: [233.1, 88.5], port: true },
    { name: 'Narsis', province: 'Morrowind', at: [219.8, 131.5] },
    // the Imperial Province
    { name: 'Imperial City', province: 'Imperial', at: [161, 139.3], capital: true },
    { name: 'Anvil', province: 'Imperial', at: [121.688, 149.063], port: true },
    { name: 'Kvatch', province: 'Imperial', at: [134.7, 141.6] },
    { name: 'Skingrad', province: 'Imperial', at: [149.8, 138.7] },
    { name: 'Chorrol', province: 'Imperial', at: [149, 118.7] },
    { name: 'Bruma', province: 'Imperial', at: [164, 104.5] },
    { name: 'Cheydinhal', province: 'Imperial', at: [189, 114.9] },
    { name: 'Bravil', province: 'Imperial', at: [169.938, 150.063] },
    { name: 'Leyawiin', province: 'Imperial', at: [172.313, 170.688], port: true },
    // Black Marsh
    { name: 'Helstrom', province: 'BlackMarsh', at: [207.7, 167.7], capital: true },
    { name: 'Stormhold', province: 'BlackMarsh', at: [212.563, 146.063] },
    { name: 'Gideon', province: 'BlackMarsh', at: [188.5, 173.4] },
    { name: 'Blackrose', province: 'BlackMarsh', at: [205.3, 189.5] },
    { name: 'Lilmoth', province: 'BlackMarsh', at: [212.5, 195.7], port: true },
    { name: 'Soulrest', province: 'BlackMarsh', at: [188.688, 198.313], port: true },
    { name: 'Archon', province: 'BlackMarsh', at: [223.2, 183.4], port: true },
    { name: 'Thorn', province: 'BlackMarsh', at: [229.9, 147.9] },
    // Elsweyr
    { name: 'Torval', province: 'Elsweyr', at: [153.438, 179.938], capital: true, port: true },
    { name: 'Senchal', province: 'Elsweyr', at: [163.938, 192.313], port: true },
    { name: 'Riverhold', province: 'Elsweyr', at: [161, 148.5] },
    { name: 'Dune', province: 'Elsweyr', at: [151.5, 154] },
    { name: 'Rimmen', province: 'Elsweyr', at: [166.5, 157.5] },
    { name: 'Orcrest', province: 'Elsweyr', at: [160.5, 156.8] },
    { name: 'Corinthe', province: 'Elsweyr', at: [161.438, 173.938] },
    // Valenwood
    { name: 'Falinesti', province: 'Valenwood', at: [126.688, 159.813], capital: true },
    { name: 'Elden Root', province: 'Valenwood', at: [139.7, 177.2] },
    { name: 'Silvenar', province: 'Valenwood', at: [134.3, 163.5] },
    { name: 'Haven', province: 'Valenwood', at: [153.563, 191.063], port: true },
    { name: 'Woodhearth', province: 'Valenwood', at: [118.188, 179.063], port: true },
    { name: 'Southpoint', province: 'Valenwood', at: [141.9, 193.5], port: true },
    { name: 'Arenthia', province: 'Valenwood', at: [148.438, 148.438] },
    { name: 'Greenheart', province: 'Valenwood', at: [128.5, 187.1] },
    // Sumurset Isle
    { name: 'Alinor', province: 'Sumurset', at: [68.813, 182.938], capital: true, port: true },
    { name: 'Cloudrest', province: 'Sumurset', at: [83.688, 165.813] },
    { name: 'Dusk', province: 'Sumurset', at: [94.063, 193.938], port: true },
    { name: 'Lillandril', province: 'Sumurset', at: [66.813, 162.688], port: true },
    { name: 'Shimmerene', province: 'Sumurset', at: [91.4, 183.1], port: true },
    { name: 'Sunhold', province: 'Sumurset', at: [81.938, 195.063], port: true },
    { name: 'Firsthold', province: 'Sumurset', at: [86.813, 152.688], port: true },
    { name: 'Skywatch', province: 'Sumurset', at: [97.813, 178.313], port: true },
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
