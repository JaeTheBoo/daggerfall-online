// The vault's group commit under failure and load (server-account/src/vault.js vaultCommit): a write that fails, a
// plan or a settle that throws, a group past its bytes or its statements, a bad entry beside good ones - and a
// checkout while another of the account's characters is in a home. Driven through the real Worker over the real
// migrations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { _resetVaultKey, VAULT_STATEMENTS_MAX } from '../../server-account/src/vault.js';
import { standService } from '../accountDb.mjs';
import { freshSave, realmJoinAt, seatRealm } from '../realmSeat.mjs';
import {
  VAULT_KEY_HEADER,
  VAULT_CHECKOUT_PATH,
  VAULT_COMMIT_PATH,
  VAULT_GROUP_MAX,
  VAULT_GROUP_BYTES_MAX,
  VAULT_BODY_MAX,
  VAULT_TRANSIENT,
  VAULT_FENCED,
} from '../../src/net/realm/vaultWire.js';
import { REALM_TEXT_MAX_BYTES } from '../../src/net/realm/realmSaveCodec.js';

const { subtle } = globalThis.crypto;
const KEY = 'vault-key-for-the-pins';
/** D1 answers one Worker invocation a thousand queries. */
const D1_QUERIES_MAX = 1000;

async function stood() {
  _resetVaultKey();
  // these pins walk a tab's join, which the homes' door lets through only under measure
  const S = await standService({ VAULT_KEY: KEY, HOME_DOOR: 'measure' });
  S.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', S.identityPublic))).toString('base64url');
  const vault = async (path, body) => {
    const res = await worker.fetch(
      new Request(`https://accounts.invalid${path}`, {
        method: 'POST',
        headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY },
        body: JSON.stringify(body),
      }),
      S.env,
    );
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  const tokFor = (secret, character) => async () => (await S.call('/v1/auth/token', { character, home: true }, secret)).body.token;
  const player = async (handle) => {
    const who = await S.seated(handle);
    return { ...who, tok: tokFor(who.secret, who.character) };
  };
  /** Players, each checked out by a home: the checkouts. */
  const homes = async (n, prefix = 'P') => {
    const outs = [];
    for (let i = 0; i < n; i++) {
      // one address makes every account here: its sign-up bucket is no part of the pin
      S.env.DB._raw.prepare('DELETE FROM rate_limits').run();
      const p = await player(`${prefix}${String(i).padStart(2, '0')}x`);
      outs.push((await vault(VAULT_CHECKOUT_PATH, { tok: await p.tok(), id: p.character })).body);
    }
    return outs;
  };
  const row = (id) => S.env.DB._raw.prepare('SELECT seq, lease, lease_epoch FROM realm_characters WHERE id = ?').get(id);
  const objectsOf = (id) => [...S.env.SAVES._map.keys()].filter((k) => k.includes(id));
  return { S, vault, player, homes, row, objectsOf, tokFor };
}

const entryOf = (out, save = freshSave({ goldPieces: 101 }), seq = out.seq + 1) => ({
  player: out.player, id: out.id, lease: out.lease, epoch: out.epoch, seq, save: JSON.stringify(save),
});
const words = (r) => r.body.results.map((x) => x.ok ?? x.error);

/** The D1 queries run while `fn` runs: each statement a batch carries, and each one run alone. */
async function queriesOver(db, fn) {
  const prepare = db.prepare, batch = db.batch;
  let n = 0;
  db.prepare = (sql) => {
    const st = prepare.call(db, sql);
    for (const k of ['first', 'all', 'run']) {
      const f = st[k];
      st[k] = (...a) => { n++; return f.apply(st, a); };
    }
    return st;
  };
  db.batch = (list) => { n += list.length; return batch.call(db, list); };
  try {
    return { r: await fn(), n };
  } finally {
    db.prepare = prepare;
    db.batch = batch;
  }
}

test('vault group: the words it answers a home are the wire\'s - busy and server a later try, others neither', () => {
  for (const w of ['busy', 'server']) assert.ok(VAULT_TRANSIENT.includes(w), w);
  assert.ok(!VAULT_TRANSIENT.includes('others') && !VAULT_FENCED.includes('others'));
  assert.equal(VAULT_GROUP_BYTES_MAX, REALM_TEXT_MAX_BYTES, 'a full group is one save at its largest');
  assert.ok(VAULT_BODY_MAX >= 2 * VAULT_GROUP_BYTES_MAX, 'a save escaped again in the JSON still fits');
});

