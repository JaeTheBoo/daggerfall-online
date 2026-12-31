// @ts-check
// What the affixes that add no damage (supportAffixes.js) give their wearer together. The totals (affixTotals.js) ride the
// entity's modifiers (entityMods.js `support`), so a formula reads one number. A weapon's own two kinds are read off the
// weapon that struck.
import { playerInPvpFight } from '../../combat/pvpPotions.js';
import { drainFoeFatigue } from '../../characters/enemy/foeFatigue.js';
import { entitySupport, registerEntityFold } from '../entityMods.js';
import { playerDoor } from '../playerDoor.js';
import { spireRoomNow } from '../sigil/sigilSetPowers.js';
import { FATIGUE_MULTIPLIER } from '../statMods.js';
import { heldTotal, wornTotals } from './affixTotals.js';
import { SUPPORT_MOST, isSupportKind } from './supportAffixes.js';

/** The kinds a weapon carries for its own hits alone. */
const STRIKE_KINDS = Object.freeze(['wearying', 'weakening']);
/** The kinds that count nowhere in an Elite Gate, whose jumps and runs are proven for the game's own fastest body. */
const NOT_IN_THE_SPIRE = Object.freeze(['springstep', 'longStride']);

/** The most a kind gives together: its top, or no top for the one that has none. @param {string} id */
const mostOf = (id) => /** @type {Record<string, number>} */ (SUPPORT_MOST)[id] ?? Infinity;

/** The totals of the kinds that a wearer has at all times. @param {any} entity */
function supportTotals(entity) {
  const inSpire = spireRoomNow() != null;
  const counts = (/** @type {any} */ line) =>
    isSupportKind(line?.id) &&
    line.id !== 'tongues' &&
    !STRIKE_KINDS.includes(line.id) &&
    !(inSpire && NOT_IN_THE_SPIRE.includes(line.id));
  return wornTotals(entity, counts, mostOf);
}

/** Where the player stood when {@link supportPlaceMoved} was last asked: in an Elite Gate, in a fight with a player. */
let stood = { spire: false, fight: false };
/** Whether the player's place moved since this was last asked, so that other totals work and the entity must fold again. */
export function supportPlaceMoved() {
  const was = stood;
  stood = { spire: spireRoomNow() != null, fight: playerInPvpFight() };
  return stood.spire !== was.spire || stood.fight !== was.fight;
}

/**
 * What the weapon that struck, or a fist's wraps, gives of a weapon's own kind on each hit, at its top at most.
 * @param {any} held @param {'wearying' | 'weakening'} id @returns {number}
 */
export const strikeSupport = (held, id) => heldTotal(held, id, SUPPORT_MOST[id]);

/**
 * A hit of the player's landed on `target` with `held`, and it drains the foe's fatigue as a Wearying weapon says. A foe
 * with none left staggers (characters/enemy/foeFatigue.js). A game server's door drains the foes it runs.
 * @param {any} held @param {any} target the struck foe's entity
 */
export function wearyingStrike(held, target) {
  const points = strikeSupport(held, 'wearying');
  const door = points > 0 ? playerDoor() : null;
  const foe = door?.foes().find((one) => one.entity === target);
  if (foe && !foe.dead) (door?.drainFatigue ?? drainFoeFatigue)(foe, points * FATIGUE_MULTIPLIER);
}

/** What an act's report says of the player's Gatherer, for the service that rolls the harvest: nothing where none is worn.
 * @param {any} entity @returns {{ gatherer?: number }} */
export function gathererWord(entity) {
  const gatherer = entitySupport(entity, 'gatherer');
  return gatherer > 0 ? { gatherer } : {};
}

registerEntityFold('supportAffixes', (/** @type {any} */ entity) => {
  const support = supportTotals(entity);
  return support ? { support } : null;
});
