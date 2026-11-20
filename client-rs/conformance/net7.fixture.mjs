// dfo-net window_fields: the window fields the JS fills from its own records, recorded off the real JS. Writes
// fixtures/net7/fields.json, read by crates/dfo-net/tests/net7_fields.rs:
// - items: an item's dye, its enhanced page (packPages.js pageOf), whether its row shows a condition (itemLine's
//   test) and a shelf ware's Buy price (enhancedTrade.js quotePriceFor: tradeCost then getTradePrice);
// - armour: the doll's seven numbers (armourCard.js dollArmour) and the overall figure under both struck tables;
// - remote: the remote list's title (enhancedInventory.js remoteModel);
// - marks: the map's circles as readBountyMarks reads them, past the Bay too (readBountyMarksIn over a box that
//   holds every pixel, so only the reader's own checks apply), and over finite boxes (`boxed`).
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

const here = dirname(fileURLToPath(import.meta.url));
const OUT = join(here, 'fixtures', 'net7');
const src = '../../src/';
await import('./items/boot.mjs');
const { pageOf, PAGE_IDS } = await import(`${src}ui/packPages.js`);
const { isSurvivalItem } = await import(`${src}systems/survival/items.js`);
const { tradeCost, getTradePrice } = await import(`${src}systems/tradeModes.js`);
const { isOnlinePage } = await import(`${src}systems/online/onlineLane.js`);
const { rriModule } = await import(`${src}systems/roleplayRealismItems/rriItems.js`);
const { wagonUpkeepRules } = await import(`${src}systems/upkeep/upkeepSwitch.js`);
const { entityArmorDisplayMod } = await import(`${src}systems/entityMods.js`);
const { dollArmour, overallArmour, tenth } = await import(`${src}ui/armourCard.js`);
const { STRUCK_BODY_PARTS } = await import(`${src}combat/formulas.js`);
const { PCAAO_BODY_PARTS } = await import(`${src}combat/pcaao.js`);
const { remoteModel } = await import(`${src}ui/enhanced/enhancedInventory.js`);
const { inventoryItemImage } = await import(`${src}systems/item/itemTemplates.js`);
const { rarityOf } = await import(`${src}systems/loot/lootRarity.js`);
const { isMaterialItem, materialKeys } = await import(`${src}systems/materialsBag.js`);
const { mintMaterialItem } = await import(`${src}systems/professions/profItems.js`);
const { survivalOn } = await import(`${src}systems/survival/switch.js`);
const { readBountyMarksIn, BOUNTY_LEGEND_TEXT, REVENANT_LEGEND_TEXT } = await import(`${src}ui/bounty/bountyMapMark.js`);

// ---- items ----
const ITEMS = [
  { group: 'Weapons', templateIndex: 120, material: 3, currentCondition: 3200, maxCondition: 3200, dye: 4 },
  { group: 'Armor', templateIndex: 102, material: 5, currentCondition: 1500, maxCondition: 4096 },
  { group: 'MensClothing', templateIndex: 154, dye: 10, currentCondition: 90, maxCondition: 140 },
  { group: 'WomensClothing', templateIndex: 135, dye: 300, maxCondition: 0 },
  { group: 'UselessItems1', templateIndex: 83, dye: 2.5 },
  { group: 'PlantIngredients1', templateIndex: 3 },
  { group: 'Gems', templateIndex: 0 },
  { group: 'Books', templateIndex: 277 },
  { group: 'Maps', templateIndex: 278 },
  { group: 'UselessItems2', templateIndex: 580 },
  { group: 'MiscItems', templateIndex: 275 },
  { group: 'MiscItems', templateIndex: 132 },
  { group: 'Jewellery', templateIndex: 133, legacyMagic: [{ type: 1, param: 2 }], maxCondition: 500, currentCondition: 7 },
  { group: 'UselessItems2', templateIndex: 530, currentCondition: 3, maxCondition: 5 },
  { templateIndex: 541, currentCondition: 1, maxCondition: 2 },
  { group: 'UselessItems2', templateIndex: 247, currentCondition: 40, maxCondition: 50 },
  { group: 'Weapons', templateIndex: 113, material: 0, stackCount: 3, currentCondition: 800, maxCondition: 1600 },
  { group: 'Weapons', templateIndex: 120, material: 0 },
  { group: 'Armor', templateIndex: 102, material: 0x203 },
  { group: 'Armor', templateIndex: 102, material: 0x203, dyeColor: 12 },
  { group: 'Weapons', templateIndex: 120, material: 3, artifact: true },
  { group: 'MensClothing', templateIndex: 154, dyeColor: 10 },
];
const CTXS = [
  { quality: 0, skills: { mercantile: 0, personality: 50 } },
  { quality: 14, skills: { mercantile: 60, personality: 70 }, priceAdjustment: 1100 },
  { quality: 3, skills: { mercantile: 5, personality: 30 }, guildFactionId: 40 },
];
const counter = { online: isOnlinePage(), cond: rriModule('conditionBasedPrices'), wear: !!wagonUpkeepRules()?.wearPrices };
const items = ITEMS.map((it) => ({
  item: it,
  // the icon's tint: inventoryItemImage's dye, drawn only where dyeTarget is set
  icon: (({ dye, dyeTarget }) => ({ dye, dyeTarget }))(inventoryItemImage(it) ?? {}),
  page: PAGE_IDS.indexOf(pageOf(it)),
  showsCondition: (it.maxCondition ?? 0) > 0 && !isSurvivalItem(it),
  prices: CTXS.map((ctx) => {
    try {
      const lot = tradeCost('Buy', [it], ctx);
      return getTradePrice('Buy', lot.cost, ctx.quality ?? 0, ctx.skills ?? {}, lot.pieces, lot.resale);
    } catch {
      return null;
    }
  }),
}));

