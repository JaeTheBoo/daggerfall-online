// @ts-check
// The panel's API. Every route needs a signed-in panel session, and every server route works out the person's level in
// that server from Discord itself (their roles, the server's roles, the owners the deploy names, the panel's grants),
// so taking a role away in Discord takes the panel away within a minute.

import { PERM, ROLE_REFUSALS, atLeast, basePermissions, levelOf, roleRefusal } from '../../src/bot/botAccessLaw.js';
import { everyoneSpots, referencedIds, roleSpots, validate } from '../../src/bot/botConfigLaw.js';
import { BOT_MODULES, moduleOf } from '../../src/bot/botModules.js';
import { logout, sessionOf } from './botAuth.js';
import { bearer, fail, json, readJson } from './botHttp.js';
import { audit, presentGuilds, readAudit, readConfig, readSnapshot, writeConfig } from './botStore.js';
import { serverModule } from './botRegistry.js';
import { mediaRoute } from './botMedia.js';
import { EMOJI_REFUSAL, emojiOutside, messagePreview, testMessage } from './botPanelMessages.js';

/** How long a member's roles are trusted before Discord is asked again, ms. */
export const MEMBER_TTL_MS = 60_000;
/** How old roles may be to stand in while Discord does not answer: past it, the panel says Discord is away. */
export const MEMBER_STALE_MS = 10 * 60_000;

/**
 * @typedef {import('./botAuth.js').PanelUser} PanelUser
 * @typedef {import('../../src/bot/botAccessLaw.js').Level} Level
 * @typedef {{ env: any, db: any, rest: import('./botRest.js').Rest, nowS: number, nowMs: number,
 *   cors: Record<string, string>, bot: import('./botKit.js').BotCtx, gateway: (path: string, init?: any) => Promise<any> }} PanelCtx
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
  // while Discord is away, roles read a little while ago stand in; older ones may be roles taken since
  if (!answer.ok && answer.down) return hit && ctx.nowMs - hit.at < MEMBER_STALE_MS ? hit.roles : 'down';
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

  const match =
    /^\/v1\/panel\/g\/(\d{5,25})(?:\/(m\/([a-z0-9-]{1,32})(?:\/([va])\/([a-z0-9-]{1,32}))?|audit|test-message|media(?:\/([a-f0-9]{32}))?))?$/.exec(
      path,
    );
  if (!match) return fail('route', 404, ctx.cors);
  const snap = await readSnapshot(ctx.db, match[1]);
  if (!snap || !snap.present) return fail('guild', 404, ctx.cors, 'The bot is not in that server.');
  const level = await levelIn(ctx, snap, user.id);
  if (level === 'down') return fail('discord-down', 503, ctx.cors, 'Discord did not answer. Try again in a minute.');
  if (!atLeast(level, 'viewer')) return fail('level', 403, ctx.cors, 'You cannot open the panel for this server.');

  if (!match[2] && request.method === 'GET') return overview(ctx, snap, level);
  if (match[2] === 'test-message' && request.method === 'POST') return testMessage(ctx, request, snap, level, user);
  if (match[2]?.startsWith('media')) return mediaRoute(ctx, request, snap, level, user, match[6] ?? '');
  if (match[2] === 'audit' && request.method === 'GET') {
    const before = Number(url.searchParams.get('before')) || 0;
    return json({ entries: await readAudit(ctx.db, snap.guildId, before) }, 200, ctx.cors);
  }
  if (match[3]) {
    const mod = moduleOf(match[3]);
    if (!mod) return fail('module', 404, ctx.cors);
    if (!atLeast(level, mod.view)) return fail('level', 403, ctx.cors, 'Your level cannot see this module.');
    if (match[4] === 'v' && request.method === 'GET') return moduleView(ctx, snap.guildId, mod, match[5], level, url);
    if (match[4] === 'a' && request.method === 'POST')
      return moduleAction(ctx, request, snap, mod, match[5], level, user);
    if (match[4]) return fail('route', 404, ctx.cors);
    if (request.method === 'GET') {
      const config = await readConfig(ctx.db, snap.guildId, mod.id, snap);
      const preview = await messagePreview(ctx, snap, mod, user, config?.config);
      return json({ module: mod.id, ...config, canEdit: atLeast(level, mod.edit), preview }, 200, ctx.cors);
    }
    if (request.method === 'PUT') return saveModule(ctx, request, snap, mod, level, user);
  }
  return fail('route', 404, ctx.cors);
}

/** A channel a setting or an act names must be one of this server's own: the bot's token reaches every server it is
 *  in, so a channel id from another would let one server's settings post there. */
