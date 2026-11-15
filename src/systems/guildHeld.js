// @ts-check
// The hall's Join where the server holds the guilds (`guilds:server`): the page writes the membership as the hall
// always has, and asks the judged act (guildActs.js), whose answer is the membership the home keeps.
import { setGuildJoinAsk } from './guild/guilds.js';
import { groupHeld } from '../net/realm/heldGroups.js';
import { doAct, actThroughHome, actEntity } from './realmActs.js';

/** The hall's Join asks the home while the guilds are held. */
export function installGuildJoinAsk() {
  setGuildJoinAsk((/** @type {any} */ guild) => {
    if (!groupHeld('guilds') || !actThroughHome() || !Number.isSafeInteger(guild?.factionId)) return;
    void doAct(actEntity(), 'guildJoin', { f: guild.factionId });
  });
}
