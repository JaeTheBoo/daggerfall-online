// Crafting writs as the client shows and fills them (src/net/craftWritLaw.js) for crates/dfo-economy/src/craft_writ.rs:
// the pack's goods a delivery takes and the Work tab's words. The products, recipes and names are written as data.
import * as K from '../../../src/net/craftWritLaw.js';
import { RECIPES, DISHES } from '../../../src/net/recipeLaw.js';
import { hallPosterName } from '../../../src/net/npcChapterLaw.js';
import { professionName } from '../../../src/net/professionLaw.js';
import { economyCases } from './cases.mjs';

const c = economyCases();
const add = (name, args, fn) => c.add(name, args, fn(...args));

const keys = [...K.WRIT_POTIONS.map((p) => `potion:${p.id}`), ...DISHES.map((d) => `dish:${d.id}`), ...K.WRIT_KITS.map((r) => r.id), 'potion:none', 'dish:none', 'kit:none', 'other:x'];
const products = keys.map(K.craftProductOf).filter(Boolean).map((p) => ({ key: p.key, kind: p.kind, id: p.id, name: p.name, tier: p.tier, faction: p.faction, potionKey: K.writPotionKey(p.key) }));
c.add('products', [], products);
c.add('dishRecipes', [], RECIPES.filter((r) => r.kind === 'dish').map((r) => r.id));
const factions = [...new Set([...products.map((p) => p.faction), 0, 1, 2, 3, 40, 41, 99999])];
c.add('guildNames', [], factions.map((f) => [f, hallPosterName(f)]));
c.add('trackNames', [], ['provisioning', 'smithing', 'alchemy', 'nothing'].map((t) => [t, professionName(t)]));
c.add('constants', [], {
  CRAFT_WRITS_PER_DAY: K.CRAFT_WRITS_PER_DAY, CRAFT_WRIT_SLOTS: K.CRAFT_WRIT_SLOTS, CRAFT_PAY_PCT: K.CRAFT_PAY_PCT,
  CRAFT_PAY_FLOOR: K.CRAFT_PAY_FLOOR, CRAFT_WRIT_PAY_MAX: K.CRAFT_WRIT_PAY_MAX, CRAFT_WRIT_QTY_MAX: K.CRAFT_WRIT_QTY_MAX,
});

const potion = products.find((p) => p.kind === 'potion');
const potion2 = products.filter((p) => p.kind === 'potion')[1];
const dish = products.find((p) => p.kind === 'dish');
const kit = products.find((p) => p.kind === 'kit');
const dishRecipe = RECIPES.find((r) => r.kind === 'dish' && r.id.startsWith(`${dish.id}:`)).id;
const prov = (n) => n.toString(16).padStart(16, '0');
const bottle = (key, extra = {}) => ({ group: 'UselessItems1', templateIndex: 83, potionRecipeKey: key, ...extra });
const pack = [
  bottle(potion.potionKey, { stackCount: 3 }),
  bottle(potion.potionKey, { potent: true, stackCount: 2 }),
  bottle(potion.potionKey),
  bottle(potion.potionKey, { locked: true, stackCount: 5 }),
  bottle(potion.potionKey, { equipSlot: 2 }),
  bottle(potion2.potionKey, { stackCount: 4 }),
  bottle(potion.potionKey, { templateIndex: 84 }),
  { group: 'UselessItems2', templateIndex: 83, potionRecipeKey: potion.potionKey },
  bottle(potion.potionKey, { potent: 1, stackCount: 0 }),
  { group: 'UselessItems2', templateIndex: 1, provenance: prov(1), recipe: dishRecipe },
  { group: 'UselessItems2', templateIndex: 1, provenance: prov(2), recipe: dishRecipe },
  { group: 'UselessItems2', templateIndex: 1, provenance: prov(3), recipe: dishRecipe, locked: true },
  { group: 'Weapons', templateIndex: 5, provenance: prov(4), recipe: kit.key },
  { group: 'Weapons', templateIndex: 5, provenance: prov(5), recipe: kit.key, questItem: true },
  { group: 'Weapons', templateIndex: 5, provenance: 7, recipe: kit.key },
  { group: 'Weapons', templateIndex: 5, provenance: prov(6), recipe: `${kit.key}x` },
  null,
];
for (const p of [potion, potion2, dish, kit, { key: 'nope' }]) {
  add('craftGoodsHeld', [pack, { product: p.key }], K.craftGoodsHeld);
  for (const r of [dishRecipe, kit.key, `${dish.id}:zzz`, `${dish.id}`, null, 5]) add('pieceAnswers', [p.key, r], K.pieceAnswers);
  for (const rec of pack) add('pieceOf', [rec, p.key], K.pieceOf);
  for (const qty of [0, 1, 3, 4, 5, 6, 7, 8, 20, 2.5]) add('craftGoodsPick', [pack, { product: p.key, qty }], K.craftGoodsPick);
}
for (const [prod, qty, pieces] of [
  [dish.key, 2, [prov(1), prov(2)]], [dish.key, 2, [prov(1), prov(1)]], [dish.key, 1, [prov(3)]], [dish.key, 2, [prov(1)]],
  [dish.key, 1, ['bad']], [dish.key, 1, 'x'], [kit.key, 1, [prov(4)]], [kit.key, 1, [prov(5)]], [kit.key, 1, [prov(6)]],
  [kit.key, 0, []], [kit.key, 1, [prov(4), 5]], [potion.key, 1, [prov(1)]],
]) add('craftGoodsPick', [pack, { product: prod, qty }, pieces], K.craftGoodsPick);

