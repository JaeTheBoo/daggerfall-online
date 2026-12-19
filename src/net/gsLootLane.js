// @ts-check
// The lane a game server that judges a dungeon's loot keeps open to this page. Its welcome names the dungeon (its
// foes stream's key), and from then the room's loot (scenes/roomLootHost.js) says its claims up the game server's
// socket rather than to the relay, mints no terms of its own and gives nothing back when it leaves. The server's
// roll of this player's own bonus waits here until the room's loot next composes the container, and so do the ids
// of the pieces it granted. The server's own list of each container is kept here too: the room's loot shows that
// list and rolls none of its own. A new welcome opens a new lane, so what this page asked the last one is asked again.
import { t, localizedText } from '../systems/textManager.js';
import { LOOT_CARRY_WHY } from '../systems/loot/lootCarry.js';

/** The most granted pieces' ids the lane holds; the oldest goes first. */
export const GS_LOOT_UIDS_KEPT = 256;
/** What a player reads when the server refused a take, by the server's reason: where the player stands, a list
 *  that changed under the take, a piece of its own that is spent, a body the room holds no more, a pack too heavy.
 *  Any other reason reads as the room's own refusal does. */
const GS_REFUSED_WORDS = Object.freeze({
  [LOOT_CARRY_WHY]: () =>
    t('gs.loot.refused.heavy', 'You cannot carry that much. If you just put things down, try again in a moment.'),
  far: () => localizedText('youAreTooFarAway', 'You are too far away...'),
  wall: () => t('gs.loot.refused.wall', 'You cannot reach that from here.'),
  placed: () => t('gs.loot.refused.wait', 'Wait a moment, then take it again.'),
  dead: () => t('gs.loot.refused.dead', 'You cannot take that now.'),
  unread: () => t('gs.loot.refused.wait', 'Wait a moment, then take it again.'),
  stale: () => t('gs.loot.refused.changed', 'This has changed. Close it and open it again.'),
  skew: () => t('gs.loot.refused.changed', 'This has changed. Close it and open it again.'),
  bonus: () => t('gs.loot.refused.bonus', 'That piece is no longer here for you.'),
  unborn: () => t('gs.loot.refused.empty', 'There is nothing left to take here.'),
});
/** Read as a map of the reasons: each line in the player's language at the moment it is read. */
export const GS_REFUSED_TEXT = Object.freeze({
  get: (/** @type {string} */ why) =>
    Object.hasOwn(GS_REFUSED_WORDS, why) ? GS_REFUSED_WORDS[/** @type {keyof typeof GS_REFUSED_WORDS} */ (why)]() : undefined,
  values: () => Object.values(GS_REFUSED_WORDS).map((read) => read()),
});
/** The least time between two asks for one container's bonus, and the most asks one generation of it gets. The
 *  server answers no open it refused (out of reach, or a body it does not trust yet), so a later open asks again. */
export const GS_BONUS_ASK_MS = 2000;
export const GS_BONUS_ASKS_MAX = 8;

/**
 * @typedef {{ key: string, send: (frame: object) => boolean, served: boolean, uids: Map<string, string>, fresh: Set<string>,
 *   bonus: Map<string, { g: number, pieces: any[], h: string | null }>, asked: Map<string, { g: number, at: number, n: number }>, whys: Map<string, string>,
 *   askDue: (canon: string, g: number, nowMs?: number) => boolean, askWent: (canon: string, g: number, nowMs?: number) => void, refusedText: (id: string) => string | null }} GsLootLaneBare
 * `served` the server rolls this player a bonus (a seat with no realm character gets none); `asked` the generation
 * each container's bonus was last asked at, when, and how often then; `uids` the id of each granted claim's piece;
 * `whys` why each refused one was, and `refusedText` that as the player reads it; `fresh` the containers to compose again.
 */
let lane = /** @type {GsLootLane | null} */ (null);
/** A container's list as the server rolled it at generation `g`: its pieces by place, and their counts as rolled.
 *  @typedef {{ g: number, h: string, items: any[], full: (number|null)[] }} GsLootBase
 *  The lane, with each container's list. @typedef {GsLootLaneBare & { bases: Map<string, GsLootBase> }} GsLootLane */

