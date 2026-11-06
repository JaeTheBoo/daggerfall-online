// The game server's grants on the account service (server-account/src/gsGrants.js): a signed batch written once by
// its uids, every refusal of the door, and the save's check - a granted piece or purse witnessed once, another
// character's grant and a piece rolled again found, a piece never brought let go, the ledger taking a granted piece
// as its grantee's, and the game server's feed writing through the real door.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import worker from '../../server-account/src/index.js';
import { standService, T0 } from '../accountDb.mjs';
import { seatRealm, freshSave } from '../realmSeat.mjs';
import { seeded } from '../honestItems.mjs';
import {
  sealGsGrants,
  grantPrintOf,
  printsAgree,
  gsGrantValid,
  GS_GRANT_PATH,
  GS_GRANT_SIG_HEADER,
  GS_GRANT_BATCH_MAX,
  GS_GRANT_MAX_BYTES,
  GS_GRANT_AGE_MAX_MS,
} from '../../src/net/gsGrantLaw.js';
import { GRANT_LET_GO_S, GRANT_OTHER, GRANT_PRINT } from '../../server-account/src/gsGrants.js';
import { pieceWealth } from '../../server-account/src/judge.js';
import { ROUTES } from '../../server-account/src/service.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { applyRarity } from '../../src/systems/loot/lootRarity.js';
import { createGrantFeed } from '../../game-server/src/grantFeed.js';

const { subtle } = globalThis.crypto;
const rare = (seed = 11, template = 113) => applyRarity(createWeapon(template, 1, seeded(7)), 'rare', seeded(seed));
const uidOf = (n) => n.toString(16).padStart(16, '0');
const enc = new TextEncoder();

/** A batch's body signed as the game server signs it, whatever it holds - for the door's own refusals. */
async function signRaw(key, body) {
  const head = enc.encode('gs-grant1\n');
  const bytes = new Uint8Array(head.length + body.length);
  bytes.set(head, 0);
  bytes.set(body, head.length);
  return Buffer.from(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, key, bytes))).toString('base64url');
}

async function stand() {
  let now = T0;
  const realNow = Date.now;
  Date.now = () => now * 1000;
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  const s = await standService({ GS_GRANT_PUBLIC_KEY: pub });
  const raw = s.env.DB._raw;
  let place = 0;
  const seat = async (handle) => {
    const who = await s.registered(handle);
    const R = await seatRealm(s.env, who.secret, handle);
    const put = async (extra = {}) => {
      const at = R.at();
      const res = await worker.fetch(
        new Request(`https://accounts.invalid/v1/realm/${R.id}/data`, {
          method: 'PUT',
          headers: { authorization: `Bearer ${who.secret}`, 'x-realm-lease': at.lease, 'x-realm-seq': String(at.seq + 1) },
          body: JSON.stringify(freshSave({ name: handle, ...extra })),
        }),
        s.env,
      );
      assert.equal(res.status, 200, 'the checkpoint lands');
      return (await res.json()).tradeHeld;
    };
    const row = () => ({ ...raw.prepare('SELECT allowance, held, strikes FROM realm_characters WHERE id = ?').get(R.id) });
    const lawCodes = () =>
      raw
        .prepare("SELECT detail FROM realm_findings WHERE char_id = ? AND kind = 'law' ORDER BY id")
        .all(R.id)
        .flatMap((f) => JSON.parse(f.detail).findings.map((x) => x.code));
    /** A grant to this seat as the game server's loot hands it. */
    const grant = (over = {}) => ({
      uid: uidOf(++place),
      account: who.id,
      ci: R.id,
      room: 'dungeon:m1234:m',
      canon: 'corpse:3',
      g: 1,
      p: place,
      bonus: false,
      item: null,
      gold: 0,
      worth: 0,
      at: Date.now(),
      ...over,
    });
    /** A granted piece: the item with the grant's uid, and its grant priced at its worth. */
    const piece = (item, over = {}) => {
      const uid = uidOf(++place);
      const it = { ...item, uid };
      return { it, grant: grant({ uid, item: it, worth: pieceWealth(it), ...over }) };
    };
    return { who, R, put, row, lawCodes, grant, piece };
  };
  const post = async (grants, { key = pair.privateKey, sealAt = Date.now() } = {}) => {
    const sealed = await sealGsGrants(grants, key, { subtle, nowMs: sealAt });
    assert.ok(sealed, 'a batch the law seals');
    const res = await s.fetch(`https://accounts.invalid${GS_GRANT_PATH}`, {
      method: 'POST',
      headers: { [GS_GRANT_SIG_HEADER]: sealed.sig },
      body: sealed.body,
    });
    return { status: res.status, body: await res.json(), sealed };
  };
  const postRaw = async (body, sig) => {
    const res = await s.fetch(`https://accounts.invalid${GS_GRANT_PATH}`, {
      method: 'POST',
      headers: { [GS_GRANT_SIG_HEADER]: sig },
      body,
    });
    return { status: res.status, body: await res.json().catch(() => null) };
  };
  const state = (uid) => raw.prepare('SELECT credited FROM gs_grants WHERE uid = ?').get(uid)?.credited ?? null;
  const ledger = (uid) => {
    const r = raw.prepare('SELECT char_id, state FROM item_uids WHERE uid = ?').get(uid);
    return r ? { ...r } : null;
  };
  return { s, raw, pair, seat, post, postRaw, state, ledger, wait: (sec) => (now += sec), done: () => (Date.now = realNow) };
}

