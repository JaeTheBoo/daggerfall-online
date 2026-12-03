// @ts-check
// The yard's and the exchange's page half where the server holds the fleet (`ownMode` `fleet:server`, told on each
// answer: net/realm/heldGroups.js). A ship bought at the yard is the home's act, her number the home's; a ship of that
// record is sold back and refitted by its act, at the record's worth; a good bought at an exchange goes into the record
// and is sold out of it by its act, and so are the men aboard a ship of the record. Their gold is the home's numbered
// change, so the page pays and credits none of it. A sale the record does not price (a ship from before, goods from
// before, men the yard or a press put aboard, plunder) is paid as the sea's gain (claimBook.js `sea`), a prize ship's
// as the sea fight's prize (`prize`), which the home caps. The shipyard's host and the harbour office ask here.
import { doAct, actThroughHome, actEntity } from '../systems/realmActs.js';
import { groupHeld } from '../net/realm/heldGroups.js';
import { yardShipsOf, yardShipOf, yardCargoOf, yardCrewOf } from '../systems/yardActs.js';
import { shipFromBefore } from '../systems/fleetCarried.js';
import { CARRACK_HULL } from '../systems/naval/harbourBoard.js';
import { addGold } from '../systems/court.js';
import { goldEarned, carriedWeight } from '../systems/inventory.js';
import { entityMaxEncumbrance } from '../combat/formulas.js';
import { sellProceeds } from '../systems/tradeModes.js';
import { t } from '../systems/textManager.js';
import { fleetShip, titleDeed, setShipRefits } from '../systems/fleet.js';
import { shipyardItem } from '../systems/shipyards.js';
import { prizeDeedValue } from '../systems/naval/navalPlunder.js';
import { PRIZE_COIN_KIND } from '../systems/prizeOrigin.js';

/** The page's half of a priced act: the window did its own part, or does it after the answer. */
const noHalf = () => ({ ok: true, text: '' });

/** Whether the yard and the exchange go by the home's acts now. */
export const yardHeld = () => groupHeld('fleet') && actThroughHome() && !!actEntity();
/** Whether ship `uid` is one of the server's record: one it sold the character, or one from before it carried in. @param {unknown} uid */
export const yardRecorded = (uid) => yardHeld() && !!yardShipOf(actEntity(), uid);
/** Whether ship `uid` of the record is one from before, whose sale the record pays none of. @param {unknown} uid */
export const yardFromBefore = (uid) => yardHeld() && shipFromBefore(yardShipOf(actEntity(), uid));
/** Whether the men aboard ship `uid` are dealt by the record's acts: a ship it sold, never one from before. @param {unknown} uid */
export const yardCrewRecorded = (uid) => yardRecorded(uid) && !yardFromBefore(uid);
/** How many of good `id` the server's record holds. @param {string} id */
export const yardGoodHeld = (id) => (yardHeld() ? (yardCargoOf(actEntity())[id] ?? 0) : 0);
/** How many men the server's record holds aboard ship `uid` for sale: none for a ship it never sold. @param {unknown} uid */
export function yardCrewHeld(uid) {
  const s = yardCrewRecorded(uid) ? yardShipOf(actEntity(), uid) : null;
  return s ? yardCrewOf(s) : 0;
}

/** The page's fleet laid to the home's record, which is the word: each ship of it has her deed here, whatever became
 *  of the window that bought her, and her refits as the record holds them, whatever the shipwright's work here did. A
 *  small boat's parts are the pack's, handed over by the purchase itself. */
export function yardShown() {
  if (!yardHeld()) return;
  for (const s of yardShipsOf(actEntity())) {
    if (!fleetShip(s.u)) titleDeed(shipyardItem(s.h, s.u));
    setShipRefits(s.u, s.r ?? {});
  }
}

