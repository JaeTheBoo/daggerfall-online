// @ts-check
// The website's doors on the account service, and its share of the clock, in one place: the Worker's entry and the
// clock each wire this module once, and every site feature is a module of its own behind it.
import {
  SITE_NEWS_PATH, SITE_STATUS_PATH, SITE_CONFIG_PATH, PROOF_PATH, DEVICE_START_PATH, DEVICE_POLL_PATH, DEVICE_LOOK_PATH, DEVICE_APPROVE_PATH,
  PASSKEY_LOGIN_START_PATH, PASSKEY_LOGIN_FINISH_PATH, PASSKEYS_PATH, PASSKEY_ADD_START_PATH, PASSKEY_ADD_FINISH_PATH,
  PASSKEY_REMOVE_PATH, SESSION_CLOSE_PATH, STANDING_PATH, APPEAL_PATH, EXPORT_PATH, DELETE_PATH, DELETE_CANCEL_PATH, BANNED_PATH, DISCORD_LINK_PATH, DISCORD_LINK_START_PATH,
  DISCORD_UNLINK_PATH, DISCORD_CALLBACK_PATH, DISCORD_LOGIN_START_PATH, SITE_HALLS_PATH, SITE_CHARACTER_PATH, SITE_CARD_PATH, PUBLIC_CHARS_PATH,
  GIFT_PATH, PUSH_PATH,
} from '../../src/net/sitePaths.js';
import { overRate, overAccountRate } from './accounts.js';
import { siteFeedDoor, siteStatusMinute, sweepSiteStatus, siteFeedsOn, SITE_READS_MAX } from './siteFeeds.js';
import { mintChallenge, sweepProofs, proofOn } from './proofDoor.js';
import { deviceStart, devicePoll, deviceLook, deviceApprove, sweepDeviceCodes, deviceOn } from './deviceSignIn.js';
import { passkeysOf, passkeyAddStart, passkeyAddFinish, passkeyRemove, passkeyLoginStart, passkeyLoginFinish, sweepPasskeyChallenges, passkeySite } from './passkeys.js';
import { sealUnsealedRows, currentPepperKid, usePeppers } from './passwordPepper.js';
import { standingOf, fileAppeal, tellAppeals, appealsOn, bannedDoor } from './appeals.js';
import { exportAccount } from './accountExport.js';
import { requestErase, cancelErase, eraseStep, eraseOn } from './accountErase.js';
import {
  discordLinkOf, discordLinkStart, discordLinkFinish, discordLoginStart, discordLoginFinish, discordCallback, discordUnlink, discordLinkOn, discordSignInOn, setLinkedRole,
} from './discordSite.js';
import { discordNewsStep, discordEventsStep, sweepDiscordEvents, discordEventsOn } from './discordClock.js';
import { siteHalls, publicCharacter, publicCharsOf, setPublicChar, shareCardSvg, HALLS_KEPT_S, CHAR_KEPT_S } from './siteHalls.js';
import { redeemGift, giftsOn } from './giftCodes.js';
import { GIFT_STATUS } from './siteRoutes.js';
import { pushDoor, pushAppealsStep, pushOn } from './webPush.js';

/** What a refusal word answers as; a word not here is a 400. */
export const SITE_STATUS = Object.freeze({
  rate: 429, 'bad-login': 401, 'bad-passkey': 401, banned: 403, 'passkeys-off': 404, 'device-off': 404, 'device-code': 404, 'device-gone': 410,
  'not-found': 404, method: 405, frozen: 403, 'appeals-off': 404, 'delete-off': 404, 'appeal-none': 409, 'appeal-open': 409, 'appeal-answered': 409, 'delete-guild': 409, 'not-banned': 409, 'discord-off': 404, 'discord-taken': 409, 'no-page': 404, 'site-closed': 503, 'aurum-closed': 409,
  ...GIFT_STATUS,
  server: 500,
});

/** Asks one address may make a minute of the doors counted in memory. */
export const SITE_ASKS_MAX = 40;
/** Codes one account may try in ten minutes. */
export const DEVICE_TRIES_MAX = 20;
export const DEVICE_TRIES_WINDOW_S = 600;

/** How long a browser may keep the list of features, seconds. */
export const SITE_CONFIG_KEPT_S = 300;

/**
 * Which of the site's features the service has on, so a page offers only what will answer. Read from the service's
 * configuration alone: it asks the database nothing. @param {any} env
 */
