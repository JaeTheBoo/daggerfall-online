// The staff page's moderation doors on the real service over a stand-in Discord (test/discordStandIn.mjs): every act
// asks Discord for the role as it runs while a read keeps the fifteen minutes (staff.js staffActs), the audit log is
// an Admin's, no door adds a Moderator, a town's board is named by a player's game (boardPlaces.js), and the
// Settlements doors read a town's notes, its removed notes and its market (staffSettlement.js).
import test, { after } from 'node:test';
import assert from 'node:assert/strict';

import { standService } from '../accountDb.mjs';
import { staffActs, STAFF_READ_ROUTES, STAFF_ACT_FRESH_S, STAFF_RENEW_AT_S, STAFF_RENEW_PATH } from '../../server-account/src/staff.js';
import { STAFF_DISCORD_FRESH_S } from '../../server-account/src/discordLogin.js';
import { STAFF_RENEW_PATH as PAGE_RENEW_PATH } from '../../staff/app/staffDoor.js';
import { REMOVED_NOTE_KEEP_S, BOARD_PLACE_NAME_MAX, boardPlaceName } from '../../server-account/src/boardPlaces.js';
import { SETTLEMENT_ROUTES } from '../../server-account/src/staffSettlement.js';
import { LAND_LAW } from '../../src/world/tamriel/landLaw.js';
import { standInDiscord, gameSignIn, staffSignIn, staffCall, DISCORD_ONLY, DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE } from '../discordStandIn.mjs';

const stood = standInDiscord();
after(() => stood.restore());
const { discord } = stood;

const nowSeconds = () => Math.floor(Date.now() / 1000);

/** The service with the board open, an Admin signed in to the staff site, and a player signed in to the game. */
async function stand(/** @type {string} */ adminCode, /** @type {string} */ playerCode) {
  const service = await standService({ ...DISCORD_ONLY, BOARD_OPEN: 'on' });
  const admin = stood.person(adminCode, [DISCORD_PLAYER_ROLE, DISCORD_ADMIN_ROLE]);
  const adminAccount = await gameSignIn(service, discord, adminCode);
  stood.person(playerCode, [DISCORD_PLAYER_ROLE]);
  const player = await gameSignIn(service, discord, playerCode);
  const opened = await staffSignIn(service, discord, adminCode);
  assert.equal(opened.status, 200, JSON.stringify(opened.body));
  const database = service.env.DB._raw;
  /** The Admin's word from Discord made `seconds` older. */
  const older = (/** @type {number} */ seconds) => database.prepare('UPDATE discord_signins SET checked_at = checked_at - ? WHERE player = ?').run(seconds, adminAccount.id);
  const staff = (/** @type {string} */ path, body = {}) => staffCall(service, path, body, opened.body.session);
  return { service, admin, adminAccount, player, database, older, staff };
}

test('which staff requests act: every door no read list names, a preview only once confirmed, never signing out', () => {
  assert.equal(staffActs('/v1/staff/watch', {}), false);
  assert.equal(staffActs('/v1/staff/settlement', { map: 1 }), false);
  assert.equal(staffActs('/v1/staff/notes/add', { text: 'x' }), true);
  assert.equal(staffActs('/v1/staff/chat-send', {}), true);
  assert.equal(staffActs('/v1/staff/item/give', { template: 1 }), false, 'a preview shows the act and does nothing');
  assert.equal(staffActs('/v1/staff/item/give', { template: 1, confirm: true }), true);
  assert.equal(staffActs('/v1/staff/a-door-nobody-listed', {}), true, 'a new door is checked until it is listed as a read');
  assert.equal(staffActs('/v1/staff/logout', {}), false);
  for (const path of SETTLEMENT_ROUTES) assert.ok(STAFF_READ_ROUTES.has(path), `${path} only reads`);
});

