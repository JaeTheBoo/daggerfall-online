// smithItems.js against crates/dfo-rulesd systems::smith_items: the repair kits (targets, a kit used, its answer), the
// field kit's roll, and the craft's words.
import { kitMends, kitCeiling, kitGives, repairKitTargets, repairKitUse, kitCeilingText, kitMetalName, craftedText, storedText, maybeAddFieldKit, FIELD_KIT } from '../../../src/systems/smithItems.js';
import { setItemFields } from '../../../src/systems/item/itemTemplates.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const c = rulesdCases();
const r = mulberry32(17);
const piece = () => {
  const weapon = r() < 0.6;
  const t = weapon ? [113, 114, 120, 121, 131][Math.floor(r() * 5)] : [102, 103, 108][Math.floor(r() * 3)];
  const metal = Math.floor(r() * 4);
  const mat = weapon ? metal : r() < 0.2 ? 256 : 512 + metal;
  const it = setItemFields({ group: weapon ? 'Weapons' : 'Armor', templateIndex: t, material: mat });
  it.maxCondition = [50, 100, 1200, 0][Math.floor(r() * 4)];
  it.currentCondition = Math.floor(r() * it.maxCondition);
  if (r() < 0.3) it.equipSlot = 1;
  if (r() < 0.1) it.maker = 'Bo';
  return it;
};
const kit = (k) => ({ group: 'UselessItems2', templateIndex: 692, ...k });
const KITS = [kit({ kitMetal: 0 }), kit({ kitMetal: 1 }), kit({ kitMetal: 2, quality: 3 }), kit({ fieldKit: true }), kit({ kitMetal: 1.5 }), { templateIndex: 5 }, kit({ kitMetal: 3, quality: 4 })];
for (const k of KITS) {
  c.add('ceilingText', [k], kitCeilingText(k));
  c.add('metalName', [k], kitMetalName(k));
  for (let n = 0; n < 12; n++) {
    const it = piece();
    c.add('mends', [k.fieldKit ? 'any' : k.kitMetal ?? null, it], kitMends(k.fieldKit ? FIELD_KIT : k.kitMetal, it));
    c.add('ceiling', [it, k], kitCeiling(it, k));
    c.add('gives', [it, k], kitGives(it, k));
  }
}
for (let s = 0; s < 80; s++) {
  const items = Array.from({ length: 2 + Math.floor(r() * 6) }, piece);
  const k = structuredClone(KITS[s % KITS.length]);
  const at = Math.floor(r() * (items.length + 1));
  items.splice(at, 0, k);
  const before = structuredClone(items);
  c.add('targets', [before, at], repairKitTargets(k, items).map((x) => items.indexOf(x)));
  const choose = s % 3 === 0, aim = s % 5 === 0 ? Math.floor(r() * items.length) : null;
  const res = repairKitUse(k, items, { chooseTarget: choose, target: aim == null ? null : items[aim] });
  const out = res.kind === 'chooseTarget' ? { choose: res.targets.map((x) => before.findIndex((_, i) => items[i] === x)), labels: res.labels } : { text: res.text, refused: !!res.refused };
  c.add('use', [before, at, choose, aim], { out, items });
}
for (const pcs of [[], [{ name: 'Apple Pie', group: 'UselessItems2', templateIndex: 1500, dish: true }], [{ name: 'x', stackCount: 20, ...setItemFields({ group: 'Weapons', templateIndex: 131, material: 0 }) }],
  [setItemFields({ group: 'Weapons', templateIndex: 120, material: 5 })], [{ ...setItemFields({ group: 'Weapons', templateIndex: 120, material: 0 }), quality: 2 }],
  [{ ...setItemFields({ group: 'Weapons', templateIndex: 120, material: 0 }), quality: 0 }], [{ ...setItemFields({ group: 'Weapons', templateIndex: 120, material: 0 }), quality: 4, maker: 'Ann' }],
  [{ ...setItemFields({ group: 'Weapons', templateIndex: 120, material: 0 }), quality: 9 }], [{ ...setItemFields({ group: 'Weapons', templateIndex: 113, material: 1 }) }, {}],
  [{ group: 'Furniture', templateIndex: 2, name: 'Oak Table' }]])
  c.add('crafted', [pcs], craftedText(pcs));
for (const [nm, n] of [['Ram Kit', 1], ['Ram Kit', 3], ['Ladder', 0]]) c.add('stored', [nm, n], storedText(nm, n));
for (let s = 0; s < 30; s++) { const items = []; const hit = maybeAddFieldKit(items, [3, 6, 50][s % 3], mulberry32(s)); c.add('fieldKit', [[3, 6, 50][s % 3], s], [hit, items.length]); }
console.log(`sys_smith_items: ${c.write('sys_smith_items.json')} cases`);