/** The server judges the loot of dungeon `key`; `send` puts a frame on its socket and answers whether it went. */
export function serveGsLoot(/** @type {string} */ key, /** @type {(frame: object) => boolean} */ send, served = true) {
  const at = /** @type {GsLootLane} */ ({ key, send, served, bonus: new Map(), asked: new Map(), uids: new Map(), whys: new Map(), fresh: new Set(), bases: new Map() });
  at.refusedText = (id) => GS_REFUSED_TEXT.get(at.whys.get(id) ?? '') ?? null;
  // gsBonusAskDue and gsBonusAsked on this lane: the room's loot asks through it, so its host takes no new import.
  at.askDue = (canon, g, nowMs = Date.now()) => gsBonusAskDue(at, canon, g, nowMs);
  at.askWent = (canon, g, nowMs = Date.now()) => gsBonusAsked(at, canon, g, nowMs);
  lane = at;
  return at;
}

/** The server's list of container `canon` at generation `g`, signature `h`: kept once, so a take holds the piece it took. */
export function heldGsBase(/** @type {GsLootLane} */ at, /** @type {string} */ canon, /** @type {number} */ g, /** @type {string} */ h, /** @type {any[]} */ pieces) {
  if (at.bases.get(canon)?.g === g) return false;
  const items = pieces.map((piece) => ({ ...piece }));
  at.bases.set(canon, { g, h, items, full: items.map((it) => (Number.isInteger(it?.stackCount) ? it.stackCount : null)) });
  at.fresh.add(canon);
  return true;
}

/** A granted piece's id, held until its verdict lands. */
export function heldGsUid(/** @type {GsLootLane} */ at, /** @type {string} */ id, /** @type {string} */ uid) {
  at.uids.set(id, uid);
  while (at.uids.size > GS_LOOT_UIDS_KEPT) at.uids.delete(/** @type {string} */ (at.uids.keys().next().value));
}

/** The page's save asked at once (systems/online/onlineCheckpoint.js createSaveSoon), or null before the host hands it. */
let saveSoon = /** @type {(() => unknown) | null} */ (null);

/**
 * Hands the lane the page's save-soon `soon`. A take the server refused for its weight saves the page at once, so the
 * record the server reads next holds the pack as the player carries it now. Answers `soon`.
 * @template T @param {T} soon
 * @returns {T}
 */
export function gsLootSaves(soon) {
  const changed = /** @type {any} */ (soon)?.changed;
  saveSoon = typeof changed === 'function' ? changed : null;
  return soon;
}

/** Why the server refused a claim, held until its verdict lands. A refusal for its weight saves the page at once. */
export function heldGsWhy(/** @type {GsLootLane} */ at, /** @type {string} */ id, /** @type {string} */ why) {
  at.whys.set(id, why);
  while (at.whys.size > GS_LOOT_UIDS_KEPT) at.whys.delete(/** @type {string} */ (at.whys.keys().next().value));
  if (why === LOOT_CARRY_WHY) saveSoon?.();
}

/** Whether container `canon`'s bonus at generation `g` may be asked now: not yet at `g`, or fewer than
 *  GS_BONUS_ASKS_MAX times and not within GS_BONUS_ASK_MS. */
export function gsBonusAskDue(/** @type {GsLootLane} */ at, /** @type {string} */ canon, /** @type {number} */ g, nowMs = Date.now()) {
  const was = at.asked.get(canon);
  return !was || was.g !== g || (was.n < GS_BONUS_ASKS_MAX && nowMs - was.at >= GS_BONUS_ASK_MS);
}

/** An ask for container `canon`'s bonus at generation `g` went. */
export function gsBonusAsked(/** @type {GsLootLane} */ at, /** @type {string} */ canon, /** @type {number} */ g, nowMs = Date.now()) {
  const was = at.asked.get(canon);
  at.asked.set(canon, { g, at: nowMs, n: was?.g === g ? was.n + 1 : 1 });
}

/** The socket closed or left the room. */
export function stopGsLoot() {
  lane = null;
}

/** The lane for dungeon `key`, or null when no game server judges its loot. */
export const gsLootLane = (/** @type {string} */ key) => (lane && lane.key === key ? lane : null);
