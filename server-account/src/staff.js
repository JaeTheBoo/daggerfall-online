// @ts-check
// ═══════════════════════════════════════════════════════════════════
// STAFF-PANEL1 (2026-10-22: a staff admin panel, its own browser extension; design doc "Daggerfall Online Staff Panel: design",
// build step 1) - THE PANEL'S SIGN-IN, ITS SESSIONS, ITS ROLES AND ITS AUDIT LOG.
//
// ═══ THREE LOCKS ═══
//
// 1. The account's password, checked as the game's sign-in checks it (password.js).
// 2. A key only the staff member's own copy of the extension holds: an Ed25519 pair it made on their computer. The
//    private half never leaves it; the service keeps the public half (staff_keys) and checks a signature over the
//    handle and the second it was made (staffWords). A signature works once (`last_ts`) and only within STAFF_SIG_S
//    of the service's clock.
// 3. The roles, asked fresh on every request (titles.js): Admin is a developer, Moderator anyone canModerate lets in.
//    Where Discord signs players in, every role is a Discord role (titles.js): no handle list and no `staff_mod`
//    grants one, the password doors are shut (passwordDoorsShut), and each act asks the role anew.
//    Elsewhere an Admin may remove a Moderator the panel once added (`players.staff_mod`), never one the config names.
// A key is bound to the account AND the handle it was registered under, so a rename that hands a listed handle to
// another account (0134) hands it no way in. A key forgotten or cut is REVOKED, never deleted: its row stays, so it never
// signs in again and its spent seconds stay spent - an owner's config key too, which the config cannot bring back.
// THE EXTENSION'S CONTRACT: each sign-in signs a second later than the key's last (one a second at most), so a retry is a
// new signature, never the same one twice.
//
// ═══ WHY NOT THE GAME'S SESSION ════════════════════════════════════
//
// A game session lives a year in a browser's storage; the panel reads every player's private data. So the panel's
// session is its own (staff_sessions, header `x-staff-session`): 30 minutes idle - a poll is not the staff member -
// and 8 hours at most. A game secret opens no staff door and a staff token opens no game door.
//
// ═══ HOW A KEY IS REGISTERED ═══════════════════════════════════════
//
// An owner (OWNER_HANDLES, mob and Latty) mints a one-time invite (24 h) for a staff member; the member's extension
// signs in with the password and the invite and registers its key, proving it holds the private half. An owner's own
// first key is named in the config (OWNER_KEYS) - a public key, safe in a public repository - so the first owner needs
// nobody to invite them and nobody has to set a secret in Cloudflare. With OWNER_KEYS empty nobody can sign in at all: unconfigured is shut, never open.
//
// ═══ WHAT IS REFUSED, AND HOW ══════════════════════════════════════
//
// Every refused sign-in is the same word, `staff-login`. Tries are bounded per address (STAFF_IP_MAX) and per handle
// from one address (STAFF_TRY_MAX), never per handle alone - a lockout keyed on the handle is a button anyone can press
// to shut a staff member out. A refusal where exactly one of the password and the key was right is written to the audit
// log, because that is somebody holding a staff member's password, or their key: the two an owner must hear about. That
// row is written off the answer's path (the Worker's waitUntil, `ctx.later`): awaited, a right password cost one more
// write than a wrong one - a clock to guess a password by, from as many addresses as an attacker holds.
import { verifyPassword, mintRecoveryCode, canonicalCode } from './password.js';
import { mintId, mintSecret, hashSecret, displayName, overRate, clearRate, overAccountRate } from './accounts.js';
import { isDeveloper, canModerate, developerHandles, moderatorHandles, powerList, staffSuspended, tierList, MOD_TIERS, discordGivesPowers } from './titles.js';
import { isBanned, pushLaw, staffCutOrder } from './sanctions.js';
import { staffCases, CASE_ROUTES } from './staffCases.js';
import { staffDesk, DESK_ROUTES } from './staffDesk.js';   // STAFF-PANEL3-DESK: notes, the watchlist, your settings, and the Admins' notice, scorecard and reported notes
import { staffPlayers, PLAYER_ROUTES } from './staffPlayers.js';
import { staffStatus, STATUS_ROUTES } from './staffStatus.js';   // STAFF-PANEL6-STATUS: server status, its limits, Home
import { staffRealm, REALM_ROUTES } from './staffRealm.js';
import { staffCharacters, CHARACTER_ROUTES } from './staffCharacters.js';   // the staff page's Characters tab: Admins'
import { staffCharacterTransfer, CHARACTER_TRANSFER_ROUTES } from './staffCharacterTransfer.js';
import { staffAurum, AURUM_GIVE_ROUTES } from './staffAurum.js';
import { staffChat, CHAT_ROUTES, CHAT_STATUS } from './staffChat.js';
import { staffConfig, CONFIG_ROUTES, CONFIG_STATUS } from './staffConfig.js';   // the staff page's Settings: every setting the servers take at run time - Admins'   // the staff page's chat box: World chat read, a red line said - Admins'
import { staffCensus, CENSUS_ROUTES } from './staffCensus.js';   // STAFF-PANEL4-CENSUS: the item and gold census, the contested pieces
import { staffEconomy, ECON_ROUTES } from './staffEconomy.js';   // STAFF-PANEL3-ECON: market and trades, node activity, economy
import { staffFollow, FOLLOW_ROUTES } from './staffFollow.js';   // STAFF-PANEL5-FOLLOW: a follow token, minted and written down
import { staffMessage, MESSAGE_ROUTES } from './staffMessage.js';
import { staffEvents, EVENT_ROUTES, EVENT_STATUS } from './staffEvents.js';   // STAFF-EVENT: staff events (Admins)
import { staffNet, NET_ROUTES } from './staffNet.js';   // STAFF-PANEL5-FEEDS: Network bursts
import { staffMonsters, MONSTER_ROUTES } from './staffMonsters.js';   // STAFF-PANEL5-FEEDS: Monster watch
import { staffReactions, REACTION_ROUTES } from './staffReactions.js';   // STAFF-PANEL5-FEEDS: the bot check
import { staffHidden, HIDDEN_ROUTES, hiddenEnd, hiddenSubOf } from './staffHidden.js';   // STAFF-PANEL5-HIDDEN: Hide me, and the mark's end
import { signingKey } from './signing.js';
import { mintHideOrder, ID_RE } from '../../src/net/identityToken.js';   // STAFF-PANEL5-CUT-FIX: a cut's hide orders
import { staffClaude, CLAUDE_ROUTES } from './staffClaude.js';   // Claude's suggestions
import { staffOrder, staffOrderKeys, ORDER_PATH, ORDER_KEY_ROUTES } from './staffOrder.js';
import { staffDiscordDoor, STAFF_DISCORD_ROUTES } from './staffDiscordDoor.js';   // the staff site's own sign-in through Discord   // an order signed outside the panel, and the keys that sign it
import { claudeHandle } from './claudeStaff.js';
import { staffFreeze, FREEZE_ROUTES, FREEZE_STATUS } from './staffFreeze.js';   // STAFF-PANEL5-FREEZE
import { staffSettlement, SETTLEMENT_ROUTES } from './staffSettlement.js';
import { staffBestiary, BESTIARY_ROUTES } from './staffBestiary.js';
import { staffGatherTables, GATHER_TABLES_ROUTES, GATHER_SAVE_BODY_MAX } from './staffGatherTables.js';
import { discordLoginOf, discordGate, STAFF_DISCORD_FRESH_S } from './discordLogin.js';
import { staffDoorAccess, staffGrantOpens, actAsGranted, answerForGrants } from './staffAccess.js';

/** The header a staff session rides in - never `authorization`, which is the game's. */
export const STAFF_SESSION_HEADER = 'x-staff-session';
/** The `pub` of a key row the staff site's Discord sign-in made (staffDiscordDoor.js): no key, so no signature opens it. */
export const DISCORD_DOOR_KEY_PREFIX = 'discord-door:';
/** The game door's, retired: a game session opened staff sessions on these rows, and none of them stands now. */
const RETIRED_DOOR_KEY_PREFIX = 'game-door:';
const keyOf = (/** @type {any} */ row) => (typeof row?.k_pub === 'string' ? row.k_pub : '');
/** Whether a session rides the Discord door's key row: such a session is an Admin's or a staff position's alone, asked
 *  on every request. */
const doorSession = (/** @type {any} */ row) => keyOf(row).startsWith(DISCORD_DOOR_KEY_PREFIX);

