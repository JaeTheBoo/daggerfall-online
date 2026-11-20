// The loot ladder (crates/dfo-loot rarity, level_gate, gems): the ladder's own tables dumped for the crate's copy, and
// every roll driven by seeded dice with its draw count. Writes ladder-table.json and ladder.json.
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const R = await import(`${src}systems/loot/lootRarity.js`);
const G = await import(`${src}systems/loot/lootLevelGate.js`);
const GG = await import(`${src}systems/loot/gemGrades.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);
const { dressClassOf } = await import(`${src}systems/clothingStanding.js`);
const { AETHERIC_RECORDS } = await import(`${src}systems/aetheric.js`);
const { GILDED_RECORDS } = await import(`${src}systems/gilded.js`);

// ---- the ladder's tables -------------------------------------------------------------------------------------------
const table = {
  legendaries: R.allLegendaries().map((l) => ({ ...l, found: R.foundAmong(l.id) })),
  powers: R.LEGENDARY_POWERS,
  rareFlavours: R.RARE_FLAVOURS,
  aetheric: AETHERIC_RECORDS.map((r) => ({ id: r.id, name: r.name, set: r.set })),
  gilded: GILDED_RECORDS.map((r) => ({ id: r.id, name: r.name, group: r.group, hint: r.hint ?? null, power: r.power ?? null, lore: r.lore ?? null })),
  dressClass: Object.fromEntries([...Array(400).keys()].map((t) => [t, dressClassOf({ group: 'MensClothing', templateIndex: t })]).filter(([, c]) => c)),
};
const t = lootCases();
t.add('table', [], table);
console.log(`loot ladder-table: ${t.write('ladder-table.json')} cases`);

// ---- the corpus ----------------------------------------------------------------------------------------------------
const range = (a, b) => Array.from({ length: b - a + 1 }, (_, i) => a + i);
const items = [];
for (const ti of [...range(113, 130), 560, 562, 513, 514]) for (const m of [0, 3, 6, 9]) items.push({ group: 'Weapons', templateIndex: ti, material: m });
for (const ti of [...range(102, 112), ...range(515, 526)]) for (const m of [0, 256, 512, 515, 521]) items.push({ group: 'Armor', templateIndex: ti, material: m });
items.push({ group: 'Armor', templateIndex: 520, material: 0, message: 1 });
for (const ti of range(133, 140)) items.push({ group: 'Jewellery', templateIndex: ti });
for (const ti of range(141, 181)) items.push({ group: 'MensClothing', templateIndex: ti });
for (const ti of range(182, 216)) items.push({ group: 'WomensClothing', templateIndex: ti });
items.push({ group: 'Weapons', templateIndex: 131 }, { group: 'Gems', templateIndex: 2 }, { group: 'Armor', templateIndex: 107, questItem: true });
const clone = (x) => structuredClone(x);
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => (f.n++, r());
  f.n = 0;
  return f;
};

const c = lootCases();
// the gate
for (const lv of [-1, 0, 0.5, 1, 2, 5, 7, 7.9, 8, 9, 10, 11, 12, 13, 14, 15, 16, 30, 1e9, NaN, Infinity, '12', '', null]) {
  c.add('gate', [lv], { rare: G.rareGate(lv), legendary: G.legendaryGate(lv), level: G.gateLevel(lv), held: G.droughtHeld(lv) });
}
// the gems
for (const id of [...GG.ALL_GEM_IDS, 'nope', 'plain-ruby', '']) c.add('gem', [id], { kind: GG.gemKind(id), grade: GG.gemGrade(id), name: GG.GEM_NAMES[id] ?? null, template: GG.gemTemplateOf(id) });
for (const p of [0, 1, 3, 10, 250, 1e6]) for (const g of [...GG.GEM_GRADES, 'x']) c.add('gemPrice', [p, g], GG.gradedGemPrice(p, g));

// the chances
const KINDS = ['corpse', 'pile', 'boss', 'elsewhere'];
const LEVELS = [null, 1, 6, 9, 11, 13, 20];
let k = 0;
for (const kind of KINDS) for (const tier of [0, 1, 4, 9, 18, 30]) for (const boss of [false, true]) for (const luck of [0, 30, 50, 65, 100, 140]) {
  k++;
  const level = LEVELS[k % LEVELS.length];
  const extra = k % 5 === 0 ? { qualityMult: 1.25 } : k % 5 === 1 ? { legendaryTier: tier + 2, legendaryQuality: 1.25, ladder: 0.5 } : k % 5 === 2 ? { weights: { magic: { base: 50, perTier: 5, cap: 300 }, rare: { base: 5, perTier: 2, cap: 100 }, legendary: { base: 0.5, perTier: 0.5, cap: 10 } } } : {};
  const find = [1, 1.25, 3, 0][k % 4];
  const src = { kind, tier, boss, ...extra };
  c.add('chances', [src, luck, find, level], R.rarityChances({ ...src, luck, find, rollerLevel: level }));
  const rolls = counted(`rarity ${k}`);
  const got = [];
  for (let i = 0; i < 20; i++) got.push(R.rollRarity({ ...src, luck, find, rollerLevel: level }, rolls));
  c.add('rollRarity', [`rarity ${k}`, src, luck, find, level], { got, n: rolls.n });
}
for (const luck of [-20, 0, 49, 50, 51, 100, 300]) c.add('luckMult', [luck], R.luckMult(luck));
// the pick
const pool = R.allLegendaries();
for (let i = 0; i < 200; i++) {
  const fam = [null, ...R.FAMILY_IDS][i % 9];
  const sub = pool.filter((_, j) => (j + i) % (1 + (i % 4)) === 0);
  const rolls = counted(`pick ${i}`);
  c.add('pickLegendary', [`pick ${i}`, sub.map((r) => r.id), fam], { id: R.pickLegendary(sub, fam, rolls).id, n: rolls.n });
}
for (const mt of [-1, 0, 1, 15, 34, 40, 128, 146, 147, 3.5, null]) c.add('foeFamily', [mt], R.foeFamily(mt));

// the affixes
const TIERS = ['magic', 'rare', 'legendary', 'common'];
const OPTS = [{}, { byLines: false }, { lean: false }, { fists: false }, { flat: true }];
items.forEach((it, i) => {
  for (const tier of TIERS) {
    for (let s = 0; s < 3; s++) {
      const name = `affix ${i} ${tier} ${s}`;
      const opts = OPTS[(i + s) % OPTS.length];
      const rolls = counted(name);
      c.add('rollAffixes', [name, it, tier, opts], { got: R.rollAffixes(clone(it), tier, rolls, opts), n: rolls.n });
    }
  }
});
// a tier applied
items.forEach((it, i) => {
  for (const tier of TIERS) {
    for (let s = 0; s < 3; s++) {
      const name = `apply ${i} ${tier} ${s}`;
      const fam = [null, ...R.FAMILY_IDS][(i + s) % 9];
      const rolls = counted(name);
      const x = clone(it);
      R.applyRarity(x, tier, rolls, null, { family: fam });
      c.add('applyRarity', [name, it, tier, fam], { item: x, n: rolls.n });
    }
  }
});
console.log(`loot ladder: ${c.write('ladder.json')} cases`);
