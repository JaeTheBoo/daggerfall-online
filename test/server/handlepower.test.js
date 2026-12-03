// Where Discord signs players in, alone or beside the password, a handle on a config list grants no power
// (server-account/src/titles.js powerList), and neither does the account's own `staff_mod`: each power comes from a
// Discord role. The admin role holds the developer's powers, reports, building and orders; the Moderator role
// moderates; the Event Team role is Dungeon Master. A title only worn still comes from its list. A new account never takes a listed name from its Discord name, and one
// Discord account tries ten claims an hour.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { isDeveloper, canModerate, holdsTier, developerHandles, moderatorHandles, listedHandles, GRANTED_MODERATOR } from '../../server-account/src/titles.js';
import { isOwner } from '../../server-account/src/staff.js';
import { isReportReader } from '../../server-account/src/reports.js';
import { poiRolesOf } from '../../server-account/src/poi.js';
import { isClaudeOrder } from '../../server-account/src/claudeStaff.js';
import { DISCORD_CLAIM_TRIES } from '../../server-account/src/discordLogin.js';
import { standInDiscord, gameSignIn, staffSignIn, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord, person } = stood;

/** Every list that grants a power naming one handle, and one list whose title is only worn. */
const LISTED = Object.freeze({
  DEVELOPER_HANDLES: 'Mob', OWNER_HANDLES: 'Mob', MODERATOR_HANDLES: 'Mob', SHADOW_FANG_HANDLES: 'Mob', DUNGEON_MASTER_HANDLES: 'Mob',
  REPORT_READER_HANDLES: 'Mob', APPROVER_HANDLES: 'Mob', BUILDER_HANDLES: 'Mob', CLAUDE_ORDER_HANDLES: 'Mob', PRIMARCH_HANDLES: 'Mob',
});
const powersOf = (/** @type {any} */ env, /** @type {any} */ player = { handle: 'Mob' }) => ({
  developer: isDeveloper(player, env), moderator: canModerate(player, env), owner: isOwner(player, env), dungeonMaster: holdsTier('dungeonmaster', player, env),
  shadowFang: holdsTier('shadowfang', player, env), reader: isReportReader(player, env), poi: poiRolesOf(player, env), order: isClaudeOrder(env, player),
  lists: developerHandles(env).size + moderatorHandles(env).size, primarch: holdsTier('primarch', player, env),
});
/** No power at all, where the lists grant none. */
const NO_POWER = Object.freeze({
  developer: false, moderator: false, owner: false, dungeonMaster: false, shadowFang: false, reader: false, poi: { builder: false, approver: false }, order: false, lists: 0, primarch: false,
});
/** The staff positions' Discord roles, as DISCORD_STAFF_ROLES names them. */
const MODERATOR_ROLE = '900000000000000022';
const EVENT_TEAM_ROLE = '900000000000000023';
const MANAGER_ROLE = '900000000000000021';
const WITH_POSITIONS = Object.freeze({
  ...LISTED, ...DISCORD_ONLY, DISCORD_STAFF_ROLES: `manager:${MANAGER_ROLE},moderator:${MODERATOR_ROLE},events:${EVENT_TEAM_ROLE}`,
});

test('where Discord signs players in, alone or beside the password, no handle list grants a power, and a worn title still comes from its list', () => {
  const live = powersOf({ ...LISTED });
  assert.deepEqual(live, {
    developer: true, moderator: true, owner: true, dungeonMaster: true, shadowFang: true, reader: true, poi: { builder: true, approver: true }, order: true, lists: 2, primarch: true,
  }, 'a realm Discord signs nobody in reads its lists as ever');
  const none = {
    developer: false, moderator: false, owner: false, dungeonMaster: false, shadowFang: false, reader: false, poi: { builder: false, approver: false }, order: false, lists: 0, primarch: true,
  };
  assert.deepEqual(powersOf({ ...LISTED, DISCORD_LOGIN: 'only' }), none);
  // beside the password a stranger may register a listed name nobody holds, so a list grants nothing there either
  assert.deepEqual(powersOf({ ...LISTED, DISCORD_LOGIN: 'on' }), none, 'Discord beside the password: no list grants a power');
  const discordAdmin = { handle: 'Mob', discord_admin: 1 };
  assert.equal(isDeveloper(discordAdmin, { ...LISTED, ...DISCORD_ONLY }), true, "Discord's admin role still makes an Admin");
  for (const way of ['only', 'on']) {
    const env = { ...LISTED, ...DISCORD_ONLY, DISCORD_LOGIN: way };
    assert.deepEqual(powersOf(env, { handle: 'Kept', staff_mod: 1 }), NO_POWER, `${way}: nor does a Moderator an Admin made, such as one copied from live`);
  }
});

