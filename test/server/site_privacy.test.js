// An account's own standing and privacy: what stands against it, its appeal and staff's answer, a copy of its data,
// and its deletion - each through the real service, and each reachable by the banned account it is for.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { standStaff } from '../staffRig.mjs';
import { STANDING_PATH, APPEAL_PATH, EXPORT_PATH, DELETE_PATH, DELETE_CANCEL_PATH, SITE_CONFIG_PATH, BANNED_PATH } from '../../src/net/sitePaths.js';
import { SITE_BANNED_ROUTES, SITE_FROZEN_PATHS, SITE_SESSION_ROUTES } from '../../server-account/src/siteRoutes.js';
import {
  appealText, standingSanction, appealCard, tellAppeals, appealsOn, APPEAL_MIN, APPEAL_MAX, APPEAL_ANSWER_MAX, APPEALS_A_WINDOW, APPEALS_TOLD_A_FIRING, APPEAL_ROUTES,
} from '../../server-account/src/appeals.js';
import { EXPORT_VERSION, EXPORTS_A_WINDOW, EXPORT_NOT_INCLUDED } from '../../server-account/src/accountExport.js';
import { eraseStep, cancelErase, eraseOn, ERASE_GRACE_DAYS, ERASE_SAVES_A_FIRING } from '../../server-account/src/accountErase.js';
import { LOGIN_MAX } from '../../server-account/src/accounts.js';
import { saveKey } from '../../server-account/src/service.js';
import { FREEZE_ALLOWED } from '../../server-account/src/staffFreeze.js';
import { runCron, CRON_SITE } from '../../server-account/src/cron.js';
import { _resetSiteClockForTests } from '../../server-account/src/site.js';

const ON = { APPEALS: 'on', ACCOUNT_DELETE: 'on' };
const WORDS = 'I did not say what the report says. Please read the lines again.';
const nowS = () => Math.floor(Date.now() / 1000);
const ban = (raw, id, { hours = 24, reason = 'spam', by = null } = {}) => {
  raw.prepare('UPDATE players SET banned_until = ?, ban_reason = ?, banned_by = ? WHERE id = ?').run(nowS() + hours * 3600, reason, by, id);
  return raw.prepare("INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, at) VALUES (?, 'ban', ?, ?, ?, 'A moderator', ?)").run(id, nowS() + hours * 3600, reason, by ?? 'staff', nowS()).lastInsertRowid;
};

test('PRIVACY the doors: a banned account opens all five, a frozen one all but asking to be deleted', () => {
  assert.deepEqual([...SITE_BANNED_ROUTES], [STANDING_PATH, APPEAL_PATH, EXPORT_PATH, DELETE_PATH, DELETE_CANCEL_PATH]);
  assert.deepEqual([...SITE_FROZEN_PATHS], [STANDING_PATH, APPEAL_PATH, EXPORT_PATH, DELETE_CANCEL_PATH]);
  for (const path of SITE_BANNED_ROUTES) assert.ok(SITE_SESSION_ROUTES.has(path), path);
  for (const path of SITE_FROZEN_PATHS) assert.ok(FREEZE_ALLOWED.includes(path), path);
  assert.equal(FREEZE_ALLOWED.includes(DELETE_PATH), false);
  assert.equal(appealsOn({}), false);
  assert.equal(eraseOn({}), false);
});

test('PRIVACY standing: an account in good standing has nothing against it, and nothing to appeal', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Goodly');
  const said = await stood.call(STANDING_PATH, {}, who.secret);
  assert.deepEqual(said, { status: 200, body: { sanction: null, history: [], appeal: null, appeals: true, canAppeal: false, deletion: null } });
  assert.equal((await stood.call(STANDING_PATH, {})).status, 401);
  assert.deepEqual(await stood.call(APPEAL_PATH, { text: WORDS }, who.secret), { status: 409, body: { error: 'appeal-none' } });
  assert.deepEqual((await (await stood.fetch(`https://accounts.invalid${SITE_CONFIG_PATH}`)).json()), { passkeys: false, device: false, appeals: true, deletion: true, discord: false, discordSignIn: false, gifts: false, push: false, pages: false });
});

