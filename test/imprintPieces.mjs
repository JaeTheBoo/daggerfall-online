// @ts-check
// Legendaries, Rares and imprint gems for the tests of the imprint gem.
import { createHash } from 'node:crypto';
import { setPref, _resetForTests } from '../src/systems/uiPrefs.js';
import * as LR from '../src/systems/loot/lootRarity.js';
import { mintGem, mintImprintGem } from '../src/systems/gems.js';
import { setImprintGemSwitch } from '../src/net/imprintGemSwitch.js';
import { setRealmLocked } from '../src/systems/item/itemBound.js';
import { createWeapon } from '../src/combat/enemyEquipment.js';
import { mintCondition } from '../src/systems/item/itemTemplates.js';
import { welkyndShards } from '../src/systems/gate/gateSpoils.js';
import { mintPiece } from '../src/systems/smithItems.js';
import { MASTERWORK, recipeById } from '../src/net/recipeLaw.js';
import { MINT_V_GEMCRAFT, MINT_V_MASTER } from '../src/net/productRecord.js';
import { rollMasterLines } from '../src/net/masterLaw.js';

/** The first template of women's clothing. */
const FIRST_WOMENS_TEMPLATE = 182;

/** The tiers on, the gems open and no piece locked by the realm: what each test starts from. */
export function freshImprints() {
  _resetForTests();
  setPref('lootRarity', true);
  setImprintGemSwitch(null);
  setRealmLocked(null);
}
/** A piece's id, the same for the same name. @param {string} name */
export const uidOf = (name) => createHash('sha256').update(name).digest('hex').slice(0, 16);
/** Even dice from a seed. @param {number} seed */
export const dice = (seed) => () => {
  seed = (seed * 1103515245 + 12345) & 0x7fffffff;
  return (seed >>> 8) / 0x800000;
};
/** A known Legendary weapon of record `id`. @param {string} [id] @param {string} [name] names its id @returns {any} */
export function legendary(id = 'nightwhisper', name = id) {
  const record = LR.legendaryById(id);
  return Object.assign(LR.applyRarity(createWeapon(record.templates?.[0] ?? 113, 1), 'legendary', dice(1), [record]), {
    isIdentified: true,
    uid: uidOf(name),
  });
}
/** A known Rare longsword with `sockets`, or a Rare of another weapon. @param {string} [name]
 *  @param {{ sockets?: string[], template?: number, seed?: number }} [piece] @returns {any} */
export function rareWeapon(name = 'rare', { sockets = [LR.SOCKET_EMPTY], template = 120, seed = 5 } = {}) {
  const item = LR.applyRarity(createWeapon(template, 1), 'rare', dice(seed));
  delete item.socket;
  delete item.sockets;
  return Object.assign(item, { isIdentified: true, uid: uidOf(name), ...(sockets.length ? { sockets } : {}) });
}
/** A known Rare garment of `template`. @param {number} template @param {string} [name] @returns {any} */
export function rareGarment(template, name = 'garment') {
  const group = template >= FIRST_WOMENS_TEMPLATE ? 'WomensClothing' : 'MensClothing';
  const item = mintCondition({ group, templateIndex: template, name: 'garment', flags: 0, variant: 0 });
  return Object.assign(LR.applyRarity(item, 'rare', dice(3)), { isIdentified: true, uid: uidOf(name) });
}
/** What a Master's work of each kind here is made with: its three gems, the affix chosen from each, and the lines an
 *  older work of it signed, in the Legendary range. */
const MASTER_CHOICES = Object.freeze({
  'longsword:daedric': {
    gems: ['ruby', 'malachite', 'sapphire'],
    keys: ['damage', 'stat:strength', 'elemental:frost'],
    signed: [['damage', 31], ['stat', 12, 'strength'], ['elemental', 8, 'frost']],
  },
  'cuirass:ebony': {
    gems: ['diamond', 'malachite', 'ruby'],
    keys: ['armor', 'weight', 'thorns'],
    signed: [['armor', 15], ['stat', 12, 'strength'], ['resist', 40, 'fire']],
  },
  'ring:platinum:set': {
    gems: ['amber', 'diamond', 'jade'],
    keys: ['stat:luck', 'resist:magic', 'focus'],
    signed: [['stat', 12, 'luck'], ['resist', 40, 'magic'], ['stat', 11, 'willpower']],
  },
  'garment-141:standard': {
    gems: ['turquoise', 'ruby', 'sapphire'],
    keys: ['standing:nobility', 'warmth', 'dry'],
    signed: [['standing', 6, 'nobility'], ['warmth', 8], ['dry', 40]],
  },
});
/** The recipes `masterWork` makes: a weapon, a piece of armour, an accessory and a garment. */
export const MASTER_RECIPES = Object.freeze(Object.keys(MASTER_CHOICES));
/** A Master's work as its record mints it: a Rare, or with `isOlder` the Legendary of no power that one was before.
 *  @param {string} recipe one of MASTER_RECIPES @param {{ isOlder?: boolean, sockets?: string[] }} [piece] @returns {any} */
export function masterWork(recipe, { isOlder = false, sockets = [] } = {}) {
  const { gems, keys, signed } = MASTER_CHOICES[recipe];
  const made = { recipe, quality: MASTERWORK, seed: 4242, maker: 'Mac', marked: true };
  const affixes = rollMasterLines(
    recipeById(recipe),
    gems.map((kind) => `gem:perfect-${kind}`),
    keys,
    made.seed,
  );
  const claims = isOlder
    ? { ...made, version: MINT_V_MASTER, lines: signed }
    : { ...made, version: MINT_V_GEMCRAFT, gemCraft: { affixes, marks: [], curse: null } };
  const name = `${isOlder ? 'older ' : ''}${recipe}`;
  return Object.assign(mintPiece(claims, uidOf(name)), { uid: uidOf(name), ...(sockets.length ? { sockets } : {}) });
}
/** An imprint gem of `id`'s power. @param {string} [id] @param {string} [name] @param {{ bound?: boolean }} [marks] @returns {any} */
export const imprintGem = (id = 'nightwhisper', name = `gem of ${id}`, marks) =>
  Object.assign(mintImprintGem(id, marks), { uid: uidOf(name) });
/** What making one gem costs besides the Legendary, and more. @param {number} [shards] @param {string} [stone] */
export const makings = (shards = 25, stone = 'flawless-ruby') => [welkyndShards(shards), mintGem(stone)];
