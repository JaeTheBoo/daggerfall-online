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
    label: [105.08, 73.76],
    rings: LORE_RINGS.rings.HighRock,
  }),
  Object.freeze({
    key: 'Hammerfell',
    name: 'Hammerfell',
    race: 'Redguard',
    climate: 224,
    label: [126.69, 118.17],
    rings: LORE_RINGS.rings.Hammerfell,
  }),
  Object.freeze({
    key: 'Skyrim',
    name: 'Skyrim',
    race: 'Nord',
    climate: 226,
    label: [164.68, 78.72],
    rings: LORE_RINGS.rings.Skyrim,
  }),
  Object.freeze({
    key: 'Morrowind',
    name: 'Morrowind',
    race: 'DarkElf',
    climate: 230,
    label: [219.56, 118.34],
    rings: LORE_RINGS.rings.Morrowind,
  }),
  Object.freeze({
    key: 'Imperial',
    name: 'Imperial Province',
    race: null,
    climate: 231,
    label: [155.51, 125.18],
    rings: LORE_RINGS.rings.Imperial,
  }),
  Object.freeze({
    key: 'BlackMarsh',
    name: 'Black Marsh',
    race: 'Argonian',
    climate: 228,
    label: [215.56, 165.54],
    rings: LORE_RINGS.rings.BlackMarsh,
  }),
  Object.freeze({
    key: 'Elsweyr',
    name: 'Elsweyr',
    race: 'Khajiit',
    climate: 225,
    label: [169.66, 166.71],
    rings: LORE_RINGS.rings.Elsweyr,
  }),
  Object.freeze({
    key: 'Valenwood',
    name: 'Valenwood',
    race: 'WoodElf',
    climate: 227,
    label: [132.22, 164.94],
    rings: LORE_RINGS.rings.Valenwood,
  }),
  Object.freeze({
    key: 'Sumurset',
    name: 'Sumurset Isle',
    race: 'HighElf',
    climate: 229,
    label: [75.94, 179.48],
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
      [92.67, 75.23],
      [105.74, 75.68],
      [115.02, 79.04],
    ],
  }),
  Object.freeze({
    name: 'Dragontail Mountains',
    w: 4,
    gain: 0.95,
    pts: [
      [124, 100],
      [134.94, 109.27],
      [136.39, 116.11],
    ],
  }),
  Object.freeze({
    name: 'Druadach Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [133.05, 62.99],
      [131.66, 69.46],
      [129.1, 76.61],
    ],
  }),
  Object.freeze({
    name: 'The Reach',
    w: 3,
    gain: 0.7,
    pts: [
      [137.65, 72.51],
      [141.74, 79.96],
      [143.6, 82],
    ],
  }),
  Object.freeze({
    name: 'Throat of the World',
    w: 4,
    gain: 1,
    pts: [
      [164.95, 89.95],
      [168.54, 92.77],
    ],
  }),
  Object.freeze({
    name: 'Jerall Mountains',
    w: 3.5,
    gain: 1,
    pts: [
      [150.8, 97.6],
      [159.27, 102.94],
      [168.68, 100.96],
      [176.33, 106.5],
      [184.62, 100.49],
      [191.47, 97.12],
    ],
  }),
  Object.freeze({
    name: 'Velothi Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [184.65, 69.31],
      [189.32, 77.91],
      [192.05, 88.64],
      [192.57, 98.86],
    ],
  }),
  Object.freeze({
    name: 'Valus Mountains',
    w: 3,
    gain: 0.9,
    pts: [
      [194.4, 103.45],
      [196.39, 117.6],
      [196.25, 129.5],
      [198.81, 141.33],
    ],
  }),
  Object.freeze({
    name: 'Colovian Highlands',
    w: 3,
    gain: 0.6,
    pts: [
      [142.21, 108.22],
      [151.84, 113.46],
      [148.64, 122.21],
    ],
  }),
  Object.freeze({
    name: 'Red Mountain',
    w: 4,
    gain: 1,
    pts: [
      [217.74, 88.95],
      [221.68, 91.75],
    ],
  }),
  Object.freeze({
    name: 'Eton Nir',
    w: 3,
    gain: 0.8,
    pts: [
      [69.32, 181.64],
      [73.82, 195.08],
    ],
  }),
  Object.freeze({
    name: 'Tenmar Hills',
    w: 2.5,
    gain: 0.4,
    pts: [
      [162.21, 175.38],
      [169.48, 172.18],
    ],
  }),
]);

