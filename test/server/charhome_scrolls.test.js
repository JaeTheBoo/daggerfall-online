// A Profession Scroll read and given back as realm acts (server/src/scrollActs.js, systems/scrolls/scrollActs.js),
// played under `claims on` over the real vault, account service, judge and stock (tools/lib/redHome.mjs openRealm). A
// read takes one scroll and answers a voucher for that read alone. The same read asked again, even after the home's
// list of money acts moved on, is answered from what the home kept and takes nothing more. The scroll comes back once,
// and only on the service's signed refusal of its read.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';
import { craftLaid } from '../../src/net/realm/craftBook.js';
import { ACT_KINDS, SEAT_OF, actFrameMax, craftKind } from '../../src/net/realm/actKinds.js';
import { actFrameOk } from '../../server/src/homeActs.js';
import { heldOf } from '../../src/net/realm/heldClock.js';
import { scrollsHeld } from '../../src/net/scrollLaw.js';
import { scrollVoucherTrue } from '../../src/net/scrollVoucher.js';
import { giveScroll } from '../../src/systems/scrolls/scrolls.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const W1 = '00000000000000a1';
const W2 = '00000000000000b2';
const I1 = '0000000000000011';
const I2 = '0000000000000022';
const I3 = '0000000000000033';
const I4 = '0000000000000044';
const I5 = '0000000000000055';
const SIG = 'ab'.repeat(32);
/** A seed as the home adds one to a craft act. */
const SEED = 'cd'.repeat(32);

/** A pack of `n` Profession Scrolls. @param {number} n */
const scrollPack = (n) => {
  /** @type {any[]} */
  const items = [];
  for (let k = 0; k < n; k++) giveScroll(items, 'profession');
  return items;
};
const held = (/** @type {any[]} */ items) => scrollsHeld(items, 'profession');

test('scroll acts: both are crafts with no seat, read where the character stands, and their frames fit (mutants: a read id of any shape)', () => {
  assert.deepEqual([craftKind('profScroll'), craftKind('profScrollBack')], [true, true]);
  assert.deepEqual([Object.hasOwn(SEAT_OF, 'profScroll'), Object.hasOwn(SEAT_OF, 'profScrollBack')], [false, false]);
  for (const [k, a] of /** @type {[string, any][]} */ ([
    ['profScroll', { w: W1, i: I1 }],
    ['profScrollBack', { w: W1, sig: SIG, i: I1 }],
  ])) {
    const m = { t: 'do', n: 2 ** 31 - 1, k, a, m: I4 };
    const raw = JSON.stringify(m);
    assert.ok(raw.length <= actFrameMax(k), `${k} ${raw.length}`);
    assert.equal(actFrameOk(raw, m), true);
  }
  // as the judge reads them: the page's act id, and the seed the home adds
  const asked = { i: I1, r: SEED };
  assert.equal(ACT_KINDS.profScroll.ok({ ...asked, w: W1 }), true);
  assert.equal(ACT_KINDS.profScroll.ok({ ...asked, w: 'A1' }), false, 'a read id is 16 hex');
  assert.equal(ACT_KINDS.profScrollBack.ok({ ...asked, w: W1, sig: SIG }), true);
  assert.equal(ACT_KINDS.profScrollBack.ok({ ...asked, w: W1, sig: 'AB'.repeat(32) }), false, 'a refusal is lower-case hex');
  assert.equal(ACT_KINDS.profScrollBack.ok({ ...asked, w: W1 }), false, 'and is needed');
});

test('scroll acts played under claims on: a read takes one scroll and is answered from what the home kept when asked again; the scroll comes back once, on the service\'s refusal alone (mutants: read taken twice; given back with no refusal; given back twice; kept read forgotten with the money acts)', { skip, timeout: 120_000 }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const x = await realm.character({ items: scrollPack(2) });
  realm.S.env.PROFESSIONS_OPEN = 'on';
  const key = realm.env.VAULT_KEY;
  assert.equal(held(x.items()), 2, 'the character starts with two scrolls (guard)');

  const read = await x.act('profScroll', { w: W1, i: I1 });
  assert.equal(read?.ok, true, JSON.stringify(read));
  assert.deepEqual(await scrollVoucherTrue(key, x.id, read.v), { w: W1 }, 'a voucher for this read');
  assert.equal(held(x.items()), 1, 'the home took one scroll');
  const page = { items: scrollPack(2) };
  assert.ok(craftLaid(page, read.pc), JSON.stringify(read.pc));
  assert.equal(held(page.items), 1, 'and the page lays the same');

  // its answer lost: asked again by its id, it is the same read, even once the money acts' list has let it go
  const again = await x.act('profScroll', { w: W1, i: I1 });
  assert.deepEqual([again?.ok, again?.v, held(x.items())], [true, read.v, 1]);
  x.H.home.held.heldClock = { ...heldOf(x.H.home.held.heldClock), ma: [] };
  const forgotten = await x.act('profScroll', { w: W1, i: I1 });
  assert.deepEqual([forgotten?.ok, forgotten?.v, held(x.items())], [true, read.v, 1]);
  // the same read under another id takes nothing
  assert.equal((await x.act('profScroll', { w: W1, i: I2 }))?.why, 'paid');
  assert.equal(held(x.items()), 1);

  // given back on no word of the service's, or on another read's: refused
  assert.equal((await x.act('profScrollBack', { w: W1, sig: SIG, i: I3 }))?.why, 'refund');
  assert.equal((await x.act('profScrollBack', { w: W2, sig: SIG, i: I3 }))?.why, 'refund');
  assert.equal(held(x.items()), 1);
  // the service refuses the read (a gathering track) and signs the refusal: the scroll comes back once
  const refused = await realm.S.call('/v1/prof/scroll', { character: x.id, profession: 'mining', v: read.v }, x.H.a.secret);
  assert.equal(refused.body.error, 'prof-scroll-craft', JSON.stringify(refused.body));
  const back = await x.act('profScrollBack', { w: W1, sig: refused.body.rs, i: I4 });
  assert.equal(back?.ok, true, JSON.stringify(back));
  assert.equal(held(x.items()), 2, 'the scroll is back');
  assert.ok(craftLaid(page, back.pc), JSON.stringify(back.pc));
  assert.equal(held(page.items), 2);
  assert.equal((await x.act('profScrollBack', { w: W1, sig: refused.body.rs, i: I5 }))?.why, 'refund', 'once');
  // the read given back is no longer the home's to answer: asked again, it is refused and takes nothing
  const after = await x.act('profScroll', { w: W1, i: I1 });
  assert.deepEqual([after?.why, after?.v, held(x.items())], ['paid', undefined, 2]);
  await x.checkpoint({ items: page.items });
  assert.equal(held(x.items()), 2, 'kept through a checkpoint');
});

test('scroll acts played under claims on: a pack with no scroll reads none, and a home with no vault key takes none (mutants: read with no scroll; read with no key)', { skip, timeout: 120_000 }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const none = await realm.character();
  const r = await none.act('profScroll', { w: W1, i: I1 });
  assert.equal(r?.ok, false);
  assert.equal(r?.v, undefined);
  const x = await realm.character({ items: scrollPack(1) });
  const key = realm.env.VAULT_KEY;
  t.after(() => (realm.env.VAULT_KEY = key));
  delete realm.env.VAULT_KEY;
  assert.equal((await x.act('profScroll', { w: W2, i: I2 }))?.why, 'judge');
  realm.env.VAULT_KEY = key;
  assert.equal(held(x.items()), 1, 'no scroll was taken');
});
