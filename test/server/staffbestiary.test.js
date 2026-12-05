// The staff page's Bestiary door (server-account/src/staffBestiary.js) on the real service over a stand-in Discord: an
// Admin reads the build's numbers, and a position whose grants do not name `bestiary` is refused, as every door its
// table leaves out (server-account/src/staffAccess.js, src/net/staffGrants.js).
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { standInDiscord, gameSignIn, staffSignIn, staffCall, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';
import { STAFF_GRANTS, STAFF_POSITIONS } from '../../src/net/staffGrants.js';
import { STAFF_ROUTES } from '../../server-account/src/service.js';
import { STAFF_READ_ROUTES } from '../../server-account/src/staff.js';
import { BESTIARY_ROUTES } from '../../server-account/src/staffBestiary.js';

const stood = standInDiscord();
after(() => stood.restore());
const MANAGER_ROLE = '900000000000000031';
const WITH_MANAGER = Object.freeze({
  ...DISCORD_ONLY,
  DISCORD_LOGIN_ROLES: [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE, MANAGER_ROLE].join(','),
  DISCORD_STAFF_ROLES: `manager:${MANAGER_ROLE}`,
});

test('the Bestiary is a grant of its own, a read, and no position holds it yet', () => {
  assert.ok(STAFF_GRANTS.includes('bestiary'));
  for (const [position, { grants }] of Object.entries(STAFF_POSITIONS)) assert.ok(!grants.includes('bestiary'), position);
  for (const path of BESTIARY_ROUTES) {
    assert.ok(STAFF_ROUTES.has(path), path);
    assert.ok(STAFF_READ_ROUTES.has(path), `${path} only reads`);
  }
});

test("an Admin reads the build's numbers; a Manager, whose grants do not name the Bestiary, is refused", async () => {
  const service = await standService(WITH_MANAGER);
  const sessions = {};
  for (const [code, roles] of Object.entries({ ada: [DISCORD_ADMIN_ROLE], mia: [MANAGER_ROLE] })) {
    stood.person(code, [DISCORD_PLAYER_ROLE, ...roles]);
    await gameSignIn(service, stood.discord, code);
    sessions[code] = (await staffSignIn(service, stood.discord, code)).body?.session ?? '';
  }
  const admin = await staffCall(service, '/v1/staff/bestiary', {}, sessions.ada);
  assert.equal(admin.status, 200, JSON.stringify(admin.body).slice(0, 200));
  assert.equal(admin.body.version, 1);
  assert.ok(admin.body.monsters.length > 100 && admin.body.stats.length === admin.body.monsters.length);
  assert.ok(admin.body.rules.metalDrops && admin.body.rules.renownStages.length === 5);
  assert.deepEqual(Object.values(await staffCall(service, '/v1/staff/bestiary', {}, sessions.mia)), [403, { error: 'staff-grant' }]);
});
