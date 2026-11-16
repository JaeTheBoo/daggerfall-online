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
import { EXPORT_VERSION, EXPORTS_A_WINDOW, EXPORT_NOT_INCLUDED, exportOn } from '../../server-account/src/accountExport.js';
import { eraseStep, cancelErase, eraseOn, ERASE_GRACE_DAYS, ERASE_SAVES_A_FIRING, ERASE_RETRY_S, ERASED_SUBJECT, ERASED_BODY } from '../../server-account/src/accountErase.js';
import { ACCEPTED } from '../../src/net/legalLaw.js';
import { LOGIN_MAX, wornNameOf } from '../../server-account/src/accounts.js';
import { saveKey } from '../../server-account/src/service.js';
import { FREEZE_ALLOWED } from '../../server-account/src/staffFreeze.js';
import { runCron, CRON_SITE } from '../../server-account/src/cron.js';
import { _resetSiteClockForTests } from '../../server-account/src/site.js';

const ON = { APPEALS: 'on', ACCOUNT_DELETE: 'on', ACCOUNT_EXPORT: 'on' };
const TOLD = { APPEALS_DISCORD: 'on', DISCORD_MOD_CHANNEL: '1560996671440293908', DISCORD_BOT_TOKEN: 'token' };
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
  assert.deepEqual((await (await stood.fetch(`https://accounts.invalid${SITE_CONFIG_PATH}`)).json()), { passkeys: false, device: false, appeals: true, deletion: true, discord: false, discordSignIn: false, gifts: false, push: false, pages: false, exportData: true });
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

test('PRIVACY appeals and deletion both off: the standing answers nothing, and reads nothing', async () => {
  const stood = await standService();
  const who = await stood.registered('Quiet');
  const raw = stood.env.DB._raw;
  ban(raw, who.id);
  raw.prepare('DELETE FROM rate_limits').run();
  assert.deepEqual(await stood.call(APPEAL_PATH, { text: WORDS }, who.secret), { status: 404, body: { error: 'appeals-off' } });
  assert.deepEqual(await stood.call(STANDING_PATH, {}, who.secret), { status: 404, body: { error: 'appeals-off' } });
  // the door a banned account knocks at reads no password while appeals are off, and counts no try
  assert.deepEqual(await stood.call(BANNED_PATH, { handle: 'Quiet', password: 'a good long one' }), { status: 404, body: { error: 'appeals-off' } });
  assert.deepEqual(await stood.call(BANNED_PATH, { handle: 'Quiet', password: 'not it at all', text: WORDS }), { status: 404, body: { error: 'appeals-off' } });
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM rate_limits').get().n, 0);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM appeals').get().n, 0);
});

test('PRIVACY the standing answers while appeals or deletion is on: it carries the notice of both', async () => {
  // deletion alone: the pending deletion is told, the sanction is shown, and nothing is appealed
  const leaving = await standService({ ACCOUNT_DELETE: 'on' });
  const who = await leaving.registered('Leaving');
  ban(leaving.env.DB._raw, who.id);
  const asked = await leaving.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
  assert.equal(asked.status, 200);
  const standing = await leaving.call(STANDING_PATH, {}, who.secret);
  assert.equal(standing.status, 200);
  assert.deepEqual([standing.body.appeals, standing.body.canAppeal, standing.body.sanction.kind, standing.body.deletion.dueAt], [false, false, 'ban', asked.body.dueAt]);
  assert.deepEqual(await leaving.call(APPEAL_PATH, { text: WORDS }, who.secret), { status: 404, body: { error: 'appeals-off' } });
  assert.deepEqual(await leaving.call(BANNED_PATH, { handle: 'Leaving', password: 'a good long one' }), { status: 404, body: { error: 'appeals-off' } }, 'the banned door is the appeals\' own');
  // appeals alone: the sanction and the appeal, and no deletion to tell of
  const heard = await standService({ APPEALS: 'on' });
  const them = await heard.registered('Heard');
  ban(heard.env.DB._raw, them.id);
  const said = await heard.call(STANDING_PATH, {}, them.secret);
  assert.deepEqual([said.status, said.body.appeals, said.body.canAppeal, said.body.deletion], [200, true, true, null]);
  assert.equal((await heard.call(BANNED_PATH, { handle: 'Heard', password: 'a good long one' })).status, 200);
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

test('PRIVACY a ban that falls while a grant is being made stands: the lift names the ban that was appealed', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  const appealed = ban(stood.raw, stood.troll.id, { by: stood.idOf('Asynian') });
  const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret)).body.appeal;
  // the answer has read that the appealed ban is the newest; before it lifts anything, another moderator bans anew
  const real = stood.env.DB.prepare.bind(stood.env.DB);
  let fell = null;
  stood.env.DB.prepare = (sql) => {
    if (fell === null && sql.startsWith('UPDATE appeals SET status = ?2')) fell = ban(stood.raw, stood.troll.id, { by: stood.idOf('Tabbyvish'), reason: 'a new offence', hours: 72 });
    return real(sql);
  };
  const granted = await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true }, stood.chief.session);
  stood.env.DB.prepare = real;
  assert.ok(fell > appealed, 'the second ban fell inside the answer');
  assert.deepEqual(granted, { status: 200, body: { ok: true, id: filed.id, status: 'granted', lifted: false } });
  const row = stood.raw.prepare('SELECT banned_until, ban_reason FROM players WHERE id = ?').get(stood.troll.id);
  assert.ok(row.banned_until > nowS() + 48 * 3600, 'the newer ban stands');
  assert.equal(row.ban_reason, 'a new offence');
  assert.equal(stood.raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'unban'").get(stood.troll.id).n, 0, 'and no unban is on the record');
  assert.equal(stood.audits('appeal-answer')[0].detail.includes('"lifted":false'), true);
  assert.equal(stood.door.pushed.length, 0, 'nor is the relay told of a lift');
  // the ban that was appealed, still the newest, is lifted by the same statement
  ban(stood.raw, stood.sylvia.id, { by: stood.idOf('Asynian') });
  const second = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.sylvia.secret)).body.appeal;
  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: second.id, grant: true }, stood.chief.session)).body.lifted, true);
  assert.equal(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.sylvia.id).banned_until, null);
  assert.equal(stood.raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'unban'").get(stood.sylvia.id).n, 1);
});