export function siteConfig(env) {
  return { passkeys: !!passkeySite(env), device: deviceOn(env), appeals: appealsOn(env), deletion: eraseOn(env), discord: discordLinkOn(env), discordSignIn: discordSignInOn(env), gifts: giftsOn(env), push: pushOn(env), pages: siteFeedsOn(env) };
}

/** @typedef {{ body?: any, maxAge?: number, error?: string, status?: number, said?: any, redirect?: string, svg?: string }} SiteAnswer */

/** An answer of a module's, as the door's: a refusal with its status, or a body nobody keeps. @param {any} said @returns {SiteAnswer} */
function answered(said) {
  if (said && typeof said.redirect === 'string') return { redirect: said.redirect };
  if (said && typeof said.error === 'string') {
    return { error: said.error, status: SITE_STATUS[/** @type {keyof typeof SITE_STATUS} */ (said.error)] ?? 400, said };
  }
  return { body: said, maxAge: 0 };
}

/**
 * A DOOR THAT TAKES NO SESSION. Answers `{ body, maxAge }` (`maxAge` the seconds a browser may keep it, 0 for
 * never), or `{ error, status, said }`. A door that writes is counted in the database, one bucket an address.
 * `query` is the address's own, and `origin` the service's, for the door a browser is sent back to.
 * @param {any} ctx @param {any} env @param {string} path @param {{ method: string, address: string, body?: any, query?: Record<string, string>, origin?: string }} req
 * @returns {Promise<SiteAnswer>}
 */
export async function siteOpenDoor(ctx, env, path, req) {
  if (path === SITE_NEWS_PATH || path === SITE_STATUS_PATH) return siteFeedDoor(ctx, env, path, req);
  if (path === SITE_HALLS_PATH || path === SITE_CHARACTER_PATH || path === SITE_CARD_PATH) {
    if (req.method !== 'GET') return answered({ error: 'method' });
    if (!siteFeedsOn(env)) return answered({ error: 'site-closed' });
    if (overAccountRate(`site:read:${req.address}`, ctx.nowS, SITE_READS_MAX, 60)) return answered({ error: 'rate' });
    if (path === SITE_HALLS_PATH) return { body: await siteHalls(ctx), maxAge: HALLS_KEPT_S };
    const who = await publicCharacter(ctx, req.query?.id);
    if (!who) return answered({ error: 'no-page' });
    return path === SITE_CARD_PATH ? { svg: shareCardSvg(who), maxAge: CHAR_KEPT_S } : { body: who, maxAge: CHAR_KEPT_S };
  }
  if (path === DISCORD_CALLBACK_PATH) {
    if (req.method !== 'GET') return answered({ error: 'method' });
    if (overAccountRate(`site:${path}:${req.address}`, ctx.nowS, SITE_ASKS_MAX, 60)) return answered({ error: 'rate' });
    return answered(await discordCallback(ctx, env, req.query ?? {}, req.origin ?? ''));
  }
  if (path === SITE_CONFIG_PATH) return req.method === 'GET' ? { body: siteConfig(env), maxAge: SITE_CONFIG_KEPT_S } : answered({ error: 'method' });
  if (req.method !== 'POST') return answered({ error: 'method' });
  const body = req.body ?? {};
  if ((path === DEVICE_START_PATH || path === DEVICE_POLL_PATH) && !deviceOn(env)) return answered({ error: 'device-off' });
  if (path === PROOF_PATH || path === DEVICE_POLL_PATH) {
    if (overAccountRate(`site:${path}:${req.address}`, ctx.nowS, SITE_ASKS_MAX, 60)) return answered({ error: 'rate' });
    if (path === PROOF_PATH) return answered(await mintChallenge(ctx, env, req.address));
    // a poll that carries a ticket is the end of a sign-in with Discord
    return answered(body.ticket === undefined ? await devicePoll(ctx, body) : await discordLoginFinish(ctx, env, body));
  }
  if (await overRate(ctx, `ip:${req.address}`, 60)) return answered({ error: 'rate' });
  if (path === DEVICE_START_PATH) return answered(await deviceStart(ctx, body));
  if (path === PASSKEY_LOGIN_START_PATH) return answered(await passkeyLoginStart(ctx, env));
  if (path === PASSKEY_LOGIN_FINISH_PATH) return answered(await passkeyLoginFinish(ctx, env, body));
  if (path === BANNED_PATH) return answered(await bannedDoor(ctx, env, body));
  if (path === DISCORD_LOGIN_START_PATH) return answered(await discordLoginStart(ctx, env, body, req.origin ?? ''));
  return answered({ error: 'not-found' });
}

