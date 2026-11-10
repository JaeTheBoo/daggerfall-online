// A character as the game server holds it while it is played. It is loaded once from its rows and changed only
// through this object, which remembers what each change touched. `take` hands those rows out once, as text, for the
// journal and the next save, so a save writes only what moved. Nothing here reads a clock, a file or the network.
import { PIECE_UID_RE } from '../../../src/net/realm/pieceBookShape.js';
import { SERVER_FIELDS } from '../../../src/net/realm/saveOwners.js';

/** The gap left between two positions in a place: a new row goes after the last, and none is renumbered for it. */
export const POS_STEP = 1024;

/**
 * A character as the store reads it (characterStore.js loadCharacter).
 * @typedef {{ player: string, seq: number, name: string | null, level: number | null, gold: number | null, sheet: Record<string, any>,
 *   items: { uid: string, place: string, pos: number, item: any }[],
 *   stacks: { place: string, pos: number, kind: string, n: number, item: any }[],
 *   parts: { part: string, sum: string, bytes: number, data: Uint8Array }[] }} LoadedCharacter
 */
/**
 * What changed since the last take, as rows of text: `n` its number, one past the last. A save applies it whole.
 * @typedef {{ n: number, cols?: [string | null, number | null, number | null], sheet?: Record<string, string | null>,
 *   items?: [string, string, number, string][], gone?: string[],
 *   piles?: [string, number, string, number, string][], pilesGone?: [string, number][],
 *   parts?: [string, string, number, string][], partsGone?: string[] }} Changes
 */

const pileKey = (/** @type {string} */ place, /** @type {number} */ pos) => `${pos}@${place}`;
const count = (/** @type {unknown} */ n) => Number.isSafeInteger(n) && /** @type {number} */ (n) > 0;
const noChanges = () => ({ cols: false, sheet: new Set(), items: new Set(), gone: new Set(), piles: new Set(), pilesGone: new Map(), parts: new Set(), partsGone: new Set() });

export class LiveCharacter {
  /** @param {string} id @param {LoadedCharacter} rows */
  constructor(id, rows) {
    this.id = id;
    this.player = rows.player;
    /** The number of the last change taken, and of the last one the store holds. */
    this.rev = rows.seq;
    this.saved = rows.seq;
    this.name = rows.name;
    this.level = rows.level;
    this.gold = rows.gold;
    this.sheet = rows.sheet;
    /** @type {Map<string, { uid: string, place: string, pos: number, item: any }>} */
    this.items = new Map();
    /** @type {Map<string, { place: string, pos: number, kind: string, n: number, item: any }>} */
    this.piles = new Map();
    /** Each place's rows, and the last position in use there. @type {Map<string, { items: Set<string>, piles: Set<string>, top: number }>} */
    this.places = new Map();
    /** What is the player's own, packed as the store keeps it: never opened here. @type {Map<string, { sum: string, bytes: number, data: Uint8Array }>} */
    this.parts = new Map();
    for (const r of rows.items) {
      this.items.set(r.uid, r);
      this.#at(r.place, r.pos).items.add(r.uid);
    }
    for (const r of rows.stacks) {
      const key = pileKey(r.place, r.pos);
      this.piles.set(key, r);
      this.#at(r.place, r.pos).piles.add(key);
    }
    for (const p of rows.parts) this.parts.set(p.part, { sum: p.sum, bytes: p.bytes, data: p.data });
    this.touched = noChanges();
    /** Called at the first change after a take, so its holder collects the changes once the act is done. @type {((c: LiveCharacter) => void) | null} */
    this.onChange = null;
    this.changed = false;
  }

