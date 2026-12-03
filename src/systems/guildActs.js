// @ts-check
// A guild's join and its rank review where the server holds the guilds (`ownMode` `guilds:server`, net/realm/
// heldGroups.js), judged on the save the home holds and its own clock. The join asks Daggerfall's own test (guilds.js
// isEligibleToJoin) and writes rank 0; the two guilds joined by invitation have none. The review is the hall's own
// (updateRank), under the online seats' ceiling: ranks 8 and 9 are a chapter's, never a review's. The reputation store
// is built on the judge from the game's FACTION.TXT. Pure but for that.
import { guildOfFaction, isEligibleToJoin, activeMemberships, membershipsFor, hasJoinedGroup, joinGuildJudged, INVITATION_ONLY, membershipOf, updateRankJudged } from './guild/guilds.js';
import { GUILDS } from './guild/guilds.js';
import { resolveVariantGuild } from './guild/guildVariants.js';
import { ensureFactionRep, changeReputation } from './faction/factionRep.js';
import { QUEST_SUCCESS_REP } from './quest/questRepute.js';
import { donationFavour } from './guild/guildServiceActions.js';
import { DIVINES } from './guild/guildFactions.js';
import { ROLL_BOOK_RANK_MAX } from '../net/npcChapterLaw.js';
import { dateFromClassicMinutes } from './gameDate.js';
import { t } from './textManager.js';
import { grantRaidReputation } from './raidingParties.js';
import { raidLaneOfRegion } from '../net/raid/raidLaw.js';

/** The game's faction book, which a judge sets from its files (judgePlaces.js). @type {any} */
let factionDict = null;
/** @param {unknown} dict */
export function setGuildFactions(dict) {
  factionDict = dict ?? null;
}
/** The faction book the judge holds, or null. @returns {Map<number, any> | null} */
export const guildFactionBook = () => factionDict;

const refused = (/** @type {string} */ text) => ({ ok: false, text });
const notTaken = () => t('guild.act.notTaken', 'The guild will not take you now.');
const notMember = () => t('guild.act.notMember', 'You are not a member of this guild.');
/** The character's own date as the home's save holds its clock (save.js restore: `lastGameMinutes`). @param {any} entity */
const ownDate = (entity) => dateFromClassicMinutes(Number.isFinite(entity.lastGameMinutes) ? Math.floor(entity.lastGameMinutes) : 0);
const vampireOf = (/** @type {any} */ entity) => !!(entity.racialOverride && !entity.racialOverride.ended && entity.racialOverride.racial === 'vampirism');

/** The acts' rules (realmActRules.js). */
export const GUILD_RULES = Object.freeze({
  /** The guild of faction `f` joined at its hall, on the save's own standing and skills. */
  guildJoin: (/** @type {any} */ entity, /** @type {any} */ a) => {
    // the page's own run has no book to read: the hall asked already, and the home's answer is the join
    if (!factionDict) return { ok: true, text: '' };
    const guild = guildOfFaction(a.f, resolveVariantGuild(factionDict), factionDict);
    if (!guild || INVITATION_ONLY.includes(guild.name)) return refused(notTaken());
    const store = ensureFactionRep(entity, factionDict);
    if (!store || !isEligibleToJoin(entity, guild, store)) return refused(notTaken());
    activeMemberships(entity);
    const memberships = membershipsFor(entity.guildMemberships, vampireOf(entity));
    if (hasJoinedGroup(memberships, guild.guildGroup)) return refused(notTaken());
    joinGuildJudged(memberships, guild, ownDate(entity), store);
    return { ok: true, text: '' };
  },
  /** The rank review of faction `f`'s guild at its hall: `c` the ceiling the page reads, never past the book's own,
   *  `w` 1 where a promotion waits no 28 days (the Roll's pace holds it), `o` what the Roll still owes the guild, which
   *  only renews a probation (guilds.js updateRank). */
  guildReview: (/** @type {any} */ entity, /** @type {any} */ a) => {
    if (!factionDict) return { ok: true, text: '' };
    const guild = guildOfFaction(a.f, resolveVariantGuild(factionDict), factionDict);
    const store = guild ? ensureFactionRep(entity, factionDict) : null;
    if (!guild || !store) return refused(notMember());
    activeMemberships(entity);
    const memberships = membershipsFor(entity.guildMemberships, vampireOf(entity));
    if (!membershipOf(memberships, guild)) return refused(notMember());
    const rankCeiling = Number.isSafeInteger(a.c) ? Math.min(a.c, ROLL_BOOK_RANK_MAX) : ROLL_BOOK_RANK_MAX;
    updateRankJudged(memberships, guild, entity, store, ownDate(entity), { rankCeiling, promoteWhenEarned: a.w === 1, owed: Number.isSafeInteger(a.o) ? a.o : 0 });
    return { ok: true, text: '' };
  },
});

