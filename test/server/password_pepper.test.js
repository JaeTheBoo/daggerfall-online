// The secret over every password hash: sealed where one is set, untouched where none is, replaceable, and laid over
// the rows nobody has signed in to since.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import {
  usePeppers, readPepper, sealPassword, sealStored, verifyPassword, needsRehash, parseSealed, sealUnsealedRows, currentPepperKid,
  SEALED_ALG, PEPPER_MIN_CHARS, SEAL_PAGE, _resetPeppersForTests,
} from '../../server-account/src/passwordPepper.js';
import { hashPassword, verifyPassword as verifyPlain, parseStored, PBKDF2_ITERS } from '../../server-account/src/password.js';
import { STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';

const { subtle } = globalThis.crypto;
const rand = (bytes) => globalThis.crypto.getRandomValues(bytes);
const ONE = `p1:${'a'.repeat(PEPPER_MIN_CHARS)}`;
const TWO = `p2:${'b'.repeat(PEPPER_MIN_CHARS + 11)}`;
const FAST = 1000;
const stored = (raw, handle) => raw.prepare('SELECT password FROM players WHERE handle = ?').get(handle).password;

test('PEPPER a secret is named and long, or it is not one', () => {
  assert.deepEqual(readPepper(ONE), { kid: 'p1', secret: 'a'.repeat(PEPPER_MIN_CHARS) });
  assert.equal(readPepper(`p1:${'a'.repeat(PEPPER_MIN_CHARS - 1)}`), null, 'too short');
  assert.equal(readPepper('a'.repeat(64)), null, 'no name');
  assert.equal(readPepper(`P1:${'a'.repeat(40)}`), null, 'a name is lower case');
  assert.equal(readPepper(`toolongname:${'a'.repeat(40)}`), null);
  assert.equal(readPepper(undefined), null);
  assert.deepEqual(readPepper(`k:${'x:'.repeat(20)}`), { kid: 'k', secret: 'x:'.repeat(20) }, 'the secret may hold a colon');
  // white space round the value is not the secret's: a value pasted with its line's end is the same secret
  for (const pasted of [`${ONE}\n`, `${ONE} `, `  ${ONE}\r\n`, `\t${ONE}`]) assert.deepEqual(readPepper(pasted), readPepper(ONE), JSON.stringify(pasted));
  assert.equal(readPepper(`p1:${'a'.repeat(PEPPER_MIN_CHARS - 1)} `), null, 'and it does not count toward the length');
});

test('PEPPER a secret pasted with a trailing space opens the rows the bare secret sealed', async () => {
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: ONE });
  const sealed = await sealPassword('correct horse', { subtle, rand }, FAST);
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: `${ONE} \n` });
  assert.equal(currentPepperKid(), 'p1');
  assert.equal(await verifyPassword('correct horse', sealed, { subtle }), true, 'a line\'s end at deploy time locks nobody out');
  assert.equal(needsRehash(sealed, FAST), false);
});

test('PEPPER a name is used once: the old secret under the new one\'s name is refused aloud, and never read', async (t) => {
  const said = [];
  // the service's own lines alone: the runtime's first warning comes by the same door when this pin runs first
  t.mock.method(console, 'error', (...words) => words.join(' ').startsWith('[password]') && said.push(words.join(' ')));
  const again = `p1:${'c'.repeat(PEPPER_MIN_CHARS)}`;
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: ONE });
  const old = await sealPassword('correct horse', { subtle, rand }, FAST);
  // a rotation that kept the name: the rows sealed under the first secret would be checked against the second
  const reused = { PASSWORD_PEPPER: again, PASSWORD_PEPPER_OLD: ONE };
  usePeppers(reused);
  usePeppers(reused);
  assert.equal(said.length, 1, 'once an isolate');
  assert.match(said[0], /PASSWORD_PEPPER_OLD has the name of PASSWORD_PEPPER \("p1"\) and another secret/);
  for (const secret of ['a'.repeat(PEPPER_MIN_CHARS), 'c'.repeat(PEPPER_MIN_CHARS)]) assert.equal(said[0].includes(secret), false, 'neither secret is logged');
  assert.equal(currentPepperKid(), 'p1');
  assert.equal(await verifyPassword('correct horse', old, { subtle }), false, 'the old rows are shut, and the log says why');
  const fresh = await sealPassword('correct horse', { subtle, rand }, FAST);
  assert.equal(await verifyPassword('correct horse', fresh, { subtle }), true, 'a row sealed since opens');
  // the same value in both is no fault: the old one is simply the current one
  _resetPeppersForTests();
  said.length = 0;
  usePeppers({ PASSWORD_PEPPER: ONE, PASSWORD_PEPPER_OLD: `${ONE} ` });
  assert.equal(said.length, 0);
  assert.equal(await verifyPassword('correct horse', old, { subtle }), true);
  // the way to stop sealing: the secret moved to the old slot, none current. Every sealed row still opens.
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER_OLD: ONE });
  assert.equal(currentPepperKid(), null);
  assert.equal(await verifyPassword('correct horse', old, { subtle }), true);
  assert.equal(needsRehash(old, FAST), false, 'and none is written again, so none loses its seal');
  assert.equal(said.length, 0);
});