/**
 * Who a session's member is to the staff doors: `{ role, positions, grants }`, or null for no one. A Discord door
 * session is an Admin's (every grant) or a staff position's (`role` 'staff', its grants: staffAccess.js). Any other
 * session's role is the lists' (staffRole), with no grants list: the role alone decides there.
 * @param {any} row the session's account, or the account itself @param {any} env
 * @returns {{ role: string, positions: string[], grants: string[] | null } | null}
 */
function memberAccess(row, env) {
  if (doorSession(row)) return staffDoorAccess(row, env);
  const role = staffRole(row, env);
  return role ? { role, positions: [], grants: null } : null;
}
/** A session dies after this long without a staff member's own act (a poll does not count - `poll: true`). */
export const STAFF_IDLE_S = 30 * 60;
/** ...and this long after it opened, acts or not. */
export const STAFF_MAX_S = 8 * 60 * 60;
/** STAFF-PANEL5-CUT-FIX: how far back a cut reads the audit log for the hidden subjects its member was minted tokens for.
 *  shortcut: a hidden socket open longer than this on a token minted before it is missed; upgrade when the relay asks a
 *  hidden socket's session again after its hello. */
export const CUT_HIDDEN_S = 24 * 60 * 60;
/** The most hidden subjects one cut orders closed (two a staff session: its Hide me game's and its follow eye's). */
const CUT_SUBS_MAX = 50;
/** How stale `last_act` may grow before an act writes it again (one write a minute at most). */
export const STAFF_TOUCH_S = 60;
/** How far a signature's second may stand from the service's clock, either way. */
export const STAFF_SIG_S = 5 * 60;
/** Extension keys one staff account may hold - a computer each. */
export const STAFF_KEYS_MAX = 5;
/** An owner's invite lasts this long. */
export const STAFF_INVITE_S = 24 * 60 * 60;
/** Sign-in tries: per address, and per handle from one address. */
export const STAFF_IP_MAX = 30;
export const STAFF_TRY_MAX = 5;
export const STAFF_TRY_WINDOW_S = 15 * 60;
/** Requests a staff session may make a minute, counted in the isolate's memory as a game session's are. */
export const STAFF_RATE_MAX = 120;
/** Audit rows one read returns at most. */
export const STAFF_AUDIT_PAGE = 100;
/** How long the audit log keeps a row - past it the hourly job deletes it
 *  (cron.js staff-audit); inside it nobody can (migration 0144's trigger, an hour short of this for the two clocks). */
export const STAFF_AUDIT_KEEP_S = 30 * 24 * 60 * 60;
/** A read of the audit log, the team or the moderators is written once in this, a member and a view, whatever its page
 *  (a review of the PR: every read, and every page of one, was a row). */
export const STAFF_READ_ROW_S = 10 * 60;

/** How old Discord's word on the role may be when an act runs. A minute, so a run of acts asks Discord once: asked
 *  for a member's roles a few times in a few seconds, Discord stops answering for a while. */
export const STAFF_ACT_FRESH_S = 60;
/** The staff page's own renewal (STAFF_RENEW_PATH, every few minutes while it is open): Discord's word is asked again
 *  once it is this old, so it never reaches STAFF_DISCORD_FRESH_S while the page is open. */
export const STAFF_RENEW_PATH = '/v1/staff/renew';
export const STAFF_RENEW_AT_S = 10 * 60;
/** The staff doors whose body may be larger than the service's usual cap: a Gathering save carries whole tables. */
export const STAFF_BODY_MAX = Object.freeze({ '/v1/staff/gather-tables/save': GATHER_SAVE_BODY_MAX });
/** The doors every member's session opens, whatever their grants: who they are, the page's renewal, and signing out. */
const MEMBER_DOORS = Object.freeze(new Set(['/v1/staff/me', STAFF_RENEW_PATH, '/v1/staff/logout']));
/** The staff doors that only read. Every other door acts, and an act asks Discord's word on the role first. */
export const STAFF_READ_ROUTES = Object.freeze(new Set([
  STAFF_RENEW_PATH, '/v1/staff/me', '/v1/staff/keys', '/v1/staff/team', '/v1/staff/mods', '/v1/staff/audit',
  '/v1/staff/cases', '/v1/staff/case', '/v1/staff/strikes', '/v1/staff/struck', '/v1/staff/banned',
  '/v1/staff/notes', '/v1/staff/watch', '/v1/staff/watch/events', '/v1/staff/settings', '/v1/staff/ai-score',
  '/v1/staff/board/reported', '/v1/staff/market/reported', '/v1/staff/players', '/v1/staff/player', '/v1/staff/player/devices',
  '/v1/staff/status', '/v1/staff/home', '/v1/staff/limits', '/v1/staff/trade-holds', '/v1/staff/findings', '/v1/staff/gains',
  '/v1/staff/evidence', '/v1/staff/item/catalogue', '/v1/staff/characters', '/v1/staff/character', '/v1/staff/character/trends',
  '/v1/staff/character/items', '/v1/staff/character/holds', '/v1/staff/chat/world', '/v1/staff/config', '/v1/staff/census', '/v1/staff/census/find',
  '/v1/staff/census/jumps', '/v1/staff/contested', '/v1/staff/contested/piece', '/v1/staff/econ/stream', '/v1/staff/econ/harvests',
  '/v1/staff/econ/economy', '/v1/staff/econ/guilds', '/v1/staff/econ/shop', '/v1/staff/messages', '/v1/staff/events', '/v1/staff/net',
  '/v1/staff/monsters', '/v1/staff/reactions', '/v1/staff/claude/list', '/v1/staff/claude/digest', '/v1/staff/order-key/list',
  '/v1/staff/freezes', '/v1/staff/chat', '/v1/staff/chats', '/v1/staff/settlement/find', '/v1/staff/settlement', '/v1/staff/bestiary',
  '/v1/staff/gather-tables', '/v1/staff/gather-tables/version',
]));
/** The doors that only show their act until it is sent with `confirm: true`. */
const STAFF_PREVIEW_ROUTES = Object.freeze(new Set(['/v1/staff/rollback', '/v1/staff/item/purge-dupes', '/v1/staff/item/take',
  '/v1/staff/item/revoke', '/v1/staff/item/give', '/v1/staff/character/transfer', '/v1/staff/aurum/give']));
/**
 * Whether a staff request acts, so Discord must confirm the role as it runs. A door no list names acts, so a new door
 * is checked until it is listed as a read. @param {string} path @param {any} body
 */
export const staffActs = (path, body) =>
  path !== '/v1/staff/logout' && !STAFF_READ_ROUTES.has(path) && !(STAFF_PREVIEW_ROUTES.has(path) && body?.confirm !== true);

/** What an extension signs: what it is doing ('login' or 'enroll'), the handle, and the second it signed at. */
export const staffWords = (/** @type {'login'|'enroll'} */ what, /** @type {string} */ lc, /** @type {number} */ ts) => `dfo-staff:v1:${what}:${lc}:${ts}`;

