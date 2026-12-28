// @ts-check
// CYRODIIL'S TIERED GROUND: the province's mask (wildMask.js), whose tiers (cyrodiilTiers.js) lie round the Imperial City.
// Every map pixel the world's grid puts in the Imperial Province (worldGrid.js theatreAt, theatre 9) and the water the
// province holds, on a grid of CYRODIIL_CELL_PX-pixel cells that keep their pixels. The border is the player's own traced
// picture, so every client with the same files cuts the same tiers. The mask is made in the idle job's steps or at the
// first ask, and kept while the trace and the fit stand. Online it waits for the trace: the authored shape differs from
// it, so a client without the trace would cut other halls than everyone else. Offline the authored shape stands in.
import { buildWildMask } from './wildMask.js';
import { drain } from '../../world/tamriel/tamrielLines.js';
import { CITIES } from '../../world/tamriel/tamrielGeography.js';
import { theatreAt } from '../../world/worldWide/worldGrid.js';
import {
  IMPERIAL_ID,
  isProvinceAt,
  provinceKeyAt,
  tamrielLandVersion,
  tamrielTrace,
} from '../../world/tamriel/tamrielLand.js';
import { isOnlinePage } from '../online/onlineLane.js';
import { inBay, tamrielFit, pictureToBay, bayToPicture, PICTURE_W, PICTURE_H } from '../../world/tamriel/tamrielFrame.js';

/** The province's theatre (world/worldWide/worldGrid.js: the Imperial Province, the picker's 9). */
export const CYRODIIL_THEATRE = IMPERIAL_ID;
/** A cell of the mask, map pixels a side. */
export const CYRODIIL_CELL_PX = 4;
/** How many pixels a step of the mask's build asks the province's law: a few milliseconds of an idle period. */
export const CYRODIIL_MASK_STEP_ASKS = 16384;

/**
 * The province's box in map pixels, off the picture: every picture unit whose middle is the Imperial Province's, widened
 * a unit each way (a sliver of the border under a unit's middle is inside it) - `{ x0, y0, x1, y1 }`, or null where the
 * picture holds no such province.
 */
export function cyrodiilBox() {
  return drain(boxSteps());
}

/** cyrodiilBox a band of the picture's rows a step, some CYRODIIL_MASK_STEP_ASKS pixels: the land's law makes the
 *  province's tiles as the rows first read them, so a landing's first reads are spread over the steps.
 *  @returns {Generator<undefined, { x0: number, y0: number, x1: number, y1: number }|null, unknown>} */
function* boxSteps() {
  const rows = Math.max(1, Math.floor(CYRODIIL_MASK_STEP_ASKS / PICTURE_W));
  let x0 = Infinity,
    y0 = Infinity,
    x1 = -Infinity,
    y1 = -Infinity;
  for (let py = 0; py < PICTURE_H; py++) {
    if (py > 0 && py % rows === 0) yield;
    for (let px = 0; px < PICTURE_W; px++) {
      if (!isProvinceAt(px + 0.5, py + 0.5, IMPERIAL_ID)) continue;
      if (px < x0) x0 = px;
      if (px > x1) x1 = px;
      if (py < y0) y0 = py;
      if (py > y1) y1 = py;
    }
  }
  if (x1 < x0) return null;
  const [ax, ay] = pictureToBay(x0 - 1, y0 - 1),
    [bx, by] = pictureToBay(x1 + 2, y1 + 2);
  return { x0: Math.floor(ax), y0: Math.floor(ay), x1: Math.ceil(bx), y1: Math.ceil(by) };
}

/** Is world map pixel (x, y) the Imperial Province's? */
export const inCyrodiil = (x, y) => theatreAt(Math.floor(x), Math.floor(y)) === CYRODIIL_THEATRE;
/** Is a whole map pixel in the province's theatre? theatreAt's answer against this one theatre, for the mask's walk.
 *  @param {number} x @param {number} y */
const isProvincePixel = (x, y) => {
  if (inBay(x, y)) return false;
  const [px, py] = bayToPicture(x + 0.5, y + 0.5);
  return isProvinceAt(px, py, IMPERIAL_ID);
};