/** The great rivers, source to mouth, drawn where the land is not traced: the carved courses (tamrielWaters.js) where one
 *  runs. The Bjoulsae is the Bay's own and stands in WOODS.WLD. */
export const RIVERS = Object.freeze([
  Object.freeze({
    name: 'Niben',
    pts: [
      [169.77, 133.75],
      [170.94, 140.01],
      [172.44, 144.4],
      [174.35, 148.27],
      [176.14, 151.08],
      [176.98, 155.78],
      [176.88, 160.51],
      [176.94, 163.73],
      [176.49, 166.65],
      [176.14, 169.4],
      [177.03, 171.52],
      [177.6, 173.96],
      [177.46, 176.6],
    ],
  }),
  Object.freeze({
    name: 'White River',
    pts: [
      [155.8, 91.2],
      [157.06, 91.06],
      [157.69, 91.81],
      [160.94, 91.69],
      [162.31, 90.69],
      [163.06, 89.44],
      [163.94, 89.06],
      [163.94, 88.19],
      [163.56, 88.06],
      [165.56, 85.94],
      [165.19, 83.56],
      [165.56, 81.44],
      [169.19, 81.44],
      [171.31, 82.06],
      [176.44, 81.81],
      [179.19, 78.94],
      [178.69, 77.19],
    ],
  }),
  Object.freeze({
    name: 'Karth',
    pts: [
      [143, 76.19],
      [144.44, 76.06],
      [145.69, 74.31],
      [145.56, 72.69],
      [146.56, 71.56],
      [149.19, 70.31],
      [150.31, 69.19],
      [150.81, 68.19],
      [150.44, 65.06],
    ],
  }),
  Object.freeze({
    name: 'Strid',
    pts: [
      [152.5, 146.7],
      [147.5, 145.8],
      [142.82, 144.99],
      [142.33, 148.06],
      [140.37, 149.55],
      [138.3, 150.75],
      [136.23, 151.57],
      [134.16, 151.89],
      [132.1, 152.1],
      [130.07, 152.31],
      [128.68, 152.41],
    ],
  }),
  Object.freeze({
    name: 'Xylo',
    pts: [
      [147.5, 174.5],
      [149.44, 174.56],
      [151.69, 175.44],
      [154.56, 178.56],
      [156.94, 179.19],
      [161.06, 183.44],
      [162.56, 183.69],
      [167.69, 187.94],
      [168.81, 188.19],
    ],
  }),
  Object.freeze({
    name: 'Thir',
    pts: [
      [225.2, 132.9],
      [225.81, 133.81],
      [226.56, 133.81],
      [227.19, 134.44],
      [228.19, 133.81],
      [229.44, 135.19],
      [231.06, 135.31],
      [231.69, 134.56],
      [234.06, 134.69],
    ],
  }),
]);

/** The seas, where their names sit. */
export const SEAS = Object.freeze([
  Object.freeze({ name: 'Eltheric Ocean', at: [43.01, 106.25] }),
  Object.freeze({ name: 'Sea of Ghosts', at: [163.92, 54.11] }),
  Object.freeze({ name: 'Padomaic Ocean', at: [263.38, 151.19] }),
  Object.freeze({ name: 'Abecean Sea', at: [103.57, 150.46] }),
  Object.freeze({ name: 'Topal Bay', at: [176.81, 183.81] }),
  Object.freeze({ name: 'Inner Sea', at: [239.81, 78.69] }),
  Object.freeze({ name: 'Southern Sea', at: [195, 211] }),
  Object.freeze({ name: 'Sea of Pearls', at: [44.5, 174] }),
  Object.freeze({ name: 'Auridon Strait', at: [81.1, 187.4] }),
  Object.freeze({ name: 'Zafirbel Bay', at: [236.5, 97] }),
]);

/** The cities beyond the Bay: each province's capital and great towns, at most sixteen a province, in map squares on
 *  the lore land. Each stands about where Lady Nerevar's map of Tamriel's nations, fitted to these coasts, or ESO's
 *  zone maps set it. Near the Bay her map's west misses Daggerfall's land, so western Skyrim's and Hammerfell's stand
 *  where Oblivion's codex map does, carried with the land (Morthal where Skyrim sets it). None stands on another
 *  province's land or in the Bay's rectangle. A province's order is its cities' place ids, so a new city goes last
 *  and a city taken off leaves its slot empty (EMPTY_CITY_SLOTS). `capital` marks the seat shown at any zoom; `port` a
 *  city on the sea, standing on its shore; `kind` a lore place too small for a city, built as a town or a village is. */
