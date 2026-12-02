// Where Discord is the only way in, a handle on a config list grants no power (server-account/src/titles.js powerList):
// no staff role, no staff command, no report reading, no building and no orders. A title only worn still comes from its
// list. A new account never takes a listed name from its Discord name, and one Discord account tries ten claims an hour.
import { test, after } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { isDeveloper, canModerate, holdsTier, developerHandles, moderatorHandles, listedHandles } from '../../server-account/src/titles.js';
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
const powersOf = (/** @type {any} */ env) => {
  const mob = { handle: 'Mob' };
  return {
    developer: isDeveloper(mob, env), moderator: canModerate(mob, env), owner: isOwner(mob, env), dungeonMaster: holdsTier('dungeonmaster', mob, env),
    shadowFang: holdsTier('shadowfang', mob, env), reader: isReportReader(mob, env), poi: poiRolesOf(mob, env), order: isClaudeOrder(env, mob),
    lists: developerHandles(env).size + moderatorHandles(env).size, primarch: holdsTier('primarch', mob, env),
  };
};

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
  assert.equal(canModerate({ handle: 'Mob', staff_mod: 1 }, { ...LISTED, ...DISCORD_ONLY }), true, 'and an account an Admin made a Moderator moderates');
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