test('gs grants: a grant is one by the law - a uid, an account and its realm character, a room, a container, an item or gold past nothing, never both', () => {
  const ok = { uid: uidOf(1), account: 'acct-ann', ci: `r${'a'.repeat(20)}`, room: 'dungeon:m1:s', canon: 'enc:4', g: 0, p: 2, bonus: true, item: rare(), gold: 0, worth: 10, at: 1 };
  assert.ok(gsGrantValid(ok));
  assert.ok(gsGrantValid({ ...ok, item: null, gold: 40, worth: 40 }));
  assert.ok(gsGrantValid({ ...ok, p: 'loot:1.2' }), 'a place may be a word');
  for (const [why, bad] of [
    ['a uid of another shape', { uid: 'ABCDEF0123456789' }],
    ['no realm character', { ci: null }],
    ['an item and gold', { gold: 5 }],
    ['neither', { item: null }],
    ['a fraction of gold', { item: null, gold: 1.5 }],
    ['a room of bad shape', { room: 'a b' }],
    ['a container of bad shape', { canon: 'Corpse' }],
    ['bonus not a yes or no', { bonus: 1 }],
    ['no time', { at: 0 }],
  ])
    assert.equal(gsGrantValid({ ...ok, ...bad }), false, why);
});

test('gs grants: a piece\'s print holds its template, material, record, tier and lines; wear, price and marks are not in it; more of the smith\'s work frees its lines, never its core', async () => {
  const it = rare(11);
  const print = await grantPrintOf(it, { subtle });
  assert.match(print, /^[0-9a-f]{16}\.0\.[0-9a-f]{16}$/);
  const worn = { ...it, currentCondition: 1, value: 1, locked: true, junk: true, uid: uidOf(9), acquired: true };
  assert.equal(await grantPrintOf(worn, { subtle }), print, 'what play changes is not in it');
  assert.ok(printsAgree(print, await grantPrintOf(worn, { subtle })));
  const rolled = rare(12);
  assert.notDeepEqual(rolled.affixes, it.affixes, 'the seeds roll other lines');
  assert.equal(printsAgree(print, await grantPrintOf(rolled, { subtle })), false, 'rolled again');
  assert.ok(printsAgree(print, await grantPrintOf({ ...rolled, reforges: 1 }, { subtle })), 'a reforge since rolls lines');
  assert.equal(printsAgree(print, await grantPrintOf({ ...rare(11, 120), reforges: 1 }, { subtle })), false, 'never another piece');
  assert.equal(printsAgree(print, await grantPrintOf({ ...it, rarity: 'legendary' }, { subtle })), false, 'never another tier');
  assert.equal(printsAgree(null, print), false);
  assert.equal(await grantPrintOf(null, { subtle }), null);
});

