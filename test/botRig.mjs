// The bot's test rig: a D1 over node:sqlite with the bot's migrations, a fake Discord (REST and OAuth) that records
// every call, real Ed25519 signatures for interactions, and stubs for the Gateway object and the account service.
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';
import assert from 'node:assert/strict';
import { createDispatcher } from '../server-bot/src/botDispatch.js';
import { handle } from '../server-bot/src/botWorker.js';
import { createCache } from '../server-bot/src/botCache.js';
import { createRest } from '../server-bot/src/botRest.js';
import { moduleHandlers } from '../server-bot/src/botRegistry.js';
import { writeConfig } from '../server-bot/src/botStore.js';
import { referencedIds, validate } from '../src/bot/botConfigLaw.js';
import { moduleOf } from '../src/bot/botModules.js';

const MIGRATIONS = readdirSync(new URL('../server-bot/migrations', import.meta.url))
  .filter((f) => f.endsWith('.sql'))
  .sort();

/** A fresh bot database, every migration applied, in D1's shape. */
export function botDb() {
  const db = new DatabaseSync(':memory:');
  for (const f of MIGRATIONS) db.exec(readFileSync(new URL(`../server-bot/migrations/${f}`, import.meta.url), 'utf8'));
  const prepare = (sql) => {
    const stmt = db.prepare(sql);
    let args = [];
    const api = {
      bind(...a) {
        if (a.length > 100) throw new Error(`D1_ERROR: too many SQL variables (${a.length})`);
        args = a.map((v) => (v === undefined ? null : v));
        return api;
      },
      async first() {
        return stmt.get(...args) ?? null;
      },
      async all() {
        return { results: stmt.all(...args) };
      },
      async run() {
        const r = stmt.run(...args);
        return { meta: { changes: Number(r.changes), last_row_id: Number(r.lastInsertRowid) } };
      },
      _run() {
        return { results: stmt.all(...args) };
      },
    };
    return api;
  };
  return {
    _raw: db,
    prepare,
    async batch(list) {
      db.exec('BEGIN');
      try {
        const out = list.map((s) => s._run());
        db.exec('COMMIT');
        return out;
      } catch (e) {
        db.exec('ROLLBACK');
        throw e;
      }
    },
  };
}

export const GUILD = '900000000000000001';
export const OWNER = '128705730965536768';
export const MOD = '900000000000000010';
export const MEMBER = '900000000000000011';
export const MOD_ROLE = '900000000000000020';
export const APP_ID = '900000000000000099';

/** A guild as the Gateway sends it on GUILD_CREATE. */
export const guildCreate = (over = {}) => ({
  id: GUILD,
  name: 'DFO Online',
  icon: null,
  owner_id: OWNER,
  member_count: 3,
  roles: [
    { id: GUILD, name: '@everyone', color: 0, position: 0, permissions: String(1 << 10), managed: false },
    { id: MOD_ROLE, name: 'Moderators', color: 0x8a5a2b, position: 1, permissions: String((1 << 13) | (1 << 10)), managed: false },
  ],
  channels: [
    { id: '900000000000000030', name: 'general', type: 0, position: 0 },
    { id: '900000000000000031', name: 'mod-log', type: 0, position: 1 },
  ],
  ...over,
});

/**
 * A fake Discord. `routes` maps "METHOD /path" (ids literal) to a handler returning [status, json] or a Response.
 * Every call is recorded with its method, path, headers and body.
 */