test('PRIVACY an appeal against a ban with no act on the record lifts that ban, and never one recorded since', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  const raw = stood.raw;
  const third = await stood.registered('Third');
  // a ban that stands with no act behind it: nothing for the appeal to name
  const bare = (who) => raw.prepare("UPDATE players SET banned_until = ?, ban_reason = 'an old ban', banned_by = ? WHERE id = ?").run(nowS() + 3600, stood.idOf('Asynian'), who.id);
  const filedBy = async (who) => {
    bare(who);
    const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, who.secret)).body.appeal;
    assert.equal(raw.prepare('SELECT action_id FROM appeals WHERE id = ?').get(filed.id).action_id, null);
    return filed;
  };
  const banned = (who) => raw.prepare('SELECT banned_until, ban_reason FROM players WHERE id = ?').get(who.id);
  const unbans = (who) => raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'unban'").get(who.id).n;
  const grant = (filed) => stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true }, stood.chief.session);

  // no ban recorded since: the grant lifts the ban that was appealed
  const plain = await filedBy(stood.sylvia);
  assert.deepEqual((await grant(plain)).body, { ok: true, id: plain.id, status: 'granted', lifted: true });
  assert.deepEqual([banned(stood.sylvia).banned_until, unbans(stood.sylvia)], [null, 1]);

  // a newer ban fell, on the record, for a new offence: the appeal is answered and that ban stands
  const old = await filedBy(stood.troll);
  ban(raw, stood.troll.id, { by: stood.idOf('Tabbyvish'), reason: 'a new offence', hours: 72 });
  assert.deepEqual((await grant(old)).body, { ok: true, id: old.id, status: 'granted', lifted: false });
  assert.deepEqual([banned(stood.troll).ban_reason, unbans(stood.troll)], ['a new offence', 0]);
  assert.ok(banned(stood.troll).banned_until > nowS() + 48 * 3600);

  // and one that falls inside the answer, after it read that none had: the lift itself asks
  const raced = await filedBy(third);
  const real = stood.env.DB.prepare.bind(stood.env.DB);
  let fell = null;
  stood.env.DB.prepare = (sql) => {
    if (fell === null && sql.startsWith('UPDATE appeals SET status = ?2')) fell = ban(raw, third.id, { by: stood.idOf('Tabbyvish'), reason: 'a new offence', hours: 72 });
    return real(sql);
  };
  const answered = await grant(raced);
  stood.env.DB.prepare = real;
  assert.ok(fell, 'the second ban fell inside the answer');
  assert.deepEqual(answered.body, { ok: true, id: raced.id, status: 'granted', lifted: false });
  assert.deepEqual([banned(third).ban_reason, unbans(third)], ['a new offence', 0]);
  assert.equal(stood.door.pushed.length, 1, 'the relay heard of the one lift that was made');
  // whoever made the newer ban did not make the one appealed: it is theirs to uphold
  const fourth = await stood.registered('Fourth');
  const theirs = await filedBy(fourth);
  ban(raw, fourth.id, { by: stood.idOf('Tabbyvish'), reason: 'a new offence' });
  assert.deepEqual((await stood.staff('/v1/staff/appeal/answer', { id: theirs.id, grant: false }, stood.tab.session)).body, { ok: true, id: theirs.id, status: 'upheld', lifted: false });
});

test('PRIVACY a granted mute appeal lifts the mute that was appealed, and no mute set since', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  const raw = stood.raw;
  const third = await stood.registered('Third');
  const fourth = await stood.registered('Fourth');
  const mute = (who, { hours = 24, record = true } = {}) => {
    raw.prepare('UPDATE players SET muted_until = ?, muted_by = ? WHERE id = ?').run(nowS() + hours * 3600, stood.idOf('Asynian'), who.id);
    return record ? raw.prepare("INSERT INTO mod_actions (target, kind, until, actor, actor_name, at) VALUES (?, 'mute', ?, ?, 'A moderator', ?)").run(who.id, nowS() + hours * 3600, stood.idOf('Asynian'), nowS()).lastInsertRowid : null;
  };
  const muted = (who) => raw.prepare('SELECT muted_until FROM players WHERE id = ?').get(who.id).muted_until;
  const unmutes = (who) => raw.prepare("SELECT COUNT(*) AS n FROM mod_actions WHERE target = ? AND kind = 'unmute'").get(who.id).n;
  const grant = (filed) => stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true }, stood.chief.session);
  const during = async (work, onAnswer) => {
    const real = stood.env.DB.prepare.bind(stood.env.DB);
    let done = false;
    stood.env.DB.prepare = (sql) => {
      if (!done && sql.startsWith('UPDATE appeals SET status = ?2')) {
        done = true;
        onAnswer();
      }
      return real(sql);
    };
    try {
      return await work();
    } finally {
      stood.env.DB.prepare = real;
    }
  };

  // the mute appealed is still the newest: it is lifted, written down, and the rooms are told
  const act = mute(stood.troll);
  const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret)).body.appeal;
  assert.deepEqual({ ...raw.prepare('SELECT kind, action_id FROM appeals WHERE id = ?').get(filed.id) }, { kind: 'mute', action_id: Number(act) });
  assert.deepEqual((await grant(filed)).body, { ok: true, id: filed.id, status: 'granted', lifted: true });
  assert.deepEqual([muted(stood.troll), unmutes(stood.troll), stood.door.pushed.length], [null, 1, 1]);

  // a longer mute set inside the answer, after it read that the appealed one was the newest: that mute stands
  mute(stood.sylvia);
  const second = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.sylvia.secret)).body.appeal;
  const raced = await during(() => grant(second), () => mute(stood.sylvia, { hours: 72 }));
  assert.deepEqual(raced.body, { ok: true, id: second.id, status: 'granted', lifted: false });
  assert.ok(muted(stood.sylvia) > nowS() + 48 * 3600, 'the newer mute stands');
  assert.deepEqual([unmutes(stood.sylvia), stood.door.pushed.length], [0, 1], 'no lift is on the record, and the rooms hear of none');
  assert.equal(stood.audits('appeal-answer').at(-1).detail.includes('"lifted":false'), true);

  // a mute with no act on the record: lifted while none was recorded since the appeal, and not once one was
  mute(third, { record: false });
  const bare = (await stood.call(APPEAL_PATH, { text: WORDS }, third.secret)).body.appeal;
  assert.equal(raw.prepare('SELECT action_id FROM appeals WHERE id = ?').get(bare.id).action_id, null);
  assert.equal((await grant(bare)).body.lifted, true);
  assert.deepEqual([muted(third), unmutes(third)], [null, 1]);
  mute(fourth, { record: false });
  const late = (await stood.call(APPEAL_PATH, { text: WORDS }, fourth.secret)).body.appeal;
  const outrun = await during(() => grant(late), () => mute(fourth, { hours: 72 }));
  assert.equal(outrun.body.lifted, false);
  assert.ok(muted(fourth) > nowS() + 48 * 3600);
  assert.equal(unmutes(fourth), 0);
});

test('PRIVACY a lift that throws gives the appeal back: it is never left granted with the ban standing', async (t) => {
  t.mock.method(console, 'error', () => {});
  const stood = await standStaff(ON);
  t.after(stood.restore);
  ban(stood.raw, stood.troll.id, { by: stood.idOf('Asynian') });
  const filed = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret)).body.appeal;
  const real = stood.env.DB.prepare.bind(stood.env.DB);
  // the database fails as the ban is being lifted
  stood.env.DB.prepare = (sql) => {
    if (sql.includes('SET banned_until = NULL')) throw new Error('the write was refused');
    return real(sql);
  };
  const failed = await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true, answer: 'A second look.' }, stood.tab.session);
  stood.env.DB.prepare = real;
  assert.equal(failed.status, 500, 'the service\'s own failure, said as one');
  const row = stood.raw.prepare('SELECT status, answered_at, answered_by, answer, told FROM appeals WHERE id = ?').get(filed.id);
  assert.deepEqual({ ...row }, { status: 'open', answered_at: null, answered_by: null, answer: null, told: 0 }, 'the appeal waits again, as it was');
  assert.ok(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.troll.id).banned_until > nowS(), 'and the ban stands');
  assert.equal(stood.audits('appeal-answer').length, 0);
  // and it can be answered again, by anyone
  assert.equal((await stood.staff('/v1/staff/appeals', {}, stood.chief.session)).body.appeals.length, 1);
  const granted = await stood.staff('/v1/staff/appeal/answer', { id: filed.id, grant: true }, stood.chief.session);
  assert.deepEqual([granted.status, granted.body.lifted], [200, true]);
  assert.equal(stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.troll.id).banned_until, null);

  // a throw after the lift landed keeps the grant: the ban is gone, and the appeal says so
  ban(stood.raw, stood.sylvia.id, { by: stood.idOf('Asynian') });
  const late = (await stood.call(APPEAL_PATH, { text: WORDS }, stood.sylvia.secret)).body.appeal;
  const liftedNow = () => stood.raw.prepare('SELECT banned_until FROM players WHERE id = ?').get(stood.sylvia.id).banned_until === null;
  let threw = false;
  stood.env.DB.prepare = (sql) => {
    // the act's own audit row, written once the ban is lifted
    if (!threw && liftedNow() && sql.startsWith('INSERT INTO staff_audit')) {
      threw = true;
      throw new Error('the audit row was not written');
    }
    return real(sql);
  };
  const after = await stood.staff('/v1/staff/appeal/answer', { id: late.id, grant: true }, stood.chief.session);
  stood.env.DB.prepare = real;
  assert.equal(threw, true, 'the throw came after the lift');
  assert.equal(after.status, 500);
  assert.equal(liftedNow(), true);
  assert.equal(stood.raw.prepare('SELECT status FROM appeals WHERE id = ?').get(late.id).status, 'granted', 'granted, and lifted: the two agree');
});

