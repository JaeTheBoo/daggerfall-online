// @ts-check
// The law's answers outside the court where the server holds the legal standing (`law:server`; net/realm/lawBook.js):
// the watch's fine on the spot, a temple's penance and a temple's pardon, each a money act run on the save the home
// holds by standing.js's own law. The home hands each the book's banishments, pardons, penances and warnings by region
// and the world's minute (`wn`), laid on the sheet before the rule reads it (`bookOnSheet`), so a price's step and a
// banishment are the home's, never the page's save. Each answers `court` `{ o, f, rg }` for the home to keep, with
// the points mended `x` and the price's step now `n` for the page's People's half and its next price.
import { banish, standingOf, knownCriminal, challengeFine, settleChallenge, penanceHelps, penancePrice, doPenance, isBanished, pardonPrice, grantPardon } from './standing.js';
import { totalGoldAmount, deductGold } from './court.js';
import { actStreetPlaceOf, streetTrails, SEAT_TRAILS } from './actPlace.js';
import { sessionSeed } from '../net/realm/actKinds.js';
import { lawMapOf } from '../net/realm/lawBook.js';
import { t } from './textManager.js';

/** A refusal in the realm's words. */
export const lawRefused = () => ({ ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') });
/** Whether the home wrote a law act's words and seat (`lh` 1 says it holds the standing). @param {any} a */
const homeHeld = (a) => a?.lh === 1 && typeof a.at === 'string';
/** The same, with the seed the court's rolls are drawn on. @param {any} a */
export const lawHomeSaid = (a) => homeHeld(a) && sessionSeed(a.r);

/**
 * The home's book laid on `entity`: the pardons, penances and warnings counted, the page's own counts dropped, and each
 * region's banishment with the end the home keeps, which the world's minute `a.wn` is read against. A banishment the
 * save carries and the home does not stands as well: a page can only add one against itself. @param {any} entity @param {any} a
 */
export function bookOnSheet(entity, a) {
  const s = standingOf(entity);
  s.pardons = { ...(lawMapOf(a.pd) ?? {}) };
  s.penance = { ...(lawMapOf(a.pn) ?? {}) };
  s.warned = { ...(lawMapOf(a.wr) ?? {}) };
  const bn = lawMapOf(a.bn) ?? {};
  for (const [r, end] of Object.entries(bn)) {
    if (!(end > a.wn) || !banish(entity, Number(r), a.wn)) continue;
    entity.regionConditions[r].banishedUntil = end;
  }
}

/** The region of the seat the home read, on the road's cell at the page's pixel (actStreetPlaceOf), or null. @param {any} a */
const regionAt = (a) => /** @type {any} */ (actStreetPlaceOf(a) || null)?.regionIndex ?? null;

/** The watch's fine paid on the spot by a known criminal (standingHost.js): its price at the standing, taken from the
 *  purse, and the name mended a penance's step to the watch's line. @param {any} entity @param {any} a */
export function lawFine(entity, a) {
  if (!homeHeld(a)) return lawRefused();
  if (streetTrails(a)) return { ok: false, text: SEAT_TRAILS };
  bookOnSheet(entity, a);
  const region = regionAt(a);
  if (region == null || !knownCriminal(entity, region, { worldNow: a.wn })) return lawRefused();
  const fine = challengeFine(entity, region, { worldNow: a.wn });
  if (totalGoldAmount(entity) < fine) return lawRefused();
  deductGold(entity, fine);
  const pts = settleChallenge(entity, region);
  return { ok: true, text: '', court: { o: 'fined', f: fine, rg: region, x: pts } };
}

/** A temple's penance (guildServiceWindows.js standingOffers): its price on the home's count, five points back. @param {any} entity @param {any} a */
export function lawPenance(entity, a) {
  if (!homeHeld(a)) return lawRefused();
  bookOnSheet(entity, a);
  const region = regionAt(a);
  if (region == null || !penanceHelps(entity, region)) return lawRefused();
  const price = penancePrice(entity, region);
  if (totalGoldAmount(entity) < price) return lawRefused();
  deductGold(entity, price);
  const pts = doPenance(entity, region);
  return { ok: true, text: '', court: { o: 'penance', f: price, rg: region, x: pts, n: standingOf(entity).penance[region] } };
}

/** A temple's pardon of a banishment the home holds: its price on the home's count, the banishment lifted. @param {any} entity @param {any} a */
export function lawPardon(entity, a) {
  if (!homeHeld(a)) return lawRefused();
  bookOnSheet(entity, a);
  const region = regionAt(a);
  if (region == null || !isBanished(entity, region, a.wn)) return lawRefused();
  const price = pardonPrice(entity, region);
  if (totalGoldAmount(entity) < price) return lawRefused();
  deductGold(entity, price);
  grantPardon(entity, region, 0);
  return { ok: true, text: '', court: { o: 'pardoned', f: price, rg: region, n: standingOf(entity).pardons[region] } };
}

/** @type {Readonly<Record<string, (entity: any, a: any) => { ok: boolean, text: string }>>} */
export const LAW_RULES = Object.freeze({ lawFine, penance: lawPenance, pardon: lawPardon });
