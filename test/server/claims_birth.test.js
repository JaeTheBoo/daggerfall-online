// Creation's gold where the home holds the rules (claims on). A character is made before any home holds it: creation
// pays its 100, a biography's answers and the realism kit's purses on a page with no realm session (world.js realmNew),
// and the purse is in the first save the vault takes under the first save's law (server-account/src/realm.js). So a
// newborn's home holds its purse from the checkout, and the honest character keeps it with no claim. A start asked of
// a home has no cause the server holds: it pays nothing, the first time or the next.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { addGoldPieces } from '../../src/systems/inventory.js';
import { addStartingGold, STARTING_GOLD } from '../../src/systems/startingGear.js';
import { setGainHome, gainPending } from '../../src/systems/gainGate.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { standHome } from '../homeHarness.mjs';

const tick = () => new Promise((r) => setTimeout(r, 0));

/** A page over the home: its entity, and the gate's session answered by the home's own `gained`. */
async function paged(A, first = Promise.resolve()) {
  const entity = { goldPieces: A.kept().goldPieces, items: [], skillUses: [], skills: [] };
  let q = 0;
  const session = {
    gain: async (/** @type {any[]} */ cs, sp = 0) => {
      const n = ++q;
      if (n === 1) await first;
      await A.sendOnce({ t: 'gain', q: n, cs, ...(sp > 0 ? { sp } : {}) });
      const f = A.ws.frames.filter((/** @type {any} */ x) => x.t === 'gained' && x.q === n).at(-1);
      if (f?.own) placeChange(entity, f.own);
      return f?.ok ? { ok: true, rs: f.rs } : { ok: false, why: f?.why ?? 'offline' };
    },
  };
  setGainHome(session, entity, { later: () => {} });
  const settled = async () => {
    for (let n = 0; n < 50 && gainPending(entity) > 0; n++) await tick();
    for (let n = 0; n < 5; n++) await tick();
  };
  return { entity, settled };
}

test('starting gold, claims on: a newborn\'s purse is the first save\'s, and its home keeps it whole with no claim', async () => {
  // creation's 100, a biography's 500 and the kit's 200, as the first save the vault took holds them
  const purse = STARTING_GOLD + 500 + 200;
  const A = await standHome('on', { items: [], goldPieces: purse });
  assert.equal(A.kept().goldPieces, purse);
  const save = await A.checkpoint({ ...A.kept(), goldPieces: purse });
  assert.deepEqual([save.goldPieces, A.home.held.flags ?? null], [purse, null]);
  assert.equal(A.ws.all('gained').length, 0, 'nothing was claimed');
});

test('starting gold, claims on: a start asked of a home pays nothing, the first time or again, and its coin does not stand (mutants: a start paid)', async (t) => {
  t.after(() => setGainHome(null));
  const A = await standHome('on', { items: [], goldPieces: 0 });
  const { entity, settled } = await paged(A);
  addStartingGold(entity);
  addGoldPieces(entity, 500, 'start');
  await settled();
  assert.deepEqual(A.ws.last('gained').rs.map((/** @type {any} */ r) => [r.c, r.why]), [[0, 'cap']]);
  assert.equal((await A.checkpoint({ ...A.kept(), goldPieces: entity.goldPieces })).goldPieces, 0);
  addGoldPieces(entity, 20_000, 'start');
  await settled();
  assert.deepEqual(A.ws.last('gained').rs.map((/** @type {any} */ r) => [r.c, r.why]), [[0, 'cap']]);
  assert.equal((await A.checkpoint({ ...A.kept(), goldPieces: 20_000 })).goldPieces, 0);
});

test('starting gold, claims log: a purse paid while the start is on its way is asked of the home too, never folded into it', async (t) => {
  t.after(() => setGainHome(null));
  const A = await standHome('log', { items: [], goldPieces: 0 });
  /** @type {() => void} */
  let go = () => {};
  const { entity, settled } = await paged(A, new Promise((r) => (go = () => r(undefined))));
  addGoldPieces(entity, 100, 'start');
  await tick();
  addGoldPieces(entity, 50, 'start');
  go();
  await settled();
  const paid = A.ws.frames.filter((/** @type {any} */ f) => f.t === 'gained').map((/** @type {any} */ f) => f.rs.map((/** @type {any} */ r) => r.c));
  assert.deepEqual(paid, [[100], [50]], 'the home\'s books hold every coin the page put in');
  assert.equal(entity.goldPieces, 150);
});