test('PRIVACY a banned account reads its standing, without the name of who acted', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Banned');
  ban(stood.env.DB._raw, who.id, { reason: 'spam in the market' });
  assert.equal((await stood.call('/v1/saves', {}, who.secret)).status, 403, 'every other door is shut');
  const { status, body } = await stood.call(STANDING_PATH, {}, who.secret);
  assert.equal(status, 200);
  assert.equal(body.sanction.kind, 'ban');
  assert.equal(body.sanction.reason, 'spam in the market');
  assert.equal(body.canAppeal, true);
  assert.deepEqual(Object.keys(body.history[0]).sort(), ['at', 'kind', 'reason', 'until']);
  assert.equal(JSON.stringify(body).includes('A moderator'), false);
  assert.equal(standingSanction({ muted_until: nowS() + 60 }, nowS()).kind, 'mute');
  assert.equal(standingSanction({ muted_until: nowS() + 60, banned_until: nowS() + 60 }, nowS()).kind, 'ban', 'a ban is the one that is appealed');
});

test('PRIVACY an appeal: once a sanction, in the account\'s own words, bounded', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Appellant');
  const raw = stood.env.DB._raw;
  const action = ban(raw, who.id);
  assert.equal((await stood.call(APPEAL_PATH, { text: 'too short' }, who.secret)).body.error, 'appeal-short');
  assert.equal((await stood.call(APPEAL_PATH, { text: 'x'.repeat(APPEAL_MAX + 1) }, who.secret)).body.error, 'appeal-long');
  assert.equal((await stood.call(APPEAL_PATH, {}, who.secret)).body.error, 'appeal-short');
  const filed = await stood.call(APPEAL_PATH, { text: `  ${WORDS}\u0007\n\n\n\nSecond   paragraph.  ` }, who.secret);
  assert.equal(filed.status, 200);
  assert.equal(filed.body.appeal.text, `${WORDS}\n\nSecond paragraph.`);
  assert.equal(filed.body.appeal.status, 'open');
  assert.equal(raw.prepare('SELECT action_id FROM appeals').get().action_id, Number(action));
  assert.deepEqual(await stood.call(APPEAL_PATH, { text: WORDS }, who.secret), { status: 409, body: { error: 'appeal-open' } });
  const standing = (await stood.call(STANDING_PATH, {}, who.secret)).body;
  assert.equal(standing.appeal.text, `${WORDS}\n\nSecond paragraph.`);
  assert.equal(standing.canAppeal, false);

  raw.prepare("UPDATE appeals SET status = 'upheld', answered_at = ?, answer = 'The lines are clear.'").run(nowS());
  assert.deepEqual(await stood.call(APPEAL_PATH, { text: WORDS }, who.secret), { status: 409, body: { error: 'appeal-answered' } });
  const after = (await stood.call(STANDING_PATH, {}, who.secret)).body;
  assert.deepEqual([after.appeal.status, after.appeal.answer, after.canAppeal], ['upheld', 'The lines are clear.', false]);

  ban(raw, who.id, { reason: 'again' });
  assert.equal((await stood.call(STANDING_PATH, {}, who.secret)).body.canAppeal, true, 'a new sanction is appealed anew');
  assert.equal((await stood.call(APPEAL_PATH, { text: WORDS }, who.secret)).status, 200);
  raw.prepare("UPDATE appeals SET status = 'upheld' WHERE status = 'open'").run();
  ban(raw, who.id, { reason: 'and again' });
  assert.equal((await stood.call(APPEAL_PATH, { text: WORDS }, who.secret)).status, 429, `${APPEALS_A_WINDOW} in half a day`);
  assert.equal(appealText(7), '');
});

test('PRIVACY appeals off: nothing is filed, and the standing says so', async () => {
  const stood = await standService();
  const who = await stood.registered('Quiet');
  ban(stood.env.DB._raw, who.id);
  assert.deepEqual(await stood.call(APPEAL_PATH, { text: WORDS }, who.secret), { status: 404, body: { error: 'appeals-off' } });
  const standing = (await stood.call(STANDING_PATH, {}, who.secret)).body;
  assert.deepEqual([standing.appeals, standing.canAppeal, standing.sanction.kind], [false, false, 'ban']);
});

