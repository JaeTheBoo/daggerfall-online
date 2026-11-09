// CUSTOMS IS CLOSED: no offline character comes online. The account service refuses the door ('customs-closed') before
// it reads the census or writes a row, and refuses a first save under a customs row; a character born online is not
// touched. A deployment opens customs only with REALM_CUSTOMS = 'open' (realm.js customsOpenOf), as the customs pins
// run it. The page offers no crossing: an offline character's button is dead and says why.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { freshSave } from '../realmSeat.mjs';
import { customsOpenOf, firstSaveRefusal } from '../../server-account/src/realm.js';
import { accountRefusalText, REFUSALS } from '../../src/net/accountClient.js';
import { bringOnlineButton, CUSTOMS_OPEN } from '../../src/ui/enhanced/bringOnlineButton.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { VAULT_KEY_HEADER, VAULT_CHECKOUT_PATH, VAULT_COMMIT_PATH } from '../../src/net/realm/vaultWire.js';

const ORIGIN = 'early-hero-offline-01';
const KEY = 'vault-key-for-the-pins';

test("customs opens only on the deployment's word: REALM_CUSTOMS 'open', and nothing else", () => {
  assert.equal(customsOpenOf({ REALM_CUSTOMS: 'open' }), true);
  for (const v of [undefined, null, '', 'Open', 'OPEN', ' open', '1', 'true', 'yes', true, 1]) {
    assert.equal(customsOpenOf({ REALM_CUSTOMS: v }), false, String(v));
  }
  assert.equal(customsOpenOf(undefined), false);
  assert.equal(customsOpenOf({}), false);
});

test('the door: closed, customs refuses a character the census counts, and spends and writes nothing', async () => {
  const s = await standService();
  const who = await s.registered('Returning');
  const raw = s.env.DB._raw;
  raw.prepare('INSERT INTO realm_census (player, char_id) VALUES (?, ?)').run(who.id, ORIGIN);
  const customs = () => s.call('/v1/realm/customs', { origin: ORIGIN, name: 'Hero', summary: { level: 3 } }, who.secret);
  const shut = await customs();
  assert.deepEqual([shut.status, shut.body], [403, { error: 'customs-closed' }]);
  assert.equal(raw.prepare('SELECT COUNT(*) AS n FROM realm_characters').get().n, 0, 'no realm character');
  const counted = raw.prepare('SELECT COUNT(*) AS n FROM realm_census WHERE player = ? AND char_id = ?');
  assert.equal(counted.get(who.id, ORIGIN).n, 1, 'the census as it was');
  assert.match(accountRefusalText('customs-closed'), /cannot come online/);
  assert.notEqual(accountRefusalText('customs-closed'), REFUSALS.server);
  s.env.REALM_CUSTOMS = 'open';
  assert.equal((await customs()).status, 200, 'opened, the same character comes in by the census');
});

test("the first save: closed, a customs row's is refused and its undo still gives back; a newborn's lands", async () => {
  const s = await standService({ REALM_CUSTOMS: 'open' });
  const who = await s.registered('Crosser');
  s.env.DB._raw.prepare('INSERT INTO realm_census (player, char_id) VALUES (?, ?)').run(who.id, ORIGIN);
  const came = await s.call('/v1/realm/customs', { origin: ORIGIN, name: 'Hero', summary: { level: 1 } }, who.secret);
  assert.equal(came.status, 200);
  delete s.env.REALM_CUSTOMS;
  const first = (id, lease, name) =>
    s.fetch(`https://accounts.invalid/v1/realm/${id}/data`, {
      method: 'PUT',
      headers: { authorization: `Bearer ${who.secret}`, 'x-realm-lease': lease, 'x-realm-seq': '1' },
      body: JSON.stringify(freshSave({ name, characterId: id })),
    });
  const landed = await first(came.body.id, came.body.lease, 'Hero');
  assert.deepEqual([landed.status, await landed.json()], [403, { error: 'customs-closed' }]);
  const undone = await s.call('/v1/realm/undo', { id: came.body.id }, who.secret);
  assert.equal(undone.status, 200, JSON.stringify(undone.body));
  const made = await s.call('/v1/realm/create', { name: 'Newborn' }, who.secret);
  assert.equal(made.status, 200);
  assert.equal((await first(made.body.id, made.body.lease, 'Newborn')).status, 200, 'born online, as ever');
});

