// @ts-check
// The crafts the page once rolled with its own dice, as realm acts (net/realm/actKinds.js CRAFT_KINDS). Each rule is the
// craft's own function (reforge.js, loot/lootCurse.js, fletching.js), run by the judge on the home's copy of the
// character and rolled on the home's seed (`a.r`), which no page knows ahead. The judge reads what the rule moved in the
// character's lists (net/realm/craftBook.js) and the home lays it on its save: one copy of the rule decides, and the
// page shows the answer. A rule finds its piece by the id the home gave it, in the pack alone, as the craft does.
import { seededRolls } from '../seededRolls.js';
import { sessionSeed, CRAFT_KINDS } from '../../net/realm/actKinds.js';
import { actPlaceOf } from '../actPlace.js';
import {
  honePiece,
  reforgePiece,
  imbuePiece,
  returnSetGems,
  salvageMany,
} from '../reforge.js';
import { liftCurse } from '../loot/lootCurse.js';
import { makeImprintGem, setImprintGem, turnOldImprints } from '../loot/lootImprint.js';
import { setSpecialGem } from '../specialGems/specialGemSet.js';
import { fletch, fletchYield } from '../fletching.js';
import { CRAFT_LISTS } from '../../net/realm/craftBook.js';
import { stacks, stackKeyOf } from '../../net/realm/pieceBook.js';
import { enchantDecision, applyEnchantments, keptEnchantments, openPickerDecision, makerKeepsName, enchantmentRoom } from '../enchanting.js';
import { primaryPickerList, primaryPick, pickEnchantment, isSideEffect } from '../enchantmentCatalogue.js';
// the soul trap's law: its import also gives a bound soul's created payload the gem it takes (enchantments.js)
import { enumerateFilledTraps } from '../mysticism.js';
import { deductGold, totalGoldAmount } from '../court.js';
import { splitStack, removeOne, addItem } from '../inventory.js';
import { mixCauldron } from '../potions.js';
import { createPotion } from '../loot/loot.js';
import { cookFood } from '../survival/camp.js';
import { foodOf, foodStage } from '../survival/food.js';
import { hasBag } from '../../net/bagLaw.js';
import { t } from '../textManager.js';

