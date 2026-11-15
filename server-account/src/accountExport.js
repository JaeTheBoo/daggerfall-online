// @ts-check
// A copy of an account's own data, as one JSON document its owner downloads. It holds what the service keeps about
// the person: the profile, devices, characters, saves, purchases, the record of sanctions, the appeals, and the words
// the account wrote to the service (its reports and feedback) or was sent by it. No secret is in it (no password
// hash, recovery code or session secret), and nothing of another person's but a name.
import { displayName, accountKind, overRate } from './accounts.js';
import { OWN_REASON_SQL } from './sanctions.js';
import { switchOn } from './siteSwitches.js';

/** Exports one account may make in a window of half a day. */
export const EXPORTS_A_WINDOW = 5;
export const EXPORT_WINDOW_S = 12 * 3600;
/** The most rows of any one list. */
export const EXPORT_ROWS = 200;
/** The export's own version, so a reader knows its shape. */
export const EXPORT_VERSION = 1;
/** Whether an account may take a copy of its data: the `ACCOUNT_EXPORT` switch. @param {any} env */
export const exportOn = (env) => switchOn(env, 'ACCOUNT_EXPORT');

/** What an export leaves out, and why, in the document itself. */
export const EXPORT_NOT_INCLUDED = Object.freeze([
  'Save files: download them from the game, on the Load screen.',
  'Records of the shared world, such as market sales, guild ledgers and leaderboards. Ask support for these.',
  'Passwords, recovery codes and session secrets. The service keeps only hashes of them.',
]);

const rowsOf = (/** @type {any} */ answer) => answer?.results ?? [];
const json = (/** @type {unknown} */ text) => {
  try {
    return typeof text === 'string' ? JSON.parse(text) : null;
  } catch {
    return null;
  }
};

/**
 * The account's data. Answers `{ export }`, or `site-closed` while the switch is off, or `rate`. A sanction's line
 * says its reason only for a ban a person made, as the account's standing does.
 * @param {any} ctx @param {any} env @param {any} player the account's own row
 */