test('gs grants: the door - a signed batch written once and a batch sent again written never; a bad signature 401, a body past the bound 413, too many grants 400, a stale batch 400, a key not set 503; a character the account does not own refused', async () => {
  const t = await stand();
  try {
    assert.ok(ROUTES.has(GS_GRANT_PATH));
    const eve = await t.seat('eve');
    const bo = await t.seat('bob');
    const { it, grant } = eve.piece(rare());
    const purse = eve.grant({ gold: 300, worth: 300 });
    const first = await t.post([grant, purse]);
    assert.equal(first.status, 202);
    assert.deepEqual(first.body, { ok: true, written: 2, known: 0, refused: 0 });
    const kept = t.raw.prepare('SELECT player, char_id, room, canon, gen, place, bonus, worth, gold, fp, credited FROM gs_grants WHERE uid = ?').get(grant.uid);
    assert.deepEqual({ ...kept }, { player: eve.who.id, char_id: eve.R.id, room: grant.room, canon: grant.canon, gen: 1, place: String(grant.p), bonus: 0, worth: grant.worth, gold: 0, fp: await grantPrintOf(it, { subtle }), credited: 0 });
    assert.equal(t.raw.prepare('SELECT fp FROM gs_grants WHERE uid = ?').get(purse.uid).fp, null, 'a purse has no print');
    assert.deepEqual((await t.post([grant, purse])).body, { ok: true, written: 0, known: 2, refused: 0 }, 'sent again, signed again: nothing new');
    assert.deepEqual((await t.postRaw(first.sealed.body, first.sealed.sig)).body, { ok: true, written: 0, known: 2, refused: 0 }, 'the same bytes again');
    // a character the account does not own: refused, and the rest written
    const theirs = bo.grant({ ci: eve.R.id, gold: 9, worth: 9 });
    assert.deepEqual((await t.post([theirs, bo.grant({ gold: 5, worth: 5 })])).body, { ok: true, written: 1, known: 0, refused: 1 });
    assert.equal(t.state(theirs.uid), null);
    // a signature under another key, or over other bytes
    const other = await subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']);
    const forged = await t.post([eve.grant({ gold: 1, worth: 1 })], { key: other.privateKey });
    assert.deepEqual([forged.status, forged.body.error], [401, 'gs-signature']);
    const tampered = new Uint8Array(first.sealed.body);
    tampered[tampered.length - 3] ^= 1;
    assert.equal((await t.postRaw(tampered, first.sealed.sig)).status, 401);
    assert.equal((await t.postRaw(first.sealed.body, 'nope')).status, 401);
    // a body past the bound, before a byte is believed
    const big = new Uint8Array(GS_GRANT_MAX_BYTES + 1).fill(32);
    assert.equal((await t.postRaw(big, await signRaw(t.pair.privateKey, big))).status, 413);
    // too many grants in one batch, though signed
    const many = Array.from({ length: GS_GRANT_BATCH_MAX + 1 }, () => eve.grant({ gold: 1, worth: 1 }));
    const body = enc.encode(JSON.stringify({ v: 'gs-grant1', at: Date.now(), grants: many }));
    const tooMany = await t.postRaw(body, await signRaw(t.pair.privateKey, body));
    assert.deepEqual([tooMany.status, tooMany.body.error], [400, 'gs-shape']);
    assert.equal(t.raw.prepare('SELECT COUNT(*) AS n FROM gs_grants').get().n, 3, 'none of them written');
    // a batch older than the bound: a replay
    const stale = await t.post([eve.grant({ gold: 1, worth: 1 })], { sealAt: Date.now() - GS_GRANT_AGE_MAX_MS - 1000 });
    assert.deepEqual([stale.status, stale.body.error], [400, 'gs-stale']);
    // no key on the service: every batch waits on the game server, none is lost
    const pub = t.s.env.GS_GRANT_PUBLIC_KEY;
    t.s.env.GS_GRANT_PUBLIC_KEY = '';
    const closed = await t.post([eve.grant({ gold: 1, worth: 1 })]);
    assert.deepEqual([closed.status, closed.body.error], [503, 'gs-closed']);
    t.s.env.GS_GRANT_PUBLIC_KEY = pub;
    const got = await t.s.fetch(`https://accounts.invalid${GS_GRANT_PATH}`, { method: 'GET' });
    assert.equal(got.status, 405);
  } finally {
    t.done();
  }
});

