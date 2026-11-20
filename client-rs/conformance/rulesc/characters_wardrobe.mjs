// The wardrobe (src/characters/wardrobe.js) against crates/dfo-rulesc/src/characters/wardrobe.rs:
// fixtures/rulesc/characters_wardrobe.json. Every role and gender over many seeds and cuts, the kits by tier, the
// hint's reads and the role test on dressed and broken looks.
import * as W from '../../../src/characters/wardrobe.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases, mutants } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
add('consts', [], { roles: W.WARDROBE_ROLES, kits: W.ARMOR_KITS, tiers: W.CLOTHING_TIERS, sil: W.SILHOUETTES, beast: W.WARDROBE_BEAST_RACES, cloaks: [W.MENS.casualCloak, W.MENS.formalCloak, W.WOMENS.casualCloak, W.WOMENS.formalCloak] });
for (const h of [0, 1, -1, 0x7fffffff, 2 ** 32, 2 ** 32 + 5, 1.5, -0, 2 ** 53, NaN]) add('wmix', [h], W.wmix(h));
for (const [ws, h] of [[[1, 2, 3], 5], [[0, 0], 7], [[-1, 2], 3], [[0.5, 0.25], 1], [[], 4], [[92, 8, 0, 0], 4294967295]]) add('weighted', [ws, h], W.weighted(ws, h));
const rnd = mulberry32(7);
const roles = [...W.ROLE_NAMES, 'nobody', undefined, null, 'toString'];
const looks = [];
for (let k = 0; k < 500; k++) {
  const role = roles[k % roles.length];
  const o = { role, gender: k % 3 ? 'male' : 'female', seed: k % 50 === 0 ? -5 - k : Math.floor(rnd() * 2 ** 32), cut: [null, 'robe', 'skirt', 'pants', 'x'][k % 5] };
  if (role === undefined) delete o.role;
  const d = W.dressPerson(o);
  add('dressPerson', [o.role, o.gender, o.seed, o.cut], d);
  looks.push({ gender: o.gender, items: d.items, npc: d.npc, role: d.role });
}
for (const kit of ['knight', 'fighter', 'rogue', 'nope']) for (const tier of [-1, 0, 1, 2, 3, 4, 2.7]) for (let s = 0; s < 6; s++) {
  const seed = Math.floor(rnd() * 2 ** 32);
  add('armorKit', [kit, tier, seed], W.armorKit(kit, tier, seed));
}
for (const [s, t, lo, hi] of [[5, 2, 0, 3], [-1, 9, 2, 1], [2 ** 33, 1.5, -4, 2]]) add('npcHint', [s, t, lo, hi], W.npcHint(s, t, lo, hi));
const sample = looks[3];
for (const m of mutants({ npc: { seed: 77, tier: 1, lo: 0, hi: 2 } })) {
  add('npcHintOf', [m], W.npcHintOf(m));
  add('npcKeyOf', [m], W.npcKeyOf(m));
}
for (const l of looks.slice(0, 120)) {
  const worn = l.items.map((it, i) => ({ ...it, kind: it.group === 'Armor' ? 'armor' : 'clothing', templateIndex: i % 7 ? it.templateIndex : 'x' }));
  add('withNpcPicks', [worn, l.npc], W.withNpcPicks(worn, l.npc));
  add('npcFaceOf', [l.npc.seed], W.npcFaceOf(l.npc));
}
for (const [i, l] of looks.entries()) for (const role of [l.role, W.ROLE_NAMES[i % W.ROLE_NAMES.length], 'nope']) if (i % 4 === 0) add('wornByRole', [l, role], W.wornByRole(l, role));
for (const m of mutants(sample, undefined, 3).filter((x) => Array.isArray(x.items) && x.items.every((it) => it && typeof it === 'object'))) add('wornByRole', [m, sample.role], W.wornByRole(m, sample.role));
add('wornByRole', [null, 'noble'], W.wornByRole(null, 'noble'));
console.log(`characters_wardrobe: ${write('characters_wardrobe.json')} cases`);