test('PRIVACY the panel\'s tally of the appeals is a count alone and no read; any answer that carries the appeals is audited', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  ban(stood.raw, stood.troll.id, { by: stood.idOf('Asynian') });
  await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret);
  // the page keeping its count up, once a minute, for as long as it is open
  for (let i = 0; i < 3; i++) {
    const tallied = await stood.staff('/v1/staff/appeals', { poll: true, tally: true }, stood.asy.session);
    assert.deepEqual([tallied.status, tallied.body], [200, { total: 1 }], 'a tally answers the count and nothing of any appeal');
  }
  assert.equal(stood.audits('appeals-read').length, 0, 'and writes no row');
  // a poll that asks for the appeals themselves is a read like any other: marking a request a poll hides nothing
  const polled = await stood.staff('/v1/staff/appeals', { poll: true }, stood.asy.session);
  assert.equal(polled.body.appeals.length, 1);
  assert.equal(stood.audits('appeals-read').length, 1, 'a poll that reads the appeals is written');
  for (const body of [{}, { poll: false }, { tally: 'true' }, { tally: 1 }]) assert.equal((await stood.staff('/v1/staff/appeals', body, stood.asy.session)).body.appeals.length, 1);
  assert.equal(stood.audits('appeals-read').length, 1, 'once in its ten minutes');
  assert.equal(stood.audits('appeals-read')[0].actor, stood.idOf('Asynian'));
  assert.equal((await stood.staff('/v1/staff/appeals', { all: true }, stood.tab.session)).status, 200);
  assert.equal(stood.audits('appeals-read').length, 2, 'another member\'s read is its own row');
});

test('PRIVACY the panel\'s list: the appeal that has waited longest first, the answered after them newest first, and the count that wait', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  const raw = stood.raw;
  const at = nowS();
  const players = [];
  for (const name of ['Oldest', 'Middle', 'Newest', 'DoneEarly', 'DoneLate']) players.push(await stood.registered(name));
  // written a day apart: three that wait, two answered
  const file = (who, age, status = 'open') =>
    raw.prepare("INSERT INTO appeals (id, player_id, kind, text, status, created_at, answered_at, told) VALUES (?, ?, 'ban', 'words words words words', ?, ?, ?, 1)").run(`a-${who.handle}`, who.id, status, at - age * 86400, status === 'open' ? null : at);
  file(players[1], 2);
  file(players[4], 1, 'upheld');
  file(players[0], 5);
  file(players[3], 4, 'granted');
  file(players[2], 0);
  const open = (await stood.staff('/v1/staff/appeals', {}, stood.asy.session)).body;
  assert.deepEqual(open.appeals.map((row) => row.name), ['Oldest', 'Middle', 'Newest'], 'who has waited longest is read first');
  assert.equal(open.total, 3);
  assert.equal(open.next, null);
  const all = (await stood.staff('/v1/staff/appeals', { all: true }, stood.asy.session)).body;
  assert.deepEqual(all.appeals.map((row) => row.name), ['Oldest', 'Middle', 'Newest', 'DoneLate', 'DoneEarly'], 'then the answered, the newest first');
  assert.equal(all.total, 3, 'the count is of the ones that wait, whatever the list shows');
  // answering one moves it out of the waiting and lowers the count
  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: 'a-Oldest', grant: false }, stood.chief.session)).status, 200);
  assert.deepEqual((await stood.staff('/v1/staff/appeals', { tally: true }, stood.asy.session)).body, { total: 2 });
  const after = (await stood.staff('/v1/staff/appeals', {}, stood.asy.session)).body;
  assert.deepEqual([after.appeals.map((row) => row.name), after.total], [['Middle', 'Newest'], 2]);
  // a page past the end still says how many wait; a place that is no appeal's is the list's start
  const past = (await stood.staff('/v1/staff/appeals', { from: { open: false, at: 0, id: 'zz' }, all: true }, stood.asy.session)).body;
  assert.deepEqual([past.appeals, past.total, past.next], [[], 2, null]);
  for (const odd of [500, 'x', { open: 1, at: 5, id: 'a' }, { open: true, at: -1, id: 'a' }, { open: true, at: 5, id: '' }, { open: true, at: 5, id: 'x'.repeat(65) }]) {
    assert.equal((await stood.staff('/v1/staff/appeals', { from: odd }, stood.asy.session)).body.appeals.length, 2, JSON.stringify(odd));
  }
  raw.prepare('DELETE FROM appeals').run();
  assert.deepEqual((await stood.staff('/v1/staff/appeals', {}, stood.asy.session)).body, { appeals: [], next: null, total: 0 });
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
  const stood = await standService({ ...ON, ...TOLD });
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
  // Discord refuses the bot itself, or the channel it was given is not there: no card is at fault, so none is marked
  // told and the step stops at the first
  const second = await stood.registered('Later');
  ban(raw, second.id);
  await stood.call(APPEAL_PATH, { text: WORDS }, second.secret);
  for (const status of [401, 403, 404]) {
    let asked = 0;
    const refused = async () => {
      asked += 1;
      return new Response('{}', { status });
    };
    assert.equal(await tellAppeals(ctx, stood.env, refused), 0);
    assert.equal(asked, 1, `${status}: the step stops`);
    assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM appeals WHERE told = 0').get().n, 2, `${status}: both still wait`);
  }
  // any other refusal is the card's own: it is not tried again
  assert.equal(await tellAppeals(ctx, stood.env, async () => new Response('{}', { status: 400 })), 2);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM appeals WHERE told = 0').get().n, 0);
});