test('PRIVACY staff read the appeals and answer one: granting lifts the ban through the moderators\' own act', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  ban(stood.raw, stood.troll.id, { by: stood.idOf('Asynian') });
  const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret)).body.appeal;
  assert.deepEqual([...APPEAL_ROUTES], ['/v1/staff/appeals', '/v1/staff/appeal/answer']);
  assert.equal((await stood.staff('/v1/staff/appeals', {})).status, 401);

  const listed = (await stood.staff('/v1/staff/appeals', {}, stood.asy.session)).body;
  assert.equal(listed.appeals.length, 1);
  assert.deepEqual([listed.appeals[0].id, listed.appeals[0].name, listed.appeals[0].kind, listed.appeals[0].text, listed.appeals[0].mine], [filed.id, 'Troll', 'ban', WORDS, true]);
  assert.equal(listed.appeals[0].sanction.kind, 'ban');
  assert.equal((await stood.staff('/v1/staff/appeals', {}, stood.tab.session)).body.appeals[0].mine, false);

  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: filed.id }, stood.tab.session)).status, 400);
  assert.deepEqual(await stood.staff('/v1/staff/appeal/answer', { id: 'nope', grant: true }, stood.tab.session), { status: 404, body: { error: 'no-appeal' } });
  assert.deepEqual(await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: false, answer: 'No.' }, stood.asy.session), { status: 409, body: { error: 'appeal-own' } }, 'whoever banned does not uphold it');

  const granted = await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true, answer: `A second look. ${'x'.repeat(APPEAL_ANSWER_MAX)}` }, stood.tab.session);
  assert.deepEqual(granted, { status: 200, body: { ok: true, id: filed.id, status: 'granted', lifted: true } });
  assert.equal(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.troll.id).banned_until, null, 'the ban is lifted');
  assert.equal(stood.raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'unban'").get(stood.troll.id).n, 1, 'on the record, as any unban');
  assert.equal(stood.door.pushed.length, 1, 'and the relay is told');
  const row = stood.raw.prepare('SELECT * FROM appeals WHERE id = ?').get(filed.id);
  assert.equal(row.answered_name, 'Tabbyvish');
  assert.equal([...row.answer].length, APPEAL_ANSWER_MAX);
  assert.equal(stood.audits('appeal-answer').length, 1);
  assert.equal(JSON.stringify(stood.audits('appeal-answer')[0]).includes('second look'), false, 'the audit copies no words');
  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: false }, stood.chief.session)).status, 404, 'an appeal is answered once');
  assert.equal((await stood.call('/v1/auth/token', {}, stood.troll.secret)).status, 200, 'the account is back');
  const standing = (await stood.call(STANDING_PATH, {}, stood.troll.secret)).body;
  assert.deepEqual([standing.sanction, standing.appeal.status], [null, 'granted']);
  assert.equal((await stood.staff('/v1/staff/appeals', {}, stood.chief.session)).body.appeals.length, 0);
  assert.equal((await stood.staff('/v1/staff/appeals', { all: true }, stood.chief.session)).body.appeals[0].answeredBy, 'Tabbyvish');
});

test('PRIVACY an upheld appeal leaves the ban standing, and an Admin\'s ban is an Admin\'s to lift', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  ban(stood.raw, stood.sylvia.id, { by: stood.idOf('SirMcMobdon') });
  stood.raw.prepare('UPDATE players SET ban_admin = 1 WHERE id = ?').run(stood.sylvia.id);
  const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.sylvia.secret)).body.appeal;
  const refused = await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true }, stood.asy.session);
  assert.equal(refused.body.error, 'admin-sanction');
  assert.equal(stood.raw.prepare('SELECT status FROM appeals WHERE id = ?').get(filed.id).status, 'open', 'and the appeal still waits');
  const upheld = await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: false, answer: 'The record stands.' }, stood.asy.session);
  assert.equal(upheld.body.status, 'upheld');
  assert.ok(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.sylvia.id).banned_until > nowS());
  assert.equal((await stood.call(STANDING_PATH, {}, stood.sylvia.secret)).body.appeal.answer, 'The record stands.');
});

