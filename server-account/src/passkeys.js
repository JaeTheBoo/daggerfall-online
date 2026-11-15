// @ts-check
// Passkeys: a WebAuthn credential an account signs in with instead of a password. An account adds one from a signed-in
// session; signing in names no account first, because the credential says whose it is. A passkey belongs to one site,
// so the service takes none until it is told the site's name (`PASSKEY_RP_ID`) and the origins it is served from
// (`PASSKEY_ORIGINS`, comma-separated).
import { openSession, displayName, accountKind, overRate } from './accounts.js';
import { passwordRefused } from './passwordProof.js';
import { isBanned } from './sanctions.js';
import { toBase64Url, fromBase64Url } from './siteKeys.js';
import { switchWarning } from './siteSwitches.js';
import { PASSKEY_ALGS, FLAG_PRESENT, FLAG_VERIFIED, readAuthData, attestedAuthData, readClientData, coseToJwk, verifyAssertion } from './webauthn.js';

/** The most passkeys one account holds. */
export const PASSKEY_MAX = 10;
/** How long a ceremony's challenge is good for, seconds. */
export const PASSKEY_TTL_S = 300;
/** A passkey label's most characters. */
export const PASSKEY_LABEL_MAX = 64;
/** The name an authenticator shows for the site. */
export const PASSKEY_RP_NAME = 'DFO Online';
/** The times one account may begin adding a passkey in a window. */
export const PASSKEY_ADDS_MAX = 20;
export const PASSKEY_ADDS_WINDOW_S = 600;
/** Challenges that lapsed, forgotten each time a new one is made, so the table holds little but the ones still good. */
export const PASSKEY_SWEEP_A_START = 5;
// A passkey is the only thing a sign-in with it asks for, so the authenticator must have checked who holds it (a
// PIN, a fingerprint, a face) as well as that somebody is there.
const CHECKED = FLAG_PRESENT | FLAG_VERIFIED;

/** A site's name as a browser checks it: a bare host, with no scheme, port or path. */
export const PASSKEY_HOST_RE = /^[a-z0-9]([a-z0-9-]*[a-z0-9])?(\.[a-z0-9]([a-z0-9-]*[a-z0-9])?)*$/;
/**
 * An origin as a browser says its own: https, a host, perhaps a port, and nothing after. `http://localhost` is the one
 * plain origin a browser lets a passkey be used on, for a site run on the machine it is being built on.
 */
export const PASSKEY_ORIGIN_RE = /^(https:\/\/[a-z0-9]([a-z0-9.-]*[a-z0-9])?|http:\/\/localhost)(:\d{1,5})?$/;

/**
 * The site passkeys belong to: `{ id, origins }`, or null where the service is told none. A name or an origin that
 * no browser would ever say (a scheme in the name, a path or a closing slash on an origin) makes every ceremony
 * fail, so one such entry reads as no site at all, and is said.
 * @param {any} env
 */
export function passkeySite(env) {
  const id = String(env?.PASSKEY_RP_ID ?? '').trim().toLowerCase();
  const origins = String(env?.PASSKEY_ORIGINS ?? '')
    .split(',')
    .map((origin) => origin.trim().toLowerCase())
    .filter(Boolean);
  if (!id && !origins.length) return null;
  if (!id || !origins.length) {
    switchWarning(id ? 'PASSKEY_ORIGINS' : 'PASSKEY_RP_ID', 'passkeys need both PASSKEY_RP_ID and PASSKEY_ORIGINS');
    return null;
  }
  if (!PASSKEY_HOST_RE.test(id)) {
    switchWarning('PASSKEY_RP_ID', 'it is the site\'s host alone, such as example.com, with no scheme, port or path');
    return null;
  }
  if (!origins.every((origin) => PASSKEY_ORIGIN_RE.test(origin))) {
    switchWarning('PASSKEY_ORIGINS', 'each entry is https://host or https://host:port (or http://localhost), with no path and no closing slash');
    return null;
  }
  return { id, origins };
}

const utf8 = (/** @type {string} */ text) => new TextEncoder().encode(text);
const sha256 = async (/** @type {SubtleCrypto} */ subtle, /** @type {Uint8Array} */ bytes) => new Uint8Array(await subtle.digest('SHA-256', bytes));
const sameBytes = (/** @type {Uint8Array} */ a, /** @type {Uint8Array} */ b) => a.length === b.length && a.every((byte, i) => byte === b[i]);
const labelOf = (/** @type {unknown} */ label) => (typeof label === 'string' && label.trim() ? label.trim().slice(0, PASSKEY_LABEL_MAX) : null);

/** A new challenge for one ceremony, kept as its hash. @param {any} ctx @param {'add'|'login'} kind @param {string|null} playerId */
async function mintChallenge(ctx, kind, playerId) {
  const challenge = ctx.rand(new Uint8Array(32));
  const id = toBase64Url(await sha256(ctx.subtle, challenge));
  await ctx.db.prepare('INSERT INTO passkey_challenges (id, kind, player_id, expires_at) VALUES (?, ?, ?, ?)').bind(id, kind, playerId, ctx.nowS + PASSKEY_TTL_S).run();
  await sweepPasskeyChallenges(ctx.db, ctx.nowS, PASSKEY_SWEEP_A_START);
  return toBase64Url(challenge);
}