/** A ship of hull `hull` bought by the act: `{ ok, uid }`, her number the home's, or `{ ok: false, text }`. @param {number} hull */
export async function yardBuy(hull) {
  const entity = actEntity();
  const had = new Set(yardShipsOf(entity).map((s) => s.u));
  const r = await doAct(entity, 'shipyardBuy', { h: hull }, { half: noHalf });
  if (!r.ok) return { ok: false, text: r.text };
  yardShown();
  const s = yardShipsOf(entity).find((x) => !had.has(x.u) && x.h === hull);
  return s ? { ok: true, uid: s.u } : { ok: false, text: r.text || t('realm.act.partly', 'The realm made this change, but part of it could not be applied.') };
}
/** The Admiralty's carrack bought by the act: `{ ok, uid }`, her number the home's, or `{ ok: false, text }`. */
export async function yardCarrack() {
  const entity = actEntity();
  const had = new Set(yardShipsOf(entity).map((s) => s.u));
  const r = await doAct(entity, 'admiraltyCarrack', {}, { half: noHalf });
  if (!r.ok) return { ok: false, text: r.text };
  const s = yardShipsOf(entity).find((x) => !had.has(x.u) && x.h === CARRACK_HULL);
  return s ? { ok: true, uid: s.u } : { ok: false, text: r.text || t('realm.act.partly', 'The realm made this change, but part of it could not be applied.') };
}
/** Ship `uid` of the record sold back by the act, `share` her hull against its whole (0 to 1). @param {number} uid @param {number} share */
export async function yardSell(uid, share) {
  const s = Math.round(1000 * Math.max(0, Math.min(1, Number.isFinite(share) ? share : 1)));
  const r = await doAct(actEntity(), 'shipyardSell', { u: uid, s }, { half: noHalf });
  return { ok: r.ok, text: r.text };
}
/** Ship `uid` of the record refitted on `line` by the act: `run` the page's refit, its gold put back (realmActs.js). @param {number} uid @param {string} line @param {() => any} run */
export async function yardRefit(uid, line, run) {
  const r = await doAct(actEntity(), 'shipRefit', { u: uid, l: line }, { half: run });
  if (!r.ok) return { ok: false, text: r.text };
  yardShown();
  // the home refitted her: its word stands whatever the shipwright's work here said
  if (r.half && typeof r.half === 'object' && r.half.ok === false) return { ok: true, text: t('yard.refit.done', 'The shipwright has done the work.') };
  return r.half && typeof r.half === 'object' ? r.half : { ok: true, text: r.text };
}
/** `n` of good `id` bought at the exchange of `port` at `price` a unit, into the record. @param {any} port @param {string} id @param {number} n @param {number} price */
export async function yardCargoBuy(port, id, n, price) {
  const r = await doAct(actEntity(), 'cargoBuy', { g: id, n, p: price, k: String(port?.key ?? '') }, { half: noHalf });
  return { ok: r.ok, text: r.text };
}
/** `n` of good `id` of the record sold at the exchange of `port` at `price` a unit. @param {any} port @param {string} id @param {number} n @param {number} price */
export async function yardCargoSell(port, id, n, price) {
  const r = await doAct(actEntity(), 'cargoSell', { g: id, n, p: price, k: String(port?.key ?? '') }, { half: noHalf });
  return { ok: r.ok, text: r.text };
}
/** `n` men signed on to ship `uid` of the record at the exchange of `port` at `price` a man. @param {any} port @param {number} uid @param {number} n @param {number} price */
export async function yardCrewBuy(port, uid, n, price) {
  const r = await doAct(actEntity(), 'crewBuy', { u: uid, n, p: price, k: String(port?.key ?? '') }, { half: noHalf });
  return { ok: r.ok, text: r.text };
}
/** `n` of the men the record holds aboard ship `uid` signed off at the exchange of `port` at `price` a man. @param {any} port @param {number} uid @param {number} n @param {number} price */
export async function yardCrewSell(port, uid, n, price) {
  const r = await doAct(actEntity(), 'crewSell', { u: uid, n, p: price, k: String(port?.key ?? '') }, { half: noHalf });
  return { ok: r.ok, text: r.text };
}
/** Whether fleet record `rec` is a prize's: a taken ship claimed on her prize deed (navalPlunder.js prizeDeedValue).
 *  @param {any} rec */
export const prizeShip = (rec) => !!rec && Number.isSafeInteger(rec.hull) && rec.value === prizeDeedValue(rec.hull);
/** The claim kind of a sale off ship `uid` no record holds: a prize ship's is the prize's. @param {unknown} uid */
export const seaKindOf = (uid) => (prizeShip(fleetShip(/** @type {any} */ (uid))) ? PRIZE_COIN_KIND : 'sea');
/** A sale no record holds paid as the sea's gain: coin, or a letter of credit when the pack cannot carry it. A prize
 *  ship's is claimed as a sea fight's prize, which no server sees. @param {number} n @param {any} [rec] the ship sold */
export function seaPaid(n, rec = null) {
  const entity = actEntity();
  if (!entity || !(n > 0)) return;
  const kind = prizeShip(rec) ? PRIZE_COIN_KIND : 'sea';
  const carry = { carriedWeightKg: carriedWeight(entity), maxEncumbranceKg: entityMaxEncumbrance(entity) };
  if (sellProceeds(n, carry).kind === 'letterOfCredit') goldEarned(entity, n, kind);
  else addGold(entity, n, kind);
}
