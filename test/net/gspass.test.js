// The relay's pass for a game server seat (src/net/gsPass.js) and the game server's reader of it
// (game-server/src/seatPass.js): a pass names a relay id only for the account, character and room it was sealed for,
// until it expires, under the key it was sealed with.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { importGsPassKey, sealGsPass, openGsPass, gsPassOf, GS_PASS_FIELD, GS_PASS_MAX } from '../../src/net/gsPass.js';
import { seatPassOf, SPENT_MAX } from '../../game-server/src/seatPass.js';

const SECRET = 'a1'.repeat(32);
const OTHER = 'b2'.repeat(32);
const NOW = 1_800_000_000;
const ROOM = 'dungeon:m131233';
const SEAT = { s: 'acct-one', ci: 'rc000001', room: ROOM, nowS: NOW };
const sealed = async (secret = SECRET, more = {}) => sealGsPass(await importGsPassKey(secret), { s: 'acct-one', ci: 'rc000001', room: ROOM, id: 'relay0001', e: NOW + 60, ...more });
/** A token's signature as a minter writes it: 64 bytes, 86 characters. */
const sigOf = (n) => {
  const bytes = Buffer.alloc(64);
  bytes.writeUInt32BE(n);
  return bytes.toString('base64url');
};
/** The same signature spelled another way: its last character's dropped bits set. */
const respelt = (sig) => sig.slice(0, -1) + { A: 'B', Q: 'R', g: 'h', w: 'x' }[sig.at(-1)];

test('gs pass: a pass opens to its relay id for the account, character and room it was sealed for', async () => {
  const key = await importGsPassKey(SECRET);
  const pass = await sealed();
  assert.equal(await openGsPass(key, pass, SEAT), 'relay0001');
  assert.ok(pass.length < GS_PASS_MAX, 'well inside the reader\'s bound');
  const noChar = await sealed(SECRET, { ci: null });
  assert.equal(await openGsPass(key, noChar, { ...SEAT, ci: null }), 'relay0001', 'a token with no realm character');
  assert.equal(await openGsPass(key, noChar, { ...SEAT, ci: undefined }), 'relay0001', 'none and null are one');
});

test('gs pass: another account, character, room or key, or a pass past its time, names nobody', async () => {
  const key = await importGsPassKey(SECRET);
  const pass = await sealed();
  assert.equal(await openGsPass(key, pass, { ...SEAT, s: 'acct-two' }), null, 'another account');
  assert.equal(await openGsPass(key, pass, { ...SEAT, ci: 'rc000002' }), null, 'another character');
  assert.equal(await openGsPass(key, pass, { ...SEAT, ci: null }), null, 'no character');
  assert.equal(await openGsPass(key, pass, { ...SEAT, room: 'dungeon:m131234' }), null, 'another room');
  assert.equal(await openGsPass(key, pass, { ...SEAT, nowS: NOW + 60 }), null, 'at its expiry');
  assert.equal(await openGsPass(key, pass, { ...SEAT, nowS: NOW + 59 }), 'relay0001', 'a second before it');
  assert.equal(await openGsPass(await importGsPassKey(OTHER), pass, SEAT), null, 'sealed under another key');
  assert.equal(await openGsPass(null, pass, SEAT), null, 'no key reads no pass');
});

test('gs pass: a changed body or seal, or text that is no pass, names nobody', async () => {
  const key = await importGsPassKey(SECRET);
  const pass = await sealed();
  const [body, sig] = pass.split('.');
  const flip = (s, i) => s.slice(0, i) + (s[i] === 'A' ? 'B' : 'A') + s.slice(i + 1);
  // The body says another id, under the old seal.
  const forged = Buffer.from(JSON.stringify(['acct-one', 'rc000001', ROOM, 'relay0002', NOW + 60])).toString('base64url');
  for (const bad of [`${forged}.${sig}`, `${flip(body, 3)}.${sig}`, `${body}.${flip(sig, 5)}`, `${body}.${sig.slice(1)}`, `${body}.`, `.${sig}`, body, `${body}.${sig}.x`, `${body}.${sig}=`, `${body}+.${sig}`, '', 7, null, undefined, { pass }, 'x'.repeat(GS_PASS_MAX + 1)]) {
    assert.equal(await openGsPass(key, bad, SEAT), null, String(bad).slice(0, 40));
  }
  // A body the relay sealed that holds no pass's fields names nobody either.
  const seal = async (fields) => {
    const b = Buffer.from(JSON.stringify(fields)).toString('base64url');
    const s = Buffer.from(await crypto.subtle.sign('HMAC', key, new TextEncoder().encode(b))).toString('base64url');
    return `${b}.${s}`;
  };
  for (const fields of [['acct-one', 'rc000001', ROOM, 'relay0001'], ['acct-one', 'rc000001', ROOM, 'relay0001', NOW + 60, 1], ['acct-one', 'rc000001', ROOM, 'no id', NOW + 60], ['acct-one', 'rc000001', ROOM, 'relay0001', NOW + 60.5], { s: 'acct-one' }]) {
    assert.equal(await openGsPass(key, await seal(fields), SEAT), null, JSON.stringify(fields));
  }
  assert.equal(await openGsPass(key, await seal(['acct-one', 'rc000001', ROOM, 'relay0001', NOW + 60]), SEAT), 'relay0001', 'the same fields sealed by hand');
});