test('PEPPER with no secret set a hash is the plain one, and reads as it always did', async () => {
  _resetPeppersForTests();
  usePeppers({});
  assert.equal(currentPepperKid(), null);
  const hash = await sealPassword('correct horse', { subtle, rand }, FAST);
  assert.ok(parseStored(hash), 'the plain form');
  assert.equal(parseSealed(hash), null);
  assert.equal(await verifyPassword('correct horse', hash, { subtle }), true);
  assert.equal(await verifyPassword('wrong horse', hash, { subtle }), false);
  assert.equal(await verifyPassword('correct horse', null, { subtle }, FAST), false);
  assert.equal(needsRehash(hash, FAST), false);
  assert.equal(needsRehash(hash, FAST + 1), true, 'an older cost is stale, as ever');
  assert.equal(await sealStored(hash, subtle), hash, 'nothing to seal it under');
  assert.deepEqual(await sealUnsealedRows({ prepare() { throw new Error('never asked'); } }, subtle, 0), { sealed: 0, cursor: 0, done: true });
});

test('PEPPER with a secret a hash is sealed: its form names the secret, and it opens only with the password and the secret', async () => {
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: ONE });
  const hash = await sealPassword('correct horse', { subtle, rand }, FAST);
  const parts = hash.split('$');
  assert.deepEqual([parts.length, parts[0], parts[1], parts[2]], [5, SEALED_ALG, 'p1', String(FAST)]);
  assert.equal(parseStored(hash), null, 'not the plain form');
  assert.equal(await verifyPassword('correct horse', hash, { subtle }), true);
  assert.equal(await verifyPassword('wrong horse', hash, { subtle }), false);
  assert.equal(await verifyPlain('correct horse', hash, { subtle }, FAST), false, 'the plain check cannot open it');
  assert.equal(needsRehash(hash, FAST), false);
  // the seal is over the hash a plain row already holds: no password is needed to lay it
  const plain = await hashPassword('correct horse', { subtle, rand }, FAST);
  assert.equal(needsRehash(plain, FAST), true, 'an unsealed row is stale while a secret is set');
  const laid = await sealStored(plain, subtle);
  assert.equal(await verifyPassword('correct horse', laid, { subtle }), true);
  assert.equal(await sealStored(laid, subtle), laid, 'a sealed row is not sealed twice');
  // tampered rows open for nobody
  for (const bad of [hash.replace('$p1$', '$p9$'), `${hash}x`, hash.replace(SEALED_ALG, 'pbkdf2-sha256'), hash.split('$').slice(0, 4).join('$')])
    assert.equal(await verifyPassword('correct horse', bad, { subtle }, FAST), false, bad.slice(0, 30));
  // without the secret the row is shut, not open
  _resetPeppersForTests();
  usePeppers({});
  assert.equal(await verifyPassword('correct horse', hash, { subtle }), false);
  usePeppers({ PASSWORD_PEPPER: `p1:${'c'.repeat(PEPPER_MIN_CHARS)}` });
  assert.equal(await verifyPassword('correct horse', hash, { subtle }), false, 'another secret under the same name');
});

