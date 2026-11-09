// A newborn realm character's makeup at its first save (src/net/realm/birthMakeup.js, server-account/src/realm.js
// firstSaveRefusal): what character creation makes passes, and a mastery, a path or its mirror, a prompt, reflexes, a
// race or a biography modifier past creation's range, a held clock or a night slept is refused before a byte lands.
// A newborn's bank is creation's too: blank accounts, no deed, no ship. Customs keeps its own measure.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { birthMakeupRefusal, serviceBirthRefusal, BIOGRAPHY_MODS } from '../../src/net/realm/birthMakeup.js';
import { firstSaveRefusal } from '../../server-account/src/realm.js';
import { playerEntity } from '../../src/characters/playerEntity.js';
import { snapshotPlayer } from '../../src/systems/save/save.js';
import { freshSave } from '../realmSeat.mjs';
import { createBankAccounts, createHouses, LOAN_AMNESTY } from '../../src/systems/banking.js';

/** A newborn as creation saves it: a Breton with average reflexes and the biography's usual answers. */
const born = (extra = {}) =>
  freshSave({
    race: 'Breton',
    raceId: 1,
    reflexes: 2,
    masteredSkills: [],
    arcanePath: null,
    martialPath: null,
    pathPrompted: false,
    martialPrompted: false,
    biographyResistPoisonMod: -10,
    biographyAvoidHitMod: -5,
    ...extra,
  });

test('birth makeup: what creation makes passes, a save of this build\'s newborn too', () => {
  assert.equal(birthMakeupRefusal(born()), null);
  assert.equal(birthMakeupRefusal(freshSave()), null, 'a field left out is creation\'s default');
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  assert.equal(birthMakeupRefusal(snapshotPlayer(entity)), null);
  for (let r = 0; r <= 4; r++) assert.equal(birthMakeupRefusal(born({ reflexes: r })), null);
  for (const k of BIOGRAPHY_MODS) assert.equal(birthMakeupRefusal(born({ [k]: -5 })), null, k);
});

test('birth makeup: a mastery, a path, a path hidden in the career\'s mirror, or a prompt already asked is refused', () => {
  assert.equal(birthMakeupRefusal(born({ masteredSkills: [3] })), 'masteries');
  assert.equal(birthMakeupRefusal(born({ masteredSkills: 'all' })), 'masteries');
  assert.equal(birthMakeupRefusal(born({ arcanePath: 'battlemage' })), 'paths');
  assert.equal(birthMakeupRefusal(born({ martialPath: 'blademaster' })), 'paths');
  const hidden = born({ career: { ...born().career, martialMirror: { path: 'blademaster', of: 'x' } } });
  delete hidden.martialPath;
  assert.equal(birthMakeupRefusal(hidden), 'paths', 'a restore reads the mirror where the path is left out');
  assert.equal(birthMakeupRefusal(born({ career: { ...born().career, arcaneMirror: { path: 'seer' } } })), 'paths');
  assert.equal(birthMakeupRefusal(born({ pathPrompted: true })), 'prompts');
});

test('birth makeup: reflexes, a race or a biography modifier past creation\'s range is refused', () => {
  assert.equal(birthMakeupRefusal(born({ reflexes: 5 })), 'reflexes');
  assert.equal(birthMakeupRefusal(born({ reflexes: -1 })), 'reflexes');
  assert.equal(birthMakeupRefusal(born({ reflexes: 1.5 })), 'reflexes');
  assert.equal(birthMakeupRefusal(born({ race: 'Vampire' })), 'race');
  assert.equal(birthMakeupRefusal(born({ race: 'toString' })), 'race');
  assert.equal(birthMakeupRefusal(born({ raceId: 3 })), 'race', 'the id is the race\'s own');
  for (const k of BIOGRAPHY_MODS) {
    assert.equal(birthMakeupRefusal(born({ [k]: 5 })), 'biography', `${k} above`);
    assert.equal(birthMakeupRefusal(born({ [k]: -50 })), 'biography', `${k} below`);
  }
});

test('birth makeup: the first save\'s law refuses a newborn past it, and leaves a customs character to customs', () => {
  // each names its own row, as every honest first save does
  const law = (save, row = { origin_id: null }, open = true) => firstSaveRefusal(JSON.stringify({ ...save, characterId: 'r1' }), { id: 'r1', ...row }, { customsOpen: open });
  assert.equal(law(born()), null);
  assert.deepEqual(law(born({ masteredSkills: [3, 4] })), { error: 'realm-birth' });
  assert.deepEqual(law(born({ biographyAvoidHitMod: 40 })), { error: 'realm-birth' });
  const customs = law(born({ masteredSkills: [3, 4], level: 12 }), { origin_id: 'o1', summary: JSON.stringify({ level: 12 }) });
  assert.equal(customs, null, 'a customs character brings what it earned offline');
  const shut = law(born({ level: 12 }), { origin_id: 'o1', summary: JSON.stringify({ level: 12 }) }, false);
  assert.deepEqual(shut, { error: 'customs-closed' }, 'while customs is closed, none comes in');
  assert.equal(law(born(), { origin_id: null }, false), null, 'a newborn is no customs');
});

