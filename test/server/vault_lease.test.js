// The vault (server-account/src/vault.js): a character home checks a character out with its player's token, commits it
// under the lease and epoch the checkout gave, many characters to a request, and gives it back. Driven through the real
// Worker over the real migrations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { standService } from '../accountDb.mjs';
import { freshSave, realmJoinAt, recordOf } from '../realmSeat.mjs';
import {
  VAULT_KEY_HEADER,
  VAULT_CHECKOUT_PATH,
  VAULT_COMMIT_PATH,
  VAULT_RELEASE_PATH,
  VAULT_PEEK_PATH,
  VAULT_GROUP_MAX,
} from '../../src/net/realm/vaultWire.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-pins';

async function stood() {
  _resetVaultKey();
  // these pins walk a tab's join, which the homes' door lets through only under measure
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
  const player = async (handle, save = null) => {
    const who = await S.seated(handle, { save });
    const tok = async () => (await S.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
    return { ...who, tok };
  };
  const row = (id) => S.env.DB._raw.prepare('SELECT seq, lease, lease_epoch, judged_seq FROM realm_characters WHERE id = ?').get(id);
  return { S, vault, player, row };
}

const entryOf = (out, save, seq = out.seq + 1) => ({
  player: out.player, id: out.id, lease: out.lease, epoch: out.epoch, seq, save: JSON.stringify(save),
});

test('vault: off without its key - every route answers 404, and a wrong key is no key', async () => {
  const { S, vault, player } = await stood();
  const a = await player('Aldric');
  for (const path of [VAULT_CHECKOUT_PATH, VAULT_COMMIT_PATH, VAULT_RELEASE_PATH]) {
    assert.equal((await vault(path, {}, null)).status, 404, `${path} with no key`);
    assert.equal((await vault(path, {}, 'not-the-key')).status, 404, `${path} with the wrong key`);
  }
  delete S.env.VAULT_KEY;
  assert.equal((await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).status, 404, 'a service without the key');
});

test('vault: a checkout takes the character as a join does - a new lease and the next epoch - and hands over its save', async () => {
  const { vault, player, row } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 90 }));
  const before = row(a.character);
  const out = await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character });
  assert.equal(out.status, 200);
  assert.equal(out.body.id, a.character);
  assert.equal(out.body.player, a.id);
  assert.equal(out.body.seq, 1);
  assert.equal(out.body.epoch, before.lease_epoch + 1, 'a checkout counts the epoch up');
  assert.notEqual(out.body.lease, before.lease, 'and mints a lease of its own');
  assert.equal(JSON.parse(out.body.save).goldPieces, 90);
  assert.equal(row(a.character).lease, out.body.lease);
});

test('vault: a checkout needs a token for that very character - another character, a forged token or none is refused', async () => {
  const { vault, player } = await stood();
  const a = await player('Aldric');
  const b = await player('Brenna');
  assert.equal((await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: b.character })).status, 404, "another's character");
  assert.equal((await vault(VAULT_CHECKOUT_PATH, { tok: `${await a.tok()}x`, id: a.character })).status, 401, 'a forged token');
  assert.equal((await vault(VAULT_CHECKOUT_PATH, { id: a.character })).status, 400, 'no token');
});

test('vault: a commit is a checkpoint - it lands at the next sequence under the checkout, and the judge reads it', async () => {
  const { S, vault, player, row } = await stood();
  const a = await player('Aldric');
  const out = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
  const r = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(out, freshSave({ name: 'Aldric', goldPieces: 110 }))] });
  assert.equal(r.status, 200);
  assert.deepEqual(r.body.results.map((x) => [x.id, x.ok, x.seq, x.tradeHeld]), [[a.character, true, 2, null]]);
  assert.deepEqual(r.body.results[0].locked, []);
  assert.equal(row(a.character).seq, 2);
  assert.equal(row(a.character).judged_seq, 2, 'the verdict landed with the save');
  assert.equal(recordOf(S.env, a.character).goldPieces, 110);
  const again = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(out, freshSave({ goldPieces: 120 }), 2)] });
  assert.deepEqual([again.body.results[0].error, again.body.results[0].seq], ['seq', 2], 'not the next one: the vault says its own');
});

