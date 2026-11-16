// @ts-check
// The bot's database reads and writes: module settings, the servers the Gateway has seen, and the audit log.

import { channelsWithin, defaults, emojisWithin, salvage } from '../../src/bot/botConfigLaw.js';
import { moduleOf } from '../../src/bot/botModules.js';

/** The most audit rows one read returns. */
export const AUDIT_PAGE = 50;
/** How long audit rows are kept, in seconds. */
export const AUDIT_KEEP_S = 180 * 86_400;

/**
 * @typedef {{ guildId: string, name: string, icon: string | null, ownerId: string, memberCount: number,
 *   roles: Array<{ id: string, name: string, color: number, position: number, permissions: string, managed: boolean }>,
 *   channels: Array<{ id: string, name: string, type: number, parentId: string | null, position: number }>,
 *   emojis: Array<{ id: string, name: string, animated: boolean }>, present: boolean, updatedAt: number }} Snapshot
 */

/** The most server emoji kept: Discord's own cap for a server at its highest boost. */
export const EMOJIS_KEPT = 500;

/** @param {string} text @param {any} fallback */
const parse = (text, fallback) => {
  try {
    return JSON.parse(text);
  } catch {
    return fallback;
  }
};

/**
 * A module's settings in a server: the saved ones checked against today's schema, or the defaults. A channel they name
 * that is not one of the server's own is taken out, so no setting can make the bot post in, or rename, another
 * server's channel. `snap` is the server's snapshot where the caller holds it already.
 * @param {any} db @param {string} guildId @param {string} moduleId @param {Snapshot | null} [snap]
 */
export async function readConfig(db, guildId, moduleId, snap) {
  const mod = moduleOf(moduleId);
  if (!mod) return null;
  const row = await db
    .prepare('SELECT config, enabled, rev, updated_at, updated_by FROM guild_config WHERE guild_id = ? AND module = ?')
    .bind(guildId, moduleId)
    .first();
  if (!row) {
    return { config: defaults(mod.schema), enabled: !!mod.alwaysOn, rev: 0, updatedAt: 0, updatedBy: '' };
  }
  // A setting saved under an older schema may no longer fit: what still can is kept, and only the rest is defaulted.
  const own = snap ?? (await readSnapshot(db, guildId));
  const known = new Set((own?.channels ?? []).map((channel) => channel.id));
  const within = channelsWithin(mod.schema, salvage(mod.schema, parse(row.config, {})), known);
  return {
    config: own ? emojisWithin(mod.schema, within, new Set((own.emojis ?? []).map((emoji) => emoji.id))) : within,
    enabled: !!mod.alwaysOn || row.enabled === 1,
    rev: Number(row.rev),
    updatedAt: Number(row.updated_at),
    updatedBy: String(row.updated_by),
  };
}

/**
 * Save a module's settings when the caller saw the latest revision. Answers the new revision, or `stale` with the
 * revision that is there now.
 * @param {any} db @param {{ guildId: string, moduleId: string, config: Record<string, any>, enabled: boolean,
 *   rev: number, by: string, nowS: number }} w
 * @returns {Promise<{ ok: true, rev: number } | { ok: false, stale: number }>}
 */
export async function writeConfig(db, w) {
  const json = JSON.stringify(w.config);
  const enabled = w.enabled ? 1 : 0;
  if (w.rev === 0) {
    const result = await db
      .prepare(
        'INSERT INTO guild_config (guild_id, module, config, enabled, rev, updated_at, updated_by) VALUES (?, ?, ?, ?, 1, ?, ?) ON CONFLICT DO NOTHING',
      )
      .bind(w.guildId, w.moduleId, json, enabled, w.nowS, w.by)
      .run();
    if (result.meta?.changes === 1) return { ok: true, rev: 1 };
  } else {
    const result = await db
      .prepare(
        'UPDATE guild_config SET config = ?, enabled = ?, rev = rev + 1, updated_at = ?, updated_by = ? WHERE guild_id = ? AND module = ? AND rev = ?',
      )
      .bind(json, enabled, w.nowS, w.by, w.guildId, w.moduleId, w.rev)
      .run();
    if (result.meta?.changes === 1) return { ok: true, rev: w.rev + 1 };
  }
  const now = await db
    .prepare('SELECT rev FROM guild_config WHERE guild_id = ? AND module = ?')
    .bind(w.guildId, w.moduleId)
    .first();
  return { ok: false, stale: Number(now?.rev ?? 0) };
}

/**
 * @param {any} db @param {{ guildId: string, actorId: string, actorName?: string, source: 'panel' | 'discord' | 'bot',
 *   action: string, target?: string, detail?: any, nowS: number }} e
 */
export async function audit(db, e) {
  await db
    .prepare(
      'INSERT INTO audit_log (guild_id, at, actor_id, actor_name, source, action, target, detail) VALUES (?, ?, ?, ?, ?, ?, ?, ?)',
    )
    .bind(
      e.guildId,
      e.nowS,
      e.actorId,
      String(e.actorName ?? '').slice(0, 100),
      e.source,
      e.action,
      String(e.target ?? '').slice(0, 200),
      JSON.stringify(e.detail ?? {}).slice(0, 8_000),
    )
    .run();
}

/**
 * A page of a server's audit log, newest first, before row `before` when given.
 * @param {any} db @param {string} guildId @param {number} [before]
 */
