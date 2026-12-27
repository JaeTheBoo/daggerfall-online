// @ts-check
// Makes the bend (bendField.mjs) from the master and ESO's coast (esoCoast.mjs), and writes it beside them.
//
//     node tools/loreTamriel/bendLoreLand.mjs <masterBase>
//
// Reads `<masterBase>.coast`. First ESO's land is moved onto the heightmap's near the Bay; the moved coast, on the
// lore land's cells, is the coast aimed at, written to `<masterBase>.aim`. Then the heightmap is bent onto it, and the
// field is written to `<masterBase>.bend`. bakeLoreLand.mjs bakes the land through both. It takes a few minutes, and
// reports how well the bent land meets ESO's, the longest shift, the least Jacobian (how hard the field squeezes the
// land) and each landmark's miss.
import { isMain } from '../lib/isMain.mjs';
import { readMaster } from './reduceHeightmap.mjs';
import { bayRectangle, cellHeights, CELLS_PER_UNIT } from './bakeLoreLand.mjs';
import {
  bendField,
  BAY_REACH,
  displacementAt,
  esoShareAt,
  freedomAt,
  LANDMARKS,
  leastJacobian,
  nearBayFreedom,
  outsideBox,
  writeField,
} from './bendField.mjs';
import { esoLandAt, readCoast, writeCoast } from './esoCoast.mjs';

/**
 * How much land the bent heightmap and a coast agree on, over the cells a test picks: land on both, over land on either.
 * @param {Uint8Array} land the heightmap's land, a byte a cell
 * @param {number} width the land's width, cells
 * @param {import('./bendField.mjs').BendField | null} field the bend, or null for the unbent land
 * @param {(u: number, v: number) => boolean} coastAt the coast's land
 * @param {(u: number, v: number) => boolean} counts whether a point counts
 * @returns {number} 0..1
 */
export function coastAgreement(land, width, field, coastAt, counts) {
  const height = land.length / width;
  let both = 0;
  let either = 0;
  for (let v = 0.125; v < height / CELLS_PER_UNIT; v += 0.25)
    for (let u = 0.125; u < width / CELLS_PER_UNIT; u += 0.25) {
      if (!counts(u, v)) continue;
      const [du, dv] = field ? displacementAt(field, u, v) : [0, 0];
      const column = Math.round((u + du) * CELLS_PER_UNIT);
      const row = Math.round((v + dv) * CELLS_PER_UNIT);
      const ours = column >= 0 && row >= 0 && column < width && row < height && land[row * width + column] > 0;
      const theirs = coastAt(u, v);
      if (ours && theirs) both++;
      if (ours || theirs) either++;
    }
  return both / either;
}

/**
 * Makes the two fields and the coast aimed at.
 * @param {string} masterBase the master's base path
 * @param {(line: string) => void} log progress lines
 */
function bendLoreLand(masterBase, log) {
  const unbent = cellHeights(readMaster(masterBase));
  const { width, height } = unbent;
  const squaresWide = width / CELLS_PER_UNIT;
  const squaresHigh = height / CELLS_PER_UNIT;
  const box = bayRectangle();
  const cellAt = (/** @type {number} */ u, /** @type {number} */ v) =>
    Math.min(height - 1, Math.max(0, Math.floor(v * CELLS_PER_UNIT))) * width +
    Math.min(width - 1, Math.max(0, Math.floor(u * CELLS_PER_UNIT)));
  const centreOf = (/** @type {number} */ at) => [
    ((at % width) + 0.5) / CELLS_PER_UNIT,
    (Math.floor(at / width) + 0.5) / CELLS_PER_UNIT,
  ];
  const land = Uint8Array.from(unbent.aboveSea, (value) => (value > 0 ? 1 : 0));
  const coast = readCoast(`${masterBase}.coast`);
  const esoAt = (/** @type {number} */ u, /** @type {number} */ v) => esoLandAt(coast, u, v);

  log("ESO's land onto the heightmap's by the Bay");
  const esoLand = new Uint8Array(land.length);
  for (let at = 0; at < esoLand.length; at++) esoLand[at] = esoAt(...centreOf(at)) ? 1 : 0;
  const esoMove = bendField({
    land: esoLand,
    cellsPerUnit: CELLS_PER_UNIT,
    squaresWide,
    squaresHigh,
    targetAt: (u, v) => land[cellAt(u, v)] === 1,
    freedomOf: (u, v) => nearBayFreedom(u, v, box),
    landmarks: [],
    log,
  });
  const aim = new Uint8Array(land.length);
  for (let at = 0; at < aim.length; at++) {
    const [u, v] = centreOf(at);
    const [du, dv] = displacementAt(esoMove, u, v);
    aim[at] = esoAt(u + du, v + dv) ? 1 : 0;
  }
  writeCoast(`${masterBase}.aim`, { width, height, land: aim });

  log('the heightmap onto that coast');
  const aimAt = (/** @type {number} */ u, /** @type {number} */ v) => aim[cellAt(u, v)] === 1;
  const field = bendField({
    land,
    cellsPerUnit: CELLS_PER_UNIT,
    squaresWide,
    squaresHigh,
    targetAt: aimAt,
    freedomOf: (u, v) => freedomAt(u, v, box),
    targetShare: (u, v) => esoShareAt(u, v, box),
    log,
  });
  writeField(`${masterBase}.bend`, field);

  let longest = 0;
  for (let at = 0; at < field.du.length; at++) longest = Math.max(longest, Math.hypot(field.du[at], field.dv[at]));
  const pastBay = (/** @type {number} */ u, /** @type {number} */ v) => freedomAt(u, v, box) > 0;
  const farFromBay = (/** @type {number} */ u, /** @type {number} */ v) => outsideBox(u, v, box) > BAY_REACH.held;
  const agreement = (/** @type {(u: number, v: number) => boolean} */ coastAt, /** @type {any} */ counts) =>
    [null, field].map((bend) => coastAgreement(land, width, bend, coastAt, counts).toFixed(4)).join(' unbent, ');
  log(`agreement with the coast aimed at, past the Bay: ${agreement(aimAt, pastBay)} bent`);
  log(`agreement with ESO, ${BAY_REACH.held} squares past the Bay: ${agreement(esoAt, farFromBay)} bent`);
  log(`longest shift ${longest.toFixed(2)} squares; least Jacobian ${leastJacobian(field).toFixed(3)}`);
  for (const { name, eso, lore } of LANDMARKS) {
    const [du, dv] = displacementAt(field, eso[0], eso[1]);
    log(`${name}: misses by ${Math.hypot(eso[0] + du - lore[0], eso[1] + dv - lore[1]).toFixed(3)} squares`);
  }
}

if (isMain(import.meta.url)) {
  const [masterBase] = process.argv.slice(2);
  if (!masterBase) {
    console.error('usage: node tools/loreTamriel/bendLoreLand.mjs <masterBase>');
    process.exit(1);
  }
  bendLoreLand(masterBase, (line) => console.log(line));
}