test('PRIVACY a grant lifts the sanction that was appealed, and no newer one', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  ban(stood.raw, stood.troll.id, { by: stood.idOf('Asynian') });
  const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret)).body.appeal;
  // the appeal waits; the first ban ends and a second falls, made by somebody else, for something new
  ban(stood.raw, stood.troll.id, { by: stood.idOf('Tabbyvish'), reason: 'again' });
  assert.deepEqual(await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: false }, stood.asy.session), { status: 409, body: { error: 'appeal-own' } }, 'the maker of the ban appealed still may not uphold it');
  const granted = (await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true }, stood.chief.session)).body;
  assert.deepEqual([granted.status, granted.lifted], ['granted', false]);
  assert.ok(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.troll.id).banned_until > nowS(), 'the newer ban stands');
  assert.equal(stood.raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'unban'").get(stood.troll.id).n, 0);
  assert.equal(stood.audits('appeal-answer')[0].detail.includes('"lifted":false'), true);
  assert.equal((await stood.call(STANDING_PATH, {}, stood.troll.secret)).body.canAppeal, true, 'and the newer one may be appealed in its turn');
});

test('PRIVACY two answers to one appeal at once: one is made, and the ban agrees with it', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  ban(stood.raw, stood.troll.id, { by: stood.idOf('Asynian') });
  const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret)).body.appeal;
  const said = await Promise.all([
    stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true }, stood.tab.session),
    stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: false }, stood.chief.session),
  ]);
  assert.deepEqual(said.map((answer) => answer.status).sort(), [200, 404]);
  const status = stood.raw.prepare('SELECT status FROM appeals WHERE id = ?').get(filed.id).status;
  const banned = stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.troll.id).banned_until;
  assert.equal(status === 'granted', banned === null, 'granted and lifted, or upheld and standing: never one without the other');
  assert.equal(stood.audits('appeal-answer').length, 1);
});

test('PRIVACY the moderators\' channel is told of an appeal once, by name, with none of its words', async () => {
  const stood = await standService({ ...ON, APPEALS_DISCORD: 'on', DISCORD_MOD_CHANNEL: '1560996671440293908', DISCORD_BOT_TOKEN: 'token' });
  const raw = stood.env.DB._raw;
  const posts = [];
  const discord = async (url, init) => {
    posts.push([url, JSON.parse(init.body)]);
    return Response.json({ id: String(1000 + posts.length) });
  };
  for (let i = 0; i < APPEALS_TOLD_A_FIRING + 1; i++) {
    const who = await stood.registered(`Asker${i}`);
    ban(raw, who.id);
    await stood.call(APPEAL_PATH, { text: WORDS }, who.secret);
  }
  const ctx = { db: stood.env.DB, nowS: nowS() };
  assert.equal(await tellAppeals(ctx, stood.env, discord), APPEALS_TOLD_A_FIRING);
  assert.equal(await tellAppeals(ctx, stood.env, discord), 1);
  assert.equal(await tellAppeals(ctx, stood.env, discord), 0);
  assert.equal(posts.length, APPEALS_TOLD_A_FIRING + 1);
  assert.match(posts[0][0], /\/channels\/1560996671440293908\/messages$/);
  assert.match(posts[0][1].embeds[0].description, /^\*\*Asker0\*\* appealed a ban\./);
  assert.equal(JSON.stringify(posts).includes('report says'), false);
  assert.deepEqual(posts[0][1].allowed_mentions, { parse: [] });
  assert.equal(await tellAppeals(ctx, { ...stood.env, APPEALS_DISCORD: 'off' }, discord), 0);
  assert.match(appealCard({ handle: 'A[link](https://x)', kind: 'mute', created_at: 1 }).embeds[0].description, /A\\\[link\\\]/, 'a name draws no link');

  const down = async () => new Response('', { status: 503 });
  const late = await stood.registered('Late');
  ban(raw, late.id);
  await stood.call(APPEAL_PATH, { text: WORDS }, late.secret);
  assert.equal(await tellAppeals(ctx, stood.env, down), 0);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM appeals WHERE told = 0').get().n, 1, 'one Discord could not take waits');
});

