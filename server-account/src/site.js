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
import { mintChallenge, sweepProofs, proofOn, addressBlock } from './proofDoor.js';
import { deviceStart, devicePoll, deviceLook, deviceApprove, sweepDeviceCodes, deviceOn } from './deviceSignIn.js';
import { passkeysOf, passkeyAddStart, passkeyAddFinish, passkeyRemove, passkeyLoginStart, passkeyLoginFinish, sweepPasskeyChallenges, passkeySite } from './passkeys.js';
import { sealUnsealedRows, currentPepperKid, usePeppers } from './passwordPepper.js';
import { standingOf, fileAppeal, tellAppeals, appealsOn, bannedDoor } from './appeals.js';
import { exportAccount, exportOn } from './accountExport.js';
import { requestErase, cancelErase, eraseStep, eraseOn } from './accountErase.js';
import {
  discordLinkOf, discordLinkStart, discordLinkFinish, discordLoginStart, discordLoginFinish, discordCallback, discordUnlink, discordSignInOn, setLinkedRole,
} from './discordSite.js';
import { discordNewsStep, discordEventsStep, sweepDiscordEvents, discordEventsOn } from './discordClock.js';
import { siteHalls, publicCharacter, publicCharsOf, setPublicChar, shareCardSvg, HALLS_KEPT_S, CHAR_KEPT_S } from './siteHalls.js';
import { redeemGift, giftsOn } from './giftCodes.js';
import { GIFT_STATUS } from './siteRoutes.js';
import { pushDoor, pushAppealsStep, pushOn, pushKeyPaired } from './webPush.js';
import { switchOn, switchWarning, discordLinkOn } from './siteSwitches.js';

