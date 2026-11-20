// The temper, master and product laws (net/temperLaw.js, masterLaw.js, productRecord.js) against the Rust.
import * as T from '../../../src/net/temperLaw.js';
import * as M from '../../../src/net/masterLaw.js';
import * as P from '../../../src/net/productRecord.js';
import { RECIPES, recipeById } from '../../../src/net/recipeLaw.js';
import { rulesdCases, mulberry32 } from './cases.mjs';

const { add, write } = rulesdCases();
const tryIt = (f) => { try { return f(); } catch (e) { return `#throw:${e.constructor.name}`; } };

// The temper's recipe and refusal over pieces made, found and odd.
const ITEMS = [null, {}, { recipe: 'dagger:iron' }, { recipe: 'nope' }, { recipe: 7, group: 'Weapons', templateIndex: 113, material: 1 },
  { group: 'Weapons', templateIndex: 113 }, { group: 'Weapons', templateIndex: 113, material: 2 }, { group: 'Weapons', templateIndex: 999 },
  { group: 'Armor', templateIndex: 102, material: 0 }, { group: 'Armor', templateIndex: 102, material: 0x0100 }, { group: 'Armor', templateIndex: 102, material: 0x0101 },
  { group: 'Armor', templateIndex: 102, material: 0x0202 }, { group: 'Armor', templateIndex: 109, material: 0x0203 }, { group: 'Armor', templateIndex: 102, material: '256' },
  { group: 'MensClothing', templateIndex: 141 }, { group: 'WomensClothing', templateIndex: 183 }, { group: 'Jewellery', templateIndex: 133 }];
const rng = mulberry32(7);
for (let i = 0; i < 300; i++) {
  const r = RECIPES[Math.floor(rng() * RECIPES.length)];
  ITEMS.push({ recipe: r.id, quality: [undefined, 0, 1, 2, 3, 4, 2.5, '2'][i % 8], rarity: [undefined, 'magic', 'legendary', 'gilded'][i % 4], sigil: i % 13 === 0 ? 0 : undefined, artifact: i % 17 === 0 });
  ITEMS.push({ group: ['Weapons', 'Armor', 'MensClothing', 'WomensClothing'][i % 4], templateIndex: r.templateIndex, material: r.material });
}
for (const it of ITEMS) {
  add('temperRecipeOf', [it], T.temperRecipeOf(it)?.id ?? null);
  if (it) add('temperRefusal', [it], T.temperRefusal(it));
  add('pieceQuality', [it], T.pieceQuality(it));
}
for (const r of RECIPES.filter((r) => T.temperableRecipe(r))) {
  add('temperCost', [r.id], T.temperCost(r));
  for (const rank of [0, 40, 100]) add('temperXp', [r.id, rank], T.temperXp(r, rank));
}
for (const q of [0, 1, 2, 3, 4, -1, 1.5, '1', null]) add('temperFrom', [q], T.temperFrom(q));
for (const q of [0, 1, 2, 3]) add('temperStep', [q], T.temperStep(q));
for (const t of ['magic', 'rare', 'legendary', null]) for (const c of [0, 1, 5, 31, 32, -1, 1.5, undefined]) add('reforgeEssence', [t, c ?? '#undef'], T.reforgeEssence(t, c));

// The Master's work.
const kinds = new Map();
for (const r of RECIPES) { const k = `${r.kind}:${r.group ?? ''}`; if ((kinds.get(k) ?? 0) < 4) { kinds.set(k, (kinds.get(k) ?? 0) + 1); kinds.set(r.id, r); } }
const MR = [...kinds.values()].filter((v) => typeof v === 'object');
for (const r of [...MR, null]) {
  const id = r?.id ?? null;
  add('masterRecipe', [id], M.masterRecipe(r));
  add('masterGroupOf', [id], M.masterGroupOf(r));
  add('masterTrackOf', [id], M.masterTrackOf(r) ?? null);
  const opts = M.masterOptions(r);
  add('masterOptions', [id], opts.map((o) => [o.id, o.param ?? null, o.key, o.proc]));
  if (!opts.length) continue;
  const keys = opts.map((o) => o.key);
  const choices = [keys.slice(0, 3), keys.slice(-3), [keys[0], keys[0], keys[1]], keys.slice(0, 2), [keys[0], 'nope', keys[1]], 'x', keys.filter((k, i) => opts[i].proc).slice(0, 2).concat(keys[0])];
  for (const ks of choices) {
    add('masterChoiceRefusal', [id, ks], M.masterChoiceRefusal(r, ks));
    for (const seed of [1, 12345678901, 1.5]) add('rollMasterLines', [id, ks, seed], M.rollMasterLines(r, ks, seed));
  }
}
const LINES = [[['speed', 5], ['health', 9], ['skill', 3, 'archery']], [['speed', 5], ['speed', 6], ['x', 1]], [['speed', 5]], 'x',
  [['speed', 5.5], ['a', 1], ['b', 2]], [['Speed', 5], ['a', 1], ['b', 2]], [['a', 1, 0], ['a', 1, 1], ['a', 1, 'b']], [['a', 1, -1], ['b', 1], ['c', 2]],
  [['a', 1, 'B'], ['b', 1], ['c', 2]], [['abcdefghijklmnopqrstuvwxy', 1], ['b', 1], ['c', 2]], [['a', 1, 'x'], ['a', 2, 'x'], ['c', 2]]];
