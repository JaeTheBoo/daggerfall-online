// @ts-check
// The waters a map pixel lies in, as the judge reads them off the game's files (game-server/src/seaWatersSetup.js),
// never as an act names them. Past the Veil, the Eltheric Ocean's band. In the Bay, the deep where every port of Travel
// Options' list lies DEEP_PX or more away, the page's own rule (navalDirector.js watersOf), else the coast. A pixel is
// the sea's where it or a pixel beside it is water, as a coast's pixel holds a ship. Past the Bay the judge holds no
// list of the world's ports: there the deep is where the land's coast also lies DEEP_PX or more off. Pure; null with no
// judge's maps set (the page's own run).
import { DEEP_PX } from './navalDirector.js';
import { inEther, etherBandAt, BANDS } from '../../world/ethericSea.js';
import { inBay, bayToPicture, tamrielFit } from '../../world/tamriel/tamrielFrame.js';
import { tamrielTrace, coastDepthAt } from '../../world/tamriel/tamrielLand.js';

/** @typedef {{ ports: { x: number, y: number }[], water: (x: number, y: number) => boolean }} SeaDoor */
/** @type {SeaDoor | null} */
let door = null;

/** The judge's door: the ports' map pixels and a pixel's water off the game's files. @param {any} d */
export function setSeaWaters(d) {
  door = d && Array.isArray(d.ports) && typeof d.water === 'function' ? d : null;
}

/** Whether the judge's maps are set, so a pixel's waters are its own. */
export const seaWatersHeld = () => door !== null;

/** The deep's fewest map pixels from every port of the list, Chebyshev. @param {SeaDoor} d @param {number} x @param {number} y */
const portsFar = (d, x, y) => d.ports.every((p) => Math.max(Math.abs(p.x - x), Math.abs(p.y - y)) >= DEEP_PX);

/**
 * The waters of map pixel `x`, `y`: `sea` whether a ship can sail there, `w` 0 the coast, 1 the deep, 2 and on a band
 * of the Eltheric Ocean; null where no judge's maps are set. Past the Bay with no picture of the land standing, the
 * coast's, as the judge cannot read further. @param {number} x @param {number} y
 */
export function seaWatersAt(x, y) {
  const d = door;
  if (!d || !Number.isFinite(x) || !Number.isFinite(y)) return null;
  if (inEther(x, y)) return { sea: true, w: 2 + BANDS.indexOf(/** @type {any} */ (etherBandAt(x))) };
  if (inBay(x, y)) {
    let sea = false;
    for (let dy = -1; dy <= 1 && !sea; dy++) for (let dx = -1; dx <= 1 && !sea; dx++) sea = d.water(x + dx, y + dy);
    return { sea, w: sea && portsFar(d, x, y) ? 1 : 0 };
  }
  if (!tamrielTrace()) return { sea: true, w: 0 };
  // the land's picture, in its own units: a Bay pixel is 1/ppu of one; its depth is negative at sea, the sea's own
  // distance off the coast up to the clamp (a picture unit, more than DEEP_PX), so the deep is DEEP_PX off any coast
  const pixel = 1 / tamrielFit().ppu;
  const [px, py] = bayToPicture(x + 0.5, y + 0.5);
  const depth = coastDepthAt(px, py) ?? 0;
  const sea = depth <= 1.5 * pixel;
  return { sea, w: sea && depth <= -DEEP_PX * pixel && portsFar(d, x, y) ? 1 : 0 };
}