test('where Discord signs players in, alone or beside the password, each power a handle list granted comes from a Discord role', () => {
  for (const way of ['only', 'on']) {
    const env = { ...WITH_POSITIONS, DISCORD_LOGIN: way };
    assert.deepEqual(powersOf(env, { handle: 'Lead', discord_admin: 1 }), {
      ...NO_POWER, developer: true, moderator: true, reader: true, poi: { builder: true, approver: true }, order: true,
    }, `${way}: the admin role: the developer, moderating, reports, building, approving and orders`);
    assert.deepEqual(powersOf(env, { handle: 'Mo', discord_staff: MODERATOR_ROLE }), { ...NO_POWER, moderator: true }, `${way}: the Moderator role moderates`);
    assert.deepEqual(powersOf(env, { handle: 'Ev', discord_staff: EVENT_TEAM_ROLE }), { ...NO_POWER, dungeonMaster: true }, `${way}: the Event Team role is Dungeon Master`);
    assert.deepEqual(powersOf(env, { handle: 'Ma', discord_staff: MANAGER_ROLE }), NO_POWER, `${way}: the Manager role opens the staff page alone`);
    assert.deepEqual(powersOf(env, { handle: 'Mo', discord_staff: `${MANAGER_ROLE},${MODERATOR_ROLE}` }), { ...NO_POWER, moderator: true }, `${way}: two roles, each its own`);
    assert.deepEqual(powersOf(env, { handle: 'Mo', discord_staff: '' }), NO_POWER, `${way}: a role Discord took away is gone`);
    assert.deepEqual(powersOf(env, { handle: 'Mo', discord_staff: MODERATOR_ROLE, staff_suspended: 1 }), NO_POWER, `${way}: and so is the role of a member cut off`);
    assert.deepEqual(powersOf(env, { handle: '', discord_staff: MODERATOR_ROLE }), NO_POWER, `${way}: a guest holds none`);
    const moved = { ...env, DISCORD_STAFF_ROLES: `events:${MODERATOR_ROLE}` };
    assert.deepEqual(powersOf(moved, { handle: 'Mo', discord_staff: MODERATOR_ROLE }), { ...NO_POWER, dungeonMaster: true }, `${way}: a role is read as the config names it now`);
  }
  assert.deepEqual(powersOf({ ...LISTED }, { handle: 'Mo', discord_staff: MODERATOR_ROLE, discord_admin: 1 }), { ...NO_POWER, lists: 2 }, 'where Discord signs nobody in no stored Discord word is a power, and the lists read as ever');
  const positionsNamed = { ...LISTED, DISCORD_STAFF_ROLES: WITH_POSITIONS.DISCORD_STAFF_ROLES };
  assert.deepEqual(powersOf(positionsNamed, { handle: 'Ev', discord_staff: EVENT_TEAM_ROLE }), { ...NO_POWER, lists: 2 }, 'nor a stored position, its roles named in the config');
});

test("a staff page grant makes one request's copy of an account a moderator, which nothing a player sends can claim", () => {
  const granted = { handle: 'Gr', [GRANTED_MODERATOR]: true };
  assert.equal(canModerate(granted, WITH_POSITIONS), true);
  assert.equal(canModerate({ ...granted }, WITH_POSITIONS), true, 'a copy of the copy keeps it');
  assert.equal(canModerate(JSON.parse(JSON.stringify(granted)), WITH_POSITIONS), false, 'it never survives JSON, so no body or row carries it');
  assert.equal(canModerate({ handle: 'Gr', staff_mod: 1 }, WITH_POSITIONS), false, 'the column it stood beside counts for nothing here');
});

test("the staff site lets in no player on a staff list, and a new account never takes a listed name as its Discord name's", async () => {
  const service = await standService({ ...DISCORD_ONLY, DEVELOPER_HANDLES: 'Listed', OWNER_HANDLES: 'Listed' });
  const discordPerson = person('Listed', [DISCORD_PLAYER_ROLE]);
  const made = await gameSignIn(service, discord, 'Listed');
  assert.ok(made.secret, JSON.stringify(made));
  const handle = service.env.DB._raw.prepare('SELECT handle FROM players WHERE id = ?').get(made.id).handle;
  assert.notEqual(String(handle).toLowerCase(), 'listed', `${discordPerson.name} is not given the listed name`);
  assert.match(String(handle), /^Listed\d{2}$/);
  assert.ok(listedHandles(service.env).has('listed'));

  // the listed name, held: still no Admin without Discord's admin role
  service.env.DB._raw.prepare("UPDATE players SET handle = 'Listed', handle_lc = 'listed' WHERE id = ?").run(made.id);
  const door = await staffSignIn(service, discord, 'Listed');
  assert.deepEqual([door.status, door.body], [401, { error: 'staff-login' }]);
  discord.people.Listed.roles = [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE];
  assert.equal((await staffSignIn(service, discord, 'Listed')).status, 200, "with Discord's admin role, the door opens");
});

test('one Discord account tries ten claims an hour, whichever names it tries', async () => {
  const service = await standService({});
  await service.registered('Kept');
  Object.assign(service.env, DISCORD_ONLY);
  person('claimer', [DISCORD_PLAYER_ROLE]);
  const made = await gameSignIn(service, discord, 'claimer');
  const claim = (/** @type {string} */ handle, /** @type {string} */ password) => service.call('/v1/account/claim', { handle, password }, made.secret);
  for (let n = 0; n < DISCORD_CLAIM_TRIES; n++) {
    assert.deepEqual(Object.values(await claim(`Nobody${n}`, 'a good long one')), [401, { error: 'bad-login' }], `try ${n + 1}`);
  }
  assert.deepEqual(Object.values(await claim('Kept', 'a good long one')), [429, { error: 'rate' }], 'even the right password, past the tries');
});
