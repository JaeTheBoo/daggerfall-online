// Players who wear trade-offs, for the tests: one ring or amulet a trade-off, put on through the equip table's own door.
import { equipItem } from '../src/systems/equip.js';
import { mintCondition } from '../src/systems/item/itemTemplates.js';

/** The jewellery templates that share no equip slot past two pieces: amulets, bracelets, marks and rings. */
const TEMPLATES = Object.freeze([133, 134, 135, 138]);

/** A Rare piece of jewellery that carries trade-off `id`. */
export function tradeoffPiece(id, templateIndex = TEMPLATES[0]) {
  return mintCondition({
    group: 'Jewellery',
    templateIndex,
    flags: 0,
    rarity: 'rare',
    isIdentified: true,
    affixes: [{ id: 'tradeoff', param: id, value: 1, gemTable: 'ruby', strength: 'twisted' }],
  });
}

/** Puts one piece on `entity` for each trade-off of `ids`, and answers the pieces. */
export function wearTradeoffs(entity, ...ids) {
  return ids.map((id, index) => {
    const piece = tradeoffPiece(id, TEMPLATES[index % TEMPLATES.length]);
    entity.items.push(piece);
    equipItem(entity, piece);
    return piece;
  });
}

/** A player of 100 health and 100 magicka with nothing on. */
export const plainPlayer = (more = {}) => ({
  isPlayer: true,
  items: [],
  stats: {
    strength: 50,
    intelligence: 50,
    willpower: 50,
    agility: 50,
    endurance: 50,
    personality: 50,
    speed: 50,
    luck: 50,
  },
  skills: new Array(35).fill(30),
  level: 5,
  career: {},
  activeEffects: [],
  health: 100,
  maxHealth: 100,
  magicka: 100,
  maxMagicka: 100,
  ...more,
});