/**
 * Read a ceremony's client data and spend its challenge. Answers the client data's bytes, or null where the type,
 * the origin or the challenge is not this ceremony's.
 * @param {any} ctx @param {{ id: string, origins: string[] }} site @param {unknown} sent @param {'add'|'login'} kind @param {string|null} playerId
 */
async function spendClientData(ctx, site, sent, kind, playerId) {
  const bytes = fromBase64Url(sent, 4096);
  const client = bytes ? readClientData(bytes) : null;
  if (!bytes || !client || client.crossOrigin || !site.origins.includes(client.origin)) return null;
  if (client.type !== (kind === 'add' ? 'webauthn.create' : 'webauthn.get')) return null;
  const challenge = fromBase64Url(client.challenge, 64);
  if (!challenge) return null;
  const id = toBase64Url(await sha256(ctx.subtle, challenge));
  const spent = await ctx.db
    .prepare('DELETE FROM passkey_challenges WHERE id = ? AND kind = ? AND expires_at > ? AND player_id IS ?')
    .bind(id, kind, ctx.nowS, playerId)
    .run();
  return spent?.meta?.changes ? bytes : null;
}

/** An account's passkeys as its own page shows them, and whether the service takes passkeys. @param {any} ctx @param {any} env @param {any} player */
export async function passkeysOf(ctx, env, player) {
  if (!passkeySite(env)) return { on: false, passkeys: [] };
  const rows = await ctx.db.prepare('SELECT id, label, created_at, last_used FROM passkeys WHERE player_id = ? ORDER BY created_at LIMIT ?').bind(player.id, PASSKEY_MAX).all();
  return {
    on: true,
    passkeys: (rows?.results ?? []).map((/** @type {any} */ row) => ({ id: row.id, label: row.label ?? null, createdAt: row.created_at, lastUsed: row.last_used ?? null })),
  };
}

/**
 * Begin adding a passkey. The account proves its password first, so a borrowed session adds no key of its own. A
 * guest has no password to prove and adds none: a key left on a guest's row would still open it once somebody
 * registered on that row. An account holds one unanswered challenge: a new one takes the place of the last.
 * Answers what the browser's ceremony needs, or `passkeys-off`, `not-registered`, `rate`, `bad-login`, `passkeys-full`.
 * @param {any} ctx @param {any} env @param {any} player @param {{ password?: unknown }} body
 */
export async function passkeyAddStart(ctx, env, player, body) {
  const site = passkeySite(env);
  if (!site) return { error: 'passkeys-off' };
  if (!player?.password) return { error: 'not-registered' };
  if (await overRate(ctx, `pkadd:${player.id}`, PASSKEY_ADDS_MAX, PASSKEY_ADDS_WINDOW_S)) return { error: 'rate' };
  const refused = await passwordRefused(ctx, player, body?.password);
  if (refused) return { error: refused };
  await ctx.db.prepare("DELETE FROM passkey_challenges WHERE kind = 'add' AND player_id = ?").bind(player.id).run();
  const held = await ctx.db.prepare('SELECT id FROM passkeys WHERE player_id = ? LIMIT ?').bind(player.id, PASSKEY_MAX).all();
  const ids = (held?.results ?? []).map((/** @type {any} */ row) => row.id);
  if (ids.length >= PASSKEY_MAX) return { error: 'passkeys-full' };
  return {
    challenge: await mintChallenge(ctx, 'add', player.id),
    rp: { id: site.id, name: PASSKEY_RP_NAME },
    user: { id: toBase64Url(utf8(player.id)), name: displayName(player) },
    algs: PASSKEY_ALGS,
    exclude: ids,
    timeout: PASSKEY_TTL_S * 1000,
  };
}

/**
 * Finish adding a passkey: the browser's answer, checked and kept. Answers `{ passkey }`, or `bad-passkey` for an
 * answer that is not this ceremony's, `passkey-taken` for a credential an account already holds.
 * @param {any} ctx @param {any} env @param {any} player @param {{ clientData?: unknown, attestation?: unknown, label?: unknown }} body
 */
export async function passkeyAddFinish(ctx, env, player, body) {
  const site = passkeySite(env);
  if (!site) return { error: 'passkeys-off' };
  if (!player?.password) return { error: 'not-registered' };
  const client = await spendClientData(ctx, site, body?.clientData, 'add', player.id);
  const attestation = fromBase64Url(body?.attestation, 8192);
  const authData = client && attestation ? attestedAuthData(attestation) : null;
  const read = authData ? readAuthData(authData) : null;
  const key = read?.credentialId ? coseToJwk(read.cose) : null;
  if (!read || !read.credentialId || !key || (read.flags & CHECKED) !== CHECKED) return { error: 'bad-passkey' };
  if (!sameBytes(read.rpIdHash, await sha256(ctx.subtle, utf8(site.id)))) return { error: 'bad-passkey' };
  const id = toBase64Url(read.credentialId);
  const label = labelOf(body?.label);
  const kept = await ctx.db
    .prepare(
      `INSERT OR IGNORE INTO passkeys (id, player_id, public_key, alg, sign_count, label, created_at)
       SELECT ?, ?, ?, ?, ?, ?, ? WHERE (SELECT COUNT(*) FROM passkeys WHERE player_id = ?) < ?`,
    )
    .bind(id, player.id, JSON.stringify(key.jwk), key.alg, read.signCount, label, ctx.nowS, player.id, PASSKEY_MAX)
    .run();
  if (!kept?.meta?.changes) return { error: 'passkey-taken' };
  return { passkey: { id, label, createdAt: ctx.nowS, lastUsed: null } };
}

