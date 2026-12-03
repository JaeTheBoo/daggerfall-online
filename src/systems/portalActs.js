// @ts-check
// Portal Stones bought as a realm act (net/realm/actKinds.js portalBuy). The sale is the stone's own function
// (portalStone.js buyPortalStones), run by the judge on the home's copy of the character: the Welkynd Shards go out of
// its pack and the stones come in, all of it or none of it. The judge reads what the rule moved in the lists
// (net/realm/craftBook.js) and the home lays it on its save, so the stones are the server's and the shards are spent
// once. A page that made the stones itself held pieces of no source: the home took them back and the shards were gone.
import { buyPortalStones, portalStoneRefusalText } from './portalStone.js';
import { actPlaceOf } from './actPlace.js';
import { t } from './textManager.js';

const DONE = Object.freeze({ ok: true, text: '' });
const refused = () => ({ ok: false, text: t('realm.act.refused', 'The realm refused this change. Try again later.') });

/**
 * `a.n` stones bought where the home seated the act, a building: the keeper's sale on the home's copy. A purse short
 * of shards, or a stack with no room, is refused in the counter's own words. @param {any} entity @param {any} a
 */
function portalBuyRule(entity, a) {
  const place = actPlaceOf(a);
  if (place === false || (place && place.kind !== 'interior')) return refused();
  if (!Array.isArray(entity.items)) entity.items = [];
  const sale = buyPortalStones(entity.items, a.n);
  return sale.ok ? DONE : { ok: false, text: portalStoneRefusalText(entity.items, sale.reason) };
}

/** The Portal Stone's rules (realmActRules.js ACT_RULES). */
export const PORTAL_RULES = Object.freeze({ portalBuy: portalBuyRule });
