// @ts-check
// Sign-in through Discord. The page asks for a link (start), Discord sends the player back here (callback), and the
// page that asked collects its session (finish). The account is an ordinary one, named after its Discord name.
// DISCORD_LOGIN = "on" adds it beside the other ways in. "only" makes it the one way in, for a Discord account that
// holds one of the roles the config names: every other way is refused, and an account acts only while Discord's
// word on its role is fresh. Discord's token is used once and never kept.
import { createGuest, openSession, displayName, accountKind, handleRefusal, legalRefusal, overRate } from './accounts.js';
import { patreonPage } from './patreon.js';
import { isBanned } from './sanctions.js';
import { bannedAnswer } from './safety.js';

export const DISCORD_AUTHORIZE = 'https://discord.com/oauth2/authorize';
export const DISCORD_TOKEN = 'https://discord.com/api/oauth2/token';
export const DISCORD_API = 'https://discord.com/api/v10';
/** What the player lets this service read: who they are, and, where a role decides, their roles in their servers. */
export const DISCORD_SCOPE_WHO = 'identify';
export const DISCORD_SCOPE_ROLES = 'identify guilds.members.read';
export const DISCORD_START_PATH = '/v1/auth/discord/start';
export const DISCORD_CALLBACK_PATH = '/v1/auth/discord/callback';
export const DISCORD_FINISH_PATH = '/v1/auth/discord/finish';
export const DISCORD_LOGIN_ROUTES = new Set([DISCORD_START_PATH, DISCORD_CALLBACK_PATH, DISCORD_FINISH_PATH]);
/** How long a sign-in under way may take, s. */
export const DISCORD_LOGIN_LIFE_S = 600;
/** How long Discord's word on a role stands before the account is sent to ask again, s. A var may set another. */
export const DISCORD_FRESH_S = 86_400;
/** How long Discord has to answer one call, ms. */
const DISCORD_ASK_MS = 10_000;

const SNOWFLAKE_RE = /^\d{15,22}$/;
const STATE_RE = /^[A-Za-z0-9_-]{32}$/;
const CHALLENGE_RE = /^[A-Za-z0-9_-]{43}$/;
const VERIFIER_RE = /^[A-Za-z0-9_-]{32,128}$/;

