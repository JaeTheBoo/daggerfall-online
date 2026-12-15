// @ts-check
// A craft's pieces, as its judged act answers them (actKinds.js CRAFT_KINDS, systems/item/itemActs.js). The judge runs
// the craft's own rule on the home's copy of the character and reads what it moved in the character's lists: the single
// pieces gone (`x`, by id), the ones changed (`b`, whole), the ones made (`n`), and each stacking kind's count moved in
// a list (`s`). The home lays that answer on the save it holds at once, minting each new piece's id, and tells it to the
// page, which lays the same answer on what it carries. So the piece book finds the craft's result already held, and no
// page rolls its own. Pure: the judge, the home and the page run it.
import { stacks, isJoinableStack, stackKeyOf, countOf, printOf, isPurse, PIECE_UID_RE } from './pieceBook.js';

/** The most pieces one craft's answer names in each of its lists. */
export const CRAFT_PIECES_MOST = 32;
/** The most of a stacking kind one craft moves at once. */
export const CRAFT_COUNT_MOST = 65_535;
/** The lists a craft reads and changes, by the letter its answer names them with: the pack, the wagon, the bag. */
export const CRAFT_LISTS = Object.freeze({ i: 'items', w: 'wagonItems', b: 'bagItems' });
/** @typedef {{ x?: string[], b?: any[], n?: any[], s?: [string, number, string, any?][] }} CraftPieces */

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const uidOf = (/** @type {any} */ it) => (typeof it?.uid === 'string' && PIECE_UID_RE.test(it.uid) ? it.uid : null);
const STACK_KEY_RE = /^[0-9a-z]{1,16}$/;
/** A record a craft may lay: a piece, never the purse. @param {unknown} it */
const pieceOk = (it) => record(it) && !isPurse(it);
const listOk = (/** @type {unknown} */ v, /** @type {(e: any) => boolean} */ ok) =>
  v === undefined || (Array.isArray(v) && v.length >= 1 && v.length <= CRAFT_PIECES_MOST && v.every(ok));

/**
 * Whether `pc` is a craft's answer as a judge may give it: each list within its most, every id a piece's, every
 * changed piece with its id, every count moved whole and not nothing, a rise with the record it adds. @param {unknown} pc
 */
export const craftAnswerOk = (pc) => {
  const p = /** @type {any} */ (pc);
  if (!record(p) || Object.keys(p).some((k) => !['x', 'b', 'n', 's'].includes(k))) return false;
  if (!listOk(p.x, (u) => typeof u === 'string' && PIECE_UID_RE.test(u)) || (p.x && new Set(p.x).size !== p.x.length))
    return false;
  if (
    !listOk(p.b, (it) => pieceOk(it) && !!uidOf(it) && !stacks(it)) ||
    !listOk(p.n, (it) => pieceOk(it) && !stacks(it))
  )
    return false;
  return listOk(
    p.s,
    (e) =>
      Array.isArray(e) &&
      (e.length === 3 || e.length === 4) &&
      typeof e[0] === 'string' &&
      STACK_KEY_RE.test(e[0]) &&
      Number.isSafeInteger(e[1]) &&
      e[1] !== 0 &&
      Math.abs(e[1]) <= CRAFT_COUNT_MOST &&
      Object.hasOwn(CRAFT_LISTS, e[2]) &&
      (e[1] < 0 ? e.length === 3 : pieceOk(e[3]) && stacks(e[3]) && stackKeyOf(e[3]) === e[0]),
  );
};

/** The lists of `target` a craft reads, each with its letter. @param {any} target @returns {[string, any[]][]} */
const listsOf = (target) =>
  Object.entries(CRAFT_LISTS).flatMap(([at, name]) => (Array.isArray(target?.[name]) ? [[at, target[name]]] : []));

/**
 * What a character's lists hold, as a craft's answer reads them: each single piece's record by its id, how many single
 * pieces with no id hold each record (`unnamed`, by the record's text), and each stacking kind's count in each list,
 * with a record of the kind. @param {any} target
 */
