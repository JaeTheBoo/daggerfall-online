// The enchant chain against the Rust (crates/dfo-rulese systems::enchanting): enchantments.js classicEnchantmentType,
// and enchanting.js applyEnchantments on a piece and its owner (the created payloads, the unequip, the kept rows,
// the cap, the classic types stored).
import '../items/boot.mjs';
import { ruleseCases, mulberry32 } from './cases.mjs';

const src = '../../../src/';
const { applyEnchantments } = await import(`${src}systems/enchanting.js`);
const { classicEnchantmentType } = await import(`${src}systems/enchantments.js`);
await import(`${src}systems/mysticism.js`); // its import gives the bound soul's payload the gem it takes
const { createEquipTable } = await import(`${src}characters/equipTable.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { LOOT_RARITY_KEY, lootRarityOn } = await import(`${src}systems/loot/lootRarity.js`);

const { add, write } = ruleseCases();
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));

for (const t of ['FeatherWeight', 'ExtraWeight', 'SoulBound', 'HealthLeech', 'PotentVs', 'None', 'nope', '', 7, 0, null, true])
  add('classicType', [t], classicEnchantmentType(t) ?? null);

const r = mulberry32(31);
const pick = (l) => l[Math.floor(r() * l.length)];
const KEYS = ['FeatherWeight', 'ExtraWeight', 'SoulBound', 'HealthLeech', 'PotentVs', 'ExtraSpellPts', 'RegensHealth', 'CastWhenUsed'];
const PIECES = [
  { group: 'Weapons', templateIndex: 113, material: 0 },
  { group: 'Weapons', templateIndex: 120, material: 3, weightInKg: 2.5 },
  { group: 'Armor', templateIndex: 102, material: 515 },
  { group: 'Jewellery', templateIndex: 133 },
  { group: 'UselessItems2', templateIndex: 530, water: 2 },
  { group: 'Weapons', templateIndex: 114, rarity: 'legendary', enchantments: [{ type: 1, param: 2 }] },
  { group: 'Armor', templateIndex: 104, rarity: 'gilded', enchantments: [{ type: 15, param: 0, enchantCost: 200 }] },
  { group: 'Weapons', templateIndex: 115, rarity: 'magic', enchantments: [{ type: 1, param: 2 }] },
];
const trap = (soul) => ({ group: 'MiscItems', templateIndex: 274, trappedSoulType: soul });
for (const on of [true, false]) {
  setPref(LOOT_RARITY_KEY, on);
  for (let n = 0; n < 120; n++) {
    const item = clone(pick(PIECES));
    const rows = Array.from({ length: n % 15 === 0 ? 12 : Math.floor(r() * 4) }, () => {
      const type = pick(KEYS);
      const row = { type, param: type === 'SoulBound' ? pick([0, 3, 7]) : type === 'HealthLeech' ? pick([0, 1]) : pick([0, -1, 2]), enchantCost: 10 };
      if (r() < 0.1) row.parentEnchantment = 'k';
      return row;
    });
    if (r() < 0.2) item.soulBoundReleased = true;
    const owner = r() < 0.75 ? { items: [trap(3), trap(7), { group: 'Weapons', templateIndex: 113 }, trap(3)].filter(() => r() < 0.8) } : null;
    let worn = null;
    if (owner) {
      owner.items.push(item);
      if (r() < 0.5) {
        owner.equip = createEquipTable();
        worn = pick([0, 3, 9]);
        owner.equip.slots[worn] = item;
        item.equipSlot = worn;
      }
    }
    const now = pick([0, 1440.5, 98765]);
    const before = clone({ item, owner: owner && { items: owner.items.filter((x) => x !== item) }, worn });
    let out;
    try {
      applyEnchantments(item, clone(rows), { owner, nowMinutes: now });
      const slots = owner?.equip?.slots;
      out = { item: clone(item), items: clone(owner?.items.filter((x) => x !== item) ?? null), worn: slots && worn != null ? slots[worn] === item : null };
    } catch {
      out = 'throw';
    }
    add('apply', [before, rows, now, lootRarityOn()], out);
  }
}
console.log(`rulese sys_enchanting: ${write('sys_enchanting.json')} cases`);
