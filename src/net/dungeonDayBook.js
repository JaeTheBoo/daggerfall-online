// @ts-check
// The day's rolls of the dungeons past the Bay that reroll, on this page (the account service draws and keeps them):
// asked ahead for the dungeons around the player, kept for the UTC day they stand for, and asked again when the day
// turns (at this page's own moment past midnight, net/dayTurn.js). A quest, a save or the dungeon the player is inside
// holds the roll it was made with, so that dungeon keeps its layout after the day turns. Until a roll comes, a lair
// stands on its map id's own layout and a spawned dungeon on its own roll. Offline there is no book: every lair stands
// on its map id's layout, and no spawned dungeon stands.
import { DAY_ROLLS_ASK_MAX, DUNGEON_DAY_MS, isDayRollFor } from '../world/dungeon/dungeonDayRoll.js';
import { ownSpawnEntryOf } from '../world/dungeon/spawnOfDay.js';
import { isRerollingId } from './madeDungeonIds.js';
import { turnedDayOf } from './dayTurn.js';

/**
 * A roll with the day it stands for. A null roll is the map id's own layout: a lair's plan off its id, or the Bay clone a
 * spawned dungeon was before the rolls, which a record from then holds.
 * @typedef {{ day: number, roll: any }} DayEntry
 */
/** @typedef {{ ok: boolean, data?: any, error?: string }} DoorAnswer the service door's answer (net/accountClient.js `call`) */

/** The asks gathered this long before one is sent, so a pixel's neighbours go in one ask. */
export const DAY_ROLLS_GATHER_MS = 250;
/** A refused or failed ask is sent again this soon. */
export const DAY_ROLLS_RETRY_MS = 60_000;

/**
 * The page's book of the day's dungeon rolls: asked for, kept for their day, and held for whoever keeps one.
 * @param {{ door: { days: (ids: number[]) => Promise<DoorAnswer> }, nowMs: () => number,
 *   onRolls?: (ids: number[]) => void, setTimer?: (run: () => void, ms: number) => any,
 *   clearTimer?: (handle: any) => void, turnMs?: number }} deps `door` the account service's day-roll door; `nowMs` the
 *   shared clock; `onRolls` the dungeons whose roll in force changed, for the host to stand again; `turnMs` this
 *   page's moment past midnight (net/dayTurn.js dayTurnMs)
 */
