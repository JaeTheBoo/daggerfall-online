// @ts-check
// An heir's estate, as this service holds it: the estate the line's record keeps for the person a realm character was
// bound to at its birth (`lineage_id`, `person_id`, never the record's own word on who played them). The record's
// waiting estates are held to what the fallen's own realm record left (legacy.js estateHeld), so the sum is the
// realm's. A character home asks it under its own checkout (VAULT_ESTATE_PATH, server/src/homeEstate.js) and pays the
// estate as the letter it is, once.
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';

// realm.js's lease shape, as fallSnap.js and enchantServed.js restate it
const LEASE_RE = /^[0-9a-f]{32}$/;
const whole = (/** @type {unknown} */ v) => Math.max(0, Math.floor(Number(v) || 0));

/**
 * THE ESTATE OF THE CHARACTER A HOME HOLDS: `{ id, lease, epoch }`, answered `{ e }`, the gold the line's record holds
 * for its person (0 for a character of no line). `{ error }`: 'body', or 'stale' once the checkout no longer stands.
 * @param {any} ctx `{ db }` @param {any} _env @param {any} body
 */
export async function vaultEstate(ctx, _env, body) {
  const { id, lease, epoch } = body ?? {};
  if (typeof id !== 'string' || !REALM_CHARACTER_RE.test(id) || typeof lease !== 'string' || !LEASE_RE.test(lease)) return { error: 'body' };
  if (!Number.isSafeInteger(epoch) || epoch < 0) return { error: 'body' };
  const row = await ctx.db
    .prepare(
      'SELECT r.person_id AS person, l.record AS record FROM realm_characters r LEFT JOIN lineages l ON l.player = r.player AND l.id = r.lineage_id' +
        ' WHERE r.id = ?1 AND r.lease = ?2 AND r.lease_epoch = ?3 AND r.lease_home = 1 AND r.dead_at IS NULL',
    )
    .bind(id, lease, epoch)
    .first();
  if (!row) return { error: 'stale' };
  if (!Number.isSafeInteger(row.person) || typeof row.record !== 'string') return { e: 0 };
  let record = null;
  try {
    record = JSON.parse(row.record);
  } catch {
    record = null;
  }
  const p = Array.isArray(record?.people) ? record.people.find((/** @type {any} */ x) => x?.id === row.person) : null;
  return { e: whole(p?.estate) };
}
