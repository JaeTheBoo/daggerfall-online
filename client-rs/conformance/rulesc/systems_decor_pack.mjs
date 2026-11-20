// The owner's own things' doors (systems/decor/decorPack.js) against crates/dfo-rulesc/src/systems/decor/pack.rs:
// fixtures/rulesc/systems_decor_pack.json. decorHome's list for each kind of piece, and returnUnstood on fake rooms:
// the ids it takes back and the line it says.
import { createDecorPack, returnUnstood } from '../../../src/systems/decor/decorPack.js';
import { rulescCases, mulberry32 } from './cases.mjs';
import { netCases } from './net_kit.mjs';

const { add, write } = netCases(rulescCases);
const things = [{ group: 'Furniture', templateIndex: 1 }, { group: 'Weapons', templateIndex: 113 }, { group: 'MiscItems', templateIndex: 9 }, null, {}];
for (const it of things) {
  const e = {};
  const pack = createDecorPack(() => e);
  const list = pack.decorHome(it);
  add('decorHome', [it], list === e.furnishings ? 'furnishings' : 'items');
}
for (let seed = 1; seed <= 40; seed++) {
  const rnd = mulberry32(seed);
  const pick = (a) => a[Math.floor(rnd() * a.length)];
  const ids = Array.from({ length: Math.floor(rnd() * 5) }, (_, i) => `o${i}`);
  const kept = Object.fromEntries(ids.map((id) => [id, pick([{ group: 'Furniture', id }, { group: 'Weapons', id }])]));
  const pieces = Array.from({ length: Math.floor(rnd() * 5) }, () => pick([{ id: pick(ids.concat(['x'])) }, { id: 3 }, null, {}]));
  const taken = [];
  const room = { ownIds: () => ids, takeOwn: (id) => (taken.push(id), kept[id]) };
  let line = null;
  const back = returnUnstood(room, pieces, () => {}, (l) => (line = l));
  add('returnUnstood', [ids, pieces], taken);
  add('unstoodBackLine', [back], line ?? '');
}
console.log(`systems_decor_pack: ${write('systems_decor_pack.json')} cases`);
