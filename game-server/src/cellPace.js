// The pace a cell's body is held to (fieldBody.js), by GS_CELL_PACE. Under `journey`, the default, it is the
// character's fastest carrier at the most a journey's pace counts for in the room, whether a journey runs or not.
// Under `own` it is the character's own pace on what its record holds to carry it, times a journey's pace only while
// a journey the server let go runs (seatTrip.js); a step past it stands only where another body carries it. Under
// `log` the body is held as under `journey`, and a batch `own` would hold is said.
import { stepCeilings } from '../../src/net/realm/stepLaw.js';
import { paceOfSheet } from '../../src/systems/sheetPace.js';
import { hasHorse, hasCart } from '../../src/systems/inventorySession.js';
import { hasDragon } from '../../src/systems/dragon/dragonMount.js';
import { sailsShip } from '../../src/systems/banking.js';

/** The laws a cell's body is held by. */
export const CELL_PACE_LAWS = Object.freeze(['journey', 'log', 'own']);
/** The law named by `v`, `journey` where it names none. @param {unknown} v */
export function cellPaceFromEnv(v) {
  if (v == null || v === '') return 'journey';
  if (!CELL_PACE_LAWS.includes(/** @type {string} */ (v))) throw new Error(`GS_CELL_PACE must be one of ${CELL_PACE_LAWS.join(', ')}`);
  return /** @type {'journey' | 'log' | 'own'} */ (v);
}
/** The law this process holds its cells' bodies by. */
export const CELL_PACE = cellPaceFromEnv(globalThis.process?.env?.GS_CELL_PACE);

const CSA_VENDOR = 'come-sail-away';
const NAVAL_VENDOR = 'NavalCombat';
const boatsOf = new WeakMap();
/**
 * Keeps whether a character's save holds a boat (character.js recordStats): a ship it sails, a boat of Come Sail
 * Away's it placed, or one of the sea's. A boat carries its body as fast as a flight does (stepLaw.js STEP_MPS).
 * @param {object} sheet @param {any} snap
 */
export function noteBoats(sheet, snap) {
  if (!sheet || typeof sheet !== 'object') return;
  const placed = snap?.modData?.[CSA_VENDOR]?.placedBoats;
  const naval = snap?.modData?.[NAVAL_VENDOR]?.boats;
  const boat = (Array.isArray(placed) && placed.length > 0) || (!!naval && typeof naval === 'object' && Object.keys(naval).length > 0);
  boatsOf.set(sheet, boat);
}

/**
 * What carries the body of the sheet `sheet` besides its feet, by its record: a horse or a cart in its pack rides,
 * and a dragon, a ship or a boat flies. @param {any} sheet @returns {{ ride: boolean, wing: boolean }}
 */
export function carriersOf(sheet) {
  const items = Array.isArray(sheet?.items) ? sheet.items : [];
  let ship = false;
  try {
    ship = !!sheet && sailsShip(sheet);
  } catch {
    ship = false;
  }
  return { ride: hasHorse(items) || hasCart(items), wing: hasDragon(items) || ship || boatsOf.get(sheet) === true };
}

/**
 * The most metres a second the body of `sheet` covers on its own (`mps`), and the most it rises a second by its jump
 * (`up`): its pace (sheetPace.js) at the relay's headroom (stepLaw.js stepCeilings), on the fastest carrier its record
 * holds. With no sheet, the game's top on foot. @param {any} sheet @returns {{ mps: number, up: number }}
 */
export function ownCeiling(sheet) {
  const top = stepCeilings(sheet ? paceOfSheet(sheet) : null);
  const c = sheet ? carriersOf(sheet) : { ride: false, wing: false };
  const mps = Math.max(top.foot, c.ride ? top.ride : 0, c.wing ? top.wing : 0);
  return { mps, up: top.up ?? 0 };
}
