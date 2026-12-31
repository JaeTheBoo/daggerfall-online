// @ts-check
// The level a page's new enemy packs grow by (packGrowth.js): a party's packs by its leader's, whoever of it stands
// them, and a player's own by the level its world is built at. None grow while the switch for harder enemies is off, or
// while the loot ladder is, which leaves Daggerfall's own foes. None grow offline, where the player's own computer runs
// every enemy of a dungeon. Not a DFU member.
import { harderEnemiesOpen } from '../net/harderEnemiesSwitch.js';
import { lootRarityOn } from './loot/lootRarity.js';
import { effectiveLevel } from './mentorMode.js';
import { isOnlinePage } from './online/onlineLane.js';
import { leaderPackLevel } from './packGrowth.js';

/** A level as packs may grow by it here: 0, which grows none, where they do not. @param {number} level */
export const packLevelFor = (level) => (harderEnemiesOpen() && lootRarityOn() ? level : 0);

/**
 * The level the packs a player's page stands grow by, 0 for a page that plays offline.
 * @param {any} player its entity
 * @param {{ party: { leader: string } | null, others: () => { acct: string, online?: boolean, p?: { cl?: number } | null }[] } | null | undefined} [social]
 *   the page's party (net/social.js), whose members' poses say their levels (`cl`)
 */
export function ownPackLevel(player, social) {
  if (!isOnlinePage()) return 0;
  const mates = social?.party
    ? social.others().filter((mate) => mate.online !== false && Number.isInteger(mate.p?.cl))
    : [];
  const leader = mates.find((mate) => mate.acct === social?.party?.leader);
  // the player itself is among those its leader may mentor
  const rest = [player?.level ?? 1, ...mates.filter((mate) => mate !== leader).map((mate) => Number(mate.p?.cl))];
  return packLevelFor(leaderPackLevel(leader?.p?.cl, rest) ?? effectiveLevel(player));
}