test('gs pass: the key is 32 bytes as hex, or there is none', async () => {
  for (const bad of [undefined, null, '', 'a1', 'a1'.repeat(31), 'a1'.repeat(33), 'g1'.repeat(32), 7, { SECRET }]) assert.equal(await importGsPassKey(bad), null, String(bad));
  assert.ok(await importGsPassKey(SECRET.toUpperCase()), 'either case');
  assert.ok(await importGsPassKey(` ${SECRET}\n`), 'a line\'s ends trimmed');
  const upper = await importGsPassKey(SECRET.toUpperCase());
  assert.equal(await openGsPass(upper, await sealed(), SEAT), 'relay0001', 'the same key in either case');
});

test('gs pass: the page keeps a welcome\'s pass with its room, and nothing that is no pass', () => {
  assert.deepEqual(gsPassOf({ t: 'welcome', [GS_PASS_FIELD]: 'abc.def' }, ROOM), { room: ROOM, pass: 'abc.def' });
  for (const w of [{ t: 'welcome' }, { [GS_PASS_FIELD]: 7 }, { [GS_PASS_FIELD]: 'x'.repeat(GS_PASS_MAX + 1) }, null, undefined]) assert.equal(gsPassOf(w, ROOM), null);
  assert.equal(gsPassOf({ [GS_PASS_FIELD]: 'abc.def' }, null), null, 'no room, no pass');
});

test('seat pass: no secret reads nothing; a malformed one stops the start', async () => {
  assert.equal(await seatPassOf(undefined), null);
  assert.equal(await seatPassOf(''), null);
  await assert.rejects(seatPassOf('not a key'), /GS_PASS_KEY/);
  const reader = await seatPassOf(SECRET);
  assert.equal(await reader.open(await sealed(), { s: 'acct-one', ci: 'rc000001' }, ROOM, NOW), 'relay0001');
  assert.equal(await reader.open(await sealed(), { s: 'acct-one' }, ROOM, NOW), null, 'the token\'s character is part of it');
});

test('seat pass: a token opens one seat until it dies, and the oldest goes past the bound', async () => {
  const reader = await seatPassOf(SECRET);
  const [a, b] = [sigOf(1), sigOf(2)];
  assert.equal(reader.spend(`v1.body.${a}`, NOW + 300, NOW), true);
  assert.equal(reader.spend(`v1.body.${a}`, NOW + 300, NOW + 1), false, 'shown again');
  assert.equal(reader.spend(`v1.other.${a}`, NOW + 300, NOW + 1), false, "the signature is the token's own part");
  assert.notEqual(respelt(a), a);
  assert.deepEqual(Buffer.from(respelt(a), 'base64url'), Buffer.from(a, 'base64url'));
  assert.equal(reader.spend(`v1.body.${respelt(a)}`, NOW + 300, NOW + 1), false, 'the same signature spelled another way');
  assert.equal(reader.spend(`v1.body.${b}`, NOW + 300, NOW + 1), true, 'another token');
  assert.equal(reader.spend(`v1.body.${a}`, NOW + 300, NOW + 300), true, 'remembered only while it lives');

  const full = await seatPassOf(SECRET);
  for (let i = 0; i < SPENT_MAX; i++) full.spend(`v1.b.${sigOf(i)}`, NOW + 300, NOW);
  assert.equal(full.spend(`v1.b.${sigOf(0)}`, NOW + 300, NOW), false, 'full, and the oldest still held');
  assert.equal(full.spend(`v1.b.${sigOf(SPENT_MAX)}`, NOW + 300, NOW), true);
  assert.equal(full.spend(`v1.b.${sigOf(0)}`, NOW + 300, NOW), true, 'the oldest went to make room');
  assert.equal(full.spend(`v1.b.${sigOf(SPENT_MAX - 1)}`, NOW + 300, NOW), false, 'the newest stays');
});
