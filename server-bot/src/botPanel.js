// @ts-check
// The panel's API. Every route needs a signed-in panel session, and every server route works out the person's level in
// that server from Discord itself (their roles, the server's roles, the owners the deploy names, the panel's grants),
// so taking a role away in Discord takes the panel away within a minute.

import { atLeast, levelOf } from '../../src/bot/botAccessLaw.js';
import { validate } from '../../src/bot/botConfigLaw.js';
import { BOT_MODULES, moduleOf } from '../../src/bot/botModules.js';
import { logout, sessionOf } from './botAuth.js';
import { bearer, fail, json, readJson } from './botHttp.js';
import { audit, presentGuilds, readAudit, readConfig, readSnapshot, writeConfig } from './botStore.js';

/** How long a member's roles are trusted before Discord is asked again, ms. */
export const MEMBER_TTL_MS = 60_000;

/**
 * @typedef {import('./botRest.js').Rest} Rest
 * @typedef {import('./botAuth.js').PanelUser} PanelUser
 * @typedef {import('../../src/bot/botAccessLaw.js').Level} Level
 * @typedef {{ env: any, db: any, rest: Rest, nowS: number, nowMs: number, cors: Record<string, string>,
 *   gateway: (path: string, init?: any) => Promise<any> }} PanelCtx
 */

/** @type {Map<string, { roles: string[] | null, at: number }>} */
const members = new Map();

/** The user ids the deploy names as the bot's owners. @param {any} env */
export const ownersOf = (env) =>
  String(env?.BOT_OWNERS ?? '')
    .split(',')
    .map((entry) => entry.trim())
    .filter((entry) => /^\d{5,25}$/.test(entry));

/**
 * A member's roles in a server, or null when they are not in it.
 * @param {PanelCtx} ctx @param {string} guildId @param {string} userId
 * @returns {Promise<string[] | null | 'down'>}
 */
async function memberRoles(ctx, guildId, userId) {
  const key = `${guildId}:${userId}`;
  const hit = members.get(key);
  if (hit && ctx.nowMs - hit.at < MEMBER_TTL_MS) return hit.roles;
  const answer = await ctx.rest.get(`/guilds/${guildId}/members/${userId}`);
  if (!answer.ok && answer.down) return hit ? hit.roles : 'down';
  const roles = answer.ok && Array.isArray(answer.json?.roles) ? answer.json.roles.map(String) : null;
  if (members.size > 10_000) members.clear();
  members.set(key, { roles, at: ctx.nowMs });
  return roles;
}

/**
 * A person's level in a server.
 * @param {PanelCtx} ctx @param {import('./botStore.js').Snapshot} snap @param {string} userId
 * @returns {Promise<Level | 'down'>}
 */
export async function levelIn(ctx, snap, userId) {
  const roles = await memberRoles(ctx, snap.guildId, userId);
  if (roles === 'down') return ownersOf(ctx.env).includes(userId) ? 'owner' : 'down';
  if (roles === null) return ownersOf(ctx.env).includes(userId) ? 'owner' : 'none';
  const core = await readConfig(ctx.db, snap.guildId, 'core');
  return levelOf(
    { id: snap.guildId, owner_id: snap.ownerId, roles: snap.roles },
    { user_id: userId, roles },
    { owners: ownersOf(ctx.env), grants: core?.config.panelGrants ?? [] },
  );
}

/**
 * Route a panel request. Answers null when the path is not the panel's.
 * @param {PanelCtx} ctx @param {Request} request @param {URL} url
 * @returns {Promise<Response | null>}
 */
export async function panelRoute(ctx, request, url) {
  const path = url.pathname;
  if (!path.startsWith('/v1/panel/') && path !== '/v1/auth/logout') return null;
  const session = await sessionOf(ctx, bearer(request));
  if (!session) return fail('auth', 401, ctx.cors, 'Sign in again.');
  const { user } = session;
  if (path === '/v1/auth/logout' && request.method === 'POST') return logout(ctx, session.tokenHash);
  if (path === '/v1/panel/me' && request.method === 'GET') return me(ctx, user);
  if (path === '/v1/panel/gateway' && request.method === 'POST') return gatewayAct(ctx, request, user);

  const match = /^\/v1\/panel\/g\/(\d{5,25})(?:\/(m\/([a-z0-9-]{1,32})|audit))?$/.exec(path);
  if (!match) return fail('route', 404, ctx.cors);
  const snap = await readSnapshot(ctx.db, match[1]);
  if (!snap || !snap.present) return fail('guild', 404, ctx.cors, 'The bot is not in that server.');
  const level = await levelIn(ctx, snap, user.id);
  if (level === 'down') return fail('discord-down', 503, ctx.cors, 'Discord did not answer. Try again in a minute.');
  if (!atLeast(level, 'viewer')) return fail('level', 403, ctx.cors, 'You cannot open the panel for this server.');

  if (!match[2] && request.method === 'GET') return overview(ctx, snap, level);
  if (match[2] === 'audit' && request.method === 'GET') {
    const before = Number(url.searchParams.get('before')) || 0;
    return json({ entries: await readAudit(ctx.db, snap.guildId, before) }, 200, ctx.cors);
  }
  if (match[3]) {
    const mod = moduleOf(match[3]);
    if (!mod) return fail('module', 404, ctx.cors);
    if (!atLeast(level, mod.view)) return fail('level', 403, ctx.cors, 'Your level cannot see this module.');
    if (request.method === 'GET') {
      const config = await readConfig(ctx.db, snap.guildId, mod.id);
      return json({ module: mod.id, ...config, canEdit: atLeast(level, mod.edit) }, 200, ctx.cors);
    }
    if (request.method === 'PUT') return saveModule(ctx, request, snap.guildId, mod, level, user);
  }
  return fail('route', 404, ctx.cors);
}