export function fakeDiscord(routes = {}) {
  const calls = [];
  const members = new Map([
    [OWNER, { roles: [] }],
    [MOD, { roles: [MOD_ROLE] }],
    [MEMBER, { roles: [] }],
  ]);
  const base = {
    'GET /api/v10/gateway/bot': () => [200, { url: 'wss://gateway.discord.gg', session_start_limit: { remaining: 999, reset_after: 0 } }],
    'POST /api/v10/oauth2/token': (req) => (String(req.body).includes('code=goodcode') ? [200, { access_token: 'acc-token-0000000000', token_type: 'Bearer' }] : [400, { error: 'invalid_grant' }]),
    'POST /api/v10/oauth2/token/revoke': () => [200, {}],
  };
  const fetchFn = async (url, init = {}) => {
    const u = new URL(url);
    const method = (init.method ?? 'GET').toUpperCase();
    const headers = Object.fromEntries(Object.entries(init.headers ?? {}).map(([k, v]) => [k.toLowerCase(), v]));
    const body = typeof init.body === 'string' ? init.body : init.body ? String(init.body) : '';
    const call = { method, path: u.pathname, query: u.search, headers, body };
    calls.push(call);
    const key = `${method} ${u.pathname}`;
    let h = routes[key] ?? base[key];
    if (!h && method === 'GET' && u.pathname === '/api/v10/users/@me') {
      h = () => (headers.authorization === 'Bearer acc-token-0000000000' ? [200, { id: MOD, username: 'mod', global_name: 'Mod' }] : [401, {}]);
    }
    const gm = /^\/api\/v10\/guilds\/(\d+)\/members\/(\d+)$/.exec(u.pathname);
    if (!h && method === 'GET' && gm) {
      h = () => (members.has(gm[2]) ? [200, { user: { id: gm[2] }, roles: members.get(gm[2]).roles }] : [404, { code: 10007, message: 'Unknown Member' }]);
    }
    if (!h) return new Response(JSON.stringify({ message: 'no fake route', code: 0 }), { status: 404 });
    const out = await h(call);
    if (out instanceof Response) return out;
    const [status, json, extra = {}] = out;
    return new Response(JSON.stringify(json), { status, headers: { 'content-type': 'application/json', ...extra } });
  };
  return { fetchFn, calls, members };
}

/** An Ed25519 pair for the application, and a signer for interactions. */
export async function interactionKeys() {
  const { subtle } = globalThis.crypto;
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const raw = new Uint8Array(await subtle.exportKey('raw', pair.publicKey));
  const publicKeyHex = Buffer.from(raw).toString('hex');
  /** A signed request to the interactions route. */
  const signed = async (body, { ts = Math.floor(Date.now() / 1000), base = 'https://bot.test' } = {}) => {
    const text = JSON.stringify(body);
    const msg = new TextEncoder().encode(String(ts) + text);
    const sig = Buffer.from(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, pair.privateKey, msg))).toString('hex');
    return new Request(`${base}/v1/discord/interactions`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'x-signature-ed25519': sig, 'x-signature-timestamp': String(ts) },
      body: text,
    });
  };
  return { publicKeyHex, signed };
}

/** A Gateway namespace stub: answers status, records every path asked. */
export function fakeGatewayNs(status = { state: 'ready', live: true, latencyMs: 42 }) {
  const asked = [];
  const stub = {
    async fetch(url, init = {}) {
      const path = new URL(url).pathname;
      asked.push({ path, body: init.body ? JSON.parse(init.body) : null });
      return new Response(JSON.stringify(path === '/config' ? { ok: true } : status));
    },
  };
  return { ns: { idFromName: (n) => n, get: () => stub }, asked };
}

/** The account service's binding: records what is forwarded and answers as `answer` says. */
export function fakeAccounts(answer = () => new Response(JSON.stringify({ type: 4, data: { content: 'from the game' } }))) {
  const got = [];
  return {
    got,
    binding: {
      async fetch(request) {
        got.push({ url: request.url, headers: Object.fromEntries(request.headers), body: await request.text() });
        return answer(request);
      },
    },
  };
}

/** An R2 bucket in memory: put, get and delete, each object with its type. */
export function fakeBucket() {
  const held = new Map();
  return {
    held,
    async put(key, bytes, opts = {}) {
      held.set(key, { bytes: new Uint8Array(bytes), httpMetadata: opts.httpMetadata ?? {} });
    },
    async get(key) {
      const found = held.get(key);
      return found ? { body: found.bytes, httpMetadata: found.httpMetadata } : null;
    },
    async delete(key) {
      held.delete(key);
    },
  };
}

