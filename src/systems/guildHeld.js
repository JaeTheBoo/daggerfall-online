// @ts-check
// The hall's Join and its rank review where the server holds the guilds (`guilds:server`): the page writes them as
// the hall always has, and asks the judged acts (guildActs.js), whose answers are what the home keeps.
import { setGuildJoinAsk, setGuildReviewAsk, membershipOf } from './guild/guilds.js';
import { groupHeld } from '../net/realm/heldGroups.js';
import { doAct, actThroughHome, actEntity } from './realmActs.js';

/** Whether a guild act goes to the home now, for guild `guild`. @param {any} guild */
const asking = (guild) => groupHeld('guilds') && actThroughHome() && Number.isSafeInteger(guild?.factionId);
/** A whole count, or none. @param {unknown} v @param {number} most */
const countOf = (v, most) => (Number.isSafeInteger(v) && /** @type {number} */ (v) >= 0 ? Math.min(/** @type {number} */ (v), most) : undefined);

/** The hall's Join and its review ask the home while the guilds are held. */
export function installGuildJoinAsk() {
  setGuildJoinAsk((/** @type {any} */ guild) => {
    if (!asking(guild)) return;
    void doAct(actEntity(), 'guildJoin', { f: guild.factionId });
  });
  setGuildReviewAsk((/** @type {any} */ guild, /** @type {any} */ ctx, /** @type {any} */ memberships) => {
    if (!asking(guild) || !membershipOf(memberships, guild)) return;
    const c = countOf(ctx?.rankCeiling, 9);
    const o = countOf(Math.round(Number(ctx?.owed) || 0), 200);
    void doAct(actEntity(), 'guildReview', { f: guild.factionId, ...(c === undefined ? {} : { c }), w: ctx?.promoteWhenEarned ? 1 : 0, ...(o ? { o } : {}) });
  });
}
