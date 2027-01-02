// @ts-check
// Who lives in a Dwemer dungeon where Daggerfall's own cells roll their enemies: the ruins' automatons, golems, the dead
// and vermin, and never a person. A departure from Daggerfall Unity, which has one list for each dungeon type.
import { MOBILE_TYPES } from '../../characters/mobile/mobileTypes.js';

/** Enemy Expansion's creatures by the ids it gives them, which Daggerfall Unity's own table does not name. */
const EXPANSION = Object.freeze({
  SkeletalSoldier: 266,
  IronGolem: 270,
  FadedGhost: 274,
  StoneGolem: 286,
  CenturionSphere: 289,
  SteamCenturion: 290,
});
const { Rat, Spider, SkeletalWarrior, Ghost, IronAtronach } = MOBILE_TYPES;
const { SkeletalSoldier, IronGolem, FadedGhost, StoneGolem, CenturionSphere, SteamCenturion } = EXPANSION;

/** The blocks of Daggerfall's that place people of their own, whoever the list names: a Dwemer dungeon keeps neither. */
export const BLOCKS_WITH_PEOPLE = Object.freeze(['N0000021.RDB', 'N0000037.RDB']);

/** The list, weak to strong, in the twenty places a roll picks round the player's level from
 *  (characters/dungeonEnemies.js chooseRandomEnemyType). @type {readonly number[]} */
export const DWEMER_FOES = Object.freeze([
  ...[Rat, Spider, SkeletalSoldier, CenturionSphere, Spider],
  ...[CenturionSphere, FadedGhost, StoneGolem, CenturionSphere, SkeletalWarrior],
  ...[SteamCenturion, IronGolem, Ghost, SteamCenturion, IronGolem],
  ...[SteamCenturion, IronAtronach, Ghost, SteamCenturion, IronAtronach],
]);