/** The env a test bot runs with. */
export function botEnv(over = {}) {
  return {
    BOT_URL: 'https://daggerfall-bot.example.workers.dev',
    PANEL_URL: 'https://daggerfalljs.dev/panel/',
    PANEL_ORIGINS: 'https://daggerfalljs.dev,http://localhost:5173',
    ACCOUNTS_URL: 'https://daggerfall-accounts.example.workers.dev',
    BOT_OWNERS: OWNER,
    DISCORD_BOT_TOKEN: 'bot-token-for-tests',
    DISCORD_CLIENT_SECRET: 'client-secret-for-tests',
    DISCORD_APPLICATION_ID: APP_ID,
    ...over,
  };
}

/** An execution context that keeps what was handed to waitUntil. */
export function exec() {
  const later = [];
  return { later, waitUntil: (p) => later.push(p), settle: () => Promise.all(later) };
}

export const BOT_ID = '900000000000000098';
export const ADMIN_ROLE = '900000000000000021';
export const BOT_ROLE = '900000000000000022';
export const TARGET = '900000000000000012';
export const LOG_CHANNEL = '900000000000000031';
export const TEXT_CHANNEL = '900000000000000030';

/** A server with an owner, an admin role above the bot's, a moderator role below it, and a plain member. */
export const guildWithRanks = () =>
  guildCreate({
    roles: [
      { id: GUILD, name: '@everyone', color: 0, position: 0, permissions: String(1 << 10), managed: false },
      { id: MOD_ROLE, name: 'Moderators', color: 0, position: 2, permissions: String((1n << 40n) | (1n << 13n) | (1n << 1n)), managed: false },
      { id: BOT_ROLE, name: 'DFO Bot', color: 0, position: 4, permissions: String(1n << 3n), managed: true },
      { id: ADMIN_ROLE, name: 'Admins', color: 0, position: 5, permissions: String(1n << 3n), managed: false },
    ],
  });

/**
 * A Discord that keeps state: members, bans, time-outs, direct messages, posts, channel overwrites and messages. Tests
 * read what happened from it, not which calls were made.
 */
