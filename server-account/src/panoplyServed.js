// @ts-check
// The Broker's weekly Panoply piece, as this service holds it: one row an account an arena week in `eg_sink`, written
// by the sale (egEconomy.js egSink). A character home asks for it under its own checkout (VAULT_PANOPLY_PATH,
// server/src/homeBroker.js) as the piece arrives. The first character to ask claims the row, so the account's piece of
// a week is proved into one character, never into each of them.
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { EG_PANOPLY_IDS } from '../../src/net/eliteGates/egPay.js';
import { arenaWeekOf } from '../../src/net/arena/arenaLaw.js';

// realm.js's lease shape, as estateServed.js restates it
const LEASE_RE = /^[0-9a-f]{32}$/;

/**
 * THE PANOPLY PIECE OF THE CHARACTER A HOME HOLDS: `{ id, lease, epoch, p }`, answered `{ wk }`, the arena week whose
 * piece `p` the account bought and this character holds the claim to: this week's or the week before's, the newest
 * first, claimed now where no character held it. `{ none: true }` where no such row is free for it. `{ error }`:
 * 'body', or 'stale' once the checkout no longer stands.
 * @param {{ db: any, nowS: number }} ctx @param {any} _env @param {any} body
 */
export async function vaultPanoply(ctx, _env, body) {
  const { id, lease, epoch, p } = body ?? {};
  if (typeof id !== 'string' || !REALM_CHARACTER_RE.test(id) || typeof lease !== 'string' || !LEASE_RE.test(lease)) return { error: 'body' };
  if (!Number.isSafeInteger(epoch) || epoch < 0 || typeof p !== 'string' || !EG_PANOPLY_IDS.includes(p)) return { error: 'body' };
  const me = await ctx.db
    .prepare('SELECT player FROM realm_characters WHERE id = ?1 AND lease = ?2 AND lease_epoch = ?3 AND lease_home = 1 AND dead_at IS NULL')
    .bind(id, lease, epoch)
    .first();
  if (!me) return { error: 'stale' };
  // one statement claims it: the newest row of the piece this character may hold, written to it where nobody held it
  const row = await ctx.db
    .prepare(
      'UPDATE eg_sink SET ci = ?1 WHERE account = ?2 AND wk = (SELECT wk FROM eg_sink WHERE account = ?2 AND wk >= ?3' +
        ' AND piece = ?4 AND (ci IS NULL OR ci = ?1) ORDER BY wk DESC LIMIT 1) RETURNING wk',
    )
    .bind(id, me.player, arenaWeekOf(ctx.nowS) - 1, p)
    .first();
  return Number.isSafeInteger(row?.wk) ? { wk: row.wk } : { none: true };
}
