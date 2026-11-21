// wildRemainsWaypoint.js against crates/dfo-rulesd systems::wild::remains_waypoint: the stored texts read back and
// written, through a stand-in localStorage.
import { remainsMarkTick, keepMine, keptMine, forgetMine, WILD_WP_KEY, WILD_MINE_KEY } from '../../../src/systems/wild/wildRemainsWaypoint.js';
import { rulesdCases } from './cases.mjs';

const store = new Map();
globalThis.localStorage = { getItem: (k) => (store.has(k) ? store.get(k) : null), setItem: (k, v) => store.set(k, String(v)), removeItem: (k) => store.delete(k) };
const c = rulesdCases();
const marks = ['{"id":"w1","until":5,"r":"x"}', '{"id":"w1","until":"5"}', '{"id":3,"until":5}', 'nope', '{"id":"w2","until":1e300,"r":7}', '', null];
for (const raw of marks) {
  if (raw == null) store.delete(WILD_WP_KEY); else store.set(WILD_WP_KEY, raw);
  c.add('markValid', [raw], remainsMarkTick(0));
}
const mines = [
  { r: 'a', room: 'b', p: [1, 2, 3], until: 100, dungeon: 'd' }, { r: 'a', room: 'b', p: [1, 2, 3], until: 100 },
  { r: 'a', room: 'b', p: [1, 2], until: 100 }, { r: 'a', room: 5, p: [1, 2, 3], until: 100 }, { r: 'a', room: 'b', p: [1, NaN, 3], until: 100 },
  { r: 'a', room: 'b', p: [1, 2, 3], until: 10 }, null,
];
for (const m of mines)
  for (const who of ['me', null, '']) {
    keepMine(m, who);
    const raw = store.get(WILD_MINE_KEY) ?? null;
    c.add('keepMine', [m, who], raw);
    for (const [now, asker] of [[50, 'me'], [150, 'me'], [50, 'you'], [50, null]]) c.add('keptMine', [raw, now, asker], keptMine(now, asker));
    for (const r of ['a', 'z']) {
      const before = store.get(WILD_MINE_KEY) ?? null;
      forgetMine(r);
      c.add('forgetMine', [before, r], !store.has(WILD_MINE_KEY) && before != null);
      if (before != null) store.set(WILD_MINE_KEY, before);
    }
  }
console.log(`sys_wild_remains: ${c.write('sys_wild_remains.json')} cases`);