test("the vault: closed, a character home commits no customs row's first save; opened, it lands", async () => {
  _resetVaultKey();
  const s = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure', REALM_CUSTOMS: 'open' });
  const pub = await globalThis.crypto.subtle.exportKey('raw', s.identityPublic);
  s.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(pub)).toString('base64url');
  const vault = async (path, body) => {
    const headers = { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY };
    const res = await s.fetch(`https://accounts.invalid${path}`, { method: 'POST', headers, body: JSON.stringify(body) });
    return (await res.json()).results?.[0] ?? null;
  };
  const who = await s.registered('Homebound');
  s.env.DB._raw.prepare('INSERT INTO realm_census (player, char_id) VALUES (?, ?)').run(who.id, ORIGIN);
  const came = await s.call('/v1/realm/customs', { origin: ORIGIN, name: 'Hero', summary: { level: 1 } }, who.secret);
  assert.equal(came.status, 200);
  delete s.env.REALM_CUSTOMS;
  const tok = (await s.call('/v1/auth/token', { character: came.body.id }, who.secret)).body.token;
  const res = await s.fetch(`https://accounts.invalid${VAULT_CHECKOUT_PATH}`, {
    method: 'POST',
    headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY },
    body: JSON.stringify({ tok, id: came.body.id }),
  });
  const out = await res.json();
  const entry = { player: out.player, id: out.id, lease: out.lease, epoch: out.epoch, seq: 1 };
  const commit = () => vault(VAULT_COMMIT_PATH, { entries: [{ ...entry, save: JSON.stringify(freshSave({ name: 'Hero', characterId: out.id })) }] });
  assert.equal((await commit()).error, 'customs-closed');
  s.env.REALM_CUSTOMS = 'open';
  assert.equal((await commit()).ok, true);
});

test("the first-save law: a customs row's save is 'customs-closed' unless customs is open; a newborn is no customs", () => {
  const text = JSON.stringify(freshSave({ name: 'Hero', characterId: 'r1' }));
  const row = { id: 'r1', origin_id: ORIGIN, summary: JSON.stringify({ level: 1 }) };
  assert.deepEqual(firstSaveRefusal(text, row), { error: 'customs-closed' });
  assert.deepEqual(firstSaveRefusal(text, row, { customsOpen: false }), { error: 'customs-closed' });
  assert.equal(firstSaveRefusal(text, row, { customsOpen: true }), null);
  assert.equal(firstSaveRefusal(text, { id: 'r1', origin_id: null }), null);
});

test("the page: an offline character's button is dead and says it plays offline only", () => {
  assert.equal(CUSTOMS_OPEN, false);
  const closed = { label: 'Offline only', offlineOnly: true };
  assert.deepEqual(bringOnlineButton({ testRoom: false }, { realmCopy: false }), closed);
  const open = { label: 'Bring online', offlineOnly: false };
  assert.deepEqual(bringOnlineButton({ testRoom: false }, { realmCopy: false, customsOpen: true }), open);
  const room = { label: 'Test Room: offline only', offlineOnly: true };
  assert.deepEqual(bringOnlineButton({ testRoom: true }, { realmCopy: false }), room, 'a Test Room keeps its own words');
  const copy = { label: 'Copied from online: offline only', offlineOnly: true };
  assert.deepEqual(bringOnlineButton({ testRoom: false }, { realmCopy: true }), copy, 'and a copy its own');
});
