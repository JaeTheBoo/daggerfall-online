// A sold piece the home answers no counter took (`un`, src/systems/packWatch.js unsoldBack): it is the character's
// still, so the page puts it back in the pack as it was and tells the player in one line. A single piece goes back by
// its id, a stack by its kind and count. A sale the home took names nothing, and nothing comes back.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPONS } from '../../src/characters/weapons.js';
import { ARROW_TEMPLATE } from '../../src/systems/inventory.js';
import { stackKeyOf } from '../../src/net/realm/pieceBook.js';
import { setPackHome, packSold, packRead } from '../../src/systems/packWatch.js';
import { unsoldLine } from '../../src/systems/packRefusals.js';

const tick = () => new Promise((r) => setTimeout(r, 0));
const sword = (uid) => ({ uid, group: 'Weapons', templateIndex: WEAPONS.Longsword, material: 6, currentCondition: 100, maxCondition: 100, stackCount: 1, name: 'Longsword' });
const arrows = (n) => ({ group: 'Weapons', templateIndex: ARROW_TEMPLATE, stackCount: n, name: 'Arrow' });

test('unsold: the pieces the home names come back to the pack, a single by its id and a stack by its count, and are not asked for as new', async () => {
  const kept = sword('00000000000000a1');
  const gone = sword('00000000000000a2');
  const entity = { items: [kept, gone, arrows(20)], wagonItems: [], bagItems: [] };
  /** @type {any[]} */
  const frames = [];
  /** @type {any} the home's answer to the next frame */
  let answer = {};
  const session = { pack: async (/** @type {any} */ f) => (frames.push(structuredClone(f)), { ok: true, rs: [], us: [], ws: [], ...answer }) };
  let drawn = 0;
  setPackHome(session, entity, { later: () => {}, onTaken: (n) => (drawn += n) });
  try {
    const key = stackKeyOf(entity.items[2]);
    // the trade window takes the three out of the pack and tells them sold, in one tick
    answer = { un: [{ uid: kept.uid }, { key, n: 5 }] };
    entity.items.splice(0, 2);
    entity.items[0].stackCount = 15;
    packSold(kept, 1);
    await tick();
    packSold(gone, 1);
    packSold(arrows(5), 5);
    for (let n = 0; n < 5; n++) await tick();
    await packRead();
    const of = frames.flatMap((f) => f.of ?? []);
    assert.deepEqual(of.map((o) => o.uid ?? `${o.n} of a stack`), [kept.uid, gone.uid, '5 of a stack']);
    assert.ok(entity.items.includes(kept), 'the piece no counter took is back, the same record');
    assert.ok(!entity.items.includes(gone), 'the one sold is gone');
    assert.deepEqual(entity.items.filter((it) => it.templateIndex === ARROW_TEMPLATE).map((it) => it.stackCount), [20], 'and the stack holds its 5 again');
    assert.equal(drawn, 2, 'the host draws the pack again');
    // the next read asks for nothing: the home holds both already
    answer = {};
    const before = frames.length;
    assert.equal(await packRead(), 0);
    assert.deepEqual(frames.slice(before).flatMap((f) => f.as ?? []), []);
  } finally {
    setPackHome(null);
  }
});

test('unsold: the player reads one line, in plain words', () => {
  assert.equal(unsoldLine([]), '');
  assert.equal(unsoldLine([{ it: { name: 'Longsword' }, n: 1 }]), 'The counter could not buy Longsword. It is back in your pack.');
  assert.equal(unsoldLine([{ it: { name: 'Arrow' }, n: 5 }]), 'The counter could not buy Arrow (5). They are back in your pack.');
  assert.equal(unsoldLine([{ it: { name: 'Longsword' }, n: 1 }, { it: { name: 'Arrow' }, n: 5 }, { it: { name: 'Dagger' }, n: 1 }]), 'The counter could not buy Longsword and 2 more pieces. They are back in your pack.');
});
