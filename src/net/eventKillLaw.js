// @ts-check
// An event's kills, as the game server tells them. A page that asks the game server to hold a foe of a world event
// names the event (`ek`, the tag) and whether the foe is its chief (`er`): a staff event's mini boss, a raid's leader.
// The game server carries both on the kill it tells the foe's home (gsEvLaw.js), with the room the foe fell in and
// the account whose blow it was. The relay's door hands each such kill to the room that keeps the event's ledger,
// and the ledger credits it by the relay's setting `eventKills`. Pure: the page, the game server and the relay read
// this one copy.
import { STAFF_EVENT_KEY_RE } from './staffEvent/staffEventLaw.js';
import { RAID_KEY_RE } from './raid/raidLaw.js';
import { STAR_KILL_TAG_RE } from './starfall/starfallLaw.js';
import { RITE_KILL_TAG_RE } from './gate/gateRite.js';
import { DELVE_KILL_TAG_RE } from './delve/delveLaw.js';
import { COLOSSUS_KILL_TAG_RE } from './maulProof.js';

/** The setting's modes: `page` credits the page's word as it always did, `log` does too and logs where the game
 *  server's kills disagree, `server` credits the game server's kills alone. */
export const EVENT_KILL_MODES = Object.freeze(['page', 'log', 'server']);
/** The mode a setting's value names: `page` for none and for any word that is no mode. @param {unknown} raw */
export const eventKillsModeOf = (raw) => (raw === 'log' || raw === 'server' ? raw : 'page');

/** A tag: an event's key as its page holds it (a raid's `region:location:day`, a staff event's `s.<id>`). */
export const EVENT_TAG_RE = /^[A-Za-z0-9][A-Za-z0-9:._-]{0,39}$/;
/** @param {unknown} v */
export const eventTagOk = (v) => typeof v === 'string' && EVENT_TAG_RE.test(v);
/**
 * A tagged foe's part in its event: one of the pack; its chief by a mark the game server itself holds on the foe (a
 * mini boss, a raid's leader); or its chief by its page's word alone, for an event whose chief wears no such mark.
 */
export const EVENT_ROLE_PACK = 0;
export const EVENT_ROLE_CHIEF = 1;
export const EVENT_ROLE_NAMED = 2;
export const EVENT_ROLES = Object.freeze([EVENT_ROLE_PACK, EVENT_ROLE_CHIEF, EVENT_ROLE_NAMED]);
/** The longest room key and account a kill carries, the most health it names, and the most strikers. */
export const EVENT_ROOM_MAX = 96;
export const EVENT_ACCOUNT_MAX = 128;
export const EVENT_HEALTH_MAX = 1_000_000_000;
export const EVENT_STRIKERS_MAX = 8;

/**
 * The most tagged foes one account has standing in a room: the most any event stands on one page at once (a crowd
 * cap, systems/raidingParties.js STAFF_PACK_CAP_MAX, for a staff event and a town raid alike) and its chief, so no
 * foe of an honest event is refused for it.
 */
export const EVENT_STANDING_MAX = 41;
/** The most tagged foes one account asks a room to stand in EVENT_ASKS_WINDOW_MS: a full crowd cap three times over. */
export const EVENT_ASKS_PER_WINDOW = 3 * EVENT_STANDING_MAX;
export const EVENT_ASKS_WINDOW_MS = 10_000;

/** The event a tag names, by its shape: `staff`, `star`, `rite`, `delve`, `colossus`, `raid`, or null for a tag no ledger reads yet. @param {unknown} tag */
export function eventKindOfTag(tag) {
  if (typeof tag !== 'string') return null;
  if (STAFF_EVENT_KEY_RE.test(tag)) return 'staff';
  if (STAR_KILL_TAG_RE.test(tag)) return 'star';
  if (RITE_KILL_TAG_RE.test(tag)) return 'rite';
  if (DELVE_KILL_TAG_RE.test(tag)) return 'delve';
  if (COLOSSUS_KILL_TAG_RE.test(tag)) return 'colossus';
  return RAID_KEY_RE.test(tag) ? 'raid' : null;
}

const text = (/** @type {unknown} */ v, /** @type {number} */ max) => typeof v === 'string' && v.length > 0 && v.length <= max;

/** The fields a kill of a tagged foe carries beside its kind and level. */
const TAG_FIELDS = Object.freeze(['r', 'q', 'a', 'h', 'w', 'nb']);

