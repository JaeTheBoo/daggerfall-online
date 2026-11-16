// @ts-check
// Deleting an account. Its owner asks, and for a set number of days may take the request back. Past that the clock
// erases the account: everything that says who the person is or lets anyone sign in is removed, and the cloud saves
// with it. The row itself stays, with no name, so the records of the shared world it appears in still add up. What
// its characters did there, and what a guild's or a town's books wrote down, stays as it was written. The sign-in
// name is retired: no account takes it again.
import { passwordRefused } from './passwordProof.js';
import { deleteSave } from './saves.js';
import { saveKey } from './service.js';
import { switchOn, switchWarning } from './siteSwitches.js';
import { linkedRoleStatus, linkedRoleOn } from './discordSite.js';

/** The days between the request and the erasure. */
export const ERASE_GRACE_DAYS = 14;
/** The saves one firing of the clock removes, and the guilds it has the account leave. */
export const ERASE_SAVES_A_FIRING = 10;
export const ERASE_GUILDS_A_FIRING = 5;
/** How long an account the clock could not finish waits before it is tried again, seconds. */
export const ERASE_RETRY_S = 3600;
/** What stands in a private report's words once its account is erased: the table takes no empty subject or body. */
export const ERASED_SUBJECT = 'Erased';
export const ERASED_BODY = 'Erased with its account.';

/** Whether an account may be deleted this way: the `ACCOUNT_DELETE` switch. @param {any} env */
export const eraseOn = (env) => switchOn(env, 'ACCOUNT_DELETE');
/** Whether staff hold the account frozen now. A frozen account is evidence: it neither asks to go nor is erased. */
const frozenNow = (/** @type {any} */ row, /** @type {number} */ nowS) => Number.isSafeInteger(row?.frozen_until) && row.frozen_until > nowS;

/**
 * Ask for the account to be deleted. An account with a password proves it; a guest says `confirm: true`. Every
 * other device is signed out now. Answers `{ dueAt }`, or `delete-off`, `frozen`, `rate`, `bad-login`, `body`, or
 * `delete-guild` for the master of a guild with other members, who hands the guild on first.
 * @param {any} ctx @param {any} env @param {{ player: any, session: any }} who @param {{ password?: unknown, confirm?: unknown }} body
 */
