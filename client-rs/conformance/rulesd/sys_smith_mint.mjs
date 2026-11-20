// smithItems.js's mint and temper against crates/dfo-rulesd systems::smith_mint: a craft's piece minted (the tool and the
// dish among them), a market piece at its wear, whether a piece is of a recipe and still as its record mints,
// the Reforge with Essence, and the temper laid on a pack's piece.
import { rulesdCases, mulberry32 } from './cases.mjs';
await import('../items/boot.mjs');
const src = '../../../src/';
const S = await import(`${src}systems/smithItems.js`);
const { RECIPES } = await import(`${src}net/recipeLaw.js`);
const { mintProductRecord } = await import(`${src}net/productRecord.js`);
const { setPref } = await import(`${src}systems/uiPrefs.js`);
setPref('lootRarity', true);

const c = rulesdCases();
const r = mulberry32(57);
const pick = (a) => a[Math.floor(r() * a.length)];
const clone = (x) => structuredClone(x);
const hex = (n) => Array.from({ length: n }, () => '0123456789abcdef'[Math.floor(r() * 16)]).join('');
const ok = RECIPES.filter((x) => !['tool', 'dish', 'siege'].includes(x.kind));
const MASTER = [[{ id: 'damage', value: 9 }, { id: 'stat', param: 'strength', value: 4 }], [], 'x'];

for (let n = 0; n < 280; n++) {
  const rec = pick(ok);
  const made = {
    recipe: n % 40 === 0 ? 'nope' : rec.id, quality: pick([0, 1, 2, 3, 4, 4, 3, 7, -1, 2.5]), seed: Math.floor(r() * 2 ** 32),
    maker: pick([null, 'Ann', 'Bo the Smith', 42]), marked: r() < 0.3, dye: pick([null, 3, 7.5]), hand: pick([null, 1, 2, 3]),
    version: pick([0, 1, 2, 3, 4, 5, undefined]), lines: pick([null, ...MASTER]),
  };
  const prov = n % 50 === 1 ? 'bad' : hex(16);
  const it = S.mintPiece(made, prov);
  c.add('mint', [made, prov], it);
  if (it && n % 3 === 0) {
    const wear = pick([0, 0.2, 0.5, 1, NaN]);
    c.add('market', [{ ...made, provenance: prov, wear }], S.mintMarketPiece({ ...made, provenance: prov, wear }));
  }
  if (it) {
    c.add('ofRecipe', [it, rec.id], S.pieceOfRecipe(it, rec.id));
    const bare = clone(it);
    delete bare.recipe;
    const other = pick([rec.id, pick(ok).id]);
    c.add('ofRecipe', [bare, other], S.pieceOfRecipe(bare, other));
    c.add('asMinted', [it], S.asMinted(it));
    const idx = it.affixes?.length ? Math.floor(r() * it.affixes.length) : 0;
    const x = clone(it);
    if (r() < 0.2) x.equipSlot = 1;
    const before = clone(x);
    const why = S.essenceReforgeRefusal(x, idx);
    const line = S.reforgeItem(x, idx, n);
    c.add('essence', [before, idx, n], { why, line, item: x });
  }
}
// the tool, the dish and the siege piece (none minted): their own branches
const other = RECIPES.filter((x) => ['tool', 'dish', 'siege'].includes(x.kind));
for (let n = 0; n < 90; n++) {
  const made = {
    recipe: pick(other).id, quality: pick([0, 1, 2, 3, 4, 7, -1, 2.5]), seed: Math.floor(r() * 2 ** 32),
    maker: pick([null, 'Ann', 42]), hand: pick([null, 1, 2, 3, 4, 5]), marked: r() < 0.3,
  };
  const prov = hex(16);
  c.add('mint', [made, prov], S.mintPiece(made, prov));
}
// the temper: a made piece and its record, the service's next quality
const subtle = globalThis.crypto.subtle;
for (let n = 0; n < 110; n++) {
  const rec = pick(ok.filter((x) => ['weapon', 'plate', 'chain', 'leather', 'garment', 'jewel', 'shield', 'bow', 'staff'].includes(x.kind)));
  const q = pick([0, 1, 2, 3]);
  const p = hex(16);
  const made = { recipe: rec.id, quality: q, seed: Math.floor(r() * 2 ** 31), version: pick([0, 2, 4]) };
  const it = S.mintPiece(made, p);
  if (!it) continue;
  if (r() < 0.3) it.currentCondition = Math.floor(it.maxCondition * r());
  if (r() < 0.2) it.foundCondition = Math.floor(it.maxCondition / 2);
  if (r() < 0.15) it.enchantments = [{ type: 9, param: 1 }];
  let record = null;
  try {
    record = await mintProductRecord({ p, s: hex(16), h: 'Annabel', r: rec.id, q: q + 1, m: null, c: made.seed, v: made.version || null }, null, { subtle, nowS: 1 });
  } catch { record = null; }
  if (r() < 0.2) record = null;
  const want = r() < 0.85 ? q + 1 : q + 2;
  const before = clone(it);
  const took = S.temperItem(it, { quality: want, record });
  c.add('temper', [before, want, record], { took, item: it });
}
console.log(`sys_smith_mint: ${c.write('sys_smith_mint.json')} cases`);
