// @ts-check
// THE CONTINENT THE FILM PULLS BACK TO, as the game's own map draws it: the player's own trace of Daggerfall's map where
// a game kept one on this machine (world/tamriel/tamrielBootCache.js latestTrace), its land and nine provinces smoothed
// between the picture's pixels; on a first visit, the owner's heightmap above its waterline and the authored rings'
// provinces. Heights are the heightmap's either way, and nothing of the game's files ships. One field on the picture
// grid (320 x 200 units, 15.36 km a unit), FIELD_PX texels a unit: the albedo with the height in alpha (0 the sea) and
// a mask of the provinces' borders. Pure and deterministic for its inputs; introLandscape.js uploads it.
import { CITIES, ISLANDS, PROVINCES, SEAS, landBounds, provinceRings } from '../../world/tamriel/tamrielGeography.js';
import { PICTURE_W, PICTURE_H, KM_PER_PIXEL, PIXELS_PER_PICTURE_UNIT } from '../../world/tamriel/tamrielFrame.js';
import { PROVINCE_OF_ID } from '../../world/tamriel/tamrielLand.js';
import { decodeRelief, RELIEF_SCALE } from '../../world/tamriel/tamrielRelief.js';
import { makeNoise, octaveNoise, INTRO_MAP_SEED } from './introMap.js';

/** Texels a picture unit, and the field's size. */
export const FIELD_PX = 4;
export const FIELD_W = PICTURE_W * FIELD_PX;
export const FIELD_H = PICTURE_H * FIELD_PX;
/** Metres a picture unit (KM_PER_PIXEL Bay pixels of 819.2 m, PIXELS_PER_PICTURE_UNIT of them). */
export const UNIT_M = KM_PER_PIXEL * PIXELS_PER_PICTURE_UNIT * 1000;
/** Metres of height a field byte stands for, before the film's exaggeration (255 is the highest peak, ~7.1 km). */
export const BYTE_M = 28;
/** The lowest land byte - the sea is 0, and the renderer's shore is between. */
export const SHORE = 6;
/** The Imperial City on the picture grid - the Imperial Province's seat, the geography's own point, so the film's city
 *  is where the map's is. */
const IMPERIAL_SEAT = /** @type {{ name: string, at: number[] }} */ (
  CITIES.find((c) => c.province === 'Imperial' && c.capital)
);
export const IMPERIAL_CITY_AT = Object.freeze([...IMPERIAL_SEAT.at]);
/** The ground the film's own city stands on is flattened this far round it (units): the local pass's land. */
export const CITY_FLAT_UNITS = 2.4;

/** A picture-grid point in the film's metres: x east, z south, the Imperial City's middle at the origin. */
export const pictureToFilm = (px, py) => [(px - IMPERIAL_CITY_AT[0]) * UNIT_M, (py - IMPERIAL_CITY_AT[1]) * UNIT_M];

/** The heightmap's waterline in its cells: its sea and its shelf stand under it. */
export const RELIEF_SEA = 10;
/** Field bytes a heightmap byte above the waterline stands for (its highest, 175, near the field's top). */
const RELIEF_GAIN = 1.35;
/** Without a trace: land within BORDER_SLACK units of a ring's border is the terrain's to settle, and a step costs more
 *  the higher it climbs ((height over the waterline / RIDGE_COST) squared), so a border bends onto a ridge. */
const BORDER_SLACK = 6,
  RIDGE_COST = 25;

/** A sea's name moves at most SEA_REACH units over its own water to open water: the clearance it seeks (units from any
 *  shore) is worth no more than SEA_OPEN, and each unit it moves costs SEA_PULL of it. */
const SEA_REACH = 14,
  SEA_OPEN = 6,
  SEA_PULL = 0.15;
/** A word's footprint on the map at the film's last frame, in units: a letter's width (spacing in) for a sea's and a
 *  province's name, half a sea's line, and the height a sea's name keeps between its middle and a province's. A sea's
 *  name takes the spot where its footprint covers no land and no province's name before any other. */
export const SEA_LETTER = 3.2,
  PROVINCE_LETTER = 5.4,
  SEA_HALF_HEIGHT = 2,
  WORD_GAP = 7;

/** Whether a trace is one the field can draw: the picture's own grid, its land and its provinces. @param {any} t */
export const isPictureTrace = (t) =>
  !!t &&
  t.w === PICTURE_W &&
  t.h === PICTURE_H &&
  t.land?.length === PICTURE_W * PICTURE_H &&
  t.province?.length === t.land.length;

/** EACH PROVINCE'S LAND, by the lore of Daggerfall's day: its open ground, its woods, its dry country and its uplands
 *  (each an [r, g, b]); `wood` how much of it is forest (the canopy noise's threshold, 0 none to 1 all), `dry` where
 *  its dry country lies - a direction on the picture grid [x, y] and how far it reaches (0 none), and `marsh` its
 *  share of standing water. Hammerfell's Alik'r inland and green by the Bay; Skyrim's tundra and pine; Morrowind's ash,
 *  greener to the south-east; the Imperial Province's Nibenay grass ringed by forest; Black Marsh's fen; Elsweyr's
 *  badlands to the north and jungle to the south; Valenwood's unbroken wood; Sumurset's fields. */
