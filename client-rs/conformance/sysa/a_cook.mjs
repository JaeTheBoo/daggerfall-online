// Part a's dishes (crates/dfo-sysa cook_items), run on the real JS and recorded for crates/dfo-sysa/tests/a_cook.rs.
import { sysaCases } from './cases.mjs';
import * as cook from '../../../src/systems/cookItems.js';
import { DISHES, dishOf, RECIPES } from '../../../src/net/recipeLaw.js';

const { add, write } = sysaCases();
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
const R = rng(20261123);
const int = (lo, hi) => lo + Math.floor(R() * (hi - lo + 1));
const pick = (l) => l[Math.floor(R() * l.length)];
const clone = (v) => (v === undefined ? null : JSON.parse(JSON.stringify(v)));

add('cook.recipes', [], RECIPES.filter((r) => r.kind === 'dish').map((r) => r.id));
add('cook.dishes', [], DISHES.map((d) => [d.id, d.name, d.templateIndex, Object.entries(d.effect.stats ?? {}), d.effect.stamina ?? null, d.effect.minutes, d.effect.party === true]));
const names = DISHES.map((d) => d.name);
const eff = () => ({
  kind: pick(['fortifyAttribute', 'dishStamina', 'fire']),
  bundleId: pick([1, 2, 3, null]),
  bundleName: pick([...names, 'x']),
  roundsRemaining: int(0, 2000),
  ...(R() < 0.2 ? { ended: true } : {}),
  ...(R() < 0.15 ? { bundleAlly: true } : {}),
});
for (let i = 0; i < 200; i++) {
  const list = Array.from({ length: int(0, 6) }, eff);
  const name = pick(names);
  const rounds = pick([120, 240, 1440, 2160, int(0, 2000)]);
  const e = { activeEffects: clone(list) };
  add('cook.renew', [list, name, rounds], [cook.renewDish(e, name, rounds), e.activeEffects]);
  add('cook.stamina', [list], cook.dishStaminaFactor({ activeEffects: list }));
}
for (let i = 0; i < 120; i++) {
  const d = pick(DISHES);
  const hand = pick([null, 1, 2]);
  const list = Array.from({ length: int(0, 4) }, eff);
  const e = { activeEffects: clone(list), stats: {} };
  const laid = cook.feedEffect(e, d, hand, rng(int(1, 1e9)));
  add('cook.feed', [d.id, hand, list], [clone(laid), clone(e.activeEffects)]);
}
for (const it of [{ templateIndex: 685, recipe: 'stew:north' }, { templateIndex: 688, recipe: 'feast:hearth' }, { templateIndex: 685, recipe: 'stew' }, { templateIndex: 685, recipe: 'tart' }, { templateIndex: 1, recipe: 'stew' }, { templateIndex: 688, recipe: 'nope' }, null]) add('cook.is', [it], cook.isDish(it));
for (const it of [{ chef: true }, { noRot: true }, { chef: true, noRot: true }, {}]) add('cook.hand', [it], cook.handOfDish(it));
for (const n of [...names, 'x']) add('cook.party', [n], cook.isPartyDishSpell(n));
for (const id of ['stew', 'feast', 'tart:south', null]) add('cook.stands', [id], cook.dishStandsLine(id ? dishOf(id) : null));
for (const l of [[], ['Ann'], ['Ann', 'Bo'], ['Ann', '', 'Bo', 'Ann', 'Cy'], [null, 'Z']]) add('cook.shared', [l], cook.feastSharedLine(l));
console.log(`sysa a_cook: ${write('a_cook.json')} cases`);