test('PRIVACY export: the account\'s own data, with no secret in it', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Exporter');
  const other = await stood.registered('Blocked');
  const raw = stood.env.DB._raw;
  await stood.call('/v1/safety/block', { target: other.id }, who.secret);
  ban(raw, who.id, { reason: 'a test' });
  await stood.call(APPEAL_PATH, { text: WORDS }, who.secret);
  const { status, body } = await stood.call(EXPORT_PATH, {}, who.secret);
  assert.equal(status, 200, 'a banned account still takes its data');
  const data = body.export;
  assert.equal(data.version, EXPORT_VERSION);
  assert.deepEqual([data.account.id, data.account.username, data.account.kind, data.account.banReason], [who.id, 'Exporter', 'linked', 'a test']);
  assert.equal(data.devices.length, 1);
  assert.deepEqual(data.blocked.map((row) => row.name), ['Blocked']);
  assert.deepEqual(data.sanctions.map((row) => [row.kind, row.reason]), [['ban', 'a test']]);
  assert.equal(data.appeals[0].text, WORDS);
  assert.deepEqual(data.notIncluded, [...EXPORT_NOT_INCLUDED]);
  const text = JSON.stringify(body);
  const row = raw.prepare('SELECT password, recovery_hash FROM players WHERE id = ?').get(who.id);
  for (const secret of [who.secret, row.password, row.recovery_hash, 'A moderator', other.id]) assert.equal(text.includes(secret), false, 'no secret, and nobody else\'s id');
  for (let i = 1; i < EXPORTS_A_WINDOW; i++) assert.equal((await stood.call(EXPORT_PATH, {}, who.secret)).status, 200);
  assert.equal((await stood.call(EXPORT_PATH, {}, who.secret)).status, 429);
  assert.equal((await stood.call(EXPORT_PATH, {})).status, 401);
});

test('PRIVACY deletion: asked with the password, taken back, and off when the switch is', async () => {
  const off = await standService();
  const quiet = await off.registered('Staying');
  assert.deepEqual(await off.call(DELETE_PATH, { password: 'a good long one' }, quiet.secret), { status: 404, body: { error: 'delete-off' } });

  const stood = await standService(ON);
  const who = await stood.registered('Leaver');
  const phone = (await stood.call('/v1/auth/login', { handle: 'Leaver', password: 'a good long one' })).body;
  assert.equal((await stood.call(DELETE_PATH, { password: 'not it at all' }, who.secret)).status, 401);
  assert.equal((await stood.call(DELETE_PATH, { confirm: true }, who.secret)).status, 401, 'a password is asked of an account that has one');
  const asked = await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
  assert.equal(asked.status, 200);
  assert.ok(Math.abs(asked.body.dueAt - (nowS() + ERASE_GRACE_DAYS * 86400)) < 5);
  assert.equal((await stood.call('/v1/auth/session', {}, phone.secret)).status, 401, 'every other device is signed out');
  assert.equal((await stood.call('/v1/auth/session', {}, who.secret)).status, 200, 'this one stays, to take it back');
  assert.equal((await stood.call(STANDING_PATH, {}, who.secret)).body.deletion.dueAt, asked.body.dueAt);
  assert.equal((await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret)).body.dueAt, asked.body.dueAt, 'asking twice moves nothing');
  assert.deepEqual((await stood.call(DELETE_CANCEL_PATH, {}, who.secret)).body, { cancelled: 1 });
  assert.equal((await stood.call(STANDING_PATH, {}, who.secret)).body.deletion, null);
  assert.deepEqual((await stood.call(DELETE_CANCEL_PATH, {}, who.secret)).body, { cancelled: 0 });

  // a guess at the password here is a guess at the password: it spends the sign-in's own allowance
  for (let i = 0; i < LOGIN_MAX; i++) assert.equal((await stood.call(DELETE_PATH, { password: `guess number ${i}` }, who.secret)).status, 401);
  assert.deepEqual(await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret), { status: 429, body: { error: 'rate' } });

  const guest = await stood.guest();
  assert.equal((await stood.call(DELETE_PATH, {}, guest.secret)).status, 400);
  assert.equal((await stood.call(DELETE_PATH, { confirm: true }, guest.secret)).status, 200, 'a guest has no password to prove');
});