export const PROVINCE_LAND = Object.freeze({
  HighRock: Object.freeze({
    open: [92, 116, 62],
    wood: 0.45,
    woods: [48, 76, 40],
    drylands: [116, 112, 74],
    dry: [0, -1, 0.25],
    high: [104, 100, 78],
    marsh: 0,
  }),
  Hammerfell: Object.freeze({
    open: [140, 132, 88],
    wood: 0.12,
    woods: [74, 92, 50],
    drylands: [182, 158, 114],
    dry: [-0.3, 1, 0.9],
    high: [156, 120, 84],
    marsh: 0,
  }),
  Skyrim: Object.freeze({
    open: [110, 116, 96],
    wood: 0.5,
    woods: [46, 66, 52],
    drylands: [150, 150, 140],
    dry: [0, -1, 0.55],
    high: [128, 128, 122],
    marsh: 0,
  }),
  Morrowind: Object.freeze({
    open: [112, 98, 80],
    wood: 0.25,
    woods: [74, 84, 56],
    drylands: [92, 80, 70],
    dry: [-1, -0.4, 0.7],
    high: [86, 72, 64],
    marsh: 0.04,
  }),
  Imperial: Object.freeze({
    open: [96, 132, 64],
    wood: 0.42,
    woods: [40, 82, 40],
    drylands: [128, 132, 78],
    dry: [-1, 0.2, 0.3],
    high: [96, 104, 70],
    marsh: 0.02,
  }),
  BlackMarsh: Object.freeze({
    open: [70, 88, 50],
    wood: 0.6,
    woods: [40, 60, 36],
    drylands: [86, 90, 58],
    dry: [0, -1, 0.2],
    high: [74, 82, 56],
    marsh: 0.2,
  }),
  Elsweyr: Object.freeze({
    open: [150, 138, 88],
    wood: 0.25,
    woods: [62, 96, 44],
    drylands: [170, 128, 86],
    dry: [0, -1, 0.95],
    high: [160, 110, 76],
    marsh: 0,
  }),
  Valenwood: Object.freeze({
    open: [62, 104, 46],
    wood: 0.82,
    woods: [30, 70, 30],
    drylands: [92, 112, 58],
    dry: [0, 0, 0],
    high: [70, 96, 54],
    marsh: 0.03,
  }),
  Sumurset: Object.freeze({
    open: [124, 150, 78],
    wood: 0.3,
    woods: [58, 98, 52],
    drylands: [186, 170, 112],
    dry: [1, 0, 0.35],
    high: [190, 188, 176],
    marsh: 0,
  }),
});
const clamp01 = (v) => (v < 0 ? 0 : v > 1 ? 1 : v);
const smooth = (a, b, v) => {
  const k = clamp01((v - a) / (b - a));
  return k * k * (3 - 2 * k);
};

/** Even-odd scanline fill of one ring (picture units) into `out`, `value` where it covers a texel's centre. */
export function fillRing(out, w, h, ring, value, px = FIELD_PX) {
  const xs = [];
  for (let y = 0; y < h; y++) {
    const cy = (y + 0.5) / px;
    xs.length = 0;
    for (let i = 0, j = ring.length - 1; i < ring.length; j = i++) {
      const a = ring[i],
        b = ring[j];
      if (a.y > cy !== b.y > cy) xs.push(a.x + ((cy - a.y) * (b.x - a.x)) / (b.y - a.y));
    }
    xs.sort((p, q) => p - q);
    for (let k = 0; k + 1 < xs.length; k += 2) {
      const x0 = Math.max(0, Math.ceil(xs[k] * px - 0.5)),
        x1 = Math.min(w - 1, Math.floor(xs[k + 1] * px - 0.5));
      for (let x = x0; x <= x1; x++) out[y * w + x] = value;
    }
  }
}

/** Two-pass chamfer distance (texels, 1 and sqrt 2) from every texel to the nearest `seed` texel, carrying the seed's
 *  index - the nearest land's province for a sea texel the Bay's own shape makes land. */
function chamfer(seed, w, h) {
  const d = new Float32Array(w * h),
    near = new Int32Array(w * h);
  for (let i = 0; i < d.length; i++) {
    d[i] = seed[i] ? 0 : 1e9;
    near[i] = seed[i] ? i : -1;
  }
  const R = Math.SQRT2;
  const relax = (i, j, c) => {
    if (d[j] + c < d[i]) {
      d[i] = d[j] + c;
      near[i] = near[j];
    }
  };
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const i = y * w + x;
      if (x > 0) relax(i, i - 1, 1);
      if (y > 0) {
        relax(i, i - w, 1);
        if (x > 0) relax(i, i - w - 1, R);
        if (x < w - 1) relax(i, i - w + 1, R);
      }
    }
  for (let y = h - 1; y >= 0; y--)
    for (let x = w - 1; x >= 0; x--) {
      const i = y * w + x;
      if (x < w - 1) relax(i, i + 1, 1);
      if (y < h - 1) {
        relax(i, i + w, 1);
        if (x < w - 1) relax(i, i + w + 1, R);
        if (x > 0) relax(i, i + w - 1, R);
      }
    }
  return { d, near };
}