const DONE = Object.freeze({ ok: true, text: '' });
const refused = () => ({ ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') });
const unheld = () => ({
  ok: false,
  text: t('realm.service.unheld', 'The realm does not hold one of those pieces yet. Try again in a moment.'),
});
const poor = () => ({ ok: false, text: t('realm.service.poor', 'You do not have enough gold.') });

/** The craft's dice: the home's seed, apart for each craft, so one seed rolls no two crafts alike. @param {string} k @param {any} a */
const rollsOf = (k, a) => seededRolls(`craft:${k}:${a.r}`);
/** The piece of the pack with id `uid`, or null. @param {any} entity @param {unknown} uid */
const packPiece = (entity, uid) =>
  (Array.isArray(entity?.items) ? entity.items.find((/** @type {any} */ it) => it?.uid === uid) : null) ?? null;
/** A craft's own answer as a rule's: gold short is said so, any other refusal is the realm's. @param {{ ok: boolean, reason?: string }} r */
const ruled = (r) => (r.ok ? DONE : r.reason === 'gold' ? poor() : refused());
/** Whether a work with a place stands where the home seated it: a building. A page's own run names no seat. @param {any} a */
const indoors = (a) => {
  const place = actPlaceOf(a);
  return place === null || (place !== false && place.kind === 'interior');
};

/**
 * A craft's rule: refused with no seed of the home's, at a seat it may not be worked at, or for a piece the pack does
 * not hold; else `work` on the piece, rolled on the seed. @param {string} k @param {boolean} placed
 * @param {(entity: any, it: any, a: any, rolls: () => number) => { ok: boolean, reason?: string }} work
 */
const onPiece = (k, placed, work) => (/** @type {any} */ entity, /** @type {any} */ a) => {
  if (!sessionSeed(a?.r) || (placed && !indoors(a))) return refused();
  const it = packPiece(entity, a.u);
  if (!it) return unheld();
  return ruled(work(entity, it, a, rollsOf(k, a)));
};

/** A salvage: each named piece the pack holds broken, as the window's batch breaks them; none broken is refused. @param {any} entity @param {any} a */
function salvageRule(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const pieces = [...new Set(a.u)].map((u) => packPiece(entity, u));
  if (pieces.some((it) => !it)) return unheld();
  const done = salvageMany(pieces, { items: entity.items });
  return done.count > 0 ? DONE : refused();
}

/** A fletching: one piece of wood of template `t` off list `w`, its arrows into the pack. @param {any} entity @param {any} a */
function fletchRule(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const list = entity?.[CRAFT_LISTS[/** @type {keyof typeof CRAFT_LISTS} */ (a.w)]];
  const wood = Array.isArray(list) ? list.find((/** @type {any} */ it) => it?.templateIndex === a.t && !it.questItem && fletchYield(it) > 0) : null;
  if (!wood) return unheld();
  if (!Array.isArray(entity.items)) entity.items = [];
  return fletch(wood, list, { localItems: entity.items }) ? DONE : refused();
}

/**
 * The Item Maker's picks taken again as its pickers take them (ui/item/itemMakerWindow.js): each `[effect, setting,
 * list]` offered by the list's picker over the piece's kept rows and the picks before it, a bound soul's forced rows
 * beside it. Null for a pick the window would not offer. @param {any} item @param {any[]} picks @param {Iterable<number>} souls
 */
export function enchantPicked(item, picks, souls) {
  const kept = keptEnchantments(item) ?? [];
  const own = { powers: kept.filter((e) => !isSideEffect(e.type)), sideEffects: kept.filter((e) => isSideEffect(e.type)) };
  /** @type {any[]} */
  const powers = [];
  /** @type {any[]} */
  const sideEffects = [];
  for (const [type, param, w] of picks) {
    const selectingPowers = w === 0;
    const all = { powers: [...own.powers, ...powers], sideEffects: [...own.sideEffects, ...sideEffects] };
    if (openPickerDecision(selectingPowers, { item, ...all }).kind === 'refuse') return null;
    if (!primaryPickerList(selectingPowers, { item, ...all, souls }).includes(type)) return null;
    const pick = primaryPick(type, { ...all, selectingPowers, souls });
    if (pick?.kind === 'add' && pick.settings?.param === param) {
      (selectingPowers ? powers : sideEffects).push(pick.settings);
      continue;
    }
    if (pick?.kind !== 'choose' || !pick.options.some((o) => o.param === param)) return null;
    const got = pickEnchantment(type, param, { ...all, room: enchantmentRoom(item) });
    if (got?.kind !== 'add') return null;
    (selectingPowers ? powers : sideEffects).push(got.settings);
    powers.push(...got.powers);
    sideEffects.push(...got.sideEffects);
  }
  return { powers, sideEffects };
}

/** The Item Maker's enchant, as its window works it: the picks taken again, the price and the piece's room judged, the
 *  gold spent, one of a stack split off, the rows laid on and the name given. @param {any} entity @param {any} a */
function enchantRule(entity, a) {
  if (!sessionSeed(a?.r) || !indoors(a)) return refused();
  const items = Array.isArray(entity?.items) ? entity.items : [];
  const held = a.k === undefined ? packPiece(entity, a.u) : items.find((/** @type {any} */ it) => stacks(it) && stackKeyOf(it) === a.k && !it.questItem) ?? null;
  if (!held) return unheld();
  const souls = enumerateFilledTraps(items);
  const picked = enchantPicked(held, a.e, souls);
  if (!picked) return refused();
  const d = enchantDecision(held, picked.powers, picked.sideEffects, { gold: totalGoldAmount(entity), discountPct: a.d ?? 0, souls });
  if (d.kind === 'noGold') return poor();
  if (d.kind !== 'enchant') return { ok: false, text: d.text };
  deductGold(entity, d.goldCost);
  const it = (held.stackCount ?? 1) > 1 ? (splitStack(items, held, 1) ?? held) : held;
  applyEnchantments(it, [...picked.powers, ...picked.sideEffects], { owner: entity, nowMinutes: a.m ?? 0 });
  if (a.nm && !makerKeepsName(it)) it.name = a.nm;
  return { ok: true, text: d.text };
}

/** The classic potion maker's mix (ui/potionMakerWindow.js, scenes/potionMakerHost.js): a cauldron a recipe answers,
 *  each unit spent from the pack, then the cart, then the bag, never an enchanted twin, and its potion into the pack.
 *  A unit no list holds makes nothing. @param {any} entity @param {any} a */
function potionRule(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const result = mixCauldron(a.c.map((/** @type {any[]} */ e) => e[0]));
  if (result.kind !== 'mixed') return refused();
  const pack = Array.isArray(entity.items) ? entity.items : (entity.items = []);
  const took = (/** @type {any} */ list, /** @type {number} */ t, /** @type {string} */ g) =>
    Array.isArray(list) && removeOne(list, t, { group: g, allowEnchantedItem: false });
  for (const [t, g] of a.c) if (!took(pack, t, g) && !took(entity.wagonItems, t, g) && !took(entity.bagItems, t, g)) return unheld();
  const bottle = createPotion(result.key);
  bottle.name = result.recipe.name;
  bottle.value = result.recipe.price;
  addItem(pack, bottle);
  return DONE;
}

/** A raw food cooked at a fire (scenes/camps.js openCook, survival/camp.js cookFood): the one of template `t`, group `g`
 *  and stage `s` off the pack or the Materials Bag, its cooked food into the pack. @param {any} entity @param {any} a */
function cookRule(entity, a) {
  if (!sessionSeed(a?.r)) return refused();
  const pack = Array.isArray(entity.items) ? entity.items : (entity.items = []);
  const list = a.w === 'b' ? (hasBag(pack) ? entity.bagItems : null) : pack;
  const raw = Array.isArray(list)
    ? list.find((/** @type {any} */ it) => it?.templateIndex === a.t && it.group === a.g && foodStage(it) === a.s && foodOf(it)?.cooks != null)
    : null;
  if (!raw) return unheld();
  return cookFood(raw, list, { into: pack }) ? DONE : refused();
}

/** The imprints a character held as a count turned into bound gems, as many as one answer names. The count is the one in
 *  the save the home holds (saveOwners.js imprintCharges), never the page's word. @param {any} entity @param {any} a */
const imprintTurnRule = (entity, a) => (sessionSeed(a?.r) ? ruled(turnOldImprints(entity)) : refused());

/** The crafts' rules (realmActRules.js ACT_RULES). */
export const CRAFT_RULES = Object.freeze({
  hone: onPiece('hone', true, (entity, it, a, rolls) => honePiece(it, a.x, entity, rolls)),
  reforge: onPiece('reforge', true, (entity, it, a, rolls) => reforgePiece(it, a.x, entity, rolls)),
  imbue: onPiece('imbue', true, (entity, it, a, rolls) => imbuePiece(it, entity, rolls)),
  gemReturn: onPiece('gemReturn', false, (entity, it) => returnSetGems(it, entity)),
  curseLift: onPiece('curseLift', true, (entity, it) => liftCurse(it, entity)),
  imprintMake: onPiece('imprintMake', true, (entity, it, a) => makeImprintGem(it, a.g, entity)),
  imprintSet: onPiece('imprintSet', false, (entity, it, a) => setImprintGem(it, packPiece(entity, a.g), entity)),
  imprintTurn: imprintTurnRule,
  gemSet: onPiece('gemSet', false, (entity, it, a) => setSpecialGem(it, packPiece(entity, a.g), entity)),
  salvage: salvageRule,
  fletch: fletchRule,
  enchant: enchantRule,
  potionMix: potionRule,
  cook: cookRule,
});

/** Why each craft would be refused before the realm is asked: never here, since its door asked the craft's own
 *  refusal first (craftAsk.js) and the judge runs the craft's own rule. */
export const CRAFT_REFUSALS = Object.freeze(Object.fromEntries(CRAFT_KINDS.map((k) => [k, () => null])));