test('PRIVACY deletion: the master of a guild with members hands it on first', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Master');
  const member = await stood.registered('Member');
  const raw = stood.env.DB._raw;
  raw.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, treasury, founded_at) VALUES ('g1', 'The Test', 'the test', 'TST', '[]', 0, 1)").run();
  const join = (id, rank) => raw.prepare("INSERT INTO guild_members (player, char_id, guild_id, rank, name, joined_at) VALUES (?, ?, 'g1', ?, 'x', 1)").run(id, `c-${id}`, rank);
  join(who.id, 0);
  assert.equal((await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret)).status, 200, 'the master of a guild of one may ask');
  await stood.call(DELETE_CANCEL_PATH, {}, who.secret);
  join(member.id, 3);
  assert.deepEqual(await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret), { status: 409, body: { error: 'delete-guild' } });
  assert.equal((await stood.call(DELETE_PATH, { password: 'a good long one' }, member.secret)).status, 200, 'a member is free to go');
});

test('PRIVACY erasure: past its days the clock takes the person out of the account, and keeps the row', async () => {
  const stood = await standService({ ...ON, PASSKEY_RP_ID: 'x.test', PASSKEY_ORIGINS: 'https://x.test' });
  const who = await stood.registered('Eraser');
  const stays = await stood.registered('Stays');
  const raw = stood.env.DB._raw;
  await stood.call('/v1/safety/block', { target: stays.id }, who.secret);
  await stood.call('/v1/safety/block', { target: who.id }, stays.secret);
  raw.prepare("INSERT INTO passkeys (id, player_id, public_key, alg, created_at) VALUES ('k1', ?, '{}', -7, 1)").run(who.id);
  raw.prepare("INSERT INTO letters (id, to_id, from_id, from_name, subject, body, sent_at) VALUES ('l1', ?, ?, 'Stays', 's', 'b', 1)").run(who.id, stays.id);
  raw.prepare("INSERT INTO letters (id, to_id, from_id, from_name, subject, body, sent_at) VALUES ('l2', ?, ?, 'Eraser', 's', 'b', 1)").run(stays.id, who.id);
  raw.prepare("INSERT INTO board_notes (id, map_id, author, author_name, subject, body, at, expires_at, hidden, rid) VALUES ('n1', 1, ?, 'Eraser', 's', 'b', 1, 9999999999, 0, 'r1')").run(who.id);
  raw.prepare("INSERT INTO board_notes (id, map_id, author, author_name, subject, body, at, expires_at, hidden, rid) VALUES ('n2', 1, ?, 'Stays', 's', 'b', 1, 9999999999, 0, 'r2')").run(stays.id);
  for (let i = 0; i < ERASE_SAVES_A_FIRING + 2; i++) {
    raw.prepare("INSERT INTO saves (player_id, character_id, save_name, character_name, bytes, shot_bytes, created_at, updated_at) VALUES (?, 'c1', ?, 'Zoe', 10, 0, 1, 1)").run(who.id, `save ${i}`);
    await stood.env.SAVES.put(saveKey(who.id, 'c1', `save ${i}`, 'data'), 'bytes');
  }
  await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
  const ctx = (at) => ({ db: stood.env.DB, nowS: at });

  assert.equal(await eraseStep(ctx(nowS() + 86400), stood.env), 0, 'inside its days, nothing');
  assert.equal(raw.prepare('SELECT handle FROM players WHERE id = ?').get(who.id).handle, 'Eraser');
  const due = nowS() + ERASE_GRACE_DAYS * 86400 + 1;
  assert.equal(await eraseStep(ctx(due), stood.env), 0, 'the saves first, a few a firing');
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM saves WHERE player_id = ?').get(who.id).n, 2);
  assert.equal(raw.prepare('SELECT handle FROM players WHERE id = ?').get(who.id).handle, 'Eraser', 'the account stands until its saves are gone');
  // its days have run out and its saves have begun to go: nothing takes the request back now
  assert.deepEqual(await cancelErase(ctx(due), { id: who.id }), { cancelled: 0 });
  assert.equal(await eraseStep(ctx(due), stood.env), 1);
  for (let i = 0; i < ERASE_SAVES_A_FIRING + 2; i++) assert.equal(await stood.env.SAVES.get(saveKey(who.id, 'c1', `save ${i}`, 'data')), null, 'the bytes went with the rows');

  const row = raw.prepare('SELECT * FROM players WHERE id = ?').get(who.id);
  assert.ok(row, 'the row stays, so the world\'s records still add up');
  for (const column of ['handle', 'handle_lc', 'password', 'recovery_hash', 'email']) assert.equal(row[column], null, column);
  assert.equal(row.guest_name, '', 'and the name it was given as a guest: a record that joins the row names nobody');
  assert.equal(raw.prepare("SELECT from_name FROM letters WHERE id = 'l2'").get().from_name, '', 'a letter it sent is its reader\'s still, with no sender\'s name');
  assert.deepEqual(raw.prepare('SELECT id, author_name FROM board_notes ORDER BY id').all().map((note) => note.author_name), ['', 'Stays'], 'and a note it posted has no author\'s name; another\'s is untouched');
  for (const [table, where] of [['sessions', 'player_id'], ['passkeys', 'player_id'], ['saves', 'player_id'], ['letters', 'to_id'], ['appeals', 'player_id']])
    assert.equal(raw.prepare(`SELECT COUNT(*) AS n FROM ${table} WHERE ${where} = ?`).get(who.id).n, 0, table);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM blocks').get().n, 0, 'both ways');
  assert.ok(raw.prepare('SELECT erased_at FROM account_deletions WHERE player_id = ?').get(who.id).erased_at > 0);
  assert.equal((await stood.call('/v1/auth/session', {}, who.secret)).status, 401);
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Eraser', password: 'a good long one' })).status, 401, 'nobody signs in to it again');
  assert.equal(await eraseStep(ctx(due), stood.env), 0, 'an erased account is not erased twice');
  assert.equal(raw.prepare('SELECT handle FROM players WHERE id = ?').get(stays.id).handle, 'Stays');
  const next = await stood.registered('Eraser');
  assert.notEqual(next.id, who.id, 'the name is free for another account');
});