const b64url = (/** @type {Uint8Array} */ bytes) => btoa(String.fromCharCode(...bytes)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
/** A random word of `n` bytes, and the hash of a word, each as text a link carries. */
const wordOf = (/** @type {(b: Uint8Array) => void} */ rand, /** @type {number} */ n) => {
  const b = new Uint8Array(n);
  rand(b);
  return b64url(b);
};
const hashOf = async (/** @type {string} */ word, /** @type {SubtleCrypto} */ subtle) => b64url(new Uint8Array(await subtle.digest('SHA-256', new TextEncoder().encode(word))));

/**
 * The sign-in's settings, or null where it is off. `only` says Discord is the one way in and a role decides.
 * `ready` is false while a setting is missing: Discord then signs nobody in, and an `only` realm is closed, never
 * open. The application's secret is sent where there is one; a public application has none. @param {any} env
 */
export function discordLoginOf(env) {
  const only = env?.DISCORD_LOGIN === 'only';
  if (!only && env?.DISCORD_LOGIN !== 'on') return null;
  const rolesOf = (/** @type {unknown} */ list) => String(list ?? '').split(',').map((r) => r.trim()).filter((r) => SNOWFLAKE_RE.test(r));
  const roles = rolesOf(env.DISCORD_LOGIN_ROLES);
  const fresh = Number(env.DISCORD_LOGIN_FRESH_S);
  const c = {
    clientId: String(env.DISCORD_CLIENT_ID ?? ''),
    secret: String(env.DISCORD_CLIENT_SECRET ?? ''),
    guild: String(env.DISCORD_LOGIN_GUILD ?? ''),
    redirect: String(env.DISCORD_LOGIN_REDIRECT ?? ''),
    roles,
    // the roles whose holder is an admin of the game here (DISCORD_ADMIN_ROLES, titles.js discordAdmin): none, no one
    admins: rolesOf(env.DISCORD_ADMIN_ROLES),
    freshS: Number.isSafeInteger(fresh) && fresh > 0 ? fresh : DISCORD_FRESH_S,
  };
  const asked = SNOWFLAKE_RE.test(c.clientId) && c.redirect.startsWith('https://');
  return { ...c, only, ready: asked && (!only || (SNOWFLAKE_RE.test(c.guild) && roles.length > 0)) };
}

/** The page a player reads when Discord sends them back: by how it went. */
export const DISCORD_PAGES = Object.freeze({
  ok: { heading: 'Signed in', lines: ['You can close this tab and go back to the game.'] },
  'discord-declined': { heading: 'Not signed in', lines: ['Discord was not given leave. Go back to the game to try again.'] },
  'discord-member': { heading: 'Not on the server', lines: ['This Discord account is not a member of the DFO Online server.'] },
  'discord-role': { heading: 'No tester role', lines: ['This Discord account has no role that opens the beta.'] },
  'discord-down': { heading: 'Discord did not answer', lines: ['Go back to the game and try again in a moment.'] },
  ran: { heading: 'This sign-in ran out', lines: ['Go back to the game and start again.'] },
  rate: { heading: 'Too many tries', lines: ['Wait a minute, then go back to the game and start again.'] },
  unset: { heading: 'Sign-in is not set up', lines: ['Discord sign-in is not switched on yet. Ask the developers.'] },
});

/**
 * What Discord says of the player who came back with `code`: `{ id, name }` (and `admin`, where a role decides and
 * the player holds one of the admins' roles), else `{ error }`: `discord-down` (it
 * refused or did not answer) and, where a role decides, `discord-member` (not on the server) and `discord-role` (no
 * such role). `proof` is the word whose hash went out with the link: Discord spends the code only for who holds it.
 * @param {(url: string, init?: any) => Promise<any>} outbound @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg
 * @param {string} code @param {string} proof
 */
export async function discordWord(outbound, cfg, code, proof) {
  const within = () => ({ signal: AbortSignal.timeout(DISCORD_ASK_MS) });
  try {
    const form = new URLSearchParams({ client_id: cfg.clientId, grant_type: 'authorization_code', code, redirect_uri: cfg.redirect, code_verifier: proof });
    if (cfg.secret) form.set('client_secret', cfg.secret);
    const answered = await outbound(DISCORD_TOKEN, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: form.toString(), ...within() });
    if (!answered.ok) return { error: 'discord-down' };
    const token = (await answered.json())?.access_token;
    if (typeof token !== 'string' || !token) return { error: 'discord-down' };
    const as = { headers: { authorization: `Bearer ${token}` } };
    if (!cfg.only) {
      const me = await outbound(`${DISCORD_API}/users/@me`, { ...as, ...within() });
      const user = me.ok ? await me.json() : null;
      if (!SNOWFLAKE_RE.test(String(user?.id ?? ''))) return { error: 'discord-down' };
      return { id: String(user.id), name: String(user.global_name || user.username || 'Player').slice(0, 64) };
    }
    const asked = await outbound(`${DISCORD_API}/users/@me/guilds/${cfg.guild}/member`, { ...as, ...within() });
    if (asked.status === 404) return { error: 'discord-member' };
    if (!asked.ok) return { error: 'discord-down' };
    const member = await asked.json();
    let user = member?.user;
    if (!SNOWFLAKE_RE.test(String(user?.id ?? ''))) {
      const me = await outbound(`${DISCORD_API}/users/@me`, { ...as, ...within() });
      user = me.ok ? await me.json() : null;
    }
    if (!SNOWFLAKE_RE.test(String(user?.id ?? ''))) return { error: 'discord-down' };
    const held = Array.isArray(member?.roles) ? member.roles.map(String) : [];
    if (!held.some((r) => cfg.roles.includes(r))) return { error: 'discord-role' };
    const admin = held.some((r) => cfg.admins.includes(r));
    return { id: String(user.id), name: String(member?.nick || user.global_name || user.username || 'Tester').slice(0, 64), admin };
  } catch {
    return { error: 'discord-down' };
  }
}

/** The names to try as a new account's username, from its Discord name: the name's plain letters, then with digits. */
export function handlesFrom(/** @type {string} */ name, /** @type {(b: Uint8Array) => void} */ rand) {
  const plain = String(name ?? '').normalize('NFKD').replace(/[^A-Za-z0-9_]/g, '').replace(/^[^A-Za-z]+/, '').slice(0, 20);
  const base = plain.length >= 3 ? plain : 'Tester';
  const b = new Uint8Array(4);
  rand(b);
  return [base, ...[...b].map((n) => `${base}${String(n % 100).padStart(2, '0')}`)].filter((h) => handleRefusal(h) === null);
}

/** A new account named after its Discord name, where a name is free. A name taken is tried with digits; none free, it keeps its generated one. */
async function nameAccount(/** @type {any} */ ctx, /** @type {string} */ id, /** @type {string} */ name) {
  for (const handle of handlesFrom(name, ctx.rand)) {
    try {
      const wrote = await ctx.db.prepare('UPDATE players SET handle = ?, handle_lc = ?, registered_at = ? WHERE id = ? AND handle IS NULL').bind(handle, handle.toLowerCase(), ctx.nowS, id).run();
      if (wrote?.meta?.changes) return;
    } catch (e) {
      if (!/UNIQUE|constraint/i.test(String(/** @type {any} */ (e)?.message ?? e))) throw e;
    }
  }
}