/** A separable box blur of an RGB field over `mask` texels (land), radius r - the provinces' grounds run into each
 *  other over a few kilometres instead of meeting at a ruled line. */
function blurRgb(rgb, mask, w, h, r) {
  const tmp = new Float32Array(rgb.length),
    out = new Float32Array(rgb.length);
  const pass = (src, dst, horizontal) => {
    for (let a = 0; a < (horizontal ? h : w); a++) {
      const n = horizontal ? w : h;
      const sum = [0, 0, 0];
      let cnt = 0;
      const at = (b) => (horizontal ? a * w + b : b * w + a);
      for (let b = 0; b < Math.min(n, r); b++) {
        const i = at(b);
        if (mask[i]) {
          sum[0] += src[i * 3];
          sum[1] += src[i * 3 + 1];
          sum[2] += src[i * 3 + 2];
          cnt++;
        }
      }
      for (let b = 0; b < n; b++) {
        const add = b + r,
          sub = b - r - 1;
        if (add < n) {
          const i = at(add);
          if (mask[i]) {
            sum[0] += src[i * 3];
            sum[1] += src[i * 3 + 1];
            sum[2] += src[i * 3 + 2];
            cnt++;
          }
        }
        if (sub >= 0) {
          const i = at(sub);
          if (mask[i]) {
            sum[0] -= src[i * 3];
            sum[1] -= src[i * 3 + 1];
            sum[2] -= src[i * 3 + 2];
            cnt--;
          }
        }
        const i = at(b);
        if (cnt > 0) {
          dst[i * 3] = sum[0] / cnt;
          dst[i * 3 + 1] = sum[1] / cnt;
          dst[i * 3 + 2] = sum[2] / cnt;
        } else {
          dst[i * 3] = src[i * 3];
          dst[i * 3 + 1] = src[i * 3 + 1];
          dst[i * 3 + 2] = src[i * 3 + 2];
        }
      }
    }
  };
  pass(rgb, tmp, true);
  pass(tmp, out, false);
  return out;
}

/** The signed distance over a cell mask (cells, + on land): a land cell's to the nearest sea cell less half a cell, a
 *  sea cell's to the nearest land cell less half - so the coast runs half way between the two cells' centres - and the
 *  nearest land cell of every cell. */
function signedField(mask, cols, rows) {
  const sea = new Uint8Array(mask.length);
  for (let i = 0; i < mask.length; i++) sea[i] = mask[i] ? 0 : 1;
  const toSea = chamfer(sea, cols, rows),
    toLand = chamfer(mask, cols, rows);
  const signed = new Float32Array(mask.length);
  for (let i = 0; i < mask.length; i++) signed[i] = mask[i] ? toSea.d[i] - 0.5 : 0.5 - toLand.d[i];
  return { signed, nearLand: toLand.near };
}
/** Bilinear read of a cell field at (x, y) in cells (a cell's centre at its index + 0.5), clamped at the edges. */
function sampleCells(field, cols, rows, x, y) {
  const fx = Math.min(cols - 1, Math.max(0, x - 0.5)),
    fy = Math.min(rows - 1, Math.max(0, y - 0.5));
  const x0 = Math.floor(fx),
    y0 = Math.floor(fy),
    x1 = Math.min(cols - 1, x0 + 1),
    y1 = Math.min(rows - 1, y0 + 1),
    across = fx - x0,
    down = fy - y0;
  const top = field[y0 * cols + x0] * (1 - across) + field[y0 * cols + x1] * across,
    bottom = field[y1 * cols + x0] * (1 - across) + field[y1 * cols + x1] * across;
  return top * (1 - down) + bottom * down;
}

/** The land and the provinces from the player's trace: the coast's signed distance (units) and each texel's province
 *  index + 1 - one province where the four picture pixels about a texel agree, else the one whose own signed field
 *  stands highest there, so the borders run smooth between pixels as the coasts do. */
function tracedLand(trace, width, height, perUnit, keyIndex) {
  const cols = trace.w,
    rows = trace.h;
  const coast = signedField(trace.land, cols, rows);
  const fieldId = new Uint8Array(16);
  for (const [id, key] of Object.entries(PROVINCE_OF_ID)) fieldId[Number(id)] = keyIndex.get(key) ?? 0;
  const own = new Map();
  for (let id = 1; id < 16; id++) {
    if (!fieldId[id]) continue;
    const mask = new Uint8Array(cols * rows);
    let n = 0;
    for (let i = 0; i < mask.length; i++)
      if (trace.land[i] && trace.province[i] === id) {
        mask[i] = 1;
        n++;
      }
    if (n) own.set(id, signedField(mask, cols, rows).signed);
  }
  const signed = new Float32Array(width * height),
    province = new Uint8Array(width * height);
  const cell = (col, row) => Math.min(rows - 1, row) * cols + Math.min(cols - 1, col);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const i = y * width + x,
        unitX = (x + 0.5) / perUnit,
        unitY = (y + 0.5) / perUnit;
      signed[i] = sampleCells(coast.signed, cols, rows, unitX, unitY);
      const col = Math.max(0, Math.floor(unitX - 0.5)),
        row = Math.max(0, Math.floor(unitY - 0.5));
      const ids = new Set();
      for (const j of [cell(col, row), cell(col + 1, row), cell(col, row + 1), cell(col + 1, row + 1)])
        if (trace.land[j] && fieldId[trace.province[j]]) ids.add(trace.province[j]);
      let best = 0;
      if (ids.size === 1) best = [...ids][0];
      else if (ids.size > 1) {
        let highest = -Infinity;
        for (const id of ids) {
          const value = sampleCells(own.get(id), cols, rows, unitX, unitY);
          if (value > highest) {
            highest = value;
            best = id;
          }
        }
      } else {
        const near = coast.nearLand[cell(Math.floor(unitX), Math.floor(unitY))];
        best = near >= 0 ? trace.province[near] : 0;
      }
      province[i] = fieldId[best] || 0;
    }
  return { signed, province };
}