test('PRIVACY the channel switched on late is told of the appeals that wait, never of the ones already answered', async (t) => {
  const stood = await standStaff({ ...ON, DISCORD_MOD_CHANNEL: '1560996671440293908', DISCORD_BOT_TOKEN: 'token' });
  t.after(stood.restore);
  const posts = [];
  const discord = async (url, init) => {
    posts.push(JSON.parse(init.body).embeds[0].description);
    return Response.json({ id: String(1000 + posts.length) });
  };
  // three appeals while the channel's switch is off: one granted, one upheld, one still waiting
  const waiting = await stood.registered('Waiting');
  for (const who of [stood.troll, stood.sylvia, waiting]) {
    ban(stood.raw, who.id, { by: stood.idOf('Asynian') });
    await stood.call(APPEAL_PATH, { text: WORDS }, who.secret);
  }
  const idOf = (who) => stood.raw.prepare('SELECT id FROM appeals WHERE player_id = ?').get(who.id).id;
  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: idOf(stood.troll), grant: true }, stood.chief.session)).status, 200);
  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: idOf(stood.sylvia), grant: false }, stood.chief.session)).status, 200);
  const ctx = { db: stood.env.DB, nowS: nowS() };
  assert.equal(await tellAppeals(ctx, stood.env, discord), 0, 'off, nothing is told');
  // an answered appeal that was never told (as one answered before this step knew of answers) is no card either
  stood.raw.prepare('UPDATE appeals SET told = 0').run();
  const on = { ...stood.env, APPEALS_DISCORD: 'on' };
  assert.equal(await tellAppeals(ctx, on, discord), 1);
  assert.equal(await tellAppeals(ctx, on, discord), 0);
  assert.deepEqual(posts.map((line) => line.split('**')[1]), ['Waiting'], 'the one that waits, and neither of the answered');
  // answering marks an appeal as nothing the channel is still to hear of
  ban(stood.raw, stood.troll.id, { by: stood.idOf('Asynian'), reason: 'again' });
  await stood.call(APPEAL_PATH, { text: WORDS }, stood.troll.secret);
  const again = stood.raw.prepare("SELECT id FROM appeals WHERE player_id = ? AND status = 'open'").get(stood.troll.id).id;
  assert.equal((await stood.staff('/v1/staff/appeal/answer', { id: again, grant: false }, stood.chief.session)).status, 200);
  assert.equal(stood.raw.prepare('SELECT told FROM appeals WHERE id = ?').get(again).told, 1);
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
  assert.deepEqual([data.post, data.reports, data.feedback, data.chatReports], [[], [], [], []], 'the words it wrote and was sent, where it has none');
  assert.equal(data.appeals[0].text, WORDS);
  assert.deepEqual(data.notIncluded, [...EXPORT_NOT_INCLUDED]);
  const text = JSON.stringify(body);
  const row = raw.prepare('SELECT password, recovery_hash FROM players WHERE id = ?').get(who.id);
  for (const secret of [who.secret, row.password, row.recovery_hash, 'A moderator', other.id]) assert.equal(text.includes(secret), false, 'no secret, and nobody else\'s id');
  for (let i = 1; i < EXPORTS_A_WINDOW; i++) assert.equal((await stood.call(EXPORT_PATH, {}, who.secret)).status, 200);
  assert.equal((await stood.call(EXPORT_PATH, {}, who.secret)).status, 429);
  assert.equal((await stood.call(EXPORT_PATH, {})).status, 401);
});

test('PRIVACY export: behind its own switch, and off it counts nothing', async () => {
  assert.equal(exportOn({}), false);
  assert.equal(exportOn({ ACCOUNT_EXPORT: 'on' }), true);
  const stood = await standService({ APPEALS: 'on', ACCOUNT_DELETE: 'on' });
  const who = await stood.registered('Unexported');
  const raw = stood.env.DB._raw;
  raw.prepare('DELETE FROM rate_limits').run();
  assert.deepEqual(await stood.call(EXPORT_PATH, {}, who.secret), { status: 503, body: { error: 'site-closed' } });
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM rate_limits WHERE key LIKE 'export:%'").get().n, 0);
  assert.equal((await (await stood.fetch(`https://accounts.invalid${SITE_CONFIG_PATH}`)).json()).exportData, false, 'and the features\' list says so, for the page');
});

test('PRIVACY what an account is shown of its record: a reason only for a ban a person made', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Recorded');
  const raw = stood.env.DB._raw;
  const act = (kind, actor, reason, at) => raw.prepare('INSERT INTO mod_actions (target, kind, until, reason, actor, actor_name, case_id, at) VALUES (?, ?, ?, ?, ?, ?, ?, ?)').run(who.id, kind, nowS() + 1800, reason, actor, actor, 'c1', at);
  act('mute', 'auto:reports', '3 reports: spam', nowS() - 400);
  act('mute', 'auto:review', 'reviewer: harassment, severity 3', nowS() - 300);
  act('mute', 'p-a-moderator', 'kept arguing in the market', nowS() - 200);
  act('ban', 'auto:review', 'an automatic ban, were there ever one', nowS() - 100);
  act('ban', 'p-a-moderator', 'spam in the market', nowS());
  const shown = [['ban', 'spam in the market'], ['ban', null], ['mute', null], ['mute', null], ['mute', null]];
  const standing = (await stood.call(STANDING_PATH, {}, who.secret)).body;
  assert.deepEqual(standing.history.map((row) => [row.kind, row.reason]), shown);
  assert.deepEqual(Object.keys(standing.history[1]).sort(), ['at', 'kind', 'reason', 'until'], 'a line with no reason is still a whole line');
  const exported = (await stood.call(EXPORT_PATH, {}, who.secret)).body.export;
  assert.deepEqual(exported.sanctions.map((row) => [row.kind, row.reason]), shown);
  for (const hidden of ['3 reports', 'reviewer:', 'severity', 'kept arguing', 'automatic ban'])
    assert.equal(JSON.stringify([standing, exported]).includes(hidden), false, hidden);
});

test('PRIVACY export: the words the account wrote to the service, and the post it was sent', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Wordy');
  const other = await stood.registered('Reported');
  const raw = stood.env.DB._raw;
  raw.prepare("INSERT INTO server_post (id, to_id, batch, sender, subject, body, sent_at) VALUES ('sp1', ?, 'b1', 'The Developers', 'A thank you', 'For the report you sent.', 5)").run(who.id);
  raw.prepare("INSERT INTO server_post (id, to_id, batch, sender, subject, body, sent_at) VALUES ('sp2', ?, 'b1', 'The Developers', 'Not yours', 'Another reader.', 5)").run(other.id);
  raw.prepare("INSERT INTO private_reports (id, from_id, rid, kind, subject, body, sent_at) VALUES ('pr1', ?, 'r1', 'bug', 'A door that sticks', 'The door in the cellar will not open.', 6)").run(who.id);
  raw.prepare("INSERT INTO pda_feedback (id, player_id, kind, title, body, made_at) VALUES ('f1', ?, 'idea', 'More boats', 'There should be more boats.', 7)").run(who.id);
  raw.prepare("INSERT INTO mod_cases (id, target, source, status, opened_at, updated_at, ai_state, discord_state) VALUES ('case1', ?, 'report', 'open', 1, 1, 'off', 'off')").run(other.id);
  raw.prepare("INSERT INTO mod_reports (case_id, reporter, reason, note, at, counted) VALUES ('case1', ?, 'spam', 'the same line ten times', 8, 1)").run(who.id);
  const data = (await stood.call(EXPORT_PATH, {}, who.secret)).body.export;
  assert.deepEqual(data.post, [{ from: 'The Developers', subject: 'A thank you', body: 'For the report you sent.', sentAt: 5, readAt: null }]);
  assert.deepEqual(data.reports, [{ kind: 'bug', subject: 'A door that sticks', body: 'The door in the cellar will not open.', state: 'open', sentAt: 6 }]);
  assert.deepEqual(data.feedback, [{ kind: 'idea', title: 'More boats', body: 'There should be more boats.', status: 'new', at: 7 }]);
  assert.deepEqual(data.chatReports, [{ reason: 'spam', note: 'the same line ten times', at: 8 }]);
  assert.equal(JSON.stringify(data).includes(other.id), false, 'whom it reported is not in it');
});

