// @ts-check
// Signing a device in from the website. A device that cannot show a sign-in page well (the desktop app, a console
// browser) asks for a short code and shows it; its owner types the code on the website, signed in, and approves it
// with the account's password; the device, which has been asking, is handed a session of its own. No password is
// typed on the device.
import { openSession, displayName, accountKind } from './accounts.js';
import { toBase64Url } from './siteKeys.js';
import { isBanned } from './sanctions.js';
import { passwordRefused } from './passwordProof.js';
import { switchOn } from './siteSwitches.js';

/** How long a code is good for, and how often a device may ask after it, seconds. */
export const DEVICE_TTL_S = 600;
export const DEVICE_POLL_S = 4;
/** A code's letters: none that reads as another. Eight of them, shown in two fours. */
export const DEVICE_ALPHABET = 'ABCDEFGHJKLMNPQRSTUVWXYZ23456789';
export const DEVICE_CODE_SIZE = 8;
/** Whether devices may be signed in this way: the `DEVICE_SIGN_IN` switch. @param {any} env */
export const deviceOn = (env) => switchOn(env, 'DEVICE_SIGN_IN');
/** What `approved_by` begins with where a Discord link approved the code; the Discord account's id follows. */
export const DISCORD_APPROVER = 'discord:';
const DEVICE_SECRET_RE = /^[A-Za-z0-9_-]{43}$/;

const hashOf = async (/** @type {SubtleCrypto} */ subtle, /** @type {string} */ text) =>
  toBase64Url(new Uint8Array(await subtle.digest('SHA-256', new TextEncoder().encode(text))));
/** A code or a device's secret as the table keeps it. */
export { hashOf as deviceHashOf };
/** Codes that lapsed, forgotten each time a new one is made, so the table holds little but the codes still good. */
export const DEVICE_SWEEP_A_START = 5;

/** A typed code as it is kept: its letters alone, upper case. Null for anything that is not a code. @param {unknown} code */
export function deviceCodeOf(code) {
  if (typeof code !== 'string' || code.length > 32) return null;
  const letters = code.toUpperCase().replace(/[\s-]/g, '');
  if (letters.length !== DEVICE_CODE_SIZE) return null;
  for (const letter of letters) if (!DEVICE_ALPHABET.includes(letter)) return null;
  return letters;
}

/** A new code, drawn evenly from the alphabet. @param {(bytes: Uint8Array) => Uint8Array} rand */
function mintCode(rand) {
  let code = '';
  for (const byte of rand(new Uint8Array(DEVICE_CODE_SIZE))) code += DEVICE_ALPHABET[byte & 31];
  return code;
}

/**
 * A device asks to be signed in. Answers `{ code, device, expires, every }`: the code its owner types, the secret
 * the device asks with, and how often it may ask.
 * @param {any} ctx @param {{ label?: unknown }} body
 */
export async function deviceStart(ctx, body) {
  const code = mintCode(ctx.rand);
  const device = toBase64Url(ctx.rand(new Uint8Array(32)));
  const label = typeof body?.label === 'string' && body.label.trim() ? body.label.trim().slice(0, 64) : null;
  const expires = ctx.nowS + DEVICE_TTL_S;
  const kept = await ctx.db
    .prepare('INSERT OR IGNORE INTO auth_device_codes (code_hash, device_hash, label, created_at, expires_at) VALUES (?, ?, ?, ?, ?)')
    .bind(await hashOf(ctx.subtle, code), await hashOf(ctx.subtle, device), label, ctx.nowS, expires)
    .run();
  if (!kept?.meta?.changes) return { error: 'server' };
  await sweepDeviceCodes(ctx.db, ctx.nowS, DEVICE_SWEEP_A_START);
  return { code: `${code.slice(0, 4)}-${code.slice(4)}`, device, expires, every: DEVICE_POLL_S };
}

/**
 * A device asks whether its code was approved. Answers `{ pending: true }`, the new session once it was, or
 * `device-gone` for a secret that names no code still good. The session is handed out once: the row goes with it.
 * A code does not outlive its approver. The session is written only while the session that approved it still
 * stands, or, for a code a Discord link approved, while that link still joins the Discord account to this one.
 * @param {any} ctx @param {{ device?: unknown }} body
 */
