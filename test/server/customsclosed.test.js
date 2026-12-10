// CUSTOMS IS CLOSED: no offline character comes online. The account service refuses the door ('customs-closed') before
// it reads the census or writes a row, and refuses a first save under a customs row; a character born online is not
// touched. A deployment opens customs only with REALM_CUSTOMS = 'open' (realm.js customsOpenOf), as the customs pins
// run it. The page offers no crossing: an offline character's button is dead and says why.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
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

test("the pass: closed, a developer's grant is refused and writes no pass; a revoke still takes one back", async () => {
  const s = await standService({ DEVELOPER_HANDLES: 'MacDev' });
  const dev = await s.registered('MacDev');
  const who = await s.registered('Stranded');
  const passes = () => s.env.DB._raw.prepare('SELECT COUNT(*) AS n FROM realm_passes WHERE player = ?').get(who.id).n;
  const grant = (body, by = dev) => s.call('/v1/mod/customs-pass', body, by.secret);
  assert.deepEqual((await grant({ name: 'Stranded' }, who)).body, { error: 'not-developer' }, 'a player is no developer');
  const shut = await grant({ name: 'Stranded' });
  assert.deepEqual([shut.status, shut.body], [403, { error: 'customs-closed' }]);
  assert.equal(passes(), 0, 'no pass written');
  s.env.REALM_CUSTOMS = 'open';
  assert.equal((await grant({ name: 'Stranded' })).body.changed, true, 'opened, the grant lands');
  delete s.env.REALM_CUSTOMS;
  const back = await grant({ name: 'Stranded', revoke: true });
  assert.deepEqual([back.status, back.body.open, back.body.changed], [200, false, true], 'closed, a revoke still lands');
  assert.equal(passes(), 0);
});

test("the first save: closed, a customs row's is refused and its undo still gives back; a newborn's lands", async () => {
  const s = await standService({ REALM_CUSTOMS: 'open' });
  const who = await s.registered('Crosser');
  const raw = s.env.DB._raw;
  raw.prepare('INSERT INTO realm_census (player, char_id) VALUES (?, ?)').run(who.id, ORIGIN);
  raw
    .prepare(
      "INSERT INTO homes (map_id, building_key, player, char_id, owner_name, region, entry, price, bought_at) VALUES (1, 2, ?, ?, 'Hero', 17, 'private', 1000, 1)",
    )
    .run(who.id, ORIGIN);
  raw
    .prepare(
      "INSERT INTO guilds (id, name, name_key, tag, ranks, treasury, founded_at) VALUES ('g1', 'The Order', 'the order', 'ORD', '[]', 0, 1)",
    )
    .run();
  raw
    .prepare("INSERT INTO guild_members (player, char_id, guild_id, rank, name, joined_at) VALUES (?, ?, 'g1', 5, 'Hero', 1)")
    .run(who.id, ORIGIN);
  /** Where the census row, the home and the guild place stand now. */
  const standing = () => [
    raw.prepare('SELECT spent FROM realm_census WHERE player = ? AND char_id = ?').get(who.id, ORIGIN)?.spent,
    raw.prepare('SELECT char_id FROM homes WHERE player = ?').get(who.id)?.char_id,
    raw.prepare('SELECT char_id FROM guild_members WHERE player = ?').get(who.id)?.char_id,
  ];
  const came = await s.call('/v1/realm/customs', { origin: ORIGIN, name: 'Hero', summary: { level: 1 } }, who.secret);
  assert.equal(came.status, 200);
  assert.deepEqual(standing(), [1, came.body.id, came.body.id], 'customs spent the census and carried the home and guild place');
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
  assert.deepEqual(standing(), [0, ORIGIN, ORIGIN], 'the census row, the home and the guild place come back');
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
  const tok = (await s.call('/v1/auth/token', { character: came.body.id, home: true }, who.secret)).body.token;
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

test("the page's five switches: while customs is closed, each says the closed words, never a way in", () => {
  const menu = readFileSync(new URL('../../src/ui/enhanced/enhancedMenu.js', import.meta.url), 'utf8');
  const q = String.raw`'(?:[^'\\]|\\.)*'`;
  const named = String.raw`, \{ name: row\.name \}`;
  const call = (key, more = '') => String.raw`t\('${key.replaceAll('.', '\\.')}', ${q}${more}\)`;
  const sites = [
    ['no saves', String.raw`CUSTOMS_OPEN \? ${call('menu.online.noSaves')} : ${call('menu.online.closed')}`],
    ['the heading', String.raw`CUSTOMS_OPEN \? el\('h4', null, ${call('menu.online.bringHeading')}\) : el\('p', 'meta', ${call('menu.online.closed')}\)`],
    ['the undo ask', String.raw`\(CUSTOMS_OPEN \? ${call('menu.realm.undoBody', named)} : ${call('menu.realm.undoBodyClosed', named)}\)`],
    ['the undo done', String.raw`\[CUSTOMS_OPEN \? ${call('menu.realm.undone', named)} : ${call('menu.realm.undoneClosed', named)}\]`],
    ['no online characters', String.raw`CUSTOMS_OPEN \? ${call('menu.realm.none')} : ${call('menu.realm.noneClosed')}`],
  ];
  for (const [what, src] of sites) assert.equal(menu.match(new RegExp(src, 'g'))?.length, 1, what);
  const closed = (key) => menu.match(new RegExp(String.raw`t\('${key.replaceAll('.', '\\.')}', '((?:[^'\\]|\\.)*)'`))?.[1];
  assert.equal(closed('menu.online.closed'), 'Offline characters cannot come online. Make a new online character instead.');
  for (const key of ['menu.realm.undoBodyClosed', 'menu.realm.undoneClosed', 'menu.realm.noneClosed']) {
    assert.ok(closed(key), key);
    assert.doesNotMatch(closed(key), /bring|Bring/, `${key} offers no way in`);
  }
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