test('vault group: a write that fails while the record stands answers `server`, never `stale` - the home keeps the character (mutant: the unmoved told lease)', async () => {
  const { S, vault, homes, row, objectsOf } = await stood();
  const outs = await homes(2);
  const db = S.env.DB;
  const batch = db.batch;
  let calls = 0;
  // the reads land; every write after them fails
  db.batch = (list) => (++calls === 1 ? batch.call(db, list) : Promise.reject(new Error('D1_ERROR: the network went')));
  const two = await vault(VAULT_COMMIT_PATH, { entries: outs.map((o) => entryOf(o)) });
  calls = 0;
  const one = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(outs[0])] });
  db.batch = batch;
  assert.deepEqual(words(two), ['server', 'server'], 'each run alone, and each failed: a later try');
  assert.deepEqual(words(one), ['server'], 'a group of one');
  for (const o of outs) {
    assert.deepEqual([row(o.id).seq, row(o.id).lease], [o.seq, o.lease], 'the record stands under the home');
    assert.equal(objectsOf(o.id).length, 1, 'the object that failed is dropped; the first save stands');
  }
  const again = await vault(VAULT_COMMIT_PATH, { entries: outs.map((o) => entryOf(o)) });
  assert.deepEqual(words(again), [true, true], 'the next try lands');
});

test('vault group: the tab\'s checkpoint answers `server` (503) when its write fails and its record stands, so the tab sends it again (mutant: the unmoved told lease)', async () => {
  const { S, player } = await stood();
  const a = await player('Aldric');
  const tab = await realmJoinAt(S.env, a.secret, a.character);
  const db = S.env.DB;
  const batch = db.batch;
  let calls = 0;
  db.batch = (list) => (++calls === 1 ? batch.call(db, list) : Promise.reject(new Error('D1_ERROR: the network went')));
  const res = await worker.fetch(
    new Request(`https://accounts.invalid/v1/realm/${a.character}/data`, {
      method: 'PUT',
      headers: { authorization: `Bearer ${a.secret}`, 'x-realm-lease': tab.lease, 'x-realm-seq': String(tab.seq + 1) },
      body: JSON.stringify(freshSave({ name: 'Aldric' })),
    }),
    S.env,
  );
  db.batch = batch;
  assert.equal(res.status, 503);
  assert.equal((await res.json()).error, 'server');
});

test('vault group: a plan that throws refuses its entry alone with `server`, and the object it put goes (mutant: the object kept)', async () => {
  const { S, vault, homes, row, objectsOf } = await stood();
  const outs = await homes(3);
  const put = S.env.SAVES.put;
  // the object lands, and its answer is lost
  S.env.SAVES.put = async (key, body) => {
    const r = await put.call(S.env.SAVES, key, body);
    if (key.includes(outs[1].id)) throw new Error('R2: the answer was lost');
    return r;
  };
  const r = await vault(VAULT_COMMIT_PATH, { entries: outs.map((o) => entryOf(o)) });
  S.env.SAVES.put = put;
  assert.equal(r.status, 200);
  assert.deepEqual(words(r), [true, 'server', true]);
  assert.deepEqual(outs.map((o) => row(o.id).seq), [2, 1, 2]);
  assert.equal(objectsOf(outs[1].id).length, 1, "the thrown plan's object is dropped; the first save stands");
  assert.equal(objectsOf(outs[0].id).length, 2, 'the others keep theirs');
});

test('vault group: a settle that throws costs no other entry its answer (mutant: the settle unguarded)', async () => {
  const { S, vault, homes, row } = await stood();
  const outs = await homes(3);
  const db = S.env.DB;
  const { batch, prepare } = db;
  let calls = 0;
  // the group's write fails, and the first entry's own; the read after it throws as well
  db.batch = (list) => {
    calls++;
    if (calls === 2 || calls === 3) return Promise.reject(new Error('D1_ERROR: the network went'));
    return batch.call(db, list);
  };
  db.prepare = (sql) => {
    if (/^SELECT obj, prev, clean_obj FROM realm_characters/.test(sql)) throw new Error('D1_ERROR: the network went');
    return prepare.call(db, sql);
  };
  const r = await vault(VAULT_COMMIT_PATH, { entries: outs.map((o) => entryOf(o)) });
  db.batch = batch;
  db.prepare = prepare;
  assert.equal(r.status, 200);
  assert.deepEqual(words(r), ['server', true, true]);
  assert.deepEqual(outs.map((o) => row(o.id).seq), [1, 2, 2]);
});

/** A save holding `n` valuable pieces the ledger has never seen: each checkpoint of it writes them, many statements. */
const heavySave = (j, n) =>
  freshSave({
    goldPieces: 101,
    items: Array.from({ length: n }, (_, q) => ({ templateIndex: 120, rarity: 'magic', uid: (j * 10000 + q + 1).toString(16).padStart(16, '0') })),
  });