test('PRIVACY erasure: an account leaves its guilds as one who will never act again, and one that must wait holds up no other', async () => {
  const stood = await standService(ON);
  const raw = stood.env.DB._raw;
  const guildOf = (id, rank, guild) => raw.prepare('INSERT INTO guild_members (player, char_id, guild_id, rank, name, joined_at) VALUES (?, ?, ?, ?, ?, ?)').run(id, `c-${id}`.slice(0, 24), guild, rank, 'x', rank + 1);
  for (const [guild, key] of [['g1', 'one'], ['g2', 'two'], ['g3', 'three']]) raw.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, treasury, founded_at) VALUES (?, ?, ?, ?, '[]', 0, 1)").run(guild, `The ${key}`, `the ${key}`, key.slice(0, 3).toUpperCase());
  const alone = await stood.registered('Alone');
  const member = await stood.registered('Member');
  const keeper = await stood.registered('Keeper');
  const master = await stood.registered('Master');
  const joiner = await stood.registered('Joiner');
  const frozen = await stood.registered('Held');
  guildOf(alone.id, 0, 'g1');
  guildOf(keeper.id, 0, 'g2');
  guildOf(member.id, 3, 'g2');
  guildOf(master.id, 0, 'g3');
  for (const who of [frozen, master, alone, member]) assert.equal((await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret)).status, 200, who.handle);
  // a member joins the master's guild after the request, and staff freeze the account first in line, before the days run out
  guildOf(joiner.id, 3, 'g3');
  const due = nowS() + ERASE_GRACE_DAYS * 86400 + 1;
  raw.prepare('UPDATE players SET frozen_until = ? WHERE id = ?').run(due + 3600, frozen.id);
  raw.prepare('UPDATE account_deletions SET due_at = due_at - 10 WHERE player_id = ?').run(frozen.id);
  const ctx = { db: stood.env.DB, nowS: due };
  const handleOf = (who) => raw.prepare('SELECT handle FROM players WHERE id = ?').get(who.id).handle;

  let finished = 0;
  for (let i = 0; i < 4; i++) finished += await eraseStep(ctx, stood.env);
  assert.equal(finished, 3, 'the frozen account, first in line, waits and holds up nobody');
  assert.deepEqual([handleOf(alone), handleOf(member), handleOf(master), handleOf(frozen)], [null, null, null, 'Held']);
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM guilds WHERE id = 'g1'").get().n, 0, 'a guild of one, keeping nothing, goes with its master');
  assert.deepEqual(raw.prepare("SELECT player FROM guild_members WHERE guild_id = 'g2'").all().map((row) => row.player), [keeper.id], 'a member is off the roll');
  assert.deepEqual(raw.prepare("SELECT player, rank FROM guild_members WHERE guild_id = 'g3'").all().map((row) => [row.player, row.rank]), [[joiner.id, 0]], 'a guild that gained a member passes to them');
  // staff let the frozen account go
  assert.equal(await eraseStep({ ...ctx, nowS: due + 7200 }, stood.env), 1);
  assert.equal(handleOf(frozen), null);
});