/** @param {PanelCtx} ctx @param {PanelUser} user */
async function me(ctx, user) {
  const guilds = [];
  for (const snap of await presentGuilds(ctx.db)) {
    const level = await levelIn(ctx, snap, user.id);
    if (level !== 'down' && atLeast(level, 'viewer')) {
      guilds.push({ id: snap.guildId, name: snap.name, icon: snap.icon, level });
    }
  }
  return json({ user, owner: ownersOf(ctx.env).includes(user.id), guilds }, 200, ctx.cors);
}

/** @param {PanelCtx} ctx @param {import('./botStore.js').Snapshot} snap @param {Level} level */
async function overview(ctx, snap, level) {
  const modules = [];
  for (const mod of BOT_MODULES) {
    if (!atLeast(level, mod.view)) continue;
    const config = await readConfig(ctx.db, snap.guildId, mod.id);
    modules.push({
      id: mod.id,
      title: mod.title,
      blurb: mod.blurb,
      group: mod.group,
      enabled: !!config?.enabled,
      canEdit: atLeast(level, mod.edit),
    });
  }
  const gateway = await ctx.gateway('/status').catch(() => null);
  return json(
    {
      guild: { id: snap.guildId, name: snap.name, icon: snap.icon, memberCount: snap.memberCount },
      level,
      gateway,
      modules,
      channels: snap.channels,
      roles: snap.roles.filter((role) => role.id !== snap.guildId),
    },
    200,
    ctx.cors,
  );
}

/**
 * @param {PanelCtx} ctx @param {Request} request @param {string} guildId
 * @param {import('../../src/bot/botModules.js').BotModule} mod @param {Level} level @param {PanelUser} user
 */
async function saveModule(ctx, request, guildId, mod, level, user) {
  if (!atLeast(level, mod.edit)) return fail('level', 403, ctx.cors, 'Your level cannot change this module.');
  const body = await readJson(request);
  if (!body) return fail('body', 400, ctx.cors);
  const checked = validate(mod.schema, body.config);
  if (!checked.ok) return json({ error: 'invalid', errors: checked.errors }, 400, ctx.cors);
  const rev = Number.isSafeInteger(body.rev) && body.rev >= 0 ? body.rev : -1;
  if (rev < 0) return fail('body', 400, ctx.cors);
  const enabled = mod.alwaysOn ? true : body.enabled === true;
  const before = await readConfig(ctx.db, guildId, mod.id);
  const saved = await writeConfig(ctx.db, {
    guildId,
    moduleId: mod.id,
    config: checked.value,
    enabled,
    rev,
    by: user.id,
    nowS: ctx.nowS,
  });
  if (!saved.ok) {
    return json(
      { error: 'stale', rev: saved.stale, message: 'Someone saved this page first. Reload it.' },
      409,
      ctx.cors,
    );
  }
  const changed = Object.keys(checked.value).filter(
    (k) => JSON.stringify(checked.value[k]) !== JSON.stringify(before?.config[k]),
  );
  await audit(ctx.db, {
    guildId,
    actorId: user.id,
    actorName: user.globalName || user.username,
    source: 'panel',
    action: before?.enabled !== enabled ? (enabled ? 'module.on' : 'module.off') : 'module.save',
    target: mod.id,
    detail: { changed },
    nowS: ctx.nowS,
  });
  await ctx.gateway('/config', { method: 'POST', body: JSON.stringify({ guildId, module: mod.id }) }).catch(() => null);
  return json({ rev: saved.rev, config: checked.value, enabled }, 200, ctx.cors);
}

/** POST /v1/panel/gateway {action: 'restart' | 'stop'}: the bot's owners only. @param {PanelCtx} ctx @param {Request} request @param {PanelUser} user */
async function gatewayAct(ctx, request, user) {
  if (!ownersOf(ctx.env).includes(user.id)) return fail('level', 403, ctx.cors, "Only the bot's owners can do this.");
  const body = await readJson(request);
  const action = body?.action;
  if (action !== 'restart' && action !== 'stop') return fail('body', 400, ctx.cors);
  const status = await ctx.gateway(`/${action}`, { method: 'POST' }).catch(() => null);
  for (const snap of await presentGuilds(ctx.db)) {
    await audit(ctx.db, {
      guildId: snap.guildId,
      actorId: user.id,
      actorName: user.globalName || user.username,
      source: 'panel',
      action: `gateway.${action}`,
      nowS: ctx.nowS,
    });
  }
  return json({ gateway: status }, 200, ctx.cors);
}

/** For tests: forget cached member roles. */
export const resetMembers = () => members.clear();
