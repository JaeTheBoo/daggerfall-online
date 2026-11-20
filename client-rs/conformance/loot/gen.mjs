// The item generator (src/systems/loot/loot.js and its tables, lootDataTables.js, lootThemes.js): the tables it reads,
// the state the client boots it with (the mods' custom rows, MAGIC.DEF, SPELLS.STD, the book shelf) and every roll,
// each on its own seeded dice with the draws it took. The handlers other systems register on a pile and a body are
// taken off, so the cases hold the generator and Roleplay & Realism: Items' own condition roll alone.
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
import { lootCases } from './cases.mjs';

const src = '../../../src/';
await import('../items/boot.mjs');
const loot = await import(`${src}systems/loot/loot.js`);
const tables = await import(`${src}systems/loot/lootDataTables.js`);
const themes = await import(`${src}systems/loot/lootThemes.js`);
const tt = await import(`${src}systems/item/itemTemplates.js`);
const books = await import(`${src}systems/books.js`);
const potions = await import(`${src}systems/potions.js`);
const dyes = await import(`${src}characters/dyes.js`);
const ee = await import(`${src}combat/enemyEquipment.js`);
const rr = await import(`${src}systems/roleplayRealismItems/rriRealism.js`);
const rri = await import(`${src}systems/roleplayRealismItems/rriItems.js`);
const { setModSetting } = await import(`${src}systems/modSettings.js`);
const { ENEMY_BASICS } = await import(`${src}characters/enemy/enemyBasics.js`);
const { readMagicDef } = await import(`${src}formats/magicDef.js`);
const { standardSpellsByIndex } = await import(`${src}systems/spell/standardSpells.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);

// The other systems' extras come off: their bodies are theirs, the Rust caller hands them in.
for (const n of ['REST', 'field-repair-kit', 'healing-potion', 'lockpick']) loot.registerEnemyLootExtra(n, null);
for (const n of ['REST', 'field-repair-kit', 'healing-potion', 'foraging']) loot.registerTabledLootHandler(n, null);
const { FORAGING_VENDOR } = await import(`${src}systems/foraging/foragingInstall.js`).catch(() => ({}));
if (FORAGING_VENDOR) loot.registerTabledLootHandler(FORAGING_VENDOR, null);

const arena = process.env.ARENA2_PATH ?? '/home/claude/dfdata/arena2';
const read = (n) => new Uint8Array(readFileSync(join(arena, n)));
if (!existsSync(join(arena, 'MAGIC.DEF'))) throw new Error(`gen: no ARENA2 at ${arena} (sh tools/fetch-data.sh)`);
const magic = readMagicDef(read('MAGIC.DEF'));
const spells = standardSpellsByIndex(read('SPELLS.STD'));
loot.setMagicItemTemplates(magic);
loot.setSpellRecordsByIndex(spells);

// The shelf: every third classic book priced, the rest on the template's price.
books.clearBookPrices();
const classicIds = books.SHELF_BOOK_IDS.slice(0, books.CLASSIC_BOOK_COUNT);
const prices = classicIds.filter((_, i) => i % 3 === 0).map((id) => [id, 300 + ((id * 37) % 501)]);
for (const [id, p] of prices) books.setBookPrice(id, p);

const c = lootCases();
const GROUPS = ['Weapons', 'Armor', 'MensClothing', 'WomensClothing', 'Books', 'ReligiousItems', 'Gems', 'Jewellery'];
const strip = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

// ---- the state and the tables -------------------------------------------------------------------------------------
const MOBILE_IDS = Object.keys(ENEMY_BASICS).map(Number);
c.add('state', [], {
  customs: Object.fromEntries(GROUPS.map((g) => [g, tt.customItemsForGroup(g)])),
  magic,
  spells: [...spells.entries()],
  bookIds: classicIds,
  bookPrices: prices,
});
c.add('tables', [], {
  matrices: loot.LOOT_MATRICES,
  rriMatrices: rr.RRI_LOOT_MATRICES,
  rriMobKeys: rr.RRI_MOB_LOOT_KEYS,
  itemGroups: loot.ITEM_GROUPS,
  dungeonKeys: loot.DUNGEON_LOOT_KEYS,
  clothingDyes: dyes.CLOTHING_DYES,
  recipeKeys: loot.CLASSIC_RECIPE_KEYS,
  weapons: Object.entries(ee.WEAPONS_ENUM),
  armor: Object.values(ee.ARMOR_ENUM),
  creatureTheme: themes.CREATURE_INGREDIENT_THEME,
  pileMapChances: loot.PILE_MAP_CHANCES,
  recipes: potions.potionRecipeKeys().map((k) => [k, potions.potionRecipeByKey(k).price, potions.potionRecipeByKey(k).textureRecord ?? null]),
  soulPts: Object.fromEntries(MOBILE_IDS.map((id) => [id, ENEMY_BASICS[id]?.soulPts ?? null]).filter(([, v]) => v != null)),
  randomTreasureArchive: tables.RANDOM_TREASURE_ARCHIVE,
  randomTreasureIcons: tables.RANDOM_TREASURE_ICONS,
  dropIconArchives: tables.DROP_ICON_ARCHIVES,
  dropIconIdxs: [...tables.DROP_ICON_IDXS.entries()],
});

// ---- the rolls ----------------------------------------------------------------------------------------------------
/** A seeded stream that counts its draws. */
function dice(name) {
  const r = seededRolls(name);
  const d = () => {
    d.n++;
    return r();
  };
  d.n = 0;
  return d;
}
function roll(fn, name, args, run) {
  const d = dice(name);
  let out;
  try {
    out = strip(run(d));
  } catch (e) {
    out = { threw: true };
  }
  c.add(fn, [name, ...args], { out, draws: d.n });
}

const LEVELS = [1, 2, 3, 5, 8, 10, 12, 15, 20, 25, 30, 40, 60];
const rebalance = (on) => {
  setModSetting(rri.RRI_VENDOR, 'lootRebalance', on);
  setModSetting(rri.RRI_VENDOR, 'conditionBasedPrices', on);
};

for (const on of [true, false]) {
  rebalance(on);
  const tag = on ? 'on' : 'off';
  for (let s = 0; s < 120; s++) {
    const level = LEVELS[s % LEVELS.length];
    roll('createRandomWeapon', `w${tag}${s}`, [level, on], (r) => loot.createRandomWeapon(level, r));
    roll('createRandomArmor', `a${tag}${s}`, [level, on], (r) => loot.createRandomArmor(level, r));
  }
}
rebalance(true);
for (let s = 0; s < 80; s++) {
  const gender = s % 2 ? 'female' : 'male';
  roll('createRandomClothing', `cl${s}`, [gender], (r) => loot.createRandomClothing(gender, r));
  for (const g of Object.keys(loot.ITEM_GROUPS)) roll('createRandomOfGroup', `g${g}${s}`, [g], (r) => loot.createRandomOfGroup(g, r));
  roll('createRandomBook', `bk${s}`, [], (r) => books.createRandomBook(r));
  roll('createRandomPotion', `po${s}`, [], (r) => loot.createRandomPotion(r));
}
for (const k of [...loot.CLASSIC_RECIPE_KEYS, 0, 12345, -1]) roll('createPotion', `cp${k}`, [k], () => loot.createPotion(k));
for (let s = 0; s < 300; s++) {
  const level = LEVELS[s % LEVELS.length];
  const gender = s % 3 ? 'male' : 'female';
  roll('createRegularMagicItem', `mi${s}`, [level, gender, -1], (r) => loot.createRegularMagicItem(magic, level, gender, r));
}
const regular = magic.filter((t) => t.type === 0).length;
for (let i = 0; i <= regular + 1; i++) {
  roll('createRegularMagicItem', `mc${i}`, [7, 'male', i], (r) => loot.createRegularMagicItem(magic, 7, 'male', r, i));
}
const artifacts = magic.filter((t) => t.type === 1 || t.type === 2).length;
for (let i = -1; i <= artifacts; i++)
  for (const gender of ['male', 'female'])
    roll('createArtifact', `art${i}${gender}`, [i, gender], () => loot.createArtifact(magic, i, { gender }));

const KEYS = [...Object.keys(loot.LOOT_MATRICES), 'Z', ''];
const MOBS = [null, ...MOBILE_IDS.slice(0, 40)];
for (const on of [true, false]) {
  rebalance(on);
  const tag = on ? 'on' : 'off';
  for (let s = 0; s < 600; s++) {
    const key = KEYS[s % KEYS.length];
    const level = LEVELS[s % LEVELS.length];
    const gender = s % 2 ? 'female' : 'male';
    const mobileType = MOBS[s % MOBS.length];
    const itemChanceScale = [1, 0.5, 2, 0][s % 4];
    const who = { level, gender };
    roll('generateItems', `gi${tag}${s}`, [key, who, itemChanceScale, mobileType, on], (r) =>
      loot.generateItems(key, who, r, { itemChanceScale, mobileType }),
    );
  }
  for (const mob of MOBILE_IDS) for (const key of ['A', 'K', '-']) c.add('enemyLootTableKey', [mob, key, on], loot.enemyLootTableKey(mob, key));
  for (const key of KEYS) c.add('lootMatrix', [key, on], loot.lootMatrix(key));
}
rebalance(true);

for (let s = 0; s < 200; s++) {
  const chance = [0, 1, 3, 50, 100][s % 5];
  roll('randomlyAddMap', `rm${s}`, [chance], (r) => loot.randomlyAddMap(chance, [], r));
  roll('randomlyAddPotion', `rp${s}`, [chance], (r) => loot.randomlyAddPotion(chance, [], r));
  roll('randomlyAddPotionRecipe', `rr${s}`, [chance], (r) => loot.randomlyAddPotionRecipe(chance, [], r));
}
for (let s = 0; s < 400; s++) {
  const mob = MOBILE_IDS[s % MOBILE_IDS.length];
  const basics = { mapChance: [0, 3, 50, 100][s % 4], lootTableKey: [null, '-', 'A', 'K'][(s >> 2) % 4] };
  roll('addEnemyLootExtras', `ex${s}`, [basics, mob], (r) => loot.addEnemyLootExtras([], basics, r));
}
for (const on of [true, false]) {
  rebalance(on);
  for (let s = 0; s < 400; s++) {
    const key = KEYS[s % KEYS.length];
    const level = LEVELS[s % LEVELS.length];
    const online = s % 3 === 0;
    const base = { level, gender: 'male' };
    roll('pile', `pl${on}${s}`, [key, level, online, on], (r) => {
      const items = loot.generateItems(key, base, r);
      return loot.addPileLootExtras(items, key, r, { level, online });
    });
  }
}
rebalance(true);
for (const lv of [0, 1, 2, 7, 30, -3, 2.9])
  c.add('unlevelPileGold', [lv], loot.unlevelPileGold([{ group: 'Currency', stackCount: 100 }, { group: 'Weapons' }, { group: 'Currency' }], lv));

// The theme pools
for (const mob of [null, ...MOBILE_IDS, 9999])
  for (const tier of ['C1', 'C2', 'C3']) c.add('themedIngredientPool', [mob, tier], themes.themedIngredientPool(mob, tier, [1, 2, 3]));

// The artifact names and the classic flags
for (const n of ['', "Auriel's Bow", 'Ebony Blade', 'the Wabbajack staff', 'Mehrunes Razor', 'nothing', 'Ring of Namira'])
  c.add('legacyGetArtifactSubType', [n], loot.legacyGetArtifactSubType(n));
for (const it of [
  { artifact: true, name: "Auriel's Bow" },
  { artifact: true, name: 'Nope' },
  { artifact: true, shortName: 'Ebony Mail', artifactIndexBitfield: 4 },
  { artifact: true, artifactIndexBitfield: 3, name: 'Wabbajack' },
  { name: 'Wabbajack' },
])
  c.add('legacyArtifactIndexBitfieldCheck', [it], loot.legacyArtifactIndexBitfieldCheck({ ...it }));
for (let i = -1; i < 25; i++) for (const g of ['male', 'female']) c.add('artifactTextureIndices', [i, g], loot.artifactTextureIndices(i, g));

// shownSpellName
const someSpells = [...spells.entries()].slice(0, 30);
for (const [i, rec] of someSpells) {
  c.add('shownSpellName', [{ name: rec.name, index: i }], loot.shownSpellName({ name: rec.name, index: i }));
  c.add('shownSpellName', [{ name: 'Mine', index: i }], loot.shownSpellName({ name: 'Mine', index: i }));
  c.add('shownSpellName', [{ name: String(rec.name).replace(/^!/, ''), index: i }], loot.shownSpellName({ name: String(rec.name).replace(/^!/, ''), index: i }));
}
c.add('shownSpellName', [{ name: 'Made', index: -3 }], loot.shownSpellName({ name: 'Made', index: -3 }));
c.add('shownSpellName', [{ name: 'X' }], loot.shownSpellName({ name: 'X' }));

console.log(`loot gen: ${c.write('gen.json')} cases`);
