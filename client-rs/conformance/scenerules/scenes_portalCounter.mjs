// The Portal Stone's counter (top/portal_counter.rs): the row's question, the count's parse and the sale's line.
import { createPortalCounter, portalCountField } from '../../../src/scenes/portalCounter.js';
import { parseSplitAmount } from '../../../src/systems/item/itemTransfer.js';
import { portalStoneMax } from '../../../src/systems/portalStone.js';
import { findExistingStack } from '../../../src/systems/inventory.js';
import { portalStones } from '../../../src/systems/gate/gateSpoils.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
const shard = (n, o = {}) => ({ group: 'Gems', templateIndex: 571, stackCount: n, ...o });
const stone = (n, o = {}) => ({ ...portalStones(n), ...o });
const onto = (items) => {
  const st = findExistingStack(items, portalStones(1));
  return st ? (st.stackCount ?? 1) : null;
};
const packs = [
  [], [shard(4)], [shard(5)], [shard(9)], [shard(10)], [shard(12, { locked: true }), shard(6)],
  [shard(10, { equipSlot: 3 }), shard(25)], [shard(100), stone(65534)], [shard(100), stone(65535)],
  [shard(40), stone(10, { locked: true })], [shard(5000000)], [{ group: 'Weapons', templateIndex: 2 }, shard(15)],
];
for (const max of [1, 7, 65535]) c.add('portalCountField', [max], portalCountField(max));
for (const t of ['1', ' 3 ', '+4', '-0', '0', '7', '8', '3x', '', '1.0', '1e1', '\t2\n', ' 5', '\u00855', '٣', '99999999999999999999', '00002'])
  for (const max of [7, 1e21]) c.add('parseSplitAmount', [t, max], parseSplitAmount(t, max));
for (const items of packs) {
  const said = [];
  let flow = null;
  const ent = { items: structuredClone(items) };
  const pc = createPortalCounter({ say: (l) => said.push(l), mount: (w) => (flow = w), entity: ent });
  pc.ask();
  const top = flow?.boxes[0];
  const ask = said.length ? { refused: said[0] } : top.field ? { count: top.field } : { offer: top.rows[0].text };
  c.add('ask', [items, onto(items)], ask);
  if (top?.field)
    for (const t of ['1', '2', '5', '0', '9999999']) {
      const next = top.onInput(t);
      c.add('count', [items, t, portalStoneMax(items)], next ? next[0].rows[0].text : null);
    }
  // the sale: its line, the pack before it
  for (const n of [1, 2, 3, 0, 1.5]) {
    const s2 = [];
    const e2 = { items: structuredClone(items) };
    const ok = createPortalCounter({ say: (l) => s2.push(l), mount: () => {}, entity: e2 }).buy(n);
    c.add('sale', [items, onto(items), n], [ok, s2.at(-1)]);
  }
}
console.log(`scenerules scenes_portalCounter: ${c.write('scenes_portalCounter.json')} cases`);
