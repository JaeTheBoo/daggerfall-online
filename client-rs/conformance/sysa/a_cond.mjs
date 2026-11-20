// Part a's condition mend on load (crates/dfo-sysa condition_repair), run on the real JS and recorded for
// crates/dfo-sysa/tests/a_cond.rs. Deterministic: every draw is a seeded mulberry32.
import { sysaCases } from './cases.mjs';
import { rriOn } from '../items/boot.mjs';
import * as cr from '../../../src/systems/conditionRepair.js';
import { ITEM_TEMPLATES, mintCondition } from '../../../src/systems/item/itemTemplates.js';
import { conditionMultipliersByMaterial } from '../../../src/characters/weapons.js';

const { add, write } = sysaCases();
rriOn(); // the mod on, its patches laid, as the client boots
function rng(seed) {
  let a = seed >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let t = a;
    t = Math.imul(t ^ (t >>> 15), t | 1);
    t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}
const R = rng(20261124);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const opt = (p, o) => (R() < p ? o : {});

// never-minted wearables, and records the mend must leave alone
for (let i = 0; i < 300; i++) {
  const items = Array.from({ length: int(0, 6) }, () => {
    const group = pick(['Weapons', 'Weapons', 'Armor', 'MensClothing', 'WomensClothing', 'Jewellery', 'Books', 'Gems']);
    const ti = group === 'Weapons' ? int(113, 131) : group === 'Armor' ? int(102, 108) : group === 'Jewellery' ? int(133, 140) : int(141, 200);
    if (R() < 0.05) return pick([null, 3, 'x']);
    return { group, templateIndex: ti, ...opt(0.7, { material: int(0, 11) }), ...opt(0.5, { currentCondition: pick([0, 5, -0.5]) }), ...opt(0.15, { maxCondition: pick([null, 40]) }) };
  });
  const before = clone(items);
  const n = cr.repairUnmintedConditions(items);
  add('cr.unminted', [before], [n, clone(items)]);
}
// weapons on old pools, on the one pool, and on neither
for (let i = 0; i < 700; i++) {
  const ti = pick([int(113, 131), 131, 113]);
  const material = pick([int(0, 9), undefined, 12]);
  const quality = pick([undefined, undefined, int(0, 4), 7]);
  const it = { group: pick(['Weapons', 'Weapons', 'Weapons', 'Armor']), templateIndex: ti };
  if (material !== undefined) it.material = material;
  if (quality !== undefined) it.quality = quality;
  const mult = conditionMultipliersByMaterial[material] ?? 4;
  const row = ITEM_TEMPLATES[ti]?.hitPoints ?? 0;
  const pools = [Math.trunc((row * mult) / 4), mintCondition({ group: 'Weapons', templateIndex: ti, ...(material !== undefined ? { material } : {}) }).maxCondition, int(1, 3000)];
  let max = pick(pools);
  if (quality !== undefined && R() < 0.7) max = Math.round(max * ([0.75, 1, 1.15, 1.3, 1.3][quality] ?? 1));
  it.maxCondition = max;
  it.currentCondition = pick([max, 0, int(0, max), 'x', undefined]);
  if (it.currentCondition === undefined) delete it.currentCondition;
  Object.assign(it, opt(0.2, { foundCondition: int(0, max) }), opt(0.2, { selfMended: int(0, 40) }), opt(0.05, { magic: [1] }), opt(0.03, { artifact: true }), opt(0.03, { repairData: { d: 1 } }));
  const before = clone(it);
  const moved = cr.repoolWeapon(it);
  add('cr.repool', [before], [moved, clone(it)]);
}
for (const q of [{ group: 'Weapons', templateIndex: 113, material: 5 }, { group: 'Weapons', templateIndex: 113, material: 2 }, { group: 'Armor', templateIndex: 113, material: 5 }]) add('cr.dagger', [q], cr.isQuestionsDagger(q));

console.log(`sysa a_cond: ${write('a_cond.json')} cases`);
