// @ts-check
// The curses' realm acts (net/realm/actKinds.js curseTurn, curseLift), run in the judge on the save the home holds while
// it holds the curses (net/realm/curseBook.js). A turn needs the infection the home laid and its four days on the
// held clock (`h`, the home's minute), and turns it as the page's own deploy does. A lift is the temple's Heal Curse,
// at the price the seat's temple asks (healCurse.js). Each answers { ok, text }.
import { liveInfections, deployInfection, isLycanthropyInfection } from './infection.js';
import { consumeRacialOverridePending } from './lycanthropy.js';
import { healCursePaid } from './healCurse.js';
import { regionPriceAdjustment } from './shopStock.js';
import { actPlaceOf } from './actPlace.js';
import { CURSE_TURN_HELD_MINUTES } from '../net/realm/curseBook.js';
import { t } from './textManager.js';

const DONE = Object.freeze({ ok: true, text: '' });
const no = (/** @type {string} */ text) => ({ ok: false, text });
const refused = () => no(t('realm.act.refused', 'The realm refused this change. Try again later.'));
const whole = (/** @type {unknown} */ v) => Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0;
/** The temple's building type in the files (serviceActs.js SERVICE_BUILDINGS.temple). */
const TEMPLE = 14;

/** The text of a rite the purse cannot pay: the bank's own. */
const poorText = () => t('bank.act.noGold', 'You do not have that much gold.');

/**
 * A curse's turn (`curseTurn { h, hc }`): the lycanthropy the home laid, once `h` passes its held minute by four days,
 * deploys into its curse, which ends the old life's effects as the page's turn does. Vampirism turns through its
 * own death and is not this act's.
 * @param {any} entity @param {any} a
 */
export function curseTurnRule(entity, a) {
  // only where the home holds the curses (`hc`) is the infection its own, caught at its held minute
  const inf = liveInfections(entity).find((e) => isLycanthropyInfection(e.infection) && !e.deployed);
  if (a?.hc !== 1 || !inf || !whole(inf.hm) || !whole(a.h)) return refused();
  if (a.h - inf.hm < CURSE_TURN_HELD_MINUTES) return refused();
  const now = Number.isFinite(entity.lastGameMinutes) ? Math.floor(entity.lastGameMinutes) : 0;
  deployInfection(inf, entity, { nowMinutes: () => now });
  if (entity.racialOverridePending) consumeRacialOverridePending(entity, { now });
  return entity.racialOverride ? DONE : refused();
}

/**
 * The temple's Heal Curse (`curseLift { q, g }`): every curse and infection of the blood lifted for the rite's price.
 * At a seat the temple is the seat's own building, its quality and its region's prices; the page's own run reads its
 * quality `q` and region `g`.
 * @param {any} entity @param {any} a
 */
export function curseLiftRule(entity, a) {
  const place = actPlaceOf(a);
  if (place === false) return refused();
  if (place && (place.kind !== 'interior' || place.building?.type !== TEMPLE)) return refused();
  const quality = place ? (place.building?.quality ?? 10) : whole(a?.q) ? a.q : 10;
  const region = place ? place.regionIndex : whole(a?.g) ? a.g : 0;
  const r = healCursePaid(entity, { priceAdjustment: regionPriceAdjustment(entity, region, () => 0.5), quality });
  if (r.kind === 'notEnoughGold') return no(poorText());
  return r.kind === 'lifted' ? DONE : refused();
}

/** The curses' rules, by act. */
export const CURSE_RULES = Object.freeze({
  curseTurn: (/** @type {any} */ entity, /** @type {any} */ a) => curseTurnRule(entity, a),
  curseLift: (/** @type {any} */ entity, /** @type {any} */ a) => curseLiftRule(entity, a),
});
