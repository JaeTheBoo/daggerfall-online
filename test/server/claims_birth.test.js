// Creation's gold where the home holds the rules (claims on): creation pays 100, a biography's answers more, the
// realism kit its purses, each in its own call, and the page claims them of the home as one start (gainGate.js). The
// honest character keeps all of it through the checkpoint. A second start, and a start past what creation can hand
// anyone, are not kept.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync, readdirSync, readFileSync } from 'node:fs';
import { join } from 'node:path';
import { addGoldPieces } from '../../src/systems/inventory.js';
import { addStartingGold, STARTING_GOLD } from '../../src/systems/startingGear.js';
import { setGainHome, gainPending } from '../../src/systems/gainGate.js';
import { placeChange } from '../../src/net/realm/homeChange.js';
import { START_GOLD_MOST } from '../../src/net/realm/claimBook.js';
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

test('starting gold, claims on: creation\'s three purses are one start, and the honest character keeps them all', async (t) => {
  t.after(() => setGainHome(null));
  const A = await standHome('on', { items: [], goldPieces: 0 });
  const { entity, settled } = await paged(A);
  addStartingGold(entity);
  addGoldPieces(entity, 500, 'start');
  addGoldPieces(entity, 200, 'start');
  await settled();
  const starts = A.ws.frames.filter((/** @type {any} */ f) => f.t === 'gained');
  assert.deepEqual(starts.map((/** @type {any} */ f) => f.rs.map((/** @type {any} */ r) => r.c)), [[800]], 'one claim, paid whole');
  assert.equal(entity.goldPieces, 800);
  const save = await A.checkpoint({ ...A.kept(), goldPieces: entity.goldPieces });
  assert.deepEqual([save.goldPieces, A.home.held.flags ?? null], [800, null]);
});

test('starting gold, claims on: a second start, and one past what creation hands anyone, are not kept', async (t) => {
  t.after(() => setGainHome(null));
  const A = await standHome('on', { items: [], goldPieces: 0 });
  const { entity, settled } = await paged(A);
  addGoldPieces(entity, 20_000, 'start');
  await settled();
  assert.deepEqual(A.ws.last('gained').rs.map((/** @type {any} */ r) => [r.c, r.why]), [[START_GOLD_MOST, 'cap']]);
  assert.equal((await A.checkpoint({ ...A.kept(), goldPieces: entity.goldPieces })).goldPieces, START_GOLD_MOST);
  addGoldPieces(entity, 100, 'start');
  await settled();
  assert.deepEqual(A.ws.last('gained').rs.map((/** @type {any} */ r) => [r.c, r.why]), [[0, 'paid']]);
  assert.equal((await A.checkpoint({ ...A.kept(), goldPieces: entity.goldPieces })).goldPieces, START_GOLD_MOST);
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

const ARENA2 = process.env.ARENA2_PATH ?? '';
test('starting gold: the most a start pays holds creation\'s 100, the most gold any biography file names, and the kit\'s purses', { skip: existsSync(ARENA2) ? false : 'the game data is not fetched (tools/fetch-data.sh)' }, () => {
  const files = readdirSync(ARENA2).filter((f) => /^BIOG\d\dT0\.TXT$/i.test(f));
  assert.ok(files.length >= 18, files.join());
  const most = Math.max(
    ...files.map((f) =>
      readFileSync(join(ARENA2, f), 'latin1')
        .split(/\r?\n/)
        .filter((l) => /^\s*GP\b/i.test(l))
        .reduce((s, l) => s + Math.abs(Number.parseInt(l.replace(/^\s*GP\s*/i, '').replace(/\s+/g, ''), 10) || 0), 0),
    ),
  );
  assert.equal(most, 1_000);
  assert.ok(START_GOLD_MOST >= STARTING_GOLD + most + 400 + 100);
});
