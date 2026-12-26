// A player body for the armour tests: its three resisting attributes at one number, bare or in a whole suit.
import { EQUIP_SLOTS, equipTableOf } from '../src/systems/equip.js';

const stats = (value) => ({ strength: value, intelligence: 50, willpower: value, agility: 50, endurance: value, personality: 50, speed: 50, luck: 50 });
/** A bare player with Strength, Willpower and Endurance at `value`. */
export const playerBody = (value = 50) => ({ isPlayer: true, level: 5, stats: stats(value), skills: {}, items: [], health: 50, maxHealth: 60 });
/** The seven pieces of a suit, each its template and its slot. */
const PIECES = [[102, 'ChestArmor'], [103, 'LegsArmor'], [107, 'Head'], [104, 'LeftArm'], [105, 'RightArm'], [106, 'Gloves'], [108, 'Feet']];
/** `entity` in a whole suit of `material` at `condition` of 1,000. */
export function inSuit(entity, material, condition = 1000) {
  const table = equipTableOf(entity);
  for (const [templateIndex, slot] of PIECES) table[EQUIP_SLOTS[slot]] = { group: 'Armor', templateIndex, material, maxCondition: 1000, currentCondition: condition };
  return entity;
}
/** Armor materials a suit is made of. */
export const LEATHER = 0;
export const DAEDRIC = 0x209;
