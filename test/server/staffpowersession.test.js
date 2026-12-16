// @ts-check
// A Discord role's staff power in the game acts only in a game session a Discord sign-in opened, or a device such a
// session admitted (server-account/src/sessionPowers.js, `sessions.via_discord`). Beside the password, a staff
// account's password, recovery code or the sessions they open play as any player: no staff glyph in the token, and
// the game's moderation and toybox doors refuse them. The stored word on the roles is kept, and the staff page asks
// Discord itself.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { actingAccount, openedByDiscord } from '../../server-account/src/sessionPowers.js';
import { standInDiscord, gameSignIn, linkDiscord, staffSignIn, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord, person } = stood;

/** The Discord role the staff position Moderator holds. */
const MODERATOR_ROLE = '900000000000000022';
/** Live's config: Discord beside the password, with the Moderator position named. */
const BESIDE = Object.freeze({ ...DISCORD_ONLY, DISCORD_LOGIN: 'on', DISCORD_STAFF_ROLES: `moderator:${MODERATOR_ROLE}` });
const PASSWORD = 'a good long one';
/** A mute's length, in minutes, for the moderation door. */
const MUTE_MINUTES = 5;

/**
 * A staff member's account as live holds one: registered with a password, then linked to the Discord account `code`
 * holding `roles`. Answers its id, its recovery code and the session the registering opened.
 * @param {any} service @param {string} handle @param {string} code @param {string[]} roles
 */
async function staffAccount(service, handle, code, roles) {
  const guest = (await service.call('/v1/auth/guest', { ...ACCEPTED })).body;
  const registered = await service.call('/v1/auth/register', { handle, password: PASSWORD, ...ACCEPTED }, guest.secret);
  assert.equal(registered.status, 200, `${handle} registers`);
  person(code, roles);
  const linked = await linkDiscord(service, discord, guest.secret, code);
  assert.equal(linked.status, 200, `${handle} links Discord: ${JSON.stringify(linked.body)}`);
  return { id: guest.id, secret: guest.secret, recoveryCode: registered.body.recoveryCode };
}

/** What a game session may do as staff: the token's staff glyph, a mute, and the toybox's grant. */
async function staffReach(/** @type {any} */ service, /** @type {string} */ secret, /** @type {string} */ targetId) {
  const token = await service.call('/v1/auth/token', {}, secret);
  assert.equal(token.status, 200, JSON.stringify(token.body));
  const mute = await service.call('/v1/mod/mute', { target: targetId, minutes: MUTE_MINUTES }, secret);
  const grant = await service.call('/v1/dev/item/grant', {}, secret);
  return {
    developerGlyph: token.body.glyphs.includes('dev'),
    moderates: mute.body?.error !== 'not-moderator',
    grants: grant.body?.error !== 'not-developer',
  };
}

const NO_STAFF_POWER = Object.freeze({ developerGlyph: false, moderates: false, grants: false });
const ADMIN_POWER = Object.freeze({ developerGlyph: true, moderates: true, grants: true });
const rowOf = (/** @type {any} */ service, /** @type {string} */ id) => service.env.DB._raw.prepare('SELECT * FROM players WHERE id = ?').get(id);

test('a session no Discord sign-in opened acts as any player, and leaves the account as it was', () => {
  const admin = Object.freeze({ id: 'a', handle: 'Lead', discord_admin: 1, discord_staff: MODERATOR_ROLE, discord_tester: 1 });
  assert.equal(actingAccount(admin, { via_discord: 1 }), admin, 'a Discord session acts as the account itself');
  for (const session of [{ via_discord: 0 }, { id: 'from a pass' }, null]) {
    assert.deepEqual(actingAccount(admin, session), { ...admin, discord_admin: 0, discord_staff: '' }, `${JSON.stringify(session)}: no admin or staff word, the tester title kept`);
  }
  assert.deepEqual([openedByDiscord({ via_discord: 1 }), openedByDiscord({ via_discord: '1' }), openedByDiscord(undefined)], [true, false, false]);
});

