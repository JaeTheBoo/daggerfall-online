// The spoils pool's words, sizes and level, the device's record store and the crash's door (spoils_pool.rs).
import { iconSize, spoilsLevel, spentKey, mailOf, savedSince, SPOILS_TEXT, LOST_TEXT, spoilsStore, recoverSpoils } from '../../../src/scenes/spoilsPool.js';
import { validLootItem } from '../../../src/systems/loot/loot.js';
import { nameEmbers } from '../../../src/systems/gate/gateSpoils.js';
import { sceneCases } from './cases.mjs';

const c = sceneCases();
for (const [w, h] of [[32, 32], [0, 0], [100, 20], [7, 200], [-5, 3], [1, 1], [NaN, 4], [50.5, 49.5]]) {
  const s = iconSize(w, h);
  c.add('iconSize', [w, h], [s.w, s.h]);
}
for (const p of [1, 0, -3, 50, 7.9, NaN, 2 ** 33 + 5])
  for (const l of [undefined, null, 0, 1, 5, 2.5, 100, NaN, '3']) c.add('spoilsLevel', [p, l ?? null, l === undefined], spoilsLevel(p, l));
for (const [d, a] of [[3, 'acct'], ['x', null], [0, undefined], [1.5, '']]) c.add('spentKey', [d, a ?? null], spentKey(d, a));
const mails = [
  null,
  {},
  { mail: 'x' },
  { mail: [null, { i: 1, piece: { kind: 'item' } }, { i: 1.5, piece: { kind: 'item' } }, { i: 2, piece: { kind: 'gold' } }, { i: '3', piece: { kind: 'item' } }, { i: 4 }, 0, { i: -1, piece: { kind: 'item', item: { a: 1 } } }] },
];
for (const r of mails) c.add('mailOf', [r], mailOf(r));
const saves = [{ characterId: 'a', dateAndTime: { realTime: 1000 } }, { characterId: 'b', dateAndTime: {} }, null, { characterId: 7, dateAndTime: { realTime: '2000' } }];
for (const who of ['a', 'b', 7, '7', null]) for (const at of [0, 999, 1000, 1999, -1]) c.add('savedSince', [saves, who, at], savedSince(saves, who, at));
for (const n of [0, 12, 1.5, 'x']) {
  c.add('spoilsGold', [n], SPOILS_TEXT.gold(n));
  c.add('spoilsGoldName', [n], SPOILS_TEXT.goldName(n));
}
for (const tier of [null, '', 'common', 'magic', 'rare', 'legendary', 'aetheric', 'artifact', 'gilded', 'odd']) c.add('spoilsItem', ['Sword', tier], SPOILS_TEXT.item('Sword', tier));
c.add('lostText', [], [LOST_TEXT.mailed(), LOST_TEXT.back()]);

// ── the record store over a device storage that may refuse ──
const device = (refuse) => {
  const m = new Map();
  return {
    m,
    getItem: (k) => { if (refuse === 'all') throw new Error('x'); return m.get(k) ?? null; },
    setItem: (k, v) => { if (refuse) throw new Error('full'); m.set(k, v); },
    removeItem: (k) => { if (refuse === 'all') throw new Error('x'); m.delete(k); },
  };
};
const storeOps = [['get', 'a'], ['set', 'a', { x: 1 }], ['get', 'a'], ['persisted', 'a'], ['hold', 'a', [2]], ['get', 'a'], ['persisted', 'a'], ['set', 'a', null], ['get', 'a'], ['remove', 'a'], ['get', 'a'], ['persisted', 'a'], ['set', 'b', 'junk'], ['get', 'b']];
for (const refuse of [null, 'set', 'all', 'none']) {
  const d = refuse === 'none' ? null : device(refuse);
  if (d) d.m.set('pre', '{"p":1}'), d.m.set('bad', '{cut'), d.m.set('empty', '');
  const s = spoilsStore(d);
  const out = [['pre', 'bad', 'empty'].map((k) => s.get(k))];
  for (const [op, k, v] of storeOps) out.push(op === 'set' || op === 'hold' || op === 'remove' ? (s[op](k, v) ?? null) : s[op](k));
  out.push(d ? Object.fromEntries(d.m) : null);
  c.add('spoilsStore', [refuse, storeOps], out);
}

// ── the crash's door ──
const gold = (g) => ({ kind: 'gold', gold: g });
const items = [
  { group: 'Weapons', templateIndex: 4, name: 'Dagger' },
  { foo: 1 },
  { group: 'Currency', templateIndex: 276, stackCount: 3 },
  { group: 'UselessItems2', templateIndex: 810, name: 'Old Stone' },
  null,
];
const item = (i) => ({ kind: 'item', item: items[i] });
const valid = items.map((it) => { const v = validLootItem(it); if (v) nameEmbers([v]); return [JSON.stringify(it), v]; });
const pieces = [gold(5), gold(0), gold(1.5), gold('5'), item(0), item(1), item(2), item(3), item(4), { kind: 'x' }, null];
const recs = [
  { v: 2, id: 'r1', who: 'me', at: 100, pieces },
  { v: 2, id: 'r2', who: 'other', at: 100, pieces },
  { v: 2, id: 'r3', at: 100, pieces: [gold(9)] },
  { v: 1, who: 'me', at: 100, pieces: [gold(8)] },
  { v: 1, who: 'me', at: 5000, pieces: [gold(7)] },
  { who: 'me', at: 'x', pieces: [gold(6)] },
  { who: 'me', at: 1, pieces: 'x' },
  null,
  { v: 2, id: 'r4', who: 'me', at: 100, pieces: [item(0)] },
];
const runs = [
  [recs, { who: 'me', saves: [{ characterId: 'me', dateAndTime: { realTime: 200 } }], inSave: ['r4'] }],
  [recs, { who: null }],
  [recs[0], { who: 'me' }],
  [[recs[3]], { who: 'me', saves: [{ characterId: 'me', dateAndTime: { realTime: 200 } }] }],
  [[], {}],
  [null, {}],
  [recs[1], { who: 'me' }],
  [recs, { who: 'me', key: 'other.key' }],
];
for (const [v, opts] of runs) {
  const d = device(null);
  const key = opts.key ?? 'wb5.spoils';
  if (v !== null) d.m.set(key, JSON.stringify(v));
  const s = spoilsStore(d);
  const took = [], handed = [];
  const n = recoverSpoils(s, (p) => took.push(p), { ...opts, onHanded: (r) => handed.push(r.id ?? null) });
  c.add('recoverSpoils', [v, opts, valid], { n, took, handed, after: d.m.get(key) ?? null });
}
console.log('scenes_spoils', c.write('scenes_spoils.json'));