/** A quest's success at its end, the home's own ask (actKinds.js STANDING_KIND): Daggerfall's regard to the questor's
 *  faction `f`, through its allies and its tree (quest.js). Answers whether the store moved by it. */
export function questStood(/** @type {any} */ entity, /** @type {unknown} */ f) {
  const store = factionDict && Number.isSafeInteger(f) && /** @type {number} */ (f) > 0 ? ensureFactionRep(entity, factionDict) : null;
  return !!store && changeReputation(store, /** @type {number} */ (f), QUEST_SUCCESS_REP, true) !== false;
}

/**
 * Regard the server gives on the judge's faction book: `movesOf(dict)` names each move, a faction, by how much and
 * whether through its allies and tree (game-server/src/questRegard.js). Answers whether any was given.
 * @param {any} entity @param {(dict: Map<number, any>) => [number, number, boolean][]} movesOf
 */
export function regardGiven(entity, movesOf) {
  const store = factionDict ? ensureFactionRep(entity, factionDict) : null;
  const moves = store ? movesOf(store.dict) : [];
  for (const [f, v, through] of moves) changeReputation(store, f, v, through);
  return moves.length > 0;
}

/** A raid's cleanse the relay's town cell credited the character with (server/src/raidRegard.js): what Daggerfall's
 *  GrantReputation gives in region `region` (raidingParties.js), on the judge's faction book. Answers whether it did. */
export function raidStood(/** @type {any} */ entity, /** @type {unknown} */ region) {
  const store = factionDict && raidLaneOfRegion(region) >= 0 ? ensureFactionRep(entity, factionDict) : null;
  return !!store && grantRaidReputation({ player: entity, store }, region) === true;
}

/** A guild's initiation the home says its character won, and holds the steps of (server/src/homeQuests.js): script
 *  `s` joins its guild at rank 0 on the save's own date with the underworld floor, as Daggerfall's quest-end listener
 *  does (guilds.js guildInitiationQuestEnded). A member already keeps the rank held. Answers whether it joined. */
export function initiationJoined(/** @type {any} */ entity, /** @type {unknown} */ s) {
  const guild = INVITATION_ONLY.map((name) => GUILDS[name]).find((g) => g.initiationQuest === s);
  const store = guild && factionDict ? ensureFactionRep(entity, factionDict) : null;
  if (!guild || !store) return false;
  activeMemberships(entity);
  const memberships = membershipsFor(entity.guildMemberships, vampireOf(entity));
  if (hasJoinedGroup(memberships, guild.guildGroup)) return false;
  joinGuildJudged(memberships, guild, ownDate(entity), store);
  return true;
}

/** A donation's favour on the judge, the same roll the page reads (serviceActs.js donate): divine `v`'s regard may
 *  rise by one where the judge holds the faction book. The page's own run leaves it to the page. */
export function donatedFavour(/** @type {any} */ entity, /** @type {unknown} */ v, /** @type {number} */ amount, /** @type {number} */ roll) {
  if (!factionDict || !Object.values(DIVINES).includes(/** @type {any} */ (v))) return;
  const store = ensureFactionRep(entity, factionDict);
  if (store) donationFavour(store, /** @type {number} */ (v), amount, roll);
}
