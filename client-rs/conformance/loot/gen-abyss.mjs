// An Ocean Hole's abyss's loot (src/systems/loot/abyssLoot.js): the bonus magic items and the upgrade over a rolled
// pile and the worn pieces, on seeded dice.
import { readFileSync } from 'node:fs';
import { join } from 'node:path';
import { lootCases } from './cases.mjs';

const src = '../../../src/';
await import('../items/boot.mjs');
const loot = await import(`${src}systems/loot/loot.js`);
const { upgradeAbyssLoot } = await import(`${src}systems/loot/abyssLoot.js`);
const { readMagicDef } = await import(`${src}formats/magicDef.js`);
const { standardSpellsByIndex } = await import(`${src}systems/spell/standardSpells.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);
const { setModSetting } = await import(`${src}systems/modSettings.js`);
const rri = await import(`${src}systems/roleplayRealismItems/rriItems.js`);

const arena = process.env.ARENA2_PATH ?? '/home/claude/dfdata/arena2';
loot.setMagicItemTemplates(readMagicDef(new Uint8Array(readFileSync(join(arena, 'MAGIC.DEF')))));
loot.setSpellRecordsByIndex(standardSpellsByIndex(new Uint8Array(readFileSync(join(arena, 'SPELLS.STD')))));
setModSetting(rri.RRI_VENDOR, 'lootRebalance', true);
setModSetting(rri.RRI_VENDOR, 'conditionBasedPrices', true);

const c = lootCases();
const KEYS = ['A', 'C', 'F', 'K', 'Q', 'T', 'LR1', '-', 'I'];
for (let s = 0; s < 300; s++) {
  const key = KEYS[s % KEYS.length];
  const level = [1, 5, 12, 20, 33][s % 5];
  const gender = s % 2 ? 'female' : 'male';
  const base = seededRolls(`ab-base${s}`);
  const items = loot.generateItems(key, { level, gender }, base);
  const extra = [
    { group: 'Weapons', templateIndex: 116, material: s % 10, variant: 0, value: 9, flags: 4, isIdentified: true, foundCondition: 3, enchantments: s % 3 ? [] : [{ type: 4, param: 1 }] },
    { group: 'Armor', templateIndex: 102, material: [0, 256, 259, 512, 520, 521, 7][s % 7], variant: s % 5, foundCondition: 4, selfMended: 2 },
    { group: 'Armor', templateIndex: 102, material: 512, questItem: true },
    { group: 'Weapons', templateIndex: 513, material: 1 },
  ];
  items.push(...extra.slice(0, 1 + (s % 4)));
  const worn = s % 2 ? [{ group: 'Weapons', templateIndex: 131, material: 0, stackCount: 12 }, { group: 'Armor', templateIndex: 108, material: 256, variant: 4 }] : [];
  const args = [`ab${s}`, key, JSON.parse(JSON.stringify(items)), JSON.parse(JSON.stringify(worn)), { level, gender }];
  const r = seededRolls(`ab${s}`);
  let draws = 0;
  const d = () => (draws++, r());
  upgradeAbyssLoot(key, items, worn, d, { level, gender });
  c.add('upgradeAbyssLoot', args, { items, worn, draws });
}
console.log(`loot gen-abyss: ${c.write('gen-abyss.json')} cases`);