test('vault: a newer checkout fences the older - a tab\'s join or a second checkout leaves the home\'s commit stale', async () => {
  const { S, vault, player, row } = await stood();
  const a = await player('Aldric');
  const first = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
  await realmJoinAt(S.env, a.secret, a.character);
  assert.equal(row(a.character).lease_epoch, first.epoch + 1, 'a join counts the epoch up too');
  const late = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(first, freshSave({ goldPieces: 5 }))] });
  assert.equal(late.body.results[0].error, 'stale');
  const second = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
  assert.equal(second.epoch, first.epoch + 2);
  // the old lease with the new epoch is no checkout either
  const forged = await vault(VAULT_COMMIT_PATH, { entries: [{ ...entryOf(first, freshSave()), epoch: second.epoch }] });
  assert.equal(forged.body.results[0].error, 'stale');
  assert.equal(row(a.character).seq, 1, 'nothing landed');
  const ok = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(second, freshSave({ goldPieces: 7 }))] });
  assert.equal(ok.body.results[0].ok, true);
});

test('vault: many characters commit in one request; one refused leaves the others landed', async () => {
  const { vault, player, row } = await stood();
  const names = ['Aldric', 'Brenna', 'Corwin', 'Daria'];
  const outs = [];
  for (const n of names) {
    const p = await player(n);
    outs.push((await vault(VAULT_CHECKOUT_PATH, { tok: await p.tok(), id: p.character })).body);
  }
  const all = await vault(VAULT_COMMIT_PATH, { entries: outs.map((o) => entryOf(o, freshSave({ goldPieces: 101 }))) });
  assert.deepEqual(all.body.results.map((x) => x.ok), [true, true, true, true]);
  for (const o of outs) assert.equal(row(o.id).seq, 2);
  // the third's sequence is wrong: the group's batch would not land whole, so each lands alone
  const mixed = outs.map((o, i) => entryOf(o, freshSave({ goldPieces: 102 }), i === 2 ? 9 : 3));
  const r = await vault(VAULT_COMMIT_PATH, { entries: mixed });
  assert.deepEqual(r.body.results.map((x) => x.ok ?? x.error), [true, true, 'seq', true]);
  assert.deepEqual(outs.map((o) => row(o.id).seq), [3, 3, 2, 3]);
});

test('vault: a join between the group\'s read and its write refuses the group\'s batch - each other entry then lands alone', async () => {
  const { S, vault, player, row } = await stood();
  const outs = [];

  for (const n of ['Aldric', 'Brenna', 'Corwin']) {
    const p = await player(n);

    outs.push((await vault(VAULT_CHECKOUT_PATH, { tok: await p.tok(), id: p.character })).body);
  }
  const db = S.env.DB;
  const batch = db.batch.bind(db);
  let calls = 0;
  db.batch = async (list) => {
    // the second batch is the group's write: Brenna's tab joins just before it
    if (++calls === 2) db._raw.prepare("UPDATE realm_characters SET lease = ?, lease_epoch = lease_epoch + 1 WHERE id = ?").run('f'.repeat(32), outs[1].id);
    return batch(list);
  };
  const r = await vault(VAULT_COMMIT_PATH, { entries: outs.map((o) => entryOf(o, freshSave({ goldPieces: 103 }))) });
  db.batch = batch;
  assert.deepEqual(r.body.results.map((x) => x.ok ?? x.error), [true, 'stale', true]);
  assert.deepEqual(outs.map((o) => row(o.id).seq), [2, 1, 2]);
  const objects = [...S.env.SAVES._map.keys()].filter((k) => k.includes(outs[1].id));
  assert.equal(objects.length, 1, "the refused one's object is dropped; its first save stands");
});

test('vault: a commit refuses a request whole only when it is no group - none, too many; a character twice or a bad entry is refused alone', async () => {
  const { vault, player, row } = await stood();
  const a = await player('Aldric');
  const out = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
  const e = entryOf(out, freshSave());
  assert.equal((await vault(VAULT_COMMIT_PATH, { entries: [] })).status, 400);
  assert.equal((await vault(VAULT_COMMIT_PATH, { entries: Array(VAULT_GROUP_MAX + 1).fill(e) })).status, 400);
  for (const entries of [[e, e], [{ ...e, epoch: -1 }], [{ ...e, save: '' }]]) {
    const r = await vault(VAULT_COMMIT_PATH, { entries });
    assert.equal(r.status, 200);
    assert.deepEqual(r.body.results, entries.map(() => ({ id: a.character, error: 'body' })));
  }
  assert.equal(row(a.character).seq, out.seq, 'nothing landed');
});