/** Each land cell's province, spread from the cells the authored rings cover across land alone (8-way, Dijkstra): a cell
 *  takes the province that reaches it first over land, so a border falls at a neck of land and not on a straight line
 *  between two rings across a bay. 0 for land no ring's land reaches (an island outside every ring). */
function spreadOverLand(mask, seeds, cols, rows, cost = null) {
  const out = new Uint8Array(mask.length),
    dist = new Float64Array(mask.length).fill(Infinity);
  /** @type {Array<[number, number]>} a binary heap of [distance, cell] */
  const heap = [];
  const push = (distance, i) => {
    heap.push([distance, i]);
    for (let k = heap.length - 1; k > 0;) {
      const parent = (k - 1) >> 1;
      if (heap[parent][0] <= heap[k][0]) break;
      [heap[parent], heap[k]] = [heap[k], heap[parent]];
      k = parent;
    }
  };
  const pop = () => {
    const first = heap[0],
      last = heap.pop();
    if (heap.length && last) {
      heap[0] = last;
      for (let k = 0; ;) {
        const left = k * 2 + 1,
          right = left + 1;
        let least = k;
        if (left < heap.length && heap[left][0] < heap[least][0]) least = left;
        if (right < heap.length && heap[right][0] < heap[least][0]) least = right;
        if (least === k) break;
        [heap[least], heap[k]] = [heap[k], heap[least]];
        k = least;
      }
    }
    return first;
  };
  for (let i = 0; i < mask.length; i++)
    if (mask[i] && seeds[i]) {
      dist[i] = 0;
      out[i] = seeds[i];
      push(0, i);
    }
  while (heap.length) {
    const [distance, i] = pop();
    if (distance > dist[i]) continue;
    const col = i % cols,
      row = (i - col) / cols;
    for (let dy = -1; dy <= 1; dy++)
      for (let dx = -1; dx <= 1; dx++) {
        if (!dx && !dy) continue;
        const nextCol = col + dx,
          nextRow = row + dy;
        if (nextCol < 0 || nextRow < 0 || nextCol >= cols || nextRow >= rows) continue;
        const j = nextRow * cols + nextCol,
          further = distance + (dx && dy ? Math.SQRT2 : 1) * (cost ? (cost[i] + cost[j]) / 2 : 1);
        if (mask[j] && further < dist[j]) {
          dist[j] = further;
          out[j] = out[i];
          push(further, j);
        }
      }
  }
  return out;
}

/** Each land cell's connected land (8-way), numbered from 1, and the number of the largest: the mainland. */
function landBodies(mask, cols, rows) {
  const body = new Int32Array(mask.length),
    stack = [];
  let count = 0,
    mainland = 0,
    mainlandSize = 0;
  for (let start = 0; start < mask.length; start++) {
    if (!mask[start] || body[start]) continue;
    body[start] = ++count;
    stack.push(start);
    let size = 0;
    while (stack.length) {
      const i = stack.pop() ?? 0,
        col = i % cols,
        row = (i - col) / cols;
      size++;
      for (let dy = -1; dy <= 1; dy++)
        for (let dx = -1; dx <= 1; dx++) {
          const nextCol = col + dx,
            nextRow = row + dy,
            j = nextRow * cols + nextCol;
          if (nextCol < 0 || nextRow < 0 || nextCol >= cols || nextRow >= rows || !mask[j] || body[j]) continue;
          body[j] = count;
          stack.push(j);
        }
    }
    if (size > mainlandSize) [mainland, mainlandSize] = [count, size];
  }
  return { body, mainland };
}

/** The land without a trace: the heightmap above its waterline (two cells a unit), and the authored rings' provinces
 *  spread over it (spreadOverLand). The mainland takes every ring's word; an island only an island ring's (ISLANDS), as
 *  the heightmap's coasts are not the rings' and a mainland ring can reach over a strait onto an island. Land no ring
 *  names takes the province of the nearest land one does. */
