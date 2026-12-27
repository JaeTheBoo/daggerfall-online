// The struck list (server-account/src/staffCases.js /v1/staff/struck), driven through the real Worker on the
// node:sqlite database every account pin stands on (test/accountDb.mjs): every account with a strike standing, struck
// most lately first, the voided and the lapsed left out, paged, and its read audited once in ten minutes. And a Strike's
// mute and ban (`keepLonger`), which never cut short one that stands longer.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { CASES_PAGE } from '../../server-account/src/staffCases.js';
import { STRIKE_WINDOW_S, LADDER_BAN_AT } from '../../src/net/safety/safetyLaw.js';
import { ownerStaffSession } from '../staffKeySignIn.mjs';

const nowSeconds = () => Math.floor(Date.now() / 1000);

/** The Worker with Chief, an Admin, signed in to the staff tools. */
async function stand() {
  const service = await standService({ DEVELOPER_HANDLES: 'Chief' });
  await service.registered('Chief');
  const opened = await ownerStaffSession(service, 'Chief');
  assert.equal(opened.status, 200, JSON.stringify(opened.body));
  const staff = async (path, body = {}, token = null) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.7', ...(token ? { [STAFF_SESSION_HEADER]: token } : {}) },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  return { ...service, staff, session: opened.body.session, database: service.env.DB._raw };
}

test('the struck list: every account with a strike standing, struck most lately first, the voided and the lapsed left out, paged', async () => {
  const service = await stand();
  const session = service.session;
  const now = nowSeconds();
  let made = 0;
  const account = (handle) => {
    const id = `ps${String(++made).padStart(6, '0')}`;
    service.database
      .prepare('INSERT INTO players (id, guest_name, handle, handle_lc, created_at, last_seen) VALUES (?, ?, ?, ?, 1, 1)')
      .run(id, `Guest ${made}`, handle, handle.toLowerCase());
    return id;
  };
  const act = (target, kind, at, voidAt = null) =>
    service.database
      .prepare('INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, at, void_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)')
      .run(target, kind, kind === 'ban' ? now + 86_400 : now + 600, 'test', 'staff', 'Staff', at, voidAt);

  const twice = account('Twice');
  act(twice, 'mute', now - 100);
  act(twice, 'ban', now - 50);
  service.database.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(now + 86_400, twice);
  const once = account('Once');
  act(once, 'mute', now - 200);
  const voided = account('Voided');
  act(voided, 'mute', now - 30, now - 10);
  const lapsed = account('Lapsed');
  act(lapsed, 'mute', now - STRIKE_WINDOW_S - 60);
  const dismissed = account('Dismissed');
  act(dismissed, 'dismiss', now - 20);

  const first = await service.staff('/v1/staff/struck', {}, session);
  assert.equal(first.status, 200, JSON.stringify(first.body));
  assert.deepEqual(
    first.body.players.map((row) => [row.name, row.strikes, row.lastKind]),
    [['Twice', 2, 'ban'], ['Once', 1, 'mute']],
  );
  assert.equal(first.body.players[0].bannedUntil, now + 86_400);
  assert.equal(first.body.players[0].next, 2 >= LADDER_BAN_AT ? 'ban' : 'mute');
  assert.equal(first.body.next, null);

  for (let index = 0; index < CASES_PAGE + 5; index++) act(account(`Many${index}`), 'mute', now - 1000 - index);
  const seen = [];
  let from = null;
  for (let page = 0; page < 5; page++) {
    const answer = await service.staff('/v1/staff/struck', from ? { from } : {}, session);
    assert.equal(answer.status, 200);
    seen.push(...answer.body.players);
    from = answer.body.next;
    if (!from) break;
  }
  assert.equal(seen.length, CASES_PAGE + 7, 'every struck account once');
  assert.equal(new Set(seen.map((row) => row.id)).size, seen.length);
  assert.ok(seen.every((row, index) => index === 0 || seen[index - 1].lastAt >= row.lastAt), 'struck most lately first');
  assert.equal(service.database.prepare("SELECT COUNT(*) AS n FROM staff_audit WHERE act = 'struck-read'").get().n, 1, 'one audit row in ten minutes');
});

test('a Strike never shortens a longer mute or ban, and counts all the same; a Mute that names its minutes does', async () => {
  const service = await stand();
  const now = nowSeconds();
  const week = now + 7 * 86_400;
  service.database.prepare("INSERT INTO players (id, guest_name, handle, handle_lc, created_at, last_seen, muted_until) VALUES ('ps000001', 'Guest 1', 'Loud', 'loud', 1, 1, ?)").run(week);
  const account = () => service.database.prepare("SELECT muted_until, banned_until FROM players WHERE id = 'ps000001'").get();
  const strikes = () => service.database.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = 'ps000001' AND kind IN ('mute', 'ban')").get().n;
  const act = (path, body) => service.staff(path, { target: 'ps000001', ...body }, service.session);

  const struck = await act('/v1/staff/mute', { minutes: 30, keepLonger: true, click: 'strike-click-1' });
  assert.equal(struck.status, 200, JSON.stringify(struck.body));
  assert.deepEqual([account().muted_until, strikes()], [week, 1]);
  assert.equal((await act('/v1/staff/mute', { minutes: 30, click: 'mute-click-0001' })).status, 200);
  assert.ok(account().muted_until < week, 'a Mute means the minutes it names');

  const month = now + 30 * 86_400;
  assert.equal((await act('/v1/staff/ban', { days: 30, click: 'ban-click-00001' })).status, 200);
  assert.equal((await act('/v1/staff/ban', { days: 1, keepLonger: true, click: 'strike-click-2' })).status, 200);
  assert.ok(account().banned_until >= month);
  assert.equal(strikes(), 4);
});
