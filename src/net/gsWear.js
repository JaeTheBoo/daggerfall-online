// @ts-check
// The wire of what a seat's character wears (systems/wearLaw.js). A page tells its game server each worn set as it
// changes (`wear`); the server answers whether it took it (`worn`), with the set it holds where it did not; and it tells
// the other seats of the room what the character wears, read off its own copy (`kit`), so another player sees the
// pieces the server holds and not the page's word. Pure: the page, the server and the tests read it.
import { wornListOk, SLOT_MAX } from './realm/sheetSlice.js';
import { validLookItem, whoIdOf, LOOK_ITEM_FIELDS, MAX_LOOK_ITEMS } from './wire.js';
import { appearanceOf } from './appearanceLaw.js';
import { equipTableOf } from '../systems/equip.js';
import { tradeoffPicksOf } from '../systems/loot/tradeoffPicks.js';
import { heldGemPicks } from '../systems/specialGems/gemPicks.js';

/** Why a worn set was refused: a piece the copy does not hold, a slot its rule refuses, a hand the other holds, and a
 *  piece the class may not wear. Each by its place, as `worn`'s `why`. */
export const GS_WEAR_WHY = Object.freeze(['unheld', 'slot', 'hands', 'forbidden']);
/** A wear's number wraps here: a page counts its wears from 1. */
export const GS_WEAR_N_MAX = 0xffff;
/** The most characters one `kit` frame tells of. */
export const GS_KITS_MAX = 64;

const count = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
const pairs = (/** @type {any[]} */ worn) => worn.map(([u, s]) => /** @type {[string, number]} */ ([u, s]));

/** Whether `x` lists equip slots, none twice. @param {unknown} x */
const slotsOk = (x) =>
  Array.isArray(x) && x.length <= SLOT_MAX + 1 && x.every((s) => count(s) && s <= SLOT_MAX) && new Set(x).size === x.length;

/**
 * A page's `wear`: its number `q`, the worn set it wears now, `[id, slot]` by piece, and the slots that hold a piece
 * with no id (`x`, wearLaw.js unnamedSlots), which the server leaves as it holds them, and the trade-offs the player
 * picked to work (`tp`, tradeoffs.js), and the special gems' effects they turned on or off (`gp`, gemPicks.js). Null for
 * anything malformed.
 * @param {any} frame
 * @returns {{ q: number, worn: [string, number][], keep: number[], picks: string[], gemPicks: string[] } | null}
 */
export function readGsWear(frame) {
  if (!frame || !count(frame.q) || frame.q < 1 || frame.q > GS_WEAR_N_MAX || !wornListOk(frame.worn)) return null;
  const keep = frame.x ?? [];
  if (!slotsOk(keep) || frame.worn.some((/** @type {any[]} */ w) => keep.includes(w[1]))) return null;
  const picks = frame.tp ?? [];
  if (!Array.isArray(picks) || tradeoffPicksOf(picks).length !== picks.length) return null;
  const gemPicks = frame.gp ?? [];
  if (!Array.isArray(gemPicks) || heldGemPicks(gemPicks).length !== gemPicks.length) return null;
  return { q: frame.q, worn: pairs(frame.worn), keep: [...keep], picks: [...picks], gemPicks: [...gemPicks] };
}

/**
 * The server's answer to wear `q`: `ok`, or refused with `why` and the worn set the server holds. Null for anything
 * malformed.
 * @param {any} frame @returns {{ q: number, ok: boolean, why?: string, worn?: [string, number][] } | null}
 */
export function readGsWorn(frame) {
  if (!frame || !count(frame.q) || frame.q < 1 || frame.q > GS_WEAR_N_MAX) return null;
  if (frame.ok === 1) return { q: frame.q, ok: true };
  if (frame.ok !== 0 || !count(frame.why) || frame.why >= GS_WEAR_WHY.length || !wornListOk(frame.worn)) return null;
  return { q: frame.q, ok: false, why: GS_WEAR_WHY[frame.why], worn: pairs(frame.worn) };
}

/**
 * What a sheet wears as a look's rows (net/remotePlayers.js composeLook): each piece of its equip table in its slot,
 * its look fields and the look worn over it. A row the look's law refuses (validLookItem) is left out.
 * @param {any} entity @returns {any[]}
 */
export function kitOf(entity) {
  const table = equipTableOf(entity);
  const out = [];
  for (let s = 0; s < table.length && out.length < MAX_LOOK_ITEMS; s++) {
    const it = table[s];
    if (!it || typeof it !== 'object') continue;
    /** @type {Record<string, any>} */
    const o = {};
    for (const k of LOOK_ITEM_FIELDS) if (it[k] != null) o[k] = it[k];
    o.equipSlot = s;
    const worn = appearanceOf(it);
    if (worn) o.ap = [worn.t, worn.m, worn.v];
    const row = validLookItem(o);
    if (row) out.push(row);
  }
  return out;
}

/**
 * A `kit` frame: for each character by its relay id, the rows it wears (kitOf), or null where the server tells of it
 * no more. Null for anything malformed; a row the look's law refuses is left out.
 * @param {any} frame @returns {{ id: string, items: any[] | null }[] | null}
 */
export function readGsKit(frame) {
  const list = frame?.k;
  if (!Array.isArray(list) || !list.length || list.length > GS_KITS_MAX) return null;
  const out = [];
  for (const e of list) {
    if (!Array.isArray(e) || e.length !== 2) return null;
    const id = whoIdOf({ id: e[0] });
    if (!id) return null;
    if (e[1] === null) {
      out.push({ id, items: null });
      continue;
    }
    if (!Array.isArray(e[1]) || e[1].length > MAX_LOOK_ITEMS) return null;
    out.push({ id, items: e[1].map(validLookItem).filter(Boolean) });
  }
  return out;
}