function reliefLand(cells, width, height, perUnit, rings) {
  const scale = RELIEF_SCALE,
    cols = PICTURE_W * scale,
    rows = PICTURE_H * scale;
  const mask = new Uint8Array(cols * rows);
  for (let i = 0; i < mask.length; i++) mask[i] = cells[i] >= RELIEF_SEA ? 1 : 0;
  const coast = signedField(mask, cols, rows);
  const islandRings = new Set(Object.values(ISLANDS));
  const ringId = new Uint8Array(width * height),
    islandId = new Uint8Array(width * height);
  rings.forEach((ring, k) => {
    ring.rings.forEach((outline, n) => {
      fillRing(ringId, width, height, outline, k + 1, perUnit);
      if (islandRings.has(PROVINCES[k].rings[n])) fillRing(islandId, width, height, outline, k + 1, perUnit);
    });
  });
  const texelOf = (col, row) =>
    Math.min(height - 1, Math.floor(((row + 0.5) / scale) * perUnit)) * width +
    Math.min(width - 1, Math.floor(((col + 0.5) / scale) * perUnit));
  const { body, mainland } = landBodies(mask, cols, rows);
  const seeds = new Uint8Array(cols * rows);
  for (let row = 0; row < rows; row++)
    for (let col = 0; col < cols; col++) {
      const i = row * cols + col;
      if (mask[i]) seeds[i] = (body[i] === mainland ? ringId : islandId)[texelOf(col, row)];
    }
  // the borders' slack: land within BORDER_SLACK of a border is the terrain's to settle - a front climbs slowly, so two
  // meet on the ridge between them and not on the rings' straight line
  const atBorder = new Uint8Array(cols * rows);
  for (let row = 0; row < rows; row++)
    for (let col = 0; col < cols - 1; col++) {
      const i = row * cols + col;
      for (const j of [i + 1, i + cols])
        if (j < seeds.length && seeds[i] && seeds[j] && seeds[i] !== seeds[j]) atBorder[i] = atBorder[j] = 1;
    }
  const fromBorder = chamfer(atBorder, cols, rows).d;
  for (let i = 0; i < seeds.length; i++) if (fromBorder[i] < BORDER_SLACK * scale) seeds[i] = 0;
  const climb = new Float32Array(cols * rows);
  for (let i = 0; i < climb.length; i++) climb[i] = 1 + (Math.max(0, cells[i] - RELIEF_SEA) / RIDGE_COST) ** 2;
  const spread = spreadOverLand(mask, seeds, cols, rows, climb);
  const named = chamfer(spread, cols, rows).near;
  const signed = new Float32Array(width * height),
    province = new Uint8Array(width * height);
  for (let y = 0; y < height; y++)
    for (let x = 0; x < width; x++) {
      const i = y * width + x,
        cellX = ((x + 0.5) / perUnit) * scale,
        cellY = ((y + 0.5) / perUnit) * scale;
      signed[i] = sampleCells(coast.signed, cols, rows, cellX, cellY) / scale;
      const nearest = named[Math.min(rows - 1, Math.floor(cellY)) * cols + Math.min(cols - 1, Math.floor(cellX))];
      province[i] = nearest >= 0 ? spread[nearest] : ringId[i];
    }
  return { signed, province };
}

/** @typedef {ReadonlyArray<{ name: string, at: ReadonlyArray<number> }>} NamedWater */
/**
 * THE FIELD. Returns { w, h, rgba, border, province, labels, traced } - `rgba` the albedo with the height in alpha (0 the
 * sea, SHORE and up the land), `border` 0..255 where two provinces meet, `province` each texel's province index + 1 (0 the
 * sea), `labels` the map's words placed on this land (fieldLabels), `traced` whether the land is the player's trace.
 * @param {{ w?: number, h?: number, seed?: number, trace?: any, relief?: Uint8Array | null, namedWaters?: NamedWater }} [o]
 *  `relief` the shipped heightmap's cells (shippedRelief), `namedWaters` where the game names its waters (fieldLabels)
 */
