// A staff member's Discord role read again within STAFF_DISCORD_FRESH_S (server-account/src/discordLogin.js, staff.js
// staffDiscordRefusal), on the real service over a stand-in Discord (test/discordStandIn.mjs): a staff session whose
// word is older asks Discord with the kept refresh token, a role still held plays on, and a role taken away is refused
// on that same request. The staff site's sign-in reads Discord anew, and signing out everywhere ends the staff sessions.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { STAFF_DISCORD_FRESH_S } from '../../server-account/src/discordLogin.js';
import { standInDiscord, gameSignIn, staffSignIn, staffCall, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord } = stood;

/** One Discord account signed in to the game, and the service with its staff site's doors. */
async function stand(/** @type {string} */ code, /** @type {string[]} */ roles) {
  const S = await standService(DISCORD_ONLY);
  const person = stood.person(code, roles);
  const signedIn = await gameSignIn(S, discord, code);
  const database = S.env.DB._raw;
  /** Discord's word on this account, made older than a staff door holds it. */
  const age = () => database.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(STAFF_DISCORD_FRESH_S + 60, signedIn.id);
  const staffRows = () => database.prepare('SELECT COUNT(*) AS n FROM staff_sessions WHERE player_id = ?').get(signedIn.id).n;
  return { S, person, signedIn, staff: (/** @type {string} */ path, /** @type {string} */ session) => staffCall(S, path, {}, session), age, staffRows, door: () => staffSignIn(S, discord, code) };
}

test('a staff session asks Discord again past STAFF_DISCORD_FRESH_S: a role still held plays on, one taken away is refused on that request', async () => {
  const t = await stand('ada', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const opened = await t.door();
  assert.equal(opened.status, 200, JSON.stringify(opened.body));
  const session = opened.body.session;
  const before = discord.refreshes;
  assert.equal((await t.staff('/v1/staff/me', session)).status, 200);
  assert.equal(discord.refreshes, before, 'a fresh word asks Discord nothing');
  t.age();
  assert.equal((await t.staff('/v1/staff/me', session)).status, 200, 'the role still held');
  assert.equal(discord.refreshes, before + 1, 'Discord asked again with the kept token');
  t.person.roles = [DISCORD_PLAYER_ROLE];
  t.age();
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', session)), [401, { error: 'staff-session' }], 'refused on the request that learned it');
  assert.equal(t.S.env.DB._raw.prepare('SELECT discord_admin FROM players WHERE id = ?').get(t.signedIn.id).discord_admin, 0);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', session)), [401, { error: 'staff-session' }], 'and every one after');
});

test("the staff site's sign-in reads Discord's word anew, where the game's own word of the day still stands", async () => {
  const t = await stand('bea', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  t.person.roles = [DISCORD_PLAYER_ROLE];
  const refused = await t.door();
  assert.equal(refused.body.error, 'staff-login', 'an Aedra no more');
  assert.equal(t.staffRows(), 0, 'no staff session opened');
  assert.equal((await t.S.call('/v1/auth/token', {}, t.signedIn.secret)).status, 200, 'the game itself plays on');
});

test('signing out everywhere ends the staff sessions the account holds too', async () => {
  const t = await stand('cal', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const { session } = (await t.door()).body;
  assert.equal(t.staffRows(), 1);
  const out = await t.S.call('/v1/auth/logout', { all: true }, t.signedIn.secret);
  assert.equal(out.status, 200, JSON.stringify(out.body));
  assert.equal(t.staffRows(), 0);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/me', session)), [401, { error: 'staff-session' }]);
});