export function guildDiscord() {
  const state = {
    members: new Map([
      [OWNER, { roles: [] }],
      [MOD, { roles: [MOD_ROLE] }],
      [MEMBER, { roles: [] }],
      [TARGET, { roles: [] }],
      [BOT_ID, { roles: [BOT_ROLE] }],
    ]),
    bans: new Map(),
    timeouts: new Map(),
    dms: [],
    posts: [],
    edits: [],
    channels: new Map([[TEXT_CHANNEL, { id: TEXT_CHANNEL, permission_overwrites: [{ id: GUILD, type: 0, allow: String(1 << 6), deny: '0' }], rate_limit_per_user: 0 }]]),
    messages: new Map(),
    deleted: [],
    calls: [],
    // channels the bot may not post in, as Discord answers a missing permission
    closed: new Set(),
  };
  const ok = (json, status = 200) => new Response(json === undefined ? null : JSON.stringify(json), { status, headers: { 'content-type': 'application/json' } });
  const gone = (code) => ok({ code, message: 'Unknown' }, 404);
  const routes = [
    ['GET', /^\/users\/@me$/, () => ok({ id: BOT_ID, username: 'DFO Bot' })],
    ['GET', /^\/users\/(\d+)$/, (m) => ok({ id: m[1], username: `user${m[1].slice(-2)}` })],
    ['GET', /^\/guilds\/\d+\/members\/(\d+)$/, (m) => (state.members.has(m[1]) ? ok({ user: { id: m[1] }, roles: state.members.get(m[1]).roles }) : gone(10007))],
    ['PATCH', /^\/guilds\/\d+\/members\/(\d+)$/, (m, body) => {
      if (!state.members.has(m[1])) return gone(10007);
      if ('communication_disabled_until' in body) state.timeouts.set(m[1], body.communication_disabled_until);
      if (Array.isArray(body.roles)) state.members.get(m[1]).roles = body.roles;
      return ok({});
    }],
    ['PUT', /^\/guilds\/\d+\/members\/(\d+)\/roles\/(\d+)$/, (m) => {
      const member = state.members.get(m[1]);
      if (!member) return gone(10007);
      if (!member.roles.includes(m[2])) member.roles.push(m[2]);
      return ok(undefined, 204);
    }],
    ['DELETE', /^\/guilds\/\d+\/members\/(\d+)\/roles\/(\d+)$/, (m) => {
      const member = state.members.get(m[1]);
      if (!member) return gone(10007);
      member.roles = member.roles.filter((role) => role !== m[2]);
      return ok(undefined, 204);
    }],
    ['DELETE', /^\/guilds\/\d+\/members\/(\d+)$/, (m) => (state.members.delete(m[1]) ? ok(undefined, 204) : gone(10007))],
    ['PUT', /^\/guilds\/\d+\/bans\/(\d+)$/, (m, body) => {
      state.bans.set(m[1], body);
      state.members.delete(m[1]);
      return ok(undefined, 204);
    }],
    ['DELETE', /^\/guilds\/\d+\/bans\/(\d+)$/, (m) => (state.bans.delete(m[1]) ? ok(undefined, 204) : gone(10026))],
    ['GET', /^\/guilds\/\d+\/bans$/, () => ok([...state.bans.keys()].map((id) => ({ user: { id, username: `user${id.slice(-2)}` }, reason: 'r' })))],
    ['POST', /^\/users\/@me\/channels$/, (m, body) => ok({ id: `dm${body.recipient_id}` })],
    ['POST', /^\/channels\/([\w]+)\/messages$/, (m, body) => {
      if (state.closed.has(m[1])) return ok({ code: 50013, message: 'Missing Permissions' }, 403);
      const message = { id: String(9_000_000 + state.posts.length), channel: m[1], ...body };
      if (m[1].startsWith('dm')) state.dms.push({ to: m[1].slice(2), ...body });
      else state.posts.push(message);
      return ok(message);
    }],
    ['PATCH', /^\/channels\/(\d+)\/messages\/(\d+)$/, (m, body) => {
      if (state.deleted.includes(m[2])) return gone(10008);
      if (state.editsDown) return ok({ message: 'Service unavailable' }, 503);
      state.edits.push({ channel: m[1], id: m[2], ...body });
      return ok({ id: m[2], ...body });
    }],
    ['PATCH', /^\/webhooks\/\d+\/[^/]+\/messages\/@original$/, (m, body) => {
      state.edits.push({ original: true, ...body });
      return ok({});
    }],
    ['POST', /^\/guilds\/\d+\/channels$/, (m, body) => {
      const id = String(800_000_000_000_000_000n + BigInt(state.channels.size));
      state.channels.set(id, { id, ...body });
      return ok({ id, ...body });
    }],
    ['DELETE', /^\/channels\/(\d+)$/, (m) => {
      state.gone = [...(state.gone ?? []), m[1]];
      return state.channels.delete(m[1]) ? ok({ id: m[1] }) : gone(10003);
    }],
    ['GET', /^\/channels\/(\d+)$/, (m) => (state.channels.has(m[1]) ? ok(state.channels.get(m[1])) : gone(10003))],
    ['PATCH', /^\/channels\/(\d+)$/, (m, body) => {
      const channel = state.channels.get(m[1]);
      if (!channel) return gone(10003);
      Object.assign(channel, body);
      return ok(channel);
    }],
    ['PUT', /^\/channels\/(\d+)\/permissions\/(\d+)$/, (m, body) => {
      const channel = state.channels.get(m[1]);
      channel.permission_overwrites = [...channel.permission_overwrites.filter((o) => o.id !== m[2]), { id: m[2], ...body }];
      return ok(undefined, 204);
    }],
    ['GET', /^\/channels\/(\d+)\/messages$/, (m) => ok(state.messages.get(m[1]) ?? [])],
    ['POST', /^\/channels\/(\d+)\/messages\/bulk-delete$/, (m, body) => {
      state.deleted.push(...body.messages);
      return ok(undefined, 204);
    }],
    ['PUT', /^\/channels\/(\d+)\/messages\/(\d+)\/reactions\/([^/]+)\/@me$/, (m) => {
      state.reactions = [...(state.reactions ?? []), decodeURIComponent(m[3])];
      return ok(undefined, 204);
    }],
    ['DELETE', /^\/channels\/(\d+)\/messages\/(\d+)$/, (m) => {
      state.deleted.push(m[2]);
      return ok(undefined, 204);
    }],
  ];
  const fetchFn = async (url, init = {}) => {
    const u = new URL(url);
    const method = (init.method ?? 'GET').toUpperCase();
    const path = u.pathname.replace(/^\/api\/v10/, '');
    const body = typeof init.body === 'string' && init.body ? JSON.parse(init.body) : {};
    const headers = Object.fromEntries(Object.entries(init.headers ?? {}).map(([k, v]) => [k.toLowerCase(), v]));
    state.calls.push({ method, path, body, headers, query: u.search });
    for (const [verb, pattern, handler] of state.extra ?? []) {
      const m = verb === method && pattern.exec(path);
      if (m) return handler(m, body, u);
    }
    for (const [verb, pattern, handler] of routes) {
      const m = verb === method && pattern.exec(path);
      if (m) return handler(m, body, u);
    }
    return ok({ message: `no fake route for ${method} ${path}`, code: 0 }, 404);
  };
  return { state, fetchFn };
}