export function buildTamrielField({
  w = FIELD_W,
  h = FIELD_H,
  seed = INTRO_MAP_SEED,
  trace = null,
  relief = null,
  namedWaters = [],
} = {}) {
  if (relief?.length !== PICTURE_W * RELIEF_SCALE * PICTURE_H * RELIEF_SCALE)
    throw new Error('the field needs the heightmap’s cells');
  const px = w / PICTURE_W;
  const rings = provinceRings();
  const keyIndex = new Map(rings.map((p, k) => [p.key, k + 1]));
  const traced = isPictureTrace(trace);
  const shipped = relief;
  // the heights: the trace's own cells (the heightmap masked by its land) where it carries them, else the shipped cells
  const cells = traced && trace.relief?.length === shipped.length ? trace.relief : shipped;
  const land0 = traced ? tracedLand(trace, w, h, px, keyIndex) : reliefLand(shipped, w, h, px, rings);
  const coastN = makeNoise(seed ^ 0x7a31),
    hillN = makeNoise(seed ^ 0x9e37),
    tintN = makeNoise(seed ^ 0x2545);
  const sd = new Float32Array(w * h),
    prov = land0.province;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const i = y * w + x,
        ux = (x + 0.5) / px,
        uy = (y + 0.5) / px;
      let s = land0.signed[i];
      // a fret below the map's own pixel: coves and headlands a few kilometres across, strongest at the shore
      if (Math.abs(s) < 3) {
        const near = Math.exp(-Math.abs(s) * 1.2);
        s +=
          (octaveNoise(coastN, ux * 0.9, uy * 0.9, 3) - 0.5) * 0.7 * near +
          (octaveNoise(coastN, ux * 2.6, uy * 2.6, 2) - 0.5) * 0.3 * near;
      }
      sd[i] = s;
    }

  // the ground's colour by province - its open land, its woods and its dry country by its own noise - run together at
  // the borders, so a province is a country and not a flat swatch
  const woodN = makeNoise(seed ^ 0x3c6e),
    dryN = makeNoise(seed ^ 0x1f83),
    marshN = makeNoise(seed ^ 0x6b21);
  const raw = new Float32Array(w * h * 3),
    landNow = new Uint8Array(w * h),
    marsh = new Uint8Array(w * h);
  const bounds = rings.map((p) => {
    let x0 = Infinity,
      y0 = Infinity,
      x1 = -Infinity,
      y1 = -Infinity;
    for (const r of p.rings)
      for (const q of r) {
        x0 = Math.min(x0, q.x);
        y0 = Math.min(y0, q.y);
        x1 = Math.max(x1, q.x);
        y1 = Math.max(y1, q.y);
      }
    return { cx: (x0 + x1) / 2, cy: (y0 + y1) / 2, rx: (x1 - x0) / 2 || 1, ry: (y1 - y0) / 2 || 1 };
  });
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const i = y * w + x,
        ux = (x + 0.5) / px,
        uy = (y + 0.5) / px;
      landNow[i] = sd[i] > 0 ? 1 : 0;
      const k = (prov[i] || 1) - 1,
        L = PROVINCE_LAND[rings[k].key],
        bb = bounds[k];
      // the dry country: toward the province's side its `dry` names, broken by noise
      const along = ((ux - bb.cx) / bb.rx) * L.dry[0] + ((uy - bb.cy) / bb.ry) * L.dry[1];
      const dry = L.dry[2] * smooth(-0.4, 0.8, along + (octaveNoise(dryN, ux * 0.12, uy * 0.12, 3) - 0.5) * 1.2);
      const wood = smooth(0.08, 0.0, octaveNoise(woodN, ux * 0.3, uy * 0.3, 4) - (1 - L.wood) * 0.9 - 0.08) * (1 - dry);
      if (L.marsh > 0 && sd[i] > 0.6 && octaveNoise(marshN, ux * 1.4, uy * 1.4, 3) > 1 - L.marsh * 1.6) marsh[i] = 1;
      for (let c = 0; c < 3; c++)
        raw[i * 3 + c] = L.open[c] + (L.drylands[c] - L.open[c]) * dry + (L.woods[c] - L.open[c]) * wood;
    }
  const ground = blurRgb(raw, landNow, w, h, Math.max(1, Math.round(px * 1.5)));

  const rgba = new Uint8Array(w * h * 4),
    border = new Uint8Array(w * h);
  const [icx, icy] = IMPERIAL_CITY_AT;
  const reliefCols = PICTURE_W * RELIEF_SCALE,
    reliefRows = PICTURE_H * RELIEF_SCALE;
  for (let y = 0; y < h; y++)
    for (let x = 0; x < w; x++) {
      const i = y * w + x,
        ux = (x + 0.5) / px,
        uy = (y + 0.5) / px,
        s = sd[i];
      if (s <= 0 || marsh[i]) {
        // the sea: shallows over the shelf, the deep beyond; a fen's pools the shallows' own
        const deep = s > 0 ? 0 : clamp01(-s / 4);
        rgba[i * 4] = 18 + (1 - deep) * 34;
        rgba[i * 4 + 1] = 46 + (1 - deep) * 52;
        rgba[i * 4 + 2] = 70 + (1 - deep) * 44;
        rgba[i * 4 + 3] = 0;
        continue;
      }
      const inland = clamp01(s / 7);
      // the heightmap's own height above its waterline, a grain of hills under it
      const relief = sampleCells(cells, reliefCols, reliefRows, ux * RELIEF_SCALE, uy * RELIEF_SCALE);
      const hills = octaveNoise(hillN, ux * 0.35, uy * 0.35, 4);
      let z = SHORE + Math.max(0, relief - (RELIEF_SEA - 1)) * RELIEF_GAIN + (hills - 0.3) * 10 * inland;
      z = Math.max(SHORE + 2 * clamp01(s), z);
      // the film's own city stands on flat ground of its own (the local pass); the continent sinks to meet it
      const dc = Math.hypot(ux - icx, uy - icy);
      z += (SHORE + 2 - z) * (1 - smooth(CITY_FLAT_UNITS * 0.6, CITY_FLAT_UNITS * 1.6, dc));
      const zb = Math.max(SHORE, Math.min(255, Math.round(z)));
      // colour: the province's ground, its uplands, rock, then snow; a strand at the shore; a grain so no band is a contour
      const key = rings[(prov[i] || 1) - 1].key,
        hi = PROVINCE_LAND[key].high;
      const upl = smooth(44, 112, zb),
        rock = smooth(110, 170, zb);
      // the snow: Skyrim's lowest and its north coast white, High Rock's peaks, Morrowind's only on the highest
      const snowLine =
        key === 'Skyrim' ? 128 - 60 * smooth(40, 18, uy) : key === 'HighRock' ? 150 : key === 'Morrowind' ? 220 : 176;
      const snow = smooth(snowLine, snowLine + 30, zb + (tintN(ux * 3, uy * 3) - 0.5) * 30);
      // the canopy's grain: a forest is a speckle of crowns and clearings, never a flat green
      const tint = (octaveNoise(tintN, ux * 0.6, uy * 0.6, 3) - 0.5) * 0.18 + (tintN(ux * 7.3, uy * 7.3) - 0.5) * 0.12;
      let r = ground[i * 3] + (hi[0] - ground[i * 3]) * upl,
        g = ground[i * 3 + 1] + (hi[1] - ground[i * 3 + 1]) * upl,
        b = ground[i * 3 + 2] + (hi[2] - ground[i * 3 + 2]) * upl;
      r += (118 - r) * rock;
      g += (110 - g) * rock;
      b += (100 - b) * rock;
      r += (226 - r) * snow;
      g += (230 - g) * snow;
      b += (236 - b) * snow;
      const strand = 1 - smooth(0.05, 0.35, s);
      r += (172 - r) * strand * 0.7;
      g += (158 - g) * strand * 0.7;
      b += (120 - b) * strand * 0.7;
      rgba[i * 4] = Math.max(0, Math.min(255, Math.round(r * (1 + tint))));
      rgba[i * 4 + 1] = Math.max(0, Math.min(255, Math.round(g * (1 + tint))));
      rgba[i * 4 + 2] = Math.max(0, Math.min(255, Math.round(b * (1 + tint * 0.8))));
      rgba[i * 4 + 3] = zb;
    }
  // the borders: a texel of land whose province differs from a neighbour's on land
  for (let y = 1; y < h - 1; y++)
    for (let x = 1; x < w - 1; x++) {
      const i = y * w + x;
      if (!landNow[i]) continue;
      const p = prov[i];
      if ((landNow[i + 1] && prov[i + 1] !== p) || (landNow[i + w] && prov[i + w] !== p)) {
        border[i] = 255;
        border[i + 1] = Math.max(border[i + 1], 120);
        border[i + w] = Math.max(border[i + w], 120);
      }
    }
  for (let i = 0; i < w * h; i++) if (!landNow[i]) prov[i] = 0;
  return { w, h, rgba, border, province: prov, labels: fieldLabels(prov, w, h, px, namedWaters), traced };
}

