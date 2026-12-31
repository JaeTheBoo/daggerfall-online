// A seat whose record is not read in time: the minute after a restart, a home or a service slow to answer, a read
// refused. Nothing the page claims stands for it. Its body runs on the stock body's motor stats, a claim under them
// standing as a slowed body's does (unreadStats), and it stands out of the fight and the loot (`unserved`, which
// seatVitals.js reads): its blows, casts, takes and reports are refused, and no foe's blow reaches it. Its read goes on
// (`late`) and is asked again a few times. When a record comes, everything is the record's: its sheet, its level, its
// body's stats, which its page is told (`stats`), and its count, joined again on the record's maximum.
import { boundStats } from './character.js';
import { takeRecord } from './sheet.js';
import { seatJoined } from './seatEvents.js';

/** The stock body's motor stats: a new character's Speed, Running and Swimming, and no jump boost. */
export const STOCK_MOTOR = Object.freeze({ speed: 50, running: 30, swimming: 30, jump: 1 });
/** And no scale of the run or the walk (character.js readSeatStats), held only where a claim names one. */
const STOCK_HELD = Object.freeze({ ...STOCK_MOTOR, stride: 1, walkStride: 1 });

/** How long a seat with no record waits before each new ask of it, one after the other: about a minute and a half. */
export const UNREAD_ASKS_MS = Object.freeze([3000, 6000, 12000, 24000, 48000]);

/**
 * The stats `stats` (as boundStats answered them for no record) held in place to the stock body's: a claim under one
 * stands, one over it is held there and said in `over`.
 * @param {Record<string, number>} stats @param {Record<string, number>} claim @param {string[]} over
 */
export function unreadStats(stats, claim, over) {
  for (const k of /** @type {const} */ (['speed', 'running', 'swimming', 'jump', 'stride', 'walkStride'])) {
    if (claim[k] == null) continue;
    stats[k] = Math.min(claim[k], STOCK_HELD[k]);
    if (claim[k] > STOCK_HELD[k]) over.push(`${k} ${claim[k]} > ${STOCK_HELD[k]} with no record`);
  }
}

/**
 * Waits on a welcomed seat's record, which it has none of yet: from its read's late answer, else asked again
 * (`again`, the seat source's read) at UNREAD_ASKS_MS. A seat with no realm character (`ci` null) has none to ask for.
 * In a room the server runs the foes of (`served`), it stands out of the fight and the loot until then; when the record
 * comes, its count joins again (`rejoin`). Answers whether the seat waits.
 * @param {any} seat
 * @param {{ read: any, ci: string | null, served: boolean, again: () => Promise<any>, claim: Record<string, number>,
 *   rejoin: () => void, log?: (line: string) => void, later?: (fn: () => void, ms: number) => unknown }} deps
 */
export function holdUnread(seat, { read, ci, served, again, claim, rejoin, log = () => {}, later = setTimeout }) {
  if (seat.sheetFrom === 'record' || seat.left) return false;
  seat.unread = true;
  if (served) {
    seat.unserved = true;
    // which hold this is, so another (the relay's pass, seatPassGate.js) lifts only its own
    seat.unreadOut = true;
    log(`sheet: ${seat.name} has no record yet, so it stands out of the fight and the loot until it is read`);
  }
  const came = (/** @type {any} */ record, /** @type {boolean} */ asked) => {
    if (!seat.unread || seat.left) return;
    // a late answer is the sheet's own (sheet.js standSheet) and the loot's (loot.js standLootSeat); an ask is this one's
    if (asked) {
      takeRecord(seat, record);
      seat.lootSpent = record.lootSpent ?? null;
      seat.lootRead = true;
      if (Number.isInteger(record.level)) seat.level = record.level;
      seatJoined(seat);
    }
    const stats = boundStats(claim, record).stats;
    const motor = seat.shadow?.motor;
    if (motor?.stats) {
      Object.assign(motor.stats, stats);
      if (stats.jump != null) motor.jumpBoost = () => motor.stats.jump;
    }
    seat.unread = false;
    seat.send?.({ t: 'stats', stats });
    if (!served) return;
    seat.unreadOut = false;
    // a pass the relay has still to open holds it out yet
    seat.unserved = !!seat.unpassed;
    rejoin();
    log(`sheet: ${seat.name}'s record was read after the welcome, so it is in the fight`);
  };
  const ask = (/** @type {number} */ k) => {
    if (!ci || k >= UNREAD_ASKS_MS.length) return;
    later(async () => {
      if (!seat.unread || seat.left) return;
      let answer = null;
      try {
        answer = await again();
      } catch {
        answer = null;
      }
      if (answer?.record?.sheet) return came(answer.record, true);
      if (answer?.late) return void answer.late.then((a) => (a?.record?.sheet ? came(a.record, true) : ask(k + 1)), () => ask(k + 1));
      ask(k + 1);
    }, UNREAD_ASKS_MS[k]);
  };
  if (read?.late) read.late.then((a) => (a?.record?.sheet ? came(a.record, false) : ask(0)), () => ask(0));
  else ask(0);
  return true;
}
