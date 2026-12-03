// @ts-check
// The Item Maker's guild share, as this service knows it: the share off an enchant's gold (src/net/alchemyLaw.js
// enchantDiscountPct) by the Enchanting track this service holds for the character, read the way the professions'
// state hands it to the page (professions.js profState, trackView). A character home asks it at each enchant
// (VAULT_ENCHANT_PATH, server/src/homeEnchant.js) and writes the share into the act itself, so the page's own word for
// it is never read. The checkout names the character: the home's lease and epoch, never a character a page names.
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { enchantDiscountPct } from '../../src/net/alchemyLaw.js';
import { asks, shut, trackRow, trackView } from './professions.js';

// realm.js's lease shape, as fallSnap.js and rollServed.js restate it
const LEASE_RE = /^[0-9a-f]{32}$/;

/**
 * THE SHARE FOR THE CHARACTER A HOME HOLDS: `{ id, lease, epoch }`, answered `{ d }`, the percent off (0 where the
 * account plays no professions or the track is below Journeyman). `{ error }`: 'body', or 'stale' once the checkout
 * no longer stands.
 * @param {any} ctx `{ db, nowS }` @param {any} env @param {any} body
 */
export async function vaultEnchant(ctx, env, body) {
  const { id, lease, epoch } = body ?? {};
  if (typeof id !== 'string' || !REALM_CHARACTER_RE.test(id) || typeof lease !== 'string' || !LEASE_RE.test(lease)) return { error: 'body' };
  if (!Number.isSafeInteger(epoch) || epoch < 0) return { error: 'body' };
  const db = ctx.db;
  const row = await db
    .prepare('SELECT player FROM realm_characters WHERE id = ?1 AND lease = ?2 AND lease_epoch = ?3 AND lease_home = 1 AND dead_at IS NULL')
    .bind(id, lease, epoch)
    .first();
  if (!row) return { error: 'stale' };
  const player = await db.prepare('SELECT * FROM players WHERE id = ?1').bind(row.player).first();
  // the page's book is open only where the professions' state answers: a registered account, the switch on for it
  if (!player || asks(player, { character: id, needRid: false }) || shut(player, env)) return { d: 0 };
  const t = trackView(await trackRow(db, player.id, id, 'enchanting'), 'enchanting', ctx.nowS);
  return { d: enchantDiscountPct(t.rank, t.specs[50]) };
}