for (const l of LINES) { add('masterRecordLinesValid', [l], M.masterRecordLinesValid(l)); add('masterLinesOfRecord', [l], M.masterLinesOfRecord(l)); }
const LS = [{ id: 'a', value: 2 }, { id: 'b', param: 'x', value: 3 }, { id: 'c', param: 0, value: 1 }];
add('masterRecordLines', [LS], M.masterRecordLines(LS));
for (const a of LS) add('masterKeyOf', [a], M.masterKeyOf(a));
for (const l of [LS, [{ id: 'a', param: null, value: 1 }, null], 'x']) add('masterSignature', [l], M.masterSignature(l));
for (const it of [null, { rarity: 'legendary', provenance: 'aa' }, { rarity: 'legendary', provenance: 'aa', legendary: 3 }, { rarity: 'rare', provenance: 'aa' }, { rarity: 'legendary' }])
  add('isMasterWork', [it], M.isMasterWork(it));
for (const n of [0, 86399, 86400, 1.7e9]) add('masterDayOf', [n], M.masterDayOf(n));

// The product record: claims, then records built from them (unsigned and with a fake signature).
const b64 = (s) => Buffer.from(s).toString('base64url');
const base = { p: '0123456789abcdef', s: 'acct_1', h: 'char-1', r: 'dagger:iron', q: 2, m: 'Ann', c: 3, i: 1700000000 };
const jewelS = RECIPES.find((r) => r.kind === 'jewel' && r.metal === 'metal:silver' && !r.gem);
const jewelG = RECIPES.find((r) => r.kind === 'jewel' && r.gem);
const garment = RECIPES.find((r) => r.kind === 'garment' && r.dyes === true);
const kit = RECIPES.find((r) => r.kind === 'kit');
const arrows = RECIPES.find((r) => r.kind === 'arrows');
const dish = RECIPES.find((r) => r.kind === 'dish');
const furn = RECIPES.find((r) => r.family === 'furniture');
const CLAIMS = [base, null, [], 'x', { ...base, n: 1 }, { ...base, p: 'XYZ' }, { ...base, s: 'ab' }, { ...base, h: 'a'.repeat(65) }, { ...base, r: 'nope' },
  { ...base, q: 5 }, { ...base, q: -1 }, { ...base, q: 1.5 }, { ...base, r: kit.id, q: -1 }, { ...base, r: arrows.id, q: -1 }, { ...base, r: arrows.id, q: 0 },
  { ...base, m: null }, { ...base, m: '' }, { ...base, m: 'é'.repeat(32) }, { ...base, m: 'x'.repeat(33) }, (({ m, ...x }) => x)(base),
  { ...base, c: -1 }, { ...base, c: 2 ** 32 }, { ...base, i: -1 }, { ...base, i: 1.5 }, { ...base, a: 1 }, { ...base, a: 1, q: 4 }, { ...base, a: 1, q: 4, m: null },
  { ...base, a: true, q: 4 }, { ...base, r: furn.id, a: 1 }, { ...base, r: garment.id, u: 3 }, { ...base, r: garment.id, u: null }, { ...base, r: garment.id, u: 11 },
  { ...base, u: 3 }, { ...base, r: jewelS.id, f: 1 }, { ...base, r: jewelG.id, f: 2 }, { ...base, r: jewelG.id, f: 1 }, { ...base, r: dish.id, q: -1, f: 2 }, { ...base, r: dish.id, q: -1, f: 1 },
  { ...base, v: 0 }, { ...base, v: 1 }, { ...base, v: 4 }, { ...base, q: 4, v: 5, l: [['speed', 5], ['health', 9], ['skill', 3, 'archery']] },
  { ...base, q: 3, v: 5, l: [['speed', 5], ['health', 9], ['skill', 3, 'archery']] }, { ...base, q: 4, v: 4, l: [['speed', 5], ['health', 9], ['skill', 3, 'archery']] }];
for (const c of CLAIMS) add('productRecordValid', [c], P.productRecordValid(c));
const RECS = [null, 5, 'p1..', 'p2.e30.', `p1.${b64('{')}.`, `p1.${b64('[]')}.`, `p1.!!.`, `p1.${'A'.repeat(800)}.`];
for (const c of CLAIMS) { RECS.push(`p1.${b64(JSON.stringify(c))}.`); RECS.push(`p1.${b64(JSON.stringify(c))}.c2ln`); RECS.push(`p1.${b64(JSON.stringify(c))}`); }
for (const rec of RECS) {
  add('readProductRecord', [rec], P.readProductRecord(rec));
  add('mintVersionOf', [rec], P.mintVersionOf(rec));
  add('masterLinesOf', [rec], P.masterLinesOf(rec));
}
for (const a of [undefined, null, 1, 3, 4, 5, 6, 4.5, '4', 2 ** 53]) add('craftMintVersion', [a ?? '#undef'], P.craftMintVersion(a));
add('consts', [], [T.TEMPER_TOP, T.TEMPER_KINDS, T.TEMPER_SHUT, T.REFORGE_RANK, M.MASTER_RANK, M.MASTER_LINES, M.MASTER_PROCS_MAX, M.MASTER_KINDS, M.MASTER_CATALYSTS, P.PRODUCT_RECORD_V, P.PRODUCT_RECORD_MAX, P.MINT_VERSION, P.MINT_V_MASTER]);
console.log(`rulesd net_crafts: ${write('net_crafts.json')} cases`);