export async function readAudit(db, guildId, before = 0) {
  const result =
    before > 0
      ? await db
          .prepare('SELECT * FROM audit_log WHERE guild_id = ? AND id < ? ORDER BY id DESC LIMIT ?')
          .bind(guildId, before, AUDIT_PAGE)
          .all()
      : await db
          .prepare('SELECT * FROM audit_log WHERE guild_id = ? ORDER BY id DESC LIMIT ?')
          .bind(guildId, AUDIT_PAGE)
          .all();
  return (result.results ?? []).map((/** @type {any} */ row) => ({
    id: Number(row.id),
    at: Number(row.at),
    actorId: String(row.actor_id),
    actorName: String(row.actor_name),
    source: String(row.source),
    action: String(row.action),
    target: String(row.target),
    detail: parse(String(row.detail), {}),
  }));
}

/** @param {any} db @param {Snapshot} snap */
export async function writeSnapshot(db, snap) {
  await db
    .prepare(
      `INSERT INTO guild_snapshot (guild_id, name, icon, owner_id, member_count, roles, channels, emojis, present,
         updated_at)
       VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
       ON CONFLICT (guild_id) DO UPDATE SET name = excluded.name, icon = excluded.icon, owner_id = excluded.owner_id,
         member_count = excluded.member_count, roles = excluded.roles, channels = excluded.channels,
         emojis = excluded.emojis, present = excluded.present, updated_at = excluded.updated_at`,
    )
    .bind(
      snap.guildId,
      snap.name,
      snap.icon,
      snap.ownerId,
      snap.memberCount,
      JSON.stringify(snap.roles),
      JSON.stringify(snap.channels),
      JSON.stringify(snap.emojis ?? []),
      snap.present ? 1 : 0,
      snap.updatedAt,
    )
    .run();
}

/** @param {any} row @returns {Snapshot} */
const snapshotOfRow = (row) => ({
  guildId: String(row.guild_id),
  name: String(row.name),
  icon: row.icon ? String(row.icon) : null,
  ownerId: String(row.owner_id),
  memberCount: Number(row.member_count),
  roles: parse(String(row.roles), []),
  channels: parse(String(row.channels), []),
  emojis: parse(String(row.emojis ?? '[]'), []),
  present: row.present === 1,
  updatedAt: Number(row.updated_at),
});

/** @param {any} db @param {string} guildId @returns {Promise<Snapshot | null>} */
export async function readSnapshot(db, guildId) {
  const row = await db.prepare('SELECT * FROM guild_snapshot WHERE guild_id = ?').bind(guildId).first();
  return row ? snapshotOfRow(row) : null;
}

/** Every server the bot is in. @param {any} db @returns {Promise<Snapshot[]>} */
export async function presentGuilds(db) {
  const result = await db.prepare('SELECT * FROM guild_snapshot WHERE present = 1 ORDER BY name').all();
  return (result.results ?? []).map(snapshotOfRow);
}

/**
 * A Discord guild object, as the Gateway sends it, reduced to what the panel shows.
 * @param {any} guild @param {number} nowS @returns {Snapshot}
 */
export function snapshotOfGuild(guild, nowS) {
  return {
    guildId: String(guild.id),
    name: String(guild.name ?? ''),
    icon: guild.icon ? String(guild.icon) : null,
    ownerId: String(guild.owner_id ?? ''),
    memberCount: Number(guild.member_count) || 0,
    roles: (Array.isArray(guild.roles) ? guild.roles : []).map(roleOf),
    channels: (Array.isArray(guild.channels) ? guild.channels : []).map(channelOf),
    emojis: emojisOf(guild.emojis),
    present: true,
    updatedAt: nowS,
  };
}

/** @param {any} role */
export const roleOf = (role) => ({
  id: String(role.id),
  name: String(role.name ?? ''),
  color: Number(role.color) || 0,
  position: Number(role.position) || 0,
  permissions: String(role.permissions ?? '0'),
  managed: !!role.managed,
});

/** A server's emoji as the panel's picker needs them: usable ones, by id and name. @param {unknown} emojis */
export const emojisOf = (emojis) =>
  (Array.isArray(emojis) ? emojis : [])
    .filter((emoji) => emoji?.id && emoji.available !== false)
    .slice(0, EMOJIS_KEPT)
    .map((emoji) => ({ id: String(emoji.id), name: String(emoji.name ?? 'emoji'), animated: !!emoji.animated }));

/** @param {any} channel */
export const channelOf = (channel) => ({
  id: String(channel.id),
  name: String(channel.name ?? ''),
  type: Number(channel.type) || 0,
  parentId: channel.parent_id ? String(channel.parent_id) : null,
  position: Number(channel.position) || 0,
});

/**
 * Remove what has outlived its use: sign-ins never finished, tickets never collected, idle sessions, old audit rows.
 * @param {any} db @param {number} nowS
 * @param {{ stateS: number, ticketS: number, sessionIdleS: number, sessionMaxS: number }} s
 */
export async function sweep(db, nowS, limits) {
  await db.batch([
    db.prepare('DELETE FROM oauth_states WHERE created_at < ?').bind(nowS - limits.stateS),
    db.prepare('DELETE FROM panel_tickets WHERE created_at < ?').bind(nowS - limits.ticketS),
    db
      .prepare('DELETE FROM panel_sessions WHERE last_seen < ? OR created_at < ?')
      .bind(nowS - limits.sessionIdleS, nowS - limits.sessionMaxS),
    db.prepare('DELETE FROM audit_log WHERE at < ?').bind(nowS - AUDIT_KEEP_S),
  ]);
}