export function craftRead(target) {
  /** @type {Map<string, string>} */
  const by = new Map();
  /** @type {Map<string, number>} */
  const unnamed = new Map();
  /** @type {Map<string, { n: number, pr: Map<string, { n: number, it: any }> }>} by list and key, `at:key`, and within
   *  it by each record's print, so a rise carries the record that rose */
  const counts = new Map();
  for (const [at, list] of listsOf(target))
    for (const it of list) {
      if (!pieceOk(it)) continue;
      if (stacks(it)) {
        const k = `${at}:${stackKeyOf(it)}`;
        const was = counts.get(k) ?? { n: 0, pr: new Map() };
        const p = printOf(it);
        const one = was.pr.get(p);
        was.pr.set(p, { n: (one?.n ?? 0) + countOf(it), it: one?.it ?? it });
        counts.set(k, { n: was.n + countOf(it), pr: was.pr });
        continue;
      }
      const uid = uidOf(it);
      if (uid && !by.has(uid)) by.set(uid, JSON.stringify(it));
      if (!uid) {
        const recordText = JSON.stringify(it);
        unnamed.set(recordText, (unnamed.get(recordText) ?? 0) + 1);
      }
    }
  return { by, unnamed, counts };
}

/** A record as an answer carries it: a copy, worn in no slot, its count its own. @param {any} it */
const bare = (it) => {
  const out = JSON.parse(JSON.stringify(it));
  delete out.equipSlot;
  return out;
};

/** The record of a stacking kind whose count rose most between two reads of its prints: the one the craft made.
 *  @param {Map<string, { n: number, it: any }> | undefined} was @param {Map<string, { n: number, it: any }>} now */
function roseOf(was, now) {
  let best = null;
  let most = -Infinity;
  for (const [p, e] of now) {
    const up = e.n - (was?.get(p)?.n ?? 0);
    if (up > most) [best, most] = [e.it, up];
  }
  return best;
}

/**
 * What a craft moved in `target`'s lists since `before` (craftRead), or null for nothing. A piece gone from every list
 * is out; one whose record changed is changed; one with an id `before` did not hold is new, and so is one with no id
 * past as many of its record as `before` held with none; a stack's count moved in a list is its own row. A piece that
 * only moved between lists is no craft's.
 * @param {ReturnType<typeof craftRead>} before @param {any} target @returns {CraftPieces | null}
 */
export function craftMoved(before, target) {
  const now = craftRead(target);
  /** @type {CraftPieces} */
  const pc = {};
  const x = [...before.by.keys()].filter((u) => !now.by.has(u));
  const b = [];
  const n = [];
  // where the home gives single pieces no id, the pieces the craft never touched are no new ones
  const unnamedLeft = new Map(before.unnamed ?? []);
  for (const [, list] of listsOf(target))
    for (const it of list) {
      if (!pieceOk(it) || stacks(it)) continue;
      const uid = uidOf(it);
      if (uid && before.by.has(uid)) {
        if (before.by.get(uid) !== JSON.stringify(it) && !b.some((p) => p.uid === uid)) b.push(bare(it));
        continue;
      }
      const recordText = uid ? null : JSON.stringify(it);
      const heldBefore = recordText === null ? 0 : (unnamedLeft.get(recordText) ?? 0);
      if (heldBefore > 0) unnamedLeft.set(/** @type {string} */ (recordText), heldBefore - 1);
      else n.push(bare(it));
    }
  /** @type {[string, number, string, any?][]} */
  const s = [];
  for (const k of new Set([...before.counts.keys(), ...now.counts.keys()])) {
    const d = (now.counts.get(k)?.n ?? 0) - (before.counts.get(k)?.n ?? 0);
    if (!d) continue;
    const [at, key] = [k.slice(0, 1), k.slice(2)];
    if (d < 0) s.push([key, d, at]);
    else
      s.push([
        key,
        d,
        at,
        { ...bare(roseOf(before.counts.get(k)?.pr, /** @type {any} */ (now.counts.get(k)).pr)), stackCount: 1 },
      ]);
  }
  if (x.length) pc.x = x;
  if (b.length) pc.b = b;
  for (const it of n) delete it.uid;
  if (n.length) pc.n = n;
  if (s.length) pc.s = s;
  return Object.keys(pc).length ? pc : null;
}