/** @type {ReadonlyArray<Readonly<{ name: string, province: string, at: number[], capital?: boolean, port?: boolean, kind?: string }>>} */
export const CITIES = Object.freeze(
  [
    // High Rock, north of the Bay
    { name: 'Northpoint', province: 'HighRock', at: [104.63, 64.72], port: true },
    { name: 'Farrun', province: 'HighRock', at: [123.81, 67.44] },
    { name: 'Jehanna', province: 'HighRock', at: [128.71, 66.2], port: true },
    { name: 'Shornhelm', province: 'HighRock', at: [97.81, 73.23] },
    { name: 'Evermore', province: 'HighRock', at: [119.61, 78.43] },
    // Hammerfell, south and east of the Bay
    { name: 'Hegathe', province: 'Hammerfell', at: [85.15, 124.2], capital: true, port: true },
    { name: 'Elinhir', province: 'Hammerfell', at: [149, 93.98] },
    { name: 'Dragonstar', province: 'Hammerfell', at: [133.12, 88.07] },
    { name: 'Skaven', province: 'Hammerfell', at: [119.62, 114.29] },
    { name: 'Taneth', province: 'Hammerfell', at: [105.5, 125.01], port: true },
    { name: 'Gilane', province: 'Hammerfell', at: [97.28, 120.68], port: true },
    { name: 'Rihad', province: 'Hammerfell', at: [118.14, 129.83], port: true },
    { name: "Stros M'Kai", province: 'Hammerfell', at: [78.29, 142.91], port: true },
    { name: 'Belkarth', province: 'Hammerfell', at: [140.4, 94.39], kind: 'town' },
    { name: "Abah's Landing", province: 'Hammerfell', at: [105.41, 129.9], port: true },
    // Skyrim
    { name: 'Solitude', province: 'Skyrim', at: [149.69, 63.94], capital: true, port: true },
    { name: 'Windhelm', province: 'Skyrim', at: [180.94, 77.19], port: true },
    { name: 'Whiterun', province: 'Skyrim', at: [155.2, 87] },
    { name: 'Riften', province: 'Skyrim', at: [187, 95.76] },
    { name: 'Winterhold', province: 'Skyrim', at: [169.81, 68.44], port: true },
    { name: 'Markarth', province: 'Skyrim', at: [143.37, 75.15] },
    { name: 'Falkreath', province: 'Skyrim', at: [152.72, 93.9] },
    { name: 'Dawnstar', province: 'Skyrim', at: [160.56, 68.69], port: true },
    { name: 'Morthal', province: 'Skyrim', at: [154.96, 69.93] },
    { name: 'Riverwood', province: 'Skyrim', at: [160.3, 92.2], kind: 'village' },
    { name: 'Rorikstead', province: 'Skyrim', at: [148.65, 79.71], kind: 'village' },
    { name: 'Ivarstead', province: 'Skyrim', at: [172.9, 92.9], kind: 'village' },
    { name: 'Dragon Bridge', province: 'Skyrim', at: [149.45, 69.35], kind: 'village' },
    { name: 'Karthwasten', province: 'Skyrim', at: [144.4, 72.23], kind: 'village' },
    { name: 'Kynesgrove', province: 'Skyrim', at: [180.5, 81.1], kind: 'village' },
    // Morrowind
    { name: 'Mournhold', province: 'Morrowind', at: [222.5, 130.7], capital: true },
    { name: 'Blacklight', province: 'Morrowind', at: [189.06, 78.06] },
    { name: 'Necrom', province: 'Morrowind', at: [257.2, 108.4], port: true },
    { name: 'Ebonheart', province: 'Morrowind', at: [217.5, 107.4], port: true },
    { name: 'Tear', province: 'Morrowind', at: [241.76, 144.67] },
    { name: "Ald'ruhn", province: 'Morrowind', at: [214.45, 88.73] },
    { name: 'Vivec', province: 'Morrowind', at: [220.45, 106.74], port: true },
    { name: 'Balmora', province: 'Morrowind', at: [214.39, 97.01] },
    { name: 'Sadrith Mora', province: 'Morrowind', at: [234.57, 91.16], port: true },
    { name: 'Narsis', province: 'Morrowind', at: [214.9, 136.7] },
    { name: 'Port Telvannis', province: 'Morrowind', at: [254.38, 76.66], port: true },
    { name: 'Gnisis', province: 'Morrowind', at: [205.2, 85.8], kind: 'town' },
    { name: 'Molag Mar', province: 'Morrowind', at: [228.27, 103.82], kind: 'town' },
    { name: 'Kragenmoor', province: 'Morrowind', at: [201.78, 125.16], kind: 'town' },
    { name: 'Dhalmora', province: 'Morrowind', at: [233.77, 121.82], kind: 'town' },
    { name: 'Firewatch', province: 'Morrowind', at: [235.1, 82.1], port: true },
    // the Imperial Province
    { name: 'Imperial City', province: 'Imperial', at: [167.58, 130.66], capital: true },
    { name: 'Anvil', province: 'Imperial', at: [116.5, 151.4], port: true },
    { name: 'Kvatch', province: 'Imperial', at: [131.2, 144.1] },
    { name: 'Skingrad', province: 'Imperial', at: [143.9, 141.6] },
    { name: 'Chorrol', province: 'Imperial', at: [147.4, 122.6] },
    { name: 'Bruma', province: 'Imperial', at: [168.1, 110.4] },
    { name: 'Cheydinhal', province: 'Imperial', at: [184, 122] },
    { name: 'Bravil', province: 'Imperial', at: [174.5, 150.9] },
    { name: 'Leyawiin', province: 'Imperial', at: [179.24, 174.4], port: true },
    { name: 'Sutch', province: 'Imperial', at: [125, 136.5], kind: 'town' },
    { name: 'Sardavar Leed', province: 'Imperial', at: [157.27, 138.93], kind: 'town' },
    { name: 'Weye', province: 'Imperial', at: [163.4, 131.16], kind: 'village' },
    { name: "Water's Edge", province: 'Imperial', at: [175.96, 165.72], kind: 'village' },
    { name: "Pell's Gate", province: 'Imperial', at: [165.29, 138.74], kind: 'village' },
    { name: 'Aleswell', province: 'Imperial', at: [164.45, 121.61], kind: 'village' },
    { name: 'Cropsford', province: 'Imperial', at: [179.06, 139.08], kind: 'village' },
    // Black Marsh
    { name: 'Helstrom', province: 'BlackMarsh', at: [215.27, 170.81], capital: true },
    { name: 'Stormhold', province: 'BlackMarsh', at: [212.5, 146.8] },
    { name: 'Gideon', province: 'BlackMarsh', at: [188.7, 174.2] },
    { name: 'Blackrose', province: 'BlackMarsh', at: [211.98, 193.68] },
    { name: 'Lilmoth', province: 'BlackMarsh', at: [219.79, 200.69], port: true },
    { name: 'Soulrest', province: 'BlackMarsh', at: [190.5, 196.7], port: true },
    { name: 'Archon', province: 'BlackMarsh', at: [230.18, 186.88], port: true },
    { name: 'Thorn', province: 'BlackMarsh', at: [233.37, 149.53] },
    { name: 'Hissmir', province: 'BlackMarsh', at: [212.46, 159.31], kind: 'town' },
    { name: 'Alten Corimont', province: 'BlackMarsh', at: [220.15, 155.43] },
    { name: 'Stillrise Village', province: 'BlackMarsh', at: [210.9, 147.4], kind: 'village' },
    { name: 'Bright-Throat Village', province: 'BlackMarsh', at: [216.5, 197], kind: 'village' },
    { name: 'Seafalls', province: 'BlackMarsh', at: [235.67, 175.79], kind: 'town', port: true },
    // Elsweyr
    { name: 'Torval', province: 'Elsweyr', at: [153.6, 191.8], capital: true, port: true },
    { name: 'Senchal', province: 'Elsweyr', at: [171.01, 194.44], port: true },
    { name: 'Riverhold', province: 'Elsweyr', at: [158.9, 157.3] },
    { name: 'Dune', province: 'Elsweyr', at: [150.1, 155] },
    { name: 'Rimmen', province: 'Elsweyr', at: [170.4, 159.7] },
    { name: 'Orcrest', province: 'Elsweyr', at: [159.1, 165.8] },
    { name: 'Corinthe', province: 'Elsweyr', at: [162.2, 180] },
    { name: 'Alabaster', province: 'Elsweyr', at: [173.11, 182.77], kind: 'town', port: true },
    { name: "Rawl'kha", province: 'Elsweyr', at: [143.5, 161.6] },
    { name: 'South Guard', province: 'Elsweyr', at: [168.4, 200.1], kind: 'town', port: true },
    { name: 'Meirvale', province: 'Elsweyr', at: [154.63, 171.31], kind: 'town' },
    { name: 'Helkarn', province: 'Elsweyr', at: [160.7, 175.85], kind: 'town' },
    { name: "Bruk'ra", province: 'Elsweyr', at: [166.69, 178.21], kind: 'town' },
    { name: 'Mistral', province: 'Elsweyr', at: [157.6, 203.51], kind: 'town', port: true },
    // Valenwood
    { name: 'Falinesti', province: 'Valenwood', at: [127.7, 156.07], capital: true },
    { name: 'Elden Root', province: 'Valenwood', at: [140.5, 187.6] },
    { name: 'Silvenar', province: 'Valenwood', at: [130.1, 160.9] },
    { name: 'Haven', province: 'Valenwood', at: [146.5, 196], port: true },
    { name: 'Woodhearth', province: 'Valenwood', at: [106.5, 182.8], port: true },
    { name: 'Southpoint', province: 'Valenwood', at: [134, 195], port: true },
    { name: 'Arenthia', province: 'Valenwood', at: [145.1, 147.66] },
    { name: 'Greenheart', province: 'Valenwood', at: [120.7, 190.1] },
    { name: 'Cormount', province: 'Valenwood', at: [140, 179.78], kind: 'town' },
    { name: 'Karthdar', province: 'Valenwood', at: [141.98, 182.15], kind: 'town' },
    { name: 'Marbruk', province: 'Valenwood', at: [122.75, 179.15], kind: 'town' },
    { name: 'Vulkwasten', province: 'Valenwood', at: [128.71, 159.06], kind: 'town' },
    { name: 'Velyn Harbor', province: 'Valenwood', at: [119.45, 159.8], kind: 'town', port: true },
    { name: 'Longhaven', province: 'Valenwood', at: [111.62, 184.68], kind: 'town' },
    // Sumurset Isle
    { name: 'Alinor', province: 'Sumurset', at: [57.26, 195.06], capital: true, port: true },
    { name: 'Cloudrest', province: 'Sumurset', at: [67.41, 176.88] },
    { name: 'Dusk', province: 'Sumurset', at: [81.25, 203.26], port: true },
    { name: 'Lillandril', province: 'Sumurset', at: [53.44, 185.43], port: true },
    { name: 'Shimmerene', province: 'Sumurset', at: [77.2, 186.21], port: true },
    { name: 'Sunhold', province: 'Sumurset', at: [67.22, 202.82], port: true },
    { name: 'Firsthold', province: 'Sumurset', at: [83.97, 161.25], port: true },
    { name: 'Skywatch', province: 'Sumurset', at: [96.21, 174.69], port: true },
    { name: 'Vulkhel Guard', province: 'Sumurset', at: [93.84, 190.04], port: true },
    { name: 'Mathiisen', province: 'Sumurset', at: [92.48, 179.49], kind: 'town' },
    { name: 'Phaer', province: 'Sumurset', at: [93.6, 182.36], kind: 'town' },
    { name: 'Russafeld', province: 'Sumurset', at: [66.98, 187.35], kind: 'town' },
    { name: 'Rellenthil', province: 'Sumurset', at: [60.69, 191.88], kind: 'town' },
    { name: 'Sil-Var-Woad', province: 'Sumurset', at: [82.95, 194.3], kind: 'town' },
  ].map((c) => Object.freeze(c)),
);

/** The city slots that stand empty, each with the point its city stood on. The cities after an empty slot keep their
 *  place ids, which homes, saves and discoveries name. Its point stays taken, so the towns and villages made around
 *  it keep their ground. */
/** @type {ReadonlyArray<Readonly<{ province: string, slot: number, at: readonly number[] }>>} */
export const EMPTY_CITY_SLOTS = Object.freeze([
  Object.freeze({ province: 'Skyrim', slot: 9, at: Object.freeze([197.21, 72.17]) }),
]);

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
