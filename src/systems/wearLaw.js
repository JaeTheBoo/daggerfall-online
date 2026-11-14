// @ts-check
// What a character wears, by one law its page and the game server both read: the slots a piece may be worn in
// (equip.js, characters/equipTable.js), whether a whole worn set is one the equip table could hold, and the set laid
// on a sheet through the table's own act. A page tells its game server each worn set as it changes
// (scenes/gsWearHost.js). The server judges it on its own copy of the character and lays it on the sheet every roll
// reads (game-server/src/seatWear.js). A set the server refuses, the page lays back as the server holds it.
import { EQUIP_SLOTS, ITEM_HANDS, equipTableOf, getEquipSlot, getItemHands, mayHold, isForbiddenEquip, unequipSlot, equipItemAt, oneEquipAct } from './equip.js';
import { BOW_HAND_TEMPLATES } from '../characters/equipTable.js';
import { WEAPONS } from '../characters/weapons.js';
import { PIECE_UID_RE } from '../net/realm/pieceBookShape.js';

/** The hands, the right first. */
const HANDS = Object.freeze([EQUIP_SLOTS.RightHand, EQUIP_SLOTS.LeftHand]);
/** How often a lay goes over its set: a bow put in the left clears both hands where the bow reads as two-handed. */
const LAY_PASSES = 2;

const record = (/** @type {unknown} */ v) => !!v && typeof v === 'object' && !Array.isArray(v);
const named = (/** @type {any} */ it) => record(it) && typeof it.uid === 'string' && PIECE_UID_RE.test(it.uid);
const isBow = (/** @type {any} */ it) => BOW_HAND_TEMPLATES.includes(it?.templateIndex);
/** Whether `a` is the piece `b`: one record, or one id (a worn single split off its stack keeps the stack's id). */
const same = (/** @type {any} */ a, /** @type {any} */ b) => a === b || (named(a) && named(b) && a.uid === b.uid);
/** A pack's pieces by id, a worn one ahead of another with its id. @param {any} entity @returns {Map<string, any>} */
function piecesById(entity) {
  const byId = new Map();
  for (const it of Array.isArray(entity?.items) ? entity.items : []) if (named(it) && (!byId.has(it.uid) || it.equipSlot != null)) byId.set(it.uid, it);
  return byId;
}

/**
 * The worn set of `entity` as its page tells it: each piece of its equip table that carries an id, with its slot, in
 * slot order. A piece with no id is left out: nothing can name it.
 * @param {any} entity @returns {[string, number][]}
 */
export function wornOf(entity) {
  const table = equipTableOf(entity);
  /** @type {[string, number][]} */
  const out = [];
  for (let s = 0; s < table.length; s++) if (named(table[s])) out.push([table[s].uid, s]);
  return out;
}

/**
 * The slots of `entity`'s equip table that hold a piece with no id: a piece the home has not named yet, or one it never
 * names. Nothing can name it in a worn set, so its server leaves each such slot as it holds it.
 * @param {any} entity @returns {number[]}
 */
export function unnamedSlots(entity) {
  const table = equipTableOf(entity);
  const out = [];
  for (let s = 0; s < table.length; s++) if (table[s] && !named(table[s])) out.push(s);
  return out;
}

/** One string for a worn set and its unnamed slots, so two are compared at a glance. @param {[string, number][]} worn @param {number[]} [keep] */
export const wornKey = (worn, keep = []) => `${worn.map(([u, s]) => `${u}@${s}`).join(',')}|${keep.join(',')}`;

/**
 * The slots `item` may be worn in: the slot or the pair its rule names (equipTable.js getEquipSlot), a weapon's hands
 * by the hand law (equip.js mayHold), and none for an arrow or a piece no slot takes. A bow goes in either hand: the
 * right holds it in both, the left with Bow Left Hand With Switching on, which is the page's own setting.
 * @param {any} item @returns {number[]}
 */
export function wearSlots(item) {
  if (!record(item)) return [];
  if (item.group === 'Weapons') {
    if (item.templateIndex === WEAPONS.Arrow) return [];
    return isBow(item) ? [...HANDS] : HANDS.filter((h) => mayHold(item, h));
  }
  // the pair's second slot is the one its rule gives once the first is taken
  const probe = {};
  const first = getEquipSlot(probe, item);
  if (first === EQUIP_SLOTS.None) return [];
  equipTableOf(probe)[first] = item;
  const second = getEquipSlot(probe, item);
  return second === first ? [first] : [first, second];
}

