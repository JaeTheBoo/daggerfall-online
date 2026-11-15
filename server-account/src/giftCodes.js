// @ts-check
// Gift codes: a code staff make that gives Aurum to the accounts that redeem it. The code is shown to staff once
// and kept as its hash. An account redeems a code once; a code is redeemed as many times as it was made for.
import { mintId, displayName, overRate } from './accounts.js';
import { aurumOpenFor, AURUM_BALANCE_SQL } from './aurum.js';
import { toBase64Url } from './siteKeys.js';
import { DEVICE_ALPHABET } from './deviceSignIn.js';

/** A code's letters: three fives, from the alphabet with no letter that reads as another. */
export const GIFT_CODE_SIZE = 15;
/** The most Aurum one redemption gives, the most redemptions of one code, and the most days one stands. */
export const GIFT_AURUM_MAX = 5000;
export const GIFT_USES_MAX = 1000;
export const GIFT_DAYS_MAX = 90;
/** Tries at codes one account may make in a window. */
export const GIFT_TRIES_MAX = 10;
export const GIFT_TRIES_WINDOW_S = 600;
/** Codes one page of the panel's list holds. */
export const GIFTS_PAGE = 50;

export const GIFT_ROUTES = Object.freeze(['/v1/staff/gifts', '/v1/staff/gift/make', '/v1/staff/gift/void']);
export const GIFT_STATUS = Object.freeze({ 'gifts-off': 404, 'no-gift': 404, 'gift-code': 404, 'gift-used': 409, 'gift-guest': 403 });

/** Whether gift codes are made and redeemed: the `GIFT_CODES` switch. @param {any} env */
export const giftsOn = (env) => env?.GIFT_CODES === 'on';

const hashOf = async (/** @type {SubtleCrypto} */ subtle, /** @type {string} */ text) =>
  toBase64Url(new Uint8Array(await subtle.digest('SHA-256', new TextEncoder().encode(`dfo-gift:${text}`))));

/** A typed code as it is kept: its letters alone, upper case. Null for anything that is not a code. @param {unknown} code */
export function giftCodeOf(code) {
  if (typeof code !== 'string' || code.length > 40) return null;
  const letters = code.toUpperCase().replace(/[\s-]/g, '');
  if (letters.length !== GIFT_CODE_SIZE) return null;
  for (const letter of letters) if (!DEVICE_ALPHABET.includes(letter)) return null;
  return letters;
}

const within = (/** @type {unknown} */ value, /** @type {number} */ most) => Number.isSafeInteger(value) && /** @type {number} */ (value) >= 1 && /** @type {number} */ (value) <= most;
const shown = (/** @type {any} */ row, /** @type {number} */ nowS) => ({
  id: row.id, aurum: row.aurum, uses: row.uses, used: row.used, note: row.note ?? null, by: row.made_name ?? null, madeAt: row.made_at, expiresAt: row.expires_at,
  state: row.void_at ? 'void' : row.expires_at <= nowS ? 'lapsed' : row.used >= row.uses ? 'spent' : 'open',
});

