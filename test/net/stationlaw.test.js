// @ts-check
// A crafting station's fee law (src/net/stationLaw.js): which station each work is done at, the fee split coin first
// and then the pack's letters, the voucher on the wire, and the key both signatures use, derived from the vault's key.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createHmac } from 'node:crypto';

import {
  DISENCHANT_MOST, OWN_STATION_FEE, STATION_FEES, VOUCHER_MAX, feeSplit, feeWorksOk, feesOf, refusalSig, refusalTrue, stationFeeOf, stationOk, voucherParts,
  voucherSig, voucherText, voucherTrue, workStation,
} from '../../src/net/stationLaw.js';
import { ALCHEMY_FEE, ENCHANT_FEE, FORGE_FEE, JEWEL_FEE, LOOM_FEE, MASON_FEE, WORKBENCH_FEE } from '../../src/net/professionLaw.js';
import { realmLetterOfCredit } from '../../src/net/realm/realmGoldLaw.js';

const KEY = 'vault-key-for-the-station-pins';
const CI = 'r0123456789abcdef0123';
const W = '00000000000000a1';

test('stations: each work is done at its own station, and cooking asks no fee', () => {
  assert.deepEqual(STATION_FEES, {
    alchemy: ALCHEMY_FEE, enchant: ENCHANT_FEE, forge: FORGE_FEE, jewel: JEWEL_FEE, loom: LOOM_FEE, mason: MASON_FEE, workbench: WORKBENCH_FEE,
  });
  const cases = [
    ['brew', {}, 'alchemy'],
    ['mix', {}, 'alchemy'],
    ['mix', { away: true }, null],
    ['mix', { away: 1 }, 'alchemy'],
    ['disenchant', {}, 'enchant'],
    ['reforge', {}, 'enchant'],
    ['smelt', { recipe: 'ingot:iron' }, 'forge'],
    ['smelt', { recipe: 'saw:pine' }, 'workbench'],
    ['smelt', { recipe: 'cure:rat' }, 'loom'],
    ['smelt', { recipe: 'cut:stone' }, 'mason'],
    ['smelt', { recipe: 'transmute:tin' }, 'alchemy'],
    ['smelt', { recipe: 'no:such' }, null],
    ['craft', { recipe: 'dagger:iron' }, 'forge'],
    ['craft', { recipe: 'staff:pine' }, 'workbench'],
    ['craft', { recipe: 'leather-cuirass:cured' }, 'loom'],
    ['craft', { recipe: 'column:stone' }, 'mason'],
    ['craft', { recipe: 'ring:silver' }, 'jewel'],
    ['craft', { recipe: 'stew:north' }, null],
    ['master', { recipe: 'dagger:iron' }, 'forge'],
    ['temper', { recipe: 'dagger:iron' }, 'forge'],
    ['temper', { recipe: 'leather-cuirass:cured' }, 'loom'],
    ['craft', {}, null],
  ];
  for (const [kind, b, f] of cases) assert.equal(workStation(/** @type {string} */ (kind), b), f, `${kind} ${JSON.stringify(b)}`);
  assert.equal(stationOk('forge'), true);
  assert.equal(stationOk('fire'), false);
  assert.equal(stationOk('toString'), false);
});

test('stations: a fee takes the coin first, then the pack\'s letters, and is short past both (mutants: coin before paper)', () => {
  const letter = (v) => realmLetterOfCredit(v);
  assert.deepEqual(feeSplit({ goldPieces: 80, items: [letter(500)] }, 50), { c: 50, p: 0 }, 'the purse pays it all');
  assert.deepEqual(feeSplit({ goldPieces: 30, items: [letter(100)] }, 50), { c: 30, p: 20 }, 'the purse first, the letter the rest');
  assert.deepEqual(feeSplit({ goldPieces: 0, items: [letter(20), letter(40)] }, 50), { c: 0, p: 50 });
  assert.equal(feeSplit({ goldPieces: 10, items: [letter(20)] }, 50), null, 'short');
  assert.equal(feeSplit({ goldPieces: 10 }, 50), null);
  // a letter in another list is not drawn: a payment takes only the pack's
  assert.equal(feeSplit({ goldPieces: 10, items: [], wagonItems: [letter(500)] }, 50), null);
});

test('stations: a voucher is its work, its station, its station\'s own fee or an own station\'s and a signature, and nothing longer', () => {
  const sig = 'ab'.repeat(32);
  const v = voucherText(W, 'forge', FORGE_FEE, sig);
  assert.deepEqual(voucherParts(v), { w: W, f: 'forge', g: FORGE_FEE, sig });
  assert.ok(v.length <= VOUCHER_MAX);
  assert.equal(voucherParts(voucherText(W, 'forge', FORGE_FEE - 1, sig)), null, 'a fee that is not the station\'s');
  assert.equal(OWN_STATION_FEE, 0);
  assert.deepEqual(voucherParts(voucherText(W, 'alchemy', OWN_STATION_FEE, sig)), { w: W, f: 'alchemy', g: 0, sig }, 'an own station\'s, free');
  assert.equal(voucherParts(voucherText(W, 'alchemy', 1, sig)), null, 'neither the station\'s fee nor an own station\'s');
  assert.equal(voucherParts(voucherText(W, 'fire', 0, sig)), null, 'no such station');
  assert.equal(voucherParts(voucherText('A'.repeat(16), 'forge', FORGE_FEE, sig)), null);
  assert.equal(voucherParts(`${v}0`), null);
  assert.equal(voucherParts(42), null);
});