for (const p of [...products.slice(0, 40), { key: 'nope' }]) {
  for (const n of [1, 2, 4, 1000, 1.5, 0]) add('craftCountText', [p.key, n], K.craftCountText);
  add('craftMadeText', [p.key], K.craftMadeText);
  add('craftNeedText', [{ product: p.key, qty: 3, faction: p.faction ?? 1 }], K.craftNeedText);
}
for (const f of factions) add('craftGuildName', [f], K.craftGuildName);
for (const t of ['provisioning', 'smithing', 'nothing'])
  for (const f of [products[0].faction, 99999]) {
    const w = { pay: 1560, xp: 3120, renown: 234, faction: f, track: t };
    add('craftPayText', [w], K.craftPayText);
    for (const d of [null, { pay: 156, xp: 312, renown: { credited: 234 } }, { pay: 1.5 }, { pay: 5, xp: null, renown: null }, { pay: 5, xp: '7' }])
      add('craftFilledText', [w, d], K.craftFilledText);
  }
for (const kind of ['potion', 'dish', 'kit'])
  for (const [qty, pack2, made] of [[4, 0, 0], [4, 2, 4], [4, 4, 4], [3, 1000, 2], [2, 0, 1]]) {
    add('craftHeldText', [{ kind }, { pack: pack2, made }], K.craftHeldText);
    add('craftShortText', [{ kind, qty }, { pack: pack2, made }], K.craftShortText);
  }
for (const [d, ch, s] of [[20000, 'r0123456789abcdef0123', 0], [1, 'rabc', 2], [12345678, 'r0123456789abcdef0123', 1]]) add('craftWritId', [d, ch, s], K.craftWritId);
for (const s of ['k:20000:r0123456789abcdef0123:0', 'k:20000:r0123456789abcdef0123:3', 'k:12345678:r0123456789abcdef0123:1', 'k::r0123456789abcdef0123:1',
  'k:1:r0123456789ABCDEF0123:1', 'k:1:x0123456789abcdef0123:1', 'k:1:r0123456789abcdef012:1', 'x:1:r0123456789abcdef0123:1'])
  c.add('craftWritIdOk', [s], K.CRAFT_WRIT_ID_RE.test(s));

process.stdout.write(`economy/craft_writ: ${c.write('craft_writ.json')} cases\n`);
