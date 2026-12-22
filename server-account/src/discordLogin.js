// @ts-check
// Sign-in through Discord. The page asks for a link (start), Discord sends the player back here (callback) and on to
// the way back the start named with a one-time pass, and the page that asked collects its session with it (finish).
// The account is named after its Discord name; a signed-in account may link one instead (linkDiscordStart).
// DISCORD_LOGIN = "on" puts it beside the password, for any Discord account: roles give powers, never a way in.
// "only" makes it the one way in, for a holder of a role the config names: every other way is refused, and an account
// acts only while Discord's word on its role is fresh. Gone stale, the service asks Discord again with the refresh
// token Discord gave, sealed under the service's own key; Discord's access token is used once and never kept.
import { createGuest, openSession, displayName, accountKind, handleRefusal, legalRefusal, overRate, clearRate } from './accounts.js';
import { listedHandles, staffRolesOf, discordRoleListsOf, heldRolesWord } from './titles.js';
import { verifyPassword } from './password.js';
import { patreonPage } from './patreon.js';
import { isBanned } from './sanctions.js';
import { bannedAnswer } from './safety.js';
import { sealWith, openWith } from './sealed.js';
import { openedByDiscord } from './sessionPowers.js';

export const DISCORD_AUTHORIZE = 'https://discord.com/oauth2/authorize';
export const DISCORD_TOKEN = 'https://discord.com/api/oauth2/token';
export const DISCORD_API = 'https://discord.com/api/v10';
/** What the player lets this service read: who they are, and, where a role decides, their roles in their servers. */
export const DISCORD_SCOPE_WHO = 'identify';
export const DISCORD_SCOPE_ROLES = 'identify guilds.members.read';
export const DISCORD_START_PATH = '/v1/auth/discord/start';
export const DISCORD_CALLBACK_PATH = '/v1/auth/discord/callback';
export const DISCORD_FINISH_PATH = '/v1/auth/discord/finish';
// read beside the other role lists in titles.js, which the game's own checks share
export { staffRolesOf };
export const DISCORD_LOGIN_ROUTES = new Set([DISCORD_START_PATH, DISCORD_CALLBACK_PATH, DISCORD_FINISH_PATH]);
/** How long a sign-in under way may take, s. */
export const DISCORD_LOGIN_LIFE_S = 600;
/** How long Discord's word on a role stands before the account is sent to ask again, s. A var may set another. */
export const DISCORD_FRESH_S = 86_400;
/** How long Discord's word stands for an account that holds a staff power of its own, s: in the game and at every
 *  staff door. Such an account can mute, ban and change the realm, so a role taken away in Discord ends it within this. */
export const STAFF_DISCORD_FRESH_S = 15 * 60;
/** How long Discord has to answer one call, ms. */
const DISCORD_ASK_MS = 10_000;
/** How long a kept refresh token may lie unused before the player signs in again, s. */
export const DISCORD_KEEP_S = 30 * 86_400;
/** How long one renewal holds the link before another request may take it, s: two calls to Discord, and room. */
export const DISCORD_RENEW_HOLD_S = 30;
/** How long after Discord did not answer a renewal is tried again, s. */
export const DISCORD_RENEW_RETRY_S = 60;
/** How often a request that found a renewal under way looks for its outcome, ms. */
const DISCORD_RENEW_POLL_MS = 100;
const KEEP_SALT = 'daggerfall-accounts discord-refresh';
const KEEP_KIND = 'refresh';

