// A room rented at the first building of a town's first block. No building's key is 0, so that one building is keyed
// 1 << 24 (src/systems/talk/talkTopics.js BUILDING_KEY_0), and under a town pack's layout tag its room's number reads
// as a round multiple of the tag. The act's frame takes that key (src/net/realm/actKinds.js), and the judge's rule
// reads the seat's key as that building's (src/systems/serviceActs.js). Played over the real judge and the real home,
// at Newcroft's inn.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { ACT_KINDS, BUILDING_KEY_MOST } from '../../src/net/realm/actKinds.js';
import { BUILDING_KEY_0, makeBuildingKey } from '../../src/systems/talk/talkTopics.js';
import { layoutRoomKey } from '../../src/world/interior/interiorShared.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set' : false;
const U = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
/** Newcroft, and its inn's room as a page with both town packs keys it. */
const NEWCROFT = 350389486;
const PACKS = 'beautiful-villages+beautiful-cities';
const roomOf = (/** @type {number} */ key) => `interior:m${NEWCROFT}.${layoutRoomKey(key, PACKS)}`;

test('the first building\'s key: the act\'s frame takes it, and nothing past it or under 1 (mutants: the key one short)', () => {
  assert.equal(makeBuildingKey(0, 0, 0), BUILDING_KEY_0);
  assert.equal(BUILDING_KEY_MOST, BUILDING_KEY_0, 'the largest key a building has');
  assert.equal(roomOf(BUILDING_KEY_0), `interior:m${NEWCROFT}.67108864`, 'the room the two players stood in');
  const ok = (/** @type {number} */ b) => ACT_KINDS.rentRoom.ok({ i: U(1), m: NEWCROFT, b, d: 1, q: 10, k: 0 });
  assert.deepEqual([BUILDING_KEY_0, makeBuildingKey(2, 2, 6), 1, BUILDING_KEY_0 + 1, 0, -1, 1.5].map(ok), [true, true, true, false, false, false, false]);
});

test('a room at the first building of a town, played: the home takes the act, the judge reads the seat as that building, the purse pays and the room is kept (mutants: the seat\'s key read as none)', { skip, timeout: 180_000 }, async () => {
  const { ptrProcess } = await import('../../tools/redteam.mjs');
  ptrProcess();
  const red = await import('../../tools/lib/redHome.mjs');
  const realm = await red.openRealm({ arena2: /** @type {string} */ (ARENA2) });
  try {
    const x = await realm.character({ gold: 5000 });
    const rent = async (/** @type {number} */ key, /** @type {string} */ at) => {
      await x.seat(at);
      const before = x.held().gold;
      const did = await x.act('rentRoom', { m: NEWCROFT, b: key, d: 1, q: 10, k: 0 });
      return { did, paid: before - x.held().gold };
    };
    const first = await rent(BUILDING_KEY_0, roomOf(BUILDING_KEY_0));
    assert.equal(first.did.ok, true, JSON.stringify(first.did).slice(0, 300));
    assert.ok(first.paid > 0, `the room is paid for, ${first.paid}`);
    const rooms = x.save().rentedRooms ?? [];
    assert.ok(rooms.some((/** @type {any} */ r) => r.mapId === NEWCROFT && r.buildingKey === BUILDING_KEY_0), JSON.stringify(rooms).slice(0, 300));
    // another building of the town rents as it did
    const other = await rent(makeBuildingKey(2, 2, 6), roomOf(makeBuildingKey(2, 2, 6)));
    assert.equal(other.did.ok, true, JSON.stringify(other.did).slice(0, 300));
    // a room asked from another building's seat is still refused: the seat's building is the one the act names
    assert.equal((await rent(BUILDING_KEY_0, roomOf(makeBuildingKey(3, 1, 2)))).did.ok, false);
    assert.equal((await rent(makeBuildingKey(3, 1, 2), roomOf(BUILDING_KEY_0))).did.ok, false);
  } finally {
    realm.release();
  }
});
