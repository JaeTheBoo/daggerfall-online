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
  setGemPiece,
  unsetGemPiece,
  extractGemPiece,
  salvageMany,
} from '../reforge.js';
import { liftCurse } from '../loot/lootCurse.js';
import { fletch, fletchYield } from '../fletching.js';
import { CRAFT_LISTS } from '../../net/realm/craftBook.js';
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

/** The crafts' rules (realmActRules.js ACT_RULES). */
export const CRAFT_RULES = Object.freeze({
  hone: onPiece('hone', true, (entity, it, a, rolls) => honePiece(it, a.x, entity, rolls)),
  reforge: onPiece('reforge', true, (entity, it, a, rolls) => reforgePiece(it, a.x, entity, rolls)),
  imbue: onPiece('imbue', true, (entity, it, a, rolls) => imbuePiece(it, entity, rolls)),
  gemSet: onPiece('gemSet', false, (entity, it, a) => setGemPiece(it, a.g, entity, a.x ?? null)),
  gemUnset: onPiece('gemUnset', false, (entity, it, a) => unsetGemPiece(it, entity, a.x ?? null)),
  gemExtract: onPiece('gemExtract', true, (entity, it, a) => extractGemPiece(it, entity, a.x ?? null)),
  curseLift: onPiece('curseLift', true, (entity, it) => liftCurse(it, entity)),
  salvage: salvageRule,
  fletch: fletchRule,
});

/** Why each craft would be refused before the realm is asked: never here, since its door asked the craft's own
 *  refusal first (craftAsk.js) and the judge runs the craft's own rule. */
export const CRAFT_REFUSALS = Object.freeze(Object.fromEntries(CRAFT_KINDS.map((k) => [k, () => null])));