test('PEPPER a secret can be replaced: the old one still opens its rows, and they are stale until sealed under the new', async () => {
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: ONE });
  const old = await sealPassword('correct horse', { subtle, rand }, FAST);
  usePeppers({ PASSWORD_PEPPER: TWO, PASSWORD_PEPPER_OLD: ONE });
  assert.equal(currentPepperKid(), 'p2');
  assert.equal(await verifyPassword('correct horse', old, { subtle }), true);
  assert.equal(needsRehash(old, FAST), true);
  const fresh = await sealPassword('correct horse', { subtle, rand }, FAST);
  assert.equal(parseSealed(fresh).kid, 'p2');
  assert.equal(needsRehash(fresh, FAST), false);
  usePeppers({ PASSWORD_PEPPER: TWO });
  assert.equal(await verifyPassword('correct horse', old, { subtle }), false, 'the old secret dropped: its rows are shut');
  assert.equal(await verifyPassword('correct horse', fresh, { subtle }), true);
});

test('PEPPER a secret that is set and cannot be read is said aloud once, and takes no seal off a row', async (t) => {
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: ONE });
  const sealed = await sealPassword('correct horse', { subtle, rand }, FAST);
  const said = [];
  t.mock.method(console, 'error', (...words) => said.push(words.join(' ')));
  // a rotation gone wrong: the new secret too short to read, the old one still held
  const broken = { PASSWORD_PEPPER: 'p2:too-short', PASSWORD_PEPPER_OLD: ONE };
  usePeppers(broken);
  usePeppers(broken);
  assert.equal(said.length, 1, 'once an isolate');
  assert.match(said[0], /PASSWORD_PEPPER is set and cannot be read/);
  assert.equal(said[0].includes('too-short'), false, 'the secret itself is never logged');
  assert.equal(currentPepperKid(), null);
  assert.equal(await verifyPassword('correct horse', sealed, { subtle }), true, 'the old secret still opens its rows');
  assert.equal(needsRehash(sealed, FAST), false, 'written again now, the row would lose its seal');
  assert.equal(needsRehash(sealed, FAST * 2), false);
  usePeppers({ PASSWORD_PEPPER: 'P2:' + 'c'.repeat(PEPPER_MIN_CHARS) });
  assert.equal(said.length, 1, 'said once');
  _resetPeppersForTests();
  usePeppers({});
  assert.equal(said.length, 1, 'no secret set is no fault');
});

test('PEPPER the service: an account made under a secret is sealed, and every door that asks for the password opens', async () => {
  const stood = await standService({ PASSWORD_PEPPER: ONE });
  const raw = stood.env.DB._raw;
  const who = await stood.registered('Nystul');
  assert.equal(parseSealed(stored(raw, 'Nystul')).kid, 'p1');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Nystul', password: 'a good long one' })).status, 200);
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Nystul', password: 'not the one' })).status, 401);
  const changed = await stood.call('/v1/account/password', { oldPassword: 'a good long one', password: 'another long one' }, who.secret);
  assert.equal(changed.status, 200, JSON.stringify(changed.body));
  assert.equal(parseSealed(stored(raw, 'Nystul')).kid, 'p1');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Nystul', password: 'another long one' })).status, 200);
  const codes = await stood.call('/v1/account/recovery-codes', { password: 'another long one', code: 'AAAAA-AAAAA-AAAAA-AAAAA' }, who.secret);
  assert.equal(codes.status, 401, 'the password opened; the code did not');
  assert.equal(codes.body.error, 'bad-code');
});

test('PEPPER the service: a row from before the secret opens, and is sealed by its owner\'s next sign-in', async () => {
  const stood = await standService();
  const raw = stood.env.DB._raw;
  await stood.registered('Nystul');
  const plain = stored(raw, 'Nystul');
  assert.ok(parseStored(plain));
  stood.env.PASSWORD_PEPPER = ONE;
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Nystul', password: 'not the one' })).status, 401);
  assert.equal(stored(raw, 'Nystul'), plain, 'a wrong password seals nothing');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Nystul', password: 'a good long one' })).status, 200);
  assert.equal(parseSealed(stored(raw, 'Nystul')).kid, 'p1');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Nystul', password: 'a good long one' })).status, 200, 'and opens again');
  // replaced: sealed again under the new secret at the next sign-in
  stood.env.PASSWORD_PEPPER = TWO;
  stood.env.PASSWORD_PEPPER_OLD = ONE;
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Nystul', password: 'a good long one' })).status, 200);
  assert.equal(parseSealed(stored(raw, 'Nystul')).kid, 'p2');
});

