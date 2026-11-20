// decor/decorPack.js decorPackTake and decorPackGive against the Rust: a piece out of its home list and back.
import { createDecorPack } from '../../../src/systems/decor/decorPack.js';
import { rulesdCases } from './cases.mjs';

const { add, write } = rulesdCases();
const clone = (v) => JSON.parse(JSON.stringify(v ?? null));
const candle = (n) => ({ group: 'UselessItems2', templateIndex: 4, weightInKg: 0.2, stackCount: n });
const bed = { group: 'Furniture', templateIndex: 217 };
const chair = { group: 'Furniture', templateIndex: 222 };
const sword = { group: 'Weapons', templateIndex: 113, weightInKg: 2 };
const ENTITIES = [{ items: [candle(3), sword], furnishings: [bed] }, { items: [candle(1), { ...sword, equipSlot: 3 }], furnishings: [] },
  { items: [bed, candle(2)] }, {}, { furnishings: [chair, bed] }];
for (const e of ENTITIES) for (const home of ['items', 'furnishings']) for (const at of [0, 1, 5]) {
  const ent = clone(e);
  const { decorPackTake } = createDecorPack(() => ent);
  const item = (ent[home] ?? [])[at];
  const r = item ? decorPackTake(item) : null;
  add('decorPackTake', [e, home, at], [r, ent]);
}
for (const e of ENTITIES) for (const give of [candle(1), candle(4), bed, sword]) {
  const ent = clone(e);
  const { decorPackGive, decorHome } = createDecorPack(() => ent);
  const held = decorPackGive(clone(give));
  add('decorPackGive', [e, give], [decorHome(give) === ent.furnishings ? 'furnishings' : 'items', ent[decorHome(give) === ent.furnishings ? 'furnishings' : 'items'].indexOf(held), ent]);
}
console.log(`rulesd sys_decor_pack: ${write('sys_decor_pack.json')} cases`);