/** How far (picture units) a water pixel looks along its row and its column for the province's land each side. */
export const PROVINCE_WATER_REACH = 12;
/**
 * THE PROVINCE'S OWN WATER - a map pixel whose picture pixel is water with the Imperial Province's land the nearest on
 * both its sides, west and east or north and south, within PROVINCE_WATER_REACH. Lake Rumare and the Niben join the sea
 * down the river, so without this the sea's edge would reach up the river to the Imperial City's isle and the city would
 * stand in the outer tier. Water is the land's own law's (provinceKeyAt's null), so the Waterfront canal's water, a picture
 * pixel of the province's land between its own, is the province's. The law is asked last: its fields are slow to make, and
 * few pixels have both banks.
 */
export function provinceWaterAt(x, y) {
  const trace = tamrielTrace();
  if (!trace) return false;
  const [qx, qy] = bayToPicture(x + 0.5, y + 0.5);
  const px = Math.floor(qx),
    py = Math.floor(qy),
    { w, h, land, province } = trace;
  if (px < 0 || py < 0 || px >= w || py >= h) return false;
  const bank = (dx, dy) => {
    for (let k = 1; k <= PROVINCE_WATER_REACH; k++) {
      const bx = px + dx * k,
        by = py + dy * k;
      if (bx < 0 || by < 0 || bx >= w || by >= h) return false;
      if (land[by * w + bx]) return province[by * w + bx] === IMPERIAL_ID;
    }
    return false;
  };
  const hasBothBanks = (bank(-1, 0) && bank(1, 0)) || (bank(0, -1) && bank(0, 1));
  return hasBothBanks && provinceKeyAt(qx, qy) === null;
}

let _mask = /** @type {any} */ (null);
let _key = /** @type {string|null} */ (null);
/** The build under way and the land it is for (`key`): the idle job's steps and an ask share it, so an ask before it
 *  is whole finishes it rather than starting another. */
let _building = /** @type {{ key: string, steps: Generator<undefined, any, unknown> }|null} */ (null);
/** Test seam: how many builds of the mask have begun. An ask that finishes the idle job's build begins none of its
 *  own, so a reader on the way costs only what the build has left. */
let _begun = 0;
export const maskBuildsBegun = () => _begun;
/** The land a mask is made for: the trace's version and the fit. */
const maskKey = () => {
  const f = tamrielFit();
  return `${tamrielLandVersion()}:${f.ox}:${f.oy}:${f.ppu}`;
};
/**
 * CYRODIIL'S MASK, on the cells' lattice over its box (null where the picture holds no Imperial Province, and online
 * while no trace is installed). Kept while the picture stands (the trace's version and the fit). When either moves, the
 * next ask makes the new land's mask whole: it finishes the idle job's build where that build is for this land, and makes
 * its own where not.
 */
export function cyrodiilMask() {
  if (isOnlinePage() && !tamrielTrace()) return null;
  const key = maskKey();
  if (_key === key) return _mask;
  const build = _building?.key === key ? _building : { key, steps: maskSteps() };
  _building = null;
  _key = key;
  _mask = drain(build.steps);
  return _mask;
}

/**
 * cyrodiilMask a step at a time, for the idle job (ui/tamrielInk.js tracedSteps): the law asked ahead,
 * CYRODIIL_MASK_STEP_ASKS pixels a step, then the mask made off those answers in a step of its own. The mask kept stays
 * the last whole one until this one is whole, so nothing reads a part; an ask on the way finishes it, and a land that
 * moves on the way starts it again.
 * @returns {Generator<undefined, void, unknown>}
 */
export function* cyrodiilMaskSteps() {
  for (;;) {
    if (isOnlinePage() && !tamrielTrace()) return;
    const key = maskKey();
    if (_key === key) return;
    if (_building?.key !== key) _building = { key, steps: maskSteps() };
    const build = _building;
    let step;
    try {
      step = build.steps.next();
    } catch (e) {
      // as an ask whose build throws: the land's mask is taken as made, and the last whole one stays
      _building = null;
      _key = key;
      throw e;
    }
    if (step.done) {
      _building = null;
      _key = key;
      _mask = step.value;
    }
    yield;
  }
}

