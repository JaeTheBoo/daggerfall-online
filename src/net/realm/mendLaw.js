// @ts-check
// A held piece's wear rises only for a cause the home holds (pieceBook.js wearVerdict). A mend the page did with a
// piece it used up (a repair kit, lamp oil, firewood, a wagon kit, a Varla Stone) is told as an offer of that piece
// used (`used` 1) naming the pieces it mended (`on`). The home lets the used piece go for nowhere and lets each named
// piece rise once, as far as that cause mends it from the wear the home holds (`rp`, as a paid repair's). A worn piece
// whose enchantment repairs objects explains a rise of any piece its tick may mend, with no word. Pure.
import { giveVerdict, pieceBookOf, stackKeyOf, stacks } from './pieceBook.js';
import { MENDS_PAID_MAX, PIECE_UID_RE, wearOk } from './pieceBookShape.js';
import { REPAIR_KIT_TEMPLATE, KIT_REPAIR, FIELD_KIT_REPAIR, kitReach } from '../recipeLaw.js';
import { toolLasts } from '../toolGifts.js';
import { TEMPLATES } from '../../systems/item/itemKinds.js';
import { templateByIndex } from '../../systems/item/itemTemplates.js';
import { isCampfireKit, CAMPFIRE_USES } from '../../systems/survival/items.js';
import { REST_ITEM, REST_ITEM_GROUP, FIREWOOD_NIGHTS } from '../../systems/rest/restItemRows.js';
import { isWagonKitItem } from '../../systems/upkeep/upkeepItemRows.js';
import { isWagonItem } from '../../systems/wagon/wagonKinds.js';
import { wagonConditionMax, KIT_MEND, WAGON_KIT_CEILING } from '../../systems/wagon/wagonUpkeep.js';
import { VARLA_STONE_TEMPLATE } from '../../systems/ayleidStones.js';
import { isEnchanted } from '../../systems/inventory.js';
import { itemEnchantments, repairsObjectsTarget, ENCHANTMENT_TYPES } from '../../systems/enchantments.js';

/** The most pieces one used piece is told to have mended: a Varla Stone mends every enchanted piece worn. */
export const MEND_ON_MAX = 16;

const useless = (/** @type {any} */ p, /** @type {number} */ t) =>
  p?.group === 'UselessItems2' && p.templateIndex === t;

/**
 * What each used piece mends: `by` whether a piece is that cause, `to` the wear it mends piece `t` to from `have`
 * (null where it mends no such piece), `many` whether it mends more than one. Each is the page's own law, in the
 * numbers its module keeps: smithItems.js useRepairKit, useItem.js's oil, camps.js feedFire, wagonUpkeep.js
 * kitMendWagon, ayleidStones.js useVarlaStone.
 * @type {readonly { by: (p: any) => boolean, to: (used: any, t: any, have: number) => number | null, many?: boolean }[]}
 */
const CAUSES = Object.freeze([
  {
    by: (p) => p?.templateIndex === REPAIR_KIT_TEMPLATE,
    to: (kit, t, have) => {
      if (toolLasts(t)) return t.maxCondition;
      if (t.group !== 'Weapons' && t.group !== 'Armor') return null;
      return Math.min(
        Math.floor(t.maxCondition * kitReach(kit)),
        have + Math.ceil(t.maxCondition * (kit.fieldKit === true ? FIELD_KIT_REPAIR : KIT_REPAIR)),
      );
    },
  },
  {
    by: (p) => useless(p, TEMPLATES.Oil),
    // the bottle's whole fill, never more than its template holds, and only into a lantern
    to: (oil, t, have) =>
      useless(t, TEMPLATES.Lantern)
        ? Math.min(
            t.maxCondition,
            have + Math.min(oil.currentCondition ?? 0, templateByIndex(TEMPLATES.Oil)?.hitPoints ?? 0),
          )
        : null,
  },
  {
    by: (p) => p?.group === REST_ITEM_GROUP && p.templateIndex === REST_ITEM.Firewood,
    to: (_, t, have) =>
      isCampfireKit(t) ? Math.min(CAMPFIRE_USES, t.maxCondition ?? CAMPFIRE_USES, have + FIREWOOD_NIGHTS) : null,
  },
  {
    by: (p) => isWagonKitItem(p),
    to: (_, t, have) => {
      if (!isWagonItem(t)) return null;
      const max = wagonConditionMax(t);
      return Math.min(Math.round(WAGON_KIT_CEILING * max), have + Math.round(KIT_MEND * max));
    },
  },
  { by: (p) => useless(p, VARLA_STONE_TEMPLATE), to: (_, t) => (isEnchanted(t) ? t.maxCondition : null), many: true },
]);

