// @ts-check
// The Item Maker's enchant as the home asks it of the judge: the guild share off its gold is the account service's word
// on the character's Enchanting (server-account/src/enchantServed.js), asked under the home's own checkout at each
// enchant, and the classic minute its rows are laid at is the save's sky. Whatever the page sent for either is
// dropped. When the service cannot say, the enchant is asked again; it never falls back to the page's share.
import { vaultAsk } from './characterHome.js';
import { VAULT_ENCHANT_PATH } from '../../src/net/realm/vaultWire.js';

/** The shares the ranks give (src/net/alchemyLaw.js enchantDiscountPct): none, Journeyman, Efficient, Master, both. */
const SHARES = Object.freeze([0, 10, 15, 20, 25]);

/**
 * The share off an enchant's gold for the character `h` the home holds, or null when the account service did not
 * answer one (away, busy, or the checkout no longer the current one).
 * @param {any} env @param {any} h the character held
 * @returns {Promise<number | null>}
 */
export async function enchantShareOf(env, h) {
  const r = await vaultAsk(env, VAULT_ENCHANT_PATH, { id: h.id, lease: h.lease, epoch: h.epoch });
  return SHARES.includes(r?.d) ? r.d : null;
}

/**
 * An enchant's arguments `own` with the home's words in place of the page's: the share `d` (absent at none, as the
 * act's shape reads it) and the minute `m`, the save's classic minutes.
 * @param {any} own @param {number} share @param {number} sky
 */
export function enchantArgs(own, share, sky) {
  delete own.d;
  if (share > 0) own.d = share;
  own.m = sky;
}
