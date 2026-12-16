// The staff page's side of the positions: the tab's door keeps the grants the service named and answers `may` from
// them (staff/app/staffDoor.js), a character's acts are only the member's (actionsModel.js characterActs), and the
// notice and the audit log say a position in words (memberWords, auditModel.js roleWords).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { characterActs, characterLine, memberWords, staffRoleWords, ACT_GRANTS, POSITION_WORDS } from '../../staff/app/actionsModel.js';
import { roleWords } from '../../staff/app/auditModel.js';
import { createStaffDoor } from '../../staff/app/staffDoor.js';
import { STAFF_GRANTS, STAFF_POSITIONS, grantsOfPositions } from '../../src/net/staffGrants.js';

const NOW_SECONDS = 1_800_000_000;

/** A tab's session storage, kept in a map. */
function tabStore() {
  const kept = new Map();
  return { getItem: (key) => (kept.has(key) ? kept.get(key) : null), setItem: (key, value) => kept.set(key, String(value)), removeItem: (key) => kept.delete(key) };
}

/** A made-up service answering `answers` in turn, and what it was asked. */
function service(answers) {
  const asked = [];
  const fetch = async (url, init) => {
    asked.push({ url, body: JSON.parse(init.body) });
    const next = answers.shift();
    return { ok: next.status < 400, status: next.status, json: async () => next.body };
  };
  return { asked, fetch };
}

/** A door signed in as the finish answer `said` names. */
async function signedInDoor(said, more = []) {
  const tabStorage = tabStore();
  tabStorage.setItem('dagger.staff.discord', JSON.stringify({ state: 's', verifier: 'v'.repeat(43) }));
  const made = service([{ status: 200, body: { session: 'token', expiresAt: NOW_SECONDS + 3600, ...said } }, ...more]);
  const door = createStaffDoor({ fetch: made.fetch, base: '', tabStorage, now: () => NOW_SECONDS * 1000 });
  assert.equal((await door.collect({ state: 's', pass: 'p' })).ok, true);
  return { door, asked: made.asked };
}

test("the door keeps a position's grants and answers may from them; an Admin may do anything", async () => {
  const { door } = await signedInDoor({ role: 'staff', positions: ['events'], grants: [...grantsOfPositions(['events']), 'a-grant-the-page-does-not-know'], handle: 'Eve' });
  assert.deepEqual(door.who().grants, grantsOfPositions(['events']), 'a word the page does not know is dropped');
  assert.deepEqual(['events', 'characters', 'sign-out', 'reports', 'ban', 'red-line', 'settings'].map(door.may), [true, true, true, false, false, false, false]);
  const admin = (await signedInDoor({ role: 'admin', positions: [], grants: [...STAFF_GRANTS], handle: 'Ada' })).door;
  assert.ok(STAFF_GRANTS.every(admin.may));
  const unnamed = (await signedInDoor({ role: 'staff', handle: 'Old' })).door;
  assert.equal(unnamed.may('metrics'), false, 'a session that names no grants opens nothing');
});

test('the door asks the service who the member is now, and keeps the grants it answers', async () => {
  const { door, asked } = await signedInDoor({ role: 'staff', positions: ['moderator'], grants: grantsOfPositions(['moderator']), handle: 'Mo' }, [
    { status: 200, body: { role: 'staff', positions: ['moderator', 'events'], grants: grantsOfPositions(['moderator', 'events']), handle: 'Mo' } },
  ]);
  assert.equal(door.may('events'), false);
  assert.equal((await door.refreshWho()).ok, true);
  assert.equal(asked[1].url, '/v1/staff/me');
  assert.equal(door.may('events'), true);
  assert.deepEqual(door.who().positions, ['moderator', 'events']);
  assert.equal(door.session(), 'token', 'the session itself is kept');
});

test("a character's acts are only those the member's grants hold", () => {
  const record = { standing: { mutedUntil: 0, bannedUntil: 0, frozenUntil: 0 }, character: { held: null } };
  const actsOf = (positions) => characterActs(record, NOW_SECONDS, { may: (grant) => grantsOfPositions(positions).includes(grant) });
  assert.deepEqual(actsOf(['moderator']), ['ban', 'mute', 'freeze', 'signout', 'rename', 'watch']);
  assert.deepEqual(actsOf(['events']), ['signout', 'watch']);
  assert.deepEqual(actsOf(['manager']), characterActs(record, NOW_SECONDS).filter((act) => act !== 'transfer' && act !== 'aurum'), "full access offers every act but Transfer and Give Aurum, each an Admin's alone");
  const banned = { ...record, standing: { ...record.standing, bannedUntil: NOW_SECONDS + 60 } };
  assert.deepEqual(characterActs(banned, NOW_SECONDS, { may: (grant) => grantsOfPositions(['moderator']).includes(grant) }).slice(0, 2), ['mute', 'freeze'], 'no Unban for a Moderator');
  for (const grant of Object.values(ACT_GRANTS)) assert.ok(STAFF_GRANTS.includes(grant), grant);
});

test('a position in words: the notice names the positions, and the audit log reads a row of several', () => {
  assert.deepEqual(Object.keys(POSITION_WORDS).sort(), Object.keys(STAFF_POSITIONS).sort(), 'every position has its words');
  assert.deepEqual(['admin', 'manager', 'moderator', 'events', 'developer'].map(staffRoleWords), ['Admin', 'Manager', 'Moderator', 'Event Team', 'Developer']);
  assert.equal(memberWords({ role: 'admin', positions: [] }), 'Admin');
  assert.equal(memberWords({ role: 'staff', positions: ['moderator', 'events'] }), 'Moderator, Event Team');
  assert.equal(memberWords({ role: 'staff', positions: ['developer'] }), 'Developer');
  assert.deepEqual(['admin', 'moderator', 'manager,developer', 'events', 'player'].map(roleWords), ['Admin', 'Moderator', 'Manager, Developer', 'Event Team', 'Player']);
});

test("a list row cut to the basic record says not playing, never 'never saved'", () => {
  assert.match(characterLine({ id: 'c', name: 'Abe', level: 3, playing: false, createdAt: 1, account: { id: 'a', name: 'abe' } }).facts, /not playing/);
  assert.match(characterLine({ id: 'c', name: 'Abe', level: 3, playing: false, savedAt: null, account: { id: 'a', name: 'abe' } }).facts, /never saved/);
});
