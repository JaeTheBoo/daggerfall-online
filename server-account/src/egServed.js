// @ts-check
// What this service kept of an Elite Breach claim, for the character home that rolls its spoils (server/src/
// homeEgSpoils.js). A Redoubt's spoils roll on the seed its claim drew, with the passes the Panoply's pity forced, its
// gold alone where the week had paid it already, and the embers it paid; an end's Reliquaries on its run's draw, for
// the circles opened in this account's name. All of it is this service's own rows (eg.js claimEg, egEconomy.js): the
// home reads them here, so no word of the page's is read. Read only: the claim itself wrote them.
import { ID_RE } from '../../src/net/identityToken.js';

const BREACH_RE = /^[0-9a-f]{16}$/;
const int = (/** @type {unknown} */ v) => Number(v) | 0;

/**
 * A claim's rows for `{ player, q, b, w?, rl? }`: a Redoubt's (`q` 'w') `{ row: { paid, stones, nonce, forced } }`,
 * an end's (`q` 'x') `{ run: { nonce }, rl }` with the circles of `rl` opened in its name; `{ guest: true }` for an
 * account with no name (the service keeps no row of a guest's); `{ none: true }` where no claim wrote a row; `{ error }`
 * for a body it cannot read.
 * @param {{ db: any }} ctx @param {any} body
 */
export async function vaultEg(ctx, body) {
  const { player, q, b, w, rl } = body ?? {};
  if (typeof player !== 'string' || !ID_RE.test(player) || typeof b !== 'string' || !BREACH_RE.test(b)) return { error: 'body' };
  if (q === 'w' && !(Number.isSafeInteger(w) && w >= 1)) return { error: 'body' };
  if (q === 'x' && !(Array.isArray(rl) && rl.length <= 64 && rl.every((x) => Number.isSafeInteger(x) && x >= 1))) return { error: 'body' };
  if (q !== 'w' && q !== 'x') return { error: 'body' };
  const db = ctx.db;
  const me = await db.prepare('SELECT handle FROM players WHERE id = ?1').bind(player).first();
  if (!me) return { none: true };
  if (!me.handle) return { guest: true };
  if (q === 'w') {
    const r = await db.prepare('SELECT paid, stones, nonce, forced FROM eg_redoubts WHERE b = ?1 AND account = ?2 AND w = ?3').bind(b, player, w).first();
    return r ? { row: { paid: int(r.paid) === 1, stones: int(r.stones), nonce: String(r.nonce ?? ''), forced: int(r.forced) } } : { none: true };
  }
  const run = await db.prepare('SELECT nonce FROM eg_runs WHERE b = ?1 AND account = ?2').bind(b, player).first();
  if (!run) return { none: true };
  const opened = new Set(((await db.prepare('SELECT w FROM eg_reliqs WHERE account = ?1 AND b = ?2').bind(player, b).all())?.results ?? []).map((/** @type {any} */ x) => int(x.w)));
  return { run: { nonce: String(run.nonce ?? '') }, rl: rl.filter((/** @type {number} */ x) => opened.has(x)) };
}
