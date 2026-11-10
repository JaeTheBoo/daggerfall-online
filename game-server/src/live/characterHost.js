// The characters being played, held in the game server's memory. A character is read from the store once, when it
// comes in, and from then on the game server's own copy is the character: every change is made to it here. What
// changed is written to the journal at once and saved to the store a while later, each character at its own moment,
// only the rows that moved. A character that leaves is saved and then let go.
import { clearInterval, setInterval } from 'node:timers';
import { LiveCharacter, gathered, gather, changesOf } from './liveCharacter.js';
import { loadCharacter, applyChanges } from '../store/characterStore.js';
import { readChangeLog } from './changeLog.js';

/** How long a changed character waits for its save, ms: each takes its own moment between half of this and all of it. */
export const SAVE_EVERY_MS = 60_000;
/** How often the host looks for characters whose save is due, ms, and how many it starts at one look. */
export const SAVE_LOOK_MS = 1_000;
export const SAVES_A_LOOK = 64;
/** How long a save that failed waits before it is tried again, ms. */
export const SAVE_AGAIN_MS = 5_000;

/** The store over a database on this machine. @param {any} db */
export const sqliteStore = (db) => ({
  load: async (/** @type {string} */ id) => loadCharacter(db, id),
  save: async (/** @type {string} */ id, /** @type {number} */ base, /** @type {import('./liveCharacter.js').Changes} */ changes) => applyChanges(db, id, base, changes),
});

/** A character's own share of the wait, 0 to 1, from its id: the saves of many never land together. */
const shareOf = (/** @type {string} */ id) => {
  let h = 0;
  for (let i = 0; i < id.length; i++) h = (h * 31 + id.charCodeAt(i)) >>> 0;
  return (h % 1000) / 1000;
};

/**
 * The host. `store` reads a character and saves its changes (`load(id)`, `save(id, base, changes)`: false where the
 * store holds another change than `base`); `log` is the journal (changeLog.js), or none.
 * @param {{ store: { load(id: string): Promise<import('./liveCharacter.js').LoadedCharacter | null>, save(id: string, base: number, changes: import('./liveCharacter.js').Changes): Promise<boolean> },
 *   log?: ReturnType<typeof import('./changeLog.js').openChangeLog> | null, clock?: () => number, saveEveryMs?: number, timer?: boolean, onError?: (what: string, e: unknown) => void }} o
 */
export function createCharacterHost({ store, log = null, clock = Date.now, saveEveryMs = SAVE_EVERY_MS, timer = true, onError = (what, e) => console.error(`[characters] ${what}`, e) }) {
  /** @type {Map<string, LiveCharacter>} */
  const live = new Map();
  /** @type {Map<string, Promise<LiveCharacter | null>>} */
  const loading = new Map();
  /** What each character owes the store, and when. @type {Map<string, { owed: import('./liveCharacter.js').Gathered, dueAt: number, out: Promise<boolean> | null }>} */
  const owing = new Map();
  /** The characters changed since the last collection: gathered once the act that changed them is done. @type {Set<LiveCharacter>} */
  const changed = new Set();
  const counts = { loads: 0, saves: 0, changes: 0, failed: 0 };

  function collect() {
    for (const c of changed) {
      const d = c.take();
      if (!d) continue;
      counts.changes++;
      log?.append(c.id, d);
      let o = owing.get(c.id);
      if (!o) owing.set(c.id, (o = { owed: gathered(), dueAt: clock() + saveEveryMs * (0.5 + shareOf(c.id) / 2), out: null }));
      gather(o.owed, d);
    }
    changed.clear();
  }
  const noticed = (/** @type {LiveCharacter} */ c) => {
    if (!changed.size) globalThis.queueMicrotask(collect);
    changed.add(c);
  };

  /**
   * One character's owed changes saved. What changes while the save is out is owed anew, on top of it. A save
   * already out is the one answered, so nobody starts a second.
   */
  function save(/** @type {string} */ id) {
    const o = owing.get(id);
    const c = live.get(id);
    if (!o || !c) return Promise.resolve(true);
    if (o.out) return o.out;
    const sent = o.owed;
    o.owed = gathered();
    const base = c.saved;
    o.out = store
      .save(id, base, changesOf(sent))
      .then(
        (ok) => {
          if (!ok) onError(`${id}: the store holds another change than ${base}`, null);
          return ok;
        },
        (e) => {
          onError(`${id}: its save failed`, e);
          return false;
        },
      )
      .then((ok) => {
        o.out = null;
        if (ok) {
          counts.saves++;
          c.saved = sent.n;
          log?.saved(id, sent.n);
          if (o.owed.n) o.dueAt = clock() + saveEveryMs * (0.5 + shareOf(id) / 2);
          else owing.delete(id);
          return true;
        }
        // nothing is lost: what was sent goes back under what changed since, and the journal still holds it
        counts.failed++;
        const later = o.owed;
        o.owed = sent;
        if (later.n) gather(o.owed, changesOf(later));
        o.dueAt = clock() + SAVE_AGAIN_MS;
        return false;
      });
    return o.out;
  }

  /** The characters whose save is due, saved: at most SAVES_A_LOOK begun at one look. */
  function look(now = clock()) {
    collect();
    let begun = 0;
    for (const [id, o] of owing) {
      if (o.out || o.dueAt > now) continue;
      save(id);
      if (++begun >= SAVES_A_LOOK) break;
    }
    return begun;
  }
  const looking = timer ? setInterval(look, SAVE_LOOK_MS) : null;
  looking?.unref?.();

  return {
    /** The character, read from the store the first time and from memory after. Null where the store has none. @param {string} id */
    load(id) {
      const held = live.get(id);
      if (held) return Promise.resolve(held);
      let p = loading.get(id);
      if (!p) {
        p = store
          .load(id)
          .then((rows) => {
            if (!rows) return null;
            const c = new LiveCharacter(id, rows);
            c.onChange = noticed;
            live.set(id, c);
            counts.loads++;
            return c;
          })
          .finally(() => loading.delete(id));
        loading.set(id, p);
      }
      return p;
    },
    /** The character if it is held. @param {string} id */
    get: (id) => live.get(id) ?? null,
    /** Every change made so far gathered now, for a caller that cannot wait for the act to end. */
    collect,
    look,
    /** The character saved and let go. False, and it stays, where its save failed. @param {string} id */
    async unload(id) {
      collect();
      while (owing.has(id)) if (!(await save(id))) return false;
      live.delete(id);
      return true;
    },
    /** Every character saved: before the game server stops. Answers how many could not be. */
    async flush() {
      collect();
      let failed = 0;
      for (const id of [...owing.keys()]) if (!(await save(id))) failed++;
      log?.sync();
      return failed;
    },
    /**
     * What an earlier run changed and never saved, read from its journal in `dir` and saved now, each character's
     * changes past the one the store holds. Run it before anyone plays. Answers how many characters it saved.
     * @param {string} dir
     */
    async recover(dir) {
      const { changes } = readChangeLog(dir);
      let saved = 0;
      for (const [id, list] of changes) {
        const rows = await store.load(id);
        if (!rows) continue;
        const owed = gathered();
        for (const d of list) if (d.n > rows.seq) gather(owed, d);
        if (!owed.n) continue;
        if (await store.save(id, rows.seq, changesOf(owed))) saved++;
        else onError(`${id}: its journal could not be saved over change ${rows.seq}`, null);
      }
      log?.forget();
      return saved;
    },
    stop() {
      if (looking) clearInterval(looking);
    },
    stats: () => ({ held: live.size, owing: owing.size, ...counts }),
  };
}
