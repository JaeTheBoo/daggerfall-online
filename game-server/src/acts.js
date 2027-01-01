// Which door and platform records a seat's word is taken for. The room's state is shared, so one
// seat's record moves it for all. A record that opens something must come from a body within reach
// of it or of something up its chain the player sets off, or down the chain of something it opened;
// one that shuts something may come from anywhere, since a far platform returns by itself. Before its
// first position a seat's records are the state it joined with: those stand only in a room it has
// alone. A lock's pick is still the client's roll, so a locked door within reach opens on its word. A
// lock a positioned body within reach takes off is a pick for Lockpicking, with its `pick` frame's snaps.
import { validActionRecord, sharedRecord, MAGIC_LOCK_THRESHOLD, TRIGGER_GATE } from '../../src/world/actionSystem.js';
import { TRIGGER_FLAGS } from '../../src/world/rdbLayout.js';

/** Metres from a body to what it opens: past the game's activation reach, for a spell's and a step's. */
export const ACT_REACH_M = 8;
/** How long a chain stays armed: past the slowest chain's travel. */
export const ACT_CHAIN_MS = 60_000;

/** How long the snaps a `pick` frame names wait for the record that takes their door's lock off. */
export const PICK_DUE_MS = 10_000;
/** The most doors a seat's snaps wait on at once. */
export const PICKS_DUE_MAX = 4;

const OPENED = new Set(['forward', 'end']);
const NO_PICK = Object.freeze({ picked: 0, snaps: 0 });
const PICKED_BEFORE = Object.freeze({ picked: 0, snaps: 0, again: 1 });

/** Whether a lock is one a pick can open (actionSystem.js attemptLockpicking: a magic lock has no pick). */
const pickable = (o) => (o.currentLockValue ?? 0) > 0 && o.currentLockValue < MAGIC_LOCK_THRESHOLD;
/** Whether a record takes off a lock a pick can open. */
const picks = (rec, o) => rec.lock != null && rec.lock < o.currentLockValue && pickable(o);

/** Whether the player sets an object off with a click, a blow, a step or a door's own push (its TRIGGER_GATE row). */
const setOffByPlayer = (o) => (TRIGGER_GATE[o.triggerFlag ?? TRIGGER_FLAGS.None]?.length ?? 0) > 0;

/** @type {WeakMap<any, { size: number, ups: Map<any, any[]> }>} per action graph, the objects that set each one off */
const UPS = new WeakMap();

/**
 * The objects that set each object off, by their chain or as a switch, built once per action graph and again if the graph grows.
 * @param {any} actions @returns {Map<any, any[]>}
 */
function upsOf(actions) {
  const built = UPS.get(actions);
  if (built && built.size === actions.objects.size) return built.ups;
  const ups = new Map();
  for (const o of actions.objects.values()) {
    for (const next of actions.reachedBy(o)) ups.set(next, [...(ups.get(next) ?? []), o]);
  }
  UPS.set(actions, { size: actions.objects.size, ups });
  return ups;
}

/** A character's picks in a room (seatPicks.js): the locks it counted, and the snaps counted against `most` lockpicks. */
export const pickLot = () => ({ locks: new Set(), snapped: 0, most: 0 });

/** The room's own records of the objects `keys` names, as a peer's `applyRemote` takes them. */
export function stateOf(actions, keys) {
  const wanted = new Set(keys);
  return (actions.collectSaveData?.() ?? []).filter((r) => wanted.has(r.key)).map(sharedRecord);
}

/** The metres from a point to an object's box, or to where it stands when it has none: a flat's own point (its live
 *  place for one that moves), or a model's. */
export function metresTo(o, at) {
  const box = o.aabb;
  const min = box?.min ?? o.pos ?? o.origin ?? [o.matrix?.[12] ?? 0, o.matrix?.[13] ?? 0, o.matrix?.[14] ?? 0];
  const max = box?.max ?? min;
  return Math.hypot(...[0, 1, 2].map((k) => Math.max(min[k] - at[k], 0, at[k] - max[k])));
}

export class ActGate {
  /**
   * `lot` is the character's picks in the room (seatPicks.js picksOf), shared by its seats; `boxes` the level's locked
   * chests and crates by place (levels.js).
   * @param {any} actions @param {{ lot?: ReturnType<typeof pickLot>|null, boxes?: Map<string, { lock: number, aabb: any }>|null }} [opts]
   */
  constructor(actions, { lot = null, boxes = null } = {}) {
    this.actions = actions;
    /** @type {Map<string, number>} what this seat's openings armed, and until when */
    this.armed = new Map();
    this.lot = lot ?? pickLot();
    this.boxes = boxes;
    /** @type {Map<string, { sn: number, until: number }>} snaps a `pick` frame named, waiting for their door's record */
    this.due = new Map();
  }