/** What each refusal answers. */
export const STAFF_STATUS = Object.freeze({
  'staff-login': 401, 'staff-session': 401, 'staff-owner': 403, 'staff-admin': 403, 'no-staff': 404, 'no-key': 404, 'no-player': 404,
  'staff-self': 409, 'staff-keys-full': 409, 'staff-already': 409, 'staff-banned': 409, 'staff-config': 409, 'rate': 429, 'body': 400,
  // STAFF-PANEL2 (staffCases.js): a case another member holds, a Moderator's second case, and the game's own moderation words
  'staff-claimed': 409, 'staff-one-case': 409, 'no-case': 404, 'not-moderator': 403, protected: 403, ambiguous: 409, 'bad-minutes': 400,
  'bad-days': 400, 'not-banned': 409, 'not-found': 404,
  // STAFF-PANEL3-DESK (staffDesk.js): a watchlist full, a player not on it, a board note gone
  'watch-full': 409, 'not-watched': 404, 'no-note': 404, 'note-text': 400, 'settings-bad': 400, 'bad-act': 400, 'bad-notice-days': 400, 'board-rid': 400,
  // STAFF-PANEL3-PLAYERS (staffPlayers.js): a rename refused - not a name the game takes, the name it has, a role or title
  // list's, another account's, or moved under the act - and an account with no handle or no such character
  'rename-bad': 400, 'rename-same': 409, 'rename-listed': 409, 'rename-taken': 409, 'rename-moved': 409, 'no-handle': 409, 'no-character': 404,
  // STAFF-PANEL3-REALM (staffRealm.js): the review's own words (index.js REVIEW_STATUS), the market's, and the panel's - a
  // note or a reason not given, a Roll back waiting on a kept removal, a piece not where the panel saw it, a contested
  // piece whose trail was not checked, a removal not kept (or past its 30 days)
  'not-developer': 403, 'no-realm-character': 404, 'no-clean': 409, 'service-moved': 409, dead: 409, 'repair-no-faction': 409, 'repair-not-set': 409,
  seq: 409, 'mend-not-negative': 409, 'mend-moved': 409, 'repair-ticket': 409, 'no-data': 409, 'no-storage': 503, 'market-gone': 409, 'bad-listing': 400,
  'staff-note': 400, 'staff-reason': 400, 'staff-remove-pending': 409, 'staff-no-piece': 409, 'staff-trail': 409, 'staff-evidence': 404, 'staff-evidence-gone': 409,
  'no-dupes': 409,   // STAFF-PURGE-DUPES: this character has no copy marks to destroy
  // the Characters tab (staffCharacters.js): an amount out of bounds, a purse with no gold, an account with no silver
  'bad-amount': 400, 'no-gold': 409, 'marks-none': 409, 'marks-moved': 409,
  // a character's Transfer (staffCharacterTransfer.js): each reason it waits or cannot move to that account
  'transfer-same': 409, 'transfer-guest': 409, 'transfer-banned': 409, 'too-many-characters': 409, 'transfer-lineage': 409,
  'transfer-origin': 409, 'transfer-union': 409, 'trade-open': 409, 'realm-market-open': 409, 'home-vendor-stocked': 409,
  'home-offer-open': 409, 'cards-held': 409, 'transfer-conflict': 409,
  // Aurum given to an account (staffAurum.js): a guest's, and a gift past the most one gives or a balance holds
  'aurum-guest': 409, 'aurum-most': 400,
  // the Gathering tab (staffGatherTables.js): tables out of bounds, tables the newest version holds already, no such version
  'gather-tables-bad': 400, 'gather-tables-same': 409, 'no-gather-version': 404,
  // STAFF-SET-BANK (net/repairLaw.js applyBankSet): a record that keeps no Empire account, and a bank not the total staff read
  'bank-none': 409, 'bank-moved': 409,
  // GUILD-LETTER-FIX (net/repairLaw.js applyGuildLetter): a member already, the initiation quest still held, a letter on
  // its way, no letter to call off
  'letter-member': 409, 'letter-quest': 409, 'letter-pending': 409, 'letter-none': 409,
  // STAFF-GIVE (staffGive.js): a template, group, material or count the item list does not take; an enchantment the item
  // maker does not cost, or too many; a gift the item law would find
  'staff-item-template': 400, 'staff-item-enchant': 400, 'staff-item-unlawful': 409,
  // STAFF-PANEL4-CENSUS (staffCensus.js): a contested piece that is not there, and a kind no save tallies (Marks' jumps)
  'no-piece': 404, 'census-no-tally': 400,
  // STAFF-PANEL2-FIX (safety.js modAct): a case another act took or closed, a spawn case a Moderator asked for, an Admin's
  // sanction a Moderator would lift, a press with no one-time id, and a cut member an Admin would add back
  'case-acted': 409, 'case-closed': 409, 'admin-sanction': 403, 'bad-click': 400, 'staff-suspended': 409,
  'no-signing-key': 503,   // STAFF-PANEL5-FOLLOW (staffFollow.js): a service with no key mints no follow token
  'staff-session-lapsed': 409,   // STAFF-PANEL5-HIDDEN-R2 (staffHidden.js hiddenToken): the game's mint, its hiding lapsed - /v1/auth/token's 409
  // STAFF-PANEL5-MESSAGE (staffMessage.js): a message past 200 characters, and a second inside a staff member's 5 seconds
  'staff-message-long': 400, 'staff-message-rate': 429,
  // STAFF-PANEL5-FEEDS (staffMonsters.js): a Flag whose spawn case did not open
  'flag-failed': 500,
  // Claude (staffClaude.js): a suggestion already decided, or not there; an order key refused (staffOrder.js)
  'no-suggestion': 404, 'suggestion-decided': 409, 'order-keys-full': 409, 'order-key-bad': 400,
  ...EVENT_STATUS,   // STAFF-EVENT (staffEvents.js): an event the law refuses, a full book, one ended, a relay that did not answer
  ...CHAT_STATUS,
  ...CONFIG_STATUS,   // the staff page's Settings (staffConfig.js): a setting no group names, a value its law will not read, a relay that did not answer   // the staff page's chat box (staffChat.js): words that are none or too many, a relay that did not take the order
  ...FREEZE_STATUS,   // STAFF-PANEL5-FREEZE (staffFreeze.js): a freeze's and the staff chat's own words
  // where Discord signs players in (staffDiscordRefusal): no Discord account behind the member, or its word gone stale
  'discord-only': 403, 'discord-again': 403,
  'discord-wait': 503,   // Discord did not answer the renewal (a rate limit, an outage): the kept token waits a minute
  'staff-grant': 403,   // a staff position's member at a door none of their grants opens (staffAccess.js)
  'bad-board': 400,   // the staff page's Settlements (staffSettlement.js): no town's board has that map id
  // the staff's measure (staffMetrics.js): a read's span, step, keys, size, kinds, filter, page or cursor refused, and a
  // home's batch refused at the vault's door, which vault.js VAULT_STATUS answers the same
  span: 400, step: 400, keys: 400, 'too-many-points': 400, 'too-many-keys': 400, kinds: 400, filter: 400, limit: 400,
  before: 400, 'metrics-shape': 400,
  // the staff site's Discord sign-in (staffDiscordDoor.js): Discord's own words, and a sign-in that ran out
  'discord-state': 404, 'discord-declined': 403, 'discord-member': 403, 'discord-role': 403, 'discord-down': 502,
});

/**
 * Where Discord signs players in (discordLogin.js), whether this staff member's own account may act: null, or the
 * game's own refusal (`discord-only`, `discord-again`), or `discord-wait` where Discord did not answer and the kept
 * token waits to be asked again. Each staff door asks it here, holding Discord's word to STAFF_DISCORD_FRESH_S; an
 * act (`act`) to STAFF_ACT_FRESH_S, and the page's renewal to its own `freshS`. A word renewed here is written onto
 * `player` too (its `discord_admin` and `discord_staff`), so the request that renewed it reads the role anew.
 * @param {any} ctx @param {any} env @param {{ id: string, discord_admin?: number, discord_staff?: string }} player @param {{ act?: boolean, freshS?: number }} [how]
 */
export async function staffDiscordRefusal(ctx, env, player, { act = false, freshS = undefined } = {}) {
  const discord = discordLoginOf(env);
  if (!discord) return null;
  const held = freshS ?? (act ? STAFF_ACT_FRESH_S : STAFF_DISCORD_FRESH_S);
  const staffWord = { ...discord, freshS: Math.min(discord.freshS, held) };
  const link = await ctx.db.prepare('SELECT checked_at FROM discord_signins WHERE player = ?').bind(player.id).first();
  if (link && link.checked_at + staffWord.freshS >= ctx.nowS) return null;
  const refusal = await discordGate(ctx, staffWord, player);
  if (refusal?.error === 'discord-again') {
    // a token still kept, held off after Discord did not answer, is a wait; a token gone is a sign-in again
    const kept = await (ctx.primary ?? ctx.db).prepare('SELECT refresh IS NOT NULL AS kept, renew_after FROM discord_signins WHERE player = ?').bind(player.id).first();
    if (kept?.kept === 1 && Number(kept.renew_after) > ctx.nowS) return { error: 'discord-wait' };
  }
  if (refusal) return refusal;
  const now = await (ctx.primary ?? ctx.db).prepare('SELECT discord_admin, discord_staff FROM players WHERE id = ?').bind(player.id).first();
  player.discord_admin = now?.discord_admin ?? 0;
  player.discord_staff = now?.discord_staff ?? '';
  return null;
}

const enc = new TextEncoder();
const unb64 = (/** @type {unknown} */ s) => {
  if (typeof s !== 'string' || !/^[\w-]+$/.test(s)) return null;
  try { return Uint8Array.from(atob(s.replace(/-/g, '+').replace(/_/g, '/')), (c) => c.charCodeAt(0)); } catch { return null; }
};