  /** The place's record, made if it is new, its top raised to `pos`. */
  #at(/** @type {string} */ place, /** @type {number} */ pos) {
    let at = this.places.get(place);
    if (!at) this.places.set(place, (at = { items: new Set(), piles: new Set(), top: -POS_STEP }));
    if (pos > at.top) at.top = pos;
    return at;
  }

  #note() {
    if (this.changed) return;
    this.changed = true;
    this.onChange?.(this);
  }

  /** The next position at the end of `place`. @param {string} place */
  end(place) {
    return (this.places.get(place)?.top ?? -POS_STEP) + POS_STEP;
  }

  /**
   * A single piece put at the end of `place` under `uid`, which no piece of this character may hold already (an id
   * is one piece: the store refuses it twice across characters too). @param {string} uid @param {any} item @param {string} place
   */
  put(uid, item, place) {
    if (!PIECE_UID_RE.test(uid)) throw new Error(`no piece id: ${uid}`);
    if (this.items.has(uid)) throw new Error(`piece ${uid} is here already`);
    const pos = this.end(place);
    this.items.set(uid, { uid, place, pos, item });
    this.#at(place, pos).items.add(uid);
    this.touched.gone.delete(uid);
    this.touched.items.add(uid);
    this.#note();
  }

  /** The piece taken out: its record, or null where the character holds none under `uid`. @param {string} uid */
  drop(uid) {
    const row = this.items.get(uid);
    if (!row) return null;
    this.items.delete(uid);
    this.places.get(row.place)?.items.delete(uid);
    this.touched.items.delete(uid);
    this.touched.gone.add(uid);
    this.#note();
    return row.item;
  }

  /** The piece moved to the end of `place`. False where there is none. @param {string} uid @param {string} place */
  move(uid, place) {
    const row = this.items.get(uid);
    if (!row) return false;
    this.places.get(row.place)?.items.delete(uid);
    row.place = place;
    row.pos = this.end(place);
    this.#at(place, row.pos).items.add(uid);
    this.touched.items.add(uid);
    this.#note();
    return true;
  }

  /** The piece's record replaced (worn down, repaired, enchanted). False where there is none. @param {string} uid @param {any} item */
  alter(uid, item) {
    const row = this.items.get(uid);
    if (!row) return false;
    row.item = item;
    this.touched.items.add(uid);
    this.#note();
    return true;
  }

  /** How many of `kind` the character holds in `place`. @param {string} place @param {string} kind */
  held(place, kind) {
    let n = 0;
    for (const key of this.places.get(place)?.piles ?? []) {
      const row = this.piles.get(key);
      if (row?.kind === kind) n += row.n;
    }
    return n;
  }

  /**
   * `n` of a stacking kind added in `place`: onto the pile of that kind there, or a new pile of `item` at the end.
   * @param {string} place @param {string} kind @param {number} n @param {any} item
   */
  pile(place, kind, n, item) {
    if (!count(n)) throw new Error(`no count: ${n}`);
    for (const key of this.places.get(place)?.piles ?? []) {
      const row = this.piles.get(key);
      if (row?.kind !== kind) continue;
      row.n += n;
      row.item = { ...row.item, stackCount: row.n };
      this.touched.piles.add(key);
      this.#note();
      return;
    }
    const pos = this.end(place);
    const key = pileKey(place, pos);
    this.piles.set(key, { place, pos, kind, n, item: { ...item, stackCount: n } });
    this.#at(place, pos).piles.add(key);
    this.touched.pilesGone.delete(key);
    this.touched.piles.add(key);
    this.#note();
  }

  /** `n` of a stacking kind taken from `place`. False, and nothing taken, where it holds fewer. @param {string} place @param {string} kind @param {number} n */
  unpile(place, kind, n) {
    if (!count(n) || this.held(place, kind) < n) return false;
    const at = this.places.get(place);
    let left = n;
    for (const key of [...(at?.piles ?? [])]) {
      const row = this.piles.get(key);
      if (row?.kind !== kind) continue;
      const took = Math.min(left, row.n);
      row.n -= took;
      left -= took;
      if (row.n > 0) {
        row.item = { ...row.item, stackCount: row.n };
        this.touched.piles.add(key);
      } else {
        this.piles.delete(key);
        at?.piles.delete(key);
        this.touched.piles.delete(key);
        this.touched.pilesGone.set(key, [row.place, row.pos]);
      }
      if (!left) break;
    }
    this.#note();
    return true;
  }

  /** Gold added to the purse. @param {number} n */
  earn(n) {
    if (!count(n)) throw new Error(`no amount: ${n}`);
    this.gold = (this.gold ?? 0) + n;
    this.touched.cols = true;
    this.#note();
  }

  /** Gold paid from the purse. False, and nothing paid, where it holds less. @param {number} n */
  pay(n) {
    if (!count(n) || (this.gold ?? 0) < n) return false;
    this.gold = (this.gold ?? 0) - n;
    this.touched.cols = true;
    this.#note();
    return true;
  }

  /** One of the server's own fields set, or taken away with `undefined`. @param {string} field @param {unknown} value */
  set(field, value) {
    if (field === 'level' && Number.isSafeInteger(value)) {
      this.level = /** @type {number} */ (value);
      this.touched.cols = true;
    } else {
      if (!Object.hasOwn(SERVER_FIELDS, field)) throw new Error(`${field} is not the server's field`);
      if (value === undefined) delete this.sheet[field];
      else this.sheet[field] = value;
      this.touched.sheet.add(field);
    }
    this.#note();
  }

  /** One part of what is the player's own replaced as it came, packed, or dropped with null. @param {string} name @param {{ sum: string, bytes: number, data: Uint8Array } | null} part */
  setPart(name, part) {
    if (part) {
      if (this.parts.get(name)?.sum === part.sum) return;
      this.parts.set(name, part);
      this.touched.partsGone.delete(name);
      this.touched.parts.add(name);
    } else {
      if (!this.parts.delete(name)) return;
      this.touched.parts.delete(name);
      this.touched.partsGone.add(name);
    }
    this.#note();
  }

  /** What changed since the last take, as rows of text, or null. Each take is the next change's number. @returns {Changes | null} */
  take() {
    if (!this.changed) return null;
    const t = this.touched;
    this.touched = noChanges();
    this.changed = false;
    this.rev += 1;
    /** @type {Changes} */
    const out = { n: this.rev };
    if (t.cols) out.cols = [this.name, this.level, this.gold];
    if (t.sheet.size) out.sheet = Object.fromEntries([...t.sheet].map((f) => [f, f in this.sheet ? JSON.stringify(this.sheet[f]) : null]));
    if (t.items.size) {
      out.items = [...t.items].map((uid) => {
        const r = /** @type {{ uid: string, place: string, pos: number, item: any }} */ (this.items.get(uid));
        return [uid, r.place, r.pos, JSON.stringify(r.item)];
      });
    }
    if (t.gone.size) out.gone = [...t.gone];
    if (t.piles.size) {
      out.piles = [...t.piles].map((key) => {
        const r = /** @type {{ place: string, pos: number, kind: string, n: number, item: any }} */ (this.piles.get(key));
        return [r.place, r.pos, r.kind, r.n, JSON.stringify(r.item)];
      });
    }
    if (t.pilesGone.size) out.pilesGone = [...t.pilesGone.values()];
    if (t.parts.size) {
      out.parts = [...t.parts].map((name) => {
        const p = /** @type {{ sum: string, bytes: number, data: Uint8Array }} */ (this.parts.get(name));
        return [name, p.sum, p.bytes, Buffer.from(p.data.buffer, p.data.byteOffset, p.data.byteLength).toString('base64')];
      });
    }
    if (t.partsGone.size) out.partsGone = [...t.partsGone];
    return out;
  }

  /** The character as rows, in order, for the save the game loads (characterRows.js saveOf) and for a test to compare. */
  rows() {
    const byPlace = (/** @type {{ place: string, pos: number }} */ a, /** @type {{ place: string, pos: number }} */ b) => (a.place < b.place ? -1 : a.place > b.place ? 1 : a.pos - b.pos);
    return { name: this.name, level: this.level, gold: this.gold, sheet: this.sheet, items: [...this.items.values()].sort(byPlace), stacks: [...this.piles.values()].sort(byPlace) };
  }
}

