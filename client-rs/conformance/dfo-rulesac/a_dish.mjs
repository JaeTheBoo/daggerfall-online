// src/systems/cookItems.js dishUse - a dish eaten from the pack - against the Rust (crates/dfo-rulesac dish_use).
//
// Each case runs the real dishUse. With the arc on it calls C&C's eatFood (survival/items.js), which the Rust takes as
// a seam: the case first runs eatFood on a copy with the same die and carries its answer and the pack it left. The
// bundle effects.js assignModBundle made is carried too (its id is a module counter), read off the effects after.
import { rulesacCases, mulberry32 } from './cases.mjs';

const src = '../../../src/';
await import(`${src}systems/professions/profTemplates.js`); // the dishes' food rows (registerFoods)
const cook = await import(`${src}systems/cookItems.js`);
const { eatFood } = await import(`${src}systems/survival/items.js`);
const { foodName } = await import(`${src}systems/survival/food.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
const { survivalRules } = await import(`${src}systems/survival/switch.js`);
const { SURVIVAL_RULES } = await import(`${src}systems/survival/difficulty.js`);
const { inflictDisease } = await import(`${src}systems/diseases.js`);
const { DISHES } = await import(`${src}net/recipeLaw.js`);

const { add, write } = rulesacCases();
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));
const RECIPES = ['stew:north', 'stew:south', 'supper:north', 'supper:south', 'tart:north', 'tart:south', 'feast:hearth'];
const NAMES = DISHES.map((d) => d.name);

for (let seed = 1; seed <= 260; seed++) {
  const R = mulberry32(seed * 977 + 5);
  const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
  const pick = (l) => l[Math.floor(R() * l.length)];
  const tier = pick([false, 'casual', 'hard', 'boons']);
  setPref('survival', tier);
  const recipe = pick(RECIPES);
  /** @type {any} */
  let item = cook.mintDish({ recipe, maker: null, hand: pick([null, null, 1, 2]) }, '0123456789abcdef');
  if (R() < 0.08) item = { ...item, recipe: pick(['stew', 'nope']) };
  if (R() < 0.05) item = { ...item, templateIndex: 1 };
  if (R() < 0.3) item.foodStage = pick([1, 2, 3, 4]);
  if (R() < 0.2) item.stackCount = int(2, 4);
  const collection = Array.from({ length: int(0, 3) }, (_, i) => ({ templateIndex: 300 + i, name: `junk${i}` }));
  const at = R() < 0.85 ? int(0, collection.length) : -1;
  if (at >= 0) collection.splice(at, 0, item);
  const eff = () => ({
    kind: pick(['fortifyAttribute', 'dishStamina', 'fire']),
    bundleId: pick([90001, 90002, 90003, null]),
    bundleName: pick([...NAMES, 'x']),
    roundsRemaining: pick([0, 60, 120, 1440, 2160, 5000, int(0, 3000)]),
    ...(R() < 0.15 ? { ended: true } : {}),
  });
  const hasEntity = R() < 0.9;
  const now = pick([0, 100, 5000, int(0, 200000)]);
  const lastAte = R() < 0.5 ? now - int(0, 1000) : undefined;
  const entity = hasEntity
    ? { activeEffects: Array.from({ length: int(0, 4) }, eff), stats: { luck: int(0, 100) }, survival: lastAte == null ? undefined : { lastAte, thirst: int(0, 50), notes: {} } }
    : null;
  const peers = pick([null, ['Ann'], ['Ann', 'Bo'], ['Ann', 'Bo', 'Ann'], []]);
  const shared = [];
  const doorOn = R() < 0.7;
  cook.setFeastShare(doorOn ? (sp, name) => { shared.push([clone(sp), name]); return peers ?? []; } : null);
  const dieSeed = int(1, 1e9);

  // the eat seam's answer, off a copy with the same die
  const before = { item: clone(item), collection: clone(collection), entity: clone(entity), at };
  let eat = null;
  if (tier !== false) {
    const c2 = clone(collection), e2 = clone(entity);
    const it2 = at >= 0 ? c2[at] : clone(item);
    const out = eatFood(it2, c2, { entity: e2, now, rolls: mulberry32(dieSeed), currentDay: Math.trunc(now / 1440), inflict: inflictDisease, rules: survivalRules() ?? SURVIVAL_RULES.casual });
    eat = [clone(out), c2];
  }
  const ids = new Set((entity?.activeEffects ?? []).map((a) => a.bundleId));
  const out = cook.dishUse(item, collection, { entity, nowMinute: now, rolls: mulberry32(dieSeed) });
  const made = (entity?.activeEffects ?? []).find((a) => a.bundleId != null && !ids.has(a.bundleId));
  let bundle = null;
  if (made) { bundle = clone(made); delete bundle.stat; delete bundle.magnitude; }
  add('dishUse', [before.item, before.collection, before.at, before.entity?.activeEffects ?? null, tier !== false, eat, foodName(before.item), bundle, doorOn ? (peers ?? []) : null],
    [clone(out), collection, entity ? clone(entity.activeEffects) : null, shared]);
}
cook.setFeastShare(null);
console.log(`dfo-rulesac a_dish: ${write('a_dish.json')} cases`);
