// The bot's test rig: a D1 over node:sqlite with the bot's migrations, a fake Discord (REST and OAuth) that records
// every call, real Ed25519 signatures for interactions, and stubs for the Gateway object and the account service.
import { readFileSync, readdirSync } from 'node:fs';
import { DatabaseSync } from 'node:sqlite';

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
        return { meta: { changes: Number(r.changes) } };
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
    'POST /api/v10/oauth2/token': (req) => (String(req.body).includes('code=goodcode') ? [200, { access_token: 'acc-token', token_type: 'Bearer' }] : [400, { error: 'invalid_grant' }]),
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
      h = () => (headers.authorization === 'Bearer acc-token' ? [200, { id: MOD, username: 'mod', global_name: 'Mod' }] : [401, {}]);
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

/** The env a test bot runs with. */
export function botEnv(over = {}) {
  return {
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
