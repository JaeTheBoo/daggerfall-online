// An account's acts where the home holds the rules (claims on), over the real vault and the real judge: a deposit and
// a withdrawal are a bank's, asked at the seat the relay told the home. The honest character walks into Charing's
// bank and banks there; one asking from a dungeon, from another building, or of another region's account is refused.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';

const ARENA2 = process.env.ARENA2_PATH ?? '';
const skip = existsSync(ARENA2) ? false : 'the game data is not fetched (tools/fetch-data.sh)';
/** Charing (region 17), its bank and its temple, read off their classic blocks; a dungeon across the map. */
const CHARING = 17;
const BANK = 'interior:m4326545.66833';
const TEMPLE = 'interior:m4326545.196877';
const DUNGEON = 'dungeon:m187853213';

test('bank, claims on: in Charing\'s bank a deposit and a withdrawal are taken, and the purse moves by them', { skip }, async (t) => {
  const realm = await openRealm({ arena2: ARENA2 });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 5000 });
  await x.seat(BANK);
  const before = x.held().gold;
  assert.equal((await x.act('deposit', { r: CHARING, g: 2000 }))?.ok, true);
  assert.equal((await x.act('withdraw', { r: CHARING, g: 1000 }))?.ok, true);
  await x.checkpoint({ goldPieces: x.gold() });
  assert.equal(x.held().gold, before - 1000);
});

test('bank, claims on: from a dungeon, a temple or for another region\'s account, nothing is banked', { skip }, async (t) => {
  const realm = await openRealm({ arena2: ARENA2 });
  t.after(() => realm.release());
  const x = await realm.character({ gold: 5000 });
  const before = x.held().gold;
  const tries = [];
  for (const [room, r] of [[DUNGEON, CHARING], [TEMPLE, CHARING], [BANK, CHARING + 1]]) {
    await x.seat(room);
    tries.push((await x.act('deposit', { r, g: 2000 }))?.ok ?? null, (await x.act('withdraw', { r, g: 1000 }))?.ok ?? null);
    await x.seat(room, false);
  }
  assert.deepEqual(tries, [false, false, false, false, false, false]);
  await x.checkpoint({ goldPieces: before + 1000 });
  assert.equal(x.held().gold, before);
});