test('vault group: a group past its statements answers the rest `busy`, within one invocation, and they land in the next (mutant: the budget unasked)', async () => {
  const { S, vault, homes, row, objectsOf } = await stood();
  const outs = await homes(VAULT_GROUP_MAX);
  const { r, n } = await queriesOver(S.env.DB, () => vault(VAULT_COMMIT_PATH, { entries: outs.map((o, j) => entryOf(o, heavySave(j, 300))) }));
  assert.equal(r.status, 200);
  const said = words(r);
  const first = said.indexOf('busy');
  assert.ok(first > 0, 'some landed and some wait');
  assert.ok(said.slice(0, first).every((w) => w === true) && said.slice(first).every((w) => w === 'busy'), 'the ones past it wait, in order');
  assert.ok(n < D1_QUERIES_MAX, `${n} queries`);
  for (const o of outs.slice(first)) {
    assert.equal(row(o.id).seq, o.seq, 'nothing of a busy entry landed');
    assert.equal(objectsOf(o.id).length, 1, 'nor was its object put');
  }
  // the next groups carry the rest
  let rest = outs.slice(first).map((o, j) => ({ o, j: j + first }));
  while (rest.length) {
    const next = await queriesOver(S.env.DB, () => vault(VAULT_COMMIT_PATH, { entries: rest.map(({ o, j }) => entryOf(o, heavySave(j, 300))) }));
    assert.ok(next.n < D1_QUERIES_MAX);
    const w = words(next.r);
    assert.equal(w[0], true, 'each group lands at least its first');
    rest = rest.filter((_, k) => w[k] === 'busy');
  }
  assert.ok(outs.every((o) => row(o.id).seq === o.seq + 1), 'every character landed in the end');
});

test('vault group: entries run alone after the group\'s batch failed stay within the same budget (mutant: run alone past it)', async () => {
  const { S, vault, homes, row, objectsOf } = await stood();
  const outs = await homes(VAULT_GROUP_MAX);
  const db = S.env.DB;
  const batch = db.batch;
  let calls = 0;
  db.batch = (list) => {
    // the second batch is the group's write: the first character's tab joins just before it
    if (++calls === 2) db._raw.prepare('UPDATE realm_characters SET lease = ?, lease_epoch = lease_epoch + 1 WHERE id = ?').run('f'.repeat(32), outs[0].id);
    return batch.call(db, list);
  };
  const { r, n } = await queriesOver(db, () => vault(VAULT_COMMIT_PATH, { entries: outs.map((o) => entryOf(o)) }));
  db.batch = batch;
  const said = words(r);
  assert.equal(said[0], 'stale');
  const first = said.indexOf('busy');
  assert.ok(first > 1, 'some landed alone');
  assert.ok(said.slice(1, first).every((w) => w === true) && said.slice(first).every((w) => w === 'busy'), 'and the rest wait');
  assert.ok(n < D1_QUERIES_MAX, `${n} queries`);
  for (const o of outs.slice(first)) {
    assert.equal(row(o.id).seq, o.seq);
    assert.equal(objectsOf(o.id).length, 1, "a busy entry's object is dropped");
  }
  const again = await vault(VAULT_COMMIT_PATH, { entries: outs.slice(first).map((o) => entryOf(o)) });
  assert.ok(words(again).every((w) => w === true), 'the next group lands them');
});

test('vault group: a group past its bytes answers the entry that does not fit `busy` and takes the rest (mutant: the old bound)', async () => {
  const { vault, homes, row } = await stood();
  const outs = await homes(3);
  const big = (o) => entryOf(o, freshSave({ goldPieces: 101, pad: 'x'.repeat(Math.ceil(VAULT_GROUP_BYTES_MAX * 0.55)) }));
  const r = await vault(VAULT_COMMIT_PATH, { entries: [big(outs[0]), big(outs[1]), entryOf(outs[2])] });
  assert.equal(r.status, 200);
  assert.deepEqual(words(r), [true, 'busy', true]);
  assert.deepEqual(outs.map((o) => row(o.id).seq), [2, 1, 2]);
});

test('vault group: a save near its bound whose quotes are escaped again still fits the commit\'s body (mutant: the body bound one save and a margin)', async () => {
  const { vault, homes, row } = await stood();
  const [o] = await homes(1);
  // every quote in the save's text is two bytes, and four once the commit's JSON escapes it again
  const save = freshSave({ goldPieces: 101, pad: '"'.repeat(Math.floor(REALM_TEXT_MAX_BYTES * 0.45)) });
  const e = entryOf(o, save);
  assert.ok(new TextEncoder().encode(e.save).byteLength <= REALM_TEXT_MAX_BYTES, 'the save is within its bound');
  assert.ok(JSON.stringify({ entries: [e] }).length > VAULT_GROUP_BYTES_MAX * 1.5, 'and its body far past one save');
  const r = await vault(VAULT_COMMIT_PATH, { entries: [e] });
  assert.equal(r.status, 200);
  assert.deepEqual(words(r), [true]);
  assert.equal(row(o.id).seq, 2);
});