test('PRIVACY a frozen account does not ask to be deleted, and may take a request back', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Icebound');
  const raw = stood.env.DB._raw;
  assert.equal((await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret)).status, 200);
  raw.prepare('UPDATE players SET frozen_until = ? WHERE id = ?').run(nowS() + 3600, who.id);
  const shut = await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
  assert.deepEqual([shut.status, shut.body.error], [403, 'frozen']);
  assert.deepEqual((await stood.call(DELETE_CANCEL_PATH, {}, who.secret)).body, { cancelled: 1 }, 'the freeze does not keep it from staying');
  // frozen and banned: the ban's doors are open to it, and the one that deletes is still shut
  ban(raw, who.id);
  assert.deepEqual(await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret), { status: 403, body: { error: 'frozen' } });
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM account_deletions').get().n, 0);
});

test('PRIVACY the clock: each step asks one read while on, and nothing while off', async () => {
  const off = await standService();
  _resetSiteClockForTests();
  assert.equal((await runCron(off.env, { cron: CRON_SITE, nowS: 1_800_000_000 }))[0].statements, 0);
  const on = await standService({ ...ON, APPEALS_DISCORD: 'on' });
  _resetSiteClockForTests();
  assert.equal((await runCron(on.env, { cron: CRON_SITE, nowS: 1_800_000_000 }))[0].statements, 2, 'the untold appeals, and the due deletions');
});

test('PRIVACY a banned account with no session proves its password to read its standing and appeal', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Lockedout');
  const fine = await stood.registered('Finefolk');
  ban(stood.env.DB._raw, who.id, { reason: 'a test' });
  const good = { handle: 'lockedout', password: 'a good long one' };
  assert.equal((await stood.call('/v1/auth/login', good)).status, 403, 'a sign-in gives it no session');
  assert.deepEqual(await stood.call(BANNED_PATH, { ...good, password: 'not it at all' }), { status: 401, body: { error: 'bad-login' } });
  assert.deepEqual(await stood.call(BANNED_PATH, { handle: 'nobody', password: 'x' }), { status: 401, body: { error: 'bad-login' } }, 'the same word for a name nobody holds');
  assert.deepEqual(await stood.call(BANNED_PATH, { handle: 'Finefolk', password: 'a good long one' }), { status: 409, body: { error: 'not-banned' } });
  assert.ok(fine);

  const read = await stood.call(BANNED_PATH, good);
  assert.equal(read.status, 200);
  assert.deepEqual([read.body.sanction.kind, read.body.sanction.reason, read.body.canAppeal, read.body.appeal], ['ban', 'a test', true, null]);
  assert.equal((await stood.call(BANNED_PATH, { ...good, text: 'short' })).body.error, 'appeal-short');
  const filed = await stood.call(BANNED_PATH, { ...good, text: WORDS });
  assert.deepEqual([filed.status, filed.body.appeal.text, filed.body.appeal.status, filed.body.canAppeal], [200, WORDS, 'open', false]);
  assert.equal((await stood.call(BANNED_PATH, { ...good, text: WORDS })).body.error, 'appeal-open');
  assert.equal('secret' in filed.body || 'sessionId' in filed.body, false, 'it is given no session');
  assert.equal(stood.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM sessions WHERE player_id = ?').get(who.id).n, 1);

  for (let i = 0; i < 12; i++) await stood.call(BANNED_PATH, { ...good, password: `wrong ${i}` });
  assert.equal((await stood.call(BANNED_PATH, good)).status, 429, 'its tries are a sign-in\'s tries');
});
