// The derived store's doors (src/systems/firstVisit/derivedDoors.js): dataSource.js hands them over as it loads, and
// where they are not there, or fail, an answer is a miss.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { openDerivedDoors } from '../../../src/systems/firstVisit/derivedDoors.js';
import { derivedValueStore, staleKey } from '../../../src/systems/firstVisit/firstVisitStore.js';

/** Run `body` on a page with an IndexedDB. @param {() => Promise<void>} body */
async function withIndexedDB(body) {
  globalThis.indexedDB = /** @type {any} */ ({});
  try {
    await body();
  } finally {
    delete globalThis.indexedDB;
  }
}

test('no store before the doors are open, nor without an IndexedDB (mutant: the doors unasked)', () =>
  withIndexedDB(async () => {
    assert.equal(derivedValueStore(), null);
    openDerivedDoors({ loadDerivedValue: async () => 1, storeDerivedValue: async () => true, sweepDerived: async () => true });
    assert.notEqual(derivedValueStore(), null);
    delete globalThis.indexedDB;
    assert.equal(derivedValueStore(), null);
  }));

test('each ask goes through its door, and a door that fails is a miss (mutants: a door swapped; the sweep handed no law)', () =>
  withIndexedDB(async () => {
    const kept = new Map([['fv-a:old', 1], ['fv-b:x', 2]]);
    openDerivedDoors({
      loadDerivedValue: async (key) => kept.get(key) ?? null,
      storeDerivedValue: async (key, value) => !!kept.set(key, value),
      sweepDerived: async (stale) => {
        for (const key of [...kept.keys()]) if (stale(key)) kept.delete(key);
        return true;
      },
    });
    const store = derivedValueStore();
    assert.equal(await store.set('fv-a:new', 3), true);
    assert.equal(await store.get('fv-a:new'), 3);
    await store.sweep('fv-a:', 'fv-a:new');
    assert.deepEqual([...kept.keys()], ['fv-b:x', 'fv-a:new']);
    assert.equal(staleKey('fv-a:old', 'fv-a:', 'fv-a:new'), true);
    const refuse = () => Promise.reject(new Error('refused'));
    openDerivedDoors({ loadDerivedValue: refuse, storeDerivedValue: refuse, sweepDerived: refuse });
    const refused = derivedValueStore();
    assert.deepEqual([await refused.get('k'), await refused.set('k', 1), await refused.sweep('k', 'k')], [null, null, null]);
  }));

test('dataSource.js opens the doors as it loads (mutant: the call left out)', () =>
  withIndexedDB(async () => {
    openDerivedDoors(null);
    assert.equal(derivedValueStore(), null);
    await import('../../../src/scenes/dataSource.js');
    assert.notEqual(derivedValueStore(), null);
  }));