/** 'admin', 'moderator' or null - asked of the lists, fresh. @param {any} player @param {any} env */
export function staffRole(player, env) {
  if (typeof player?.handle !== 'string' || !player.handle) return null;
  if (isDeveloper(player, env)) return 'admin';
  return canModerate(player, env) ? 'moderator' : null;
}
/** An owner: staff, and on OWNER_HANDLES. @param {any} player @param {any} env */
export const isOwner = (player, env) => !!staffRole(player, env) && powerList(env, 'OWNER_HANDLES').has(String(player.handle).toLowerCase());

/** OWNER_KEYS, read: `handle:publicKey` pairs, the key raw Ed25519 in base64url. @param {any} env */
export function ownerKeys(env) {
  const out = new Map();
  for (const pair of String(env?.OWNER_KEYS ?? '').split(',')) {
    const [h, k] = pair.split(':').map((x) => x.trim());
    if (h && k) out.set(h.toLowerCase(), k);
  }
  return out;
}
/** Whether `pub` is this owner's key in the config - the only way a config key stands. @param {any} player @param {any} env @param {unknown} pub */
export const configKey = (player, env, pub) => typeof pub === 'string' && isOwner(player, env) && ownerKeys(env).get(String(player.handle).toLowerCase()) === pub;

/** Every handle a role list names - the team an owner manages. @param {any} env */
function staffHandles(env) {
  const all = new Set([...developerHandles(env), ...moderatorHandles(env)]);
  for (const t of MOD_TIERS) for (const h of tierList(/** @type {any} */ (t), env)) all.add(h);
  return [...all];
}

/** ONE AUDIT ROW, as a statement for the batch it belongs to. `detail` is a small object, kept as JSON. `outcome` ok,
 *  denied (a role's door refused it) or failed (it changed nothing) - a review of the PR: a failed act read as done. `okIf`
 *  an EXISTS the batch's own next statement changes a row by, asked ahead of it in the same transaction - ok when it holds,
 *  failed when not. `onceIn` seconds: written only when this member wrote no row of this kind, about this target with this
 *  detail, in them (the fourth review of the PR: keyed on the member alone, a second member's read, or another view of
 *  the log, inside one member's window left no trace).
 *  @param {any} db @param {number} nowS
 *  @param {{ actor?: any, role?: string|null, act: string, target?: string|null, detail?: object|null, keyId?: string|null, outcome?: 'ok'|'denied'|'failed', okIf?: { sql: string, args: unknown[] }|null, onceIn?: number }} row */
export const auditStatement = (db, nowS, { actor = null, role = null, act, target = null, detail = null, keyId = null, outcome = 'ok', okIf = null, onceIn = 0 }) => {
  const said = detail ? JSON.stringify(detail) : null;
  return db.prepare(`INSERT INTO staff_audit (at, actor, actor_name, role, act, target, detail, key_id, outcome) SELECT ?, ?, ?, ?, ?, ?, ?, ?, ${okIf ? `CASE WHEN ${okIf.sql} THEN 'ok' ELSE 'failed' END` : '?'}${onceIn ? ' WHERE NOT EXISTS (SELECT 1 FROM staff_audit WHERE actor = ? AND act = ? AND target IS ? AND detail IS ? AND at > ?)' : ''}`)
    .bind(nowS, actor?.id ?? null, actor ? displayName(actor) : null, role, act, target, said, keyId,
      ...(okIf ? okIf.args : [outcome]), ...(onceIn ? [actor?.id ?? null, act, target, said, nowS - onceIn] : []));
};

/** The handle a body names, folded as the lists fold it. @param {unknown} h */
const handleLc = (h) => (typeof h === 'string' ? h.trim().toLowerCase().slice(0, 64) : '');

/**
 * Whether the body's `sig` is `pub`'s signature over staffWords(what, lc, ts), `ts` within STAFF_SIG_S of now.
 * @param {SubtleCrypto} subtle @param {any} body @param {'login'|'enroll'} what @param {string} lc @param {number} nowS
 */
async function signed(subtle, body, what, lc, nowS) {
  const pub = unb64(body.pub); const sig = unb64(body.sig);
  if (pub?.length !== 32 || sig?.length !== 64 || !Number.isSafeInteger(body.ts) || Math.abs(body.ts - nowS) > STAFF_SIG_S) return false;
  try {
    const key = await subtle.importKey('raw', pub, { name: 'Ed25519' }, false, ['verify']);
    return await subtle.verify({ name: 'Ed25519' }, key, sig, enc.encode(staffWords(what, lc, body.ts)));
  } catch { return false; }
}

/**
 * THE PASSWORD STEP both open doors share: the tries counted, the account read, the password derived whether or not
 * the handle exists (a handle nobody holds costs what a wrong password costs - accounts.js login), and the role asked.
 * @param {any} ctx @param {any} env @param {any} body @param {string} ip
 */
async function passwordStep(ctx, env, body, ip) {
  const { db, subtle } = ctx;
  const lc = handleLc(body.handle);
  if (await overRate(ctx, `staffip:${ip}`, STAFF_IP_MAX, STAFF_TRY_WINDOW_S)) return { error: 'rate' };
  if (lc && await overRate(ctx, `stafftry:${lc}:${ip}`, STAFF_TRY_MAX, STAFF_TRY_WINDOW_S)) return { error: 'rate' };
  // Claude's own account is never signed in to the panel, by any key or invite: it only writes
  if (lc && lc === claudeHandle(env).toLowerCase()) return { error: 'staff-login' };
  const player = lc ? await db.prepare('SELECT * FROM players WHERE handle_lc = ?').bind(lc).first() : null;
  const ok = await verifyPassword(body.password, player?.password ?? null, { subtle });
  return { player, role: staffRole(player, env), lc, ok };
}

/** A refused sign-in: written down when exactly one of the password and the key was right (somebody holds the other),
 *  or the account is banned; the same word either way. */
export async function refused(/** @type {any} */ ctx, /** @type {any} */ player, /** @type {string|null} */ role, /** @type {string|null} */ why) {
  if (why) {
    const write = auditStatement(ctx.db, ctx.nowS, { actor: player, role, act: 'login-refused', detail: { why }, outcome: 'denied' }).run();
    if (typeof ctx.later === 'function') ctx.later(write.catch(() => {})); else await write;
  }
  return { error: 'staff-login' };
}

/**
 * Whether the password doors (login and enrol) are shut: where Discord signs players in, a staff session comes from
 * the staff site's Discord door alone, so no password, copied key or account flag opens one. @param {any} env
 */
export const passwordDoorsShut = (env) => discordGivesPowers(env);

/**
 * POST /v1/staff/login { handle, password, pub, ts, sig }
 *   -> { session, role, handle, owner, idleS, expiresAt, keyId }
 * `pub` the extension's public key, `sig` its signature over staffWords('login', handle, ts).
 */
export async function staffLogin(ctx, env, /** @type {any} */ body, /** @type {string} */ ip) {
  if (passwordDoorsShut(env)) return { error: 'discord-only' };
  const p = await passwordStep(ctx, env, body, ip);
  if ('error' in p) return p;
  const { player, role, lc, ok } = p;
  if (!player || !role) return { error: 'staff-login' };
  const { db, rand, nowS } = ctx;
  // the key the body names: one registered to this account under this handle and not revoked (a config key's only while
  // the config names it), or this owner's config key the first time - a key with no row at all, so one revoked, or bound
  // to another account, never comes back
  const any = typeof body.pub === 'string' ? await db.prepare('SELECT * FROM staff_keys WHERE pub = ?').bind(body.pub).first() : null;
  const inConfig = configKey(player, env, body.pub);
  let row = any && !any.revoked_at && any.player_id === player.id && any.handle_lc === lc && (!any.cfg || inConfig) ? any : null;
  const fromConfig = !any && inConfig;
  const keyOk = (!!row || fromConfig) && await signed(ctx.subtle, body, 'login', lc, nowS);
  if (!ok || !keyOk) return refused(ctx, player, role, ok === keyOk ? null : ok ? 'key' : 'password');
  if (isBanned(player, nowS)) return refused(ctx, player, role, 'banned');
  // asked only once the password and the key are right, so this refusal tells a stranger nothing
  const discordNo = await staffDiscordRefusal(ctx, env, player);
  if (discordNo) return discordNo;
  if (fromConfig) {
    // the owner's config key gets its row the first time it is used, so its signatures are spent as every key's are
    await db.prepare(`INSERT INTO staff_keys (id, player_id, handle_lc, pub, label, created_at, last_ts, cfg) VALUES (?, ?, ?, ?, 'owner key (config)', ?, 0, 1)
      ON CONFLICT(pub) DO NOTHING`).bind(mintId(rand), player.id, lc, body.pub, nowS).run();
    row = await db.prepare('SELECT * FROM staff_keys WHERE pub = ? AND player_id = ? AND handle_lc = ? AND revoked_at IS NULL').bind(body.pub, player.id, lc).first();
    if (!row) return refused(ctx, player, role, 'key');
  }
  // the second taken in the same statement that checks it is newer - a signature replayed, or two racing, one gets in
  const took = await db.prepare('UPDATE staff_keys SET last_ts = ?, last_used = ? WHERE id = ? AND last_ts < ?').bind(body.ts, nowS, row.id, body.ts).run();
  if (!took.meta.changes) return refused(ctx, player, role, 'replayed');
  await clearRate(ctx, `stafftry:${lc}:${ip}`);
  return openStaff(ctx, env, player, role, { keyId: row.id, act: 'login' });
}

