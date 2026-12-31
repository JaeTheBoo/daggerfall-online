// @ts-check
// The stone of the chipping game, with nothing drawn: loose flakes of rock over a gem, and what a blow breaks off. The
// page plays it, and the account service plays the same blows again to know whether the opening was clean, so a stone is
// its gem and its seed and nothing else. Lengths are in pixels of the game's drawing, shown several times that size.
import { seededRng } from '../systems/wind/wind.js';
import { GEM_SHAPES } from './gemShapes.js';
import { REFINE_RANK } from './specialGemLaw.js';

/** The drawing's size, and the stone's middle in it. */
export const CHIP_VIEW = Object.freeze({ width: 120, height: 100 });
export const CHIP_MIDDLE = Object.freeze({ x: 60, y: 51 });
/** How many of the drawing's pixels one pixel of the gem's own picture takes, each way. */
export const CHIP_GEM_SCALE = 3;
/** How far the stone reaches from its middle, across and down. */
const REACH = Object.freeze({ x: 54, y: 43 });
/** The space between flakes, how far one may lie from its place in the grid, and how far its rock goes past it. */
const FLAKE = Object.freeze({ step: 9, jitter: 2.8, spread: 0.95 });
/** The most layers of rock over the gem. The lowest one is the crystal that lines the stone. */
const LAYERS_MOST = 4;
/** With fewer of the gem's pixels under it, a flake does not hide the gem. */
const HIDES_PIXELS = 5;

/** The mallet breaks a wide patch and the chisel one flake. `reach` is how far a blow breaks a layer and `heavy` how far
 *  it breaks two. `bare` is the share of the tool's `face` that lands on the bare gem before the blow is a slip. */
export const CHIP_TOOLS = Object.freeze({
  mallet: Object.freeze({ reach: 13, heavy: 6, face: 7, bare: 0.45 }),
  chisel: Object.freeze({ reach: 4.5, heavy: 0, face: 1.5, bare: 0.5 }),
});
/** The tools' names, in the order a blow counts them. */
export const CHIP_TOOL_NAMES = Object.freeze(/** @type {('mallet'|'chisel')[]} */ (['mallet', 'chisel']));

/** The blows a stone with a hundred layers of rock over its gem takes, at the rank that opens it and at the highest. */
const BLOWS = Object.freeze({ first: 19, last: 26 });
/** The highest rank. */
const RANK_MOST = 100;
/** The most blows one opening can have: more than the most rock takes. */
export const CHIP_BLOWS_MOST = 80;

/** A blow as the page tells it: where it fell, in whole pixels of the drawing, and the tool's place in CHIP_TOOL_NAMES.
 *  @typedef {[x: number, y: number, tool: number]} ChipBlow */
/** One flake: its middle, the layers left on it, whether it hides the gem, and the flakes beside it.
 *  @typedef {{ x: number, y: number, layers: number, hides: boolean, near: Set<number> }} ChipFlake */
/** What a blow or a fall took off a flake. @typedef {{ flake: number, from: number, to: number }} ChipBreak */
/** A stone: its flakes, the flake over each pixel (-1 for none), and 1 for each pixel of the gem.
 *  @typedef {{ flakes: ChipFlake[], owner: Int16Array, gem: Uint8Array }} ChipStone */

/** A pixel's place in the drawing. @param {number} x @param {number} y */
export const chipPixel = (x, y) => y * CHIP_VIEW.width + x;
const isInView = (/** @type {number} */ x, /** @type {number} */ y) =>
  x >= 0 && y >= 0 && x < CHIP_VIEW.width && y < CHIP_VIEW.height;

/** The corner of a picture of these sides, laid in the middle of the drawing. @param {number} width @param {number} height */
export const chipGemCorner = (width, height) => ({
  left: Math.round(CHIP_MIDDLE.x - (width * CHIP_GEM_SCALE) / 2),
  top: Math.round(CHIP_MIDDLE.y - (height * CHIP_GEM_SCALE) / 2),
});

/** Which pixels of the drawing a gem covers, by its id. @param {string} gemId @returns {Uint8Array} */
function gemMask(gemId) {
  const mask = new Uint8Array(CHIP_VIEW.width * CHIP_VIEW.height);
  const [width, ...lines] = (GEM_SHAPES[gemId] ?? '0').split(' ');
  const across = Number(width);
  const { left, top } = chipGemCorner(across, lines.length);
  lines.forEach((line, row) => {
    const bits = Number.parseInt(line, 32);
    for (let x = 0; x < across * CHIP_GEM_SCALE; x++) {
      if (!((bits >> (across - 1 - Math.floor(x / CHIP_GEM_SCALE))) & 1)) continue;
      for (let y = 0; y < CHIP_GEM_SCALE; y++) mask[chipPixel(left + x, top + row * CHIP_GEM_SCALE + y)] = 1;
    }
  });
  return mask;
}

