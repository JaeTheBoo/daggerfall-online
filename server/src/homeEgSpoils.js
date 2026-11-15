// @ts-check
// An Elite Breach receipt's spoils terms, as the home rolls them (homeSpoils.js spoilAsked). The relay signs what the
// member did; the account service's claim drew the seed the spoils roll on, forced the Panoply's pity, and decided
// whether the week had paid that Redoubt already and how many embers it paid. The home reads those rows from the
// service by the vault (server-account/src/egServed.js), so none of it is the page's word.
import { VAULT_EG_PATH } from '../../src/net/realm/vaultWire.js';
import { egSpoilsSeed, egSpoilsPasses } from '../../src/net/eliteGates/egPay.js';
import { vaultAsk } from './characterHome.js';

/**
 * The terms of receipt claims `c` for player `player`: `{ seed, cap, terms }` as spoilBook.js spoilTermsOf answers, or
 * `{ no }`: `rehearsal` (a Rehearsal pays no spoils), `unclaimed` (no claim of it at the service yet), `server`.
 * @param {any} env @param {string} player @param {any} c the verified claims
 * @returns {Promise<{ seed: number, cap: number | null, terms: Record<string, unknown> } | { no: string }>}
 */
export async function egTermsOf(env, player, c) {
  if (c?.rh === 1) return { no: 'rehearsal' };
  const cap = Number.isSafeInteger(c.l) && c.l >= 1 ? c.l : null;
  if (c.q === 'w') {
    const r = await vaultAsk(env, VAULT_EG_PATH, { player, q: 'w', b: c.b, w: c.w });
    const lk = typeof c.lk === 'string' ? c.lk : '';
    // a guest's Redoubt pays its gold alone, on the receipt's own seed: the service keeps no row of it
    if (r?.guest === true) return { seed: c.c >>> 0, cap, terms: { q: 'w', w: c.w, lk, pi: [], go: 1, em: 0 } };
    if (r?.none === true) return { no: 'unclaimed' };
    const row = r?.row;
    if (!row || typeof row.nonce !== 'string') return { no: 'server' };
    const pi = Array.from({ length: egSpoilsPasses(c.w) }, (_, p) => p).filter((p) => (row.forced & (1 << p)) !== 0);
    return { seed: egSpoilsSeed(c.c, row.nonce), cap, terms: { q: 'w', w: c.w, lk, pi, go: row.paid ? 0 : 1, em: row.paid ? row.stones : 0 } };
  }
  if (c.q === 'x') {
    if (!Array.isArray(c.rl) || !c.rl.length) return { no: 'unclaimed' };
    const r = await vaultAsk(env, VAULT_EG_PATH, { player, q: 'x', b: c.b, rl: c.rl });
    if (r?.none === true || r?.guest === true) return { no: 'unclaimed' };
    if (typeof r?.run?.nonce !== 'string' || !Array.isArray(r.rl)) return { no: 'server' };
    if (!r.rl.length) return { no: 'unclaimed' };
    return { seed: egSpoilsSeed(c.c, r.run.nonce), cap, terms: { q: 'x', rl: r.rl } };
  }
  return { no: 'unclaimed' };
}