test('gs grants: a save bringing a granted piece counts it witnessed, once - the budget charges nothing for it, and the same piece taken up again is charged; a piece no grant names is charged as before', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const { it, grant } = eve.piece(rare(11));
    assert.ok(grant.worth > 0);
    assert.equal((await t.post([grant])).status, 202);
    const before = eve.row().allowance;
    assert.equal(await eve.put({ items: [it] }), null);
    assert.equal(eve.row().allowance, before, 'witnessed: the gain is less by its worth');
    assert.equal(t.state(grant.uid), 1, 'credited');
    assert.deepEqual(t.ledger(grant.uid), { char_id: eve.R.id, state: 'held' }, 'the ledger holds it as the grantee\'s');
    // a piece no grant names: charged as any find
    const found = { ...rare(13), uid: uidOf(900) };
    assert.equal(await eve.put({ items: [it, found] }), null);
    assert.equal(eve.row().allowance, before - pieceWealth(found), 'a find is charged its worth');
    // let go and taken up again: the grant is spent
    await eve.put({ items: [found] });
    const low = eve.row().allowance;
    await eve.put({ items: [found, it] });
    assert.equal(eve.row().allowance, low - pieceWealth(it), 'once: taken up again, the same piece is charged');
    assert.deepEqual(eve.lawCodes(), [], 'no finding on the way');
  } finally {
    t.done();
  }
});

test('gs grants: granted gold credited to its character once, at its worth', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const purse = eve.grant({ gold: 5_000, worth: 5_000 });
    await t.post([purse]);
    const before = eve.row().allowance;
    assert.equal(await eve.put({ goldPieces: 100 + 5_000 }), null);
    assert.equal(eve.row().allowance, before, 'the purse is witnessed');
    assert.equal(t.state(purse.uid), 1);
    assert.equal(await eve.put({ goldPieces: 100 + 10_000 }), null);
    assert.equal(eve.row().allowance, before - 5_000, 'gold no grant names is charged; the grant credited nothing twice');
  } finally {
    t.done();
  }
});

test('gs grants: a granted piece\'s uid in another character\'s save is a law finding and no strike; the grantee\'s own save takes the piece in the ledger, and the other\'s copy of the uid is then a forged key', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const bo = await t.seat('bob');
    const { it, grant } = eve.piece(rare(11));
    await t.post([grant]);
    // bob writes eve's uid, which the take's place gives away, on a piece of his own before eve's save
    const planted = { ...rare(14, 120), uid: grant.uid };
    assert.equal(await bo.put({ items: [planted] }), 'law');
    assert.deepEqual(bo.lawCodes(), [GRANT_OTHER]);
    assert.equal(bo.row().strikes, 0, 'no strike: a peer could have handed it over');
    assert.deepEqual(t.ledger(grant.uid), { char_id: bo.R.id, state: 'held' }, 'the ledger saw bob first');
    // eve's save: her piece, as granted - no forged key, and the ledger takes it as hers
    const before = eve.row().allowance;
    assert.equal(await eve.put({ items: [it] }), null);
    assert.deepEqual(eve.lawCodes(), [], 'the grantee is never found for the planted key');
    assert.equal(eve.row().allowance, before);
    assert.deepEqual(t.ledger(grant.uid), { char_id: eve.R.id, state: 'held' });
    // bob again, still carrying it: the grant is spent, and his key is now another piece's
    assert.equal(await bo.put({ items: [planted] }), 'law');
    assert.deepEqual(bo.lawCodes(), [GRANT_OTHER, 'uid']);
    assert.equal(bo.row().strikes, 0);
    assert.equal(await eve.put({ items: [it] }), null, 'eve trades on');
  } finally {
    t.done();
  }
});

