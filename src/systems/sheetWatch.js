// @ts-check
// The page's watch on its own pace (sheetPace.js). About once a second it works out the character's top speeds off
// the live sheet; when they, or the Fortify spells on the character, are not the ones it last told, it tells its home
// which pieces are worn and the effects on the character (net/realm/sheetSlice.js), in one small frame. So a buff
// cast or a piece put on reaches the home's copy at once, where a save would bring it minutes later, and the rooms
// judge the character by a sheet that is current. With no home, nothing is told.
import { paceOfSheet } from './sheetPace.js';
import { isSpellFortify } from './statMods.js';
import { sheetSliceOf } from '../net/realm/sheetSlice.js';

/** How often the pace is read. */
export const SHEET_WATCH_MS = 1_000;

/** @type {{ session: any, entity: any, told: string | null, busy: boolean, later: (fn: () => void, ms: number) => unknown } | null} */
let watch = null;
/** A wait that never keeps a process open by itself. @param {() => void} fn @param {number} ms */
const waitFor = (fn, ms) => {
  const t = /** @type {any} */ (setTimeout(fn, ms));
  t?.unref?.();
  return t;
};

/**
 * The home's session the watch tells through, for `entity`'s sheet, or null for none. The pace as it stands is told
 * at the first read. @param {any} session @param {any} [entity]
 * @param {{ later?: (fn: () => void, ms: number) => unknown }} [o]
 */
export function setSheetHome(session, entity = null, { later = waitFor } = {}) {
  watch = session && entity && typeof session.sheet === 'function' ? { session, entity, told: null, busy: false, later } : null;
  if (!watch) return;
  const w = watch;
  const again = () => {
    if (watch !== w) return;
    void sheetRead().finally(() => w.later(again, SHEET_WATCH_MS));
  };
  w.later(again, SHEET_WATCH_MS);
}

/** `session` has left: its watch reads no more. @param {any} session */
export function sheetLeft(session) {
  if (watch?.session === session) setSheetHome(null);
}

/** The Fortify spells live on `entity`, as one word: the attribute and the points of each. @param {any} entity */
const fortifiesOf = (entity) =>
  (Array.isArray(entity?.activeEffects) ? entity.activeEffects : [])
    .filter((/** @type {any} */ a) => isSpellFortify(a) && !a.ended)
    .map((/** @type {any} */ a) => `${a.stat} ${a.magnitude}`)
    .sort()
    .join(',');

/**
 * One read of the pace, and the sheet's slice told to the home when the pace or a Fortify moved. A tell the home did
 * not take is told again at the next read. Answers whether a slice was told.
 */
export async function sheetRead() {
  const w = watch;
  if (!w || w.busy) return false;
  let key = null;
  try {
    const p = paceOfSheet(w.entity);
    key = `${p.foot}|${p.ride}|${p.jump}|${fortifiesOf(w.entity)}`;
  } catch {
    return false;
  }
  if (key === w.told) return false;
  w.busy = true;
  /** @type {any} */
  let r;
  try {
    r = await w.session.sheet(sheetSliceOf(w.entity));
  } catch {
    r = { ok: false };
  }
  w.busy = false;
  if (watch !== w) return false;
  // a home that keeps no pace is told no more this session
  if (r?.ok || r?.why === 'off') w.told = key;
  return !!r?.ok;
}
