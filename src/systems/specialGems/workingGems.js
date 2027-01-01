// @ts-check
// Which special gems work on a character: the effects of the gems in what they wear, each once however many pieces hold
// it, and of those the three weapon, three armour and two accessory effects the player chose, else the first by the
// equip table. The others do nothing. All of them sleep with loot rarity off and in a duel, as every power of the loot
// does, and a gem whose switch is off is as good as not worn. The page and the game server both read this.
import { equipTableOf } from '../equip.js';
import { specialGemWorks } from '../../net/specialGemSwitch.js';
import { countedPieces, lootRarityOn } from '../loot/lootRarity.js';
import { ownPowers } from '../ownPowers.js';
import { setsDueling } from '../sigil/sigilSets.js';
import { GEMS_AT_ONCE, heldGemPicks, turnedOff, withPick } from './gemPicks.js';
import { setGemsIn } from './setGems.js';

/** @typedef {import('../../net/specialGemLaw.js').SpecialGem} SpecialGem */
/** @typedef {import('./gemPicks.js').GemPlace} GemPlace */

/**
 * Every gem a character wears whose effect can work, each effect once, in the equip table's order. Techniques are not
 * among them. None with loot rarity off.
 * @param {any} entity @returns {SpecialGem[]}
 */
export function wornGems(entity) {
  if (!entity || !lootRarityOn()) return [];
  const byEffect = new Map();
  for (const item of countedPieces(Object.values(equipTableOf(entity)).filter(Boolean)))
    for (const { gem } of setGemsIn(item))
      if (gem.type !== 'technique' && specialGemWorks(gem.id) && !byEffect.has(gem.effect))
        byEffect.set(gem.effect, gem);
  return [...byEffect.values()];
}

/** The gems of one place that work, of those worn there: the ones turned on, then the others not turned off.
 *  @param {SpecialGem[]} worn @param {string[]} picks @param {GemPlace} place */
function workingAt(worn, picks, place) {
  const here = worn.filter((gem) => gem.type === place && !picks.includes(turnedOff(gem.effect)));
  const chosen = picks.flatMap((word) => here.filter((gem) => gem.effect === word));
  return [...chosen, ...here.filter((gem) => !chosen.includes(gem))].slice(0, GEMS_AT_ONCE[place]);
}

/** The gems that work on a character when nothing sleeps. @param {any} entity @returns {SpecialGem[]} */
export function chosenGems(entity) {
  const worn = wornGems(entity);
  if (!worn.length) return worn;
  const picks = heldGemPicks(entity.gemPicks);
  return /** @type {GemPlace[]} */ (Object.keys(GEMS_AT_ONCE)).flatMap((place) => workingAt(worn, picks, place));
}

/** The effects that work on a character now: none for another player's stand-in or in a duel.
 *  @param {any} entity @returns {ReadonlySet<string>} */
export const workingEffects = (entity) =>
  new Set(ownPowers(entity) && !setsDueling() ? chosenGems(entity).map((gem) => gem.effect) : []);

/** The effects that work now of the gems set in one weapon: only its own hits set them off.
 *  @param {any} entity @param {any} weapon @returns {string[]} */
export function weaponEffects(entity, weapon) {
  const held = setGemsIn(weapon);
  if (!held.length) return [];
  const working = workingEffects(entity);
  return [...new Set(held.map(({ gem }) => gem.effect))].filter((effect) => working.has(effect));
}

/**
 * Turns a worn effect on or off for `entity`. One turned on works from now: with its place full, the effect turned on
 * longest ago gives way.
 * @param {any} entity @param {string} effect @returns {boolean} whether the choice changed
 */
export function toggleGem(entity, effect) {
  const gem = wornGems(entity).find((worn) => worn.effect === effect);
  if (!gem) return false;
  const place = /** @type {GemPlace} */ (gem.type);
  const working = chosenGems(entity)
    .filter((one) => one.type === place)
    .map((one) => one.effect);
  const picks = heldGemPicks(entity.gemPicks);
  if (working.includes(effect)) {
    entity.gemPicks = withPick(picks, turnedOff(effect));
    return true;
  }
  const on = [...working, effect].slice(-GEMS_AT_ONCE[place]);
  const others = picks.filter(
    (word) => word.startsWith('-') || !wornGems(entity).some((one) => one.type === place && one.effect === word),
  );
  entity.gemPicks = on.reduce(withPick, others);
  return true;
}