/**
 * POST /v1/staff/enroll { handle, password, invite, pub, ts, sig, label? } -> /v1/staff/login's answer
 * A new extension's key registered with an owner's invite - `sig` over staffWords('enroll', handle, ts) proves the
 * extension holds its private half - and a session opened. The invite is spent.
 */
export async function staffEnroll(ctx, env, /** @type {any} */ body, /** @type {string} */ ip) {
  if (passwordDoorsShut(env)) return { error: 'discord-only' };
  const p = await passwordStep(ctx, env, body, ip);
  if ('error' in p) return p;
  const { player, role, lc, ok } = p;
  if (!player || !role) return { error: 'staff-login' };
  const { db, rand, subtle, nowS } = ctx;
  const canon = canonicalCode(body.invite);
  const invite = canon ? await db.prepare('SELECT * FROM staff_invites WHERE code_hash = ? AND player_id = ? AND expires_at > ?')
    .bind(await hashSecret(canon, { subtle }), player.id, nowS).first() : null;
  const keyOk = await signed(subtle, body, 'enroll', lc, nowS);
  if (!ok || !invite || !keyOk) return refused(ctx, player, role, ok && invite ? 'key' : ok ? 'invite' : invite ? 'password' : null);
  if (isBanned(player, nowS)) return refused(ctx, player, role, 'banned');
  // asked before the invite is spent, so a member who signs in through Discord first can still use it
  const discordNo = await staffDiscordRefusal(ctx, env, player);
  if (discordNo) return discordNo;
  const held = await db.prepare('SELECT COUNT(*) AS n FROM staff_keys WHERE player_id = ? AND revoked_at IS NULL').bind(player.id).first();
  if ((held?.n ?? 0) >= STAFF_KEYS_MAX) return { error: 'staff-keys-full' };
  // the invite spent FIRST, and only one spend wins - two enrolments racing on one invite register one key, not two
  const spent = await db.prepare('DELETE FROM staff_invites WHERE code_hash = ? AND player_id = ? AND expires_at > ?').bind(invite.code_hash, player.id, nowS).run();
  if (!spent.meta.changes) return refused(ctx, player, role, 'invite-spent');
  const keyId = mintId(rand);
  const made = await db.prepare(`INSERT INTO staff_keys (id, player_id, handle_lc, pub, label, created_at, last_ts, last_used) VALUES (?, ?, ?, ?, ?, ?, ?, ?)
    ON CONFLICT(pub) DO NOTHING`).bind(keyId, player.id, lc, body.pub, typeof body.label === 'string' ? body.label.slice(0, 64) : null, nowS, body.ts, nowS).run();
  if (!made.meta.changes) return refused(ctx, player, role, 'key-taken');
  await clearRate(ctx, `stafftry:${lc}:${ip}`);
  return openStaff(ctx, env, player, role, { keyId, act: 'enrolled', detail: { by: invite.by_id } });
}

/**
 * A session opened, with its audit row, in one batch. `access` is what the staff site's Discord door opened
 * (staffAccess.js staffDoorAccess): its positions and grants ride the answer, and a position's row names them.
 */
export async function openStaff(/** @type {any} */ ctx, /** @type {any} */ env, /** @type {any} */ player, /** @type {string} */ role,
  /** @type {{ keyId: string, act: string, detail?: object|null, access?: { positions: string[], grants: string[] } | null }} */ { keyId, act, detail = null, access = null }) {
  const { db, subtle, rand, nowS } = ctx;
  const token = mintSecret(rand);
  const positions = access?.positions ?? [];
  await db.batch([
    db.prepare('DELETE FROM staff_sessions WHERE player_id = ? AND (expires_at <= ? OR last_act <= ?)').bind(player.id, nowS, nowS - STAFF_IDLE_S),
    db.prepare('INSERT INTO staff_sessions (token_hash, player_id, key_id, created_at, last_act, expires_at) VALUES (?, ?, ?, ?, ?, ?)')
      .bind(await hashSecret(token, { subtle }), player.id, keyId, nowS, nowS, nowS + STAFF_MAX_S),
    auditStatement(db, nowS, { actor: player, role: auditRoleOf(role, positions), act, detail, keyId }),
  ]);
  return { session: token, role, positions, grants: access?.grants ?? null, handle: player.handle, owner: isOwner(player, env), idleS: STAFF_IDLE_S, expiresAt: nowS + STAFF_MAX_S, keyId };
}

/** The role an audit row names: a staff position's member by their positions, comma-separated; anyone else by their role. */
export const auditRoleOf = (/** @type {string} */ role, /** @type {string[]} */ positions) => (role === 'staff' && positions.length ? positions.join(',') : role);

const STAFF_WHO_SQL = `SELECT s.key_id AS s_key, s.last_act AS s_act, s.expires_at AS s_expires, k.handle_lc AS k_handle, k.cfg AS k_cfg, k.pub AS k_pub, p.*
  FROM staff_sessions s JOIN players p ON p.id = s.player_id LEFT JOIN staff_keys k ON k.id = s.key_id AND k.player_id = s.player_id AND k.revoked_at IS NULL
  WHERE s.token_hash = ?`;

/**
 * STAFF-PANEL5-CUT-FIX: THE CUT'S ORDERS, pushed after its batch. A hide order for every hidden subject the member could
 * hold - their staff sessions' (`hashes`, read before the batch deleted them) and every subject the audit log says a hidden
 * token was minted for in CUT_HIDDEN_S (staffHidden.js `hidden-token`, written before the token is handed out): a session
 * deleted before the cut (an idle-out, a sign-in's prune, a new password) left its hidden sockets open, and its subject is
 * no account the staffcut names. STAFF-PANEL5-HIDDEN-R2: and every follow eye's (staffFollow.js, the `follow` and
 * `follow-home` rows' subject, in the same CUT_HIDDEN_S - a socket outlives the token that opened it). Then the staffcut,
 * unless `cut` is false (a Moderator removed, below). Every order is stamped with the clock read after the batch, so a
 * token minted while the request ran is no newer than them. Answers `{ orders, took, hidden }`.
 * @param {any} ctx @param {any} env @param {string} playerId @param {string[]} hashes @param {boolean} [cut]
 */
async function cutPush(ctx, env, playerId, hashes, cut = true) {
  const { db, subtle } = ctx;
  const at = Math.max(ctx.nowS, Math.floor(Date.now() / 1000));
  const minted = (await db.prepare(`SELECT json_extract(detail, '$.sub') AS sub, MAX(at) AS t FROM staff_audit WHERE actor = ?1 AND act IN ('hidden-token', 'follow', 'follow-home') AND at > ?2
    GROUP BY sub ORDER BY t DESC LIMIT ?3`).bind(playerId, at - CUT_HIDDEN_S, CUT_SUBS_MAX).all())?.results ?? [];
  const subs = [...new Set([...(await Promise.all(hashes.map((h) => hiddenSubOf(h, subtle)))), ...minted.map((r) => r.sub)])].filter((x) => typeof x === 'string' && ID_RE.test(x));
  const key = await signingKey(env, subtle);
  const orders = [...(key ? await Promise.all(subs.map((x) => mintHideOrder({ s: x }, key, { subtle, nowS: at }))) : []), ...(cut ? [await staffCutOrder(env, subtle, at, playerId)] : [])];
  const took = await Promise.all(orders.map((o) => pushLaw(env, (u, i) => globalThis.fetch(u, i), o)));
  return { orders: orders.length, took: took.filter(Boolean).length, hidden: subs.length };
}

