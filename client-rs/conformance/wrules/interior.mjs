// A building's room keys and the container rules (world/interior/interiorShared.js, interiorRoomLoot.js) against the
// Rust port: conformance/fixtures/wrules/interior.json. The landing rules are run through applyInteriorLoot on a
// bare context; the cupboard law's own numbers are read from its sources.
import * as S from '../../../src/world/interior/interiorShared.js';
import { LOOT_LIST_MAX } from '../../../src/systems/loot/loot.js';
import { ROOM_PUT_RESAY_MS, ROOM_CLAIMS_MAX, ROOM_ANSWERS_KEPT } from '../../../src/systems/roomLoot.js';
import { wrulesCases } from './cases.mjs';
import { readFileSync } from 'node:fs';

const { add, write } = wrulesCases();

const IDS = [0, 1, 1234, -1, -5, 4294967295, 4294967296, 2.7, NaN, Infinity, 1e12];
const KEYS = [0, 1, 524287, -3, 70000.5, NaN, Infinity];
const LAYOUTS = [null, '', 'beautiful-villages', 'beautiful-cities@2', 'beautiful-villages@1+beautiful-cities@3', 'other+beautiful-cities', 'beautiful-villagesX', 7];
for (const id of IDS) for (const k of KEYS) for (const l of LAYOUTS) add('interiorLocationKey', [id, k, l], S.interiorLocationKey(id, k, l));
for (const k of [0, 5, 524287, -1, 1.5]) for (const l of LAYOUTS) add('layoutRoomKey', [k, l], S.layoutRoomKey(k, l));
for (const k of ['shelf:0', 'shelf:00', 'container:12', 'container:99999', 'container:100000', 'shelf:-1', 'shelf:', 'box:1', 'shelf:1:2', 'Shelf:1', ' shelf:1', 'container:012', 12, null])
  add('interiorLootKeyOf', [k], S.interiorLootKeyOf(k));

// withoutCarried: pieces keyed by their `k`.
const ITEMS = [{ k: 'a' }, { k: 'b' }, { k: null }, { k: 'a' }, { k: '' }, { k: 'c' }, { k: 's' }];
for (const carried of [null, { keys: [], stowed: [] }, { keys: ['b'], stowed: ['s'] }, { keys: ['c', 'zz'] }, { stowed: ['a'] }])
  for (const stowed of [false, true]) {
    const c = carried && { ...carried, keyOf: (it) => it.k };
    add('withoutCarried', [ITEMS, carried, stowed], S.withoutCarried(ITEMS, c, { stowed }));
  }

// The landing of a shelf's record: refused whole on a bad day, its day only moving forward.
for (const d of [0, 3, 5, 6, 7, -1, 2.5, NaN, Infinity, '4', null])
  for (const today of [null, 5, NaN])
    for (const own of [undefined, 4, 9, NaN]) {
      const ctx = { shelves: [{ items: [], stockedDate: own }], containers: [] };
      const n = S.applyInteriorLoot(ctx, [{ k: 'shelf:0', r: [], d }], { today });
      add('applyShelfDay', [d, today, own ?? null], { landed: n, day: ctx.shelves[0].stockedDate ?? null });
    }
// What a record says of a container's day, and whether its list fits the word.
for (const sd of [undefined, 0, 7, NaN, Infinity, -2]) {
  const ctx = { shelves: [{ items: [], stockedDate: sd }], containers: [] };
  add('recordDay', [sd ?? null], S.interiorLootRecords(ctx, ['shelf:0'])[0].d);
}
for (const n of [0, 1, 64, 65, 200]) {
  const ctx = { shelves: [{ items: Array.from({ length: n }, () => ({})) }], containers: [] };
  add('lootListFits', [n], S.interiorLootRecords(ctx, ['shelf:0'], new Set()).length === 1);
}
add('roomConsts', [], [LOOT_LIST_MAX, ROOM_PUT_RESAY_MS, ROOM_CLAIMS_MAX, ROOM_ANSWERS_KEPT, 40 * ROOM_PUT_RESAY_MS]);


// The room loot's seat rules live inside createInteriorRoomLoot's closure: read their bodies from the source and run
// them over a fake `net`, so a change to the JS changes the fixture. The word counts are the loops' own strides; the
// check below fails if those loops change shape.
{
  const src = readFileSync(new URL('../../../src/world/interior/interiorRoomLoot.js', import.meta.url), 'utf8');
  const body = (re) => {
    const m = src.match(re);
    if (!m) throw new Error(`interiorRoomLoot.js: ${re} not found`);
    return m[1];
  };
  const isSeatSrc = body(/const isSeat = \(\) => (\{[\s\S]*?\n  \});/);
  const hostWordSrc = body(/const hostWord = \(from\) => (.*);/);
  const isSeat = new Function('net', `return (() => ${isSeatSrc})();`);
  const hostWord = new Function('net', 'from', `return ${hostWordSrc};`);
  const IDSN = [null, 'p1', 'p2', ''];
  for (const seat of IDSN) for (const self of IDSN) add('isSeat', [seat, self], isSeat({ seat: () => seat, selfId: () => self }));
  for (const from of IDSN) for (const seat of IDSN) add('hostWord', [from, seat], hostWord({ seat: () => seat }, from));
  for (const loop of ['if (!verdicts.length) return [word([])];', 'for (let i = 0; i < verdicts.length; i += ROOM_ANSWERS_KEPT)', 'for (let i = 0; i < Math.max(q.length, a.length); i += ROOM_CLAIMS_MAX)'])
    if (!src.includes(loop)) throw new Error(`interiorRoomLoot.js: the word loop changed: ${loop}`);
  const strides = (n, by) => { let k = 0; for (let i = 0; i < n; i += by) k++; return k; };
  for (const n of [0, 1, 31, 32, 33, 64, 65, 200]) add('stateWordCount', [n], n ? strides(n, ROOM_ANSWERS_KEPT) : 1);
  for (const [q, a] of [[0, 0], [1, 0], [0, 1], [ROOM_CLAIMS_MAX, 3], [ROOM_CLAIMS_MAX + 1, 0], [2, 3 * ROOM_CLAIMS_MAX + 1]])
    add('claimWordCount', [q, a], strides(Math.max(q, a), ROOM_CLAIMS_MAX));
}
console.log('interior.json', write('interior.json'));