test('PEPPER the service: a recovery code still opens an account, and its new password is sealed', async () => {
  const stood = await standService({ PASSWORD_PEPPER: ONE });
  const raw = stood.env.DB._raw;
  const guest = await stood.guest();
  const made = await stood.call('/v1/auth/register', { handle: 'Karolis', password: 'a good long one', set: true, terms: '2026-10-17', privacy: '2026-10-17' }, guest.secret);
  assert.equal(made.status, 200, JSON.stringify(made.body));
  const back = await stood.call('/v1/auth/recover', { handle: 'Karolis', code: made.body.recoveryCodes[0], password: 'a new long one', set: true });
  assert.equal(back.status, 200, JSON.stringify(back.body));
  assert.equal(parseSealed(stored(raw, 'Karolis')).kid, 'p1');
  assert.equal((await stood.call('/v1/auth/login', { handle: 'Karolis', password: 'a new long one' })).status, 200);
  assert.ok(String(raw.prepare('SELECT recovery_hash FROM players WHERE handle = ?').get('Karolis').recovery_hash).includes('pbkdf2-sha256$'), 'the codes are random, and are not sealed');
});

test('PEPPER the service: the staff panel\'s password step reads a sealed row', async () => {
  const stood = await standService({ PASSWORD_PEPPER: ONE, DEVELOPER_HANDLES: 'Boss', OWNER_HANDLES: 'Boss' });
  await stood.registered('Boss');
  const res = await stood.fetch('https://accounts.invalid/v1/staff/login', {
    method: 'POST', headers: { 'content-type': 'application/json', [STAFF_SESSION_HEADER]: '' },
    body: JSON.stringify({ handle: 'Boss', password: 'a good long one', pub: 'x', ts: 1, sig: 'y' }),
  });
  assert.equal(res.status, 401, 'no key was offered, so the door stays shut');
  const audit = stood.env.DB._raw.prepare("SELECT detail FROM staff_audit WHERE act = 'login-refused'").all();
  assert.equal(audit.length, 1, 'and the refusal is written down: the password was right and the key was not');
  assert.match(audit[0].detail, /"why":"key"/);
});

test('PEPPER the clock seals the rows nobody has signed in to: a page at a time, guarded, and done once', async () => {
  const stood = await standService();
  const raw = stood.env.DB._raw;
  for (const name of ['Aaa', 'Bbb', 'Ccc', 'Ddd', 'Eee']) await stood.registered(name);
  await stood.guest();
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: ONE });
  const before = stored(raw, 'Ccc');
  const first = await sealUnsealedRows(stood.env.DB, subtle, 0, 2);
  assert.deepEqual([first.sealed, first.done], [2, false]);
  const second = await sealUnsealedRows(stood.env.DB, subtle, first.cursor, 2);
  assert.deepEqual([second.sealed, second.done], [2, false]);
  const third = await sealUnsealedRows(stood.env.DB, subtle, second.cursor, 2);
  assert.deepEqual([third.sealed, third.done], [1, true], 'the guest holds no password and is passed over');
  assert.equal(raw.prepare("SELECT COUNT(*) AS n FROM players WHERE password LIKE 'pbkdf2-sha256-hmac$p1$%'").get().n, 5);
  assert.notEqual(stored(raw, 'Ccc'), before);
  assert.deepEqual(await sealUnsealedRows(stood.env.DB, subtle, 0, SEAL_PAGE), { sealed: 0, cursor: third.cursor, done: true }, 'a second pass finds nothing to do');
  stood.env.PASSWORD_PEPPER = ONE;
  for (const name of ['Aaa', 'Ccc', 'Eee']) assert.equal((await stood.call('/v1/auth/login', { handle: name, password: 'a good long one' })).status, 200, `${name} still signs in`);
  assert.ok(PBKDF2_ITERS > 0);
});

test('PEPPER the clock never overwrites a password that changed under it', async () => {
  const stood = await standService();
  const raw = stood.env.DB._raw;
  await stood.registered('Aaa');
  _resetPeppersForTests();
  usePeppers({ PASSWORD_PEPPER: ONE });
  const real = stood.env.DB;
  let swapped = false;
  const racing = {
    prepare(sql) {
      if (!swapped && sql.startsWith('UPDATE players SET password')) {
        swapped = true;
        raw.prepare("UPDATE players SET password = 'changed-meanwhile' WHERE handle = 'Aaa'").run();
      }
      return real.prepare(sql);
    },
  };
  const pass = await sealUnsealedRows(racing, subtle, 0, 10);
  assert.equal(pass.sealed, 0);
  assert.equal(stored(raw, 'Aaa'), 'changed-meanwhile');
});