test('PRIVACY export: the letters it sent, its talks with staff, and the journal\'s standing, expeditions, votes and ships', async () => {
  const stood = await standService(ON);
  const who = await stood.registered('Journaled');
  const other = await stood.registered('Reader');
  const raw = stood.env.DB._raw;
  raw.prepare("INSERT INTO letters (id, to_id, from_id, from_name, subject, body, sent_at) VALUES ('l1', ?, ?, 'Journaled', 'Hello', 'A letter I sent.', 3)").run(other.id, who.id);
  raw.prepare("INSERT INTO letters (id, to_id, from_id, from_name, subject, body, sent_at) VALUES ('l2', ?, ?, 'Reader', 'Not mine', 'Theirs.', 3)").run(who.id, other.id);
  raw.prepare("INSERT INTO staff_chat_threads (player, why, opened_at, last_at) VALUES (?, 'talk', 1, 2)").run(who.id);
  raw.prepare("INSERT INTO staff_chat_lines (player, at, author, staff, text) VALUES (?, 1, 'Moderator Mira', 1, 'Can we talk?')").run(who.id);
  raw.prepare("INSERT INTO staff_chat_lines (player, at, author, staff, text) VALUES (?, 2, 'Journaled', 0, 'Yes.')").run(who.id);
  raw.prepare("INSERT INTO rank_tiers (player_id, track, tier, at) VALUES (?, 'activity', 1, 4)").run(who.id);
  raw.prepare(
    "INSERT INTO exp_errands (id, player_id, char_id, companion, name, place, venture, seed, world_at, due, due_at, sent_at, source, state, state_at, points) VALUES ('e1', ?, 'c1', 'c', 'Fen', 'Daggerfall', 'scout', 1, 1, 1, 1, 5, 'discord', 'back', 6, 12)",
  ).run(who.id);
  raw.prepare("INSERT INTO pda_polls (id, question, options, made_by, made_by_name, made_at, closes_at) VALUES ('p1', 'More boats?', '[\"Yes\",\"No\"]', 'staff', 'Staff', 1, 9)").run();
  raw.prepare("INSERT INTO pda_poll_votes (poll_id, player_id, choice, at) VALUES ('p1', ?, 0, 7)").run(who.id);
  raw.prepare("INSERT INTO sea_captains (char_id, player_id, name, ship, x, y, hull, sail, crew, seen_at, wins, losses) VALUES ('c1', ?, 'Jo', '{\"name\":\"Gull\"}', 1, 1, 9, 9, 9, 1, 3, 1)").run(who.id);
  const data = (await stood.call(EXPORT_PATH, {}, who.secret)).body.export;
  assert.deepEqual(data.lettersSent, [{ to: 'Reader', subject: 'Hello', body: 'A letter I sent.', sentAt: 3 }]);
  assert.deepEqual(data.staffTalks, [{ by: 'you', text: 'Yes.', at: 2 }, { by: 'staff', text: 'Can we talk?', at: 1 }]);
  assert.deepEqual(data.journal, {
    ranks: [{ track: 'activity', tier: 1, at: 4 }],
    expeditions: [{ companion: 'Fen', place: 'Daggerfall', venture: 'scout', state: 'back', sentAt: 5, points: 12 }],
    pollVotes: [{ question: 'More boats?', choice: 'Yes', at: 7 }],
    ships: [{ captain: 'Jo', ship: 'Gull', wins: 3, losses: 1 }],
  });
  const text = JSON.stringify(data);
  for (const hidden of ['Moderator Mira', other.id]) assert.equal(text.includes(hidden), false, hidden);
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
  // the name is retired: no account takes it again, in any case of its letters
  assert.deepEqual(raw.prepare('SELECT handle_lc FROM retired_handles').all().map((kept) => kept.handle_lc), ['eraser']);
  for (const handle of ['Eraser', 'ERASER']) {
    const guest = await stood.guest();
    assert.deepEqual(await stood.call('/v1/auth/register', { handle, password: 'a good long one', ...ACCEPTED }, guest.secret), { status: 400, body: { error: 'handle-taken' } }, 'the word a taken name gets');
    assert.equal(raw.prepare('SELECT handle FROM players WHERE id = ?').get(guest.id).handle, null, 'and the guest is a guest still');
  }
  assert.equal((await stood.registered('Eraser2')).handle, 'Eraser2', 'another name is free');
});

test('PRIVACY erasure: a name that role and title lists hold never becomes a stranger\'s', async (t) => {
  const stood = await standStaff({ ...ON, MODERATOR_HANDLES: 'Asynian,Tabbyvish,Leaver' });
  t.after(stood.restore);
  const mod = await stood.registered('Leaver');
  assert.equal((await stood.call('/v1/mod/mute', { target: stood.troll.id, minutes: 1 }, mod.secret)).status, 200, 'the name moderates while its account holds it');
  await stood.call(DELETE_PATH, { password: 'a good long one' }, mod.secret);
  assert.equal(await eraseStep({ db: stood.env.DB, nowS: nowS() + ERASE_GRACE_DAYS * 86400 + 1 }, stood.env), 1);
  const guest = await stood.guest();
  assert.equal((await stood.call('/v1/auth/register', { handle: 'Leaver', password: 'a good long one', ...ACCEPTED }, guest.secret)).body.error, 'handle-taken');
  assert.equal((await stood.call('/v1/mod/ban', { target: stood.sylvia.id, days: 1, reason: 'squatter' }, guest.secret)).status, 403, 'and the stranger moderates nothing');
  // staff cannot hand the name out either, to an account that holds another
  const renamed = await stood.staff('/v1/staff/player/rename', { target: stood.sylvia.id, to: 'Leaver' }, stood.chief.session);
  assert.equal(renamed.status, 409);
  assert.ok(['rename-taken', 'rename-listed'].includes(renamed.body.error), renamed.body.error);
  stood.raw.prepare("INSERT INTO retired_handles (handle_lc, at) VALUES ('gonename', 1)").run();
  assert.deepEqual(await stood.staff('/v1/staff/player/rename', { target: stood.sylvia.id, to: 'GoneName' }, stood.chief.session), { status: 409, body: { error: 'rename-taken' } }, 'the word a taken name gets, there too');
  // the table is the authority: a write that slips past every read is refused by the write itself
  assert.throws(() => stood.raw.prepare("UPDATE players SET handle = 'GoneName', handle_lc = 'gonename' WHERE id = ?").run(stood.sylvia.id), /UNIQUE constraint failed/);
  assert.equal(stood.raw.prepare('SELECT handle FROM players WHERE id = ?').get(stood.sylvia.id).handle, 'Sylvia');
});