/** Whether a piece in the right hand holds both: a two-handed weapon, or a bow, which the right holds only so. @param {any} it */
const holdsBoth = (it) => it?.group === 'Weapons' && (isBow(it) || getItemHands(it) === ITEM_HANDS.Both);

/**
 * Whether worn set `worn` is one `entity` may wear: each piece its own (a piece of its pack, by id), each in a slot its
 * rule allows and no two in one, nothing in the left hand beside a piece held in both, and no piece put on that its
 * class may not wear (equip.js isForbiddenEquip). A piece worn already passes that, as a class's starting gear does.
 * A broken piece is the inventory's own refusal, and a copy's wear may lag its page's, so it is not judged here.
 * Answers `{ ok: true, bySlot }`, or `{ ok: false, why }`: 'slot', 'hands', 'forbidden', or 'unheld' with the ids.
 * @param {any} entity @param {[string, number][]} worn
 * @returns {{ ok: true, bySlot: Map<number, any> } | { ok: false, why: string, unheld?: string[] }}
 */
export function wearVerdict(entity, worn) {
  const byId = piecesById(entity);
  const table = equipTableOf(entity);
  /** @type {Map<number, any>} */
  const bySlot = new Map();
  const unheld = [];
  for (const [uid, slot] of worn) {
    const it = byId.get(uid);
    if (!it) {
      unheld.push(uid);
      continue;
    }
    if (bySlot.has(slot) || !wearSlots(it).includes(slot)) return { ok: false, why: 'slot' };
    if (!table.some((w) => same(w, it)) && isForbiddenEquip(entity.career, it)) return { ok: false, why: 'forbidden' };
    bySlot.set(slot, it);
  }
  if (unheld.length) return { ok: false, why: 'unheld', unheld };
  const right = bySlot.get(EQUIP_SLOTS.RightHand);
  if (right && holdsBoth(right) && bySlot.has(EQUIP_SLOTS.LeftHand)) return { ok: false, why: 'hands' };
  return { ok: true, bySlot };
}

/**
 * The pieces of `entity` a worn set names, by slot: those it holds, unjudged. A set judged once is laid again so on a
 * sheet read afresh, and a page lays the set its server holds so.
 * @param {any} entity @param {[string, number][]} worn @returns {Map<number, any>}
 */
export function wornPieces(entity, worn) {
  const byId = piecesById(entity);
  /** @type {Map<number, any>} */
  const bySlot = new Map();
  for (const [uid, slot] of worn) if (byId.has(uid) && !bySlot.has(slot)) bySlot.set(slot, byId.get(uid));
  return bySlot;
}

/**
 * Lays worn set `bySlot` on `entity` through the equip table's own act, so its armour, the folds of what it wears
 * and the held powers follow as they do on the page: each piece with an id that is not in its slot of the set comes
 * off, then each piece of the set goes into its slot, the left hand before the right. A piece with no id stays unless
 * a piece of the set takes its slot, and so does what stands in a slot of `keep` (unnamedSlots of the page that told
 * the set). One act, told once. Answers whether anything moved.
 * @param {any} entity @param {Map<number, any>} bySlot @param {number[]} [keep]
 */
export function layWorn(entity, bySlot, keep = []) {
  const table = equipTableOf(entity);
  let moved = false;
  oneEquipAct(() => {
    for (let s = 0; s < table.length; s++) {
      if (!named(table[s]) || keep.includes(s) || same(bySlot.get(s), table[s])) continue;
      unequipSlot(entity, s);
      moved = true;
    }
    const order = [...bySlot].sort(([a], [b]) => (a === EQUIP_SLOTS.RightHand ? 1 : b === EQUIP_SLOTS.RightHand ? -1 : a - b));
    for (let pass = 0; pass < LAY_PASSES; pass++)
      for (const [s, it] of order) {
        if (same(table[s], it)) continue;
        if (it.equipSlot != null && same(table[it.equipSlot], it)) unequipSlot(entity, it.equipSlot);
        equipItemAt(entity, it, s);
        moved = true;
      }
  });
  return moved;
}
