// hostCombat.js's loot chain for the client's own foes (spawnEnemyLoot, equipEnemy, rollRoomBonus) and the kit it
// rolls (enemyEquipment.js: equipmentVariantFor, rollEnemyEquipment, enemyArmorValues, equipmentItems), against the
// Rust (crates/dfo-rulesy foe_loot).
//
// The ladder keeps the client's boot finds (the gun's draw, the pellets, the Ayleid stones, the gems).
// Every case runs on its own seeded dice (seededRolls) and records the draws it took. No ARENA2: MAGIC.DEF is never
// read, so the tables' magic items roll nothing, on both sides. The other systems' extras on a looting foe (the rest
// supplies, the field kit, the healing potion, the lockpick) are taken off, as conformance/loot/gen.mjs does: the Rust
// caller hands them in. Roleplay & Realism: Items' own enemy kit (realisticEnemyEquipment) is off: ItemHelper's arm.
await import('../items/boot.mjs');
const src = '../../../src/';
const H = await import(`${src}scenes/hostCombat.js`);
const EE = await import(`${src}combat/enemyEquipment.js`);
const loot = await import(`${src}systems/loot/loot.js`);
const { makeEnemyEntity } = await import(`${src}characters/enemy/enemyEntity.js`);
const { ENEMY_BASICS } = await import(`${src}characters/enemy/enemyBasics.js`);
const { roomRoller, ROOM_BASE_QUARTERS } = await import(`${src}systems/roomLoot.js`);
const { effectiveLevel, lootGateLevel } = await import(`${src}systems/mentorMode.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);
const { setModSetting } = await import(`${src}systems/modSettings.js`);
const { RRI_VENDOR } = await import(`${src}systems/roleplayRealismItems/rriItems.js`);
const { conditionBasedPricesOn } = await import(`${src}systems/roleplayRealismItems/rriRealism.js`);
const { equipTableOf } = await import(`${src}systems/equip.js`);
const tt = await import(`${src}systems/item/itemTemplates.js`);
const books = await import(`${src}systems/books.js`);
const { lootRarityOn, uniqueFinds } = await import(`${src}systems/loot/lootRarity.js`);
await import(`${src}systems/gems.js`);
const { welkyndStone, varlaStone } = await import(`${src}systems/ayleidStones.js`);
const { renownLootQuarters } = await import(`${src}systems/renownLoot.js`);
const { mintHealingPotion, mintMagickaPotion } = await import(`${src}systems/healingSupply.js`);
const { createRestItem, restItemsAvailable, REST_PILE_CHANCES } = await import(`${src}systems/rest/restItems.js`);
import { mkdirSync, writeFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';
import { dirname, join } from 'node:path';

for (const n of ['REST', 'field-repair-kit', 'healing-potion', 'lockpick']) loot.registerEnemyLootExtra(n, null);
setModSetting(RRI_VENDOR, 'realisticEnemyEquipment', false);

const cases = [];
const add = (name, args, answer) => cases.push([name, args, answer === undefined ? null : answer]);
const plain = (v) => JSON.parse(JSON.stringify(v ?? null));
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => (f.n++, r());
  f.n = 0;
  return f;
};

// the supplies a bonus mints (healingSupply.js, restItems.js): the caller's mints, handed to the Rust as they are
add('state', [], {
  conditionBasedPrices: conditionBasedPricesOn(),
  rarityOn: lootRarityOn(),
  ROOM_BASE_QUARTERS,
  own: renownLootQuarters(),
  restOpen: restItemsAvailable(),
  plainFoeLootKeep: [0, 1, 2, 3, 4, 5].map((q) => H.plainFoeLootKeep(q)),
  healing: mintHealingPotion(),
  magicka: mintMagickaPotion(),
  rest: REST_PILE_CHANCES.map(([t]) => [t, createRestItem(t)]),
  // every mod's custom rows a random piece draws among (conformance/loot/gen.mjs's)
  customs: Object.fromEntries(['Weapons', 'Armor', 'MensClothing', 'WomensClothing', 'Books', 'ReligiousItems', 'Gems', 'Jewellery', 'UselessItems2'].map((g) => [g, tt.customItemsForGroup(g)])),
  // the shelf a random book is drawn from (no prices registered: each on the template's price)
  bookIds: books.SHELF_BOOK_IDS.slice(0, books.CLASSIC_BOOK_COUNT),
  // the client's boot finds the ladder rolls (as conformance/loot/piles.mjs records them)
  finds: uniqueFinds().map(({ mint, ...f }) => f),
  welkynd: welkyndStone(),
  varla: varlaStone(),
});

for (const [career, isClass] of [[7, false], [21, false], [8, false], [12, false], [24, false], [3, false], [0, true], [5, true], [17, true]]) {
  const r = counted(`variant ${career} ${isClass}`);
  const got = [];
  for (let i = 0; i < 6; i++) got.push(EE.equipmentVariantFor(career, isClass, r));
  add('equipmentVariantFor', [career, isClass, `variant ${career} ${isClass}`], [got, r.n]);
}

const CAREER = { name: 'Warrior', hitPointsPerLevel: 12, strength: 60, intelligence: 40, willpower: 40, agility: 55, endurance: 60, personality: 40, speed: 50, luck: 50 };
/** The foes: Orcs and Centaurs (their kit's variants), monsters that carry none, class foes (the watch among them). */
const FOES = [
  [7, {}], [12, {}], [24, {}], [21, {}], [8, {}], [0, {}], [15, {}], [133, {}], [128, {}], [140, {}], [145, {}], [146, {}],
  [7, { eliteFoe: true }], [133, { elite: true }], [24, { champion: 'mighty' }], [131, { champion: 'swift' }],
];
const LEVELS = [1, 4, 12, 25, 40];
let k = 0;
for (const [mt, marks] of FOES) {
  for (const lv of LEVELS) {
    k++;
    const basics = ENEMY_BASICS[mt];
    if (!basics) continue;
    const mint = counted(`mint ${mt} ${lv}`);
    const entity = makeEnemyEntity(mt, basics, mt >= 128 ? CAREER : null, lv, mint);
    Object.assign(entity, marks);
    const before = plain(entity);
    const roller = roomRoller(lv, k % 2 ? 'female' : 'male');
    const quarters = k % 5;
    const opts = { quarters, luck: 30 + (k % 4) * 15, find: k % 3 ? undefined : 1.5, lootDropMult: k % 7 === 0 ? 1.2 : 1, lootQualityMult: k % 7 === 0 ? 1.2 : 1 };
    const rolls = counted(`loot ${mt} ${lv} ${k}`);
    const rejects = [];
    const items = H.spawnEnemyLoot(entity, mt, basics, roller, { ...opts, rolls, rejects });
    const slots = equipTableOf(entity);
    add('spawnEnemyLoot', [before, mt, `loot ${mt} ${lv} ${k}`, plain(basics), { level: effectiveLevel(roller), gate: lootGateLevel(roller), female: roller.gender === 'female', ...opts, find: opts.find ?? null }], {
      items: plain(items),
      slots: slots.map((s) => (s ? [items.indexOf(s), plain(s)] : null)),
      armorValues: entity.armorValues,
      weapon: plain(entity.weapon ?? null),
      lootCap: entity.lootCap ?? null,
      rejects: plain(rejects),
      draws: rolls.n,
    });
    // the room's bonus over the rejects: a plain body, a capped one, a pile and a deep pile
    for (const [pile, deepPile] of [[false, false], [true, false], [true, true]]) {
      const br = counted(`bonus ${mt} ${lv} ${k} ${pile} ${deepPile}`);
      const cap = k % 2 ? entity.lootCap ?? null : null;
      const pieces = H.rollRoomBonus({ rolls: br, player: roller, pile, deepPile, rejects: structuredClone(rejects), basics, mobileType: mt, champion: entity.champion ?? null, level: lv, lootCap: cap, baseItems: plain(items), fighters: 1 + (k % 3) });
      add('rollRoomBonus', [`bonus ${mt} ${lv} ${k} ${pile} ${deepPile}`, { basics: plain(basics), pile, deepPile, rejects: plain(rejects), mobileType: mt, champion: entity.champion ?? null, level: lv, lootCap: cap, baseItems: plain(items), fighters: 1 + (k % 3), luck: 50 }], { pieces: plain(pieces), draws: br.n });
    }
  }
}

const out = join(dirname(fileURLToPath(import.meta.url)), '..', 'fixtures', 'dfo-rulesy');
mkdirSync(out, { recursive: true });
const text = JSON.stringify(cases);
if (text.length >= 1_500_000) throw new Error(`c_foe_loot.json: ${text.length} bytes, over 1.5 MB`);
writeFileSync(join(out, 'c_foe_loot.json'), text);
console.log(`c_foe_loot: ${cases.length} cases, ${text.length} bytes`);
