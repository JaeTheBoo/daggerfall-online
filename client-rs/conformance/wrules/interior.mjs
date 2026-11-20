// A building's room keys and the container rules (world/interior/interiorShared.js, interiorRoomLoot.js) against the
// Rust port: conformance/fixtures/wrules/interior.json. The landing rules are run through applyInteriorLoot on a
// bare context; the cupboard law's own numbers are read from its sources.
import * as S from '../../../src/world/interior/interiorShared.js';
import { LOOT_LIST_MAX } from '../../../src/systems/loot/loot.js';
import { ROOM_PUT_RESAY_MS, ROOM_CLAIMS_MAX, ROOM_ANSWERS_KEPT } from '../../../src/systems/roomLoot.js';
import { wrulesCases } from './cases.mjs';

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

console.log('interior.json', write('interior.json'));
