// @ts-check
// Deleting an account. Its owner asks, and for a set number of days may take the request back. Past that the clock
// erases the account: everything that says who the person is or lets anyone sign in is removed, and the cloud saves
// with it. The row itself stays, with no name, so the records of the shared world it appears in still add up; a
// record that names it names nobody.
import { verifyPassword } from './passwordPepper.js';
import { deleteSave } from './saves.js';

/** The days between the request and the erasure. */
export const ERASE_GRACE_DAYS = 14;
/** The saves one firing of the clock removes. */
export const ERASE_SAVES_A_FIRING = 10;

/** Whether an account may be deleted this way: the `ACCOUNT_DELETE` switch. @param {any} env */
export const eraseOn = (env) => env?.ACCOUNT_DELETE === 'on';

/**
 * Ask for the account to be deleted. An account with a password proves it; a guest says `confirm: true`. Every
 * other device is signed out now. Answers `{ dueAt }`, or `delete-off`, `bad-login`, `body`, or `delete-guild` for
 * the master of a guild with other members, who hands the guild on first.
 * @param {any} ctx @param {any} env @param {{ player: any, session: any }} who @param {{ password?: unknown, confirm?: unknown }} body
 */
export async function requestErase(ctx, env, who, body) {
  const { db, nowS } = ctx;
  const { player, session } = who;
  if (!eraseOn(env)) return { error: 'delete-off' };
  if (player.password) {
    if (!(await verifyPassword(body?.password, player.password, { subtle: ctx.subtle }))) return { error: 'bad-login' };
  } else if (body?.confirm !== true) return { error: 'body' };
  const leads = await db
    .prepare('SELECT 1 FROM guild_members m WHERE m.player = ? AND m.rank = 0 AND (SELECT COUNT(*) FROM guild_members o WHERE o.guild_id = m.guild_id) > 1 LIMIT 1')
    .bind(player.id)
    .first();
  if (leads) return { error: 'delete-guild' };
  const dueAt = nowS + ERASE_GRACE_DAYS * 86400;
  await db.batch([
    db.prepare('INSERT OR IGNORE INTO account_deletions (player_id, requested_at, due_at) VALUES (?, ?, ?)').bind(player.id, nowS, dueAt),
    db.prepare('DELETE FROM sessions WHERE player_id = ? AND id != ?').bind(player.id, session?.id ?? ''),
    db.prepare('DELETE FROM staff_sessions WHERE player_id = ?').bind(player.id),
  ]);
  const kept = await db.prepare('SELECT due_at FROM account_deletions WHERE player_id = ?').bind(player.id).first();
  return { dueAt: kept?.due_at ?? dueAt };
}

/** Take the request back, while the account still stands. Answers `{ cancelled }`, the count. @param {any} ctx @param {any} player */
export async function cancelErase(ctx, player) {
  const gone = await ctx.db.prepare('DELETE FROM account_deletions WHERE player_id = ? AND erased_at IS NULL').bind(player.id).run();
  return { cancelled: gone?.meta?.changes ?? 0 };
}

/** The statements that take a person out of an account's row and remove what only they could use. */
function eraseStatements(/** @type {any} */ db, /** @type {string} */ id, /** @type {number} */ nowS) {
  const each = (/** @type {string} */ sql) => db.prepare(sql).bind(id);
  return [
    each(
      `UPDATE players SET handle = NULL, handle_lc = NULL, password = NULL, recovery_hash = NULL, email = NULL, name_as = NULL, title = NULL,
         patreon_user = NULL, patreon_tiers = NULL, patreon_status = NULL, patreon_at = NULL WHERE id = ?`,
    ),
    each('DELETE FROM sessions WHERE player_id = ?'),
    each('DELETE FROM staff_sessions WHERE player_id = ?'),
    each('DELETE FROM staff_keys WHERE player_id = ?'),
    each('DELETE FROM passkeys WHERE player_id = ?'),
    each('DELETE FROM auth_device_codes WHERE player_id = ?'),
    each('DELETE FROM discord_links WHERE player_id = ?'),
    each('DELETE FROM discord_link_codes WHERE player_id = ?'),
    db.prepare('DELETE FROM blocks WHERE player = ?1 OR blocked = ?1').bind(id),
    each('DELETE FROM letters WHERE to_id = ?'),
    each('DELETE FROM appeals WHERE player_id = ?'),
    each('DELETE FROM push_subs WHERE player_id = ?'),
    each('DELETE FROM site_public_chars WHERE player_id = ?'),
    db.prepare('UPDATE account_deletions SET erased_at = ?2 WHERE player_id = ?1 AND erased_at IS NULL').bind(id, nowS),
  ];
}

/**
 * The clock's step: erase one account whose days have run out. Its saves go first, a few a firing, so an account
 * with many is finished over several; then everything else in one batch. Answers 1 when an account was finished.
 * @param {{ db: any, nowS: number }} ctx @param {any} env
 */
export async function eraseStep(ctx, env) {
  if (!eraseOn(env)) return 0;
  const { db, nowS } = ctx;
  const due = await db.prepare('SELECT player_id FROM account_deletions WHERE erased_at IS NULL AND due_at <= ? ORDER BY due_at LIMIT 1').bind(nowS).first();
  if (!due) return 0;
  const id = due.player_id;
  const saves = (await db.prepare('SELECT character_id, save_name FROM saves WHERE player_id = ? LIMIT ?').bind(id, ERASE_SAVES_A_FIRING + 1).all())?.results ?? [];
  for (const save of saves.slice(0, ERASE_SAVES_A_FIRING)) {
    await deleteSave({ db, bucket: env.SAVES }, id, { characterId: save.character_id, saveName: save.save_name });
  }
  if (saves.length > ERASE_SAVES_A_FIRING) return 0;
  await db.batch(eraseStatements(db, id, nowS));
  return 1;
}