test("beside the password, an Admin's password session holds no staff power, and their Discord session holds every one", async () => {
  const service = await standService(BESIDE);
  const troll = await service.registered('Troll');
  const lead = await staffAccount(service, 'Lead', 'lead_dc', [DISCORD_ADMIN_ROLE]);
  assert.equal(rowOf(service, lead.id).discord_admin, 1, "Discord's word is on the account");

  assert.deepEqual(await staffReach(service, lead.secret, troll.id), NO_STAFF_POWER, 'the session the password account began with');
  const signedIn = await service.call('/v1/auth/login', { handle: 'Lead', password: PASSWORD });
  assert.equal(signedIn.body.id, lead.id);
  assert.deepEqual(await staffReach(service, signedIn.body.secret, troll.id), NO_STAFF_POWER, 'a password sign-in');
  assert.equal(rowOf(service, lead.id).discord_admin, 1, 'the stored word stays, for the staff page and Discord sessions');

  const viaDiscord = await gameSignIn(service, discord, 'lead_dc');
  assert.equal(viaDiscord.id, lead.id, 'Sign in with Discord opens the same account');
  assert.deepEqual(await staffReach(service, viaDiscord.secret, troll.id), ADMIN_POWER, 'a Discord sign-in');
  assert.equal((await staffSignIn(service, discord, 'lead_dc')).body?.role, 'admin', 'the staff page signs in through Discord as before');
});

test('a recovery code opens no staff power, and a device takes the way in of the session that admitted it', async () => {
  const service = await standService(BESIDE);
  const troll = await service.registered('Troll');
  const lead = await staffAccount(service, 'Keeper', 'keeper_dc', [DISCORD_ADMIN_ROLE]);
  const viaDiscord = await gameSignIn(service, discord, 'keeper_dc');
  const admitted = async (/** @type {string} */ secret) => (await service.call('/v1/auth/session', { label: 'a second device' }, secret)).body.secret;
  assert.deepEqual(await staffReach(service, await admitted(viaDiscord.secret), troll.id), ADMIN_POWER, 'admitted by a Discord session');
  assert.deepEqual(await staffReach(service, await admitted(lead.secret), troll.id), NO_STAFF_POWER, 'admitted by a password session');

  const recovered = await service.call('/v1/auth/recover', { handle: 'Keeper', code: lead.recoveryCode, password: 'a new long password' });
  assert.equal(recovered.status, 200, JSON.stringify(recovered.body));
  assert.deepEqual(await staffReach(service, recovered.body.secret, troll.id), NO_STAFF_POWER, 'a recovery code');
});

test("the Moderator role moderates in the game only in a Discord session", async () => {
  const service = await standService(BESIDE);
  const troll = await service.registered('Troll');
  const moderator = await staffAccount(service, 'Warden', 'warden_dc', [MODERATOR_ROLE]);
  assert.equal(rowOf(service, moderator.id).discord_staff, MODERATOR_ROLE);
  assert.equal((await staffReach(service, moderator.secret, troll.id)).moderates, false, 'its password session');
  assert.equal((await staffReach(service, (await gameSignIn(service, discord, 'warden_dc')).secret, troll.id)).moderates, true, 'its Discord session');
});

test('where Discord is the only way in, a claim opens a Discord session only for a Discord session', async () => {
  const service = await standService();
  const troll = await service.registered('Troll');
  await service.registered('Livehand');
  await service.registered('Otherhand');
  Object.assign(service.env, DISCORD_ONLY);
  const claim = (/** @type {string} */ handle, /** @type {string} */ secret) => service.call('/v1/account/claim', { handle, password: PASSWORD }, secret);

  person('claimer', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const claimed = await claim('Livehand', (await gameSignIn(service, discord, 'claimer')).secret);
  assert.equal(claimed.status, 200, JSON.stringify(claimed.body));
  assert.deepEqual(await staffReach(service, claimed.body.secret, troll.id), ADMIN_POWER, "the claim's session is a Discord one");

  person('stale', [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const stale = await gameSignIn(service, discord, 'stale');
  service.env.DB._raw.prepare('UPDATE sessions SET via_discord = 0 WHERE player_id = ?').run(stale.id);
  const fromStale = await claim('Otherhand', stale.secret);
  assert.equal(fromStale.status, 200, JSON.stringify(fromStale.body));
  assert.deepEqual(await staffReach(service, fromStale.body.secret, troll.id), NO_STAFF_POWER, 'a claim from a session that stood before the column');
});