export async function devicePoll(ctx, body) {
  if (typeof body?.device !== 'string' || !DEVICE_SECRET_RE.test(body.device)) return { error: 'device-gone' };
  const hash = await hashOf(ctx.subtle, body.device);
  const row = await ctx.db.prepare('SELECT player_id, approved_by, label, expires_at FROM auth_device_codes WHERE device_hash = ?').bind(hash).first();
  if (!row || row.expires_at <= ctx.nowS) return { error: 'device-gone' };
  if (!row.player_id) return { pending: true };
  const taken = await ctx.db.prepare('DELETE FROM auth_device_codes WHERE device_hash = ? AND player_id = ?').bind(hash, row.player_id).run();
  if (!taken?.meta?.changes) return { error: 'device-gone' };
  const player = await ctx.db.prepare('SELECT * FROM players WHERE id = ?').bind(row.player_id).first();
  if (!player) return { error: 'device-gone' };
  if (isBanned(player, ctx.nowS)) return { error: 'banned', until: player.banned_until, reason: player.ban_reason ?? null };
  const approver = typeof row.approved_by === 'string' ? row.approved_by : '';
  if (!approver) return { error: 'device-gone' };
  const stands = approver.startsWith(DISCORD_APPROVER) ? { discord: approver.slice(DISCORD_APPROVER.length) } : { session: approver };
  const session = await openSession(ctx, player.id, row.label, stands);
  if (!session) return { error: 'device-gone' };
  return { id: player.id, name: displayName(player), kind: accountKind(player), ...session };
}

/** The row a typed code names, if it is still waiting. @param {any} ctx @param {unknown} typed */
async function waitingRow(ctx, typed) {
  const code = deviceCodeOf(typed);
  if (!code) return null;
  const hash = await hashOf(ctx.subtle, code);
  const row = await ctx.db.prepare('SELECT label, created_at, expires_at, player_id FROM auth_device_codes WHERE code_hash = ?').bind(hash).first();
  return row && row.expires_at > ctx.nowS && !row.player_id ? { hash, label: row.label ?? null, createdAt: row.created_at } : null;
}

/**
 * What a typed code is for, shown to the account before it approves: `{ label, createdAt }`, or `device-code`.
 * @param {any} ctx @param {{ code?: unknown }} body
 */
export async function deviceLook(ctx, body) {
  const row = await waitingRow(ctx, body?.code);
  return row ? { label: row.label, createdAt: row.createdAt } : { error: 'device-code' };
}

/**
 * The signed-in account approves a code: the device that holds it is handed a session on this account. Approving
 * is handing out a way in, so the account proves its password first, and a guest, which has none to prove, approves
 * nothing. The row keeps which session approved it. Answers `{ approved, label }`, or `not-registered`, `rate`,
 * `bad-login`, `device-code`.
 * @param {any} ctx @param {{ player: any, session: any }} who @param {{ code?: unknown, password?: unknown }} body
 */
export async function deviceApprove(ctx, who, body) {
  if (!who.player?.password) return { error: 'not-registered' };
  const row = await waitingRow(ctx, body?.code);
  if (!row || !who.session?.id) return { error: 'device-code' };
  const refused = await passwordRefused(ctx, who.player, body?.password);
  if (refused) return { error: refused };
  const done = await ctx.db
    .prepare('UPDATE auth_device_codes SET player_id = ?, approved_by = ?, approved_at = ? WHERE code_hash = ? AND player_id IS NULL AND expires_at > ?')
    .bind(who.player.id, who.session.id, ctx.nowS, row.hash, ctx.nowS)
    .run();
  return done?.meta?.changes ? { approved: true, label: row.label } : { error: 'device-code' };
}

/** Forget the codes that lapsed, a page at a time. Answers how many went. @param {any} db @param {number} nowS @param {number} page */
export async function sweepDeviceCodes(db, nowS, page) {
  const gone = await db
    .prepare('DELETE FROM auth_device_codes WHERE code_hash IN (SELECT code_hash FROM auth_device_codes WHERE expires_at < ? LIMIT ?)')
    .bind(nowS, page)
    .run();
  return gone?.meta?.changes ?? 0;
}
