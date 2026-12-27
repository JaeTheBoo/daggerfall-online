// The staff page's positions on the real service over a stand-in Discord (test/discordStandIn.mjs): a Discord role the
// config names as a position (DISCORD_STAFF_ROLES) signs in on the staff site's Discord door and opens only the doors
// its grants name (server-account/src/staffAccess.js, src/net/staffGrants.js). Every other door is refused and
// written down. A Moderator and the Event Team read a character's basic record alone. A role taken away in Discord
// ends the position at the next word.
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { seatRealm } from '../realmSeat.mjs';
import { standInDiscord, gameSignIn, staffSignIn, staffCall, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';
import { STAFF_GRANTS, STAFF_POSITIONS, grantsOfPositions, isStaffPosition } from '../../src/net/staffGrants.js';
import { grantsOpening, staffGrantOpens, actAsGranted, answerForGrants, staffPositionsOf } from '../../server-account/src/staffAccess.js';
import { staffRolesOf, discordLoginOf } from '../../server-account/src/discordLogin.js';
import { canModerate, GRANTED_MODERATOR } from '../../server-account/src/titles.js';
import { STAFF_ACT_FRESH_S } from '../../server-account/src/staff.js';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { REALM_DISCORD, realmDiscordVars } from '../../infra/realm/realmConfigs.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord } = stood;

/** The four positions' roles in the stand-in's server. */
const ROLES = Object.freeze({
  manager: '900000000000000021',
  moderator: '900000000000000022',
  events: '900000000000000023',
  developer: '900000000000000024',
});
const STAFF_ROLES = Object.entries(ROLES).map(([position, role]) => `${position}:${role}`).join(',');
const WITH_POSITIONS = Object.freeze({
  ...DISCORD_ONLY,
  DISCORD_LOGIN_ROLES: [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE, ...Object.values(ROLES)].join(','),
  DISCORD_STAFF_ROLES: STAFF_ROLES,
  STAFF_METRICS: 'on',
});

/**
 * The service with positions named, a player in play as a realm character, and one member signed in to the staff
 * site for each code in `members` (`code: [roles]`). `staff(code, path, body)` asks a door as that member.
 */
async function stand(/** @type {Record<string, string[]>} */ members) {
  const service = await standService(WITH_POSITIONS);
  const database = service.env.DB._raw;
  const playerCode = `player-${Object.keys(members).join('-')}`;
  stood.person(playerCode, [DISCORD_PLAYER_ROLE]);
  const player = await gameSignIn(service, discord, playerCode);
  const seated = await seatRealm(service.env, player.secret, 'Abe');
  const sessions = /** @type {Record<string, any>} */ ({});
  const accounts = /** @type {Record<string, any>} */ ({});
  for (const [code, roles] of Object.entries(members)) {
    stood.person(code, [DISCORD_PLAYER_ROLE, ...roles]);
    accounts[code] = await gameSignIn(service, discord, code);
    sessions[code] = await staffSignIn(service, discord, code);
  }
  const staff = (/** @type {string} */ code, /** @type {string} */ path, body = {}) => staffCall(service, path, body, sessions[code].body?.session ?? '');
  const audits = (/** @type {string} */ actorId) => database.prepare('SELECT act, role, detail, outcome FROM staff_audit WHERE actor = ? ORDER BY id').all(actorId);
  return { service, database, player, character: seated.id, sessions, accounts, staff, audits };
}

test("the grants' table: every position names known grants, Manager and Developer hold the same, and a Moderator and the Event Team hold what they were given", () => {
  for (const [key, position] of Object.entries(STAFF_POSITIONS)) {
    assert.ok(isStaffPosition(key));
    for (const grant of position.grants) assert.ok(STAFF_GRANTS.includes(grant), `${key}: ${grant}`);
  }
  assert.deepEqual(grantsOfPositions(['manager']), grantsOfPositions(['developer']));
  for (const tab of ['metrics', 'events', 'characters', 'reports', 'settlements']) assert.ok(grantsOfPositions(['manager']).includes(tab), tab);
  for (const shut of ['create-item', 'audit', 'settings']) assert.ok(!grantsOfPositions(['manager', 'developer', 'moderator', 'events']).includes(shut), shut);
  assert.deepEqual(grantsOfPositions(['moderator']), ['metrics', 'characters', 'world-chat', 'watchlist', 'struck', 'banned', 'staff-notes', 'ban', 'mute', 'freeze', 'sign-out', 'rename']);
  assert.deepEqual(grantsOfPositions(['events']), ['metrics', 'events', 'characters', 'world-chat', 'watchlist', 'struck', 'banned', 'staff-notes', 'sign-out']);
  assert.deepEqual(grantsOfPositions(['events', 'moderator']), grantsOfPositions(['moderator', 'events']), 'two positions hold both their grants');
  assert.ok(grantsOfPositions(['events', 'moderator']).includes('events') && grantsOfPositions(['events', 'moderator']).includes('ban'));
  assert.deepEqual(grantsOfPositions(['owner', 'admin', '']), [], 'a word that is no position grants nothing');
});

test('every door the table names is a staff door, opened by a grant there is, and a door it does not name is shut', () => {
  for (const path of STAFF_ROUTES) for (const grant of grantsOpening(path, {})) assert.ok(STAFF_GRANTS.includes(grant), `${path}: ${grant}`);
  const named = [...STAFF_ROUTES].filter((path) => grantsOpening(path, {}).length);
  assert.ok(named.length > 40);
  for (const path of ['/v1/staff/team', '/v1/staff/invite', '/v1/staff/cut', '/v1/staff/keys', '/v1/staff/key/forget', '/v1/staff/mods', '/v1/staff/mod/remove',
    '/v1/staff/order-key/list', '/v1/staff/hide', '/v1/staff/follow', '/v1/staff/rollback', '/v1/staff/players', '/v1/staff/a-door-added-later']) {
    assert.deepEqual(grantsOpening(path, {}), [], path);
  }
  assert.deepEqual(grantsOpening('/v1/staff/mute', { minutes: 30 }), ['mute']);
  assert.deepEqual(grantsOpening('/v1/staff/mute', { minutes: 0 }), ['unmute'], 'a Mute of 0 lifts one');
  assert.ok(staffGrantOpens(['create-item'], '/v1/staff/characters', {}), "Create Item finds its character in the list");
  assert.equal(staffGrantOpens(grantsOfPositions(['moderator']), '/v1/staff/unban', {}), false);
});

test("a Moderator acts as one on the reports' doors and as an Admin on the rest; Reports makes an Admin of the reports' doors too", () => {
  const moderator = { player: { id: 'p', handle: 'Mo', staff_mod: 0, discord_admin: 0 }, role: 'staff', grants: grantsOfPositions(['moderator']) };
  actAsGranted(moderator, '/v1/staff/mute');
  assert.deepEqual([moderator.role, moderator.player.staff_mod, moderator.player[GRANTED_MODERATOR], moderator.player.discord_admin], ['moderator', 1, true, 0]);
  assert.equal(canModerate(moderator.player, WITH_POSITIONS), true, 'a moderator for this request, where staff_mod alone is none');
  const renamer = { player: { id: 'p', handle: 'Mo' }, role: 'staff', grants: grantsOfPositions(['moderator']) };
  actAsGranted(renamer, '/v1/staff/player/rename');
  assert.deepEqual([renamer.role, renamer.player.discord_admin], ['admin', 1]);
  const manager = { player: { id: 'p', handle: 'Ma' }, role: 'staff', grants: grantsOfPositions(['manager']) };
  actAsGranted(manager, '/v1/staff/ban');
  assert.equal(manager.role, 'admin');
});

test("a character's record cut to the basic facts without full-record, and the standing only the member's acts ask about", () => {
  const full = {
    character: { id: 'c', name: 'Abe', level: 7, claimedLevel: 7, trustedLevel: 6, playing: true, createdAt: 5, className: 'Bard', race: 'Breton', savedAt: 9, wealth: 100, seq: 3 },
    account: { id: 'a', name: 'abe', handle: 'abe', lastOnline: 8, online: true, registeredAt: 1 },
    location: { pixel: { x: 1, y: 2 }, key: 'k', indoors: false, dungeon: false },
    gold: { purse: 10, banks: 20 }, renown: { xp: 1, level: 1 }, silver: { balance: 4, of: 'account' },
    standing: { strikes: 2, mutedUntil: 11, bannedUntil: 0, banForever: false, banReason: null, frozenUntil: 0 }, saved: true,
  };
  assert.equal(answerForGrants([...STAFF_GRANTS], '/v1/staff/character', full), full, 'full-record keeps every fact');
  assert.deepEqual(answerForGrants(grantsOfPositions(['events']), '/v1/staff/character', full), {
    character: { id: 'c', name: 'Abe', level: 7, playing: true, createdAt: 5, claimedLevel: 7, trustedLevel: 6 },
    account: { id: 'a', name: 'abe', online: true, lastOnline: 8 },
    location: full.location,
    standing: {},
    limited: true,
  });
  assert.deepEqual(answerForGrants(grantsOfPositions(['moderator']), '/v1/staff/character', full).standing, { bannedUntil: 0, banForever: false, mutedUntil: 11, frozenUntil: 0 });
  const { claimedLevel, trustedLevel, ...listed } = full.character;
  const list = { characters: [{ ...listed, account: { id: 'a', name: 'abe' }, seatedAt: 4 }], next: null };
  assert.deepEqual(answerForGrants(grantsOfPositions(['moderator']), '/v1/staff/characters', list).characters, [{ id: 'c', name: 'Abe', level: 7, playing: true, createdAt: 5, account: { id: 'a', name: 'abe' } }]);
  assert.deepEqual(answerForGrants([], '/v1/staff/character', { error: 'no-realm-character' }), { error: 'no-realm-character' });
});

test('DISCORD_STAFF_ROLES read: a known position and a Discord id each, anything else left out; positions count only where Discord signs players in', () => {
  assert.deepEqual([...staffRolesOf({ DISCORD_STAFF_ROLES: STAFF_ROLES }).entries()], Object.entries(ROLES).map(([position, role]) => [role, position]));
  assert.deepEqual([...staffRolesOf({ DISCORD_STAFF_ROLES: 'owner:900000000000000021, manager:12, :900000000000000022,events' }).entries()], []);
  assert.deepEqual(discordLoginOf(WITH_POSITIONS)?.staffRoles, Object.values(ROLES));
  const held = { handle: 'Mo', discord_staff: `${ROLES.moderator},${ROLES.events},900000000000000099` };
  assert.deepEqual(staffPositionsOf(held, WITH_POSITIONS), ['moderator', 'events']);
  assert.deepEqual(staffPositionsOf(held, { ...WITH_POSITIONS, DISCORD_LOGIN: 'on' }), ['moderator', 'events'], 'beside the password, the word is asked again too');
  assert.deepEqual(staffPositionsOf(held, { ...WITH_POSITIONS, DISCORD_LOGIN: undefined }), [], 'a stored word is never read again where Discord signs nobody in');
  assert.deepEqual(staffPositionsOf({ ...held, staff_suspended: 1 }, WITH_POSITIONS), [], 'a member cut off holds none');
  assert.deepEqual(staffPositionsOf({ ...held, handle: null }, WITH_POSITIONS), []);
});

test("the beta's config names the four positions' roles, each among the roles that get in", () => {
  assert.deepEqual({ ...REALM_DISCORD.staff }, {
    manager: '1571995731068190811',
    moderator: '1351551224893276281',
    events: '1568469240808349856',
    developer: '1566699142665732226',
  });
  for (const role of Object.values(REALM_DISCORD.staff)) assert.ok(REALM_DISCORD.betaEntryRoles.includes(role), `${role} gets in`);
  const line = realmDiscordVars().find((written) => written.startsWith('DISCORD_STAFF_ROLES'));
  const value = /^DISCORD_STAFF_ROLES = "(.*)"$/.exec(line ?? '')?.[1];
  assert.deepEqual([...staffRolesOf({ DISCORD_STAFF_ROLES: value }).values()].sort(), ['developer', 'events', 'manager', 'moderator']);
  assert.equal(realmDiscordVars({ clientId: '900000000000000002', guild: '900000000000000001', betaEntryRoles: [DISCORD_PLAYER_ROLE] }).some((written) => written.startsWith('DISCORD_STAFF_ROLES')), false);
});

test("a Moderator signs in on the staff site and opens only a Moderator's doors; every other is refused and written down", async () => {
  const t = await stand({ mona: [ROLES.moderator] });
  const signedIn = t.sessions.mona;
  assert.equal(signedIn.status, 200, JSON.stringify(signedIn.body));
  assert.deepEqual([signedIn.body.role, signedIn.body.positions, signedIn.body.grants], ['staff', ['moderator'], grantsOfPositions(['moderator'])]);
  assert.deepEqual((await t.staff('mona', '/v1/staff/me')).body.grants, grantsOfPositions(['moderator']));
  for (const [path, body] of [['/v1/staff/watch', {}], ['/v1/staff/struck', {}], ['/v1/staff/banned', {}], ['/v1/staff/characters', {}], ['/v1/staff/notes', { target: t.player.id }]]) {
    const answer = await t.staff('mona', path, body);
    assert.equal(answer.status, 200, `${path}: ${JSON.stringify(answer.body)}`);
  }
  // World chat is read from the relay, and this stand has none: the door let the read through to ask it
  assert.deepEqual(Object.values(await t.staff('mona', '/v1/staff/chat/world', {})), [503, { error: 'chat-relay' }]);
  assert.equal((await t.service.fetch('https://accounts.invalid/v1/metrics/now', { headers: { 'x-staff-session': signedIn.body.session } })).status, 200, 'Metrics');
  const shut = ['/v1/staff/audit', '/v1/staff/config', '/v1/staff/events', '/v1/staff/cases', '/v1/staff/settlement/find', '/v1/staff/item/catalogue', '/v1/staff/character/items',
    '/v1/staff/character/trends', '/v1/staff/notes/add', '/v1/staff/chat/red', '/v1/staff/talk', '/v1/staff/unban', '/v1/staff/unfreeze', '/v1/staff/message', '/v1/staff/trade-hold', '/v1/staff/trade-holds',
    '/v1/staff/character/gold', '/v1/staff/marks/remove', '/v1/staff/keys', '/v1/staff/team'];
  for (const path of shut) {
    assert.deepEqual(Object.values(await t.staff('mona', path, { id: t.character, target: t.player.id, text: 'x' })), [403, { error: 'staff-grant' }], path);
  }
  assert.deepEqual(Object.values(await t.staff('mona', '/v1/staff/mute', { target: t.player.id, minutes: 0, click: 'lift-click-01' })), [403, { error: 'staff-grant' }], 'lifting a mute is no Moderator act here');
  const refusedRows = t.audits(t.accounts.mona.id).filter((row) => row.act === 'refused');
  assert.equal(refusedRows.length, shut.length + 1);
  assert.ok(refusedRows.every((row) => row.role === 'moderator' && row.outcome === 'denied'), 'each refusal written down under the position');
});

test("a Moderator reads a character's basic record and mutes, bans, freezes, renames and signs out as the grants say", async () => {
  const t = await stand({ mona: [ROLES.moderator] });
  const record = await t.staff('mona', '/v1/staff/character', { id: t.character });
  assert.equal(record.status, 200, JSON.stringify(record.body));
  assert.equal(record.body.limited, true);
  assert.deepEqual(Object.keys(record.body).sort(), ['account', 'character', 'limited', 'location', 'standing']);
  assert.equal(record.body.gold, undefined);
  assert.equal(record.body.character.className, undefined);
  const muted = await t.staff('mona', '/v1/staff/mute', { target: t.player.id, minutes: 30, click: 'mute-click-001' });
  assert.equal(muted.status, 200, JSON.stringify(muted.body));
  const mutedRow = t.audits(t.accounts.mona.id).find((row) => row.act === 'mute');
  assert.deepEqual([mutedRow?.role, mutedRow?.outcome], ['moderator', 'ok'], 'the act written under the position');
  assert.equal(t.database.prepare('SELECT muted_until > 0 AS muted FROM players WHERE id = ?').get(t.player.id).muted, 1);
  const frozen = await t.staff('mona', '/v1/staff/freeze', { target: t.player.id, minutes: 5, reason: 'Looking into a report.' });
  assert.equal(frozen.status, 200, JSON.stringify(frozen.body));
  const signedOut = await t.staff('mona', '/v1/staff/player/signout', { target: t.player.id });
  assert.equal(signedOut.status, 200, JSON.stringify(signedOut.body));
  const banned = await t.staff('mona', '/v1/staff/ban', { target: t.player.id, days: 1, click: 'ban-click-0001' });
  assert.equal(banned.status, 200, JSON.stringify(banned.body));
  assert.equal(t.database.prepare('SELECT ban_admin FROM players WHERE id = ?').get(t.player.id).ban_admin, 0, "a Moderator's ban, not an Admin's");
});

test('the Event Team opens Events, reads the basic record and signs a player out; Ban and Mute are shut', async () => {
  const t = await stand({ eve: [ROLES.events] });
  assert.deepEqual(t.sessions.eve.body.positions, ['events']);
  assert.equal((await t.staff('eve', '/v1/staff/events', {})).status, 200);
  const record = await t.staff('eve', '/v1/staff/character', { id: t.character });
  assert.deepEqual([record.status, record.body.standing], [200, {}]);
  assert.equal((await t.staff('eve', '/v1/staff/player/signout', { target: t.player.id })).status, 200);
  for (const path of ['/v1/staff/ban', '/v1/staff/mute', '/v1/staff/freeze', '/v1/staff/player/rename', '/v1/staff/cases']) {
    assert.deepEqual(Object.values(await t.staff('eve', path, { target: t.player.id, minutes: 5, days: 1, click: 'event-click-01' })), [403, { error: 'staff-grant' }], path);
  }
});

test('a Manager and a Developer read the whole Characters tab, Reports and Settlements, and are shut out of Transfer, Create Item, the audit log and Settings', async () => {
  const t = await stand({ max: [ROLES.manager], dev: [ROLES.developer] });
  for (const code of ['max', 'dev']) {
    const record = await t.staff(code, '/v1/staff/character', { id: t.character });
    assert.equal(record.status, 200, JSON.stringify(record.body));
    assert.ok(record.body.gold !== undefined && record.body.renown && record.body.standing.strikes !== undefined, `${code} reads every fact`);
    for (const path of ['/v1/staff/character/items', '/v1/staff/character/trends', '/v1/staff/trade-holds', '/v1/staff/cases', '/v1/staff/settlement/find', '/v1/staff/events', '/v1/staff/notes']) {
      const answer = await t.staff(code, path, { id: t.character, target: t.player.id, q: 'a' });
      assert.equal(answer.status, 200, `${code} ${path}: ${JSON.stringify(answer.body)}`);
    }
    for (const path of ['/v1/staff/character/transfer', '/v1/staff/item/catalogue', '/v1/staff/audit', '/v1/staff/config']) {
      assert.deepEqual(Object.values(await t.staff(code, path, {})), [403, { error: 'staff-grant' }], `${code} ${path}`);
    }
  }
  assert.equal((await t.staff('max', '/v1/staff/notes/add', { target: t.player.id, text: 'Watch their trades.' })).status, 200);
  assert.equal((await t.staff('dev', '/v1/staff/mute', { target: t.player.id, minutes: 0, click: 'lift-click-002' })).status !== 403, true, 'a Developer may lift a mute');
});

test('an Admin keeps every door; a role that holds no position, or none at all, opens no staff session', async () => {
  const t = await stand({ ada: [DISCORD_ADMIN_ROLE], pat: [] });
  assert.deepEqual([t.sessions.ada.body.role, t.sessions.ada.body.grants], ['admin', [...STAFF_GRANTS]]);
  assert.equal((await t.staff('ada', '/v1/staff/audit', {})).status, 200);
  assert.deepEqual(Object.values(t.sessions.pat).slice(0, 2), [401, { error: 'staff-login' }]);
});

test('a position taken away in Discord ends at the next word: the act that learned it is refused and the stored word is cleared', async () => {
  const t = await stand({ mona: [ROLES.moderator] });
  const account = t.accounts.mona.id;
  assert.equal(t.database.prepare('SELECT discord_staff FROM players WHERE id = ?').get(account).discord_staff, ROLES.moderator);
  discord.people.mona.roles = [DISCORD_PLAYER_ROLE];
  t.database.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(STAFF_ACT_FRESH_S + 1, account);
  assert.deepEqual(Object.values(await t.staff('mona', '/v1/staff/player/signout', { target: t.player.id })), [401, { error: 'staff-session' }]);
  assert.equal(t.database.prepare('SELECT discord_staff FROM players WHERE id = ?').get(account).discord_staff, '');
  assert.equal((await t.staff('mona', '/v1/staff/me')).status, 401, 'the session is gone with it');
});

test('a member Discord no longer lets in at all loses the position with the token: the stored word is taken back', async () => {
  const t = await stand({ eve: [ROLES.events] });
  const account = t.accounts.eve.id;
  discord.people.eve.roles = [];
  t.database.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(STAFF_ACT_FRESH_S + 1, account);
  assert.deepEqual(Object.values(await t.staff('eve', '/v1/staff/player/signout', { target: t.player.id })), [403, { error: 'discord-again' }]);
  const stored = t.database.prepare('SELECT discord_admin, discord_staff FROM players WHERE id = ?').get(account);
  assert.deepEqual([stored.discord_admin, stored.discord_staff], [0, '']);
});
