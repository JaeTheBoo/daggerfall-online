// The staff panel's sign-in and its keys, where an answer can be lost or a key forgotten: an enrolment sent again
// burns no invite, a key that is somebody else's is said to be taken, a forgotten key is told so by its own word, and
// the panel's own tallies of its lists are counts alone, and every answer that carries a list is a read in the audit log.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standStaff, staffDeviceKey, STAFF_PASSWORD } from '../staffRig.mjs';
import { STAFF_STATUS } from '../../server-account/src/staff.js';

const invitesOf = (stood, handle) => stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_invites WHERE player_id = ?').get(stood.idOf(handle)).n;
const keysOf = (stood, handle) => stood.raw.prepare('SELECT id, revoked_at FROM staff_keys WHERE player_id = ? ORDER BY created_at, id').all(stood.idOf(handle));
const inviteFor = async (stood, handle) => (await stood.staff('/v1/staff/invite', { handle }, stood.chief.session)).body.invite;

test('STAFF-KEYS an enrolment whose answer was lost, sent again, opens its session on the key it made and burns no invite', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  // Asynian enrolled, and the answer never reached the browser. The key is the account's; the invite is spent.
  assert.equal(keysOf(stood, 'Asynian').length, 1);
  assert.equal(invitesOf(stood, 'Asynian'), 0);
  const spent = 'AAAA-BBBB-CCCC-DDDD';
  const again = await stood.staff('/v1/staff/enroll', { handle: 'Asynian', password: STAFF_PASSWORD, invite: spent, ...(await stood.asy.key.proof('enroll', 'Asynian')) });
  assert.equal(again.status, 200, 'the same browser, the same key, the invite long spent');
  assert.equal(again.body.keyId, stood.asy.keyId, 'the session is on the key the first enrolment made');
  assert.equal((await stood.staff('/v1/staff/me', {}, again.body.session)).status, 200);
  assert.equal(keysOf(stood, 'Asynian').length, 1, 'no second key');
  // an owner made a new invite meanwhile: the enrolment sent again leaves it whole
  const fresh = await inviteFor(stood, 'Asynian');
  const third = await stood.staff('/v1/staff/enroll', { handle: 'Asynian', password: STAFF_PASSWORD, invite: fresh, ...(await stood.asy.key.proof('enroll', 'Asynian')) });
  assert.equal(third.status, 200);
  assert.equal(invitesOf(stood, 'Asynian'), 1, 'the invite is not spent');
  assert.deepEqual(stood.audits('login').slice(-1).map((row) => [row.actor, row.key_id, row.detail]), [[stood.idOf('Asynian'), stood.asy.keyId, '{"door":"enroll"}']], 'written down as the sign-in it is');
  // it is a sign-in in every other way: the password, the key's signature, and a signature used once
  const proof = await stood.asy.key.proof('enroll', 'Asynian');
  assert.equal((await stood.staff('/v1/staff/enroll', { handle: 'Asynian', password: 'not the password', invite: fresh, ...proof })).body.error, 'staff-login');
  const stale = { ...proof, ts: proof.ts - 1000 };
  assert.equal((await stood.staff('/v1/staff/enroll', { handle: 'Asynian', password: STAFF_PASSWORD, invite: fresh, ...stale })).body.error, 'staff-login', 'a signature over another second');
  assert.equal((await stood.staff('/v1/staff/enroll', { handle: 'Asynian', password: STAFF_PASSWORD, invite: fresh, ...proof })).status, 200);
  assert.deepEqual(await stood.staff('/v1/staff/enroll', { handle: 'Asynian', password: STAFF_PASSWORD, invite: fresh, ...proof }), { status: 401, body: { error: 'staff-login' } }, 'the same signature twice');
  assert.equal(invitesOf(stood, 'Asynian'), 1);
});