/**
 * A DOOR BEHIND A SESSION, asked once the service knows who is asking and has let them past its gates.
 * @param {any} ctx @param {any} env @param {string} path @param {{ method: string, who: { player: any, session: any }, body: any, origin?: string }} req
 * @returns {Promise<SiteAnswer>}
 */
export async function siteSessionDoor(ctx, env, path, req) {
  if (req.method !== 'POST') return answered({ error: 'method' });
  const { player, session } = req.who;
  const body = req.body ?? {};
  if (path === PASSKEYS_PATH) return answered(await passkeysOf(ctx, env, player));
  if (path === PASSKEY_ADD_START_PATH) return answered(await passkeyAddStart(ctx, env, player, body));
  if (path === PASSKEY_ADD_FINISH_PATH) return answered(await passkeyAddFinish(ctx, env, player, body));
  if (path === PASSKEY_REMOVE_PATH) return answered(await passkeyRemove(ctx, player, body));
  if (path === DEVICE_LOOK_PATH || path === DEVICE_APPROVE_PATH) {
    if (!deviceOn(env)) return answered({ error: 'device-off' });
    if (await overRate(ctx, `devc:${player.id}`, DEVICE_TRIES_MAX, DEVICE_TRIES_WINDOW_S)) return answered({ error: 'rate' });
    return answered(path === DEVICE_LOOK_PATH ? await deviceLook(ctx, body) : await deviceApprove(ctx, req.who, body));
  }
  if (path === PUBLIC_CHARS_PATH) return answered(body.character === undefined ? await publicCharsOf(ctx, player) : await setPublicChar(ctx, player, body));
  if (path === GIFT_PATH) return answered(await redeemGift(ctx, env, player, body));
  if (path === PUSH_PATH) return answered(await pushDoor(ctx, env, player, body));
  if (path === DISCORD_LINK_PATH) return answered(body.ticket === undefined ? await discordLinkOf(ctx, env, player) : await discordLinkFinish(ctx, env, player, body));
  if (path === DISCORD_LINK_START_PATH) return answered(await discordLinkStart(ctx, env, player, body, req.origin ?? ''));
  if (path === DISCORD_UNLINK_PATH) return answered(await discordUnlink(ctx, env, player));
  if (path === STANDING_PATH) return answered(await standingOf(ctx, env, player));
  if (path === APPEAL_PATH) return answered(await fileAppeal(ctx, env, player, body));
  if (path === EXPORT_PATH) return answered(await exportAccount(ctx, player));
  if (path === DELETE_PATH) return answered(await requestErase(ctx, env, req.who, body));
  if (path === DELETE_CANCEL_PATH) return answered(await cancelErase(ctx, player));
  if (path === SESSION_CLOSE_PATH) {
    if (typeof body.sessionId !== 'string') return answered({ error: 'body' });
    const gone = await ctx.db.prepare('DELETE FROM sessions WHERE id = ? AND player_id = ?').bind(body.sessionId, player.id).run();
    return answered({ revoked: gone?.meta?.changes ?? 0, self: body.sessionId === session?.id });
  }
  return answered({ error: 'not-found' });
}

/**
 * AFTER A RECOVERY. A recovery is how an owner takes an account back, so what its taker could have left to come
 * back in by goes: the passkeys and the Discord link. Then every session but the recovery's own is closed once
 * more, for one that slipped in while those went. The second sign-out runs only while the recovery's session stands.
 * @param {any} ctx @param {any} env @param {{ id: string, sessionId: string }} recovered @param {any} [fetchFn]
 */
export async function siteAfterRecover(ctx, env, recovered, fetchFn = (/** @type {string} */ url, /** @type {any} */ init) => globalThis.fetch(url, init)) {
  const { db } = ctx;
  // The recovery itself is done and its answer carries the owner's new codes: a failure here is logged, never thrown.
  try {
    const link = await db.prepare('SELECT discord_id FROM discord_links WHERE player_id = ?').bind(recovered.id).first();
    await db.batch([
      db.prepare('DELETE FROM passkeys WHERE player_id = ?').bind(recovered.id),
      db.prepare('DELETE FROM passkey_challenges WHERE player_id = ?').bind(recovered.id),
      db.prepare('DELETE FROM discord_links WHERE player_id = ?').bind(recovered.id),
      db.prepare('DELETE FROM sessions WHERE player_id = ?1 AND id != ?2 AND EXISTS (SELECT 1 FROM sessions WHERE id = ?2 AND player_id = ?1)').bind(recovered.id, recovered.sessionId),
    ]);
    if (link?.discord_id) await setLinkedRole(env, fetchFn, link.discord_id, false);
  } catch (err) {
    console.error('[site] what a recovery leaves behind was not cleared', /** @type {any} */ (err)?.message ?? err);
  }
}

