// @ts-check
// What quickens a character's attacks. The affix Flurry (damageAffixes.js) and the gem of Rising Tempo: every melee swing,
// as one more pace modifier of the swing's law (characters/weaponStates.js), and every shot of a bow, whose reload runs on
// the same law. A bow's arrow flies faster too, its aim closes sooner, and the wait for a shot at full damage is shorter
// (combat/bowBloom.js). A gun keeps its own clock. Swift Technique: the wait after a weapon technique. The game server
// reads them all from the seat's record.
import { registerSwingPaceMod } from '../../characters/weaponStates.js';
import { registerBowQuickness } from '../../combat/bowBloom.js';
import { entityMight } from '../entityMods.js';
import { playerDoor } from '../playerDoor.js';
import { tempoPct } from '../specialGems/attackNotes.js';

/** How much faster than its weapon a character attacks for its gear now, in per cent. @param {any} entity
 *  @returns {number} */
export const attackSpeedPct = (entity) => entityMight(entity, 'flurry') + tempoPct(entity);

/**
 * How long a character waits after a weapon technique before its next, in seconds.
 * @param {any} entity @param {{ cooldown: number }} rule the technique's own rule (combat/technique/techniqueRoster.js)
 * @returns {number}
 */
export const techniqueCooldown = (entity, rule) => rule.cooldown * (1 - entityMight(entity, 'swiftTechnique') / 100);

registerSwingPaceMod('attackSpeed', (/** @type {any} */ ctx) => attackSpeedPct(ctx.entity));
registerBowQuickness(() => attackSpeedPct(playerDoor()?.player?.()));
