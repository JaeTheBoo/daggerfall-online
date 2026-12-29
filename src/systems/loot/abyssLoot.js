// @ts-check
// An Ocean Hole's abyss's loot (There's a Hole in the Bottom of the Ocean's OnTableLootSpawned and OnEnemyLootSpawned):
// a pile or a body rolled in the abyss gains the bonus Magic pieces its loot key's MI column gives, then UpgradeLoot
// raises its plain pieces a material. The page's listeners (scenes/ohLootHost.js) and the game server's room rolls
// (game-server/src/abyssLoot.js) call this one upgrade, so a room's list is the same on both.
import { addBonusMagicLoot, upgradeLoot } from '../../world/oceanHoles.js';
import { getMagicItemTemplates, lootMatrix } from './loot.js';
import { rollMagicDrop } from './magicPiece.js';
import { customItemClass } from '../roleplayRealismItems/rriItems.js';
import { setItemFields, mintCondition } from '../item/itemTemplates.js';
import { weaponOfMaterial, armorOfMaterial, withoutDaedric } from '../../combat/enemyEquipment.js';
import { isEnchanted } from '../inventory.js';

/** A material the abyss may raise a piece to: any but Daedric, which is made at the forge, so an Orcish piece stays. */
const raisable = (material) => withoutDaedric(material) === material;

/**
 * The abyss's upgrade of a list rolled from loot key `key`: AddBonusMagicLoot off the key's MI (CreateRandomMagicItem
 * at the roller's level and gender), then UpgradeLoot over the whole list, the bonus in and `worn` with it. Every draw
 * is on `rolls`, the roll's own dice. @param {string} key @param {any[]} items @param {any[]} worn
 * @param {() => number} rolls @param {{ level: number, gender: string }} roller
 */
export function upgradeAbyssLoot(key, items, worn, rolls, roller) {
  addBonusMagicLoot(lootMatrix(key).MI, items, () => {
    const t = getMagicItemTemplates();
    return t ? mintCondition(setItemFields(rollMagicDrop(t, roller, rolls))) : null;
  }, rolls);
  upgradeLoot(worn.length ? [...new Set([...items, ...worn])] : items, {
    // A departure from UpgradeLoot, which raises Orcish to Daedric: a remint refused leaves the piece as it was
    remintWeapon: (ti, m) => (raisable(m) ? weaponOfMaterial(ti, m) : null),
    // ApplyArmorSettings: the variant kept
    remintArmor: (ti, m, v) => (raisable(m) ? armorOfMaterial(ti, m, v) : null),
    // UpgradeLoot passes over a mod's own item class, and a Magic piece's affixes were rolled for the piece it is
    isCustom: (/** @type {any} */ it) => !!customItemClass(it.templateIndex) || !!it.rarity,
    isEnchanted,
  });
}
