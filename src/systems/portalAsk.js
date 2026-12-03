// @ts-check
// Portal Stones asked of the realm where a home holds the purse and refuses what it cannot prove (portalActs.js): the
// sale is the judge's, laid on what the character carries (item/craftAsk.js askCraft), so no page mints a stone.
// Elsewhere, offline and under a home's claims `log`, the stone's own sale runs on the page, as before.
import { askCraft } from './item/craftAsk.js';
import { actThroughHome } from './realmActs.js';
import { deathHomeHeld } from './deathPenalty.js';
import { homeClaimsOn } from './homeClaims.js';
import { buyPortalStones } from './portalStone.js';

/** Whether the stones are the realm's now: acts go through a home, it holds the purse, and its claims are `on`. */
export const portalsServed = () => actThroughHome() && deathHomeHeld() && homeClaimsOn();

/**
 * `n` stones bought into `entity`'s pack: what portalStone.js buyPortalStones answers, or, where the realm decides, a
 * promise of `{ ok, n }` or a refusal with the realm's words (`text`). @param {any} entity @param {number} n
 * @returns {{ ok: boolean, n?: number, reason?: string, text?: string } | Promise<{ ok: boolean, n?: number, text?: string }>}
 */
export function buyPortalsAsked(entity, n) {
  if (!portalsServed()) return buyPortalStones(entity.items, n);
  return askCraft(entity, 'portalBuy', { n }).then((out) => (out.ok ? { ok: true, n } : { ok: false, text: out.text }));
}