test('vault: a release gives the lease up under the checkout that holds it, and a commit after it is stale', async () => {
  const { vault, player, row } = await stood();
  const a = await player('Aldric');
  const out = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
  const at = { player: out.player, id: out.id, lease: out.lease };
  assert.deepEqual((await vault(VAULT_RELEASE_PATH, { ...at, epoch: out.epoch + 1 })).body, { ok: true, released: false });
  assert.deepEqual((await vault(VAULT_RELEASE_PATH, { ...at, epoch: out.epoch })).body, { ok: true, released: true });
  assert.equal(row(a.character).lease, null);
  const late = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(out, freshSave())] });
  assert.equal(late.body.results[0].error, 'stale');
});

/** A tab's plain checkpoint, as the page's realmPut sends it. */
const plainPut = (S, who, lease, seq, save) =>
  worker.fetch(
    new Request(`https://accounts.invalid/v1/realm/${who.character}/data`, {
      method: 'PUT',
      headers: { authorization: `Bearer ${who.secret}`, 'x-realm-lease': lease, 'x-realm-seq': String(seq) },
      body: JSON.stringify(save),
    }),
    S.env,
  );
const die = (S, who, lease, hold) =>
  S.call('/v1/realm/die', { id: who.character, lease, ...(hold ? { hold: true } : {}) }, who.secret);

test('vault: a checkout marks its lease a home\'s - a plain checkpoint under it is refused `home`, and a tab\'s join mints a lease without the mark (mutants: the mark unset; the refusal gone; the mark kept by a join)', async () => {
  const { S, vault, player, row } = await stood();
  const a = await player('Aldric');
  const out = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
  const refused = await plainPut(S, a, out.lease, out.seq + 1, freshSave({ name: 'Aldric', goldPieces: 5000 }));
  assert.deepEqual([refused.status, (await refused.json()).error], [409, 'home']);
  assert.equal(row(a.character).seq, out.seq, 'nothing landed');
  const c = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(out, freshSave({ name: 'Aldric', goldPieces: 60 }))] });
  assert.equal(c.body.results[0].ok, true, 'the home commits under the same lease');
  const tab = await realmJoinAt(S.env, a.secret, a.character);
  const landed = await plainPut(S, a, tab.lease, tab.seq + 1, freshSave({ name: 'Aldric', goldPieces: 61 }));
  assert.equal(landed.status, 200, "a tab's own lease checkpoints as it always did");
});

test('vault: a peek reads the record under the checkout - the act\'s change, a death held for a Resurrect, a tombstone, a newer join (mutants: the epoch unasked; a held death read as lost)', async () => {
  const { S, vault, player } = await stood();
  const a = await player('Aldric', freshSave({ name: 'Aldric', goldPieces: 40 }));
  const out = (await vault(VAULT_CHECKOUT_PATH, { tok: await a.tok(), id: a.character })).body;
  const at = { player: out.player, id: out.id, lease: out.lease, epoch: out.epoch };
  await vault(VAULT_COMMIT_PATH, { entries: [entryOf(out, freshSave({ name: 'Aldric', goldPieces: 70 }))] });
  const seen = await vault(VAULT_PEEK_PATH, at);
  assert.deepEqual([seen.status, seen.body.seq, JSON.parse(seen.body.save).goldPieces], [200, 2, 70]);
  assert.equal((await vault(VAULT_PEEK_PATH, { ...at, epoch: out.epoch + 1 })).body.error, 'stale', 'another epoch is not this checkout');
  assert.equal((await vault(VAULT_PEEK_PATH, { ...at, lease: 'f'.repeat(32) })).body.error, 'stale', 'nor another lease');
  // a death held for a Resurrect, under the lent lease
  assert.equal((await die(S, a, out.lease, true)).status, 200);
  assert.deepEqual((await vault(VAULT_PEEK_PATH, at)).body, { id: a.character, seq: 2, dead: true });
  // the hold closed: a tombstone
  assert.equal((await die(S, a, out.lease, false)).status, 200);
  assert.equal((await vault(VAULT_PEEK_PATH, at)).body.error, 'dead');
  // a newer join fences a peek as it fences a commit
  const b = await player('Brenna');
  const ob = (await vault(VAULT_CHECKOUT_PATH, { tok: await b.tok(), id: b.character })).body;
  await realmJoinAt(S.env, b.secret, b.character);
  assert.equal((await vault(VAULT_PEEK_PATH, { player: ob.player, id: ob.id, lease: ob.lease, epoch: ob.epoch })).body.error, 'stale');
});
