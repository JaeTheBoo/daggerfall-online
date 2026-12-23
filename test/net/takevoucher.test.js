// The home's word for goods put into the Stores (src/net/takeVoucher.js): good for one account, one character, one
// put-in and one material, and for the units it names. And the templates a material stands in a pack under
// (src/systems/professions/materialTemplates.js), which the home counts it by, against what the pack's own mint makes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { TAKES_KEPT_MAX, takeVoucher, takeVoucherUnits, takesKeptOf } from '../../src/net/takeVoucher.js';
import { DEPOSIT_MAX } from '../../src/net/bagLaw.js';
import { withdrawable } from '../../src/net/professionLaw.js';
import { heldOf, newHeld } from '../../src/net/realm/heldClock.js';
import { materialTemplatesOf } from '../../src/systems/professions/materialTemplates.js';
import { mintMaterialItem } from '../../src/systems/professions/profItems.js';
import { materialKeys } from '../../src/systems/materialsBag.js';

const KEY = 'vault-key-for-the-put-ins';
const TAKE = { player: 'player-1', character: 'r0123456789abcdef0123', id: 'put-in-0001', material: 'gem:ruby', units: 12 };

test('a voucher proves its units for its own put-in alone', async () => {
  const word = await takeVoucher(KEY, TAKE);
  assert.equal(await takeVoucherUnits(KEY, TAKE, word), 12);
  for (const other of [{ player: 'player-2' }, { character: 'r0123456789abcdef9999' }, { id: 'put-in-0002' }, { material: 'gem:diamond' }])
    assert.equal(await takeVoucherUnits(KEY, { ...TAKE, ...other }, word), 0, JSON.stringify(other));
  assert.equal(await takeVoucherUnits('another-key', TAKE, word), 0);
  assert.equal(await takeVoucherUnits(KEY, TAKE, String(word).replace(/^12\./, '13.')), 0, 'the units are signed too');
  for (const none of ['', null, undefined, 12, '12', `0.${'a'.repeat(64)}`, `${DEPOSIT_MAX + 1}.${'a'.repeat(64)}`])
    assert.equal(await takeVoucherUnits(KEY, TAKE, none), 0, String(none));
  assert.equal(await takeVoucher('', TAKE), null, 'no key, no voucher');
  assert.equal(await takeVoucherUnits(undefined, TAKE, word), 0);
});

test('the held clock keeps the readable put-ins, the newest, and no other', () => {
  const good = { i: 'put-in-0001', m: 'gem:perfect-ruby', u: 3 };
  const bad = [{ ...good, u: 0 }, { ...good, u: DEPOSIT_MAX + 1 }, { ...good, i: 'x' }, { ...good, i: undefined }, { ...good, m: 'Ruby\n' }, null, 'take'];
  assert.deepEqual(takesKeptOf([...bad, { ...good, more: 1 }]), [good]);
  assert.deepEqual(takesKeptOf({ 0: good }), []);
  const many = Array.from({ length: TAKES_KEPT_MAX + 5 }, (_, i) => ({ ...good, i: `put-in-${String(i).padStart(4, '0')}` }));
  assert.deepEqual(takesKeptOf(many), many.slice(5));
  assert.deepEqual(heldOf({ ...newHeld(), tk: [good, null] })?.tk, [good], 'carried on the clock');
  assert.equal(heldOf({ ...newHeld(), tk: [null] })?.tk, undefined);
});

test('every material a pack may hold stands under the templates its mint makes, and no two materials share one', () => {
  const owner = new Map();
  for (const key of materialKeys().filter(withdrawable)) {
    const templates = materialTemplatesOf(key);
    for (const survival of [true, false]) assert.ok(templates.includes(mintMaterialItem(key, survival).templateIndex), key);
    for (const template of templates) {
      assert.equal(owner.get(template) ?? key, key, `template ${template}`);
      owner.set(template, key);
    }
  }
  assert.deepEqual(materialTemplatesOf('gem:nothing'), []);
});