test('birth makeup: a newborn carries no held clock and has slept no night', () => {
  assert.equal(birthMakeupRefusal(born({ held: { minutes: 9_999, seconds: 0 } })), 'held');
  assert.equal(birthMakeupRefusal(born({ held: {} })), 'held', 'the home starts it at the first checkout');
  assert.equal(birthMakeupRefusal(born({ restNightAt: 600_000 })), 'night');
  assert.equal(birthMakeupRefusal(born({ held: null, restNightAt: null })), null, 'none is what creation writes');
  const law = (save) => firstSaveRefusal(JSON.stringify(save), { origin_id: null });
  assert.deepEqual(law(born({ held: { minutes: 0, seconds: 0 } })), { error: 'realm-birth' });
  assert.deepEqual(law(born({ restNightAt: 600_000 })), { error: 'realm-birth' });
});

test("birth makeup: a newborn's bank is creation's - blank accounts, no deed, no ship, no decor paid, no loan's due date", () => {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  entity.bankAccounts = createBankAccounts();
  entity.houses = createHouses(entity.bankAccounts.length);
  const honest = snapshotPlayer(entity);
  assert.equal(birthMakeupRefusal(honest), null, "this build's newborn, its 71 blank rows and the amnesty it carries");
  assert.equal(honest.loanAmnesty, LOAN_AMNESTY);
  assert.equal(birthMakeupRefusal(born({ loanAmnesty: 0 })), null, 'a save from before the amnesty mark');
  const row = (o) => {
    const rows = createBankAccounts();
    Object.assign(rows[64], o);
    return rows;
  };
  assert.equal(birthMakeupRefusal(born({ bankAccounts: row({ accountGold: 5 }) })), 'accounts', 'gold in a bank past the Bay');
  assert.equal(birthMakeupRefusal(born({ bankAccounts: row({ loanTotal: 1100 }) })), 'accounts');
  assert.equal(birthMakeupRefusal(born({ bankAccounts: row({ loanDueDate: 9 }) })), 'accounts');
  assert.equal(birthMakeupRefusal(born({ bankAccounts: row({ hasDefaulted: true }) })), 'accounts');
  assert.equal(birthMakeupRefusal(born({ bankAccounts: 'rich' })), 'accounts');
  assert.equal(birthMakeupRefusal(born({ loanHeldDue: 518_400 })), 'accounts');
  assert.equal(birthMakeupRefusal(born({ loanAmnesty: 2 })), 'accounts');
  const houses = createHouses(71);
  houses[64] = { ...houses[64], buildingKey: 9, mapId: 3 };
  assert.equal(birthMakeupRefusal(born({ houses })), 'deeds');
  const more = createHouses(71);
  more[3] = { ...more[3], more: [{ buildingKey: 4, mapId: 3 }] };
  assert.equal(birthMakeupRefusal(born({ houses: more })), 'deeds', "a region's second deed too");
  assert.equal(birthMakeupRefusal(born({ ownedShip: 0 })), 'ship');
  assert.equal(birthMakeupRefusal(born({ shipCrossed: true })), 'ship');
  assert.equal(birthMakeupRefusal(born({ ownedShip: -1, shipCrossed: false })), null);
  assert.equal(birthMakeupRefusal(born({ sceneDecorPaid: { cabin: 120 } })), 'decor');
  assert.equal(birthMakeupRefusal(born({ sceneDecorPaid: {} })), null);
  const law = (save) => firstSaveRefusal(JSON.stringify(save), { origin_id: null });
  assert.deepEqual(law(born({ ownedShip: 1 })), { error: 'realm-birth' });
});

test("birth makeup: a newborn's services are creation's - no coven's prince drawn, no room rented, an empty book", () => {
  const entity = Object.assign(Object.create(Object.getPrototypeOf(playerEntity)), structuredClone({ ...playerEntity }));
  const honest = snapshotPlayer(entity);
  assert.deepEqual(honest.rentedRooms, [], 'this build writes no rooms for a newborn');
  assert.equal(honest.rewardBook, undefined, 'and no book');
  assert.equal(serviceBirthRefusal(honest), null);
  assert.equal(serviceBirthRefusal(born({ daedraSummonDay: 0, daedraSummonIndex: 0, rentedRooms: [], rewardBook: {} })), null);
  assert.equal(serviceBirthRefusal(born({ daedraSummonDay: null, rewardBook: { n: {}, k: {}, a: {} } })), null);
  assert.equal(birthMakeupRefusal(born({ daedraSummonDay: 41 })), 'summon');
  assert.equal(birthMakeupRefusal(born({ daedraSummonIndex: 3 })), 'summon');
  const room = { name: 'Inn', mapId: 3, buildingKey: 9, allocatedBedIndex: 0, expiryMinutes: 9e5, nights: 30 };
  assert.equal(birthMakeupRefusal(born({ rentedRooms: [room] })), 'rooms');
  assert.equal(birthMakeupRefusal(born({ rentedRooms: 'all' })), 'rooms');
  assert.equal(birthMakeupRefusal(born({ rewardBook: { n: { s: 4 } } })), 'book');
  assert.equal(birthMakeupRefusal(born({ rewardBook: 'paid' })), 'book');
  const law = (save) => firstSaveRefusal(JSON.stringify({ ...save, characterId: 'r1' }), { id: 'r1', origin_id: null });
  assert.equal(law(born()), null);
  assert.deepEqual(law(born({ rentedRooms: [room] })), { error: 'realm-birth' });
  assert.deepEqual(law(born({ rewardBook: { k: { s3: 1 } } })), { error: 'realm-birth' });
});
