// net/caravanVisitLink.js's pure reads and characters/thunderlockIds.js's guns against the Rust.
import { caravanStands, caravanRecordOf } from '../../../src/net/caravanVisitLink.js';
import * as T from '../../../src/characters/thunderlockIds.js';
import { rulesdCases } from './cases.mjs';

const { add, write } = rulesdCases();
const w = (kind, x, z, wk) => ({ w: [kind, x, 10, z, 0, 0, 0, 1, 0, 0], ...(wk != null ? { wk } : {}) });
const RAWS = [null, undefined, 5, {}, w(2, 100, 200, 2), w(2, 100, 200, 0), w(1, 100, 200, 2), w(2, 181, 200, 2), w(2, 180, 280, 2),
  w(2, -50000, 900000, 2), { w: [2, 1, 2, 3] }, { h: [1, 2, 3] }];
for (const wk of [0, 1, 2, 3]) RAWS.push(w(2, 100, 200, wk));
for (const raw of RAWS) for (const at of [[100, 0, 200], [180, 5, 280], [-50000, 0, 900000], null, [100]])
  add('caravanStands', [raw ?? null, at], caravanStands(raw, at));
for (const e of [null, {}, { r: null }, { r: w(2, 1, 2, 2) }, { r: { ...w(2, 1, 2, 2), ly: [50, 60] }, y: 3 }, { r: { ...w(2, 1, 2, 2), ly: [50, 60] }, y: NaN }, { r: { h: [1, 2, 3], ly: [9, 9] }, y: 1 }])
  add('caravanRecordOf', [e], caravanRecordOf(e) ?? null);
for (const t of [560, 561, 562, 113, null, '560']) {
  add('isGunTemplate', [t], T.isGunTemplate(t));
  add('orbArchiveFor', [t], T.orbArchiveFor({ templateIndex: t }));
}
add('consts', [], [T.THUNDERLOCK_TEMPLATE, T.PELLET_TEMPLATE, T.PISTOLET_TEMPLATE, T.THUNDERLOCK_ARCHIVE, T.PELLET_ARCHIVE, T.PISTOLET_ARCHIVE, T.PISTOLET_SPAN.min, T.PISTOLET_SPAN.max, T.ORB_ARCHIVE, T.ORB_RECORD, T.ORB_SCALE]);
console.log(`rulesd net_caravan_guns: ${write('net_caravan_guns.json')} cases`);
