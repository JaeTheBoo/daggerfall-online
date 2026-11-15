// @ts-check
// The Roll (npcRoll.js) under `ownMode` `guilds:server`, as this service's OWN_MODE says it. The home that holds a
// realm character then holds its standing with the twenty-two guild factions, so the home's save is the word and the
// Roll follows it: each commit that lands, the home tells the twenty-two here (VAULT_ROLL_PATH) and the Roll is set to
// them, and a page's claim credits none. What this service gives a standing itself (a hall writ, a crafting writ, a
// receipt) is in the Roll at once and kept as a line for the home (npc_roll_given), which lays it on its save; the
// Roll is set to the home's twenty-two with the lines it has not taken yet, so the two agree.
import { REALM_CHARACTER_RE } from '../../src/net/identityToken.js';
import { isRollFaction, ROLL_FACTIONS } from '../../src/net/npcChapterLaw.js';
import { MIN_REPUTATION, MAX_REPUTATION } from '../../src/systems/guild/guildFactions.js';

// realm.js's lease shape, as fallSnap.js restates it
const LEASE_RE = /^[0-9a-f]{32}$/;
/** The most lines one answer hands a home: many days of writs and receipts. */
export const ROLL_GIVEN_MAX = 64;

/**
 * Whether OWN_MODE holds the guilds on the server, as src/net/realm/ownedFields.js heldGroupsOf reads it: the word
 * `guilds:server` among its words. Restated so the Worker does not bundle the owned copy's law. @param {any} env
 */
export const rollServed = (env) =>
  String(env?.OWN_MODE ?? '')
    .split(',')
    .map((w) => w.split(':').map((x) => x.trim()).join(':'))
    .includes('guilds:server');

/** A page's Roll claim while the home holds the standing: its memberships as before, its regard none. @param {any} env @param {any} body */
export const rollClaimOf = (env, body) => (rollServed(env) && body && typeof body === 'object' ? { ...body, deltas: {} } : body);

/** Whether `f` is the twenty-two as a home tells them: `[faction, regard]` pairs, each faction once. @param {unknown} f */
const standingOk = (f) =>
  Array.isArray(f) &&
  f.length <= ROLL_FACTIONS.length &&
  new Set(f.map((x) => (Array.isArray(x) ? x[0] : null))).size === f.length &&
  f.every((x) => Array.isArray(x) && x.length === 2 && isRollFaction(x[0]) && Number.isSafeInteger(x[1]) && x[1] >= MIN_REPUTATION && x[1] <= MAX_REPUTATION);

/**
 * A line of this service's own credit for the home, written in the batch that credits the Roll and on the conditions
 * that credit stands on: `source` the SQL that answers the faction (`faction_id`) and the regard (`amount`), none
 * where it is 0. Its binds are `?1` the account, `?2` the character, `?3` the clock, then the site's own.
 * @param {any} db @param {{ source: string, binds: unknown[] }} o
 */
export const rollGivenStatement = (db, { source, binds }) =>
  db.prepare(`INSERT INTO npc_roll_given (char_id, player, faction_id, amount, at) SELECT ?2, ?1, faction_id, amount, ?3 FROM (${source}) WHERE amount > 0`).bind(...binds);

/**
 * THE TWENTY-TWO A HOME'S COMMIT HOLDS: `{ id, lease, epoch, g, f }`, `f` the save's regard with each faction of the
 * twenty-two it holds and `g` the last of this service's lines that save took. The lines up to `g` go; the Roll is set
 * to `f` with the lines past it, none owed, under a write of its own (a claim read before it writes nothing); the lines
 * past `g` are answered, `[seq, faction, amount]`. `{ error }`: 'not-found' while the page holds the guilds, 'body', or
 * 'stale' once the checkout no longer stands.
 * @param {any} ctx `{ db, nowS }` @param {any} env @param {any} body
 */
export async function vaultRoll(ctx, env, body) {
  if (!rollServed(env)) return { error: 'not-found' };
  const { id, lease, epoch, g, f } = body ?? {};
  if (typeof id !== 'string' || !REALM_CHARACTER_RE.test(id) || typeof lease !== 'string' || !LEASE_RE.test(lease)) return { error: 'body' };
  if (!Number.isSafeInteger(epoch) || epoch < 0 || !Number.isSafeInteger(g) || g < 0 || !standingOk(f)) return { error: 'body' };
  const db = ctx.db;
  const row = await db
    .prepare('SELECT player FROM realm_characters WHERE id = ?1 AND lease = ?2 AND lease_epoch = ?3 AND lease_home = 1 AND dead_at IS NULL')
    .bind(id, lease, epoch)
    .first();
  if (!row) return { error: 'stale' };
  const player = String(row.player);
  const [, lines] = await db.batch([
    db.prepare('DELETE FROM npc_roll_given WHERE char_id = ?1 AND seq <= ?2').bind(id, g),
    db.prepare('SELECT seq, faction_id, amount FROM npc_roll_given WHERE char_id = ?1 ORDER BY seq LIMIT ?2').bind(id, ROLL_GIVEN_MAX),
  ]);
  const given = (lines?.results ?? []).map((/** @type {any} */ r) => [Number(r.seq), Number(r.faction_id), Number(r.amount)]);
  /** @type {Map<number, number>} */
  const due = new Map();
  for (const [, fid, n] of given) due.set(fid, (due.get(fid) ?? 0) + n);
  const tag = [...globalThis.crypto.getRandomValues(new Uint8Array(8))].map((x) => x.toString(16).padStart(2, '0')).join('');
  const rep = (/** @type {number} */ fid, /** @type {number} */ v) => Math.min(MAX_REPUTATION, Math.max(MIN_REPUTATION, v + (due.get(fid) ?? 0)));
  await db.batch([
    db.prepare('UPDATE npc_roll_heads SET seq = seq + 1, tag = ?3, updated_at = ?4 WHERE char_id = ?1 AND player = ?2').bind(id, player, tag, ctx.nowS),
    ...f.map(([fid, v]) =>
      db
        .prepare(
          `UPDATE npc_roll SET rep = ?4, owed = 0 WHERE char_id = ?1 AND player = ?2 AND faction_id = ?3 AND (rep != ?4 OR owed != 0)
        AND EXISTS (SELECT 1 FROM npc_roll_heads WHERE char_id = ?1 AND tag = ?5)`,
        )
        .bind(id, player, fid, rep(fid, v), tag),
    ),
  ]);
  return { ok: true, given };
}
