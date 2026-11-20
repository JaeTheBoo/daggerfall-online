// Unleveled Loot (crates/dfo-sysb/src/swb/unleveled_loot.rs): unleveledLoot.js's ladders, material rolls, gold and
// the corpse's drops, on seeded rolls and seeded worlds.
import { register } from 'node:module';
register('data:text/javascript,' + encodeURIComponent(`export async function resolve(s, ctx, next) {
  if (s.endsWith('firstVisitPins.js')) return { url: 'data:text/javascript,export const FIRST_VISIT_PINS = {};', shortCircuit: true };
  return next(s, ctx);
}`));
await import('../items/boot.mjs'); // the client's item boot: every template home, Roleplay & Realism: Items on
const u = await import('../../../src/systems/unleveledLoot.js');
const tt = await import('../../../src/systems/item/itemTemplates.js');
const { mulberry32 } = await import('../../../src/combat/blood/bloodArt.js');
const { sysbCases } = await import('./cases.mjs');

const c = sysbCases();
c.add('state', [], { customs: { Armor: tt.customItemsForGroup('Armor'), Weapons: tt.customItemsForGroup('Weapons') } });
for (let d = -2; d <= 20; d++) for (const lv of [1, 5, 20, 30]) c.add('dungeonQuality', [d, lv], u.dungeonQuality(d, lv));
for (const q of [-1, 0, 4, 4.5, 5, 8, 9, 12, 13, 16, 17, 20, NaN]) c.add('shopLevel', [q], u.shopLevel(q));
for (const lv of [-3, 0, 1, 4, 5, 8, 9, 12, 13, 16, 17, 19, 20, 50, 2.5, NaN]) c.add('rampMetal', [lv], u.rampMetal(lv));
const r0 = mulberry32(5);
for (let i = 0; i < 40; i++) {
  const r = mulberry32(i);
  c.add('randomHighTier', [i], u.randomHighTier(r));
}
for (const m of [0, 3, 9, 10, 520, -1]) for (const l of [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], [9, 9, 9, 9, 9, 9, 9, 9, 9, 9], [0, 0, 1, 1, 2, 2, 3, 3, 4, 4]]) c.add('materialSwitch', [m, l], u.materialSwitch(m, l));
void r0;

const LISTS = [[0, 1, 2, 3, 4, 5, 6, 7, 8, 9], [0, 0, 0, 0, 0, 0, 0, 7, 7, 7], [3, 4, 5, 6, 7, 8, 9, 0, 1, 2]];
let world = {};
u.setUnleveledLootWorld({
  playerEntity: () => world.player,
  insideOpenShop: () => world.shop,
  buildingQuality: () => world.quality,
  insideDungeon: () => world.dungeon,
  regionIndex: () => world.region,
  locationDungeonType: () => world.dtype,
});
const pick = (r, a) => a[Math.floor(r() * a.length)];
function seedWorld(r) {
  world = {
    player: { level: pick(r, [1, 3, 10, 25]), stats: { luck: pick(r, [0, 40, 50, 75, 100]) } },
    shop: r() < 0.3, quality: pick(r, [0, 5, 10, 15, 20]), dungeon: r() < 0.4, region: pick(r, [26, 17, 60, -1]),
    dtype: pick(r, [0, 1, 7, 13, 2, 17]),
  };
  return { level: world.player.level, luck: world.player.stats.luck, shop: world.shop, quality: world.quality, dungeon: world.dungeon, region: world.region, dtype: world.dtype };
}
for (let seed = 1; seed <= 40; seed++) {
  const r = mulberry32(seed);
  u._resetUnleveledLoot();
  const steps = [];
  for (let s = 0; s < 12; s++) {
    const w = seedWorld(r);
    const op = Math.floor(r() * 4);
    const list = pick(r, LISTS);
    let ans = null;
    if (op === 0) ans = u.unleveledRandomMaterial(r, list);
    else if (op === 1) ans = u.unleveledRandomArmorMaterial(r, list);
    else if (op === 2) u.unleveledLootPreTransition();
    else u.unleveledLootExteriorTransition();
    steps.push([w, op, list, ans, u._state()]);
  }
  c.add('rolls', [seed], steps);
}
for (let seed = 1; seed <= 10; seed++) {
  const r = mulberry32(seed + 100);
  const items = [];
  for (let i = 0; i < 6; i++) {
    const k = Math.floor(r() * 4);
    if (k === 0) items.push({ group: 'Books', maxCondition: pick(r, [100, 37, undefined]), artifact: r() < 0.2 });
    else if (k === 1) items.push({ group: 'Currency', stackCount: pick(r, [0, 1, 7, 250, undefined]) });
    else items.push({ group: 'Weapons', maxCondition: 50 });
  }
  const before = structuredClone(items);
  const level = pick(r, [1, 3, 40]), luck = pick(r, [0, 55, 100]);
  u._resetUnleveledLoot();
  const n = u.unleveledGoldLootPiles(items, { rolls: mulberry32(seed + 200), level, luck });
  c.add('goldLootPiles', [before, seed + 200, level, luck], [n, items, u._state()]);
}

// the corpse: the mod installed, its switches read through `read`
const settings = { Enabled: true, Iron: 0, Steel: 1, Silver: 2, Elven: 3, Dwarven: 4, Mithril: 5, Adamantium: 6, Ebony: 7, Orcish: 8, Daedric: 9 };
u.installUnleveledLoot({ read: (k) => settings[k] });
// `r` the drop reads is the install's own (the death handler passes it); here unlevelDroppedLoot is asked directly
const FOES = [[31, 'Daedra', null], [29, 'Daedra', null], [26, 'Daedra', null], [27, 'Daedra', null], [24, null, 'Orcs'], [21, null, 'Orcs'], [12, null, 'Orcs'], [7, null, 'Orcs'], [3, null, null], [31, null, 'Orcs']];
for (let seed = 1; seed <= 160; seed++) {
  const r = mulberry32(seed + 1000);
  const [id, affinity, team] = FOES[seed % FOES.length];
  const sw = r() < 0.15 ? { ...settings, Orcish: 3, Daedric: 2 } : r() < 0.15 ? { ...settings, Ebony: 4 } : settings;
  const items = [{ group: 'Currency', templateIndex: 276, stackCount: pick(r, [0, 1, 40, 999]) }, { group: 'Currency', templateIndex: 277, stackCount: 5 }];
  const luck = pick(r, [0, 40, 70, 100, undefined]);
  const level = pick(r, [1, 2, 9, 15, 19, 20, 30, undefined, 0]);
  world = { player: { level: 4, stats: { luck: 60 } }, shop: false, quality: 0, dungeon: false, region: 17, dtype: 0 };
  u._resetUnleveledLoot();
  const entity = { mobileType: id, basics: { affinity, team }, items: structuredClone(items) };
  u.unlevelDroppedLoot(entity, { rolls: mulberry32(seed + 5000), r: (k) => sw[k], luck, level });
  c.add('droppedLoot', [seed + 5000, id, affinity, team, items, luck ?? null, level ?? null, sw], [entity.items, u._state()]);
}
console.log(`sysb swb_unleveled: ${c.write('swb_unleveled.json')} cases`);
