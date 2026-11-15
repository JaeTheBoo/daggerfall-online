// An account's acts where the home holds the rules (claims on), over the real vault and the real judge on a thread of
// its own, as the game server runs it: a deposit and a withdrawal are a bank's, asked at the seat the relay told the
// home. Every honest bank banks: Charing's in its classic block and in each town pack's layout, another town's, a
// capital's, an Arena place's past the Bay. One asking from a building that is no bank (a house or a smithy, classic
// or pack-laid or past the Bay), from a dungeon, from a temple, or of another region's account is refused.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm, closeJudges } from '../../tools/lib/redHome.mjs';

const ARENA2 = process.env.ARENA2_PATH ?? '';
const skip = existsSync(ARENA2) ? false : 'the game data is not fetched (tools/fetch-data.sh)';
after(() => closeJudges());
/** Charing (region 17), its bank and its temple, read off their classic blocks; a dungeon across the map. */
const CHARING = 17;
const BANK = 'interior:m4326545.66833';
const TEMPLE = 'interior:m4326545.196877';
const DUNGEON = 'dungeon:m187853213';
/** The layout tag a page's building key carries for the town packs it laid the town with (interiorShared.js). */
const TAG = 0x1000000;
/**
 * Banks as the game server's room types them (placeUses.js buildingTypeOf), with their account's region: Charing's
 * under the villages' pack, the cities' and both, a second town's under both, the city of Daggerfall's under both, a
 * capital and an Arena place past the Bay, classic and pack-laid.
 */
const BANKS = /** @type {[string, number][]} */ ([
  [`interior:m4326545.${TAG + 66833}`, CHARING],
  ['interior:m1291010263.50594061', CHARING],
  [`interior:m4326545.${2 * TAG + 131857}`, CHARING],
  [`interior:m4326545.${3 * TAG + 131857}`, CHARING],
  [`interior:m35790853.${3 * TAG + 197393}`, CHARING],
  ['interior:m873988097.328460', 64],
  [`interior:m873988097.${2 * TAG + 328460}`, 64],
  ['interior:m175612192.131347', 62],
  [`interior:m175612192.${TAG + 131347}`, 62],
]);
/**
 * Buildings that are no bank: Charing's classic smithy and house, under both packs, Gothway's tavern under both, and
 * a house past the Bay.
 */
const NOT_BANKS = /** @type {[string, number][]} */ ([
  ['interior:m4326545.197383', CHARING],
  [`interior:m233992630.${3 * TAG + 266}`, CHARING],
  ['interior:m4326545.66573', CHARING],
  [`interior:m4326545.${3 * TAG + 197639}`, CHARING],
  [`interior:m4326545.${3 * TAG + 196877}`, CHARING],
  ['interior:m175612193.196877', 62],
]);
/**
 * Rooms of Charing the judge places but types as nothing: a record past its block's, classic and under both packs,
 * and a tag that names no pack.
 */
const UNTYPED = /** @type {[string, number][]} */ ([
  ['interior:m4326545.131834', CHARING],
  [`interior:m4326545.${3 * TAG + 131834}`, CHARING],
  [`interior:m4326545.${4 * TAG + 131857}`, CHARING],
]);

test('bank, claims on: in Charing\'s bank a deposit and a withdrawal are taken, and the purse moves by them', { skip }, async (t) => {
  const realm = await openRealm({ arena2: ARENA2, judge: 'thread' });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 5000 });
  await x.seat(BANK);
  const before = x.held().gold;
  assert.equal((await x.act('deposit', { r: CHARING, g: 2000 }))?.ok, true);
  assert.equal((await x.act('withdraw', { r: CHARING, g: 1000 }))?.ok, true);
  await x.checkpoint({ goldPieces: x.gold() });
  assert.equal(x.held().gold, before - 1000);
});

test('bank, claims on: every honest bank banks, in a town pack\'s layout and past the Bay as in a classic block', { skip, timeout: 600_000 }, async (t) => {
  const realm = await openRealm({ arena2: ARENA2, judge: 'thread' });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 5000 });
  const before = x.held().gold;
  const done = [];
  for (const [room, r] of BANKS) {
    await x.seat(room);
    done.push([room, (await x.act('deposit', { r, g: 400 }))?.ok ?? null, (await x.act('withdraw', { r, g: 100 }))?.ok ?? null]);
    await x.seat(room, false);
  }
  assert.deepEqual(done, BANKS.map(([room]) => [room, true, true]));
  await x.checkpoint({ goldPieces: x.gold() });
  assert.equal(x.held().gold, before - 300 * BANKS.length);
});

test('bank, claims on: from a house or a smithy, a building of no type, a dungeon, a temple or for another region\'s account, nothing is banked', { skip, timeout: 600_000 }, async (t) => {
  const realm = await openRealm({ arena2: ARENA2, judge: 'thread' });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 5000 });
  const before = x.held().gold;
  const tries = [];
  const asked = /** @type {[string, number][]} */ ([[DUNGEON, CHARING], [TEMPLE, CHARING], [BANK, CHARING + 1], ...NOT_BANKS, ...UNTYPED, [BANKS[2][0], CHARING + 1]]);
  for (const [room, r] of asked) {
    await x.seat(room);
    tries.push([room, (await x.act('deposit', { r, g: 2000 }))?.ok ?? null, (await x.act('withdraw', { r, g: 1000 }))?.ok ?? null]);
    await x.seat(room, false);
  }
  assert.deepEqual(tries, asked.map(([room]) => [room, false, false]));
  // and Charing's classic bank still reads as its classic block after the packs were read
  await x.seat(BANK);
  assert.equal((await x.act('deposit', { r: CHARING, g: 1000 }))?.ok, true);
  await x.checkpoint({ goldPieces: before - 1000 });
  assert.equal(x.held().gold, before - 1000);
});
