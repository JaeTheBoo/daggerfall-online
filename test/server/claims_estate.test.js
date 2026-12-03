// An heir's estate under `claims on` (server/src/homeEstate.js, server-account/src/estateServed.js). The estate paid
// at an heir's birth is in its first save; one that grows after it (the mantle passing to a member already played) is
// paid by the line's slow tick as a letter of credit, and claimed of the home as `estate`. The home pays what the
// estate the line's record holds for the character's person grew past what its book holds paid. The honest heir keeps
// its letter. A second claim, a claim by a character of no line, a claim larger than the estate and a character whose
// estate was paid at birth are paid nothing past it. A claim asked before the line's write lands is kept, and paid as
// the home's own change at the checkpoint or seat after it has; where the home only watches, the page asks again.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { letterOfCredit, addItem } from '../../src/systems/inventory.js';
import { setGainHome, gainPending, gainTold } from '../../src/systems/gainGate.js';
import { placeChange, countGold } from '../../src/net/realm/homeChange.js';
import { standHome } from '../homeHarness.mjs';
import { estateStamped } from '../../server/src/homeEstate.js';
import { newHeld } from '../../src/net/realm/heldClock.js';

const tick = () => new Promise((r) => setTimeout(r, 0));
const LINE = 'line-0000000000000001';

/** Character `H` bound to person 1 of a line whose record holds `estate` for that person. */
async function bound(/** @type {any} */ H, /** @type {number} */ estate) {
  const db = H.S.env.DB;
  const row = await db.prepare('SELECT player FROM realm_characters WHERE id = ?1').bind(H.a.character).first();
  const record = JSON.stringify({ people: [{ id: 1, estate }, { id: 2, estate: 9_999 }] });
  await db
    .prepare('INSERT OR REPLACE INTO lineages (player, id, surname, model, record, rev, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, 1, 0, 0)')
    .bind(row.player, LINE, 'Stone', 'bloodline', record)
    .run();
  await db.prepare('UPDATE realm_characters SET lineage_id = ?1, person_id = 1 WHERE id = ?2').bind(LINE, H.a.character).run();
}

/** The page over the home: the gate's session answered by the home's own `gained`. */
function paged(/** @type {any} */ H) {
  const entity = { goldPieces: H.kept().goldPieces, items: [] };
  let q = 0;
  setGainHome(
    {
      gain: async (/** @type {any[]} */ cs, sp = 0) => {
        const n = ++q;
        await H.sendOnce({ t: 'gain', q: n, cs, ...(sp > 0 ? { sp } : {}) });
        const f = H.ws.frames.filter((/** @type {any} */ x) => x.t === 'gained' && x.q === n).at(-1);
        if (f?.own) placeChange(entity, f.own);
        return f?.ok ? { ok: true, rs: f.rs } : { ok: false, why: f?.why ?? 'offline' };
      },
    },
    entity,
    { later: () => {} },
  );
  const settled = async () => {
    for (let n = 0; n < 50 && gainPending(entity) > 0; n++) await tick();
    for (let n = 0; n < 5; n++) await tick();
  };
  /** The line's tick pays `due`: a letter of credit, claimed of the home (legacyHost.js payEstateOf). */
  const pay = async (/** @type {number} */ due) => {
    addItem(entity.items, letterOfCredit(due));
    gainTold(entity, due, { kind: 'estate' });
    await settled();
    return H.ws.last('gained').rs[0];
  };
  return { entity, pay };
}

let seq = 0;
const claimed = async (/** @type {any} */ H, /** @type {number} */ c) => {
  const i = (0x5000 + ++seq).toString(16).padStart(16, '0');
  await H.sendOnce({ t: 'gain', q: 900 + seq, cs: [{ i, k: 'estate', c }] });
  return H.ws.last('gained').rs[0];
};

test('estate, an honest heir under claims on: the estate its line grew after its birth is paid once, and its letter kept (mutants: no estate prover; the book not moved)', async (t) => {
  t.after(() => setGainHome(null));
  const H = await standHome('on', { goldPieces: 100, items: [] });
  // the checkout found no line: the book holds nothing paid
  assert.equal(H.home.held.heldClock.pv?.estate?.b?.e, 0);
  await bound(H, 2_000);
  const { entity, pay } = paged(H);
  const r = await pay(2_000);
  assert.deepEqual([r.c, r.pv, r.why], [2_000, 1, undefined]);
  const save = await H.checkpoint({ ...H.kept(), goldPieces: entity.goldPieces, items: entity.items });
  const g = countGold(save);
  assert.equal(g.c + g.p, 2_100, 'the letter is the heir\'s');
  assert.deepEqual(H.home.held.flags ?? null, null);
  // the same estate claimed again pays nothing: nothing grew, and the claim is kept for a write to come
  assert.deepEqual([(await claimed(H, 2_000)).c, (await claimed(H, 2_000)).why], [0, 'kept']);
  // the estate grows again, by another fall: only the growth is paid
  await bound(H, 2_500);
  assert.deepEqual([(await claimed(H, 9_000)).c], [500]);
});