export async function exportAccount(ctx, env, player) {
  const { db, nowS } = ctx;
  if (!exportOn(env)) return { error: 'site-closed' };
  if (await overRate(ctx, `export:${player.id}`, EXPORTS_A_WINDOW, EXPORT_WINDOW_S)) return { error: 'rate' };
  const id = player.id;
  const [sessions, passkeys, characters, saves, orders, aurum, actions, appeals, blocks, discord, guilds, letters, deletion, post, reports, feedback, flagged] = await db.batch([
    db.prepare('SELECT device_label, created_at, last_seen FROM sessions WHERE player_id = ? ORDER BY last_seen DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT label, created_at, last_used FROM passkeys WHERE player_id = ? ORDER BY created_at LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT id, name, summary, created_at, played_at, dead_at FROM realm_characters WHERE player = ? ORDER BY created_at LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT character_name, save_name, bytes, created_at, updated_at FROM saves WHERE player_id = ? ORDER BY updated_at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT ware, cents, currency, status, created_at, paid_at FROM shop_orders WHERE player = ? ORDER BY created_at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT kind, amount, day, at FROM aurum_ledger WHERE account = ? ORDER BY at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare(`SELECT kind, at, until, ${OWN_REASON_SQL} AS reason FROM mod_actions WHERE target = ? AND void_at IS NULL AND kind != 'dismiss' ORDER BY id DESC LIMIT ?`).bind(id, EXPORT_ROWS),
    db.prepare('SELECT kind, status, text, created_at, answer, answered_at FROM appeals WHERE player_id = ? ORDER BY created_at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT p.handle, p.guest_name, b.at FROM blocks b JOIN players p ON p.id = b.blocked WHERE b.player = ? ORDER BY b.at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT discord_name, linked_at FROM discord_links WHERE player_id = ? LIMIT 1').bind(id),
    db.prepare('SELECT g.name AS guild, m.name, m.rank, m.joined_at FROM guild_members m JOIN guilds g ON g.id = m.guild_id WHERE m.player = ? LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT from_name, subject, body, sent_at, read_at FROM letters WHERE to_id = ? ORDER BY sent_at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT requested_at, due_at FROM account_deletions WHERE player_id = ? AND erased_at IS NULL').bind(id),
    db.prepare('SELECT sender, subject, body, sent_at, read_at FROM server_post WHERE to_id = ? ORDER BY sent_at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT kind, subject, body, state, sent_at FROM private_reports WHERE from_id = ? ORDER BY sent_at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT kind, title, body, status, made_at FROM pda_feedback WHERE player_id = ? ORDER BY made_at DESC LIMIT ?').bind(id, EXPORT_ROWS),
    db.prepare('SELECT reason, note, at FROM mod_reports WHERE reporter = ? ORDER BY at DESC LIMIT ?').bind(id, EXPORT_ROWS),
  ]);
  return {
    export: {
      version: EXPORT_VERSION,
      madeAt: nowS,
      account: {
        id,
        name: displayName(player),
        kind: accountKind(player),
        username: player.handle ?? null,
        email: player.email ?? null,
        createdAt: player.created_at,
        registeredAt: player.registered_at ?? null,
        lastSeen: player.last_seen,
        playedSeconds: player.played_s ?? 0,
        termsVersion: player.terms_version ?? null,
        privacyVersion: player.privacy_version ?? null,
        agreedAt: player.legal_accepted_at ?? null,
        patreonLinked: !!player.patreon_user,
        mutedUntil: player.muted_until ?? null,
        bannedUntil: player.banned_until ?? null,
        banReason: player.ban_reason ?? null,
      },
      devices: rowsOf(sessions).map((/** @type {any} */ row) => ({ label: row.device_label ?? null, signedInAt: row.created_at, lastSeen: row.last_seen })),
      passkeys: rowsOf(passkeys).map((/** @type {any} */ row) => ({ label: row.label ?? null, addedAt: row.created_at, lastUsed: row.last_used ?? null })),
      characters: rowsOf(characters).map((/** @type {any} */ row) => ({ id: row.id, name: row.name, summary: json(row.summary), createdAt: row.created_at, lastPlayed: row.played_at ?? null, diedAt: row.dead_at ?? null })),
      saves: rowsOf(saves).map((/** @type {any} */ row) => ({ character: row.character_name ?? null, name: row.save_name, bytes: row.bytes, createdAt: row.created_at, updatedAt: row.updated_at })),
      purchases: rowsOf(orders).map((/** @type {any} */ row) => ({ item: row.ware, cents: row.cents, currency: row.currency, status: row.status, at: row.created_at, paidAt: row.paid_at ?? null })),
      aurum: rowsOf(aurum).map((/** @type {any} */ row) => ({ kind: row.kind, amount: row.amount, at: row.at })),
      sanctions: rowsOf(actions).map((/** @type {any} */ row) => ({ kind: row.kind, at: row.at, until: row.until ?? null, reason: row.reason ?? null })),
      appeals: rowsOf(appeals).map((/** @type {any} */ row) => ({ kind: row.kind, status: row.status, text: row.text, at: row.created_at, answer: row.answer ?? null, answeredAt: row.answered_at ?? null })),
      blocked: rowsOf(blocks).map((/** @type {any} */ row) => ({ name: displayName(row), at: row.at })),
      discord: rowsOf(discord)[0] ? { name: rowsOf(discord)[0].discord_name ?? null, linkedAt: rowsOf(discord)[0].linked_at } : null,
      guilds: rowsOf(guilds).map((/** @type {any} */ row) => ({ guild: row.guild, character: row.name ?? null, rank: row.rank, joinedAt: row.joined_at })),
      letters: rowsOf(letters).map((/** @type {any} */ row) => ({ from: row.from_name ?? null, subject: row.subject ?? null, body: row.body ?? null, sentAt: row.sent_at, readAt: row.read_at ?? null })),
      deletion: rowsOf(deletion)[0] ? { requestedAt: rowsOf(deletion)[0].requested_at, dueAt: rowsOf(deletion)[0].due_at } : null,
      post: rowsOf(post).map((/** @type {any} */ row) => ({ from: row.sender ?? null, subject: row.subject ?? null, body: row.body ?? null, sentAt: row.sent_at, readAt: row.read_at ?? null })),
      reports: rowsOf(reports).map((/** @type {any} */ row) => ({ kind: row.kind, subject: row.subject, body: row.body, state: row.state, sentAt: row.sent_at })),
      feedback: rowsOf(feedback).map((/** @type {any} */ row) => ({ kind: row.kind, title: row.title, body: row.body, status: row.status, at: row.made_at })),
      chatReports: rowsOf(flagged).map((/** @type {any} */ row) => ({ reason: row.reason, note: row.note ?? null, at: row.at })),
      notIncluded: EXPORT_NOT_INCLUDED,
    },
  };
}