const SNOWFLAKE_RE = /^\d{15,22}$/;
const STATE_RE = /^[A-Za-z0-9_-]{32}$/;
const CHALLENGE_RE = /^[A-Za-z0-9_-]{43}$/;
const VERIFIER_RE = /^[A-Za-z0-9_-]{32,128}$/;
const PASS_RE = /^[A-Za-z0-9_-]{32}$/;
/** A return page's address: https, or this machine's own for a local run. */
const PAGE_RE = /^(https:\/\/[^\s#]+|http:\/\/(localhost|127\.0\.0\.1)(:\d+)?\/[^\s#]*)$/;
/** The desktop app's loopback address (RFC 8252): it always names the computer that finished Discord's page, so a
 *  sign-in begun elsewhere sends the pass to no one who began it. */
const BACK_RE = /^http:\/\/127\.0\.0\.1:\d{2,5}\/discord$/;

const b64url = (/** @type {Uint8Array} */ bytes) => btoa(String.fromCharCode(...bytes)).replace(/\+/g, '-').replace(/\//g, '_').replace(/=+$/, '');
/** A random word of `n` bytes, and the hash of a word, each as text a link carries. */
const wordOf = (/** @type {(b: Uint8Array) => void} */ rand, /** @type {number} */ n) => {
  const b = new Uint8Array(n);
  rand(b);
  return b64url(b);
};
const hashOf = async (/** @type {string} */ word, /** @type {SubtleCrypto} */ subtle) => b64url(new Uint8Array(await subtle.digest('SHA-256', new TextEncoder().encode(word))));

/**
 * The sign-in's settings, or null where it is off. `only` says Discord is the one way in and a role decides, or,
 * with `anyMember` (DISCORD_LOGIN_ANY_MEMBER = "on"), membership of the server alone. Beside the password, any Discord
 * account gets in, and `rolesRead` says whether the server's roles are asked, for powers alone. `ready` is false while
 * a setting is missing: Discord then signs nobody in, and an `only` realm is closed, never open. The application's
 * secret is sent where there is one; a public application has none. @param {any} env
 */
export function discordLoginOf(env) {
  const only = env?.DISCORD_LOGIN === 'only';
  // a realm open to every player of the server lets in any member who has passed its screening, so it needs no role
  const anyMember = only && env?.DISCORD_LOGIN_ANY_MEMBER === 'on';
  if (!only && env?.DISCORD_LOGIN !== 'on') return null;
  const rolesOf = (/** @type {unknown} */ list) => String(list ?? '').split(',').map((r) => r.trim()).filter((r) => SNOWFLAKE_RE.test(r));
  const roles = rolesOf(env.DISCORD_LOGIN_ROLES);
  const fresh = Number(env.DISCORD_LOGIN_FRESH_S);
  const c = {
    clientId: String(env.DISCORD_CLIENT_ID ?? ''),
    secret: String(env.DISCORD_CLIENT_SECRET ?? ''),
    guild: String(env.DISCORD_LOGIN_GUILD ?? ''),
    redirect: String(env.DISCORD_LOGIN_REDIRECT ?? ''),
    // the game's return page, where a sign-in is collected: the one place the callback sends a browser on to
    page: String(env.DISCORD_LOGIN_PAGE ?? ''),
    // the staff site's own page (STAFF_DISCORD_PAGE): a sign-in begun there goes back there, and opens staff alone
    staffPage: String(env.STAFF_DISCORD_PAGE ?? ''),
    roles,
    anyMember,
    // the admins', the staff positions' and the QA Testers' roles (titles.js discordRoleListsOf): none, no one
    ...discordRoleListsOf(env),
    freshS: Number.isSafeInteger(fresh) && fresh > 0 ? fresh : DISCORD_FRESH_S,
    // the key a refresh token is sealed under: the service's own signing key, which outlives a deploy; none, none is kept
    keepKey: String(env.IDENTITY_PRIVATE_KEY ?? ''),
  };
  const asked = SNOWFLAKE_RE.test(c.clientId) && c.redirect.startsWith('https://');
  const rolesRead = SNOWFLAKE_RE.test(c.guild);
  return { ...c, only, rolesRead, ready: asked && (!only || (rolesRead && (roles.length > 0 || anyMember))) };
}

/** The page a player reads when Discord's way back goes nowhere: the sign-in ran out, too many tries, or none is set up. */
export const DISCORD_PAGES = Object.freeze({
  ran: { heading: 'This sign-in ran out', lines: ['Go back to the game and start again.'] },
  rate: { heading: 'Too many tries', lines: ['Wait a minute, then go back to the game and start again.'] },
  unset: { heading: 'Sign-in is not set up', lines: ['Discord sign-in is not switched on yet. Ask the developers.'] },
});

const within = () => ({ signal: AbortSignal.timeout(DISCORD_ASK_MS) });
/** A refresh token as Discord gives one, or null. */
const refreshOf = (/** @type {any} */ got) => (typeof got?.refresh_token === 'string' && got.refresh_token && got.refresh_token.length <= 512 ? got.refresh_token : null);

/**
 * What Discord says of the player who came back with `code`: `{ id, name }` (where the roles are read, also `admin`, an
 * admins' role held, `staff`, the staff positions' roles held, `tester`, a tester's role held, and `refresh`, Discord's
 * refresh token or null), else `{ error }`: `discord-down` (it refused or did not answer) and, where a role decides,
 * `discord-member` (not on the server) and `discord-role` (no such role). `proof` is the hash's word sent with the link.
 * @param {(url: string, init?: any) => Promise<any>} outbound @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg
 * @param {string} code @param {string} proof
 */
export async function discordWord(outbound, cfg, code, proof) {
  try {
    const form = new URLSearchParams({ client_id: cfg.clientId, grant_type: 'authorization_code', code, redirect_uri: cfg.redirect, code_verifier: proof });
    if (cfg.secret) form.set('client_secret', cfg.secret);
    const answered = await outbound(DISCORD_TOKEN, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: form.toString(), ...within() });
    if (!answered.ok) return { error: 'discord-down' };
    const got = await answered.json();
    const token = got?.access_token;
    if (typeof token !== 'string' || !token) return { error: 'discord-down' };
    const as = { headers: { authorization: `Bearer ${token}` } };
    if (!cfg.rolesRead) {
      const me = await outbound(`${DISCORD_API}/users/@me`, { ...as, ...within() });
      const user = me.ok ? await me.json() : null;
      if (!SNOWFLAKE_RE.test(String(user?.id ?? ''))) return { error: 'discord-down' };
      return { id: String(user.id), name: String(user.global_name || user.username || 'Player').slice(0, 64) };
    }
    const role = await roleWord(outbound, cfg, token);
    return 'error' in role ? role : { ...role, refresh: refreshOf(got) };
  } catch {
    return { error: 'discord-down' };
  }
}

/**
 * Discord's word on the player's role in the server the config names, read with the player's own access token (the
 * scope `guilds.members.read`): `{ id, name, admin, staff, tester }`, or `{ error }` as discordWord says it. `staff` is
 * the staff positions' roles held (DISCORD_STAFF_ROLES), or empty. Where any member gets in (`cfg.anyMember`), no role
 * is asked, and one still in screening is no member yet. Beside the password, a player off the server holds none.
 * @param {(url: string, init?: any) => Promise<any>} outbound @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg
 * @param {string} token
 */
async function roleWord(outbound, cfg, token) {
  const as = { headers: { authorization: `Bearer ${token}` } };
  const asked = await outbound(`${DISCORD_API}/users/@me/guilds/${cfg.guild}/member`, { ...as, ...within() });
  const offServer = asked.status === 404;
  if (offServer && cfg.only) return { error: 'discord-member' };
  if (!asked.ok && !offServer) return { error: 'discord-down' };
  const member = offServer ? null : await asked.json();
  let user = member?.user;
  if (!SNOWFLAKE_RE.test(String(user?.id ?? ''))) {
    const me = await outbound(`${DISCORD_API}/users/@me`, { ...as, ...within() });
    user = me.ok ? await me.json() : null;
  }
  if (!SNOWFLAKE_RE.test(String(user?.id ?? ''))) return { error: 'discord-down' };
  const held = Array.isArray(member?.roles) ? member.roles.map(String) : [];
  if (cfg.only && cfg.anyMember && member?.pending === true) return { error: 'discord-member' };
  if (cfg.only && !cfg.anyMember && !held.some((r) => cfg.roles.includes(r))) return { error: 'discord-role' };
  const { admin, staff, tester } = heldRolesWord(cfg, held);
  return { id: String(user.id), name: String(member?.nick || user.global_name || user.username || 'Tester').slice(0, 64), admin, staff, tester };
}

/**
 * Discord's word on the role again, asked with a kept refresh token: `{ id, name, admin, staff, tester, refresh }`, or `{ error,
 * refresh }`. `discord-declined` where Discord refused the token (its leave taken back, or the token replaced),
 * `discord-down` where it did not answer, and roleWord's. Discord replaces the token at each use: `refresh` is the one
 * to keep, null for none.
 * @param {(url: string, init?: any) => Promise<any>} outbound @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg
 * @param {string} refresh
 */
export async function discordRenewWord(outbound, cfg, refresh) {
  let next = null;
  try {
    const form = new URLSearchParams({ client_id: cfg.clientId, grant_type: 'refresh_token', refresh_token: refresh });
    if (cfg.secret) form.set('client_secret', cfg.secret);
    const answered = await outbound(DISCORD_TOKEN, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: form.toString(), ...within() });
    // a 4xx is Discord's no to this token, which no later try changes; anything else is Discord not answering
    if (!answered.ok) return answered.status >= 400 && answered.status < 500 && answered.status !== 429 ? { error: 'discord-declined', refresh: null } : { error: 'discord-down', refresh };
    const got = await answered.json();
    next = refreshOf(got);
    const token = got?.access_token;
    if (typeof token !== 'string' || !token) return { error: 'discord-down', refresh: next };
    const role = await roleWord(outbound, cfg, token);
    return { ...role, refresh: next };
  } catch {
    return { error: 'discord-down', refresh: next ?? refresh };
  }
}

/** A refresh token sealed for the Discord account it was given for, or null where the service has no key. */
async function sealRefresh(/** @type {any} */ ctx, /** @type {NonNullable<ReturnType<typeof discordLoginOf>>} */ cfg, /** @type {string} */ discordId, /** @type {string | null | undefined} */ refresh) {
  if (!refresh || !cfg.keepKey) return null;
  return sealWith(cfg.keepKey, KEEP_SALT, KEEP_KIND, { p: discordId, x: ctx.nowS + DISCORD_KEEP_S, r: refresh }, ctx);
}

/** The names to try as a new account's username, from its Discord name: the name's plain letters, then with digits. */
export function handlesFrom(/** @type {string} */ name, /** @type {(b: Uint8Array) => void} */ rand) {
  const plain = String(name ?? '').normalize('NFKD').replace(/[^A-Za-z0-9_]/g, '').replace(/^[^A-Za-z]+/, '').slice(0, 20);
  const base = plain.length >= 3 ? plain : 'Tester';
  const b = new Uint8Array(4);
  rand(b);
  return [base, ...[...b].map((n) => `${base}${String(n % 100).padStart(2, '0')}`)].filter((h) => handleRefusal(h) === null);
}

/**
 * A new account named after its Discord name, where a name is free. A name taken is tried with digits; none free, it
 * keeps its generated one. A name on a config list is never taken, since anyone can call themselves anything in Discord.
 * @param {any} ctx @param {string} id @param {string} name @param {Set<string>} listed listedHandles' answer
 */
async function nameAccount(ctx, id, name, listed) {
  for (const handle of handlesFrom(name, ctx.rand)) {
    if (listed.has(handle.toLowerCase())) continue;
    try {
      const wrote = await ctx.db.prepare('UPDATE players SET handle = ?, handle_lc = ?, registered_at = ? WHERE id = ? AND handle IS NULL').bind(handle, handle.toLowerCase(), ctx.nowS, id).run();
      if (wrote?.meta?.changes) return;
    } catch (e) {
      if (!/UNIQUE|constraint/i.test(String(/** @type {any} */ (e)?.message ?? e))) throw e;
    }
  }
}

/**
 * The names an account may not register for itself (accounts.js register), lowercased. Wherever Discord signs players
 * in, every name a config list holds (listedHandles), as nameAccount never gives one either: a list grants no power
 * there, and a stranger must not wear a listed name's title. Elsewhere none, since a player a list names registers
 * that name themselves.
 * @param {any} env
 */
export function namesRefusedAtRegister(env) {
  return discordLoginOf(env) ? listedHandles(env) : new Set();
}

/**
 * Where the browser goes back to: the game's own return page (`page`, the one the config names) or the desktop app's
 * loopback address. Never an address a caller names, or the pass would go to whoever named it. Never nowhere either:
 * a sign-in no pass collects would be collected by any web page that asked from the player's own browser.
 * @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {any} body @returns {string | null}
 */
function backOf(cfg, body) {
  const asked = String(body?.back ?? '');
  return asked === 'page' ? (PAGE_RE.test(cfg.page) ? cfg.page : null) : BACK_RE.test(asked) ? asked : null;
}

/** A sign-in begun: a state kept with the page's challenge, what it ticked and Discord's proof, and Discord's link for it. */
async function start(/** @type {any} */ ctx, /** @type {NonNullable<ReturnType<typeof discordLoginOf>>} */ cfg, /** @type {any} */ body) {
  const challenge = String(body?.challenge ?? '');
  const back = backOf(cfg, body);
  if (!CHALLENGE_RE.test(challenge) || !back) return { status: 400, body: { error: 'body' } };
  const legal = legalRefusal(body) ? null : { terms: body.terms, privacy: body.privacy };
  return begin(ctx, cfg, challenge, back, legal);
}

/**
 * A sign-in begun: a state kept with the page's challenge, its way back, what it ticked and Discord's proof, and
 * Discord's link for it. `linkFor` names the account a link adds this Discord account to (linkDiscordStart), else null;
 * `replaces` the Discord account a change replaces (changeDiscordStart), else null.
 * @param {any} ctx @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {string} challenge
 * @param {string} back @param {{ terms: string, privacy: string } | null} legal @param {string | null} [linkFor]
 * @param {string | null} [replaces]
 */
async function begin(ctx, cfg, challenge, back, legal, linkFor = null, replaces = null) {
  const state = wordOf(ctx.rand, 24);
  const proof = wordOf(ctx.rand, 32);
  await ctx.db.batch([
    ctx.db.prepare('DELETE FROM discord_logins WHERE created_at < ?').bind(ctx.nowS - DISCORD_LOGIN_LIFE_S),
    ctx.db
      .prepare('INSERT INTO discord_logins (state, challenge, proof, created_at, terms, privacy, back, link_player, link_replaces) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)')
      .bind(state, challenge, proof, ctx.nowS, legal?.terms ?? null, legal?.privacy ?? null, back, linkFor, replaces),
  ]);
  const q = new URLSearchParams({
    client_id: cfg.clientId,
    response_type: 'code',
    redirect_uri: cfg.redirect,
    scope: cfg.rolesRead ? DISCORD_SCOPE_ROLES : DISCORD_SCOPE_WHO,
    state,
    code_challenge: await hashOf(proof, ctx.subtle),
    code_challenge_method: 'S256',
    // a change always shows Discord's page, where the player switches to the new account; a yes given before skips it
    prompt: replaces ? 'consent' : 'none',
  });
  return { status: 200, body: { state, url: `${DISCORD_AUTHORIZE}?${q}` } };
}

/**
 * Discord sent the player back: its word on them is kept against the state, and the browser is sent on to the way back
 * the start named with a one-time pass, so only that browser ever holds it.
 * @param {any} ctx @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {URL} url @param {any} outbound
 * @returns {Promise<{ status: number, location: string } | { status: number, page: any }>}
 */
async function callback(ctx, cfg, url, outbound) {
  const state = url.searchParams.get('state') ?? '';
  const open = STATE_RE.test(state)
    ? await ctx.db.prepare('SELECT proof, back FROM discord_logins WHERE state = ? AND outcome IS NULL AND created_at >= ?').bind(state, ctx.nowS - DISCORD_LOGIN_LIFE_S).first()
    : null;
  const ours = (/** @type {string} */ page) => open?.back === page && PAGE_RE.test(page);
  const way = typeof open?.back === 'string' && (BACK_RE.test(open.back) || ours(cfg.page) || ours(cfg.staffPage)) ? open.back : null;
  // a way back the config no longer names leaves nobody to collect it, so Discord's code is never spent
  if (!open || !way) return { status: 400, page: DISCORD_PAGES.ran };
  const pass = wordOf(ctx.rand, 24);
  // the return page reads the pass from the fragment, which no server sees; the app's loopback listener needs the query
  const said = new URLSearchParams({ state, pass });
  const location = BACK_RE.test(way) ? `${way}?${said}` : `${way}#${said}`;
  const settle = async (/** @type {string} */ outcome, /** @type {{ id: string, name: string, admin?: boolean, staff?: string, tester?: boolean, refresh?: string | null } | null} */ who = null) => {
    await ctx.db
      .prepare('UPDATE discord_logins SET outcome = ?, discord_id = ?, name = ?, checked_at = ?, admin = ?, staff = ?, tester = ?, refresh = ?, pass = ? WHERE state = ? AND outcome IS NULL')
      .bind(outcome, who?.id ?? null, who?.name ?? null, ctx.nowS, who?.admin ? 1 : 0, who?.staff ?? '', who?.tester ? 1 : 0, who ? await sealRefresh(ctx, cfg, who.id, who.refresh) : null,
        await hashOf(pass, ctx.subtle), state)
      .run();
    return { status: 303, location };
  };
  const code = url.searchParams.get('code');
  if (!code || url.searchParams.has('error')) return settle('discord-declined');
  const who = await discordWord(outbound, cfg, code, String(open.proof));
  return 'error' in who ? settle(who.error) : settle('ok', who);
}

/**
 * The page that began the sign-in collects it, proving itself by the word its challenge was made from and by the pass
 * the callback gave the browser Discord sent back. `pending` until Discord has answered; then one session, once: for
 * the account that Discord account stands behind, or a new one once the documents are ticked, at the start or here.
 * With none ticked it is `discord-terms`, the sign-in kept for them. A link links instead (linkFinish, changeFinish).
 * @param {any} ctx @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {any} body
 * @param {Set<string>} listed the names a new account never takes (listedHandles)
 */
async function finish(ctx, cfg, body, listed) {
  const { db, nowS } = ctx;
  const linkedTo = (/** @type {string} */ discordId) => db.prepare('SELECT player FROM discord_signins WHERE discord_id = ?').bind(discordId).first();
  const tickedHere = legalRefusal(body) ? null : { terms: body.terms, privacy: body.privacy };
  const ticked = (/** @type {any} */ row) => (row.terms && row.privacy ? { terms: row.terms, privacy: row.privacy } : tickedHere);
  const taken = await take(ctx, cfg, body, false, async (row) => {
    if (row.link_player || ticked(row) || (await linkedTo(row.discord_id))) return null;
    // documents sent but refused (an old version) are said so; none sent are asked for
    return { status: 403, body: { error: body?.terms || body?.privacy ? String(legalRefusal(body)?.error ?? 'discord-terms') : 'discord-terms' } };
  });
  if (!('row' in taken)) return taken;
  const { row } = taken;
  if (row.link_player) return row.link_replaces ? changeFinish(ctx, row) : linkFinish(ctx, row);
  const gone = { status: 404, body: { error: 'discord-state' } };
  const label = typeof body.label === 'string' ? body.label : null;
  const linked = () => linkedTo(row.discord_id);
  // Discord's word on the admins', the staff positions' and the testers' roles, as of this sign-in: a role taken away is
  // gone at the next one
  const adminSaid = (/** @type {string} */ id) => roleWordStatement(db, row, id).run();
  let link = await linked();
  if (!link) {
    const legal = ticked(row);
    if (!legal) return { status: 403, body: { error: 'discord-terms' } };
    const made = await createGuest(ctx, { deviceLabel: label, legal, viaDiscord: true });
    try {
      await db.prepare('INSERT INTO discord_signins (player, discord_id, name, checked_at, refresh) VALUES (?, ?, ?, ?, ?)').bind(made.id, row.discord_id, row.name, row.checked_at, row.refresh ?? null).run();
    } catch (e) {
      if (!/UNIQUE|constraint/i.test(String(/** @type {any} */ (e)?.message ?? e))) throw e;
      // the same person finished on another device first: that account is theirs, and this one is nobody's
      await db.prepare('DELETE FROM players WHERE id = ?').bind(made.id).run();
      link = await linked();
    }
    if (!link) {
      await nameAccount(ctx, made.id, String(row.name ?? ''), listed);
      await adminSaid(made.id);
      const player = await db.prepare('SELECT * FROM players WHERE id = ?').bind(made.id).first();
      return { status: 200, body: { id: made.id, name: displayName(player), kind: accountKind(player), sessionId: made.sessionId, secret: made.secret } };
    }
  }
  const player = await db.prepare('SELECT * FROM players WHERE id = ?').bind(link.player).first();
  if (!player) return gone;
  if (isBanned(player, nowS)) return { status: 403, body: bannedAnswer(player) };
  await wordAnew(db, row, player.id);
  const session = await openSession(ctx, player.id, label, { discord: true });
  return { status: 200, body: { id: player.id, name: displayName(player), kind: accountKind(player), ...session } };
}

/** The path a signed-in player begins linking a Discord account from, so Discord signs them in next time. */
export const DISCORD_LINK_START_PATH = '/v1/account/discord/link';
/** The path a signed-in player unlinks the account's Discord account from (unlinkDiscord). */
export const DISCORD_UNLINK_PATH = '/v1/account/discord/unlink';

/**
 * Whether an account may unlink its Discord account: Discord is not the only way in, and the account has a password
 * to sign in with once Discord no longer opens it.
 * @param {{ only: boolean }} cfg @param {{ password?: unknown }} player
 */
const mayUnlink = (cfg, player) => !cfg.only && !!player.password;

/**
 * The account card's Discord row (/v1/account's `discord`): `{ only, linked, name, canUnlink }` where Discord signs
 * players in, else null. `only` says Discord is the one way in, `linked` whether a Discord account signs in to this
 * one, `name` that Discord account's name as its last sign-in gave it, or null, and `canUnlink` whether Unlink is
 * offered for it.
 * @param {any} ctx @param {any} env @param {{ id: string, password?: unknown }} player
 */
export async function discordCardOf(ctx, env, player) {
  const cfg = discordLoginOf(env);
  if (!cfg?.ready) return null;
  const link = await ctx.db.prepare('SELECT name FROM discord_signins WHERE player = ?').bind(player.id).first();
  return {
    only: cfg.only,
    linked: !!link,
    name: link ? String(link.name ?? '') : null,
    canUnlink: !!link && mayUnlink(cfg, player),
  };
}

/**
 * The account's Discord account unlinked, so a player who linked the wrong one can link another. Discord signs this
 * account in no more, the role word that Discord account gave is taken back, and every other session a Discord
 * sign-in opened is signed out. The session that asked stays, with no Discord power. Refused `discord-sole-way` where
 * Discord is the account's only way in. Answers `{ status, body }`: `{ discord }`, the card's row after it.
 * @param {any} ctx @param {any} env @param {{ id: string, password?: unknown }} player the account signed in now
 * @param {{ id: string }} session the session that asked
 */
export async function unlinkDiscord(ctx, env, player, session) {
  const cfg = discordLoginOf(env);
  if (!cfg) return { status: 404, body: { error: 'not-found' } };
  if (!mayUnlink(cfg, player)) return { status: 409, body: { error: 'discord-sole-way' } };
  const { db } = ctx;
  await db.batch([
    db.prepare('DELETE FROM discord_signins WHERE player = ?').bind(player.id),
    db.prepare("UPDATE players SET discord_admin = 0, discord_staff = '', discord_tester = 0 WHERE id = ?").bind(player.id),
    db.prepare('DELETE FROM sessions WHERE player_id = ? AND via_discord = 1 AND id != ?').bind(player.id, session.id),
    db.prepare('UPDATE sessions SET via_discord = 0 WHERE id = ?').bind(session.id),
  ]);
  await forgetLiveTie(db, player.id);
  return { status: 200, body: { discord: await discordCardOf(ctx, env, player) } };
}

/**
 * The account's tie in main's `discord_links` let go, so the next Discord account it links is not refused
 * `claim-taken` (tiedOnLive). A database without that shape of the table holds no such tie.
 * @param {any} db @param {string} playerId
 */
async function forgetLiveTie(db, playerId) {
  try {
    await db.prepare('DELETE FROM discord_links WHERE player_id = ?').bind(playerId).run();
  } catch {
    // that table's other shape has no `player_id` column, and no tie from live to let go
  }
}

/**
 * A link's or a change's start, read as a sign-in's start is: `{ cfg, challenge, back }`, or `{ refused }`, the
 * `{ status, body }` to answer where Discord signs nobody in, the body is wrong, or the address asks too often.
 * @param {any} ctx @param {any} env @param {any} body `{ challenge, back }` @param {string} ip
 */
async function linkAsked(ctx, env, body, ip) {
  const cfg = discordLoginOf(env);
  if (!cfg) return { refused: { status: 404, body: { error: 'not-found' } } };
  if (!cfg.ready) return { refused: { status: 503, body: { error: 'server' } } };
  const challenge = String(body?.challenge ?? '');
  const back = backOf(cfg, body);
  if (!CHALLENGE_RE.test(challenge) || !back) return { refused: { status: 400, body: { error: 'body' } } };
  if (await overRate(ctx, `ip:${ip}`, 60)) return { refused: { status: 429, body: { error: 'rate' } } };
  return { cfg, challenge, back };
}

/**
 * The Discord account an account signs in with, by its Discord id, or null.
 * @param {any} db @param {string} playerId
 */
const linkedDiscordOf = async (db, playerId) =>
  (await db.prepare('SELECT discord_id FROM discord_signins WHERE player = ?').bind(playerId).first())?.discord_id ?? null;

/**
 * A Discord account linked to the account signed in now, begun: a sign-in's start, its state naming the account it
 * links. Discord's answer is collected as a sign-in's is (finish), and links instead of opening a session. Answers
 * `{ status, body }`: `{ state, url }`, or `discord-linked` where this account has a Discord account already.
 * @param {any} ctx @param {any} env @param {{ id: string }} player the account signed in now
 * @param {any} body `{ challenge, back }` as a sign-in's start takes them @param {string} ip
 */
export async function linkDiscordStart(ctx, env, player, body, ip) {
  const asked = await linkAsked(ctx, env, body, ip);
  if ('refused' in asked) return asked.refused;
  if (await linkedDiscordOf(ctx.db, player.id)) return { status: 409, body: { error: 'discord-linked' } };
  return begin(ctx, asked.cfg, asked.challenge, asked.back, null, player.id);
}

/** The path a signed-in player changes the account's Discord account from (changeDiscordStart). */
export const DISCORD_CHANGE_START_PATH = '/v1/account/discord/change';
/** How recent a Discord sign-in must be for its session to begin a change, s. A change moves the account's way in, so
 *  the Discord account linked now proves itself just before; the card's refusal names this time in minutes. */
export const DISCORD_CHANGE_FRESH_S = 15 * 60;

/**
 * Whether a session may change the account's Discord account: a Discord sign-in opened it, within
 * DISCORD_CHANGE_FRESH_S. A password, a recovery code or an older session proves nothing about the Discord account.
 * @param {{ via_discord?: unknown, created_at?: unknown }} session @param {number} nowS
 */
const signedInFresh = (session, nowS) =>
  openedByDiscord(session) && nowS - Number(session.created_at) <= DISCORD_CHANGE_FRESH_S;

/**
 * A change of the account's Discord account, begun: a link's start whose state also names the Discord account it
 * replaces. Discord is asked to show its page whatever was said before, so the player can switch to the new account
 * there. Refused `discord-change-fresh` unless the session is a fresh Discord sign-in (signedInFresh). An account with
 * no Discord account has nothing to replace: its change is a link. Answers `{ status, body }`: `{ state, url }`.
 * @param {any} ctx @param {any} env @param {{ id: string }} player the account signed in now @param {string} ip
 * @param {{ via_discord?: unknown, created_at?: unknown }} session the session that asked @param {any} body
 */
export async function changeDiscordStart(ctx, env, player, session, body, ip) {
  const asked = await linkAsked(ctx, env, body, ip);
  if ('refused' in asked) return asked.refused;
  const replaced = await linkedDiscordOf(ctx.db, player.id);
  if (replaced && !signedInFresh(session, ctx.nowS)) return { status: 403, body: { error: 'discord-change-fresh' } };
  return begin(ctx, asked.cfg, asked.challenge, asked.back, null, player.id, replaced);
}

/**
 * The account a link's or a change's answer is for: `{ player }`, or `{ refused }` where it is gone or banned.
 * @param {any} ctx @param {any} row the taken sign-in
 */
async function linkingAccount(ctx, row) {
  const player = await ctx.db.prepare('SELECT * FROM players WHERE id = ?').bind(row.link_player).first();
  if (!player) return { refused: { status: 404, body: { error: 'discord-state' } } };
  if (isBanned(player, ctx.nowS)) return { refused: { status: 403, body: bannedAnswer(player) } };
  return { player };
}

/**
 * A change's Discord answer, taken: that Discord account replaces the one the change began with, so it signs in to
 * this account from then on and the other no more. The role word is the new account's. Refused `discord-change-same`
 * where Discord answered with the account linked already, `discord-taken` where it signs in to another account, and
 * `discord-state` where the link moved meanwhile. Answers `{ linked: true, name }`, as a link does.
 * @param {any} ctx @param {any} row the taken sign-in
 */
async function changeFinish(ctx, row) {
  const { db } = ctx;
  const linking = await linkingAccount(ctx, row);
  if ('refused' in linking) return linking.refused;
  const { player } = linking;
  if (row.discord_id === row.link_replaces) return { status: 409, body: { error: 'discord-change-same' } };
  let moved = null;
  try {
    moved = await db
      .prepare('UPDATE discord_signins SET discord_id = ?, name = ?, checked_at = ?, refresh = ?, renewing_at = NULL, renew_after = NULL WHERE player = ? AND discord_id = ?')
      .bind(row.discord_id, row.name, row.checked_at, row.refresh ?? null, player.id, row.link_replaces)
      .run();
  } catch (e) {
    if (!/UNIQUE|constraint/i.test(String(/** @type {any} */ (e)?.message ?? e))) throw e;
    // the Discord account that answered signs in to another account
    return { status: 409, body: { error: 'discord-taken' } };
  }
  // the link is no longer the one the change began with: unlinked, or changed by another change first
  if (!moved?.meta?.changes) return { status: 404, body: { error: 'discord-state' } };
  await roleWordStatement(db, row, player.id).run();
  await forgetLiveTie(db, player.id);
  return { status: 200, body: { linked: true, name: String(row.name ?? '') } };
}

/**
 * A link's Discord answer, taken: from now on that Discord account signs in to the account that began the link.
 * Refused where it signs in to another account (`discord-taken`), where this account has a Discord account now
 * (`discord-linked`), or where live tied this account to another Discord account (`claim-taken`). Answers
 * `{ linked: true, name }`, Discord's name, and opens no session: the account that asked is signed in already.
 * @param {any} ctx @param {any} row the taken sign-in
 */
async function linkFinish(ctx, row) {
  const { db } = ctx;
  const linking = await linkingAccount(ctx, row);
  if ('refused' in linking) return linking.refused;
  const { player } = linking;
  const linked = { status: 200, body: { linked: true, name: String(row.name ?? '') } };
  const holderOf = async () => (await db.prepare('SELECT player FROM discord_signins WHERE discord_id = ?').bind(row.discord_id).first())?.player ?? null;
  const holder = await holderOf();
  if (holder === player.id) {
    await wordAnew(db, row, player.id);
    return linked;
  }
  if (holder) return { status: 409, body: { error: 'discord-taken' } };
  if (await tiedOnLive(db, player.id, row.discord_id)) return { status: 409, body: { error: 'claim-taken' } };
  try {
    await db.prepare('INSERT INTO discord_signins (player, discord_id, name, checked_at, refresh) VALUES (?, ?, ?, ?, ?)').bind(player.id, row.discord_id, row.name, row.checked_at, row.refresh ?? null).run();
  } catch (e) {
    if (!/UNIQUE|constraint/i.test(String(/** @type {any} */ (e)?.message ?? e))) throw e;
    // another request linked meanwhile: the Discord account to someone else, or this account to another Discord account
    const holderNow = await holderOf();
    if (holderNow === player.id) return linked;
    return { status: 409, body: { error: holderNow === null ? 'discord-linked' : 'discord-taken' } };
  }
  await roleWordStatement(db, row, player.id).run();
  return linked;
}

/**
 * A sign-in is Discord's word anew: the name, the role and the token it gave replace any kept, and a renewal under way
 * or held off is let go. @param {any} db @param {any} row @param {string} playerId
 */
async function wordAnew(db, row, playerId) {
  await db.batch([
    db.prepare('UPDATE discord_signins SET name = ?, checked_at = ?, refresh = ?, renewing_at = NULL, renew_after = NULL WHERE player = ?').bind(row.name, row.checked_at, row.refresh ?? null, playerId),
    roleWordStatement(db, row, playerId),
  ]);
}

/**
 * Discord's word on the roles kept on the account: the admins' (`discord_admin`), the staff positions' (`discord_staff`,
 * staffAccess.js) and the testers' (`discord_tester`, titles.js discordTester). `word` is a sign-in's row or a renewal's
 * answer. @param {any} db @param {{ admin?: unknown, staff?: unknown, tester?: unknown }} word @param {string} playerId
 */
const roleWordStatement = (db, word, playerId) =>
  db
    .prepare('UPDATE players SET discord_admin = ?, discord_staff = ?, discord_tester = ? WHERE id = ?')
    .bind(word.admin ? 1 : 0, typeof word.staff === 'string' ? word.staff : '', word.tester ? 1 : 0, playerId);

/**
 * A finished sign-in taken, once, by the page that began it: `{ row }`, or the answer that refuses it. The page proves
 * itself by the word its challenge was made from, and by the pass the callback gave the browser Discord sent back.
 * `staff` takes only a sign-in the staff page began, and the game's finish never takes one. A wrong pass spends nothing,
 * nor does an answer `hold` gives for Discord's yes. @param {(row: any) => Promise<{ status: number, body: any } | null>} [hold]
 * @param {any} ctx @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {any} body @param {boolean} staff
 * @returns {Promise<{ row: any } | { status: number, body: any }>}
 */
async function take(ctx, cfg, body, staff, hold = async () => null) {
  const { db, nowS } = ctx;
  const state = String(body?.state ?? '');
  const verifier = String(body?.verifier ?? '');
  const pass = body?.pass == null ? '' : String(body.pass);
  if (!STATE_RE.test(state) || !VERIFIER_RE.test(verifier) || (pass && !PASS_RE.test(pass))) return { status: 400, body: { error: 'body' } };
  const gone = { status: 404, body: { error: 'discord-state' } };
  const row = await db.prepare('SELECT * FROM discord_logins WHERE state = ?').bind(state).first();
  if (!row || row.created_at < nowS - DISCORD_LOGIN_LIFE_S || row.challenge !== (await hashOf(verifier, ctx.subtle))) return gone;
  if ((row.back === cfg.staffPage && !!cfg.staffPage) !== staff) return gone;
  if (row.outcome == null) return { status: 200, body: { pending: true } };
  if (!row.pass || !pass || row.pass !== (await hashOf(pass, ctx.subtle))) return gone;
  const held = row.outcome === 'ok' ? await hold(row) : null;
  if (held) return held;
  const took = await db.prepare('DELETE FROM discord_logins WHERE state = ? AND outcome IS NOT NULL').bind(state).run();
  if (!took?.meta?.changes) return gone;
  if (row.outcome !== 'ok') return { status: 403, body: { error: String(row.outcome) } };
  return { row };
}

/** The staff site's own sign-in through Discord: its start and its finish (staff.js answers them before any session). */
export const STAFF_DISCORD_START_PATH = '/v1/staff/discord/start';
export const STAFF_DISCORD_FINISH_PATH = '/v1/staff/discord/finish';

/**
 * The staff site's Discord sign-in, where the server's roles are read and the config names the staff page. Start answers
 * `{ state, url }`, the browser going back to the staff page with the pass; finish answers `{ player }`, the account
 * that Discord account stands behind with Discord's word on its role read anew, for staff.js to open a staff session
 * for an Admin alone. No account is made here, and a sign-in the game began is never taken. Else `{ error }`.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {string} ip
 */
export async function staffDiscordSignIn(ctx, env, path, body, ip) {
  const cfg = discordLoginOf(env);
  // never the game's return page, so where a sign-in comes back says which side began it; and never without the roles,
  // the one place a staff power comes from
  if (!cfg?.ready || !cfg.rolesRead || !PAGE_RE.test(cfg.staffPage) || cfg.staffPage === cfg.page) return { error: 'not-found' };
  if (path === STAFF_DISCORD_START_PATH) {
    const challenge = String(body?.challenge ?? '');
    if (!CHALLENGE_RE.test(challenge)) return { error: 'body' };
    if (await overRate(ctx, `ip:${ip}`, 60)) return { error: 'rate' };
    return (await begin(ctx, cfg, challenge, cfg.staffPage, null)).body;
  }
  const taken = await take(ctx, cfg, body, true);
  if (!('row' in taken)) return taken.body?.pending ? { pending: true } : { error: String(taken.body?.error ?? 'discord-state') };
  const link = await ctx.db.prepare('SELECT player FROM discord_signins WHERE discord_id = ?').bind(taken.row.discord_id).first();
  if (!link) return { error: 'staff-login' };
  await wordAnew(ctx.db, taken.row, link.player);
  const player = await (ctx.primary ?? ctx.db).prepare('SELECT * FROM players WHERE id = ?').bind(link.player).first();
  return player ? { player } : { error: 'staff-login' };
}

/**
 * The sign-in's three doors. Answers `{ status, body }` for the page's two calls, `{ status, location }` where the
 * callback sends the browser on to the return page, and `{ status, html }` for a page a player reads. `readBody` reads a JSON body; `outbound` reaches Discord.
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
    const back = await callback(ctx, cfg, url, outbound);
    return 'location' in back ? back : page(back);
  }
  if (method !== 'POST') return { status: 405, body: { error: 'method' } };
  if (!cfg.ready) return { status: 503, body: { error: 'server' } };
  const body = await readBody();
  if (!body) return { status: 400, body: { error: 'body' } };
  if (path === DISCORD_FINISH_PATH) return finish(ctx, cfg, body, listedHandles(env));
  if (await overRate(ctx, `ip:${ip}`, 60)) return { status: 429, body: { error: 'rate' } };
  return start(ctx, cfg, body);
}

/** The path a player signed in through Discord brings an account of their own to, by its name and password. */
export const DISCORD_CLAIM_PATH = '/v1/account/claim';
/** Claims one Discord account may try in an hour. A player claims their own account once; one password tried across
 *  many names is stopped here, where each name's own limit does not see it. */
export const DISCORD_CLAIM_TRIES = 10;
export const DISCORD_CLAIM_WINDOW_S = 3600;

/**
 * Where Discord is the only way in, an account made through Discord, with no password, links one that has one, such as
 * one copied from live: the Discord sign-in moves onto it for good, both are signed out everywhere, and the one left has
 * no way in. An account with a password is linked already (`claim-linked`). The password spends sign-in's allowance.
 * `claim-taken` where another Discord account is tied to it, here or on live. Answers `{ status, body }`, a session.
 * @param {{ db: any, subtle: SubtleCrypto, rand: any, nowS: number }} ctx @param {any} env @param {{ id: string }} player the account signed in now
 * @param {any} body `{ handle, password, label }` @param {{ via_discord?: unknown } | null} [claimingSession] the session the claim came with
 */
export async function claimAccount(ctx, env, player, body, claimingSession = null) {
  if (!discordLoginOf(env)?.only) return { status: 404, body: { error: 'not-found' } };
  const { db, subtle, nowS } = ctx;
  const lc = String(body?.handle ?? '').toLowerCase();
  if (!lc || typeof body?.password !== 'string') return { status: 400, body: { error: 'body' } };
  if (await overRate(ctx, `login:${lc}`)) return { status: 429, body: { error: 'rate' } };
  const mine = await db.prepare('SELECT discord_id FROM discord_signins WHERE player = ?').bind(player.id).first();
  if (!mine) return { status: 403, body: { error: 'discord-only' } };
  if (await overRate(ctx, `claim:${mine.discord_id}`, DISCORD_CLAIM_TRIES, DISCORD_CLAIM_WINDOW_S)) return { status: 429, body: { error: 'rate' } };
  if (/** @type {any} */ (player).password) return { status: 409, body: { error: 'claim-linked' } };
  const target = await db.prepare('SELECT * FROM players WHERE handle_lc = ?').bind(lc).first();
  // the derivation runs for a name nobody holds too, so the clock does not tell which names exist
  const ok = await verifyPassword(body.password, target?.password ?? null, { subtle });
  if (!target || !ok) return { status: 401, body: { error: 'bad-login' } };
  await clearRate(ctx, `login:${lc}`);
  if (isBanned(target, nowS)) return { status: 403, body: bannedAnswer(target) };
  // asked only once the password is right, so a refusal tells a stranger nothing
  if (await tiedOnLive(db, target.id, mine.discord_id)) return { status: 409, body: { error: 'claim-taken' } };
  if (target.id !== player.id) {
    let moved = null;
    try {
      moved = await db.prepare('UPDATE discord_signins SET player = ? WHERE player = ? AND NOT EXISTS (SELECT 1 FROM discord_signins WHERE player = ?)').bind(target.id, player.id, target.id).run();
    } catch (e) {
      if (!/UNIQUE|constraint/i.test(String(/** @type {any} */ (e)?.message ?? e))) throw e;
    }
    if (!moved?.meta?.changes) return { status: 409, body: { error: 'claim-taken' } };
    await db.batch([
      db.prepare('UPDATE players SET (discord_admin, discord_staff, discord_tester) = (SELECT discord_admin, discord_staff, discord_tester FROM players WHERE id = ?) WHERE id = ?').bind(player.id, target.id),
      db.prepare('DELETE FROM sessions WHERE player_id IN (?, ?)').bind(player.id, target.id),
    ]);
  }
  // a Discord session only where the claim came in one: the password proves no Discord account (sessionPowers.js)
  const session = await openSession(ctx, target.id, typeof body.label === 'string' ? body.label : null, openedByDiscord(claimingSession) ? { discord: true } : null);
  return { status: 200, body: { id: target.id, name: displayName(target), kind: accountKind(target), ...session } };
}

/**
 * Whether live tied this account to a Discord account other than `discordId`: main's `discord_links`, copied with
 * live's data. That account is the other Discord account's alone. A database without that shape of the table has no
 * tie from live.
 * @param {any} db @param {string} playerId @param {string} discordId
 */
async function tiedOnLive(db, playerId, discordId) {
  try {
    const tie = await db.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').bind(playerId).first();
    return !!tie && tie.discord_id !== discordId;
  } catch {
    return false;
  }
}

/**
 * The settings Discord's word on an account is held to: a day (`cfg.freshS`), or STAFF_DISCORD_FRESH_S for an account
 * with a staff power, Discord's admin word or a staff position's role. `staff_mod` is none where Discord signs players in.
 * @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {{ discord_admin?: unknown, discord_staff?: unknown }} link
 */
function wordHeldFor(cfg, link) {
  const holdsStaffPower = link.discord_admin === 1 || String(link.discord_staff ?? '') !== '';
  return holdsStaffPower ? { ...cfg, freshS: Math.min(cfg.freshS, STAFF_DISCORD_FRESH_S) } : cfg;
}

/**
 * Whether an account may act where Discord is the only way in (`cfg.only`): null, `discord-only` (no Discord account
 * behind it) or `discord-again` (its word too old and not renewed: no token, the role gone, Discord silent). Too old
 * is a day, or STAFF_DISCORD_FRESH_S for a staff power (wordHeldFor). A word renewed here is written onto `account`,
 * the row the request acts as, so it acts on Discord's answer and never on the roles held before it asked.
 * @param {{ db: any, primary?: any, nowS: number, subtle: SubtleCrypto, rand: any }} ctx @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg
 * @param {{ id: string, discord_admin?: number, discord_staff?: string }} account @param {(url: string, init?: any) => Promise<any>} [outbound]
 */
export async function discordGate(ctx, cfg, account, outbound = (u, init) => globalThis.fetch(u, init)) {
  const { db, nowS } = ctx;
  const playerId = account.id;
  const link = await db
    .prepare('SELECT link.checked_at, player.discord_admin, player.discord_staff FROM discord_signins AS link LEFT JOIN players AS player ON player.id = link.player WHERE link.player = ?')
    .bind(playerId)
    .first();
  if (!link) return { error: 'discord-only' };
  const word = wordHeldFor(cfg, link);
  if (link.checked_at + word.freshS >= nowS) return null;
  if (!(await discordRenew(ctx, word, playerId, outbound))) return { error: 'discord-again' };
  const renewed = await (ctx.primary ?? db).prepare('SELECT discord_admin, discord_staff FROM players WHERE id = ?').bind(playerId).first();
  account.discord_admin = renewed?.discord_admin ?? 0;
  account.discord_staff = renewed?.discord_staff ?? '';
  return null;
}

/**
 * Beside the password (not `cfg.only`), Discord's word opens no door, and only gives the powers its roles hold. A word
 * too old is renewed as discordGate renews it. Not renewed (no token, Discord's no, Discord silent), the account still
 * acts, its admin, staff and tester word taken back until a sign-in or renewal says it again; `player` is told too.
 * @param {{ db: any, primary?: any, nowS: number, subtle: SubtleCrypto, rand: any }} ctx
 * @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {any} player the account signed in now
 * @param {(url: string, init?: any) => Promise<any>} [outbound]
 */
export async function discordWordKept(ctx, cfg, player, outbound = (u, init) => globalThis.fetch(u, init)) {
  const { db, nowS } = ctx;
  const link = await db
    .prepare('SELECT link.checked_at, player.discord_admin, player.discord_staff, player.discord_tester FROM discord_signins AS link JOIN players AS player ON player.id = link.player WHERE link.player = ?')
    .bind(player.id)
    .first();
  if (!link) return;
  const word = wordHeldFor(cfg, link);
  if (link.checked_at + word.freshS >= nowS) return;
  const writer = ctx.primary ?? db;
  if (await discordRenew(ctx, word, player.id, outbound)) {
    const renewed = await writer.prepare('SELECT discord_admin, discord_staff, discord_tester FROM players WHERE id = ?').bind(player.id).first();
    Object.assign(player, { discord_admin: renewed?.discord_admin ?? 0, discord_staff: renewed?.discord_staff ?? '', discord_tester: renewed?.discord_tester ?? 0 });
    return;
  }
  const heldWord = link.discord_admin === 1 || !!link.discord_staff || link.discord_tester === 1;
  // only while the link is still stale, so a sign-in that landed meanwhile keeps the word it wrote
  if (heldWord) {
    await writer
      .prepare("UPDATE players SET discord_admin = 0, discord_staff = '', discord_tester = 0 WHERE id = ?1 AND EXISTS (SELECT 1 FROM discord_signins WHERE player = ?1 AND checked_at + ?2 < ?3)")
      .bind(player.id, word.freshS, nowS)
      .run();
  }
  Object.assign(player, { discord_admin: 0, discord_staff: '', discord_tester: 0 });
}

/**
 * Discord's word on a stale link asked again with the kept refresh token: true where the player still gets in (the
 * link fresh again, its name and admin word written as a sign-in writes them). One request at a time
 * spends the token, which Discord replaces at each use; another waits for the outcome. A role, member or token gone
 * lets the token and the admin word go; Discord not answering keeps the token and holds the next try off a minute.
 * @param {{ db: any, primary?: any, nowS: number, subtle: SubtleCrypto, rand: any }} ctx
 * @param {NonNullable<ReturnType<typeof discordLoginOf>>} cfg @param {string} playerId @param {(url: string, init?: any) => Promise<any>} outbound
 */
export async function discordRenew(ctx, cfg, playerId, outbound) {
  const { nowS } = ctx;
  const db = ctx.primary ?? ctx.db;   // a replica may not have the renewal another request just wrote
  const read = () => db.prepare('SELECT discord_id, checked_at, refresh, renewing_at, renew_after FROM discord_signins WHERE player = ?').bind(playerId).first();
  const row = await read();
  if (!row) return false;
  if (row.checked_at + cfg.freshS >= nowS) return true;
  if (!row.refresh || !cfg.keepKey || (row.renew_after ?? 0) > nowS) return false;
  const took = await db
    .prepare('UPDATE discord_signins SET renewing_at = ? WHERE player = ? AND refresh = ? AND (renewing_at IS NULL OR renewing_at < ?)')
    .bind(nowS, playerId, row.refresh, nowS - DISCORD_RENEW_HOLD_S)
    .run();
  if (!took?.meta?.changes) return renewedMeanwhile(read, cfg, nowS);
  // the claim's own write: a sign-in that landed meanwhile let the claim go, and its fresher word stands
  const settleStatement = (/** @type {string} */ set, /** @type {any[]} */ args) =>
    db.prepare(`UPDATE discord_signins SET ${set}, renewing_at = NULL WHERE player = ? AND renewing_at = ?`).bind(...args, playerId, nowS);
  const settle = (/** @type {string} */ set, /** @type {any[]} */ args) => settleStatement(set, args).run();
  const kept = await openWith(cfg.keepKey, KEEP_SALT, KEEP_KIND, row.refresh, ctx);
  if (!kept || kept.p !== String(row.discord_id) || typeof kept.r !== 'string') {
    await settle('refresh = NULL', []);
    return false;
  }
  const word = await discordRenewWord(outbound, cfg, kept.r);
  if ('error' in word || word.id !== String(row.discord_id)) {
    const down = 'error' in word && word.error === 'discord-down';
    const same = down && word.refresh === kept.r;
    const sealed = same ? row.refresh : down ? await sealRefresh(ctx, cfg, String(row.discord_id), word.refresh) : null;
    const letGo = settleStatement('refresh = ?, renew_after = ?', [sealed, down ? nowS + DISCORD_RENEW_RETRY_S : null]);
    if (down) {
      await letGo.run();
      return false;
    }
    // Discord's no takes its admin, staff and tester word back with the token, so no stored word outlives the role it
    // stood for. It is asked first, while this renewal still holds the link: a sign-in that landed meanwhile keeps its word
    const adminWordTakenBack = db
      .prepare("UPDATE players SET discord_admin = 0, discord_staff = '', discord_tester = 0 WHERE id = ?1 AND EXISTS (SELECT 1 FROM discord_signins WHERE player = ?1 AND renewing_at = ?2)")
      .bind(playerId, nowS);
    await db.batch([adminWordTakenBack, letGo]);
    return false;
  }
  const sealed = await sealRefresh(ctx, cfg, word.id, word.refresh);
  const wrote = await settle('name = ?, checked_at = ?, refresh = ?, renew_after = NULL', [word.name, nowS, sealed]);
  if (!wrote?.meta?.changes) return renewedMeanwhile(read, cfg, nowS);
  // Discord's word on the admins', the staff positions' and the testers' roles, as of this renewal, as a sign-in writes it
  await roleWordStatement(db, word, playerId).run();
  return true;
}

/** Whether a renewal another request holds made the link fresh, looked for until it lets the link go or its hold ends. */
async function renewedMeanwhile(/** @type {() => Promise<any>} */ read, /** @type {NonNullable<ReturnType<typeof discordLoginOf>>} */ cfg, /** @type {number} */ nowS) {
  const until = Date.now() + DISCORD_RENEW_HOLD_S * 1000;
  for (;;) {
    const row = await read();
    if (!row) return false;
    if (row.checked_at + cfg.freshS >= nowS) return true;
    if (row.renewing_at == null || row.renewing_at < nowS - DISCORD_RENEW_HOLD_S || Date.now() >= until) return false;
    await new Promise((done) => setTimeout(done, DISCORD_RENEW_POLL_MS));
  }
}