test('stations: one voucher pays a fee for each piece of a disenchant, up to the most one takes, and one fee for any other work (mutants: many fees at any station; no most)', () => {
  const sig = 'ab'.repeat(32);
  assert.equal(stationFeeOf('enchant'), ENCHANT_FEE);
  assert.equal(stationFeeOf('enchant', 3), 3 * ENCHANT_FEE);
  for (const [f, n, isAllowed] of /** @type {[string, unknown, boolean][]} */ ([
    ['enchant', 1, true], ['enchant', DISENCHANT_MOST, true], ['enchant', DISENCHANT_MOST + 1, false],
    ['enchant', 0, false], ['enchant', 1.5, false], ['enchant', '2', false], ['forge', 1, true], ['forge', 2, false],
  ])) assert.equal(feeWorksOk(f, n), isAllowed, `${f} ${n}`);

  const paid = (/** @type {number} */ g) => voucherText(W, 'enchant', g, sig);
  const most = paid(DISENCHANT_MOST * ENCHANT_FEE);
  assert.deepEqual(voucherParts(most), { w: W, f: 'enchant', g: DISENCHANT_MOST * ENCHANT_FEE, sig });
  assert.ok(most.length <= VOUCHER_MAX);
  assert.equal(voucherParts(paid((DISENCHANT_MOST + 1) * ENCHANT_FEE)), null, 'past the most');
  assert.equal(voucherParts(paid(2 * ENCHANT_FEE - 1)), null, 'no whole number of fees');
  assert.equal(voucherParts(voucherText(W, 'forge', 2 * FORGE_FEE, sig)), null, 'two fees at a station that takes one');

  assert.equal(feesOf('disenchant', { provenances: ['a', 'b', 'c'] }), 3);
  assert.equal(feesOf('disenchant', { provenance: 'a' }), 1, "an older page's one piece");
  assert.equal(feesOf('craft', { provenances: ['a', 'b'] }), 1, 'no other work pays by the piece');
});

test('stations: both signatures use a key derived from the vault\'s key, never the vault\'s key itself (mutants: the voucher\'s key)', async () => {
  const derived = createHmac('sha256', KEY).update('dfo station vouchers').digest();
  const text = `voucher:${CI}:${W}:forge:${FORGE_FEE}`;
  const sig = await voucherSig(KEY, CI, W, 'forge', FORGE_FEE);
  assert.equal(sig, createHmac('sha256', derived).update(text).digest('hex'));
  assert.notEqual(sig, createHmac('sha256', KEY).update(text).digest('hex'), 'not the vault key\'s own HMAC');
  assert.equal(await refusalSig(KEY, CI, W), createHmac('sha256', derived).update(`refused:${CI}:${W}`).digest('hex'));
  assert.equal(await voucherSig('', CI, W, 'forge', FORGE_FEE), null, 'no vault key, no voucher');
  assert.equal(await voucherSig(undefined, CI, W, 'forge', FORGE_FEE), null);
  // a second key derives its own, and the first still signs as it did
  assert.notEqual(await voucherSig(`${KEY}2`, CI, W, 'forge', FORGE_FEE), sig);
  assert.equal(await voucherSig(KEY, CI, W, 'forge', FORGE_FEE), sig);
});

test('stations: a voucher is true only for its own character, work and fee; a refusal only for its own work', async () => {
  const v = voucherText(W, 'forge', FORGE_FEE, /** @type {string} */ (await voucherSig(KEY, CI, W, 'forge', FORGE_FEE)));
  assert.deepEqual(await voucherTrue(KEY, CI, v), { w: W, f: 'forge', g: FORGE_FEE, sig: v.split('.')[3] });
  assert.equal(await voucherTrue(KEY, 'r' + 'f'.repeat(20), v), null, 'another character');
  assert.equal(await voucherTrue(`${KEY}2`, CI, v), null, 'another key');
  assert.equal(await voucherTrue(KEY, CI, v.replace(W, '00000000000000b2')), null, 'another work');
  assert.equal(await voucherTrue(KEY, CI, voucherText(W, 'forge', FORGE_FEE, '0'.repeat(64))), null, 'forged');
  const loom = voucherText(W, 'loom', LOOM_FEE, v.split('.')[3]);
  assert.equal(await voucherTrue(KEY, CI, loom), null, 'the signature names its station');
  const rs = /** @type {string} */ (await refusalSig(KEY, CI, W));
  assert.equal(await refusalTrue(KEY, CI, W, rs), true);
  assert.equal(await refusalTrue(KEY, CI, '00000000000000b2', rs), false, 'another work\'s refusal');
  assert.equal(await refusalTrue(KEY, CI, W, v.split('.')[3]), false, 'a voucher is no refusal');
  assert.equal(await refusalTrue(KEY, CI, W, 'zz'), false);
  assert.equal(await refusalTrue('', CI, W, rs), false);
});
