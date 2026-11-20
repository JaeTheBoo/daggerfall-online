// The Elite Gates' spoils (crates/dfo-loot spoils::elite): every Redoubt's list off many seeds, levels, Redoubts,
// lords and claims, the Reliquaries, the lords' named pieces and an elite foe's drop (its draws counted).
import { lootCases } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const tt = await import(`${src}systems/item/itemTemplates.js`);
const EG = await import(`${src}systems/eliteGates/egSpoils.js`);
const EL = await import(`${src}systems/eliteGates/egLordArms.js`);
const EF = await import(`${src}systems/eliteFoes.js`);
const { withRollerLevel } = await import(`${src}systems/loot/lootLevelGate.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { seededRolls } = await import(`${src}systems/seededRolls.js`);

const c = lootCases();
const GROUPS = ['Weapons', 'Armor', 'Jewellery', 'Gems', 'MensClothing', 'WomensClothing', 'Religious', 'UselessItems2'];
c.add('state', [], { customs: Object.fromEntries(GROUPS.map((g) => [g, tt.customItemsForGroup(g)])) });
const counted = (name) => {
  const r = seededRolls(name);
  const f = () => (f.n++, r());
  f.n = 0;
  return f;
};
const seedOf = (i) => {
  const odd = [0, 1, 0xffffffff, -1, 2 ** 40 + 5, 0x5eed];
  return i < odd.length ? odd[i] : Math.floor(seededRolls(`eg seed ${i}`)() * 2 ** 32);
};
const LEVELS = [1, 3, 6, 10, 14, 20, 28, 35, 50, 60, 0, 'x', 7.5];
const LORDS = [...Object.keys(EL.EG_LORD_ARMS), '', 'nobody'];
const on = (i) => i % 13 !== 6;

for (let i = 0; i < 700; i++) {
  const seed = seedOf(i), lv = LEVELS[i % LEVELS.length], w = [1, 2, 3, 4, 5, 7, 10, 13, 15, 20, 21, 25, 40, 0, 2.5][i % 15];
  const o = { lord: LORDS[i % LORDS.length] };
  if (i % 4 === 1) o.pity = [0, 1];
  if (i % 9 === 2) o.goldOnly = true;
  if (i % 3 === 0) o.embers = [1, 3, 5000, 0, -2, 2.5][i % 6];
  setPref('lootRarity', on(i));
  c.add('egList', [seed, lv, w, o, on(i)], EG.egSpoilsList(seed, lv, w, o));
  setPref('lootRarity', true);
}
for (let i = 0; i < 200; i++) {
  const rl = [[1], [5, 10], [3, 3, 3], [], [0, 2, 'x', 7.5, 12], Array.from({ length: 70 }, (_, k) => 1 + (k % 25))][i % 6];
  if (i % 6 === 5 && i > 20) continue;
  c.add('reliquaries', [seedOf(i), LEVELS[i % LEVELS.length], rl], EG.egReliquaryList(seedOf(i), LEVELS[i % LEVELS.length], rl));
}
for (let i = 0; i < 300; i++) {
  const name = `lordArm ${i}`, lord = LORDS[i % LORDS.length], lv = LEVELS[i % LEVELS.length];
  const r = counted(name);
  c.add('lordArm', [name, lord, lv], { out: EL.egLordArm(lord, lv, r), n: r.n });
}
const RL = [null, 1, 5, 12, 30, 60];
for (let i = 0; i < 500; i++) {
  const lv = [1, 2, 4, 8, 15, 25, 40, 60, 0, -3][i % 10], at = RL[i % RL.length];
  const name = `eliteLoot ${i}`;
  const r = counted(name);
  const out = at == null ? EF.eliteLoot(lv, r) : withRollerLevel(at, () => EF.eliteLoot(lv, r));
  c.add('eliteLoot', [name, lv, at], { out, n: r.n });
  const tier = ['common', 'magic', 'rare', 'legendary'][i % 4];
  const r2 = counted(`tiered ${i}`);
  c.add('tieredGear', [`tiered ${i}`, lv, tier], { out: EF.tieredGear(lv, tier, r2), n: r2.n });
}
for (const lv of [1, 2, 3, 5, 8, 12, 20, 30, 45, 60, 99, 0, -5, 3.9]) c.add('eliteRareChance', [lv], EF.eliteRareChance(lv));
for (const [i, e] of [{ eliteFoe: true }, { eliteFoe: true, _eliteLoot: true }, {}, { eliteFoe: true, level: 12 }].entries()) {
  const name = `grant ${i}`;
  const r = counted(name);
  const ent = structuredClone(e);
  EF.grantEliteLoot(ent, i === 3 ? undefined : 9, r);
  c.add('grant', [name, e, i === 3 ? null : 9], { items: ent.items ?? null, n: r.n });
}
console.log(`loot spoils-elite: ${c.write('spoils-elite.json')} cases`);