test('gs grants: a granted piece rolled again is a law finding once, with its strike, and is witnessed never; a piece the smith has worked since is believed', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const { grant } = eve.piece(rare(11));
    await t.post([grant]);
    const before = eve.row().allowance;
    const rolled = { ...rare(12), uid: grant.uid };
    assert.equal(await eve.put({ items: [rolled] }), 'law');
    assert.deepEqual(eve.lawCodes(), [GRANT_PRINT]);
    assert.equal(eve.row().strikes, 1, 'a strike: no peer rolls a piece again');
    assert.equal(eve.row().allowance, before - pieceWealth(rolled), 'charged as a find');
    assert.equal(t.state(grant.uid), 3, 'refused');
    assert.equal(await eve.put({ items: [rolled] }), null, 'found once: the next checkpoint is clean');
    // a piece the smith reforged since its grant: its lines may differ, its core may not
    const second = eve.piece(rare(11));
    await t.post([second.grant]);
    const low = eve.row().allowance;
    const reforged = { ...rare(12), uid: second.grant.uid, reforges: 1 };
    assert.equal(await eve.put({ items: [rolled, reforged] }), null);
    assert.equal(t.state(second.grant.uid), 1);
    assert.equal(eve.row().allowance, low - Math.max(0, pieceWealth(reforged) - second.grant.worth), 'witnessed at its granted worth at most');
  } finally {
    t.done();
  }
});

test('gs grants: a granted piece its character never brings is let go after the ledger\'s grace, and is then no finding in any save', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const bo = await t.seat('bob');
    const { it, grant } = eve.piece(rare(11));
    await t.post([grant]);
    assert.equal(await eve.put(), null);
    assert.equal(t.state(grant.uid), 0, 'too young to let go: the take may be in the next save');
    t.wait(GRANT_LET_GO_S);
    assert.equal(await eve.put(), null);
    assert.equal(t.state(grant.uid), 2, 'let go');
    assert.equal(await bo.put({ items: [it] }), null, 'handed to bob before eve saved it: no finding');
    assert.deepEqual(bo.lawCodes(), []);
  } finally {
    t.done();
  }
});

test('gs grants: the game server\'s feed writes through the real door, and a checkpoint then believes the piece', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const lines = [];
    const feed = createGrantFeed({
      url: 'https://accounts.invalid',
      key: t.pair.privateKey,
      fetch: (url, init) => worker.fetch(new Request(url, init), t.s.env),
      log: (line) => lines.push(line),
      reportMs: 0,
      waitMs: 60_000,
    });
    const { it, grant } = eve.piece(rare(11));
    const purse = eve.grant({ gold: 700, worth: 700 });
    feed.push(grant);
    feed.push(purse);
    feed.push({ ...eve.grant({ gold: 1, worth: 1 }), ci: null });
    await feed.flush();
    assert.deepEqual(
      ['sent', 'written', 'unseated', 'waiting'].map((k) => feed.stats()[k]),
      [2, 2, 1, 0],
    );
    const before = eve.row().allowance;
    assert.equal(await eve.put({ items: [it], goldPieces: 100 + 700 }), null);
    assert.equal(eve.row().allowance, before);
    await feed.close(100);
  } finally {
    t.done();
  }
});