/** The single piece of `target` with id `uid`, and the list it stands in, or null. @param {any} target @param {string} uid */
function standing(target, uid) {
  for (const [, list] of listsOf(target)) {
    const i = list.findIndex((it) => pieceOk(it) && !stacks(it) && uidOf(it) === uid);
    if (i >= 0) return { list, i };
  }
  return null;
}
/** How many of stacking kind `key` list `at` of `target` holds. @param {any} target @param {string} key @param {string} at */
const heldOf = (target, key, at) =>
  (target?.[CRAFT_LISTS[/** @type {keyof typeof CRAFT_LISTS} */ (at)]] ?? []).reduce(
    (/** @type {number} */ n, /** @type {any} */ it) =>
      n + (pieceOk(it) && stacks(it) && stackKeyOf(it) === key ? countOf(it) : 0),
    0,
  );

/**
 * A craft's answer laid on `target` (a save or a live character), in place: the pieces out taken, the changed ones laid
 * over their records (the fields a page may change kept), each new one into the pack under an id, and each stack's
 * count moved in its list (a fall from the unlocked and unworn first, from the back; a rise joins an unworn stack of
 * its kind and power, or stands alone). `mint` gives a new piece its id: the home's, where the page lays the ids
 * told. With `strict`, a piece or a count the lists no longer hold lays nothing and answers null. Answers the answer
 * as laid.
 * @param {any} target @param {CraftPieces} pc @param {{ mint?: (() => string) | null, strict?: boolean }} [o] @returns {CraftPieces | null}
 */
export function craftLaid(target, pc, { mint = null, strict = false } = {}) {
  if (!record(target) || !craftAnswerOk(pc)) return null;
  if (strict) {
    for (const uid of [...(pc.x ?? []), ...(pc.b ?? []).map((it) => /** @type {string} */ (uidOf(it)))])
      if (!standing(target, uid)) return null;
    for (const [key, d, at] of pc.s ?? []) if (d < 0 && heldOf(target, key, at) < -d) return null;
  }
  for (const uid of pc.x ?? []) {
    const at = standing(target, uid);
    if (at) at.list.splice(at.i, 1);
  }
  for (const put of pc.b ?? []) {
    const at = standing(target, /** @type {string} */ (uidOf(put)));
    if (!at) continue;
    const it = at.list[at.i];
    // the record as the craft made it: the slot the piece is worn in stays where the page has it
    const slot = it.equipSlot;
    for (const k of Object.keys(it)) if (!(k in put)) delete it[k];
    Object.assign(it, bare(put));
    if (slot !== undefined) it.equipSlot = slot;
  }
  /** @type {any[]} */
  const made = [];
  if ((pc.n ?? []).length && !Array.isArray(target.items)) target.items = [];
  for (const it of pc.n ?? []) {
    const piece = bare(it);
    const uid = mint ? mint() : uidOf(it);
    if (uid) piece.uid = uid;
    target.items.push(piece);
    made.push({ ...piece });
  }
  for (const [key, d, at, rec] of pc.s ?? []) {
    const name = CRAFT_LISTS[/** @type {keyof typeof CRAFT_LISTS} */ (at)];
    if (!Array.isArray(target[name])) target[name] = [];
    const list = target[name];
    if (d > 0) {
      const row = { ...bare(rec), stackCount: d };
      const same = list.find(
        (/** @type {any} */ x) =>
          pieceOk(x) &&
          isJoinableStack(x) &&
          stackKeyOf(x) === key &&
          printOf(x) === printOf(row) &&
          !!x.questItem === !!row.questItem,
      );
      if (same) same.stackCount = countOf(same) + d;
      else list.push(row);
      continue;
    }
    let owed = -d;
    // a fall spends what the player left free first: a locked or worn stack is the player's word to keep it
    for (const pass of [true, false])
      for (let i = list.length - 1; i >= 0 && owed > 0; i--) {
        const it = list[i];
        if (
          !pieceOk(it) ||
          !stacks(it) ||
          stackKeyOf(it) !== key ||
          (pass && (it.locked === true || it.equipSlot != null))
        )
          continue;
        const have = countOf(it);
        if (have <= owed) {
          list.splice(i, 1);
          owed -= have;
        } else {
          it.stackCount = have - owed;
          owed = 0;
        }
      }
  }
  return {
    ...(pc.x ? { x: [...pc.x] } : {}),
    ...(pc.b ? { b: pc.b.map(bare) } : {}),
    ...(made.length ? { n: made } : {}),
    ...(pc.s ? { s: pc.s.map((e) => /** @type {any} */ ([...e])) } : {}),
  };
}