test('PRIVACY erasure: no character wears a retired name, in the rooms or by a staff rename', async (t) => {
  const stood = await standStaff(ON);
  t.after(stood.restore);
  const raw = stood.raw;
  const gone = await stood.registered('GoneName');
  await stood.call(DELETE_PATH, { password: 'a good long one' }, gone.secret);
  assert.equal(await eraseStep({ db: stood.env.DB, nowS: nowS() + ERASE_GRACE_DAYS * 86400 + 1 }, stood.env), 1);
  assert.deepEqual(raw.prepare('SELECT handle_lc FROM retired_handles').all().map((row) => row.handle_lc), ['gonename']);
  // the name the rooms read: a character named as the erased account was is read by its account's name instead
  const wearer = await stood.seated('Wearer');
  const row = { ...raw.prepare('SELECT * FROM players WHERE id = ?').get(wearer.id), name_as: 'character' };
  for (const name of ['GoneName', 'gonename', 'GONENAME']) assert.deepEqual(await wornNameOf({ db: stood.env.DB }, row, name), { name: 'Wearer', why: 'taken' }, name);
  assert.deepEqual(await wornNameOf({ db: stood.env.DB }, row, 'Sylvia'), { name: 'Wearer', why: 'taken' }, 'as another account\'s name is');
  assert.deepEqual(await wornNameOf({ db: stood.env.DB }, row, 'Wearer'), { name: 'Wearer' }, 'its own name is its own to wear');
  assert.deepEqual(await wornNameOf({ db: stood.env.DB }, row, 'GoneNames'), { name: 'GoneNames' }, 'a name nobody held is worn');
  assert.deepEqual(await wornNameOf({ db: stood.env.DB }, row, 'Gone Name'), { name: 'Gone Name' }, 'and one that could be no sign-in name');
  // staff cannot name a character so either: the word a taken name gets
  const rename = (to) => stood.staff('/v1/staff/player/rename', { target: wearer.id, char: wearer.character, to }, stood.chief.session);
  for (const name of ['GoneName', 'gonename']) assert.deepEqual(await rename(name), { status: 409, body: { error: 'rename-taken' } }, name);
  assert.deepEqual(await rename('Sylvia'), { status: 409, body: { error: 'rename-taken' } });
  const named = () => raw.prepare('SELECT name FROM realm_characters WHERE id = ?').get(wearer.character).name;
  assert.equal(named(), 'Wearer');
  assert.equal((await rename('GoneNames')).status, 200);
  assert.equal(named(), 'GoneNames');
});

test('PRIVACY erasure: the words the account wrote to the service go, and what names it in a guild\'s waiting lists', async () => {
  const roles = { DISCORD_GUILD_ID: '900000000000000001', DISCORD_LINKED_ROLE: '900000000000000002', DISCORD_BOT_TOKEN: 'bot-token' };
  const stood = await standService({ ...ON, ...roles });
  const who = await stood.registered('Wiped');
  const stays = await stood.registered('Staying');
  const raw = stood.env.DB._raw;
  for (const [id, to] of [['sp1', who.id], ['sp2', stays.id]]) raw.prepare("INSERT INTO server_post (id, to_id, batch, sender, subject, body, sent_at) VALUES (?, ?, 'b1', 'The Developers', 'Linked', 'Linked to the Discord user wiped_d.', 5)").run(id, to);
  for (const [id, from] of [['pr1', who.id], ['pr2', stays.id]]) raw.prepare("INSERT INTO private_reports (id, from_id, rid, kind, subject, body, context, sent_at) VALUES (?, ?, 'r1', 'bug', 'A door that sticks', 'The door in my cellar will not open.', '{\"at\":1}', 6)").run(id, from);
  for (const [id, from] of [['f1', who.id], ['f2', stays.id]]) raw.prepare("INSERT INTO pda_feedback (id, player_id, kind, title, body, made_at) VALUES (?, ?, 'idea', 'More boats', 'There should be more boats.', 7)").run(id, from);
  raw.prepare("INSERT INTO mod_cases (id, target, source, status, opened_at, updated_at, ai_state, discord_state) VALUES ('case1', ?, 'report', 'open', 1, 1, 'off', 'off')").run(stays.id);
  raw.prepare("INSERT INTO mod_cases (id, target, source, status, opened_at, updated_at, ai_state, discord_state) VALUES ('case2', ?, 'report', 'dismissed', 1, 1, 'off', 'off')").run(who.id);
  raw.prepare("INSERT INTO mod_reports (case_id, reporter, reason, note, at, counted) VALUES ('case1', ?, 'spam', 'he said my real name', 8, 1)").run(who.id);
  raw.prepare("INSERT INTO mod_reports (case_id, reporter, reason, note, at, counted) VALUES ('case2', ?, 'spam', 'a note that stays', 8, 1)").run(stays.id);
  for (const guild of ['g1', 'g2']) raw.prepare("INSERT INTO guilds (id, name, name_key, tag, ranks, treasury, founded_at) VALUES (?, ?, ?, ?, '[]', 0, 1)").run(guild, `The ${guild}`, `the ${guild}`, guild.toUpperCase());
  raw.prepare("INSERT INTO guild_requests (guild_id, player, char_id, name, at) VALUES ('g1', ?, 'c1', 'Wiped the Bold', 9)").run(who.id);
  raw.prepare("INSERT INTO guild_requests (guild_id, player, char_id, name, at) VALUES ('g1', ?, 'c2', 'Staying', 9)").run(stays.id);
  raw.prepare("INSERT INTO guild_invites (guild_id, player, by_name, at) VALUES ('g1', ?, 'Staying', 9)").run(who.id);
  raw.prepare("INSERT INTO guild_invites (guild_id, player, by_name, at) VALUES ('g2', ?, 'Wiped', 9)").run(stays.id);
  raw.prepare("INSERT INTO guild_invites (guild_id, player, by_name, at) VALUES ('g1', ?, 'Somebody', 9)").run(stays.id);
  raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('424242424242', ?, 'wiped_d', 1)").run(who.id);
  await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
  const calls = [];
  const discord = async (url, init) => {
    calls.push([init.method, String(url)]);
    return new Response(null, { status: 204 });
  };
  const due = nowS() + ERASE_GRACE_DAYS * 86400 + 1;
  assert.equal(await eraseStep({ db: stood.env.DB, nowS: due }, stood.env, discord), 1);

  const count = (table, where, id) => raw.prepare(`SELECT COUNT(*) AS n FROM ${table} WHERE ${where} = ?`).get(id).n;
  assert.deepEqual([count('server_post', 'to_id', who.id), count('server_post', 'to_id', stays.id)], [0, 1], 'the post it was sent');
  assert.deepEqual([count('pda_feedback', 'player_id', who.id), count('pda_feedback', 'player_id', stays.id)], [0, 1], 'the feedback it wrote');
  assert.deepEqual({ ...raw.prepare("SELECT subject, body, context, state FROM private_reports WHERE id = 'pr1'").get() }, { subject: ERASED_SUBJECT, body: ERASED_BODY, context: null, state: 'open' }, 'a report keeps its place with none of its words');
  assert.equal(raw.prepare("SELECT body FROM private_reports WHERE id = 'pr2'").get().body, 'The door in my cellar will not open.');
  assert.deepEqual(raw.prepare('SELECT case_id, note, counted FROM mod_reports ORDER BY case_id').all().map((row) => [row.case_id, row.note, row.counted]), [['case1', null, 1], ['case2', 'a note that stays', 1]], 'a report it filed still counts, with no note');
  assert.deepEqual(raw.prepare('SELECT name FROM guild_requests').all().map((row) => row.name), ['Staying'], 'its request to join');
  assert.deepEqual(raw.prepare('SELECT by_name FROM guild_invites').all().map((row) => row.by_name), ['Somebody'], 'an invitation to it, and one it sent');
  assert.deepEqual(calls, [['DELETE', 'https://discord.com/api/v10/guilds/900000000000000001/members/424242424242/roles/900000000000000002']], 'and the role its link gave is taken back');

});

