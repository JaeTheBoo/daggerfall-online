// @ts-check
// Decor's gold in a room no online home holds (a deed's house, the ship's or a boat's cabin, the caravan) while a home
// keeps the record: the record's acts (systems/decor/decorActs.js), never the purse's own run. A piece is paid as it
// stands, and what comes back is what the record holds for the room. Offline, and in an online home, the decorator
// pays as before (decorTool.js).
import { doAct, actEntity, actThroughHome } from '../../systems/realmActs.js';
import { decorRefund } from '../../net/decorLaw.js';
import { DECOR_ROWS_MOST } from '../../net/realm/actKinds.js';
import { cabinSceneName } from '../../systems/sailingCabin.js';

/** The longest text of pieces one decorPay carries: the room's name and the act's own fit in its frame beside it. */
export const DECOR_ROWS_TEXT_MOST = 300;

/** Room `r` (worldModes.js decorRoomHere) with the row the record keeps its decor's half under, `row()` the scene's
 *  name; an online home's is the account service's. @param {any} r @param {() => string | null} row */
export const roomRowed = (r, row) => (r && r.kind !== 'home' ? { ...r, row: row() } : r);

/** Whether room `r`'s decor gold is the record's act now. @param {any} r */
export const roomActs = (r) => actThroughHome() && !!r && r.kind !== 'home' && typeof r.row === 'string';

/** What the record holds to give back for room `row`. @param {string} row */
export const roomHeld = (row) => Math.max(0, Number(actEntity()?.sceneDecorPaid?.[row]) || 0);

/** Pay for pieces `rows` in room `r`, each `[now, was, station?]` (actKinds.js decorPay). @param {any} r @param {any[]} rows */
export function roomPay(r, rows) {
  return doAct(actEntity(), 'decorPay', { w: r.row, p: rows });
}

/**
 * Ask up to `g` back for room `row`, never more than the record holds; with nothing held nothing is asked. A sale's
 * goes into the account. Answers `{ ok, text, gold }`, `gold` what the record gave.
 * @param {string} row @param {number} g @param {boolean} [sale]
 */
export async function roomBack(row, g, sale = false) {
  const was = roomHeld(row);
  const ask = Math.min(Math.max(0, g), was);
  if (ask <= 0) return { ok: true, text: '', gold: 0 };
  const res = await doAct(actEntity(), 'decorBack', { w: row, g: ask, ...(sale ? { s: 1 } : {}) });
  return { ok: res.ok, text: res.text, gold: res.ok ? Math.max(0, was - roomHeld(row)) : 0 };
}

/** What the bank's ship sale pays for room `row`'s decor through the record (bankActs.js shipSell pays it in the
 *  act), read before the answer lands; null off the record. @param {string} row */
export const roomSalePaid = (row) => (actThroughHome() ? roomHeld(row) : null);

/** A sold room's decor half asked of the record before the sale, into the Empire's account: a boat sold at a yard, a
 *  deed's house. Null off the record, where the sale pays it as before. @param {string | null} row */
export const roomSaleBack = (row) => (actThroughHome() && row ? roomBack(row, roomHeld(row), true) : null);

/** A boat's cabin's half, as roomSaleBack asks it (shipyardHost.js). @param {number} uid */
export const cabinSaleBack = (uid) => roomSaleBack(cabinSceneName(uid));

/** A placed piece's new size (`price`, decorTool.js decorEditPrice) through the record: grown, the difference paid;
 *  shrunk, half of it back. @param {any} r @param {number} was @param {{ pay: number, refund: number, paid: number }} price */
export async function roomMove(r, was, price) {
  if (price.pay > 0) return roomPay(r, [[price.paid, was]]);
  if (price.refund > 0) return roomBack(r.row, price.refund);
  return { ok: true, text: '' };
}

/**
 * A caravan's draft kept through the record (decorTool.js confirmDraft). What its removed and shrunk pieces give back
 * is asked first, then what its new, grown and made pieces cost, a frame at a time. Each answer settles its pieces in
 * `before`, the draft's pieces as kept, so a draft kept in part asks only the rest when it is confirmed again.
 * @param {any} r @param {Map<string, any>} before @param {any[]} after @param {(p: any) => any} snap
 * @returns {Promise<{ ok: boolean, text: string }>}
 */
export async function roomDraft(r, before, after, snap) {
  const now = new Map(after.map((p) => [p.id, p]));
  let back = 0;
  /** @type {[string, any][]} each piece whose half comes back, as kept once it has: null when it is gone */
  const halves = [];
  for (const [id, was] of before) {
    const p = now.get(id);
    if (!p) {
      back += decorRefund(was.paid);
      halves.push([id, null]);
    } else if ((p.paid ?? 0) < (was.paid ?? 0)) {
      back += Math.trunc((was.paid - (p.paid ?? 0)) / 2);
      const kept = snap(p);   // its station as it was: a new one's licence is still to pay
      if (was.station) kept.station = was.station;
      else delete kept.station;
      halves.push([id, kept]);
    }
  }
  if (back > 0) {
    const res = await roomBack(r.row, back);
    if (!res.ok) return res;
    for (const [id, kept] of halves) {
      if (kept) before.set(id, kept);
      else before.delete(id);
    }
  }
  /** @type {[any, any[]][]} */
  const rows = [];
  for (const p of after) {
    const was = before.get(p.id) ?? null;
    const paid = p.paid ?? 0;
    const from = Math.min(was?.paid ?? 0, paid);
    const made = !!p.station && p.station !== (was?.station ?? null);
    if (paid > from || made) rows.push([p, made ? [paid, from, p.station] : [paid, from]]);
  }
  for (let i = 0; i < rows.length; ) {
    const part = [rows[i++]];
    const text = () => JSON.stringify([...part, rows[i]].map(([, row]) => row)).length;
    while (i < rows.length && part.length < DECOR_ROWS_MOST && text() <= DECOR_ROWS_TEXT_MOST) part.push(rows[i++]);
    const res = await roomPay(r, part.map(([, row]) => row));
    if (!res.ok) return res;
    for (const [p] of part) before.set(p.id, snap(p));
  }
  return { ok: true, text: '' };
}