/**
 * THE MAP'S WORDS ON A FIELD, in INTRO_MAP_LABELS' order: each province's name at the point of its land farthest from
 * its edges (where the game's own map hangs one), its authored point where it has no land; a sea's where the game names
 * it (`namedWaters`) or at its authored point, moved over its own water to the most open point near it; the Imperial City at
 * its seat.
 * @param {NamedWater} [namedWaters]
 */
export function fieldLabels(province, width, height, perUnit = width / PICTURE_W, namedWaters = []) {
  const cols = PICTURE_W,
    rows = PICTURE_H;
  const unit = new Uint8Array(cols * rows);
  for (let row = 0; row < rows; row++)
    for (let col = 0; col < cols; col++)
      unit[row * cols + col] =
        province[
          Math.min(height - 1, Math.floor((row + 0.5) * perUnit)) * width +
            Math.min(width - 1, Math.floor((col + 0.5) * perUnit))
        ];
  const middles = PROVINCES.map((entry, k) => {
    const outside = new Uint8Array(cols * rows);
    let n = 0;
    for (let i = 0; i < unit.length; i++)
      if (unit[i] === k + 1) n++;
      else outside[i] = 1;
    if (!n) return [...entry.label];
    const inside = chamfer(outside, cols, rows).d;
    let best = -1;
    for (let i = 0; i < inside.length; i++) if (unit[i] === k + 1 && (best < 0 || inside[i] > inside[best])) best = i;
    return [(best % cols) + 0.5, Math.floor(best / cols) + 0.5];
  });
  const landUnit = new Uint8Array(cols * rows);
  for (let i = 0; i < unit.length; i++) landUnit[i] = unit[i] ? 1 : 0;
  const toLand = chamfer(landUnit, cols, rows).d;
  const atSea = (col, row) => col >= 0 && row >= 0 && col < cols && row < rows && !landUnit[row * cols + col];
  const provinceWords = PROVINCES.map((entry, k) => ({
    x: middles[k][0],
    y: middles[k][1],
    half: (entry.name.length * PROVINCE_LETTER) / 2,
  }));
  // what a sea's name centred on a cell would cover: land cells under it, and the provinces' names it meets
  const covered = (col, row, half) => {
    let n = 0;
    for (let y = Math.ceil(row - SEA_HALF_HEIGHT); y <= row + SEA_HALF_HEIGHT; y++)
      for (let x = Math.ceil(col - half); x <= col + half; x++)
        if (x >= 0 && y >= 0 && x < cols && y < rows && landUnit[y * cols + x]) n++;
    for (const word of provinceWords)
      if (Math.abs(word.x - col - 0.5) < word.half + half && Math.abs(word.y - row - 0.5) < WORD_GAP) n += 1000;
    return n;
  };
  const seaAt = SEAS.map((sea) => {
    // where the game names this water on its own map, else the geography's point
    const own = namedWaters.find((water) => water.name === sea.name)?.at ?? sea.at;
    let col = Math.floor(own[0]),
      row = Math.floor(own[1]);
    // a sea named on this map's land takes the nearest water
    for (let ring = 1; !atSea(col, row) && ring < 40; ring++) {
      let best = null;
      for (let dy = -ring; dy <= ring; dy++)
        for (let dx = -ring; dx <= ring; dx++)
          if (
            Math.max(Math.abs(dx), Math.abs(dy)) === ring &&
            atSea(col + dx, row + dy) &&
            (!best || dx * dx + dy * dy < best[2])
          )
            best = [col + dx, row + dy, dx * dx + dy * dy];
      if (best) [col, row] = best;
    }
    if (!atSea(col, row)) return [...own];
    // then its water's most open point near it whose name covers nothing, never across land: an inland sea's name
    // stays on its own water
    const half = (sea.name.length * SEA_LETTER) / 2;
    const seen = new Set([row * cols + col]),
      queue = [[col, row]];
    let best = [col, row],
      bestScore = -Infinity;
    while (queue.length) {
      const [c, r] = queue.pop();
      const away = Math.hypot(c - col, r - row);
      const score = Math.min(toLand[r * cols + c], SEA_OPEN) - away * SEA_PULL - covered(c, r, half) * SEA_OPEN;
      if (score > bestScore) {
        bestScore = score;
        best = [c, r];
      }
      for (const [nextCol, nextRow] of [
        [c + 1, r],
        [c - 1, r],
        [c, r + 1],
        [c, r - 1],
      ]) {
        const k = nextRow * cols + nextCol;
        if (atSea(nextCol, nextRow) && !seen.has(k) && Math.hypot(nextCol - col, nextRow - row) <= SEA_REACH) {
          seen.add(k);
          queue.push([nextCol, nextRow]);
        }
      }
    }
    return [best[0] + 0.5, best[1] + 0.5];
  });
  return [
    ...PROVINCES.map((entry, k) => ({ kind: 'province', name: entry.name, at: middles[k] })),
    ...SEAS.map((sea, k) => ({ kind: 'sea', name: sea.name, at: seaAt[k] })),
    { kind: 'capital', name: IMPERIAL_SEAT.name, at: [...IMPERIAL_CITY_AT] },
  ];
}