/** A member's staff sessions' stored hashes, read before a batch deletes them (a cut's, a removal's). @param {any} db @param {string} playerId */
const sessionHashes = async (db, playerId) => ((await db.prepare('SELECT token_hash FROM staff_sessions WHERE player_id = ? LIMIT 20').bind(playerId).all())?.results ?? []).map((r) => r.token_hash);

/**
 * WHO IS THIS STAFF MEMBER? One read: the session, its account and its key. Dead - and deleted - when it is past its
 * idle or its whole life, when the account is off every list (a Discord door session's: no Admin and no position, memberAccess)
 * or banned, when its key was forgotten or cut (or is a config
 * key the config no longer names), or when the account no longer holds the handle the key was registered under. `act` false (a poll) does not count as being there.
 * @param {any} ctx @param {any} env @param {unknown} token
 */
export async function staffSession(ctx, env, token, { act = true } = {}) {
  if (typeof token !== 'string' || token.length < 16 || token.length > 128) return null;
  const { db, subtle, nowS } = ctx;
  const hash = await hashSecret(token, { subtle });
  // STAFF-PANEL-SPEED: an act's touch rides the lookup's trip. Its guard is the idle and
  // the life the checks below hold the session to, so either landing first answers the same; one they kill is deleted below
  const [row] = await Promise.all([db.prepare(STAFF_WHO_SQL).bind(hash).first(),
    act && db.prepare('UPDATE staff_sessions SET last_act = ?1 WHERE token_hash = ?2 AND last_act <= ?3 AND last_act > ?4 AND expires_at > ?1')
      .bind(nowS, hash, nowS - STAFF_TOUCH_S, nowS - STAFF_IDLE_S).run()]);
  if (!row) return null;
  const access = memberAccess(row, env);
  if (!access || keyOf(row).startsWith(RETIRED_DOOR_KEY_PREFIX) || row.s_expires <= nowS || row.s_act + STAFF_IDLE_S <= nowS || !row.k_handle || row.k_handle !== row.handle_lc || (row.k_cfg && !configKey(row, env, row.k_pub)) || isBanned(row, nowS)) {
    // STAFF-PANEL5-HIDDEN-R2: its hidden sockets stay hidden, its game is minted nothing (staffHidden.js LAPSED_SQL), and
    // a cut or a removal finds them in the audit log (cutPush) - every other delete of a session row is the same
    await db.prepare('DELETE FROM staff_sessions WHERE token_hash = ?').bind(hash).run();
    return null;
  }
  const lastAct = act && nowS - row.s_act >= STAFF_TOUCH_S ? nowS : row.s_act;   // the touch above wrote it
  return { player: row, ...access, auditRole: auditRoleOf(access.role, access.positions), owner: isOwner(row, env), hash, keyId: row.s_key, idleAt: lastAct + STAFF_IDLE_S, expiresAt: row.s_expires };
}

/**
 * THE STAFF DOORS, one entry: the two open ones by password and key, the rest behind a live staff session. Where
 * Discord signs players in, every door but signing out also asks staffDiscordRefusal.
 * Answers the route's body, or `{ error }` (STAFF_STATUS its status).
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {{ ip: string, token: string|null }} req
 */
export async function staffRoute(ctx, env, path, body, { ip, token }) {
  if (path === '/v1/staff/login') return staffLogin(ctx, env, body, ip);
  if (path === '/v1/staff/enroll') return staffEnroll(ctx, env, body, ip);
  if (STAFF_DISCORD_ROUTES.includes(path)) return staffDiscordDoor(ctx, env, path, body, ip);
  if (path === ORDER_PATH) return staffOrder(ctx, env, body, ip, (/** @type {any} */ who, /** @type {string} */ doorPath, /** @type {any} */ b) => staffDispatch(ctx, env, doorPath, b, who));
  const who = await staffSession(ctx, env, token, { act: body.poll !== true });
  if (!who) return { error: 'staff-session' };
  // as the game's sign-out does, the panel's stays open to a member Discord refuses
  if (path !== '/v1/staff/logout') {
    const gone = await staffStillHeld(ctx, env, who, path === STAFF_RENEW_PATH ? { freshS: STAFF_RENEW_AT_S } : { act: staffActs(path, body) });
    if (gone) return gone;
  }
  if (who.role === 'staff' && !MEMBER_DOORS.has(path)) {
    // a staff position's member: only a door one of their grants names, seen by its own checks as the grant needs
    if (!staffGrantOpens(who.grants, path, body)) {
      // the rate staffDispatch asks, asked first here too, so a run of refused doors is no run of audit rows
      if (overAccountRate(`staff:${who.player.id}`, ctx.nowS, STAFF_RATE_MAX, 60)) return { error: 'rate' };
      await auditStatement(ctx.db, ctx.nowS, { actor: who.player, role: who.auditRole, act: 'refused', detail: { path, need: 'grant' }, keyId: who.keyId, outcome: 'denied' }).run();
      return { error: 'staff-grant' };
    }
    const grants = who.grants;
    actAsGranted(who, path);
    return answerForGrants(grants, path, await staffDispatch(ctx, env, path, body, who));
  }
  if (ORDER_KEY_ROUTES.includes(path)) return staffOrderKeys(ctx, env, path, body, who);
  return staffDispatch(ctx, env, path, body, who);
}

/**
 * Discord's word asked again where Discord signs players in, and the role read after it: null, with `who.role`, its
 * positions and grants, and `who.owner` set anew, or the refusal. A word just renewed may have taken the role away,
 * so this request is refused.
 * @param {any} ctx @param {any} env @param {any} who a live staff session (staffSession) @param {{ act?: boolean }} [how]
 */
async function staffStillHeld(ctx, env, who, how = {}) {
  const discordNo = await staffDiscordRefusal(ctx, env, who.player, how);
  if (discordNo) return discordNo;
  const access = memberAccess(who.player, env);
  if (!access) return { error: 'staff-session' };
  Object.assign(who, access, { auditRole: auditRoleOf(access.role, access.positions) });
  who.owner = isOwner(who.player, env);
  return null;
}

/**
 * A live staff session that holds `grant` (an Admin holds every one), for a read the staff site makes beside the
 * staff doors (the staff's measure, staffMetrics.js, under `metrics`): `{ who }`, or the refusal a staff door gives
 * (STAFF_STATUS its status). A read keeps no session awake: the Metrics tab reads again on its own, which is no
 * member at work.
 * @param {any} ctx @param {any} env @param {string|null} token @param {string} grant
 */
export async function staffGrantOf(ctx, env, token, grant) {
  const who = await staffSession(ctx, env, token, { act: false });
  if (!who) return { error: 'staff-session' };
  const gone = await staffStillHeld(ctx, env, who);
  if (gone) return gone;
  if (who.role === 'admin') return { who };
  return who.grants?.includes(grant) ? { who } : { error: who.role === 'staff' ? 'staff-grant' : 'staff-admin' };
}

/**
 * THE STAFF DOORS BEHIND A MEMBER: `who` is a live panel session, or (`who.via`) one signed order from outside the panel
 * (staffOrder.js) - the same role, owner, claim and rate checks either way, and every audit row of an order carries `via`.
 * @param {any} ctx @param {any} env @param {string} path @param {any} body @param {any} who
 */