/**
 * Whether a kill event's tag fields are sound: none at all, or a tag `e` with the foe's role `r`, the room it fell
 * in `q`, the account whose blow it was `a`, the health it stood on `h`, and `w`, the other accounts that struck
 * it. `nb` 1 marks a death no seat's blow gave, told for the seat that asked for the foe. @param {any} ev
 */
export function eventKillFieldsOk(ev) {
  if (ev.e === undefined) return TAG_FIELDS.every((k) => ev[k] === undefined);
  if (!eventTagOk(ev.e) || !EVENT_ROLES.includes(ev.r)) return false;
  if (!text(ev.q, EVENT_ROOM_MAX) || !text(ev.a, EVENT_ACCOUNT_MAX)) return false;
  if (!(Number.isSafeInteger(ev.h) && ev.h >= 1 && ev.h <= EVENT_HEALTH_MAX)) return false;
  if (!Array.isArray(ev.w) || ev.w.length > EVENT_STRIKERS_MAX || !ev.w.every((/** @type {unknown} */ a) => text(a, EVENT_ACCOUNT_MAX))) return false;
  return ev.nb === undefined || ev.nb === 1;
}

/**
 * A tagged kill event as a ledger's room hears it, or null for a kill with no tag: the event's sequence `s`, the
 * character `ci`, the account `a`, the tag `e`, the role `r`, the foe's kind `t`, its health `h`, its other
 * strikers `w`, and `nb` for a death that was no blow of the account's. @param {any} ev
 */
export function eventKillOf(ev) {
  if (ev?.k !== 'kill' || !eventTagOk(ev.e) || !eventKillFieldsOk(ev)) return null;
  if (!Number.isSafeInteger(ev.s) || typeof ev.ci !== 'string' || !Number.isSafeInteger(ev.t)) return null;
  return { s: ev.s, ci: ev.ci, a: ev.a, e: ev.e, r: ev.r, t: ev.t, h: ev.h, w: [...ev.w], ...(ev.nb === 1 ? { nb: 1 } : {}) };
}

/** The most characters a ledger remembers the last kill of. Past it the one heard longest ago goes. */
export const EVENT_KILLERS_MAX = 256;

/**
 * What a ledger keeps of the game server's kills (`led.sk`): `n` the pack's deaths, `c` the chief's, `a` each
 * account's own kills, `at` each character's last kill by producer and sequence, `d` when each place first
 * disagreed, and `lg` the places already logged. @param {any} led
 */
export function eventTally(led) {
  led.sk ??= { n: 0, c: 0, a: {}, at: {}, d: {}, lg: {} };
  return led.sk;
}

/**
 * Whether a kill is new to the ledger, noted as it is asked. The game server sends a batch again until every home
 * answers, and a character's kills come in the order of their sequences, so one at or under the last heard from
 * its producer was counted already. @param {any} led @param {string} producer @param {{ s: number, ci: string }} kill
 */
export function eventKillFresh(led, producer, kill) {
  const sk = eventTally(led);
  const last = sk.at[kill.ci];
  if (last && last[0] === producer && kill.s <= last[1]) return false;
  delete sk.at[kill.ci];
  sk.at[kill.ci] = [producer, kill.s];
  const known = Object.keys(sk.at);
  if (known.length > EVENT_KILLERS_MAX) delete sk.at[known[0]];
  return true;
}

/** How long the page's credit may stand ahead of the game server's kills before the two disagree: the feed gathers
 *  a batch for a second and sends a failed one again. */
export const EVENT_KILL_GRACE_MS = 15_000;

/**
 * One place of a ledger compared under `log`: `page` what the page's word credited and `server` what the game
 * server's kills came to. Answers the line to log, once a ledger and place, when the two have differed for
 * EVENT_KILL_GRACE_MS, or at once when `final` (the event is over); else null. A place that agrees again forgets
 * when it differed. @param {any} led @param {string} place @param {number} page @param {number} server
 * @param {number} nowMs @param {boolean} [final]
 */
export function eventDisagreement(led, place, page, server, nowMs, final = false) {
  const sk = eventTally(led);
  if (page === server) {
    delete sk.d[place];
    return null;
  }
  sk.d[place] ??= nowMs;
  if (sk.lg[place] || (!final && nowMs - sk.d[place] < EVENT_KILL_GRACE_MS)) return null;
  sk.lg[place] = 1;
  return `${place}: the page's word credited ${page}, the game server's kills ${server}`;
}