export async function requestErase(ctx, env, who, body) {
  const { db, nowS } = ctx;
  const { player, session } = who;
  if (!eraseOn(env)) return { error: 'delete-off' };
  if (frozenNow(player, nowS)) return { error: 'frozen' };
  const refused = await passwordRefused(ctx, player, body?.password);
  if (refused) return { error: refused };
  if (!player.password && body?.confirm !== true) return { error: 'body' };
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

/**
 * Take the request back, until its days run out. Past them the erasure may have begun, and nothing takes it back.
 * Answers `{ cancelled }`, the count. @param {any} ctx @param {any} player
 */
export async function cancelErase(ctx, player) {
  const gone = await ctx.db.prepare('DELETE FROM account_deletions WHERE player_id = ? AND erased_at IS NULL AND due_at > ?').bind(player.id, ctx.nowS).run();
  return { cancelled: gone?.meta?.changes ?? 0 };
}

/** The request still stands and its days have run out: every statement of the erasure writes only while this holds. */
const DUE = 'EXISTS (SELECT 1 FROM account_deletions WHERE player_id = ?1 AND erased_at IS NULL AND due_at <= ?2)';

/**
 * The statements that take a person out of an account's row and remove what only they could use. The mark that the
 * erasure is done is written last, so the ones before it see the request still standing.
 */
function eraseStatements(/** @type {any} */ db, /** @type {string} */ id, /** @type {number} */ nowS) {
  const each = (/** @type {string} */ sql) => db.prepare(`${sql} AND ${DUE}`).bind(id, nowS);
  return [
    // these two read the name the row still holds, so they come before the write that takes it off
    each('INSERT OR IGNORE INTO retired_handles (handle_lc, at) SELECT handle_lc, ?2 FROM players WHERE id = ?1 AND handle_lc IS NOT NULL'),
    each('DELETE FROM guild_invites WHERE by_name = (SELECT handle FROM players WHERE id = ?1)'),
    each(
      `UPDATE players SET handle = NULL, handle_lc = NULL, guest_name = '', password = NULL, recovery_hash = NULL, email = NULL, name_as = NULL, title = NULL,
         patreon_user = NULL, patreon_tiers = NULL, patreon_status = NULL, patreon_at = NULL, discord_wares = '', rank_tiers = '' WHERE id = ?1`,
    ),
    each('DELETE FROM sessions WHERE player_id = ?1'),
    each('DELETE FROM staff_sessions WHERE player_id = ?1'),
    each('DELETE FROM staff_keys WHERE player_id = ?1'),
    each('DELETE FROM passkeys WHERE player_id = ?1'),
    each('DELETE FROM passkey_challenges WHERE player_id = ?1'),
    each('DELETE FROM auth_device_codes WHERE player_id = ?1'),
    each('DELETE FROM discord_oauth_links WHERE player_id = ?1'),
    // the journal's letters waiting for the linked Discord account read the link, so they go before it
    each('DELETE FROM discord_notices WHERE discord_id IN (SELECT discord_id FROM discord_links WHERE player_id = ?1)'),
    each('DELETE FROM discord_reminders WHERE discord_id IN (SELECT discord_id FROM discord_links WHERE player_id = ?1)'),
    each('DELETE FROM discord_links WHERE player_id = ?1'),
    each('DELETE FROM discord_link_codes WHERE player_id = ?1'),
    each('DELETE FROM blocks WHERE player = ?1'),
    each('DELETE FROM blocks WHERE blocked = ?1'),
    each('DELETE FROM letters WHERE to_id = ?1'),
    each('DELETE FROM server_post WHERE to_id = ?1'),
    each('DELETE FROM pda_feedback WHERE player_id = ?1'),
    each('DELETE FROM guild_requests WHERE player = ?1'),
    each('DELETE FROM guild_invites WHERE player = ?1'),
    // what the account wrote to others stays theirs to read, with no sender's or author's name on it
    each("UPDATE letters SET from_name = '' WHERE from_id = ?1"),
    each("UPDATE board_notes SET author_name = '' WHERE author = ?1"),
    each("UPDATE board_notices SET author_name = '' WHERE author = ?1"),
    each("UPDATE guild_notes SET author_name = '' WHERE author = ?1"),
    // a report it sent keeps its place in the readers' list, and a case its count, with none of the account's words
    db.prepare(`UPDATE private_reports SET subject = ?3, body = ?4, context = NULL WHERE from_id = ?1 AND ${DUE}`).bind(id, nowS, ERASED_SUBJECT, ERASED_BODY),
    each('UPDATE mod_reports SET note = NULL WHERE reporter = ?1'),
    each('DELETE FROM appeals WHERE player_id = ?1'),
    each('DELETE FROM push_subs WHERE player_id = ?1'),
    each('DELETE FROM site_public_chars WHERE player_id = ?1'),
    each('DELETE FROM staff_chat_lines WHERE player = ?1'),
    each('DELETE FROM staff_chat_threads WHERE player = ?1'),
    // the journal's own: standing, expeditions, the boards it read. Its poll votes stay, nameless, so a poll adds up.
    each('DELETE FROM rank_tiers WHERE player_id = ?1'),
    each('DELETE FROM rank_tally WHERE player_id = ?1'),
    each('DELETE FROM exp_errands WHERE player_id = ?1'),
    each('DELETE FROM exp_points WHERE player_id = ?1'),
    each('DELETE FROM exp_unlocks WHERE player_id = ?1'),
    each('DELETE FROM pda_boards WHERE player_id = ?1'),
    // a ship mid-fight stays until the fight's rival is done with it, then fades from every map
    each("DELETE FROM sea_log WHERE char_id IN (SELECT char_id FROM sea_captains WHERE player_id = ?1 AND state != 'battle')"),
    each("DELETE FROM sea_captains WHERE player_id = ?1 AND state != 'battle'"),
    db.prepare('UPDATE account_deletions SET erased_at = ?2 WHERE player_id = ?1 AND erased_at IS NULL AND due_at <= ?2').bind(id, nowS),
  ];
}

/**
 * The account leaves each guild it is in, as a member who will never act again does: its place on the roll goes, a
 * guild it led passes to the next in line, and a guild it leaves empty with nothing kept goes. False while more are
 * left for the next firing. @param {{ db: any, nowS: number }} ctx @param {string} id
 */
async function leftGuilds(ctx, id) {
  const rows = (await ctx.db.prepare('SELECT char_id FROM guild_members WHERE player = ? LIMIT ?').bind(id, ERASE_GUILDS_A_FIRING).all())?.results ?? [];
  if (!rows.length) return true;
  // loaded here, never as this file loads: the guilds' file reaches most of the service
  const { guildMemberDead } = await import('./guilds.js');
  for (const row of rows) await guildMemberDead(ctx.db, id, row.char_id);
  return rows.length < ERASE_GUILDS_A_FIRING;
}

/**
 * Whether Discord's answer to taking a role back lets the erasure go on. One it could not take (no answer, 429, a
 * 5xx) does not: the link still says whose role it is, and a later firing asks again. Any other answer does: the
 * role is gone, the member is not on the server, or the bot itself is refused, which is said once and waits for
 * nobody. @param {number} status
 */
function roleSettled(status) {
  if (status === 0 || status === 429 || status >= 500) return false;
  if (status !== 204 && status !== 404) {
    switchWarning('DISCORD_LINKED_ROLE', `Discord answered ${status} when an erased account's role was taken back, and the erasure went on without it`);
  }
  return true;
}

/**
 * The clock's step: erase one account whose days have run out, the one worked on longest ago first. Its saves go
 * first, a few a firing; then its guilds; then a linked member's Discord role is taken back, while the link still
 * says whose it is; then everything else in one batch. An account staff hold frozen waits until it is let go. A
 * step that left more for the next firing marks the account ready again; one that failed, or whose role Discord
 * could not take back, leaves it tried, to wait ERASE_RETRY_S. Answers 1 when finished.
 * @param {{ db: any, nowS: number }} ctx @param {any} env @param {(url: string, init?: any) => Promise<any>} [fetchFn]
 */
export async function eraseStep(ctx, env, fetchFn = (url, init) => globalThis.fetch(url, init)) {
  if (!eraseOn(env)) return 0;
  const { db, nowS } = ctx;
  const due = await db
    .prepare(
      `SELECT d.player_id FROM account_deletions d LEFT JOIN players p ON p.id = d.player_id
       WHERE d.erased_at IS NULL AND d.due_at <= ?1 AND d.tried_at <= ?2 AND (p.frozen_until IS NULL OR p.frozen_until <= ?1)
       ORDER BY d.tried_at, d.due_at LIMIT 1`,
    )
    .bind(nowS, nowS - ERASE_RETRY_S)
    .first();
  if (!due) return 0;
  const id = due.player_id;
  const mark = (/** @type {number} */ at) => db.prepare('UPDATE account_deletions SET tried_at = ? WHERE player_id = ? AND erased_at IS NULL').bind(at, id).run();
  await mark(nowS);
  const saves = (await db.prepare('SELECT character_id, save_name FROM saves WHERE player_id = ? LIMIT ?').bind(id, ERASE_SAVES_A_FIRING + 1).all())?.results ?? [];
  for (const save of saves.slice(0, ERASE_SAVES_A_FIRING)) {
    // The row goes with its bytes. Bytes the store would not delete are named in the log, so a person can remove them.
    for (const part of ['data', 'shot']) {
      const key = saveKey(id, save.character_id, save.save_name, part);
      await env.SAVES?.delete(key).catch(() => console.error('[erase] a save\'s bytes were not deleted and nothing names them now:', key));
    }
    await deleteSave({ db, bucket: null }, id, { characterId: save.character_id, saveName: save.save_name });
  }
  if (saves.length > ERASE_SAVES_A_FIRING || !(await leftGuilds(ctx, id))) {
    await mark(nowS - ERASE_RETRY_S);
    return 0;
  }
  const link = linkedRoleOn(env) ? await db.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').bind(id).first() : null;
  if (link?.discord_id && !roleSettled(await linkedRoleStatus(env, fetchFn, link.discord_id, false))) return 0;
  const done = await db.batch(eraseStatements(db, id, nowS));
  return done?.at(-1)?.meta?.changes ? 1 : 0;
}