// ---- armour ----
const ENTITIES = [
  { armorValues: [100, 100, 100, 100, 100, 100, 100] },
  { armorValues: [100, 90, 85, 60, 100, 50, 100] },
  { armorValues: [70, 73, 64, 41, 88, 59, 99] },
  { armorValues: [10, null, 85] },
  {},
];
const armour = ENTITIES.map((e) => {
  const mods = Array.from({ length: 7 }, (_, p) => entityArmorDisplayMod(e, p));
  const doll = dollArmour(e);
  return {
    armorValues: e.armorValues ?? null, mods, doll,
    stock: tenth(overallArmour(doll, STRUCK_BODY_PARTS)), redone: tenth(overallArmour(doll, PCAAO_BODY_PARTS)),
  };
});
// the figure on parts with display mods of their own (the doll's numbers as the fold leaves them)
// a lone -1 on the head or the feet rounds to -0 under one table: the plaque still says 0.0
for (const doll of [[3, 0, 5, 9, 2, 7, 1], [-2, 4, 4, 11, 0, 6, 3], [1, 1, 1, 1, 1, 1, 1], [-1, 0, 0, 0, 0, 0, 0], [0, 0, 0, 0, 0, 0, -1]]) {
  armour.push({ doll, stock: tenth(overallArmour(doll, STRUCK_BODY_PARTS)), redone: tenth(overallArmour(doll, PCAAO_BODY_PARTS)) });
}

// ---- the remote list's title ----
const none = () => [];
const REMOTES = [
  [{ fate: { name: 'Grushnak the Butcher' } }, {}],
  [{ fate: {} }, {}],
  [{ fate: { name: '' } }, {}],
  [{ loot: { items: none } }, { usingBag: true, usingWagon: true }],
  [{ loot: { items: none } }, { usingWagon: true, wagonLocal: [] }],
  [{}, { chooseOne: { items: [], title: "Sir Mcmobdon's gear" } }],
  [{}, { chooseOne: { items: [], title: '' } }],
  [{}, { chooseOne: { items: [] } }],
  [{ loot: { items: none, storage: true, title: "The Sea Wolf's hold" } }, {}],
  [{ loot: { items: none, storage: true } }, {}],
  [{ loot: { items: none, title: 'Ignored' } }, {}],
  [{}, { dropped: [] }],
];
const remote = REMOTES.map(([deps, state]) => ({
  fate: deps.fate ? { name: deps.fate.name ?? null } : null,
  usingBag: !!state.usingBag, usingWagon: !!state.usingWagon,
  chooseOne: state.chooseOne ? { title: state.chooseOne.title ?? null } : null,
  loot: deps.loot ? { storage: deps.loot.storage === true, title: deps.loot.title ?? null } : null,
  title: remoteModel(deps, state).title,
}));