test('estate, a cheating page under claims on: a character of no line, an heir paid at its birth and a second claim are paid nothing (mutants: the book read as none; the estate not the line\'s)', async () => {
  const H = await standHome('on', { goldPieces: 100, items: [] });
  // of no line: the service holds no estate for it
  assert.deepEqual([(await claimed(H, 5_000)).c, (await claimed(H, 5_000)).why], [0, 'kept']);
  // an heir whose first save held its estate: its checkout writes the estate as paid
  const B = await standHome('on', { goldPieces: 100, items: [] });
  await bound(B, 3_000);
  const h = B.home.held;
  const fresh = await estateStamped(B.env, { id: h.id, lease: h.lease, epoch: h.epoch, heldClock: newHeld() });
  assert.equal(fresh.pv.estate.b.e, 3_000);
  h.heldClock = { ...h.heldClock, pv: fresh.pv };
  assert.equal((await claimed(B, 3_000)).c, 0, 'the birth\'s estate is the first save\'s');
  const kept = await B.checkpoint({ ...B.kept(), goldPieces: 100 + 3_000 });
  assert.equal(kept.goldPieces, 100);
});

test('estate route: the service answers a held checkout only, and the person the character was bound to', async () => {
  const H = await standHome('on', { goldPieces: 100, items: [] });
  await bound(H, 750);
  const { vaultEstate } = await import('../../server-account/src/estateServed.js');
  const h = H.home.held;
  const ctx = { db: H.S.env.DB };
  assert.deepEqual(await vaultEstate(ctx, null, { id: h.id, lease: h.lease, epoch: h.epoch }), { e: 750 });
  assert.deepEqual(await vaultEstate(ctx, null, { id: h.id, lease: 'f'.repeat(32), epoch: h.epoch }), { error: 'stale' });
  assert.deepEqual(await vaultEstate(ctx, null, { id: h.id, lease: h.lease }), { error: 'body' });
});

test('estate, kept under claims on: a claim asked before the line\'s write is kept, and paid once as a change when the write lands (mutants: left waiting; paid twice; paid with nothing grown)', async () => {
  const H = await standHome('on', { goldPieces: 100, items: [] });
  await bound(H, 0);
  const r = await claimed(H, 1_500);
  assert.deepEqual([r.c, r.why], [0, 'kept']);
  assert.deepEqual(H.home.held.flags ?? null, null, 'a kept claim is no rule\'s word');
  // nothing grew: a checkpoint pays nothing
  await H.checkpoint(H.kept());
  assert.equal(H.ws.all('own').filter((/** @type {any} */ f) => f.c > 0).length, 0);
  // the line's write lands: the next checkpoint pays the growth once, as the home's change
  await bound(H, 1_200);
  const was = H.home.held.owned.pc;
  await H.checkpoint(H.kept());
  const paid = H.ws.all('own').filter((/** @type {any} */ f) => f.c > 0);
  assert.deepEqual(paid.map((/** @type {any} */ f) => f.c), [1_200], 'the growth, not the page\'s figure');
  assert.equal(H.home.held.owned.pc, was + 1_200);
  await H.checkpoint(H.kept());
  assert.equal(H.ws.all('own').filter((/** @type {any} */ f) => f.c > 0).length, 1, 'paid once');
  // the same claim asked again is answered as paid before
  await H.sendOnce({ t: 'gain', q: 990, cs: [{ i: (0x5000 + seq).toString(16).padStart(16, '0'), k: 'estate', c: 1_500 }] });
  assert.deepEqual([H.ws.last('gained').rs[0].c, H.ws.last('gained').rs[0].was], [0, 1_200]);
});

test('estate, claims log: a claim with nothing grown is asked again, and nothing is kept', async () => {
  const H = await standHome('log', { goldPieces: 100, items: [] });
  await bound(H, 0);
  assert.equal((await claimed(H, 1_500)).why, 'wait');
  assert.equal(H.home.held.heldClock.pv?.estate?.b?.k, undefined);
});