/**
 * Changes gathered for one save: the newest row under each key, so a piece changed ten times is written once.
 * @typedef {{ n: number, cols: Changes['cols'] | null, sheet: Map<string, string | null>, items: Map<string, [string, string, number, string]>, gone: Set<string>,
 *   piles: Map<string, [string, number, string, number, string]>, pilesGone: Map<string, [string, number]>,
 *   parts: Map<string, [string, string, number, string]>, partsGone: Set<string> }} Gathered
 */
/** @returns {Gathered} */
export const gathered = () => ({ n: 0, cols: null, sheet: new Map(), items: new Map(), gone: new Set(), piles: new Map(), pilesGone: new Map(), parts: new Map(), partsGone: new Set() });

/** `next` laid over what `into` gathered: the later row under a key stands. @param {Gathered} into @param {Changes} next */
export function gather(into, next) {
  into.n = next.n;
  if (next.cols) into.cols = next.cols;
  for (const [f, v] of Object.entries(next.sheet ?? {})) into.sheet.set(f, v);
  for (const row of next.items ?? []) {
    into.gone.delete(row[0]);
    into.items.set(row[0], row);
  }
  for (const uid of next.gone ?? []) {
    into.items.delete(uid);
    into.gone.add(uid);
  }
  for (const row of next.piles ?? []) {
    const key = pileKey(row[0], row[1]);
    into.pilesGone.delete(key);
    into.piles.set(key, row);
  }
  for (const at of next.pilesGone ?? []) {
    const key = pileKey(at[0], at[1]);
    into.piles.delete(key);
    into.pilesGone.set(key, at);
  }
  for (const row of next.parts ?? []) {
    into.partsGone.delete(row[0]);
    into.parts.set(row[0], row);
  }
  for (const name of next.partsGone ?? []) {
    into.parts.delete(name);
    into.partsGone.add(name);
  }
  return into;
}

/** What was gathered, as one set of changes a save applies. @param {Gathered} g @returns {Changes} */
export function changesOf(g) {
  /** @type {Changes} */
  const out = { n: g.n };
  if (g.cols) out.cols = g.cols;
  if (g.sheet.size) out.sheet = Object.fromEntries(g.sheet);
  if (g.items.size) out.items = [...g.items.values()];
  if (g.gone.size) out.gone = [...g.gone];
  if (g.piles.size) out.piles = [...g.piles.values()];
  if (g.pilesGone.size) out.pilesGone = [...g.pilesGone.values()];
  if (g.parts.size) out.parts = [...g.parts.values()];
  if (g.partsGone.size) out.partsGone = [...g.partsGone];
  return out;
}