export async function staffDispatch(ctx, env, path, body, who) {
  const { db, rand, subtle, nowS } = ctx;
  const me = who.player;
  if (overAccountRate(`staff:${me.id}`, nowS, STAFF_RATE_MAX, 60)) return { error: 'rate' };
  const audit = (/** @type {string} */ act, /** @type {string|null} */ target = null, /** @type {object|null} */ detail = null, /** @type {{ outcome?: 'ok'|'denied'|'failed', okIf?: { sql: string, args: unknown[] }, onceIn?: number }} */ how = {}) =>
    auditStatement(db, nowS, { actor: me, role: who.auditRole ?? who.role, act, target, detail: who.via ? { ...detail, via: who.via } : detail, keyId: who.keyId, ...how });
  /** A role's door refused this member: written down (a review of the PR: a Moderator trying an owner's page left no trace). */
  const denied = async (/** @type {string} */ error) => { await audit('refused', null, { path, need: error === 'staff-admin' ? 'admin' : 'owner' }, { outcome: 'denied' }).run(); return { error }; };

  // the page's renewal: staffStillHeld asked Discord where its word was STAFF_RENEW_AT_S old; nothing else to do
  if (path === STAFF_RENEW_PATH) return { ok: true };
  if (path === '/v1/staff/me') {
    return { handle: me.handle, role: who.role, positions: who.positions ?? [], grants: who.grants ?? null, owner: who.owner, idleS: STAFF_IDLE_S, idleAt: who.idleAt, expiresAt: who.expiresAt, keyId: who.keyId };
  }
  if (path === '/v1/staff/logout') {
    const all = body.all === true;
    await hiddenEnd(ctx, env, me.id, all ? null : [who.hash]);   // STAFF-PANEL5-HIDDEN: the session's hidden sockets closed, never shown
    await db.batch([
      all ? db.prepare('DELETE FROM staff_sessions WHERE player_id = ?').bind(me.id) : db.prepare('DELETE FROM staff_sessions WHERE token_hash = ?').bind(who.hash),
      audit('logout', null, all ? { all } : { all, sub: await hiddenSubOf(who.hash, subtle) }),   // STAFF-PANEL5-HIDDEN-R2: the session's subject, so its sign-out ends its own hiding alone (staffHidden.js LAPSED_SQL)
    ]);
    return { ok: true, all };
  }
  if (path === '/v1/staff/keys') {
    const r = await db.prepare('SELECT id, label, created_at, last_used FROM staff_keys WHERE player_id = ? AND revoked_at IS NULL ORDER BY last_used DESC').bind(me.id).all();
    return { keys: (r.results ?? []).map((k) => ({ id: k.id, label: k.label, createdAt: k.created_at, lastUsed: k.last_used, current: k.id === who.keyId })) };
  }
  if (path === '/v1/staff/key/forget') {
    if (typeof body.id !== 'string') return { error: 'body' };
    const keyed = (await db.prepare('SELECT token_hash FROM staff_sessions WHERE key_id = ? AND player_id = ?').bind(body.id, me.id).all())?.results ?? [];
    if (keyed.length) await hiddenEnd(ctx, env, me.id, keyed.map((r) => r.token_hash));   // STAFF-PANEL5-HIDDEN: a forgotten key's hidden sockets closed with its sessions
    const [, gone] = await db.batch([
      audit('key-forget', null, { id: body.id.slice(0, 40) }, { okIf: { sql: 'EXISTS (SELECT 1 FROM staff_keys WHERE id = ? AND player_id = ? AND revoked_at IS NULL)', args: [body.id, me.id] } }),
      db.prepare('UPDATE staff_keys SET revoked_at = ? WHERE id = ? AND player_id = ? AND revoked_at IS NULL').bind(nowS, body.id, me.id),
      db.prepare('DELETE FROM staff_sessions WHERE key_id = ? AND player_id = ?').bind(body.id, me.id),
    ]);
    return gone.meta.changes ? { ok: true, id: body.id } : { error: 'no-key' };
  }

  // ═══ STAFF-PANEL2: THE REPORTS, Mute, Ban and the claims - Admins and Moderators both (staffCases.js) ═══
  if (CASE_ROUTES.includes(path)) return staffCases(ctx, env, path, body, who, audit);
  if (DESK_ROUTES.includes(path)) return staffDesk(ctx, env, path, body, who, audit);   // STAFF-PANEL3-DESK (staffDesk.js): each door checks its role
  if (PLAYER_ROUTES.includes(path)) return staffPlayers(ctx, env, path, body, who, audit);   // STAFF-PANEL3-PLAYERS: search, profile, devices, rename - Admins'
  if (STATUS_ROUTES.includes(path)) return staffStatus(ctx, env, path, body, who, audit);   // STAFF-PANEL6-STATUS (staffStatus.js)
  if (CHARACTER_ROUTES.includes(path)) return staffCharacters(ctx, env, path, body, who, audit);
  if (CHARACTER_TRANSFER_ROUTES.includes(path)) return staffCharacterTransfer(ctx, env, path, body, who, audit);
  if (AURUM_GIVE_ROUTES.includes(path)) return staffAurum(ctx, env, path, body, who, audit);
  if (CHAT_ROUTES.includes(path)) return staffChat(ctx, env, path, body, who, audit);
  if (CONFIG_ROUTES.includes(path)) return staffConfig(ctx, env, path, body, who, audit);
  if (REALM_ROUTES.includes(path)) return staffRealm(ctx, env, path, body, who, audit);   // STAFF-PANEL3-REALM: trade holds, rollbacks, fixes, gains, removals - Admins'
  if (CENSUS_ROUTES.includes(path)) return staffCensus(ctx, env, path, body, who, audit);   // STAFF-PANEL4-CENSUS: Admin only
  if (ECON_ROUTES.includes(path)) return staffEconomy(ctx, env, path, body, who, audit);   // STAFF-PANEL3-ECON: an Admin's alone
  if (FOLLOW_ROUTES.includes(path)) return staffFollow(ctx, env, path, body, who, audit);   // STAFF-PANEL5-FOLLOW: Admins and Moderators
  // ═══ STAFF-PANEL5-MESSAGE: Message on screen, and each message's state - Admins and Moderators both (staffMessage.js) ═══
  if (MESSAGE_ROUTES.includes(path)) return staffMessage(ctx, env, path, body, who, audit);
  // ═══ STAFF-EVENT: an event staged, ended or its mini boss called, and the events with their meters - Admins (staffEvents.js) ═══
  if (EVENT_ROUTES.includes(path)) return who.role === 'admin' ? staffEvents(ctx, env, path, body, who, audit) : denied('staff-admin');
  if (NET_ROUTES.includes(path)) return staffNet(ctx, env, path, body, who, audit);
  if (MONSTER_ROUTES.includes(path)) return staffMonsters(ctx, env, path, body, who, audit);
  if (REACTION_ROUTES.includes(path)) return staffReactions(ctx, env, path, body, who, audit);
  if (HIDDEN_ROUTES.includes(path)) return staffHidden(ctx, env, path, body, who, audit);   // STAFF-PANEL5-HIDDEN: Hide me and Show myself (staffHidden.js)
  if (CLAUDE_ROUTES.includes(path)) return staffClaude(ctx, env, path, body, who, audit);   // Claude: Admins read, CLAUDE_ORDER_HANDLES decide
  if (FREEZE_ROUTES.includes(path)) return staffFreeze(ctx, env, path, body, who, audit);   // STAFF-PANEL5-FREEZE: freeze (Admins) and the staff chat (both)
  if (SETTLEMENT_ROUTES.includes(path)) return staffSettlement(ctx, env, path, body, who, audit);   // the staff page's Settlements: Admins'
  if (BESTIARY_ROUTES.includes(path)) return staffBestiary();   // the Bestiary's numbers, as the build measured them
  if (GATHER_TABLES_ROUTES.includes(path)) return staffGatherTables(ctx, env, path, body, who, audit);

  // ═══ THE ADMINS' DOORS: THE PANEL'S MODERATORS ═══
  // /v1/staff/mods lists them; /v1/staff/mod/remove { handle } takes one away. No door adds one: Moderators are to come
  // from a Discord role. One the config names (MODERATOR_HANDLES, a moderating title, an Admin) is the config's to remove,
  // never the panel's. Removed, a member holding no other role loses every key, session and invite, as a cut does.
  if (path === '/v1/staff/mods' || path === '/v1/staff/mod/remove') {
    if (who.role !== 'admin') return denied('staff-admin');
    if (path === '/v1/staff/mods') {
      // STAFF-PANEL-SPEED: the read and its audit row in one trip, one transaction - never shown without its row
      const [r] = await db.batch([db.prepare('SELECT id, handle FROM players WHERE staff_mod = 1 ORDER BY handle_lc LIMIT 500'), audit('mods-read', null, null, { onceIn: STAFF_READ_ROW_S })]);
      return { mods: (r.results ?? []).map((p) => ({ id: p.id, handle: p.handle })), config: staffHandles(env).filter((h) => !developerHandles(env).has(h)) };
    }
    const lc = handleLc(body.handle);
    const target = lc ? await db.prepare('SELECT * FROM players WHERE handle_lc = ?').bind(lc).first() : null;
    if (!target?.handle) return { error: 'no-player' };
    if (target.staff_mod !== 1) return { error: staffRole(target, env) ? 'staff-config' : 'no-staff' };
    if (staffRole({ ...target, staff_mod: 0 }, env)) return { error: 'staff-config' };   // the config holds them still
    const hashes = await sessionHashes(db, target.id);
    await db.batch([
      audit('mod-remove', target.id, { handle: target.handle }, { okIf: { sql: 'EXISTS (SELECT 1 FROM players WHERE id = ? AND staff_mod = 1)', args: [target.id] } }),
      db.prepare('UPDATE players SET staff_mod = 0 WHERE id = ?').bind(target.id),
      db.prepare('UPDATE staff_keys SET revoked_at = ? WHERE player_id = ? AND revoked_at IS NULL').bind(nowS, target.id),
      ...['staff_sessions', 'staff_invites'].map((t) => db.prepare(`DELETE FROM ${t} WHERE player_id = ?`).bind(target.id)),
    ]);
    // STAFF-PANEL5-HIDDEN: their hidden sockets closed with their sessions - STAFF-PANEL5-HIDDEN-R2: every one the cut
    // would find (a session idled out or pruned before the removal, a follow eye's), the cut's own union, no staffcut
    await cutPush(ctx, env, target.id, hashes, false);
    return { ok: true, handle: target.handle };
  }

  // An Admin's read, and never an order's: like the owners' doors below, the audit log stays with a live panel session.
  if (path === '/v1/staff/audit') {
    if (who.via) return denied('staff-owner');
    return who.role === 'admin' ? auditPage(db, body, audit) : denied('staff-admin');
  }

  // ═══ THE OWNERS' DOORS ═══
  if (!who.owner) return denied('staff-owner');
  if (path === '/v1/staff/team') {
    const handles = staffHandles(env).slice(0, 90);   // D1 binds 100 at most; the lists name a dozen
    const [r] = await db.batch([db.prepare(`SELECT p.*,
        (SELECT COUNT(*) FROM staff_keys k WHERE k.player_id = p.id AND k.handle_lc = p.handle_lc AND k.revoked_at IS NULL) AS keys,
        (SELECT COUNT(*) FROM staff_sessions s WHERE s.player_id = p.id AND s.expires_at > ?1 AND s.last_act > ?2) AS live,
        (SELECT MAX(expires_at) FROM staff_invites i WHERE i.player_id = p.id AND i.expires_at > ?1) AS invite_until
      FROM players p WHERE p.staff_mod = 1 OR p.handle_lc IN (${['NULL', ...handles.map((_, i) => `?${i + 3}`)].join(', ')})`)
      .bind(nowS, nowS - STAFF_IDLE_S, ...handles), audit('team-read', null, null, { onceIn: STAFF_READ_ROW_S })]);   // STAFF-PANEL-SPEED: one trip, its row with it
    return {
      team: (r.results ?? []).map((p) => ({
        id: p.id, handle: p.handle, role: staffRole({ ...p, staff_suspended: 0 }, env), owner: isOwner(p, env), keys: p.keys, sessions: p.live, inviteUntil: p.invite_until ?? null,
        suspended: staffSuspended(p),   // STAFF-PANEL2-FIX: cut off - the role their lists give, held by nobody until an invite
      })),
    };
  }
  if (path === '/v1/staff/invite' || path === '/v1/staff/cut') {
    const lc = handleLc(body.handle);
    const target = lc ? await db.prepare('SELECT * FROM players WHERE handle_lc = ?').bind(lc).first() : null;
    // STAFF-PANEL2-FIX: a member cut off holds no role, but an owner's invite brings them back - lifting the cut with it.
    // STAFF-PANEL5-CUT-FIX: and cut again, the relay's orders are pushed again
    const cutOff = staffSuspended(target);
    const restore = path === '/v1/staff/invite' && cutOff;
    const role = staffRole(cutOff ? { ...target, staff_suspended: 0 } : target, env);
    if (!target || !role) return { error: 'no-staff' };
    if (path === '/v1/staff/cut') {
      if (target.id === me.id) return { error: 'staff-self' };
      // STAFF-PANEL2-FIX (design doc, Weak spots: "Cutting off a staff member misses most doors"): the cut is stored
      // (`staff_suspended`, every role path reads it - titles.js), and it ends the member's game sessions as well as
      // their panel's, so no game door and no fresh token is theirs until they sign in again - and that token carries no
      // staff glyph. The relay is told to close what they hold now (sanctions.js staffCutOrder; the hub hands it on to every
      // room their game holds); `relay` says whether it took every order, and the log says it too (`cut-relay`)
      const hashes = await sessionHashes(db, target.id);
      await db.batch([
        db.prepare('UPDATE staff_keys SET revoked_at = ? WHERE player_id = ? AND revoked_at IS NULL').bind(nowS, target.id),
        ...['staff_sessions', 'staff_invites', 'sessions'].map((t) => db.prepare(`DELETE FROM ${t} WHERE player_id = ?`).bind(target.id)),
        db.prepare('UPDATE players SET staff_suspended = 1 WHERE id = ?').bind(target.id),
        audit('cut', target.id, { handle: target.handle, role, ...(cutOff ? { again: true } : {}) }),
      ]);
      const pushed = await cutPush(ctx, env, target.id, hashes);
      const relay = pushed.took === pushed.orders;
      await audit('cut-relay', target.id, pushed, { outcome: relay ? 'ok' : 'failed' }).run();   // failed: `took` short of `orders`
      return { ok: true, handle: target.handle, relay };
    }
    const code = mintRecoveryCode(rand);
    const canon = canonicalCode(code);
    if (!canon) throw new Error('a minted invite failed to canonicalise');   // AUDIT-PW P1's lesson: never hash a code that is not one
    const until = nowS + STAFF_INVITE_S;
    await db.batch([
      db.prepare('DELETE FROM staff_invites WHERE player_id = ?').bind(target.id),   // one live invite a member: a new one replaces it
      db.prepare('INSERT INTO staff_invites (code_hash, player_id, by_id, created_at, expires_at) VALUES (?, ?, ?, ?, ?)')
        .bind(await hashSecret(canon, { subtle }), target.id, me.id, nowS, until),
      db.prepare('UPDATE players SET staff_suspended = 0 WHERE id = ?').bind(target.id),
      audit('invite', target.id, { handle: target.handle, role, ...(restore ? { restored: true } : {}) }),
    ]);
    return { ok: true, handle: target.handle, role, invite: code, expiresAt: until };
  }
  return { error: 'not-found' };
}