/** A sign-in begun: a state kept with the page's challenge, what it ticked and Discord's proof, and Discord's link for it. */
async function start(/** @type {any} */ ctx, /** @type {NonNullable<ReturnType<typeof discordLoginOf>>} */ cfg, /** @type {any} */ body) {
  const challenge = String(body?.challenge ?? '');
  if (!CHALLENGE_RE.test(challenge)) return { status: 400, body: { error: 'body' } };
  const legal = legalRefusal(body) ? null : { terms: body.terms, privacy: body.privacy };
  const state = wordOf(ctx.rand, 24);
  const proof = wordOf(ctx.rand, 32);
  await ctx.db.batch([
    ctx.db.prepare('DELETE FROM discord_logins WHERE created_at < ?').bind(ctx.nowS - DISCORD_LOGIN_LIFE_S),
    ctx.db.prepare('INSERT INTO discord_logins (state, challenge, proof, created_at, terms, privacy) VALUES (?, ?, ?, ?, ?, ?)').bind(state, challenge, proof, ctx.nowS, legal?.terms ?? null, legal?.privacy ?? null),
  ]);
  const q = new URLSearchParams({
    client_id: cfg.clientId,
    response_type: 'code',
    redirect_uri: cfg.redirect,
    scope: cfg.only ? DISCORD_SCOPE_ROLES : DISCORD_SCOPE_WHO,
    state,
    code_challenge: await hashOf(proof, ctx.subtle),
    code_challenge_method: 'S256',
    prompt: 'none',
  });
  return { status: 200, body: { state, url: `${DISCORD_AUTHORIZE}?${q}` } };
}

/** Discord sent the player back: its word on them is kept against the state, and the player reads how it went. */
async function callback(/** @type {any} */ ctx, /** @type {NonNullable<ReturnType<typeof discordLoginOf>>} */ cfg, /** @type {URL} */ url, /** @type {any} */ outbound) {
  const state = url.searchParams.get('state') ?? '';
  const open = STATE_RE.test(state)
    ? await ctx.db.prepare('SELECT proof FROM discord_logins WHERE state = ? AND outcome IS NULL AND created_at >= ?').bind(state, ctx.nowS - DISCORD_LOGIN_LIFE_S).first()
    : null;
  if (!open) return { status: 400, page: DISCORD_PAGES.ran };
  const settle = (/** @type {string} */ outcome, /** @type {{ id: string, name: string, admin?: boolean } | null} */ who = null) =>
    ctx.db
      .prepare('UPDATE discord_logins SET outcome = ?, discord_id = ?, name = ?, checked_at = ?, admin = ? WHERE state = ? AND outcome IS NULL')
      .bind(outcome, who?.id ?? null, who?.name ?? null, ctx.nowS, who?.admin ? 1 : 0, state)
      .run();
  const code = url.searchParams.get('code');
  if (!code || url.searchParams.has('error')) {
    await settle('discord-declined');
    return { status: 200, page: DISCORD_PAGES['discord-declined'] };
  }
  const who = await discordWord(outbound, cfg, code, String(open.proof));
  if ('error' in who) {
    await settle(who.error);
    return { status: who.error === 'discord-down' ? 502 : 403, page: DISCORD_PAGES[/** @type {'discord-down'} */ (who.error)] };
  }
  await settle('ok', who);
  return { status: 200, page: DISCORD_PAGES.ok };
}

/**
 * The page that began the sign-in collects it, proving itself by the word its challenge was made from. `pending`
 * until Discord has answered; then one session, once: for the account that Discord account already stands behind,
 * or a new one where the page ticked the documents (`discord-terms` where it did not).
 */