test('STAFF-KEYS a key that is another account\'s, or one an owner has forgotten, enrols nobody: it is said to be taken, and the invite is kept', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  assert.deepEqual([STAFF_STATUS['key-taken'], STAFF_STATUS['staff-key']], [409, 401]);
  // Tabbyvish's browser sends Asynian's key: the signature is the key's own, over Tabbyvish's handle
  const invite = await inviteFor(stood, 'Tabbyvish');
  const theirs = await stood.staff('/v1/staff/enroll', { handle: 'Tabbyvish', password: STAFF_PASSWORD, invite, ...(await stood.asy.key.proof('enroll', 'Tabbyvish')) });
  assert.deepEqual(theirs, { status: 409, body: { error: 'key-taken' } });
  assert.equal(invitesOf(stood, 'Tabbyvish'), 1, 'the invite still stands');
  assert.equal(keysOf(stood, 'Tabbyvish').length, 1, 'and no key was made');
  assert.equal(stood.audits('login-refused').some((row) => row.detail === '{"why":"key-taken"}'), true, 'written down');
  // a forgotten key is taken too: it never comes back by the door it first came in
  stood.raw.prepare('UPDATE staff_keys SET revoked_at = 1 WHERE id = ?').run(stood.tab.keyId);
  const forgotten = await stood.staff('/v1/staff/enroll', { handle: 'Tabbyvish', password: STAFF_PASSWORD, invite, ...(await stood.tab.key.proof('enroll', 'Tabbyvish')) });
  assert.deepEqual(forgotten, { status: 409, body: { error: 'key-taken' } });
  assert.equal(invitesOf(stood, 'Tabbyvish'), 1);
  // the word is said only to one who has shown the password, the invite and the key's signature
  const proof = await stood.asy.key.proof('enroll', 'Tabbyvish');
  assert.equal((await stood.staff('/v1/staff/enroll', { handle: 'Tabbyvish', password: 'not the password', invite, ...proof })).body.error, 'staff-login');
  assert.equal((await stood.staff('/v1/staff/enroll', { handle: 'Tabbyvish', password: STAFF_PASSWORD, invite: 'AAAA-BBBB-CCCC-DDDD', ...(await stood.asy.key.proof('enroll', 'Tabbyvish')) })).body.error, 'staff-login', 'no invite, no word about the key');
  // and with a key of its own, the invite enrols the browser as ever
  const own = await staffDeviceKey();
  const made = await stood.staff('/v1/staff/enroll', { handle: 'Tabbyvish', password: STAFF_PASSWORD, invite, ...(await own.proof('enroll', 'Tabbyvish')) });
  assert.equal(made.status, 200);
  assert.equal(invitesOf(stood, 'Tabbyvish'), 0);
});

test('STAFF-KEYS a forgotten key is told so by its own word, to the browser that holds it, whatever the password', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const login = async (handle, password, key) => stood.staff('/v1/staff/login', { handle, password, ...(await key.proof('login', handle)) });
  assert.equal((await login('Asynian', STAFF_PASSWORD, stood.asy.key)).status, 200, 'a key in good standing signs in');
  stood.raw.prepare('UPDATE staff_keys SET revoked_at = 1 WHERE id = ?').run(stood.asy.keyId);
  const before = stood.audits('login-refused').length;
  // the right password and the wrong one get the same word: the word says nothing of the password
  assert.deepEqual(await login('Asynian', STAFF_PASSWORD, stood.asy.key), { status: 401, body: { error: 'staff-key' } });
  assert.deepEqual(await login('Asynian', 'not the password', stood.asy.key), { status: 401, body: { error: 'staff-key' } });
  assert.deepEqual(stood.audits('login-refused').slice(before).map((row) => row.detail), ['{"why":"key"}'], 'the try with the right password is written down, as any key refused');
  // it is said to the key's holder alone: no signature, no word
  const forged = { ...(await stood.asy.key.proof('login', 'Asynian')), sig: 'A'.repeat(86) };
  assert.deepEqual(await stood.staff('/v1/staff/login', { handle: 'Asynian', password: STAFF_PASSWORD, ...forged }), { status: 401, body: { error: 'staff-login' } });
  // a key the service never held, and another account's forgotten key, are the one word for every other refusal
  assert.equal((await login('Tabbyvish', STAFF_PASSWORD, await staffDeviceKey())).body.error, 'staff-login');
  assert.equal((await login('Tabbyvish', STAFF_PASSWORD, stood.asy.key)).body.error, 'staff-login', 'the forgotten key was never this account\'s');
  assert.equal((await login('Tabbyvish', STAFF_PASSWORD, stood.tab.key)).status, 200, 'and a key in good standing is untouched');
  // one who is no staff member learns nothing
  assert.equal((await login('Troll', STAFF_PASSWORD, stood.asy.key)).body.error, 'staff-login');
});

