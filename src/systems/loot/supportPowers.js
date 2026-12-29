// @ts-check
// What the affixes that add no damage (supportAffixes.js) give their wearer together. Every worn line of a kind is
// summed at what it pays and held to the kind's top, and the totals ride the entity's modifiers (entityMods.js
// `support`), so a formula reads one number. A weapon's own two kinds are read off the weapon that struck. All of it
// sleeps for another player's stand-in, with loot rarity off, and in any fight with a player. The page and the game server
// read the same totals: the server from the seat's record.
import { playerInPvpFight } from '../../combat/pvpPotions.js';
import { drainFoeFatigue } from '../../characters/enemy/foeFatigue.js';
import { entitySupport, registerEntityFold } from '../entityMods.js';
import { equipTableOf } from '../equip.js';
import { ownPowers } from '../ownPowers.js';
import { playerDoor } from '../playerDoor.js';
import { setsDueling } from '../sigil/sigilSets.js';
import { spireRoomNow } from '../sigil/sigilSetPowers.js';
import { FATIGUE_MULTIPLIER } from '../statMods.js';
import { lineWorth } from './lineWorth.js';
import { countedPieces, lootRarityOn, readLines, validAffix } from './lootRarity.js';
import { SUPPORT_MOST, isSupportKind } from './supportAffixes.js';

/** The kinds a weapon carries for its own hits alone. */
const STRIKE_KINDS = Object.freeze(['wearying', 'weakening']);
/** The kinds that count nowhere in an Elite Gate, whose jumps and runs are proven for the game's own fastest body. */
const NOT_IN_THE_SPIRE = Object.freeze(['springstep', 'longStride']);

/** What a kind is summed under: a sworn Revenant's elements each on their own. @param {{ id: string, param?: any }} line */
const totalKey = (line) => (line.id === 'swornElement' ? `swornElement.${line.param}` : line.id);
/** The most a total may be: its kind's top, or no top for the one that has none. @param {string} key */
const mostOf = (key) => /** @type {Record<string, number>} */ (SUPPORT_MOST)[key.split('.')[0]] ?? Infinity;

/** The lines of this file's kinds a piece carries, as the loot's readers read them. @param {any} piece @returns {any[]} */
const supportLines = (piece) =>
  readLines(piece).filter((line) => isSupportKind(line?.id) && line.id !== 'tongues' && validAffix(line));

/**
 * The totals of everything `entity` wears, each at its top at most, or null where none works.
 * @param {any} entity @returns {Record<string, number> | null}
 */
function supportTotals(entity) {
  if (!ownPowers(entity) || !lootRarityOn() || setsDueling() || playerInPvpFight()) return null;
  const inSpire = spireRoomNow() != null;
  /** @type {Record<string, number>} */
  const totals = {};
  for (const piece of countedPieces(Object.values(equipTableOf(entity)).filter(Boolean))) {
    for (const line of supportLines(piece)) {
      if (STRIKE_KINDS.includes(line.id) || (inSpire && NOT_IN_THE_SPIRE.includes(line.id))) continue;
      const key = totalKey(line);
      totals[key] = Math.min(mostOf(key), (totals[key] ?? 0) + lineWorth(line.id, line.param, line.value));
    }
  }
  return totals;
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
export function strikeSupport(held, id) {
  if (!held || !lootRarityOn() || setsDueling()) return 0;
  const total = supportLines(held)
    .filter((line) => line.id === id)
    .reduce((sum, line) => sum + line.value, 0);
  return Math.min(SUPPORT_MOST[id], total);
}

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