/** The wear book `b` was told of piece `uid`, else null. @param {any} b @param {string} uid @returns {number | null} */
const toldOf = (b, uid) => {
  const e = (Array.isArray(b?.wr) ? b.wr : []).find((/** @type {any} */ w) => w[0] === uid);
  return e ? e[1] : null;
};

/** The wear a mend already paid lets piece `uid` rise to, not yet told, else null. @param {any} b @param {string} uid @returns {number | null} */
const paidOf = (b, uid) => {
  const e = (Array.isArray(b?.rp) ? b.rp : []).find((/** @type {any} */ w) => w[0] === uid);
  return e && wearOk(e[1]) ? e[1] : null;
};

/** Book `b` with each mend of `ups` paid, one a piece. @param {any} b @param {[string, number][]} ups */
const mendsAdded = (b, ups) => {
  const named = new Set(ups.map(([u]) => u));
  const kept = (Array.isArray(b.rp) ? b.rp : []).filter((/** @type {[string, number]} */ [u]) => !named.has(u));
  return pieceBookOf({ ...b, rp: [...kept, ...ups].slice(-MENDS_PAID_MAX) });
};

/**
 * Offer `o` the home took (offerVerdict) told as a piece used for a mend: the used piece as the home holds it (a
 * single by its id, a stack's kind by the piece it names, which must be of its key), let go for nowhere, and each
 * piece it names that its cause mends given room to rise once. Null where `o` is no mend the home can explain: the
 * offer then stands as it was. `hands` the pieces the home holds by id and its stack counts.
 * @param {any} book @param {any} o @param {{ by: Map<string, any>, counts: Map<string, number> }} hands
 * @returns {any | null} the book after
 */
export function mendCaused(book, o, hands) {
  if (o?.used !== 1 || !Array.isArray(o.on) || !o.on.length || o.on.length > MEND_ON_MAX) return null;
  const single = typeof o.uid === 'string';
  const used = single ? hands.by.get(o.uid) : o.it && stacks(o.it) && stackKeyOf(o.it) === o.key ? o.it : null;
  const cause = used ? CAUSES.find((c) => c.by(used)) : null;
  if (!cause) return null;
  /** @type {[string, number][]} */
  const ups = [];
  for (const uid of new Set(o.on)) {
    const t = typeof uid === 'string' && PIECE_UID_RE.test(uid) ? hands.by.get(uid) : null;
    if (!t || !wearOk(t.maxCondition)) continue;
    const told = toldOf(book, uid) ?? t.currentCondition;
    // a mend already paid and not yet told stands under this one: a second bottle poured before the page's next
    // save fills on top of the first, where one rise alone would leave the lantern below what its page shows
    const paid = paidOf(book, uid);
    const have = paid !== null && wearOk(told) && paid > told ? paid : told;
    const to = wearOk(have) ? cause.to(used, t, have) : null;
    if (to !== null && wearOk(to) && to > have) ups.push([uid, to]);
  }
  if (!ups.length || (!cause.many && ups.length > 1)) return null;
  const offered = single ? (pieceBookOf(book)?.of ?? []).find(([u]) => u === o.uid) : null;
  const v = giveVerdict(book, single ? { uid: o.uid, print: offered?.[1] } : { key: o.key, n: o.n });
  return v.ok ? mendsAdded(v.book ?? {}, ups) : null;
}

/** Whether held pieces `pieces` wear one whose enchantment repairs objects, unbroken (enchantments.js RepairsObjects).
 *  @param {Map<string, any>} pieces */
export function ringWorn(pieces) {
  for (const it of pieces.values())
    if (
      it?.equipSlot != null &&
      (it.currentCondition ?? 1) > 0 &&
      (itemEnchantments(it) ?? []).some((e) => e.type === ENCHANTMENT_TYPES.RepairsObjects)
    )
      return true;
  return false;
}

/**
 * Wear `w` told of piece `was` while the character wears a Repairs Objects piece (`worn`): a rise of a piece its tick
 * may mend (repairsObjectsTarget, the player's own Allow Magic Repairs either way) is the ring's, to at most whole.
 * Answers the book with that mend paid, or as it was.
 * @param {any} book @param {boolean} worn @param {any} was @param {[string, number]} w
 */
export function ringMended(book, worn, was, [uid, c]) {
  if (!worn || !was || typeof was !== 'object' || !wearOk(c) || !(c <= was.maxCondition)) return book;
  const have = toldOf(book, uid) ?? was.currentCondition;
  if (
    !wearOk(have) ||
    !(c > have) ||
    !repairsObjectsTarget([{ ...was, currentCondition: have }], { allowMagicRepairs: true })
  )
    return book;
  return mendsAdded(pieceBookOf(book) ?? {}, [[uid, c]]);
}
