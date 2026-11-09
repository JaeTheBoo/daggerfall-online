// Which door and platform records a seat's word is taken for. The room's state is shared, so one
// seat's record moves it for all. A record that opens something must come from a body within reach
// of it, or down the chain of something it opened; one that shuts something may come from anywhere,
// since a far platform returns by itself. Before its first position a seat's records are the
// state it joined with: those stand only in a room it has alone. A lock's pick is still the
// client's roll, so a locked door within reach opens on its word. A lock a positioned body within
// reach takes off is a pick, for the seat's Lockpicking: the snaps before it are the client's alone.
import { validActionRecord, sharedRecord, MAGIC_LOCK_THRESHOLD } from '../../src/world/actionSystem.js';

/** Metres from a body to what it opens: past the game's activation reach, for a spell's and a step's. */
export const ACT_REACH_M = 8;
/** How long a chain stays armed: past the slowest chain's travel. */
export const ACT_CHAIN_MS = 60_000;

const OPENED = new Set(['forward', 'end']);

/** Whether a record takes off a lock a pick can open (actionSystem.js attemptLockpicking: a magic lock has no pick). */
const picks = (rec, o) => rec.lock != null && rec.lock < (o.currentLockValue ?? 0) && o.currentLockValue < MAGIC_LOCK_THRESHOLD;

/** The room's own records of the objects `keys` names, as a peer's `applyRemote` takes them. */
export function stateOf(actions, keys) {
  const wanted = new Set(keys);
  return (actions.collectSaveData?.() ?? []).filter((r) => wanted.has(r.key)).map(sharedRecord);
}

/** The metres from a point to an object's box, or to where it stands when it has none. */
function metresTo(o, at) {
  const box = o.aabb;
  const min = box?.min ?? [o.matrix?.[12] ?? 0, o.matrix?.[13] ?? 0, o.matrix?.[14] ?? 0];
  const max = box?.max ?? min;
  return Math.hypot(...[0, 1, 2].map((k) => Math.max(min[k] - at[k], 0, at[k] - max[k])));
}

export class ActGate {
  constructor(actions) {
    this.actions = actions;
    /** @type {Map<string, number>} what this seat's openings armed, and until when */
    this.armed = new Map();
    /** @type {Set<string>} the locks this seat picked, each counted once: a lock put back on is no new pick */
    this.picks = new Set();
  }

  /** @returns {{ admitted: any[], refused: { key: string, metres: number }[], picked: number }} */
  admit(records, { at, sole, nowMs }) {
    if (!at) return { admitted: sole ? records : [], refused: [], picked: 0 };
    const admitted = [];
    const refused = [];
    let picked = 0;
    for (const raw of records) {
      const rec = validActionRecord(raw);
      const o = rec && this.actions.objects.get(rec.key);
      if (!o) continue;
      if (this._opens(rec, o)) {
        const metres = metresTo(o, at);
        if (metres > ACT_REACH_M && !(this.armed.get(rec.key) > nowMs)) {
          refused.push({ key: rec.key, metres });
          continue;
        }
        if (metres <= ACT_REACH_M && picks(rec, o) && !this.picks.has(rec.key)) {
          this.picks.add(rec.key);
          picked++;
        }
        this._arm(o, nowMs);
      }
      admitted.push(raw);
    }
    return { admitted, refused, picked };
  }

  /** Whether a record moves an object toward open, or takes a lock off. */
  _opens(rec, o) {
    if (rec.lock != null && rec.lock < (o.currentLockValue ?? 0)) return true;
    if (OPENED.has(rec.state) && !OPENED.has(o.state)) return true;
    return rec.moveState != null && OPENED.has(rec.moveState) && !OPENED.has(o.moveState);
  }

  /** Arms everything down an opened object's chain. */
  _arm(o, nowMs) {
    const seen = new Set([o]);
    for (let next = this.actions.nextOf(o); next && !seen.has(next); next = this.actions.nextOf(next)) {
      seen.add(next);
      this.armed.set(next.key, nowMs + ACT_CHAIN_MS);
    }
  }
}