/** An uneven outline: how far the stone reaches in a direction, as a share of an even one. @param {() => number} dice */
function outlineOf(dice) {
  const waves = [2, 3, 5].map((times) => ({ times, shift: dice() * 2 * Math.PI, size: 0.1 / times }));
  return (/** @type {number} */ angle) =>
    waves.reduce((sum, { times, shift, size }) => sum + size * Math.sin(times * angle + shift), 0.95);
}

/** The flakes' middles, on a grid shaken a little so no two stones look alike, each with how far out it lies.
 *  @param {() => number} dice */
function flakeMiddles(dice) {
  const shareAt = outlineOf(dice);
  const middles = [];
  for (let y = FLAKE.step / 2; y < CHIP_VIEW.height; y += FLAKE.step) {
    for (let x = FLAKE.step / 2; x < CHIP_VIEW.width; x += FLAKE.step) {
      const place = { x: x + FLAKE.jitter * (2 * dice() - 1), y: y + FLAKE.jitter * (2 * dice() - 1) };
      const across = (place.x - CHIP_MIDDLE.x) / REACH.x;
      const down = (place.y - CHIP_MIDDLE.y) / REACH.y;
      const far = Math.hypot(across, down) / shareAt(Math.atan2(down, across));
      if (far < 1) middles.push({ ...place, far });
    }
  }
  return middles;
}

/** The rock over a middle: thickest at the stone's own, and never alike. @param {number} far @param {number} unit a die's */
const layersOver = (far, unit) =>
  Math.max(1, Math.min(LAYERS_MOST, Math.round(1.1 + 2.1 * (1 - far * far) + 1.3 * (unit - 0.4))));

/** The flake that lies over a pixel, or -1: the nearest, however far where the gem is, so rock hides all of it.
 *  @param {readonly ChipFlake[]} flakes @param {number} x @param {number} y @param {boolean} isGem */
function flakeOver(flakes, x, y, isGem) {
  let nearest = -1;
  let least = isGem ? Infinity : (FLAKE.step * FLAKE.spread) ** 2;
  flakes.forEach((flake, index) => {
    const distance = (flake.x - x) ** 2 + (flake.y - y) ** 2;
    if (distance < least) [nearest, least] = [index, distance];
  });
  return nearest;
}

/** A stone over a gem. @param {string} gemId @param {number} seed the opening's own @returns {ChipStone} */
export function chipStone(gemId, seed) {
  const dice = seededRng(seed);
  const gem = gemMask(gemId);
  /** @type {ChipFlake[]} */
  const flakes = flakeMiddles(dice).map(({ x, y, far }) => ({
    x,
    y,
    layers: layersOver(far, dice()),
    hides: false,
    near: new Set(),
  }));
  const owner = new Int16Array(gem.length).fill(-1);
  const hidden = new Array(flakes.length).fill(0);
  /** Two flakes over neighbouring pixels lie beside each other. @param {number} one @param {number} other */
  const beside = (one, other) => {
    if (one < 0 || other < 0 || one === other) return;
    flakes[one].near.add(other);
    flakes[other].near.add(one);
  };
  for (let y = 0; y < CHIP_VIEW.height; y++) {
    for (let x = 0; x < CHIP_VIEW.width; x++) {
      const pixel = chipPixel(x, y);
      const flake = flakeOver(flakes, x, y, gem[pixel] === 1);
      owner[pixel] = flake;
      if (flake >= 0) hidden[flake] += gem[pixel];
      if (x > 0) beside(flake, owner[pixel - 1]);
      if (y > 0) beside(flake, owner[pixel - CHIP_VIEW.width]);
    }
  }
  flakes.forEach((flake, index) => {
    flake.hides = hidden[index] >= HIDES_PIXELS;
  });
  return { flakes, owner, gem };
}

/** How many layers of rock lie over the gem. @param {ChipStone} stone */
const rockOver = (stone) => stone.flakes.reduce((sum, flake) => sum + (flake.hides ? flake.layers : 0), 0);
/** How many blows a stone takes before it splits by itself, for a jeweler of `rank`. @param {ChipStone} stone @param {number} rank */
export function chipBlowsOf(stone, rank) {
  const share = (Math.min(RANK_MOST, Math.max(REFINE_RANK, rank)) - REFINE_RANK) / (RANK_MOST - REFINE_RANK);
  return Math.round((rockOver(stone) / 100) * (BLOWS.first + (BLOWS.last - BLOWS.first) * share));
}