async function finish(/** @type {any} */ ctx, /** @type {any} */ body) {
  const { db, nowS } = ctx;
  const state = String(body?.state ?? '');
  const verifier = String(body?.verifier ?? '');
  if (!STATE_RE.test(state) || !VERIFIER_RE.test(verifier)) return { status: 400, body: { error: 'body' } };
  const gone = { status: 404, body: { error: 'discord-state' } };
  const row = await db.prepare('SELECT * FROM discord_logins WHERE state = ?').bind(state).first();
  if (!row || row.created_at < nowS - DISCORD_LOGIN_LIFE_S || row.challenge !== (await hashOf(verifier, ctx.subtle))) return gone;
  if (row.outcome == null) return { status: 200, body: { pending: true } };
  const took = await db.prepare('DELETE FROM discord_logins WHERE state = ? AND outcome IS NOT NULL').bind(state).run();
  if (!took?.meta?.changes) return gone;
  if (row.outcome !== 'ok') return { status: 403, body: { error: String(row.outcome) } };
  const label = typeof body.label === 'string' ? body.label : null;
  const linked = () => db.prepare('SELECT player FROM discord_links WHERE discord_id = ?').bind(row.discord_id).first();
  // Discord's word on the admins' roles, as of this sign-in: a role taken away is gone at the next one
  const adminSaid = (/** @type {string} */ id) => db.prepare('UPDATE players SET discord_admin = ? WHERE id = ?').bind(row.admin ? 1 : 0, id).run();
  let link = await linked();
  if (!link) {
    if (!row.terms || !row.privacy) return { status: 403, body: { error: 'discord-terms' } };
    const made = await createGuest(ctx, { deviceLabel: label, legal: { terms: row.terms, privacy: row.privacy } });
    try {
      await db.prepare('INSERT INTO discord_links (player, discord_id, name, checked_at) VALUES (?, ?, ?, ?)').bind(made.id, row.discord_id, row.name, row.checked_at).run();
    } catch (e) {
      if (!/UNIQUE|constraint/i.test(String(/** @type {any} */ (e)?.message ?? e))) throw e;
      // the same person finished on another device first: that account is theirs, and this one is nobody's
      await db.prepare('DELETE FROM players WHERE id = ?').bind(made.id).run();
      link = await linked();
    }
    if (!link) {
      await nameAccount(ctx, made.id, String(row.name ?? ''));
      await adminSaid(made.id);
      const player = await db.prepare('SELECT * FROM players WHERE id = ?').bind(made.id).first();
      return { status: 200, body: { id: made.id, name: displayName(player), kind: accountKind(player), sessionId: made.sessionId, secret: made.secret } };
    }
  }
  const player = await db.prepare('SELECT * FROM players WHERE id = ?').bind(link.player).first();
  if (!player) return gone;
  if (isBanned(player, nowS)) return { status: 403, body: bannedAnswer(player) };
  await db.prepare('UPDATE discord_links SET name = ?, checked_at = ? WHERE player = ?').bind(row.name, row.checked_at, player.id).run();
  await adminSaid(player.id);
  const session = await openSession(ctx, player.id, label);
  return { status: 200, body: { id: player.id, name: displayName(player), kind: accountKind(player), ...session } };
}

/**
 * The sign-in's three doors. Answers `{ status, body }` for the page's two calls and `{ status, html }` for the page
 * a player reads. `readBody` reads a JSON body; `outbound` reaches Discord.
 * @param {any} ctx @param {any} env
 * @param {{ path: string, method: string, url: URL, ip: string, readBody: () => Promise<any>, outbound: (url: string, init?: any) => Promise<any> }} at
 */
export async function discordLoginDoor(ctx, env, { path, method, url, ip, readBody, outbound }) {
  const cfg = discordLoginOf(env);
  // a page asks which way in it should offer before it draws its buttons
  if (path === DISCORD_START_PATH && method === 'GET') return { status: 200, body: { on: !!cfg, only: !!cfg?.only } };
  if (!cfg) return { status: 404, body: { error: 'not-found' } };
  const page = (/** @type {{ status: number, page: any }} */ r) => ({ status: r.status, html: patreonPage(r.page) });
  if (path === DISCORD_CALLBACK_PATH) {
    if (method !== 'GET') return { status: 405, body: { error: 'method' } };
    if (!cfg.ready) return page({ status: 503, page: DISCORD_PAGES.unset });
    if (await overRate(ctx, `ip:${ip}`, 60)) return page({ status: 429, page: DISCORD_PAGES.rate });
    return page(await callback(ctx, cfg, url, outbound));
  }
  if (method !== 'POST') return { status: 405, body: { error: 'method' } };
  if (!cfg.ready) return { status: 503, body: { error: 'server' } };
  const body = await readBody();
  if (!body) return { status: 400, body: { error: 'body' } };
  if (path === DISCORD_FINISH_PATH) return finish(ctx, body);
  if (await overRate(ctx, `ip:${ip}`, 60)) return { status: 429, body: { error: 'rate' } };
  return start(ctx, cfg, body);
}

/**
 * Whether an account may act where Discord is the only way in (`cfg.only`): null, or the refusal. `discord-only` for
 * an account no Discord account stands behind, `discord-again` for one whose role was last read too long ago.
 * @param {{ db: any, nowS: number }} ctx @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {string} playerId
 */
export async function discordGate({ db, nowS }, cfg, playerId) {
  const link = await db.prepare('SELECT checked_at FROM discord_links WHERE player = ?').bind(playerId).first();
  if (!link) return { error: 'discord-only' };
  return link.checked_at + cfg.freshS < nowS ? { error: 'discord-again' } : null;
}