const CHANNEL_REFUSAL = 'A channel named here is not in this server.';
/** The first of `ids` that is not one of the server's channels, or null. @param {import('./botStore.js').Snapshot} snap @param {string[]} ids */
const channelOutside = (snap, ids) => {
  const own = new Set(snap.channels.map((channel) => channel.id));
  return ids.find((id) => !own.has(id)) ?? null;
};

/** How many servers the panel asks Discord about at once when it lists a person's servers. */
const ASK_AT_ONCE = 5;

/** @param {PanelCtx} ctx @param {PanelUser} user */
async function me(ctx, user) {
  const guilds = [];
  const snaps = await presentGuilds(ctx.db);
  for (let at = 0; at < snaps.length; at += ASK_AT_ONCE) {
    const batch = snaps.slice(at, at + ASK_AT_ONCE);
    const levels = await Promise.all(batch.map((snap) => levelIn(ctx, snap, user.id)));
    batch.forEach((snap, i) => {
      const level = levels[i];
      if (level !== 'down' && atLeast(level, 'viewer'))
        guilds.push({ id: snap.guildId, name: snap.name, icon: snap.icon, level });
    });
  }
  return json({ user, owner: ownersOf(ctx.env).includes(user.id), guilds }, 200, ctx.cors);
}

/** @param {PanelCtx} ctx @param {import('./botStore.js').Snapshot} snap @param {Level} level */
async function overview(ctx, snap, level) {
  const modules = [];
  const shown = BOT_MODULES.filter((mod) => atLeast(level, mod.view));
  const configs = await Promise.all(shown.map((mod) => readConfig(ctx.db, snap.guildId, mod.id, snap)));
  for (const [i, mod] of shown.entries()) {
    const config = configs[i];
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
      emojis: snap.emojis ?? [],
    },
    200,
    ctx.cors,
  );
}

/**
 * @param {PanelCtx} ctx @param {Request} request @param {import('./botStore.js').Snapshot} snap
 * @param {import('../../src/bot/botModules.js').BotModule} mod @param {Level} level @param {PanelUser} user
 */
async function saveModule(ctx, request, snap, mod, level, user) {
  const guildId = snap.guildId;
  if (!atLeast(level, mod.edit)) return fail('level', 403, ctx.cors, 'Your level cannot change this module.');
  const body = await readJson(request);
  if (!body) return fail('body', 400, ctx.cors);
  const checked = validate(mod.schema, body.config);
  if (!checked.ok) return json({ error: 'invalid', errors: checked.errors }, 400, ctx.cors);
  const rev = Number.isSafeInteger(body.rev) && body.rev >= 0 ? body.rev : -1;
  if (rev < 0) return fail('body', 400, ctx.cors);
  const enabled = mod.alwaysOn ? true : body.enabled === true;
  const before = await readConfig(ctx.db, guildId, mod.id);
  // A role the save names where the settings did not name it before is held to Discord's own rule for giving it, so
  // the panel never lets anyone hand out a role they could not hand out in Discord - nor move one the owner only named
  // (no experience, say) into a setting that gives it out (a reward, a welcome).
  const held = new Set(before ? roleSpots(mod.schema, before.config) : []);
  const fresh = roleSpots(mod.schema, checked.value).filter((spot) => !held.has(spot));
  const added = [...new Set(fresh.map((spot) => spot.slice(spot.lastIndexOf('=') + 1)))];
  // a mention of everyone set here is the saver's own, as in Discord: it needs Mention Everyone
  const loud = new Set(before ? everyoneSpots(mod.schema, before.config) : []);
  const louder = everyoneSpots(mod.schema, checked.value).some((spot) => !loud.has(spot));
  const owner = level === 'owner';
  if (added.length || (louder && !owner)) {
    const roles = await memberRoles(ctx, guildId, user.id);
    const guild = { id: guildId, owner_id: snap.ownerId, roles: snap.roles };
    const member = { user_id: user.id, roles: Array.isArray(roles) ? roles : [] };
    const refused = roleRefusal(guild, member, added, { owner });
    if (refused) return json({ error: 'role', role: refused.role, message: ROLE_REFUSALS[refused.why] }, 403, ctx.cors);
    if (louder && !owner && (basePermissions(guild, member) & PERM.MENTION_EVERYONE) === 0n)
      return fail('everyone', 403, ctx.cors, 'You need Mention Everyone to mention everyone here.');
  }
  const named = referencedIds(mod.schema, checked.value);
  const foreign = channelOutside(snap, named.channels);
  if (foreign) return json({ error: 'channel', channel: foreign, message: CHANNEL_REFUSAL }, 403, ctx.cors);
  const strange = emojiOutside(snap, named.emojis);
  if (strange) return json({ error: 'emoji', emoji: strange, message: EMOJI_REFUSAL }, 403, ctx.cors);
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
  // A module that keeps something in Discord in step with its settings (AutoMod's rules) does it now and says how.
  const server = serverModule(mod.id);
  const note = server?.saved
    ? await server.saved(ctx.bot, guildId, checked.value, enabled).catch(() => 'Discord was not updated.')
    : '';
  const preview = await messagePreview(ctx, snap, mod, user, checked.value);
  return json({ rev: saved.rev, config: checked.value, enabled, note, preview }, 200, ctx.cors);
}