  /**
   * `picked` counts the locks taken off within reach for the first time in the character's lot, `snaps` the picks that
   * snapped on them, and `again` the locks it had counted before.
   * @returns {{ admitted: any[], refused: { key: string, metres: number }[], picked: number, snaps: number, again: number }}
   */
  admit(records, { at, sole, nowMs }) {
    if (!at) return { admitted: sole ? records : [], refused: [], picked: 0, snaps: 0, again: 0 };
    const admitted = [];
    const refused = [];
    let picked = 0;
    let snaps = 0;
    let again = 0;
    const read = [];
    for (const raw of records) {
      const rec = validActionRecord(raw);
      const o = rec && this.actions.objects.get(rec.key);
      if (o) read.push({ raw, rec, o });
    }
    // A page lists a block's models before its flats, so a lever's record can come after the platforms it moves:
    // whatever the body opens within reach arms its chain before any record is judged.
    for (const { rec, o } of read) if (this._opens(rec, o) && metresTo(o, at) <= ACT_REACH_M) this._arm(o, nowMs);
    for (const { raw, rec, o } of read) {
      if (this._opens(rec, o)) {
        const metres = metresTo(o, at);
        if (metres > ACT_REACH_M && !(this.armed.get(rec.key) > nowMs) && !this._setOffNear(o, at)) {
          refused.push({ key: rec.key, metres });
          continue;
        }
        if (metres <= ACT_REACH_M && picks(rec, o) && !this.lot.locks.has(rec.key)) {
          this.lot.locks.add(rec.key);
          picked++;
          snaps += this._snapsOn(rec.key, nowMs);
        } else if (metres <= ACT_REACH_M && picks(rec, o)) again++;
        this._arm(o, nowMs);
      }
      admitted.push(raw);
    }
    return { admitted, refused, picked, snaps, again };
  }

  /**
   * A lock the seat opened in its window (gsWire.js readGsPick). A door's snaps wait for the record that takes its lock
   * off (admit). A chest or a crate sends no record, so it counts here, from a body within reach of a lock the level
   * gives it. @param {{ k: string, sn: number, b: boolean }} read @returns {{ picked: number, snaps: number, again?: number }}
   */
  pick({ k, sn, b }, { at, nowMs }) {
    if (!b) {
      const o = this.actions.objects.get(k);
      if (o && pickable(o) && !this.lot.locks.has(k)) this._wait(k, sn, nowMs);
      return NO_PICK;
    }
    const box = this.boxes?.get(k);
    const key = `box:${k}`;
    if (!at || !box || metresTo(box, at) > ACT_REACH_M) return NO_PICK;
    if (this.lot.locks.has(key)) return PICKED_BEFORE;
    this.lot.locks.add(key);
    return { picked: 1, snaps: sn };
  }

  /** Snaps wait on door `key`, a later frame's in place of an earlier one; past PICKS_DUE_MAX the oldest goes. */
  _wait(key, sn, nowMs) {
    this.due.delete(key);
    if (this.due.size >= PICKS_DUE_MAX) this.due.delete(this.due.keys().next().value);
    this.due.set(key, { sn, until: nowMs + PICK_DUE_MS });
  }

  /** The snaps waiting on door `key` while they are fresh, spent. */
  _snapsOn(key, nowMs) {
    const due = this.due.get(key);
    this.due.delete(key);
    return due && due.until > nowMs ? due.sn : 0;
  }

  /** Whether a record moves an object toward open, or takes a lock off. */
  _opens(rec, o) {
    if (rec.lock != null && rec.lock < (o.currentLockValue ?? 0)) return true;
    if (OPENED.has(rec.state) && !OPENED.has(o.state)) return true;
    return rec.moveState != null && OPENED.has(rec.moveState) && !OPENED.has(o.moveState);
  }

  /**
   * Whether the body stands within reach of something up `o`'s chain that the player sets off. A riddle answered, a
   * relay pressed or a lever pulled back sends no opening record of its own, but DFU's Play still sets off its chain.
   * @param {any} o @param {number[]} at @returns {boolean}
   */
  _setOffNear(o, at) {
    const ups = upsOf(this.actions);
    const seen = new Set([o]);
    let walk = ups.get(o) ?? [];
    while (walk.length) {
      const above = [];
      for (const up of walk) {
        if (seen.has(up)) continue;
        seen.add(up);
        if (setOffByPlayer(up) && metresTo(up, at) <= ACT_REACH_M) return true;
        above.push(...(ups.get(up) ?? []));
      }
      walk = above;
    }
    return false;
  }

  /** Arms everything down an opened object's chain, and what a switch in it turns on. */
  _arm(o, nowMs) {
    const seen = new Set([o]);
    // a set is walked in the order it grows, so what each one reaches is walked too
    for (const from of seen)
      for (const next of this.actions.reachedBy(from)) {
        if (seen.has(next)) continue;
        seen.add(next);
        this.armed.set(next.key, nowMs + ACT_CHAIN_MS);
      }
  }
}