test('vault group: a bad entry is refused alone - a malformed one `body`, one past the save\'s bound `too-large`, a character twice `body` - and the rest land (mutant: one bad entry refuses the group)', async () => {
  const { vault, homes, row } = await stood();
  const outs = await homes(4);
  const huge = { ...entryOf(outs[2]), save: 'x'.repeat(REALM_TEXT_MAX_BYTES + 1) };
  const r = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(outs[0]), { ...entryOf(outs[1]), epoch: -1 }, huge, entryOf(outs[3]), { id: 7 }] });
  assert.equal(r.status, 200);
  assert.deepEqual(r.body.results.map((x) => [x.id, x.ok ?? x.error]), [
    [outs[0].id, true], [outs[1].id, 'body'], [outs[2].id, 'too-large'], [outs[3].id, true], [null, 'body'],
  ]);
  assert.deepEqual(outs.map((o) => row(o.id).seq), [2, 1, 1, 2]);
  const twice = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(outs[1]), entryOf(outs[1]), entryOf(outs[2])] });
  assert.deepEqual(words(twice), ['body', 'body', true], 'neither of the two, and the other lands');
  assert.equal(row(outs[1].id).seq, 1);
  // a request that is no group is refused whole
  for (const entries of [undefined, 'x', [], Array(VAULT_GROUP_MAX + 1).fill(entryOf(outs[0]))])
    assert.equal((await vault(VAULT_COMMIT_PATH, { entries })).status, 400, JSON.stringify(entries)?.slice(0, 20));
});

test('vault group: a checkout while another of the account\'s characters is in a home answers `others` and joins nothing; `force` takes it (mutants: others unasked; force unheard)', async () => {
  const { S, vault, player, row, tokFor } = await stood();
  const a = await player('Aldric');
  const second = await seatRealm(S.env, a.secret, 'Brenna');
  // a token names a realm character while it is in play: each minted while it is
  const tokB = await tokFor(a.secret, second.id)();
  // a tab holds the first: no home, so the checkout takes the second as a join does
  await realmJoinAt(S.env, a.secret, a.character);
  const tokA = await a.tok();
  const b = await vault(VAULT_CHECKOUT_PATH, { tok: tokB, id: second.id });
  assert.equal(b.status, 200, "a tab's lease is no home's");
  assert.equal(row(a.character).lease, null, 'and the tab is let go');
  // the second is in a home now: a checkout of the first is refused, naming it
  const before = row(a.character);
  const rate = () => S.env.DB._raw.prepare('SELECT count FROM rate_limits WHERE key = ?').get(`vault:${a.id}`)?.count ?? 0;
  const counted = rate();
  const refused = await vault(VAULT_CHECKOUT_PATH, { tok: tokA, id: a.character });
  assert.deepEqual([refused.status, refused.body], [409, { error: 'others', others: [second.id] }]);
  assert.equal(rate(), counted + 1, 'the refusal counts toward the rate');
  assert.deepEqual(row(a.character), before, 'nothing joined');
  assert.equal(row(second.id).lease, b.body.lease, "the second's home still holds it");
  assert.equal((await vault(VAULT_CHECKOUT_PATH, { tok: tokA, id: a.character, force: 'yes' })).status, 409, 'force is true or nothing');
  // force: the newest wins, as a join
  const forced = await vault(VAULT_CHECKOUT_PATH, { tok: tokA, id: a.character, force: true });
  assert.equal(forced.status, 200);
  assert.equal(row(second.id).lease, null, 'the other home is let go');
  const late = await vault(VAULT_COMMIT_PATH, { entries: [entryOf(b.body, freshSave({ name: 'Brenna' }))] });
  assert.equal(late.body.results[0].error, 'stale');
  // a home given back, or a tombstone, is no home
  assert.equal((await vault(VAULT_CHECKOUT_PATH, { tok: tokB, id: second.id, force: true })).status, 200);
  const died = await S.call('/v1/realm/die', { id: second.id, lease: row(second.id).lease }, a.secret);
  assert.equal(died.status, 200, 'the second dies in its home');
  assert.equal((await vault(VAULT_CHECKOUT_PATH, { tok: tokA, id: a.character })).status, 200, 'a tombstone holds no home');
});