/** Remove one of an account's passkeys. Answers `{ removed }`, the count. @param {any} ctx @param {any} player @param {{ id?: unknown }} body */
export async function passkeyRemove(ctx, player, body) {
  if (typeof body?.id !== 'string') return { error: 'bad-passkey' };
  const gone = await ctx.db.prepare('DELETE FROM passkeys WHERE id = ? AND player_id = ?').bind(body.id, player.id).run();
  return { removed: gone?.meta?.changes ?? 0 };
}

/** Begin a sign-in: a challenge any of the site's passkeys may answer. @param {any} ctx @param {any} env */
export async function passkeyLoginStart(ctx, env) {
  const site = passkeySite(env);
  if (!site) return { error: 'passkeys-off' };
  return { challenge: await mintChallenge(ctx, 'login', null), rpId: site.id, timeout: PASSKEY_TTL_S * 1000 };
}

/**
 * Finish a sign-in: the credential's signature over this ceremony opens a session on its account. Answers the
 * session as a password's sign-in does, `banned` with its end, or `bad-passkey` for every other failure alike.
 * @param {any} ctx @param {any} env
 * @param {{ id?: unknown, clientData?: unknown, authData?: unknown, signature?: unknown, userHandle?: unknown, label?: unknown }} body
 */
export async function passkeyLoginFinish(ctx, env, body) {
  const site = passkeySite(env);
  if (!site) return { error: 'passkeys-off' };
  const refused = { error: 'bad-passkey' };
  const client = await spendClientData(ctx, site, body?.clientData, 'login', null);
  const authData = fromBase64Url(body?.authData, 2048);
  const signature = fromBase64Url(body?.signature, 2048);
  const read = authData ? readAuthData(authData) : null;
  if (!client || !authData || !signature || !read || typeof body?.id !== 'string' || (read.flags & CHECKED) !== CHECKED) return refused;
  if (!sameBytes(read.rpIdHash, await sha256(ctx.subtle, utf8(site.id)))) return refused;
  const row = await ctx.db.prepare('SELECT id, player_id, public_key, alg, sign_count FROM passkeys WHERE id = ?').bind(body.id).first();
  if (!row) return refused;
  const handle = body.userHandle == null ? null : fromBase64Url(body.userHandle, 256);
  if (body.userHandle != null && (!handle || !sameBytes(handle, utf8(row.player_id)))) return refused;
  let jwk = null;
  try {
    jwk = JSON.parse(row.public_key);
  } catch {
    return refused;
  }
  if (!(await verifyAssertion({ alg: row.alg, jwk }, authData, client, signature, ctx.subtle))) return refused;
  // A count that does not rise is a copy of the authenticator answering. One that never counts says zero each time.
  if ((read.signCount || row.sign_count) && read.signCount <= row.sign_count) return refused;
  const player = await ctx.db.prepare('SELECT * FROM players WHERE id = ?').bind(row.player_id).first();
  if (!player) return refused;
  if (isBanned(player, ctx.nowS)) return { error: 'banned', until: player.banned_until, reason: player.ban_reason ?? null };
  // The count moves only from the one this answer was checked against, and the passkey must still be the account's
  // when its session stands: one removed while this ran opens nothing.
  const stands = ctx.db.prepare('SELECT 1 AS one FROM passkeys WHERE id = ? AND player_id = ?').bind(row.id, player.id);
  const counted = await ctx.db.prepare('UPDATE passkeys SET sign_count = ?, last_used = ? WHERE id = ? AND player_id = ? AND sign_count = ?').bind(read.signCount, ctx.nowS, row.id, player.id, row.sign_count).run();
  if (!counted?.meta?.changes) return refused;
  const session = await openSession(ctx, player.id, typeof body.label === 'string' ? body.label : null);
  if (!(await stands.first())) {
    await ctx.db.prepare('DELETE FROM sessions WHERE id = ?').bind(session.sessionId).run();
    return refused;
  }
  return { id: player.id, name: displayName(player), kind: accountKind(player), ...session };
}

/** Forget the challenges nobody answered, a page at a time. Answers how many went. @param {any} db @param {number} nowS @param {number} page */
export async function sweepPasskeyChallenges(db, nowS, page) {
  const gone = await db
    .prepare('DELETE FROM passkey_challenges WHERE id IN (SELECT id FROM passkey_challenges WHERE expires_at < ? LIMIT ?)')
    .bind(nowS, page)
    .run();
  return gone?.meta?.changes ?? 0;
}