test('PRIVACY erasure: the journal\'s own goes too, and a poll vote stays with no name, so the poll adds up', async () => {
  const stood = await standService({ ...ON });
  const who = await stood.registered('Wiped');
  const stays = await stood.registered('Staying');
  const raw = stood.env.DB._raw;
  const both = [[who.id, '424242424242', 'cw'], [stays.id, '535353535353', 'cs']];
  raw.prepare("INSERT INTO pda_polls (id, question, options, made_by, made_by_name, made_at, closes_at) VALUES ('p1', 'Boats?', '[\"yes\",\"no\"]', 'staff', 'Staff', 1, 9)").run();
  for (const [id, discord, char] of both) {
    raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES (?, ?, 'd', 1)").run(discord, id);
    raw.prepare("INSERT INTO discord_notices (discord_id, kind, ref, card, made_at) VALUES (?, 'mail', 'r1', '{}', 1)").run(discord);
    raw.prepare("INSERT INTO discord_reminders (discord_id, family, at) VALUES (?, 'exp', 1)").run(discord);
    raw.prepare("INSERT INTO discord_oauth_links (nonce, player_id, session_id, expires_at) VALUES (?, ?, 's', 9999999999)").run(`n-${char}`, id);
    raw.prepare("INSERT INTO rank_tiers (player_id, track, tier, at) VALUES (?, 'market', 2, 1)").run(id);
    raw.prepare("INSERT INTO rank_tally (player_id, track, points) VALUES (?, 'market', 50)").run(id);
    raw.prepare("INSERT INTO exp_points (player_id, amount, why, ref, at) VALUES (?, 5, 'back', 'e1', 1)").run(id);
    raw.prepare("INSERT INTO exp_unlocks (player_id, key, at) VALUES (?, 'k', 1)").run(id);
    raw.prepare(
      "INSERT INTO exp_errands (id, player_id, char_id, companion, name, place, venture, seed, world_at, due, due_at, sent_at, source, state, state_at) VALUES (?, ?, ?, 'c', 'Fen', 'p', 'v', 1, 1, 1, 1, 1, 'discord', 'out', 1)",
    ).run(`e-${char}`, id, char);
    raw.prepare('INSERT INTO pda_boards (player_id, char_id, region, at) VALUES (?, ?, 17, 1)').run(id, char);
    raw.prepare('INSERT INTO pda_poll_votes (poll_id, player_id, choice, at) VALUES (\'p1\', ?, 0, 1)').run(id);
    raw.prepare("INSERT INTO staff_chat_threads (player, why, opened_at, last_at) VALUES (?, 'talk', 1, 1)").run(id);
    raw.prepare("INSERT INTO staff_chat_lines (player, at, author, staff, text) VALUES (?, 1, 'me', 0, 'my words')").run(id);
    raw.prepare("INSERT INTO sea_captains (char_id, player_id, name, ship, x, y, hull, sail, crew, seen_at) VALUES (?, ?, 'Cap', '{}', 1, 1, 9, 9, 9, 1)").run(char, id);
    raw.prepare("INSERT INTO sea_log (char_id, at, kind, words) VALUES (?, 1, 'duel', 'w')").run(char);
  }
  raw.prepare("INSERT INTO sea_captains (char_id, player_id, name, ship, x, y, hull, sail, crew, seen_at, state, battle) VALUES ('cw2', ?, 'Cap', '{}', 1, 1, 9, 9, 9, 1, 'battle', 'b1')").run(who.id);
  raw.prepare("UPDATE players SET discord_wares = 'hat', rank_tiers = 'market:2'").run();
  await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
  assert.equal(await eraseStep({ db: stood.env.DB, nowS: nowS() + ERASE_GRACE_DAYS * 86400 + 1 }, stood.env), 1);

  const count = (sql, ...args) => raw.prepare(`SELECT COUNT(*) AS n FROM ${sql}`).get(...args).n;
  for (const [table, column] of [['discord_oauth_links', 'player_id'], ['rank_tiers', 'player_id'], ['rank_tally', 'player_id'], ['exp_points', 'player_id'], ['exp_unlocks', 'player_id'], ['exp_errands', 'player_id'], ['pda_boards', 'player_id'], ['staff_chat_threads', 'player'], ['staff_chat_lines', 'player']]) {
    assert.deepEqual([count(`${table} WHERE ${column} = ?`, who.id), count(`${table} WHERE ${column} = ?`, stays.id)], [0, 1], table);
  }
  for (const table of ['discord_notices', 'discord_reminders']) {
    assert.deepEqual([count(`${table} WHERE discord_id = '424242424242'`), count(`${table} WHERE discord_id = '535353535353'`)], [0, 1], table);
  }
  assert.deepEqual(raw.prepare('SELECT char_id FROM sea_captains ORDER BY char_id').all().map((row) => row.char_id), ['cs', 'cw2'], 'a ship not fighting goes; one mid-fight waits for its rival');
  assert.deepEqual(raw.prepare('SELECT char_id FROM sea_log').all().map((row) => row.char_id), ['cs'], 'and its log');
  assert.equal(count('pda_poll_votes WHERE poll_id = \'p1\''), 2, 'a vote stays, its account nameless');
  assert.deepEqual({ ...raw.prepare('SELECT discord_wares, rank_tiers FROM players WHERE id = ?').get(who.id) }, { discord_wares: '', rank_tiers: '' });
  assert.deepEqual({ ...raw.prepare('SELECT discord_wares, rank_tiers FROM players WHERE id = ?').get(stays.id) }, { discord_wares: 'hat', rank_tiers: 'market:2' });
});

