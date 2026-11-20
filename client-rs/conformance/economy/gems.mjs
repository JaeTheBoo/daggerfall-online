// The graded gems (src/systems/gems.js): writes fixtures/economy/gems.json for crates/dfo-economy/tests/gems.rs. Every
// roll takes its draws from a list the case names, so the Rust reads the same draws; `used` is how many it took.
import * as G from '../../../src/systems/gems.js';
import { GEM_IDS, GEM_GRADES, gemId, gemTemplateOf, GEM_NAMES, luckMult } from '../../../src/systems/loot/lootRarity.js';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { economyCases } from './cases.mjs';

const c = economyCases();
let seed = 0x9e3779b9;
const rnd = () => {
  seed = (seed + 0x6d2b79f5) | 0;
  let t = Math.imul(seed ^ (seed >>> 15), 1 | seed);
  t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
};
const pick = (xs) => xs[Math.floor(rnd() * xs.length)];
const drawsOf = (draws) => {
  let i = 0;
  return { rolls: () => draws[i++], used: () => i };
};
const on = (v) => setPref('lootRarity', v);

c.add('const', [], {
  GEM_GRADE_PRICE: G.GEM_GRADE_PRICE,
  GEM_GRADE_RARITY: G.GEM_GRADE_RARITY,
  GEM_FIND: G.GEM_FIND,
  GEM_GRADE_BANDS: G.GEM_GRADE_BANDS,
  GEM_BOSS_TIERS: G.GEM_BOSS_TIERS,
  BOSS_GEMS: G.BOSS_GEMS,
  BOSS_GEM_SOURCE: G.BOSS_GEM_SOURCE,
  GEM_IDS,
  GEM_GRADES,
});
c.add('rows', [], G.GEM_GRADE_ROWS);
const ids = [...GEM_IDS.flatMap((k) => GEM_GRADES.map((g) => gemId(k, g))), '', 'plain-ruby', 'ruby-chipped', 'chipped-',
  'Ruby', 'chipped-ruby-x', 'perfect-amber', 'flawless-', '-ruby', 'pearl'];
for (const id of ids) c.add('gem', [id], { template: gemTemplateOf(id), name: GEM_NAMES[id] ?? null, mint: G.mintGem(id) });
for (const luck of [-1000, -20, 0, 1, 49.9, 50, 50.9, 55, 99, 100, 101, 200, NaN, Infinity, 2 ** 32 + 60]) c.add('luckMult', [luck], luckMult(luck));

const kinds = ['corpse', 'pile', 'boss', 'chest', 'corpse'];
const tiers = [-5, 0, 1, 3, 4.9, 5, 7.5, 10, 14, 15, 16, 19, 20, 21, 40, NaN, 1e10, -0];
const lucks = [0, 30, 50, 75, 100, 200, -20, 55.9, NaN];
const sourceOf = () => ({ kind: pick(kinds), tier: pick(tiers), boss: rnd() < 0.2, luck: pick(lucks) });
for (const ladder of [false, true]) {
  on(ladder);
  for (let k = 0; k < 150; k++) {
    const s = sourceOf();
    c.add('gemFindChance', [s, ladder], G.gemFindChance(s));
  }
}
c.add('gemFindChanceDefault', [], G.gemFindChance());
for (const t of tiers) for (const boss of [false, true]) c.add('gemGradeBand', [t, boss], G.GEM_GRADE_BANDS.indexOf(G.gemGradeBand({ tier: t, boss })));
const edges = [0, 0.3, 0.7, 0.69999, 0.999999, 1, -0.1, NaN, 0.125, 0.875, 0.5];
for (let k = 0; k < 400; k++) {
  const s = sourceOf();
  const draws = Array.from({ length: 3 }, () => (rnd() < 0.15 ? pick(edges) : rnd()));
  const d1 = drawsOf(draws);
  c.add('rollGem', [s, draws], { gem: G.rollGem(s, d1.rolls), used: d1.used() });
  for (const ladder of [false, true]) {
    on(ladder);
    const low = [rnd() * 0.06, ...draws];
    const d2 = drawsOf(low);
    c.add('rollGemFind', [s, ladder, low], { gems: G.rollGemFind(s, d2.rolls), used: d2.used() });
  }
}
on(true);
const d0 = drawsOf([0.01, 0.5, 0.5]);
c.add('rollGemFindNull', [[0.01, 0.5, 0.5]], { gems: G.rollGemFind(null, d0.rolls), used: d0.used() });
for (const boss of ['gate', 'serpent', 'abyss', 'warden', '']) {
  for (const ladder of [false, true]) {
    on(ladder);
    for (let k = 0; k < 6; k++) {
      const draws = Array.from({ length: 4 }, () => (rnd() < 0.15 ? pick(edges) : rnd()));
      const d = drawsOf(draws);
      c.add('bossGems', [boss, ladder, draws], { gems: G.bossGems(boss, d.rolls), used: d.used() });
    }
  }
}

console.log(`gems.json: ${c.write('gems.json')} cases`);
