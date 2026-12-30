// @ts-check
// Which special gems a piece takes. A weapon gem goes in any weapon, Hand Wraps among them. A technique gem goes in a
// weapon of the technique's own kind that has no technique yet, or in Gauntlets. An armour gem goes in armour, an
// accessory gem in an accessory. A piece holds one gem of an effect, a weapon one Brand and one Mind.
import { techniqueById, techniqueFamily } from '../../combat/technique/techniqueRoster.js';
import { socketGearOf } from '../loot/socketGear.js';
import { isShieldPiece } from '../loot/affixShape.js';
import { setGemsIn } from './setGems.js';

/** @typedef {import('../../net/specialGemLaw.js').SpecialGem} SpecialGem */

/** The Brands: each turns half of the weapon's damage into its element. */
export const BRANDS = Object.freeze(['firebrand', 'frostbrand', 'stormbrand', 'venombrand', 'spellbrand']);
/** The Minds: each adds damage of its element for Intelligence. */
export const MINDS = Object.freeze(['mindOfFire', 'mindOfFrost', 'mindOfStorms', 'mindOfVenom', 'mindOfMagic']);

/** Whether a piece is of the kind a gem goes in, whatever is set in it already. @param {any} item @param {SpecialGem} gem */
export function isGemsPiece(item, gem) {
  const gear = socketGearOf(item);
  if (!gear) return false;
  if (gem.type !== 'technique') return gem.type === gear && (!gem.isForShield || isShieldPiece(item));
  const family = techniqueFamily(item);
  return family !== null && techniqueById(gem.effect)?.families.includes(family) === true;
}

/** Whether a piece has a technique of its own, as found gear may. @param {any} item */
const hasOwnTechnique = (item) =>
  (Array.isArray(item?.affixes) ? item.affixes : []).some((/** @type {any} */ line) => line?.id === 'technique');

/**
 * Why a gem cannot join the ones set in a piece, or null: 'fit' (another kind of piece), 'same' (the gem is in it
 * already), 'technique' (the weapon has one), 'brand' or 'mind' (it holds one).
 * @param {any} item @param {SpecialGem} gem @param {readonly SpecialGem[]} [others] the gems it sits beside
 * @returns {'fit'|'same'|'technique'|'brand'|'mind'|null}
 */
export function gemFitProblem(item, gem, others = setGemsIn(item).map((held) => held.gem)) {
  if (!isGemsPiece(item, gem)) return 'fit';
  if (others.some(({ id }) => id === gem.id)) return 'same';
  if (gem.type === 'technique' && (hasOwnTechnique(item) || others.some(({ type }) => type === 'technique')))
    return 'technique';
  const holds = (/** @type {readonly string[]} */ kind) =>
    kind.includes(gem.effect) && others.some(({ effect }) => kind.includes(effect));
  if (holds(BRANDS)) return 'brand';
  return holds(MINDS) ? 'mind' : null;
}

/** Whether every special gem set in a piece may be there together. @param {any} item */
export function validSetGems(item) {
  const gems = setGemsIn(item).map((held) => held.gem);
  return gems.every((gem, at) => gemFitProblem(item, gem, gems.slice(0, at)) === null);
}