test('STAFF-KEYS the enrol door signs a known key in only as a sign-in would: by the key\'s own signature, an account not banned, and a config key the config still names', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  const sessions = () => stood.raw.prepare('SELECT COUNT(*) AS n FROM staff_sessions').get().n;
  const enrol = (handle, proof) => {
    stood.raw.prepare('DELETE FROM rate_limits').run();
    return stood.staff('/v1/staff/enroll', { handle, password: STAFF_PASSWORD, invite: 'AAAA-BBBB-CCCC-DDDD', ...proof });
  };
  const refusedAs = { status: 401, body: { error: 'staff-login' } };
  const before = sessions();
  // the right password and the key's public half, which is no secret: a newer second, and a signature nobody made
  const forged = { pub: stood.asy.key.pub, ts: Math.floor(Date.now() / 1000) + 5, sig: 'A'.repeat(86) };
  assert.deepEqual(await enrol('Asynian', forged), refusedAs);
  assert.equal(sessions(), before, 'the key\'s holder alone is signed in by it');
  assert.equal(stood.raw.prepare('SELECT last_ts FROM staff_keys WHERE id = ?').get(stood.asy.keyId).last_ts < forged.ts, true, 'and the forged second is not taken');
  // a banned member, the password and the key's signature both right
  stood.raw.prepare('UPDATE players SET banned_until = ? WHERE id = ?').run(Math.floor(Date.now() / 1000) + 3600, stood.idOf('Asynian'));
  assert.deepEqual(await enrol('Asynian', await stood.asy.key.proof('enroll', 'Asynian')), refusedAs);
  assert.equal(sessions(), before, 'a banned member opens no session');
  assert.equal(stood.audits('login-refused').at(-1).detail, '{"why":"banned"}', 'written down');
  stood.raw.prepare('UPDATE players SET banned_until = NULL WHERE id = ?').run(stood.idOf('Asynian'));
  assert.equal((await enrol('Asynian', await stood.asy.key.proof('enroll', 'Asynian'))).status, 200, 'the ban lifted, the same key signs in');
  // an owner's key from the config, once the config names it no more
  assert.equal(stood.raw.prepare('SELECT cfg FROM staff_keys WHERE player_id = ?').get(stood.idOf('SirMcMobdon')).cfg, 1);
  const named = stood.env.OWNER_KEYS;
  const held = sessions();
  stood.env.OWNER_KEYS = '';
  assert.deepEqual(await enrol('SirMcMobdon', await stood.chiefKey.proof('enroll', 'SirMcMobdon')), refusedAs);
  assert.equal(sessions(), held, 'a key the config dropped opens no session');
  stood.env.OWNER_KEYS = named;
  assert.equal((await enrol('SirMcMobdon', await stood.chiefKey.proof('enroll', 'SirMcMobdon'))).status, 200, 'named again, it signs in');
});

test('STAFF-KEYS the panel\'s tally of the reports is a count alone and no read; a list that is answered is audited, poll or not', async (t) => {
  const stood = await standStaff();
  t.after(stood.restore);
  // the bar's own ask, once a minute: the counts, nothing of any case, and no row
  for (let i = 0; i < 3; i++) {
    const tallied = await stood.staff('/v1/staff/cases', { poll: true, tally: true }, stood.asy.session);
    assert.deepEqual([tallied.status, Object.keys(tallied.body).sort()], [200, ['high', 'total']]);
  }
  assert.equal(stood.audits('cases-read').length, 0);
  // marking a request a poll hides nothing: an answer that carries the list is a read, written once in its ten minutes
  for (const [path, act, rows] of [['/v1/staff/cases', 'cases-read', 'cases'], ['/v1/staff/watch', 'watch-read', 'watch']]) {
    for (const body of [{ poll: true }, {}, { poll: false }, { tally: 'true' }]) {
      const read = await stood.staff(path, body, stood.asy.session);
      assert.ok(Array.isArray(read.body[rows]), `${path} ${JSON.stringify(body)}: the list is answered`);
    }
    assert.equal(stood.audits(act).length, 1, `${path}: its read is written`);
    assert.equal(stood.audits(act)[0].actor, stood.idOf('Asynian'));
    assert.equal((await stood.staff(path, { poll: true }, stood.tab.session)).status, 200);
    assert.equal(stood.audits(act).length, 2, `${path}: another member's read is its own row`);
  }
  const [tallied, read] = [await stood.staff('/v1/staff/cases', { tally: true }, stood.chief.session), await stood.staff('/v1/staff/cases', {}, stood.chief.session)];
  assert.deepEqual([tallied.body.total, tallied.body.high], [read.body.total, read.body.high], 'the tally is the read\'s own counts');
});
