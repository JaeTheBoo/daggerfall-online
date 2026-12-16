// A fall's snapshot (server-account/src/fallSnap.js): the home that holds a character files what it held when it fell
// in the open zone, and a killer's seizure takes the last roll's tenth from the lesser of that and the record. Driven
// through the real Worker over the real migrations.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { VAULT_FALL_PATH, FALL_SNAP_WINDOW_S, fallTotalsOf } from '../../server-account/src/fallSnap.js';
import { ROUTES } from '../../server-account/src/service.js';
import { standService } from '../accountDb.mjs';
import { recordOf } from '../realmSeat.mjs';
import { VAULT_KEY_HEADER, VAULT_CHECKOUT_PATH } from '../../src/net/realm/vaultWire.js';
import { mintWildReceipt, WILD_FALL_GRACE_S } from '../../src/net/wild/wildReceipt.js';
import { worldRoom } from '../../src/net/wire.js';
import { letterOfCredit } from '../../src/systems/inventory.js';
import '../../src/systems/item/itemLaw.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-pins';
const nowS = () => Math.floor(Date.now() / 1000);
const UID = '00000000000000c1';
const BAY = worldRoom(400, 120);
// a cell past the Iliac Bay: the open zone is Tamriel's
const FAR = worldRoom(2600, 1500);

/** A service where homes run; Riadne's character held by its home, Borin her killer. */
async function stood() {
  _resetVaultKey();
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure' });
  S.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  const vault = async (path, body, key = KEY) => {
    const res = await worker.fetch(
      new Request(`https://accounts.invalid${path}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', ...(key ? { [VAULT_KEY_HEADER]: key } : {}) },
        body: JSON.stringify(body),
      }),
      S.env,
    );
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  const ria = await S.seated('Riadne', {
    save: { name: 'Riadne', level: 9, goldPieces: 1000, items: [{ ...letterOfCredit(50_000), uid: UID }], wagonItems: [] },
  });
  const bo = await S.registered('Borin');
  const tok = (await S.call('/v1/auth/token', { character: ria.character, home: true }, ria.secret)).body.token;
  const out = (await vault(VAULT_CHECKOUT_PATH, { tok, id: ria.character })).body;
  assert.ok(out?.lease, 'the home checks her out');
  const file = (o = {}) => vault(VAULT_FALL_PATH, { id: out.id, lease: out.lease, epoch: out.epoch, at: nowS(), c: 0, p: 0, ...o });
  // the killer asks past the grace in which the fallen's own tab carries it
  const fallAt = nowS() - WILD_FALL_GRACE_S - 1;
  const seize = async (room = BAY) => {
    const receipt = await mintWildReceipt({ f: ria.id, c: ria.character, k: bo.id, r: '0123456789d1', w: -1 }, S.gatePriv, { subtle, nowS: fallAt });
    return S.call('/v1/wild/fall', { room, collect: 1, receipt }, bo.secret);
  };
  const rec = () => recordOf(S.env, ria.character);
  return { S, vault, out, file, fallAt, seize, rec };
}

test('fall snapshot: the door is the vault\'s - behind its key, and a route the service serves', async () => {
  const { vault, out } = await stood();
  assert.ok(ROUTES.has(VAULT_FALL_PATH));
  const body = { id: out.id, lease: out.lease, epoch: out.epoch, at: nowS(), c: 1, p: 1 };
  assert.equal((await vault(VAULT_FALL_PATH, body, null)).status, 404, 'no key');
  assert.equal((await vault(VAULT_FALL_PATH, body, 'not-the-key')).status, 404, 'the wrong key');
});

test('fall snapshot: its body is checked, it stands only on the checkout, and a fall is kept once', async () => {
  const { file, out, S, fallAt } = await stood();
  for (const bad of [{ id: 'r-not-an-id' }, { lease: 'x' }, { epoch: -1 }, { c: -5 }, { p: 1.5 }, { at: nowS() - 4000 }, { at: nowS() + 600 }]) {
    const r = await file(bad);
    assert.deepEqual([r.status, r.body.error], [400, 'body'], JSON.stringify(bad));
  }
  const other = await file({ lease: 'f'.repeat(32) });
  assert.deepEqual([other.status, other.body.error], [409, 'stale'], 'another lease');
  assert.equal((await file({ epoch: out.epoch + 1 })).body.error, 'stale', 'another epoch');
  assert.deepEqual((await file({ at: fallAt, c: 300, p: 20 })).body, { ok: true, kept: true });
  assert.deepEqual((await file({ at: fallAt, c: 900, p: 90 })).body, { ok: true, kept: false }, 'a second filing of the same fall');
  const rows = S.env.DB._raw.prepare('SELECT coin, paper FROM fall_snaps WHERE char_id = ?').all(out.id);
  assert.deepEqual(rows.map((r) => [r.coin, r.paper]), [[300, 20]], 'the first stands');
  S.env.DB._raw.prepare("UPDATE realm_characters SET lease_home = 0 WHERE id = ?").run(out.id);
  assert.equal((await file({ at: fallAt + 1 })).body.error, 'stale', 'a tab\'s lease is no home\'s');
});

test('fall snapshot: the home measures coin and the letters the roll may share', () => {
  const save = { goldPieces: 120.7, items: [{ ...letterOfCredit(500), uid: 'aa' }, { ...letterOfCredit(70), uid: 'bb', questItem: true }, { ...letterOfCredit(30) }] };
  assert.deepEqual(fallTotalsOf(save), { c: 120, p: 500 }, 'a quest letter, and one with no id, are no share');
  assert.deepEqual(fallTotalsOf(null), { c: 0, p: 0 });
});

test('fall snapshot: with none filed, a seizure takes the tenth of the record as before', async () => {
  const { seize, rec } = await stood();
  const r = await seize();
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual(r.body.gold, { purse: 1000, cart: 0, letters: { [UID]: 4100 } }, 'a tenth of 51,000');
  assert.deepEqual([rec().goldPieces, rec().items.map((it) => it.value)], [0, [45_900]]);
});

test('fall snapshot: a snapshot below the record takes the tenth of the lesser - past the Bay too', async () => {
  for (const room of [BAY, FAR]) {
    const { seize, rec, file, fallAt } = await stood();
    assert.equal((await file({ at: fallAt + 2, c: 200, p: 10_000 })).body.kept, true);
    const r = await seize(room);
    assert.equal(r.status, 200, JSON.stringify(r.body));
    assert.deepEqual(r.body.gold, { purse: 200, cart: 0, letters: { [UID]: 820 } }, `${room}: a tenth of 10,200, the purse first`);
    assert.deepEqual([rec().goldPieces, rec().items.map((it) => it.value)], [800, [49_180]], 'off the record');
  }
});

test('fall snapshot: a snapshot above the record never takes more than the record holds', async () => {
  const { seize, rec, file, fallAt } = await stood();
  await file({ at: fallAt, c: 900_000, p: 900_000 });
  const r = await seize();
  assert.deepEqual(r.body.gold, { purse: 1000, cart: 0, letters: { [UID]: 4100 } });
  assert.deepEqual([rec().goldPieces, rec().items.map((it) => it.value)], [0, [45_900]]);
});

test('fall snapshot: one outside the fall\'s window covers nothing', async () => {
  const { seize, file, fallAt } = await stood();
  await file({ at: fallAt - FALL_SNAP_WINDOW_S - 1, c: 0, p: 0 });
  const r = await seize();
  assert.deepEqual(r.body.gold, { purse: 1000, cart: 0, letters: { [UID]: 4100 } }, 'the record\'s tenth, as with none');
});