/** What a refusal word answers as; a word not here is a 400. */
export const SITE_STATUS = Object.freeze({
  rate: 429, 'bad-login': 401, 'bad-passkey': 401, banned: 403, 'passkeys-off': 404, 'device-off': 404, 'device-code': 404, 'device-gone': 410,
  'not-found': 404, method: 405, frozen: 403, 'appeals-off': 404, 'delete-off': 404, 'appeal-none': 409, 'appeal-open': 409, 'appeal-answered': 409, 'delete-guild': 409, 'not-banned': 409, 'discord-off': 404, 'discord-taken': 409, 'no-page': 404, 'site-closed': 503, 'aurum-closed': 409,
  'push-full': 409,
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
  return {
    passkeys: !!passkeySite(env), device: deviceOn(env), appeals: appealsOn(env), deletion: eraseOn(env), discord: discordLinkOn(env), discordSignIn: discordSignInOn(env),
    gifts: giftsOn(env), push: pushOn(env), pages: siteFeedsOn(env), exportData: exportOn(env),
  };
}

/**
 * The features as the config door answers them. Push is said to be on only where the two halves of its key are one
 * pair, the check the push door itself makes: a page never offers a subscription the door will not keep.
 * @param {any} env @param {SubtleCrypto} subtle
 */
export async function siteConfigAnswer(env, subtle) {
  return { ...siteConfig(env), push: await pushKeyPaired(env, subtle) };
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
 * never), or `{ error, status, said }`. A door that writes is counted in the database, one bucket an address block
 * (`addressBlock`: a host that roams its own IPv6 /64 is one caller). A door whose switch is off says so before
 * anything is counted. `query` is the address's own, and `origin` the service's, for the door a browser comes back to.
 * @param {any} ctx @param {any} env @param {string} path @param {{ method: string, address: string, body?: any, query?: Record<string, string>, origin?: string }} req
 * @returns {Promise<SiteAnswer>}
 */
export async function siteOpenDoor(ctx, env, path, req) {
  if (path === SITE_NEWS_PATH || path === SITE_STATUS_PATH) return siteFeedDoor(ctx, env, path, req);
  const block = addressBlock(req.address);
  if (path === SITE_HALLS_PATH || path === SITE_CHARACTER_PATH || path === SITE_CARD_PATH) {
    if (req.method !== 'GET') return answered({ error: 'method' });
    if (!siteFeedsOn(env)) return answered({ error: 'site-closed' });
    if (overAccountRate(`site:read:${block}`, ctx.nowS, SITE_READS_MAX, 60)) return answered({ error: 'rate' });
    if (path === SITE_HALLS_PATH) return { body: await siteHalls(ctx), maxAge: HALLS_KEPT_S };
    const who = await publicCharacter(ctx, req.query?.id);
    if (!who) return answered({ error: 'no-page' });
    return path === SITE_CARD_PATH ? { svg: shareCardSvg(who), maxAge: CHAR_KEPT_S } : { body: who, maxAge: CHAR_KEPT_S };
  }
  if (path === DISCORD_CALLBACK_PATH) {
    if (req.method !== 'GET') return answered({ error: 'method' });
    if (!discordLinkOn(env)) return answered({ error: 'discord-off' });
    // Each callback asks Discord with the application's secret, so it is counted where every isolate sees the count.
    if (overAccountRate(`site:${path}:${block}`, ctx.nowS, SITE_ASKS_MAX, 60) || (await overRate(ctx, `ip:${block}`, 60))) return answered({ error: 'rate' });
    return answered(await discordCallback(ctx, env, req.query ?? {}, req.origin ?? ''));
  }
  if (path === SITE_CONFIG_PATH) {
    return req.method === 'GET' ? { body: await siteConfigAnswer(env, ctx.subtle ?? crypto.subtle), maxAge: SITE_CONFIG_KEPT_S } : answered({ error: 'method' });
  }
  if (req.method !== 'POST') return answered({ error: 'method' });
  const body = req.body ?? {};
  if ((path === DEVICE_START_PATH || path === DEVICE_POLL_PATH) && !deviceOn(env)) return answered({ error: 'device-off' });
  if ((path === PASSKEY_LOGIN_START_PATH || path === PASSKEY_LOGIN_FINISH_PATH) && !passkeySite(env)) return answered({ error: 'passkeys-off' });
  if (path === BANNED_PATH && !appealsOn(env)) return answered({ error: 'appeals-off' });
  if (path === DISCORD_LOGIN_START_PATH && !discordSignInOn(env)) return answered({ error: 'discord-off' });
  if (path === PROOF_PATH || path === DEVICE_POLL_PATH) {
    if (overAccountRate(`site:${path}:${block}`, ctx.nowS, SITE_ASKS_MAX, 60)) return answered({ error: 'rate' });
    if (path === PROOF_PATH) return answered(await mintChallenge(ctx, env, req.address));
    // a poll that carries a ticket is the end of a sign-in with Discord
    return answered(body.ticket === undefined ? await devicePoll(ctx, body) : await discordLoginFinish(ctx, env, body));
  }
  if (await overRate(ctx, `ip:${block}`, 60)) return answered({ error: 'rate' });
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
  if (path === PUBLIC_CHARS_PATH) {
    if (!siteFeedsOn(env)) return answered({ error: 'site-closed' });
    return answered(body.character === undefined ? await publicCharsOf(ctx, player) : await setPublicChar(ctx, player, body));
  }
  if (path === GIFT_PATH) return answered(await redeemGift(ctx, env, player, body));
  if (path === PUSH_PATH) return answered(await pushDoor(ctx, env, player, body));
  if (path === DISCORD_LINK_PATH) return answered(body.ticket === undefined ? await discordLinkOf(ctx, env, player) : await discordLinkFinish(ctx, env, player, body));
  if (path === DISCORD_LINK_START_PATH) return answered(await discordLinkStart(ctx, env, player, body, req.origin ?? ''));
  if (path === DISCORD_UNLINK_PATH) return answered(await discordUnlink(ctx, env, player));
  if (path === STANDING_PATH) return answered(await standingOf(ctx, env, player));
  if (path === APPEAL_PATH) return answered(await fileAppeal(ctx, env, player, body));
  if (path === EXPORT_PATH) return answered(await exportAccount(ctx, env, player));
  if (path === DELETE_PATH) return answered(await requestErase(ctx, env, req.who, body));
  if (path === DELETE_CANCEL_PATH) return answered(await cancelErase(ctx, player));
  if (path === SESSION_CLOSE_PATH) {
    if (typeof body.sessionId !== 'string') return answered({ error: 'body' });
    const gone = await ctx.db.prepare('DELETE FROM sessions WHERE id = ? AND player_id = ?').bind(body.sessionId, player.id).run();
    return answered({ revoked: gone?.meta?.changes ?? 0, self: body.sessionId === session?.id });
  }
  return answered({ error: 'not-found' });
}

/** A way in an account holds beside its password, as the table and column that name the account. */
const WAYS_IN = Object.freeze([
  ['passkeys', 'player_id'],
  ['passkey_challenges', 'player_id'],
  ['auth_device_codes', 'player_id'],
  ['push_subs', 'player_id'],
  ['discord_oauth_links', 'player_id'],
]);

/** What the journal keeps for a linked Discord account that goes with the link: unsent letters and reminders. */
const LINK_LEAVES = Object.freeze([
  'DELETE FROM discord_notices WHERE sent_at IS NULL AND discord_id IN',
  'DELETE FROM discord_reminders WHERE discord_id IN',
]);

/**
 * The statements that take an account's other ways in, for the batch of the write that gave its row the password
 * `hash`: each is written only on a row that holds that hash, so the ways in go with that write or not at all.
 * `more` adds the caller's own, guarded the same way. `took` is handed what they answered, and `discordId` is then
 * the Discord account the link named, for its role.
 * @param {any} db @param {(id: string, hash: string, stands: string) => any[]} [more]
 */
function clearing(db, more = () => []) {
  /** @type {string|null} */
  let linked = null;
  const stands = 'EXISTS (SELECT 1 FROM players WHERE id = ?1 AND password = ?2)';
  return {
    statements: (/** @type {string} */ id, /** @type {string} */ hash) => [
      // these read the link to find the Discord account, so they go before it
      ...LINK_LEAVES.map((head) => db.prepare(`${head} (SELECT discord_id FROM discord_links WHERE player_id = ?1) AND ${stands}`).bind(id, hash)),
      db.prepare(`DELETE FROM discord_links WHERE player_id = ?1 AND ${stands} RETURNING discord_id`).bind(id, hash),
      ...WAYS_IN.map(([table, column]) => db.prepare(`DELETE FROM ${table} WHERE ${column} = ?1 AND ${stands}`).bind(id, hash)),
      ...more(id, hash, stands),
    ],
    took: (/** @type {any[]} */ results) => {
      linked = results?.[LINK_LEAVES.length]?.results?.[0]?.discord_id ?? null;
    },
    discordId: () => linked,
  };
}

/**
 * WHAT A RECOVERY TAKES WITH THE OLD PASSWORD. A recovery is how an owner takes an account back, so what its taker
 * could have left to come back in by goes: the passkeys, the Discord link and a link begun through the bot, an
 * approved device code, the browsers it is told on. The journal's letters not yet sent to that Discord account go
 * too. The statements are for the recovery's own batch (accounts.js `recover`).
 * @param {any} db
 */
export const recoveryClearing = (db) => clearing(db);

/**
 * WHAT A REGISTRATION TAKES FROM A GUEST'S ROW. The row becomes a named account in place, so nothing made on it
 * while it was a guest's may open the account: every way in but the new password goes, and every session of the row
 * but `keep`, the one that registers. The statements are for the registration's own batch (accounts.js `register`),
 * so the row is named and cleared, or neither. A copy of the registering session's own secret is that same session:
 * it goes only where the registration asks for a new secret (`rotate`).
 * @param {any} db @param {string} keep
 */
export const registerClearing = (db, keep) =>
  clearing(db, (id, hash, stands) => [db.prepare(`DELETE FROM sessions WHERE player_id = ?1 AND id != ?3 AND ${stands}`).bind(id, hash, keep)]);

/**
 * AFTER A RECOVERY OR A REGISTRATION: the linked member's role is taken back from the Discord account the write
 * unlinked. The write is done and its answer carries the owner's codes, so a failure here is logged and never
 * thrown. `when` says which write it followed, for the log.
 * @param {any} env @param {string|null} discordId @param {string} when @param {any} [fetchFn]
 */
async function roleTakenBack(env, discordId, when, fetchFn = (/** @type {string} */ url, /** @type {any} */ init) => globalThis.fetch(url, init)) {
  if (!discordId) return;
  try {
    await setLinkedRole(env, fetchFn, discordId, false);
  } catch (err) {
    console.error(`[site] the linked role was not taken back after a ${when}`, /** @type {any} */ (err)?.message ?? err);
  }
}
/** After a recovery. @param {any} env @param {string|null} discordId @param {any} [fetchFn] */
export const siteAfterRecover = (env, discordId, fetchFn) => roleTakenBack(env, discordId, 'recovery', fetchFn);
/** After a registration. @param {any} env @param {string|null} discordId @param {any} [fetchFn] */
export const siteAfterRegister = (env, discordId, fetchFn) => roleTakenBack(env, discordId, 'registration', fetchFn);

/**
 * AFTER SIGNING OUT EVERYWHERE. A browser the account is told on is a device too: its subscription goes with the
 * sessions. Never thrown: the sign-out is done. @param {{ db: any }} ctx @param {string} id
 */
export async function siteAfterSignOutAll(ctx, id) {
  try {
    await ctx.db.prepare('DELETE FROM push_subs WHERE player_id = ?').bind(id).run();
  } catch (err) {
    console.error('[site] the push subscriptions were not cleared at a sign-out everywhere', /** @type {any} */ (err)?.message ?? err);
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
  if (!switchOn(env, 'PASSWORD_PEPPER_SEAL')) return 0;
  usePeppers(env);
  const kid = currentPepperKid();
  if (!kid) {
    switchWarning('PASSWORD_PEPPER_SEAL', 'there is no PASSWORD_PEPPER secret to seal under');
    return 0;
  }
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
 * ONE FIRING OF THE SITE'S SCHEDULE: each part bounded, none stopping the next, and the sweeps about once an hour,
 * for each running copy of the service. Answers what moved. A part that fails is logged and the rest still run;
 * then the firing throws once, naming how many failed, so the schedule's own record says it did not go well.
 * @param {{ db: any, nowS: number, budget: () => boolean, subtle?: SubtleCrypto }} ctx @param {any} env @param {number} page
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
  let failed = 0;
  for (const part of parts) {
    if (!ctx.budget()) break;
    try {
      moved += Number(await part()) || 0;
    } catch (err) {
      failed += 1;
      console.warn('[site] a part of the firing failed', /** @type {any} */ (err)?.message ?? err);
    }
  }
  if (failed) throw new Error(`${failed} of the site firing's ${parts.length} parts failed (${moved} moved)`);
  return moved;
}
