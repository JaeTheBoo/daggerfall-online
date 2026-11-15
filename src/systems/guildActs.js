// @ts-check
// A guild's walk-in join where the server holds the guilds (`ownMode` `guilds:server`, net/realm/heldGroups.js): the
// judge asks Daggerfall's own test of the save the home holds (guilds.js isEligibleToJoin: the reputation and the
// guild's skills) and writes the membership at rank 0, as the hall's Join does. The two guilds joined by invitation
// have no walk-in join. The reputation store is built on the judge from the game's FACTION.TXT. Pure but for that.
import { guildOfFaction, isEligibleToJoin, activeMemberships, membershipsFor, hasJoinedGroup, joinGuildJudged, INVITATION_ONLY } from './guild/guilds.js';
import { ensureFactionRep } from './faction/factionRep.js';
import { dateFromClassicMinutes } from './gameDate.js';
import { t } from './textManager.js';

/** The game's faction book, which a judge sets from its files (judgePlaces.js). @type {any} */
let factionDict = null;
/** @param {unknown} dict */
export function setGuildFactions(dict) {
  factionDict = dict ?? null;
}

const refused = (/** @type {string} */ text) => ({ ok: false, text });
const notTaken = () => t('guild.act.notTaken', 'The guild will not take you now.');

/** The acts' rules (realmActRules.js). */
export const GUILD_RULES = Object.freeze({
  /** The guild of faction `f` joined at its hall, on the save's own standing and skills. */
  guildJoin: (/** @type {any} */ entity, /** @type {any} */ a) => {
    // the page's own run has no book to read: the hall asked already, and the home's answer is the join
    if (!factionDict) return { ok: true, text: '' };
    const guild = guildOfFaction(a.f, null, factionDict);
    if (!guild || INVITATION_ONLY.includes(guild.name)) return refused(notTaken());
    const store = ensureFactionRep(entity, factionDict);
    if (!store || !isEligibleToJoin(entity, guild, store)) return refused(notTaken());
    activeMemberships(entity);
    const vampire = !!(entity.racialOverride && !entity.racialOverride.ended && entity.racialOverride.racial === 'vampirism');
    const memberships = membershipsFor(entity.guildMemberships, vampire);
    if (hasJoinedGroup(memberships, guild.guildGroup)) return refused(notTaken());
    joinGuildJudged(memberships, guild, dateFromClassicMinutes(Number(entity.classicMinutes) || 0), store);
    return { ok: true, text: '' };
  },
});
