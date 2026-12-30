// Characters who wear special gems, for the tests: the gems in a weapon in each hand, a piece of armour each and a ring
// or an amulet each, put on through the equip table's own door.
import { SPECIAL_GEMS } from '../src/net/specialGemLaw.js';
import { createWeapon } from '../src/combat/enemyEquipment.js';
import { equipItem } from '../src/systems/equip.js';
import { mintCondition, setItemFields } from '../src/systems/item/itemTemplates.js';
import { setGemValue } from '../src/systems/specialGems/setGems.js';
import { freshRecord } from './gemRecords.mjs';

const LONGSWORD = 120;
const IRON = 1;
/** Cuirass, helm, greaves, boots and gauntlets. */
const ARMOUR = Object.freeze([102, 107, 104, 108, 103]);
const JEWELLERY = Object.freeze([133, 134, 135, 138]);

/** The gem that holds an effect or a technique. @param {string} effect */
export const gemOfEffect = (effect) => {
  const gem = SPECIAL_GEMS.find((one) => one.effect === effect);
  if (!gem) throw new Error(`no gem holds ${effect}`);
  return gem;
};

/** Sets gems in a piece's sockets by their effects. @param {any} piece @param {readonly string[]} effects */
export const setGems = (piece, effects) =>
  Object.assign(piece, {
    rarity: piece.rarity ?? 'rare',
    isIdentified: true,
    sockets: effects.map((effect) => setGemValue(gemOfEffect(effect).id, freshRecord())),
  });

/** A longsword with gems. @param {readonly string[]} effects */
export const gemSword = (...effects) => setGems(createWeapon(LONGSWORD, IRON), effects);
const armour = (index) =>
  mintCondition(setItemFields({ group: 'Armor', templateIndex: ARMOUR[index], material: 0x0200, flags: 0 }));
const jewel = (index) =>
  mintCondition({ group: 'Jewellery', templateIndex: JEWELLERY[index % JEWELLERY.length], flags: 0 });

/** Puts a piece on. @param {any} entity @param {any} piece */
function wear(entity, piece) {
  entity.items.push(piece);
  equipItem(entity, piece);
  return piece;
}

/**
 * Puts gems on `entity` by their effects: those of a weapon in one longsword, and a piece each for the others.
 * @param {any} entity @param {...string} effects @returns {any[]} the pieces, in the order they went on
 */
export function wearGems(entity, ...effects) {
  const of = (type) => effects.filter((effect) => gemOfEffect(effect).type === type);
  const held = [...of('weapon'), ...of('technique')];
  return [
    ...(held.length ? [wear(entity, gemSword(...held))] : []),
    ...of('armour').map((effect, index) => wear(entity, setGems(armour(index), [effect]))),
    ...of('accessory').map((effect, index) => wear(entity, setGems(jewel(index), [effect]))),
  ];
}