test('an act asks Discord for the role once its word is a minute old, a read keeps the fifteen minutes, and a role taken away refuses the act', async () => {
  const t = await stand('ada', 'abe');
  const note = (text) => t.staff('/v1/staff/notes/add', { target: t.player.id, text });
  t.older(5);
  const before = discord.refreshes;
  assert.equal((await t.staff('/v1/staff/watch')).status, 200);
  assert.equal(discord.refreshes, before, 'a read inside the fifteen minutes asks Discord nothing');
  assert.equal((await note('Warned about trade spam.')).status, 200);
  assert.equal(discord.refreshes, before, 'an act inside the minute asks Discord nothing: a run of acts asks it once');
  t.older(STAFF_ACT_FRESH_S + 1);
  const noted = await note('Seen again.');
  assert.equal(noted.status, 200, JSON.stringify(noted.body));
  assert.equal(discord.refreshes, before + 1, 'past the minute the act asked Discord with the kept token');
  t.admin.roles = [DISCORD_PLAYER_ROLE];
  t.older(STAFF_ACT_FRESH_S + 1);
  assert.deepEqual(Object.values(await note('Again.')), [401, { error: 'staff-session' }]);
  assert.equal(t.database.prepare("SELECT COUNT(*) AS n FROM staff_notes WHERE target = ?").get(t.player.id).n, 2, 'the refused act wrote nothing');
});

test("the open page renews Discord's word before the fifteen minutes run out, so no sign-in is asked; a busy Discord is a wait", async () => {
  assert.equal(PAGE_RENEW_PATH, STAFF_RENEW_PATH);
  assert.ok(STAFF_RENEW_AT_S < STAFF_DISCORD_FRESH_S && STAFF_READ_ROUTES.has(STAFF_RENEW_PATH));
  const t = await stand('ivy', 'ike');
  const before = discord.refreshes;
  assert.deepEqual(Object.values(await t.staff(STAFF_RENEW_PATH, { poll: true })), [200, { ok: true }]);
  assert.equal(discord.refreshes, before, 'a word younger than ten minutes is left as it is');
  t.older(STAFF_RENEW_AT_S + 1);
  assert.equal((await t.staff(STAFF_RENEW_PATH, { poll: true })).status, 200);
  assert.equal(discord.refreshes, before + 1, 'past ten minutes the kept token renews it');
  // a whole hour of the page open: the word never reaches fifteen minutes, and every read stands
  for (let tick = 0; tick < 12; tick++) {
    t.older(5 * 60);
    assert.equal((await t.staff(STAFF_RENEW_PATH, { poll: true })).status, 200);
    assert.equal((await t.staff('/v1/staff/watch')).status, 200, `minute ${(tick + 1) * 5}`);
  }
  // Discord answering a member's roles with 429: the act waits, and the token is kept for the next ask
  discord.busy = true;
  t.older(STAFF_ACT_FRESH_S + 1);
  assert.deepEqual(Object.values(await t.staff('/v1/staff/notes/add', { target: t.player.id, text: 'Busy.' })), [503, { error: 'discord-wait' }]);
  assert.equal(t.database.prepare('SELECT refresh IS NOT NULL AS kept FROM discord_signins WHERE player = ?').get(t.adminAccount.id).kept, 1, 'the token is kept');
  discord.busy = false;
  t.database.prepare('UPDATE discord_signins SET renew_after = 0 WHERE player = ?').run(t.adminAccount.id);
  assert.equal((await t.staff('/v1/staff/notes/add', { target: t.player.id, text: 'Free again.' })).status, 200, 'and the next ask after the wait passes');
});

test('the audit log is an Admin\'s, the owners\' doors stay shut, and no door adds a Moderator', async () => {
  const t = await stand('bea', 'bob');
  assert.equal((await t.staff('/v1/staff/notes/add', { target: t.player.id, text: 'Seen spamming.' })).status, 200);
  const log = await t.staff('/v1/staff/audit', { act: 'note-add' });
  assert.equal(log.status, 200, JSON.stringify(log.body));
  assert.equal(log.body.rows[0].act, 'note-add');
  assert.equal(log.body.rows[0].target, t.player.id);
  assert.equal((await t.staff('/v1/staff/team')).body.error, 'staff-owner');
  assert.equal((await t.staff('/v1/staff/mod/add', { handle: 'bob' })).status, 404);
});