/**
 * THE PANEL'S GIFT DOORS (behind a staff session, staff.js). Admins read the list; an owner makes a code and voids
 * one, since a code is the game's currency given away.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {{ player: any, role: string, owner: boolean }} who
 * @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
export async function staffGifts(ctx, env, path, body, who, audit) {
  const { db, nowS, rand, subtle } = ctx;
  const need = path === '/v1/staff/gifts' ? (who.role === 'admin' ? null : 'staff-admin') : who.owner ? null : 'staff-owner';
  if (need) {
    await audit('refused', null, { path, need: need === 'staff-admin' ? 'admin' : 'owner' }, { outcome: 'denied' }).run();
    return { error: need };
  }
  if (!giftsOn(env)) return { error: 'gifts-off' };
  if (path === '/v1/staff/gifts') {
    const from = Number.isSafeInteger(body.from) && body.from > 0 ? body.from : 0;
    const rows = (await db.prepare('SELECT * FROM gift_codes ORDER BY made_at DESC LIMIT ?1 OFFSET ?2').bind(GIFTS_PAGE + 1, from).all())?.results ?? [];
    await audit('gifts-read', null, null, { onceIn: 10 * 60 }).run();
    return { gifts: rows.slice(0, GIFTS_PAGE).map((/** @type {any} */ row) => shown(row, nowS)), next: rows.length > GIFTS_PAGE ? from + GIFTS_PAGE : null };
  }
  if (path === '/v1/staff/gift/void') {
    if (typeof body.id !== 'string') return { error: 'body' };
    const [gone] = await db.batch([
      db.prepare('UPDATE gift_codes SET void_at = ?2 WHERE id = ?1 AND void_at IS NULL').bind(body.id, nowS),
      audit('gift-void', null, { id: body.id.slice(0, 40) }, { okIf: { sql: 'EXISTS (SELECT 1 FROM gift_codes WHERE id = ? AND void_at = ?)', args: [body.id, nowS] } }),
    ]);
    return gone?.meta?.changes ? { ok: true, id: body.id } : { error: 'no-gift' };
  }
  if (path !== '/v1/staff/gift/make') return { error: 'not-found' };
  if (!within(body.aurum, GIFT_AURUM_MAX) || !within(body.uses, GIFT_USES_MAX) || !within(body.days, GIFT_DAYS_MAX)) return { error: 'body' };
  let code = '';
  for (const byte of rand(new Uint8Array(GIFT_CODE_SIZE))) code += DEVICE_ALPHABET[byte & 31];
  const id = mintId(rand).slice(0, 12);
  const note = typeof body.note === 'string' && body.note.trim() ? body.note.trim().slice(0, 120) : null;
  const expires = nowS + body.days * 86400;
  await db.batch([
    db.prepare('INSERT INTO gift_codes (code_hash, id, aurum, uses, note, made_by, made_name, made_at, expires_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)')
      .bind(await hashOf(subtle, code), id, body.aurum, body.uses, note, who.player.id, displayName(who.player), nowS, expires),
    audit('gift-make', null, { id, aurum: body.aurum, uses: body.uses, days: body.days }),
  ]);
  return { ok: true, id, code: `${code.slice(0, 5)}-${code.slice(5, 10)}-${code.slice(10)}`, aurum: body.aurum, uses: body.uses, expiresAt: expires };
}

/**
 * Redeem a code for the signed-in account. Answers `{ aurum, balance }`, or `gifts-off`, `gift-guest` (a guest holds
 * no Aurum), `aurum-closed`, `rate`, `gift-code` (no such code, or one void, lapsed or spent) or `gift-used`.
 * @param {any} ctx @param {any} env @param {any} player @param {{ code?: unknown }} body
 */
export async function redeemGift(ctx, env, player, body) {
  const { db, nowS, subtle } = ctx;
  if (!giftsOn(env)) return { error: 'gifts-off' };
  if (!player.handle) return { error: 'gift-guest' };
  if (!aurumOpenFor(player, env)) return { error: 'aurum-closed' };
  if (await overRate(ctx, `gift:${player.id}`, GIFT_TRIES_MAX, GIFT_TRIES_WINDOW_S)) return { error: 'rate' };
  const code = giftCodeOf(body?.code);
  const row = code ? await db.prepare('SELECT id, aurum FROM gift_codes WHERE code_hash = ? AND void_at IS NULL AND expires_at > ? AND used < uses').bind(await hashOf(subtle, code), nowS).first() : null;
  if (!row) return { error: 'gift-code' };
  // one use is taken and one line struck together: an account that already holds this code's line takes no use
  const [took] = await db.batch([
    db
      .prepare(
        `UPDATE gift_codes SET used = used + 1 WHERE id = ?1 AND void_at IS NULL AND expires_at > ?2 AND used < uses
         AND NOT EXISTS (SELECT 1 FROM aurum_ledger WHERE account = ?3 AND kind = 'gift' AND ref = ?1)`,
      )
      .bind(row.id, nowS, player.id),
    db.prepare("INSERT INTO aurum_ledger (account, kind, ref, amount, day, at) SELECT ?1, 'gift', ?2, ?3, ?4, ?5 WHERE changes() > 0").bind(player.id, row.id, row.aurum, Math.floor(nowS / 86400), nowS),
  ]);
  if (!took?.meta?.changes) {
    const mine = await db.prepare("SELECT 1 AS one FROM aurum_ledger WHERE account = ? AND kind = 'gift' AND ref = ?").bind(player.id, row.id).first();
    return { error: mine ? 'gift-used' : 'gift-code' };
  }
  const balance = await db.prepare(`SELECT ${AURUM_BALANCE_SQL} AS balance`).bind(player.id).first();
  return { aurum: row.aurum, balance: Number(balance?.balance ?? 0) };
}