test('PRIVACY erasure: a linked member\'s role is taken back while the link still says whose it is, and an account whose role Discord could not take back waits', async (t) => {
  const warned = [];
  t.mock.method(console, 'warn', (...words) => warned.push(words.join(' ')));
  const roles = { DISCORD_GUILD_ID: '900000000000000001', DISCORD_LINKED_ROLE: '900000000000000002', DISCORD_BOT_TOKEN: 'bot-token-kept-quiet' };
  const stood = await standService({ ...ON, ...roles });
  const raw = stood.env.DB._raw;
  // the clock the steps are given: past every request's days, and never back
  let at = 0;
  const tick = (more = 10) => (at = Math.max(at + more, nowS() + ERASE_GRACE_DAYS * 86400 + 1));
  let number = 0;
  const leaver = async () => {
    number += 1;
    const who = await stood.registered(`Leaver${number}`);
    raw.prepare('INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES (?, ?, ?, 1)').run(`4343434343${number + 10}`, who.id, `d${number}`);
    await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
    return who;
  };
  const held = (who) => [raw.prepare('SELECT handle FROM players WHERE id = ?').get(who.id).handle, raw.prepare('SELECT COUNT(*) AS n FROM discord_links WHERE player_id = ?').get(who.id).n];
  const answers = (status, seen = []) => async (url, init) => {
    seen.push([init.method, String(url).split('/members/')[1]]);
    if (status === 0) throw new Error('Discord could not be reached');
    return new Response(status === 204 ? null : '{}', { status });
  };

  // Discord is asked before the write that removes the link: at that moment the account is whole
  const first = await leaver();
  let whole = null;
  const looks = async (url, init) => {
    whole = held(first);
    return answers(204)(url, init);
  };
  assert.equal(await eraseStep({ db: stood.env.DB, nowS: tick() }, stood.env, looks), 1);
  assert.deepEqual([whole, held(first)], [['Leaver1', 1], [null, 0]]);

  // Discord could not take the ask: nothing is erased, and the account waits an hour for a later firing
  for (const status of [0, 429, 500, 503]) {
    const who = await leaver();
    const seen = [];
    const tried = tick();
    assert.equal(await eraseStep({ db: stood.env.DB, nowS: tried }, stood.env, answers(status, seen)), 0, String(status));
    assert.deepEqual([held(who), seen.length], [[who.handle, 1], 1], `${status}: the account is as it was`);
    assert.equal(await eraseStep({ db: stood.env.DB, nowS: tried + ERASE_RETRY_S - 1 }, stood.env, answers(204, seen)), 0, 'inside its wait it is not tried');
    assert.equal(seen.length, 1);
    // it holds up no other: an account with no link, due after it, is erased by the firing that finds this one waiting
    const other = await stood.registered(`Unlinked${status}`);
    await stood.call(DELETE_PATH, { password: 'a good long one' }, other.secret);
    assert.equal(await eraseStep({ db: stood.env.DB, nowS: tick(1) }, stood.env, answers(204, seen)), 1);
    assert.deepEqual([held(other)[0], seen.length], [null, 1]);
    assert.equal(await eraseStep({ db: stood.env.DB, nowS: tick(ERASE_RETRY_S) }, stood.env, answers(204, seen)), 1, 'an hour on it is tried again, and erased');
    assert.deepEqual([held(who), seen.length], [[null, 0], 2]);
  }

  // Discord refuses the bot, or the member is not on the server: the erasure does not wait on it
  for (const status of [401, 403, 404, 401]) {
    const who = await leaver();
    assert.equal(await eraseStep({ db: stood.env.DB, nowS: tick() }, stood.env, answers(status)), 1, String(status));
    assert.deepEqual(held(who), [null, 0]);
  }
  const said = warned.filter((line) => line.includes('DISCORD_LINKED_ROLE'));
  assert.equal(said.length, 1, 'a refusal of the bot is said once an isolate');
  assert.match(said[0], /answered 401/);
  assert.equal(warned.some((line) => line.includes('bot-token-kept-quiet')), false);

  // with no role to take back, Discord is not asked at all
  const plain = await standService(ON);
  const quiet = await plain.registered('NoRole');
  plain.env.DB._raw.prepare("INSERT INTO discord_links (discord_id, player_id, discord_name, linked_at) VALUES ('434343434399', ?, 'd', 1)").run(quiet.id);
  await plain.call(DELETE_PATH, { password: 'a good long one' }, quiet.secret);
  assert.equal(await eraseStep({ db: plain.env.DB, nowS: tick() }, plain.env, async () => { throw new Error('never asked'); }), 1);
});

test('PRIVACY erasure: an account whose step fails is tried again an hour on, not every firing, and holds up no other', async (t) => {
  t.mock.method(console, 'warn', () => {});
  const stood = await standService(ON);
  const raw = stood.env.DB._raw;
  const stuck = await stood.registered('Stuck');
  const fine = await stood.registered('Fine');
  const many = await stood.registered('Many');
  for (const who of [stuck, fine, many]) await stood.call(DELETE_PATH, { password: 'a good long one' }, who.secret);
  raw.prepare('UPDATE account_deletions SET due_at = due_at - 10 WHERE player_id = ?').run(stuck.id);
  for (let i = 0; i < ERASE_SAVES_A_FIRING * 2 + 1; i++) raw.prepare("INSERT INTO saves (player_id, character_id, save_name, character_name, bytes, shot_bytes, created_at, updated_at) VALUES (?, 'c1', ?, 'Zoe', 10, 0, 1, 1)").run(many.id, `save ${i}`);
  // the first in line cannot be erased: its last batch is refused each time
  raw.exec(`CREATE TRIGGER stuck_account BEFORE UPDATE OF handle ON players WHEN OLD.id = '${stuck.id}' BEGIN SELECT RAISE(ABORT, 'this row is stuck'); END`);
  const due = nowS() + ERASE_GRACE_DAYS * 86400 + 1;
  const real = stood.env.DB.prepare.bind(stood.env.DB);
  let asked = 0;
  stood.env.DB.prepare = (sql) => {
    asked += 1;
    return real(sql);
  };
  const step = async (at) => {
    asked = 0;
    const done = await eraseStep({ db: stood.env.DB, nowS: at }, stood.env).catch(() => 'failed');
    return [done, asked];
  };
  assert.equal((await step(due))[0], 'failed', 'the stuck account, first in line');
  assert.equal((await step(due + 120))[0], 1, 'the next firing goes on to the next account');
  // an account with many saves goes on firing after firing: a step that got through is not made to wait
  assert.deepEqual([(await step(due + 240))[0], (await step(due + 360))[0], (await step(due + 480))[0]], [0, 0, 1]);
  assert.equal(raw.prepare('SELECT handle FROM players WHERE id = ?').get(many.id).handle, null);
  // nothing is left but the stuck one: inside the hour a firing asks one read and no more
  assert.deepEqual(await step(due + 600), [0, 1]);
  assert.deepEqual(await step(due + ERASE_RETRY_S - 1), [0, 1]);
  assert.equal((await step(due + ERASE_RETRY_S))[0], 'failed', 'and an hour on it is tried again');
  raw.exec('DROP TRIGGER stuck_account');
  assert.deepEqual(await step(due + ERASE_RETRY_S + 120), [0, 1], 'still inside its wait');
  assert.equal((await step(due + ERASE_RETRY_S * 2))[0], 1, 'and once it can be erased, it is');
  // through the clock: a failed step is the firing's failure, and the firing after it is clean
  const again = await stood.registered('Stuck2');
  await stood.call(DELETE_PATH, { password: 'a good long one' }, again.secret);
  raw.exec(`CREATE TRIGGER stuck_again BEFORE UPDATE OF handle ON players WHEN OLD.id = '${again.id}' BEGIN SELECT RAISE(ABORT, 'this row is stuck'); END`);
  stood.env.DB.prepare = real;
  _resetSiteClockForTests();
  const later = due + ERASE_RETRY_S * 3;
  assert.equal((await runCron(stood.env, { cron: CRON_SITE, nowS: later }))[0].ok, false);
  assert.deepEqual((await runCron(stood.env, { cron: CRON_SITE, nowS: later + 120 })).map((job) => [job.ok, job.statements]), [[true, 1]]);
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
  const on = await standService({ ...ON, ...TOLD });
  _resetSiteClockForTests();
  assert.equal((await runCron(on.env, { cron: CRON_SITE, nowS: 1_800_000_000 }))[0].statements, 2, 'the untold appeals, and the due deletions');
  // the channel's switch on with no channel to tell: it reads as off, and asks nothing
  const half = await standService({ ...ON, APPEALS_DISCORD: 'on' });
  _resetSiteClockForTests();
  assert.equal((await runCron(half.env, { cron: CRON_SITE, nowS: 1_800_000_000 }))[0].statements, 1, 'the due deletions alone');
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