/**
 * GET .../m/<module>/v/<view>: one of a module's tables.
 * @param {PanelCtx} ctx @param {string} guildId @param {import('../../src/bot/botModules.js').BotModule} mod
 * @param {string} viewId @param {Level} level @param {URL} url
 */
async function moduleView(ctx, guildId, mod, viewId, level, url) {
  const spec = (mod.views ?? []).find((view) => view.id === viewId);
  const read = serverModule(mod.id)?.views?.[viewId];
  if (!spec || !read) return fail('view', 404, ctx.cors);
  if (!atLeast(level, spec.level)) return fail('level', 403, ctx.cors, 'Your level cannot see this table.');
  return json(await read(ctx.bot, guildId, url.searchParams), 200, ctx.cors);
}

/**
 * POST .../m/<module>/a/<action>: one of a module's acts. Its input is checked against the shape the panel drew, and
 * the person must hold both the level and the Discord permission the act names: a panel grant never adds a permission.
 * @param {PanelCtx} ctx @param {Request} request @param {import('./botStore.js').Snapshot} snap
 * @param {import('../../src/bot/botModules.js').BotModule} mod @param {string} actionId @param {Level} level
 * @param {PanelUser} user
 */
async function moduleAction(ctx, request, snap, mod, actionId, level, user) {
  const spec = (mod.actions ?? []).find((action) => action.id === actionId);
  const run = serverModule(mod.id)?.actions?.[actionId];
  if (!spec || !run) return fail('action', 404, ctx.cors);
  if (!atLeast(level, spec.level)) return fail('level', 403, ctx.cors, 'Your level cannot do this.');
  const found = await readConfig(ctx.db, snap.guildId, mod.id, snap);
  if (!found?.enabled) return fail('module-off', 409, ctx.cors, `${mod.title} is off in this server.`);
  const roles = await memberRoles(ctx, snap.guildId, user.id);
  const owner = user.id === snap.ownerId || ownersOf(ctx.env).includes(user.id);
  const perms = Array.isArray(roles)
    ? basePermissions({ id: snap.guildId, owner_id: snap.ownerId, roles: snap.roles }, { user_id: user.id, roles })
    : 0n;
  const needed = spec.perm ? PERM[/** @type {keyof typeof PERM} */ (spec.perm)] : 0n;
  if (!owner && needed && (perms & needed) !== needed) {
    return fail('permission', 403, ctx.cors, 'You lack the Discord permission for this.');
  }
  const body = await readJson(request);
  const checked = validate(spec.inputs, body?.input ?? {});
  if (!checked.ok) return json({ error: 'invalid', errors: checked.errors }, 400, ctx.cors);
  const foreign = channelOutside(snap, referencedIds(spec.inputs, checked.value).channels);
  if (foreign) return json({ error: 'channel', channel: foreign, message: CHANNEL_REFUSAL }, 403, ctx.cors);
  const actor = {
    id: user.id,
    name: user.globalName || user.username,
    avatar: user.avatar,
    roles: Array.isArray(roles) ? roles : [],
    perms,
    owner,
    /** Whether this member could give these roles in Discord: the first refused, or null. @param {string[]} ids */
    mayGive: (ids) =>
      roleRefusal(
        { id: snap.guildId, owner_id: snap.ownerId, roles: snap.roles },
        { user_id: user.id, roles: Array.isArray(roles) ? roles : [] },
        ids,
        { owner },
      ),
  };
  const result = await run(ctx.bot, snap.guildId, checked.value, actor, found.config);
  await audit(ctx.db, {
    guildId: snap.guildId,
    actorId: user.id,
    actorName: actor.name,
    source: 'panel',
    action: `${mod.id}.${actionId}`,
    target: String(checked.value.user ?? checked.value.caseNo ?? ''),
    detail: { ok: result.ok, message: result.message },
    nowS: ctx.nowS,
  });
  return json(result, result.ok ? 200 : 400, ctx.cors);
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