// ---- the map's circles ----
const BOUNTIES = [
  { cx: 205.5, cy: 210.5, r: 1.5, label: 'Wolves - Daggerfall', id: 'b1' },
  { cx: 1650.5, cy: -219.5, r: 1.5, label: 'Trolls - past the Bay', id: 'b2' },
  { cx: -300.5, cy: 40.5, r: 1.5 },
  { cx: 10, cy: 10, r: 0, label: 'no radius' },
  { cx: 10, cy: 'x', r: 1.5 },
  null,
  { cx: 12.5, cy: 13.5, r: 1.5, label: 'A label far longer than forty characters is cut there' },
  { cx: 12.5, cy: 13.5, r: 2, label: 7 },
];
const LAIRS = [
  { cx: 226.5, cy: 205.5, r: 1.5, label: 'Grushnak', id: 'r1' },
  { cx: -1200.5, cy: -800.5, r: 1.5, id: 'r2' },
];
for (let i = 0; i < 9; i++) {
  BOUNTIES.push({ cx: 300 + i, cy: 300, r: 1, label: `extra hunt ${i}` });
  LAIRS.push({ cx: 400 + i, cy: 300, r: 1, label: `extra lair ${i}` });
}
const BOX = { x0: -(2 ** 30), y0: -(2 ** 30), w: Infinity, h: Infinity };
const marks = {
  bounties: BOUNTIES, lairs: LAIRS,
  out: [...readBountyMarksIn(() => BOUNTIES, BOX, BOUNTY_LEGEND_TEXT).map((m) => ({ kind: 'Bounty', ...m })),
    ...readBountyMarksIn(() => LAIRS, BOX, REVENANT_LEGEND_TEXT).map((m) => ({ kind: 'Revenant', ...m }))],
};
// and over a finite box (the Bay's own sheet, then a continent frame): the bounds drop a mark before the cap counts
// it, so eight hunts off the map leave the ninth on it drawn
const OFF = [...Array.from({ length: 8 }, (_, i) => ({ cx: 1500.5 + i, cy: 900.5, r: 1.5, label: `off ${i}` })),
  { cx: 205.5, cy: 210.5, r: 1.5, label: 'on the map' }, ...BOUNTIES];
marks.boxed = [{ x0: 0, y0: 0, w: 1000, h: 500 }, { x0: -1234.25, y0: -777.5, w: 3100.5, h: 1900.25 }].map((box) => ({
  box, bounties: OFF,
  out: [...readBountyMarksIn(() => OFF, box, BOUNTY_LEGEND_TEXT).map((m) => ({ kind: 'Bounty', ...m })),
    ...readBountyMarksIn(() => LAIRS, box, REVENANT_LEGEND_TEXT).map((m) => ({ kind: 'Revenant', ...m }))],
}));

mkdirSync(OUT, { recursive: true });
// the plaque's words (armourPlaque's toFixed(1))
for (const a of armour) Object.assign(a, { stockText: a.stock.toFixed(1), redoneText: a.redone.toFixed(1) });
// ---- the loot filter's facts: rarityOf and isMaterialItem ----
const minted = { items: [] };
for (const key of materialKeys().filter((_, i) => i % 7 === 0)) {
  try { const it = mintMaterialItem(key); if (it) minted.items.push(it); } catch { /* a key with no pack form */ }
}
const LOOT = [
  ...ITEMS,
  ...minted.items,
  ...minted.items.slice(0, 4).flatMap((it) => [
    { ...it, questItem: true }, { ...it, equipSlot: 2 }, { ...it, enchantments: [{ type: 1, param: 2 }] }, { ...it, foodStage: 1 },
    { ...it, group: 'Nope' },
  ]),
  { group: 'Weapons', templateIndex: 113, rarity: 'rare' }, { group: 'Weapons', templateIndex: 113, rarity: 'legendary' },
  { group: 'Weapons', templateIndex: 113, rarity: 'artifact' }, { group: 'Weapons', templateIndex: 113, rarity: 'nope' },
  { group: 'Armor', templateIndex: 102, magic: true }, { group: 'Armor', templateIndex: 102, enchantments: [] },
  { group: 'Armor', templateIndex: 102, customEnchantments: [{ effectKey: 'x' }] }, { group: 'Jewellery', templateIndex: 133, rarity: 'gilded', artifact: 0 },
];
const loot = { survival: survivalOn(), rows: LOOT.map((it) => ({ item: it, rarity: rarityOf(it), material: isMaterialItem(it) })) };

writeFileSync(join(OUT, 'fields.json'), JSON.stringify({ counter, ctxs: CTXS, items, armour, remote, marks, loot }));