test("a town's board named by a player's game: kept once, the newest word standing, a bad name refused", async () => {
  const t = await stand('cal', 'cid');
  const name = (body) => t.service.call('/v1/board/place', body, t.player.secret);
  const sentinel = { map: 70_001, name: 'Sentinel Port', px: -140, py: 220, land: LAND_LAW };
  assert.deepEqual((await name(sentinel)).body, { ok: true, named: true });
  assert.deepEqual((await name(sentinel)).body, { ok: true, named: false }, 'the same word writes nothing');
  assert.deepEqual((await name({ ...sentinel, name: 'Sentinel' })).body, { ok: true, named: true }, 'the newest word stands');
  assert.equal((await name({ ...sentinel, name: '' })).status, 400);
  assert.equal((await name({ ...sentinel, px: 99_999 })).status, 400, 'a pixel off the world');
  assert.equal((await name({ ...sentinel, map: -1 })).status, 400);
  assert.equal(boardPlaceName('x'.repeat(BOARD_PLACE_NAME_MAX + 1)), null);
  assert.equal(boardPlaceName('  Daggerfall \n '), 'Daggerfall');
  const found = await t.staff('/v1/staff/settlement/find', { q: 'SENT' });
  assert.equal(found.status, 200, JSON.stringify(found.body));
  assert.deepEqual(found.body.places.map((place) => [place.map, place.name, place.px, place.py]), [[70_001, 'Sentinel', -140, 220]]);
  assert.deepEqual((await t.staff('/v1/staff/settlement/find', { q: 'daggerfall' })).body.places, []);
});

test("a town's board and market for staff: live notes, a removed note kept thirty days, and the listings posted there", async () => {
  const t = await stand('dee', 'dov');
  const now = nowSeconds();
  const map = 70_002;
  await t.service.call('/v1/board/place', { map, name: 'Hegathe', px: -310, py: 260, land: LAND_LAW }, t.player.secret);
  const note = (id, subject) =>
    t.database
      .prepare(`INSERT INTO board_notes (id, map_id, author, author_name, subject, body, at, expires_at, hidden, rid) VALUES (?, ?, ?, 'Dov', ?, 'Come and see.', ?, ?, 0, ?)`)
      .run(id, map, t.player.id, subject, now - 60, now + 86_400, `rid-${id}`);
  note('note-to-remove-0001', 'Selling cheap gold');
  note('note-to-keep-000002', 'Party for the crypt');
  t.database
    .prepare(`INSERT INTO market_listings (id, seller, char_id, region, kind, material, units, own, price, fee, at, expires_at, rid, n, board_x, board_y)
      VALUES ('listing-hegathe-1', ?, 'char-1', 0, 'material', 'iron', 5, 5, 10, 1, ?, ?, 'rid-l1', 'n-l1', -310, 260)`)
    .run(t.player.id, now - 30, now + 86_400);
  const removed = await t.staff('/v1/staff/board/moderate', { id: 'note-to-remove-0001', act: 'remove' });
  assert.equal(removed.status, 200, JSON.stringify(removed.body));

  const town = await t.staff('/v1/staff/settlement', { map });
  assert.equal(town.status, 200, JSON.stringify(town.body));
  assert.deepEqual(town.body.place, { name: 'Hegathe', px: -310, py: 260, region: null });
  assert.deepEqual(town.body.notes.map((row) => row.subject), ['Party for the crypt']);
  assert.equal(town.body.removed.length, 1);
  assert.equal(town.body.removed[0].subject, 'Selling cheap gold');
  assert.equal(town.body.removed[0].removedBy.id, t.adminAccount.id);
  assert.equal(town.body.removed[0].until - town.body.removed[0].removedAt, REMOVED_NOTE_KEEP_S);
  assert.deepEqual(town.body.listings.map((row) => [row.type, row.id, row.material, row.units]), [['listing', 'listing-hegathe-1', 'iron', 5]]);
  assert.equal((await t.staff('/v1/staff/settlement', { map: 'nowhere' })).body.error, 'bad-board');

  t.database.prepare('UPDATE board_notes_removed SET until = ?').run(now - 1);
  assert.deepEqual((await t.staff('/v1/staff/settlement', { map })).body.removed, [], 'a copy past its days is shown no more');
  assert.equal((await t.staff('/v1/staff/board/moderate', { id: 'note-to-keep-000002', act: 'remove' })).status, 200);
  assert.deepEqual(t.database.prepare('SELECT id FROM board_notes_removed').all().map((row) => row.id), ['note-to-keep-000002'], 'the next removal lets it go');
});
