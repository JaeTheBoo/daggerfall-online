// @ts-check
// The slice of a character's sheet its page tells its home as it changes, between two saves: which pieces it wears
// and the effects on it. Both are the page's own fields, which its next save would bring anyway; told at once, the
// home's copy has them at once, so the character's pace is read off a sheet that is current (server/src/homePace.js).
// Pure: the home, the page and the tests run it.
import { PIECE_UID_RE } from './pieceBookShape.js';

/** The most pieces a slice says are worn, the most effects, and the most characters its effects are as JSON. */
export const SHEET_WORN_MAX = 64;
export const SHEET_FX_MAX = 96;
export const SHEET_FX_BYTES = 32_768;
/** The highest equip slot a piece is worn in. */
const SLOT_MAX = 63;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const slot = (/** @type {unknown} */ n) =>
  Number.isSafeInteger(n) && /** @type {number} */ (n) >= 0 && /** @type {number} */ (n) <= SLOT_MAX;

/**
 * A sheet's slice as its page says it: `worn`, each piece worn by its id with its slot, and `fx`, the effects on it.
 * A piece with no id is left out: its home does not know it by one. @param {any} entity
 * @returns {{ worn: [string, number][], fx: any[] }}
 */
export function sheetSliceOf(entity) {
  const worn = (Array.isArray(entity?.items) ? entity.items : [])
    .filter(
      (/** @type {any} */ it) =>
        record(it) && typeof it.uid === 'string' && PIECE_UID_RE.test(it.uid) && slot(it.equipSlot),
    )
    .slice(0, SHEET_WORN_MAX)
    .map((/** @type {any} */ it) => /** @type {[string, number]} */ ([it.uid, it.equipSlot]));
  // a marker of what a game server holds on the body is that room's, and no part of the sheet
  const fx = (Array.isArray(entity?.activeEffects) ? entity.activeEffects : []).filter((/** @type {any} */ a) => record(a) && a.served !== true).slice(0, SHEET_FX_MAX);
  return { worn, fx };
}

/**
 * Whether `m` is a sheet frame: its number, the count of the page's last save (`n`), the pieces worn, no id twice,
 * and the effects, within their bounds. @param {any} m
 */
export function sheetFrameOk(m) {
  if (!record(m) || !Number.isSafeInteger(m.q) || m.q < 0 || !Number.isSafeInteger(m.n) || m.n < 0) return false;
  if (!Array.isArray(m.worn) || m.worn.length > SHEET_WORN_MAX || !Array.isArray(m.fx) || m.fx.length > SHEET_FX_MAX)
    return false;
  const pairs = m.worn.every(
    (/** @type {any} */ w) =>
      Array.isArray(w) && w.length === 2 && typeof w[0] === 'string' && PIECE_UID_RE.test(w[0]) && slot(w[1]),
  );
  if (!pairs || new Set(m.worn.map((/** @type {any} */ w) => w[0])).size !== m.worn.length) return false;
  return m.fx.every(record) && JSON.stringify(m.fx).length <= SHEET_FX_BYTES;
}

/**
 * `save` with the slice laid on it, in place: each piece of the pack that carries an id is worn in the slot the
 * slice names, or not worn; a piece with no id is left as it stands; and the effects are the slice's. Answers whether
 * anything moved. @param {any} save @param {{ worn: [string, number][], fx: any[] }} slice
 */
export function sheetApplied(save, slice) {
  if (!record(save)) return false;
  const worn = new Map(slice.worn);
  let moved = false;
  for (const it of Array.isArray(save.items) ? save.items : []) {
    if (!record(it) || typeof it.uid !== 'string' || !PIECE_UID_RE.test(it.uid)) continue;
    const at = worn.get(it.uid) ?? null;
    if ((it.equipSlot ?? null) === at) continue;
    it.equipSlot = at;
    moved = true;
  }
  if (JSON.stringify(save.activeEffects ?? []) !== JSON.stringify(slice.fx)) {
    save.activeEffects = slice.fx;
    moved = true;
  }
  return moved;
}