/**
 * /v1/staff/audit { actor?, target?, act?, before?, limit? } - an Admin's: newest first. The read is itself a row, once in
 * STAFF_READ_ROW_S a view (its filters) whatever its page. `before` is the caller's word, so a page that names one is
 * written down too: any `before` past the newest row is the first page.
 * @param {any} db @param {any} body @param {(act: string, target?: string|null, detail?: object|null, how?: object) => any} audit
 */
async function auditPage(db, body, audit) {
  const str = (/** @type {unknown} */ v) => (typeof v === 'string' && v ? v.slice(0, 64) : null);
  const before = Number.isSafeInteger(body.before) && body.before > 0 ? body.before : null;
  const limit = Number.isSafeInteger(body.limit) ? Math.min(Math.max(body.limit, 1), STAFF_AUDIT_PAGE) : STAFF_AUDIT_PAGE;
  const view = { actor: str(body.actor), target: str(body.target), act: str(body.act) };
  // STAFF-PANEL-SPEED: the page and its row in one trip - the read first, so it never lists its own row
  const [r] = await db.batch([db.prepare(`SELECT * FROM staff_audit WHERE (?1 IS NULL OR actor = ?1) AND (?2 IS NULL OR target = ?2)
    AND (?3 IS NULL OR act = ?3) AND (?4 IS NULL OR id < ?4) ORDER BY id DESC LIMIT ?5`)
    .bind(view.actor, view.target, view.act, before, limit), audit('audit-read', view.target, view, { onceIn: STAFF_READ_ROW_S })]);
  return {
    rows: (r.results ?? []).map((a) => {
      let detail = null;
      try { detail = a.detail ? JSON.parse(a.detail) : null; } catch { detail = null; }
      return { id: a.id, at: a.at, actor: a.actor, actorName: a.actor_name, role: a.role, act: a.act, target: a.target, detail, keyId: a.key_id, outcome: a.outcome };
    }),
  };
}