/**
 * The mask's build, in steps: the box a band of rows a step, then the law asked ahead at the pixels buildWildMask asks
 * (each cell's middle, then every pixel of a cell whose middle differs from a neighbour's), then the mask made off those
 * answers. It is the mask a build asking the law itself makes: an answer is the law's whichever step asked it, the land
 * the same between steps (cyrodiilMaskSteps starts again when it moves), and a pixel not asked ahead is asked when the
 * build needs it.
 * @returns {Generator<undefined, any, unknown>}
 */
function* maskSteps() {
  _begun++;
  const box = yield* boxSteps();
  if (!box) return null;
  yield;
  const cell = CYRODIIL_CELL_PX;
  const ox = Math.floor(box.x0 / cell) * cell,
    oy = Math.floor(box.y0 / cell) * cell; // the world's one lattice
  const width = Math.ceil((box.x1 + 1 - ox) / cell),
    height = Math.ceil((box.y1 + 1 - oy) / cell);
  // the province's own law, a pixel at a time, and its own water
  const pixelIn = (/** @type {number} */ x, /** @type {number} */ y) =>
    isProvincePixel(x, y) || provinceWaterAt(x, y);
  const count = width * height,
    middle = Math.floor(cell / 2);
  const middles = new Uint8Array(count),
    edged = new Uint8Array(count),
    pixels = new Uint16Array(count);
  let asked = 0,
    due = CYRODIIL_MASK_STEP_ASKS;
  for (let i = 0; i < count; i++) {
    const col = i % width,
      row = (i - col) / width;
    middles[i] = pixelIn(ox + col * cell + middle, oy + row * cell + middle) ? 1 : 0;
    if (++asked >= due) {
      due += CYRODIIL_MASK_STEP_ASKS;
      yield;
    }
  }
  // the cells asked a pixel at a time: both of two neighbours (eight ways) whose middles differ, and an inside cell on
  // the grid's edge
  for (let row = 0; row < height; row++) {
    for (let col = 0; col < width; col++) {
      const i = row * width + col,
        here = middles[i];
      if (here && (col === 0 || row === 0 || col === width - 1 || row === height - 1)) edged[i] = 1;
      if (col + 1 < width && middles[i + 1] !== here) edged[i] = edged[i + 1] = 1;
      if (row + 1 < height) {
        const j = i + width;
        if (middles[j] !== here) edged[i] = edged[j] = 1;
        if (col + 1 < width && middles[j + 1] !== here) edged[i] = edged[j + 1] = 1;
        if (col > 0 && middles[j - 1] !== here) edged[i] = edged[j - 1] = 1;
      }
    }
  }
  for (let i = 0; i < count; i++) {
    if (!edged[i]) continue;
    const col = i % width,
      row = (i - col) / width;
    let bits = 0;
    for (let dy = 0; dy < cell; dy++)
      for (let dx = 0; dx < cell; dx++)
        if (pixelIn(ox + col * cell + dx, oy + row * cell + dy)) bits |= 1 << (dy * cell + dx);
    pixels[i] = bits;
    if ((asked += cell * cell) >= due) {
      due = asked + CYRODIIL_MASK_STEP_ASKS;
      yield;
    }
  }
  yield;
  /** The law's answer at a pixel, as asked ahead, or asked now. */
  const answer = (/** @type {number} */ x, /** @type {number} */ y) => {
    const dx = x - ox,
      dy = y - oy,
      col = Math.floor(dx / cell),
      row = Math.floor(dy / cell);
    if (col >= 0 && row >= 0 && col < width && row < height) {
      const i = row * width + col,
        bit = (dy - row * cell) * cell + (dx - col * cell);
      if (edged[i]) return ((pixels[i] >> bit) & 1) === 1;
      if (bit === middle * cell + middle) return middles[i] === 1;
    }
    return pixelIn(x, y);
  };
  return buildWildMask({ width, height, ox, oy, cell, pixelIn: answer, centre: tiersCentre() });
}

/** The province's capital, the Imperial City (tamrielGeography.js CITIES): the tiers lie round it. */
const IMPERIAL_CITY = CITIES.find((city) => city.capital && city.province === 'Imperial');
/** THE TIERS' CENTRE - the Imperial City's world map pixel on the land in use, so the Heart lies round the city. */
export function tiersCentre() {
  const [x, y] = pictureToBay(IMPERIAL_CITY.at[0] + 0.5, IMPERIAL_CITY.at[1] + 0.5);
  return { x, y };
}
