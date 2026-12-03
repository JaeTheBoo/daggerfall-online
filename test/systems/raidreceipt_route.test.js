// Which reward a receipt the relay hands the page is (src/systems/staffEventSpoils.js staffClaims, wired in
// src/scenes/raidHost.js): a staff event's names its event, a raid's its settlement. Where the relay saw the account
// strike in a raid it marks the receipt `v` 1, and that receipt is still the raid's: taken for a staff event's, the
// home refuses it for its version and the town's thanks are never claimed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { mintRaidReceipt, readRaidReceipt } from '../../src/net/raid/raidReceipt.js';
import { mintStaffReceipt, readStaffReceipt } from '../../src/net/staffEvent/staffEventReceipt.js';
import { staffClaims } from '../../src/systems/staffEventSpoils.js';

const { subtle } = globalThis.crypto;
const env = { subtle, nowS: 1_800_000_000 };
const S = 'a'.repeat(32);
const RAID = '3:9:500';

test('a raid\'s receipt is the raid\'s with the relay\'s mark on it or without, and a staff event\'s is the staff\'s (mutants: any `v` taken for a staff event\'s)', async () => {
  const plain = readRaidReceipt(await mintRaidReceipt({ w: RAID, s: S, c: 777, y: 2 }, null, env));
  const seen = readRaidReceipt(await mintRaidReceipt({ w: RAID, s: S, c: 777, y: 2, v: 1 }, null, env));
  assert.deepEqual([plain?.v, seen?.v], [undefined, 1], 'the relay\'s mark of a strike it saw (guard)');
  assert.deepEqual([staffClaims(plain), staffClaims(seen)], [false, false]);
  const staff = readStaffReceipt(await mintStaffReceipt({ v: 'ev12345', s: S, c: 777, r: 1 }, null, env));
  assert.equal(staffClaims(staff), true);
  assert.deepEqual([staffClaims(null), staffClaims({}), staffClaims({ v: 0 })], [false, false, false]);
});