/** The Durable Object's SQL handle over node:sqlite. */
export function fakeSql() {
  const db = new DatabaseSync(':memory:');
  return {
    exec(query, ...bindings) {
      const stmt = db.prepare(query);
      const rows = /^\s*(SELECT|WITH)\b/i.test(query) ? stmt.all(...bindings) : (stmt.run(...bindings), []);
      return { toArray: () => rows };
    },
  };
}

/** A slash command or a press, as Discord sends it, from `userId` holding `perms` and `roles`. */
export function interactionFrom(userId, { perms = '0', roles = [], name = '', options = [], customId = '', resolved = {}, type = 2, channelId = TEXT_CHANNEL } = {}) {
  return {
    type,
    id: '900000000000009999',
    application_id: APP_ID,
    token: 'interaction-token',
    guild_id: GUILD,
    channel_id: channelId,
    member: { user: { id: userId, username: `user${userId.slice(-2)}` }, roles, permissions: String(perms) },
    data: type === 2 ? { name, options, resolved } : { custom_id: customId, component_type: 2 },
  };
}

/** The Gateway's side of the bot with the given modules on: a dispatcher, its cache, a context, a fake Discord. */
export async function standGateway(settings) {
  const db = botDb();
  const discord = guildDiscord();
  const real = globalThis.fetch;
  globalThis.fetch = discord.fetchFn;
  const clock = { now: Date.now() };
  const cache = createCache(fakeSql());
  const dispatcher = createDispatcher({ db, now: () => clock.now, cache });
  for (const [moduleId, config] of Object.entries(settings)) {
    const checked = validate(moduleOf(moduleId).schema, config);
    assert.equal(checked.ok, true, JSON.stringify(checked.errors));
    await writeConfig(db, { guildId: GUILD, moduleId, config: checked.value, enabled: true, rev: 0, by: OWNER, nowS: 1 });
  }
  const ctx = {
    env: botEnv({ BOT_DB: db }),
    db,
    rest: createRest({ token: 'bot-token-for-tests' }),
    now: () => clock.now,
    log: () => {},
    config: (guildId, moduleId) => dispatcher.config(guildId, moduleId),
    snapshot: (guildId) => dispatcher.snapshot(guildId),
    later: () => {},
    cache,
    memory: new Map(),
  };
  dispatcher.use(moduleHandlers(ctx));
  // the server has every channel its settings name, as a real one does: the bot reads back only its own channels
  const guild = guildWithRanks();
  const named = Object.entries(settings).flatMap(([moduleId, config]) =>
    referencedIds(moduleOf(moduleId).schema, validate(moduleOf(moduleId).schema, config).value ?? {}).channels,
  );
  for (const id of new Set(named)) {
    if (!guild.channels.some((channel) => channel.id === id)) guild.channels.push({ id, name: `channel-${id.slice(-2)}`, type: 0, position: guild.channels.length });
  }
  await dispatcher.dispatch('GUILD_CREATE', guild);
  const posts = (channel) => discord.state.posts.filter((p) => p.channel === channel);
  return { db, discord, clock, cache, ctx, dispatcher, posts, send: (type, data) => dispatcher.dispatch(type, data), restore: () => (globalThis.fetch = real) };
}