export function createDungeonDayBook({
  door,
  nowMs,
  onRolls = () => {},
  setTimer = setTimeout,
  clearTimer = clearTimeout,
  turnMs = 0,
}) {
  let day = turnedDayOf(nowMs(), turnMs);
  /** @type {Map<number, any>} today's rolls, by map id */
  const today = new Map();
  /** @type {Map<number, Map<string, DayEntry>>} the rolls held by a quest, a save or the dungeon entered, by map id */
  const held = new Map();
  /** @type {Map<number, DayEntry>} the spawned dungeons' own rolls, one object each, so a spawn laid on one is kept */
  const own = new Map();
  /** @type {Set<number>} the dungeons to ask today's roll of */
  const wanted = new Set();
  /** @type {Set<number>} the dungeons in an ask not answered yet */
  const asking = new Set();
  /** @type {Map<number, Array<(entry: ?DayEntry) => void>>} who waits on a dungeon's roll */
  const waiters = new Map();
  let askTimer = null;
  let retryUntil = 0;
  let turnTimer = null;
  let version = 0;

  /** The roll in force for a dungeon with its day: the first one held, else today's, else null. @param {number} id */
  const entryOf = (id) => {
    const holders = held.get(id);
    if (holders?.size) return holders.values().next().value ?? null;
    return today.has(id) ? { day, roll: today.get(id) } : null;
  };

  /** A spawned dungeon's own roll, made once, or null for any other dungeon. @param {number} id */
  const ownEntryOf = (id) => {
    const made = own.get(id) ?? ownSpawnEntryOf(id);
    if (made) own.set(id, made);
    return made;
  };

  /** The roll a dungeon is laid from now: the one known, else a spawned dungeon's own, else null. @param {number} id */
  const laidRollOf = (id) => (entryOf(id) ?? ownEntryOf(id))?.roll ?? null;

  /** Tells the host the dungeons whose roll in force moved. @param {number[]} ids */
  const told = (ids) => {
    if (!ids.length) return;
    version += 1;
    onRolls(ids);
  };

  /** Answers everyone waiting on a dungeon. @param {number} id @param {?DayEntry} entry */
  const answerWaiters = (id, entry) => {
    for (const answer of waiters.get(id) ?? []) answer(entry);
    waiters.delete(id);
  };

  /** Starts day `next`'s rolls: today's are dropped and asked again. @param {number} next */
  function turnTo(next) {
    const dropped = [...today.keys()];
    today.clear();
    day = next;
    for (const id of dropped) wanted.add(id);
    told(dropped.filter((id) => !held.get(id)?.size));
    scheduleAsk(0);
  }

  /** Turns the day once this page's moment past midnight has come. A day already turned to is never turned back. */
  function turnIfDue() {
    const current = turnedDayOf(nowMs(), turnMs);
    if (current > day) turnTo(current);
  }

  /** Arms the day's turn for this page's own moment past the next midnight. */
  function armTurn() {
    if (turnTimer !== null) clearTimer(turnTimer);
    const wait = (day + 1) * DUNGEON_DAY_MS + turnMs - nowMs();
    turnTimer = setTimer(() => {
      turnTimer = null;
      turnIfDue();
      armTurn();
    }, wait);
  }

  /** Sends the gathered asks after `ms`, or once a failed ask's wait is over. @param {number} ms */
  function scheduleAsk(ms) {
    if (askTimer !== null || !wanted.size) return;
    const wait = Math.max(ms, retryUntil - nowMs());
    askTimer = setTimer(() => {
      askTimer = null;
      void ask();
    }, wait);
  }

  /** Asks the service for up to DAY_ROLLS_ASK_MAX wanted dungeons, keeps what it answers, and asks again for the rest. */
  async function ask() {
    turnIfDue();
    const ids = [...wanted].slice(0, DAY_ROLLS_ASK_MAX);
    if (!ids.length) return;
    for (const id of ids) {
      wanted.delete(id);
      asking.add(id);
    }
    /** @type {DoorAnswer} */
    const answer = await door.days(ids).catch(() => ({ ok: false, error: 'offline' }));
    for (const id of ids) asking.delete(id);
    const answeredDay = answer.ok ? answer.data?.day : null;
    // the service's day is the law's: one past this page's turns the page now, before its own moment comes
    if (Number.isInteger(answeredDay) && answeredDay > day) {
      turnTo(answeredDay);
      armTurn();
    }
    if (answeredDay !== day) {
      for (const id of ids) if (!today.has(id)) wanted.add(id);
      retryUntil = nowMs() + DAY_ROLLS_RETRY_MS;
      scheduleAsk(0);
      return;
    }
    const changed = [];
    for (const id of ids) {
      const roll = answer.data?.rolls?.[id];
      if (isDayRollFor(id, roll)) {
        today.set(id, roll);
        if (!held.get(id)?.size) changed.push(id);
      }
      answerWaiters(id, entryOf(id));
    }
    told(changed);
    scheduleAsk(0);
  }

  armTurn();

  return {
    /** The UTC day today's rolls stand for. */
    day: () => {
      turnIfDue();
      return day;
    },
    /** A count that moves each time a roll in force moves, for a reader keeping what it laid from them. */
    version: () => version,
    /**
     * The roll a dungeon is laid from now: the one a quest, a save or the entered dungeon holds, else today's, else a
     * spawned dungeon's own, else null for a lair, which stands on its map id's own layout until its roll comes.
     * @param {number} id
     */
    rollOf(id) {
      turnIfDue();
      return laidRollOf(id);
    },
    /**
     * The roll held or come for a dungeon, with its day, or null while none has.
     * @param {number} id
     * @returns {?DayEntry}
     */
    entryOf(id) {
      turnIfDue();
      return entryOf(id);
    },
    /**
     * Asks today's rolls of the dungeons not held yet, gathered with the asks around them.
     * @param {Iterable<number>} ids
     */
    want(ids) {
      turnIfDue();
      for (const id of ids)
        if (isRerollingId(id) && !today.has(id) && !asking.has(id) && !held.get(id)?.size) wanted.add(id);
      scheduleAsk(DAY_ROLLS_GATHER_MS);
    },
    /**
     * The roll in force for a dungeon, waited for up to `waitMs` when none is held yet. Answers null for a dungeon that
     * does not reroll, or when no roll came in time: it stands as inForce says.
     * @param {number} id @param {number} waitMs
     * @returns {Promise<?DayEntry>}
     */
    ready(id, waitMs) {
      turnIfDue();
      const entry = entryOf(id);
      if (entry || !isRerollingId(id)) return Promise.resolve(entry);
      return new Promise((resolve) => {
        const answer = (/** @type {?DayEntry} */ found) => {
          clearTimer(timeout);
          resolve(found);
        };
        const timeout = setTimer(() => {
          const list = waiters.get(id) ?? [];
          waiters.set(
            id,
            list.filter((waiting) => waiting !== answer),
          );
          resolve(null);
        }, waitMs);
        waiters.set(id, [...(waiters.get(id) ?? []), answer]);
        if (!today.has(id) && !asking.has(id)) wanted.add(id);
        scheduleAsk(0);
      });
    },
    /**
     * What a quest, a save or an entry keeps of a dungeon that rerolls: the roll in force with its day, or, when none
     * has come yet, a spawned dungeon's own roll or a lair's map id's own layout (a null roll) - the layout the page
     * stands now each way. Null for a dungeon that does not reroll.
     * @param {number} id
     * @returns {?DayEntry}
     */
    inForce(id) {
      turnIfDue();
      return entryOf(id) ?? ownEntryOf(id) ?? (isRerollingId(id) ? { day, roll: null } : null);
    },
    /**
     * Holds a roll for a dungeon under `holder` (a quest's id, 'save', 'inside'), so the dungeon is laid from it whatever
     * day it is; a null roll holds the map id's own layout. A roll that is not one for the dungeon holds nothing.
     * @param {number} id @param {unknown} entry @param {string} holder
     * @returns {boolean} whether it is held
     */
    hold(id, entry, holder) {
      const kept = /** @type {any} */ (entry);
      const isLayout = kept?.roll === null ? isRerollingId(id) : isDayRollFor(id, kept?.roll);
      if (!kept || !Number.isInteger(kept.day) || !isLayout) return false;
      const before = laidRollOf(id);
      const holders = held.get(id) ?? new Map();
      holders.set(holder, Object.freeze({ day: kept.day, roll: kept.roll }));
      held.set(id, holders);
      if (before !== laidRollOf(id)) told([id]);
      return true;
    },
    /**
     * Lets go of what `holder` held for a dungeon. A dungeon no longer held is asked for today's roll, which was not
     * asked while it was held.
     * @param {number} id @param {string} holder
     */
    release(id, holder) {
      const holders = held.get(id);
      if (!holders?.has(holder)) return;
      const before = laidRollOf(id);
      holders.delete(holder);
      if (!holders.size) held.delete(id);
      if (before !== laidRollOf(id)) told([id]);
      if (!held.has(id) && !today.has(id) && !asking.has(id)) {
        wanted.add(id);
        scheduleAsk(DAY_ROLLS_GATHER_MS);
      }
    },
    /** Stops the book's timers: the page is leaving the world. */
    stop() {
      for (const timer of [askTimer, turnTimer]) if (timer !== null) clearTimer(timer);
      askTimer = null;
      turnTimer = null;
    },
  };
}