/** The seconds between two runs of the site's sweeps, and the most pages one run takes from a table. */
export const SITE_SWEEP_EVERY_S = 3600;
export const SITE_SWEEP_ROUNDS = 20;
/** The fact the clock keeps of the pass that seals old password hashes: where it stopped, and under which secret. */
export const SEAL_STATE = 'password-seal';
let swept = 0;

/** Tests stand fresh isolates. */
export function _resetSiteClockForTests() {
  swept = 0;
}

/**
 * One step of the pass that lays the password secret over the hashes no sign-in has reached: a page of rows from
 * where the last firing stopped. It runs only while `PASSWORD_PEPPER_SEAL` is on, and stops at the table's end
 * until the secret changes. @param {any} ctx @param {any} env
 */
export async function sealStep(ctx, env) {
  if (env?.PASSWORD_PEPPER_SEAL !== 'on') return 0;
  usePeppers(env);
  const kid = currentPepperKid();
  if (!kid) return 0;
  const row = await ctx.db.prepare('SELECT value FROM site_state WHERE name = ?').bind(SEAL_STATE).first();
  let state = { kid, cursor: 0, done: false };
  try {
    const held = JSON.parse(row?.value ?? 'null');
    if (held?.kid === kid && Number.isSafeInteger(held.cursor)) state = { kid, cursor: held.cursor, done: held.done === true };
  } catch {
    state = { kid, cursor: 0, done: false };
  }
  if (state.done) return 0;
  const pass = await sealUnsealedRows(ctx.db, ctx.subtle ?? crypto.subtle, state.cursor);
  await ctx.db
    .prepare('INSERT INTO site_state (name, value, at) VALUES (?1, ?2, ?3) ON CONFLICT(name) DO UPDATE SET value = ?2, at = ?3')
    .bind(SEAL_STATE, JSON.stringify({ kid, cursor: pass.cursor, done: pass.done }), ctx.nowS)
    .run();
  return pass.sealed;
}

/** A sweep run until it finds less than a page, the firing's budget ends, or it has gone round enough. */
async function sweepAll(/** @type {() => Promise<number>} */ sweep, /** @type {number} */ page, /** @type {() => boolean} */ budget) {
  let gone = 0;
  for (let round = 0; round < SITE_SWEEP_ROUNDS && budget(); round++) {
    const took = Number(await sweep()) || 0;
    gone += took;
    if (took < page) break;
  }
  return gone;
}

/**
 * ONE FIRING OF THE SITE'S SCHEDULE: each part bounded, none stopping the next, and the sweeps once an hour.
 * Answers what moved. @param {{ db: any, nowS: number, budget: () => boolean, subtle?: SubtleCrypto }} ctx @param {any} env @param {number} page
 */
export async function siteTick(ctx, env, page) {
  let moved = 0;
  const parts = [() => siteStatusMinute(ctx, env), () => sealStep(ctx, env), () => tellAppeals(ctx, env), () => eraseStep(ctx, env), () => pushAppealsStep(ctx, env)];
  if (ctx.nowS - swept >= SITE_SWEEP_EVERY_S) {
    parts.push(() => sweepSiteStatus(ctx.db, ctx.nowS, page, env));
    if (proofOn(env)) parts.push(() => sweepAll(() => sweepProofs(ctx.db, ctx.nowS, page), page, ctx.budget));
    if (passkeySite(env)) parts.push(() => sweepAll(() => sweepPasskeyChallenges(ctx.db, ctx.nowS, page), page, ctx.budget));
    if (deviceOn(env)) parts.push(() => sweepAll(() => sweepDeviceCodes(ctx.db, ctx.nowS, page), page, ctx.budget));
    // the bot's hour: the news the channel has not heard, and the week's event on the server's calendar
    parts.push(() => discordNewsStep(ctx, env), () => discordEventsStep(ctx, env));
    if (discordEventsOn(env)) parts.push(() => sweepDiscordEvents(ctx.db, ctx.nowS, page));
    parts.push(async () => {
      swept = ctx.nowS;
      return 0;
    });
  }
  for (const part of parts) {
    if (!ctx.budget()) break;
    try {
      moved += Number(await part()) || 0;
    } catch (err) {
      console.warn('[site] a part of the firing failed', /** @type {any} */ (err)?.message ?? err);
    }
  }
  return moved;
}