/** The shipped heightmap's cells. Its data module is its own chunk, fetched here - never on the page's first load. */
export async function shippedRelief() {
  const { RELIEF_DATA } = await import('../../world/tamriel/tamrielReliefData.js');
  return decodeRelief(RELIEF_DATA);
}
/** The field on a trace (or none), with the shipped heightmap's cells and the game's named waters. @param {any} [trace] */
export async function loadTamrielField(trace = null) {
  const [relief, { NAMED_WATERS }] = await Promise.all([
    shippedRelief(),
    import('../../world/tamriel/tamrielWaters.js'),
  ]);
  return buildTamrielField({ trace, relief, namedWaters: NAMED_WATERS });
}

/** The field's albedo at a picture-grid point (nearest texel) - the local pass's far ground fades into it. */
export function fieldColourAt(field, ux, uy) {
  const px = field.w / PICTURE_W;
  const x = Math.max(0, Math.min(field.w - 1, Math.floor(ux * px))),
    y = Math.max(0, Math.min(field.h - 1, Math.floor(uy * px)));
  const i = (y * field.w + x) * 4;
  return [field.rgba[i], field.rgba[i + 1], field.rgba[i + 2]];
}

/** THE MAP'S WORDS, where they sit: the nine provinces at their labels, the seas, and the Imperial City - every name
 *  the geography's own (no word of the film's), each with the picture point it is drawn over. */
export const INTRO_MAP_LABELS = Object.freeze([
  ...PROVINCES.map((p) => Object.freeze({ kind: 'province', name: p.name, at: Object.freeze([...p.label]) })),
  ...SEAS.map((s) => Object.freeze({ kind: 'sea', name: s.name, at: Object.freeze([...s.at]) })),
  Object.freeze({ kind: 'capital', name: IMPERIAL_SEAT.name, at: IMPERIAL_CITY_AT }),
]);

/** The middle of the authored land, in the film's metres - where the last frame looks. */
export function tamrielCentre() {
  const b = landBounds();
  return pictureToFilm((b.x0 + b.x1) / 2, (b.y0 + b.y1) / 2);
}
/** The authored land's width, metres - the last frame holds all of it. */
export function tamrielSpan() {
  const b = landBounds();
  return [(b.x1 - b.x0) * UNIT_M, (b.y1 - b.y0) * UNIT_M];
}
/** The geography's other cities on the picture grid - the continent's shader stands a speck of town on each. */
export const CITY_POINTS = Object.freeze(
  CITIES.filter((c) => c !== IMPERIAL_SEAT).map((c) => Object.freeze([...c.at])),
);