/** A stood bot: database, fake Discord, Gateway and account service, and the guild seen once. */
export async function standWorker(over = {}) {
  const db = botDb();
  const discord = fakeDiscord(over.routes);
  const gw = fakeGatewayNs();
  const accounts = fakeAccounts(over.accountsAnswer);
  const keys = await interactionKeys();
  const env = botEnv({ BOT_DB: db, GATEWAY: gw.ns, ACCOUNTS: accounts.binding, DISCORD_PUBLIC_KEY: keys.publicKeyHex, ...over.env });
  const dispatcher = createDispatcher({ db, now: () => Date.now() });
  await dispatcher.dispatch('GUILD_CREATE', guildCreate());
  const realFetch = globalThis.fetch;
  globalThis.fetch = discord.fetchFn;
  const x = exec();
  const call = async (req) => {
    try {
      return await handle(req, env, x, { fetchFn: discord.fetchFn });
    } finally {
      await x.settle();
    }
  };
  return { db, discord, gw, accounts, keys, env, call, x, dispatcher, restore: () => (globalThis.fetch = realFetch) };
}

/** Sign a user in through the whole flow and answer their panel token. */
export async function signInPanel(bot, userId = MOD) {
  bot.discord.members.set(userId, bot.discord.members.get(userId) ?? { roles: [] });
  const start = await bot.call(new Request('https://bot.test/v1/auth/discord?to=/panel/'));
  const go = new URL(start.headers.get('location'));
  const state = go.searchParams.get('state');
  bot.discord.calls.length = 0;
  const realRoutes = bot.discord.fetchFn;
  const back = await handle(
    new Request(`https://bot.test/v1/auth/discord/callback?code=goodcode00000&state=${state}`),
    bot.env,
    bot.x,
    {
      fetchFn: async (url, init) =>
        new URL(url).pathname === '/api/v10/users/@me'
          ? new Response(JSON.stringify({ id: userId, username: `u${userId.slice(-2)}`, global_name: 'Someone' }))
          : realRoutes(url, init),
    },
  );
  await bot.x.settle();
  const ticket = new URL(back.headers.get('location')).hash.replace('#ticket=', '');
  const ex = await bot.call(
    new Request('https://bot.test/v1/auth/exchange', {
      method: 'POST',
      headers: { origin: 'https://daggerfalljs.dev', 'content-type': 'application/json' },
      body: JSON.stringify({ ticket }),
    }),
  );
  return (await ex.json()).token;
}

export const panelRequest = (token, path, init = {}) =>
  new Request(`https://bot.test${path}`, {
    ...init,
    headers: { origin: 'https://daggerfalljs.dev', authorization: `Bearer ${token}`, 'content-type': 'application/json', ...(init.headers ?? {}) },
  });