/** The layers of rock at a pixel. @param {ChipStone} stone @param {number} x @param {number} y */
export function chipLayersAt({ flakes, owner }, x, y) {
  const flake = isInView(x, y) ? owner[chipPixel(x, y)] : -1;
  return flake < 0 ? 0 : flakes[flake].layers;
}
/** Whether no rock is left over the gem. @param {ChipStone} stone */
export const isGemBare = (stone) => stone.flakes.every((flake) => !flake.hides || flake.layers === 0);

/** The share of a tool's face that lands on the bare gem. @param {ChipStone} stone @param {number} x @param {number} y @param {number} face */
function shareOnGem(stone, x, y, face) {
  const reach = Math.ceil(face);
  let all = 0;
  let onGem = 0;
  for (let down = -reach; down <= reach; down++) {
    for (let across = -reach; across <= reach; across++) {
      if (Math.hypot(across, down) > face) continue;
      all++;
      const isBareGem =
        isInView(x + across, y + down) &&
        stone.gem[chipPixel(x + across, y + down)] === 1 &&
        chipLayersAt(stone, x + across, y + down) === 0;
      if (isBareGem) onGem++;
    }
  }
  return onGem / all;
}

/** Takes layers off a flake and answers what broke: nothing for a flake that is gone.
 *  @param {ChipFlake} flake @param {number} index @param {number} layers @returns {ChipBreak[]} */
function breakOff(flake, index, layers) {
  if (flake.layers === 0) return [];
  const from = flake.layers;
  flake.layers = Math.max(0, from - layers);
  return [{ flake: index, from, to: flake.layers }];
}

/** A flake over the gem with at most one neighbour left has nothing to hold it, so it falls, and so may the next.
 *  @param {ChipStone} stone @returns {ChipBreak[]} */
function dropLoose({ flakes }) {
  /** @type {ChipBreak[]} */
  const fallen = [];
  for (let hasFallen = true; hasFallen;) {
    hasFallen = false;
    flakes.forEach((flake, index) => {
      if (flake.layers === 0 || !flake.hides) return;
      if ([...flake.near].filter((other) => flakes[other].layers > 0).length > 1) return;
      fallen.push(...breakOff(flake, index, flake.layers));
      hasFallen = true;
    });
  }
  return fallen;
}

/**
 * One blow at a whole pixel: what it broke. A blow at nothing is `air` and costs none, one on the bare gem is a `slip`.
 * @param {ChipStone} stone changed in place @param {number} x @param {number} y @param {'mallet'|'chisel'} toolName
 * @returns {{ kind: 'air' | 'slip' | 'break', broken: ChipBreak[] }}
 */
export function chipStrike(stone, x, y, toolName) {
  const tool = CHIP_TOOLS[toolName];
  if (shareOnGem(stone, x, y, tool.face) > tool.bare) return { kind: 'slip', broken: [] };
  const under = isInView(x, y) ? stone.owner[chipPixel(x, y)] : -1;
  const broken = stone.flakes.flatMap((flake, index) => {
    const distance = Math.hypot(flake.x - x, flake.y - y);
    if (index === under || distance < tool.heavy) return breakOff(flake, index, 2);
    return tool.heavy > 0 && distance < tool.reach ? breakOff(flake, index, 1) : [];
  });
  return broken.length ? { kind: 'break', broken: [...broken, ...dropLoose(stone)] } : { kind: 'air', broken };
}

/** All the rock that is left falls away. @param {ChipStone} stone @returns {ChipBreak[]} */
export const chipSplit = ({ flakes }) => flakes.flatMap((flake, index) => breakOff(flake, index, LAYERS_MOST));

/** Whether `blows` is a list of blows a page can tell. @param {unknown} blows @returns {blows is ChipBlow[]} */
export const isChipBlows = (blows) =>
  Array.isArray(blows) &&
  blows.length > 0 &&
  blows.length <= CHIP_BLOWS_MOST &&
  blows.every(
    (blow) =>
      Array.isArray(blow) &&
      blow.length === 3 &&
      blow.every(Number.isSafeInteger) &&
      isInView(blow[0], blow[1]) &&
      blow[2] in CHIP_TOOL_NAMES,
  );

/**
 * Whether these blows opened a stone clean: no slip, and all the rock off the gem before the blows ran out.
 * @param {string} gemId @param {number} seed @param {number} rank the jeweler's, at the opening @param {readonly ChipBlow[]} blows
 */
export function isCleanOpening(gemId, seed, rank, blows) {
  const stone = chipStone(gemId, seed);
  let left = chipBlowsOf(stone, rank);
  for (const [x, y, tool] of blows) {
    if (left === 0) return false;
    const { kind } = chipStrike(stone, x, y, CHIP_TOOL_NAMES[tool]);
    if (kind === 'slip') return false;
    if (kind === 'break') left--;
    if (isGemBare(stone)) return true;
  }
  return false;
}
