// The game server's grants on the account service (server-account/src/gsGrants.js): a signed batch written once by
// its uids, every refusal of the door, and the save's check - a granted piece or purse witnessed once, a grant that
// came after the save that showed its piece paid back, another character's grant found with no hold, a piece whose
// core changed never witnessed, a piece never brought let go, the ledger taking a granted piece as its grantee's, and
// the game server's feed writing through the real door.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import worker from '../../server-account/src/index.js';
import { standService, T0 } from '../accountDb.mjs';
import { seatRealm, freshSave } from '../realmSeat.mjs';
import { seeded } from '../honestItems.mjs';
import {
  sealGsGrants,
  gsGrantValid,
  gsGrantAudienceOf,
  GS_GRANT_PATH,
  GS_GRANT_SIG_HEADER,
  GS_GRANT_BATCH_MAX,
  GS_GRANT_MAX_BYTES,
  GS_GRANT_AGE_MAX_MS,
} from '../../src/net/gsGrantLaw.js';
import {
  grantPrintOf,
  printsAgree,
  gsGrantsOn,
  GRANT_LET_GO_S,
  GRANT_PRINT,
  GRANT_SKEW_S,
  CHARGES_KEPT,
  lateGrants,
  chargesOf,
  chargesAfter,
} from '../../server-account/src/gsGrants.js';
import { pieceWealth } from '../../server-account/src/judge.js';
import { ROUTES } from '../../server-account/src/service.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { mintUnknownGem } from '../../src/systems/gems.js';
import { applyRarity, RARITY_HOME, RARITY_HOMED_FROM } from '../../src/systems/loot/lootRarity.js';
import { createGrantFeed } from '../../game-server/src/grantFeed.js';
import { realmAccountToml } from '../../infra/realm/realmConfigs.mjs';
import { _resetVaultKey } from '../../server-account/src/vault.js';
import { VAULT_KEY_HEADER, VAULT_CHECKOUT_PATH, VAULT_COMMIT_PATH } from '../../src/net/realm/vaultWire.js';

const { subtle } = globalThis.crypto;
const tiered = (tier, seed = 11, template = 113) => applyRarity(createWeapon(template, 1, seeded(7)), tier, seeded(seed));
const rare = (seed = 11, template = 113) => tiered('rare', seed, template);
const uidOf = (n) => n.toString(16).padStart(16, '0');
const enc = new TextEncoder();

/** A batch's body signed as the game server signs it, whatever it holds - for the door's own refusals. */
async function signRaw(key, body, audience = 'live') {
  const head = enc.encode(`gs-grant1\n${audience}\n`);
  const bytes = new Uint8Array(head.length + body.length);
  bytes.set(head, 0);
  bytes.set(body, head.length);
  return Buffer.from(new Uint8Array(await subtle.sign({ name: 'Ed25519' }, key, bytes))).toString('base64url');
}

async function stand(extra = {}) {
  let now = T0;
  const realNow = Date.now;
  Date.now = () => now * 1000;
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  const pub = Buffer.from(new Uint8Array(await subtle.exportKey('raw', pair.publicKey))).toString('base64url');
  const s = await standService({ GS_GRANT_PUBLIC_KEY: pub, ...extra });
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
    const dupes = () =>
      raw
        .prepare("SELECT detail FROM realm_findings WHERE char_id = ? AND kind = 'dupe' ORDER BY id")
        .all(R.id)
        .map((f) => JSON.parse(f.detail));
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
    return { who, R, put, row, lawCodes, dupes, grant, piece };
  };
  const post = async (grants, { key = pair.privateKey, sealAt = Date.now(), audience = 'live' } = {}) => {
    const sealed = await sealGsGrants(grants, key, { subtle, nowMs: sealAt, audience });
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

const took = (over = {}) => ({ ok: true, written: 0, known: 0, clash: 0, refused: 0, bad: 0, ...over });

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

test('gs grants: a piece\'s print is its core - template, material, tier and kind - and no honest act moves it: the roll, wear and marks are not in it, an Imbue\'s tier and a load\'s rehome agree, another piece never does', () => {
  const it = rare(11);
  const print = grantPrintOf(it);
  assert.deepEqual(JSON.parse(print), [113, it.material, 'rare', null, null, null, false]);
  const worn = { ...it, currentCondition: 1, value: 1, locked: true, junk: true, uid: uidOf(9), acquired: true };
  assert.equal(grantPrintOf(worn), print, 'what play changes is not in it');
  const rolled = rare(12);
  assert.notDeepEqual(rolled.affixes, it.affixes, 'the seeds roll other lines');
  assert.equal(grantPrintOf(rolled), print, 'the roll is not in it: a gem, a curse lifted or the smith moves lines');
  assert.ok(printsAgree(print, grantPrintOf({ ...it, affixes: [], enchantments: [{ type: 1, param: 2 }] })));
  assert.equal(printsAgree(print, grantPrintOf(rare(11, 120))), false, 'never another template');
  assert.equal(printsAgree(print, grantPrintOf({ ...it, material: it.material + 1 })), false, 'never another material');
  assert.equal(printsAgree(print, grantPrintOf({ ...it, legendary: 'kings-mark' })), false, 'never another kind');
  assert.equal(printsAgree(print, grantPrintOf({ ...it, rarity: 'legendary' })), false, 'never a tier no Imbue reaches');
  assert.equal(printsAgree(print, grantPrintOf({ ...it, rarity: 'magic' })), false, 'never a tier down');
  const plain = { ...it, rarity: undefined, affixes: undefined };
  assert.ok(printsAgree(grantPrintOf(plain), grantPrintOf({ ...plain, rarity: 'magic' })), 'an Imbue: plain to Magic');
  assert.ok(printsAgree(grantPrintOf({ ...it, rarity: 'magic' }), print), 'and Magic to Rare');
  assert.ok(printsAgree(grantPrintOf(plain), print), 'two of them');
  const legend = { ...it, rarity: 'legendary', legendary: 'kings-mark' };
  assert.equal(printsAgree(grantPrintOf(legend), grantPrintOf({ ...legend, exalted: true })), false, 'an Exalted is its own tier');
  const [group, home] = Object.entries(RARITY_HOME)[0];
  const wand = { group, templateIndex: RARITY_HOMED_FROM[group][0], material: 0, rarity: 'magic' };
  assert.ok(printsAgree(grantPrintOf(wand), grantPrintOf({ ...wand, templateIndex: home })), 'a load moves a Wand home');
  assert.equal(printsAgree(grantPrintOf({ ...wand, templateIndex: home }), grantPrintOf(wand)), false, 'never back');
  assert.equal(printsAgree(null, print), false);
  assert.equal(printsAgree('not json', print), false);
  assert.equal(grantPrintOf(null), null);
});

test('gs grants: the door - a signed batch written once and a batch sent again written never; one bad grant refused alone; a uid written for another grant a clash; a bad signature 401, another audience\'s 401, a body past the bound 413, too many grants 400, a stale batch 409 with the time, a key not set 503', async () => {
  const t = await stand();
  try {
    assert.ok(ROUTES.has(GS_GRANT_PATH));
    const eve = await t.seat('eve');
    const bo = await t.seat('bob');
    const { it, grant } = eve.piece(rare());
    const purse = eve.grant({ gold: 300, worth: 300 });
    const first = await t.post([grant, purse]);
    assert.equal(first.status, 202);
    assert.deepEqual(first.body, took({ written: 2 }));
    const kept = t.raw.prepare('SELECT player, char_id, room, canon, gen, place, bonus, worth, gold, fp, credited FROM gs_grants WHERE uid = ?').get(grant.uid);
    assert.deepEqual({ ...kept }, { player: eve.who.id, char_id: eve.R.id, room: grant.room, canon: grant.canon, gen: 1, place: String(grant.p), bonus: 0, worth: grant.worth, gold: 0, fp: grantPrintOf(it), credited: 0 });
    assert.equal(t.raw.prepare('SELECT fp FROM gs_grants WHERE uid = ?').get(purse.uid).fp, null, 'a purse has no print');
    assert.deepEqual((await t.post([grant, purse])).body, took({ known: 2 }), 'sent again, signed again: nothing new');
    assert.deepEqual((await t.postRaw(first.sealed.body, first.sealed.sig)).body, took({ known: 2 }), 'the same bytes again');
    // a character the account does not own: refused, and the rest written
    const theirs = bo.grant({ ci: eve.R.id, gold: 9, worth: 9 });
    assert.deepEqual((await t.post([theirs, bo.grant({ gold: 5, worth: 5 })])).body, took({ written: 1, refused: 1 }));
    assert.equal(t.state(theirs.uid), null);
    // a uid written already, posted for another character or as another piece: a clash, never written over
    const quiet = console.warn;
    const said = [];
    console.warn = (line) => said.push(line);
    try {
      const forBob = { ...bo.grant({ gold: 0, item: it, worth: grant.worth }), uid: grant.uid };
      const asOther = { ...grant, item: rare(11, 120) };
      assert.deepEqual((await t.post([forBob, asOther])).body, took({ clash: 2 }));
    } finally {
      console.warn = quiet;
    }
    assert.equal(said.filter((line) => /^\[gs-grant\] clash/.test(String(line))).length, 2, 'each clash logged');
    assert.equal(t.raw.prepare('SELECT char_id FROM gs_grants WHERE uid = ?').get(grant.uid).char_id, eve.R.id);
    // one bad grant in a signed batch: refused alone, the rest written
    const fine = eve.grant({ gold: 2, worth: 2 });
    const mixed = enc.encode(JSON.stringify({ v: 'gs-grant1', at: Date.now(), grants: [fine, { ...eve.grant({ gold: 1, worth: 1 }), uid: 'NOT-A-UID' }] }));
    assert.deepEqual((await t.postRaw(mixed, await signRaw(t.pair.privateKey, mixed))).body, took({ written: 1, bad: 1 }));
    assert.equal(t.state(fine.uid), 0);
    // a signature under another key, over other bytes, or for another audience
    const other = await subtle.generateKey({ name: 'Ed25519' }, false, ['sign', 'verify']);
    const forged = await t.post([eve.grant({ gold: 1, worth: 1 })], { key: other.privateKey });
    assert.deepEqual([forged.status, forged.body.error], [401, 'gs-signature']);
    const beta = await t.post([eve.grant({ gold: 1, worth: 1 })], { audience: 'beta' });
    assert.deepEqual([beta.status, beta.body.error], [401, 'gs-signature'], 'signed for the beta: never taken live');
    const tampered = new Uint8Array(first.sealed.body);
    tampered[tampered.length - 3] ^= 1;
    assert.equal((await t.postRaw(tampered, first.sealed.sig)).status, 401);
    assert.equal((await t.postRaw(first.sealed.body, 'nope')).status, 401);
    // a body past the bound, before a byte is believed
    const big = new Uint8Array(GS_GRANT_MAX_BYTES + 1).fill(32);
    assert.equal((await t.postRaw(big, await signRaw(t.pair.privateKey, big))).status, 413);
    // too many grants in one batch, though signed
    const before = t.raw.prepare('SELECT COUNT(*) AS n FROM gs_grants').get().n;
    const many = Array.from({ length: GS_GRANT_BATCH_MAX + 1 }, () => eve.grant({ gold: 1, worth: 1 }));
    const body = enc.encode(JSON.stringify({ v: 'gs-grant1', at: Date.now(), grants: many }));
    const tooMany = await t.postRaw(body, await signRaw(t.pair.privateKey, body));
    assert.deepEqual([tooMany.status, tooMany.body.error], [400, 'gs-shape']);
    assert.equal(t.raw.prepare('SELECT COUNT(*) AS n FROM gs_grants').get().n, before, 'none of them written');
    // a batch older than the bound: a replay, or a clock gone wrong - told the service's time
    const stale = await t.post([eve.grant({ gold: 1, worth: 1 })], { sealAt: Date.now() - GS_GRANT_AGE_MAX_MS - 1000 });
    assert.deepEqual(stale.body, { error: 'gs-stale', now: Date.now() });
    assert.equal(stale.status, 409);
    // no key on the service: every batch waits on the game server, none is lost
    const pub = t.s.env.GS_GRANT_PUBLIC_KEY;
    t.s.env.GS_GRANT_PUBLIC_KEY = '';
    assert.equal(gsGrantsOn(t.s.env), false);
    const closed = await t.post([eve.grant({ gold: 1, worth: 1 })]);
    assert.deepEqual([closed.status, closed.body.error], [503, 'gs-closed']);
    t.s.env.GS_GRANT_PUBLIC_KEY = pub;
    const got = await t.s.fetch(`https://accounts.invalid${GS_GRANT_PATH}`, { method: 'GET' });
    assert.equal(got.status, 405);
  } finally {
    t.done();
  }
});

test('gs grants: the audience - the beta\'s config names its own, and a beta service takes only what is signed for it', async () => {
  const toml = realmAccountToml(readFileSync('server-account/wrangler.toml', 'utf8'));
  assert.match(toml, /^\[vars\]\nGS_GRANT_AUDIENCE = "beta"$/m);
  assert.equal(gsGrantAudienceOf({}), 'live');
  assert.equal(gsGrantAudienceOf({ GS_GRANT_AUDIENCE: 'beta' }), 'beta');
  assert.equal(gsGrantAudienceOf({ GS_GRANT_AUDIENCE: 'Beta Two' }), null, 'no name');
  const t = await stand({ GS_GRANT_AUDIENCE: 'beta' });
  try {
    const eve = await t.seat('eve');
    assert.equal((await t.post([eve.grant({ gold: 1, worth: 1 })])).status, 401, 'signed for live');
    assert.deepEqual((await t.post([eve.grant({ gold: 1, worth: 1 })], { audience: 'beta' })).body, took({ written: 1 }));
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

test('gs grants: a grant that lands after the save that showed its piece pays the charge back at the next save, once, at its worth or the piece\'s', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const { it, grant } = eve.piece(rare(11));
    const before = eve.row().allowance;
    assert.equal(await eve.put({ items: [it] }), null);
    assert.equal(eve.row().allowance, before - pieceWealth(it), 'no grant yet: charged as a find');
    assert.equal((await t.post([grant])).status, 202);
    assert.equal(await eve.put({ items: [it] }), null);
    assert.equal(eve.row().allowance, before, 'the grant came: the charge comes back');
    assert.equal(t.state(grant.uid), 1);
    assert.equal(await eve.put({ items: [it] }), null);
    assert.equal(eve.row().allowance, before, 'once');
    // a grant priced under the piece pays back its own worth
    const cheap = eve.piece(rare(13));
    await eve.put({ items: [it, cheap.it] });
    const low = eve.row().allowance;
    await t.post([{ ...cheap.grant, worth: 10 }]);
    await eve.put({ items: [it, cheap.it] });
    assert.equal(eve.row().allowance, low + 10);
  } finally {
    t.done();
  }
});

test('gs grants: a late purse or stack explains its checkpoint\'s own rise first, then pays back the charges made since its take - never past its worth or a charge, and a charge once', () => {
  const at = 1_800_000_000_000;
  const s = at / 1000;
  assert.deepEqual(lateGrants([{ worth: 500, at }], 200, [[s, 1000]]), { absorbed: 200, refill: 300, charges: [[s, 700]] }, 'the rise first, then the charge');
  assert.deepEqual(lateGrants([{ worth: 500, at }], 0, [[s, 200], [s + 5, 1000]]), { absorbed: 0, refill: 500, charges: [[s + 5, 700]] }, 'oldest first, never past its worth');
  assert.deepEqual(lateGrants([{ worth: 5000, at }], 0, [[s, 2000]]), { absorbed: 0, refill: 2000, charges: [] }, 'never past the charge');
  assert.equal(lateGrants([{ worth: 500, at }], -300, [[s, 1000]]).absorbed, 0, 'a fall explains nothing');
  assert.deepEqual(lateGrants([{ worth: 600, at }, { worth: 600, at }], 0, [[s, 1000]]), { absorbed: 0, refill: 1000, charges: [] }, 'two grants on one charge pay it once');
  const old = [[s - GRANT_SKEW_S - 1, 1000]];
  assert.deepEqual(lateGrants([{ worth: 500, at }], 0, old), { absorbed: 0, refill: 0, charges: old }, 'a charge from before its take is not its own');
  assert.equal(lateGrants([{ worth: 500, at }], 0, [[s - GRANT_SKEW_S, 1000]]).refill, 500, 'one within the clocks\' slack is');
  assert.equal(lateGrants([{ worth: 500, at }], 0, [[s - 30, 1000]]).refill, 500, 'half a minute before the take, on the other machine\'s clock');
  const charges = [[s, 1000]];
  lateGrants([{ worth: 500, at }], 0, charges);
  assert.deepEqual(charges, [[s, 1000]], 'pure');
  for (const bad of [null, '', 'x', '{"a":1}', '7']) assert.deepEqual(chargesOf(bad), [], String(bad));
  assert.deepEqual(chargesOf(JSON.stringify([[1, 5], [2, 0], [3, -1], ['x', 4], [4.5, 2], [5, 6, 7], [6, 9]])), [[1, 5], [6, 9]], 'a bad charge left out');
  const many = Array.from({ length: CHARGES_KEPT + 3 }, (_, i) => [i, 1]);
  assert.deepEqual(chargesOf(JSON.stringify(many)), many.slice(-CHARGES_KEPT), 'the newest kept');
  assert.equal(chargesAfter([], 100.7, 0), null, 'none');
  assert.equal(chargesAfter([[1, 5]], 100.7, 0), '[[1,5]]', 'a checkpoint that spent nothing adds none');
  assert.equal(chargesAfter([[1, 5]], 100.7, 40.9), '[[1,5],[100,40]]', 'its own, at its second');
  assert.deepEqual(JSON.parse(chargesAfter(many.slice(0, CHARGES_KEPT), 200, 3)), [...many.slice(1, CHARGES_KEPT), [200, 3]], 'the newest kept');
});

test('gs grants: a purse or a stack whose grant lands after the save that showed it pays that save\'s charge back at the next, once, never past its worth or the charge', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const purse = eve.grant({ gold: 5_000, worth: 5_000 });
    const before = eve.row().allowance;
    assert.equal(await eve.put({ goldPieces: 100 + 5_000 }), null);
    assert.equal(eve.row().allowance, before - 5_000, 'no grant yet: charged as a find');
    assert.equal((await t.post([purse])).status, 202);
    assert.equal(await eve.put({ goldPieces: 100 + 5_000 }), null);
    assert.equal(eve.row().allowance, before, 'the grant came: the charge comes back');
    assert.equal(t.state(purse.uid), 1);
    assert.equal(await eve.put({ goldPieces: 100 + 5_000 }), null);
    assert.equal(eve.row().allowance, before, 'once');
    // a stack, as a purse
    const arrows = { name: 'Arrow', group: 'Weapons', templateIndex: 131, material: 0, value: 2, stackCount: 400 };
    const stack = eve.grant({ item: arrows, worth: pieceWealth(arrows) });
    assert.equal(await eve.put({ goldPieces: 100 + 5_000, items: [arrows] }), null);
    const charged = eve.row().allowance;
    assert.ok(charged < before, 'charged as a find (guard)');
    assert.equal((await t.post([stack])).status, 202);
    assert.equal(await eve.put({ goldPieces: 100 + 5_000, items: [arrows] }), null);
    assert.equal(eve.row().allowance, before, 'the stack\'s charge comes back');
    // past its worth: gold no grant names stays charged
    const fred = await t.seat('fred');
    const more = fred.grant({ gold: 2_000, worth: 2_000 });
    const fredWas = fred.row().allowance;
    await fred.put({ goldPieces: 100 + 2_000 + 3_000 });
    await t.post([more]);
    await fred.put({ goldPieces: 100 + 2_000 + 3_000 });
    assert.equal(fred.row().allowance, fredWas - 3_000, 'the grant pays back its worth, and no more');
    // past the charge: a purse spent in part before the save that showed it
    const gus = await t.seat('gus');
    const big = gus.grant({ gold: 4_000, worth: 4_000 });
    const gusWas = gus.row().allowance;
    await gus.put({ goldPieces: 100 + 1_000 });
    await t.post([big]);
    await gus.put({ goldPieces: 100 + 1_000 });
    assert.equal(gus.row().allowance, gusWas, 'the grant pays back what the save was charged, and no more');
    // a charge from before the take is another find's, not this purse's
    const hal = await t.seat('hal');
    const halWas = hal.row().allowance;
    await hal.put({ goldPieces: 100 + 3_000 });
    const after = hal.grant({ gold: 2_000, worth: 2_000, at: Date.now() + (GRANT_SKEW_S + 60) * 1000 });
    await t.post([after]);
    await hal.put({ goldPieces: 100 + 3_000 });
    assert.equal(hal.row().allowance, halWas - 3_000, 'a purse taken after a charge pays none of it back');
  } finally {
    t.done();
  }
});

test('gs grants: granted gold, and a granted stack, credited to its character once, at its worth', async () => {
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
    // a stack merges into one held and loses its uid: it is credited by its worth, as gold is
    const books = eve.grant({ item: { name: 'Book', group: 'Books', templateIndex: 0, value: 900 }, worth: 900 });
    assert.equal((await t.post([books])).status, 202);
    assert.equal(t.raw.prepare('SELECT fp FROM gs_grants WHERE uid = ?').get(books.uid).fp, null, 'a stack has no print');
    const low = eve.row().allowance;
    assert.equal(await eve.put({ goldPieces: 100 + 10_900 }), null);
    assert.equal(eve.row().allowance, low, 'its worth witnessed, the stack nowhere by its uid');
    assert.equal(t.state(books.uid), 1);
  } finally {
    t.done();
  }
});

test('gs grants: a granted piece\'s uid in another character\'s save is found for staff and holds nothing; the grantee\'s own save takes the piece in the ledger, and the other\'s copy of the uid is then a forged key', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const bo = await t.seat('bob');
    const { it, grant } = eve.piece(rare(11));
    await t.post([grant]);
    // bob writes eve's uid, which the take's place gives away, on a piece of his own before eve's save
    const planted = { ...rare(14, 120), uid: grant.uid };
    assert.equal(await bo.put({ items: [planted] }), null, 'no hold: a peer could have handed it over');
    assert.deepEqual(bo.lawCodes(), []);
    assert.deepEqual(bo.dupes(), [{ keys: [grant.uid], count: 1, granted: true }], 'found, for staff');
    assert.equal(bo.row().strikes, 0);
    assert.deepEqual(t.ledger(grant.uid), { char_id: bo.R.id, state: 'held' }, 'the ledger saw bob first');
    // eve's save: her piece, as granted - no forged key, and the ledger takes it as hers
    const before = eve.row().allowance;
    assert.equal(await eve.put({ items: [it] }), null);
    assert.deepEqual(eve.lawCodes(), [], 'the grantee is never found for the planted key');
    assert.equal(eve.row().allowance, before);
    assert.deepEqual(t.ledger(grant.uid), { char_id: eve.R.id, state: 'held' });
    // bob again, still carrying it: the grant is spent, and his key is now another piece's
    assert.equal(await bo.put({ items: [planted] }), 'law');
    assert.deepEqual(bo.lawCodes(), ['uid']);
    assert.equal(bo.row().strikes, 0);
    assert.equal(bo.dupes().length, 1, 'found once');
    assert.equal(await eve.put({ items: [it] }), null, 'eve trades on');
  } finally {
    t.done();
  }
});

test('gs grants: a granted piece whose core changed is found once, holds that checkpoint with no strike, and is witnessed never; a piece rolled, reforged or imbued since is believed', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const { grant } = eve.piece(rare(11));
    await t.post([grant]);
    const before = eve.row().allowance;
    const swapped = { ...rare(11, 120), uid: grant.uid };
    assert.equal(await eve.put({ items: [swapped] }), 'law');
    assert.deepEqual(eve.lawCodes(), [GRANT_PRINT]);
    assert.equal(eve.row().strikes, 0, 'no strike: the piece is only not witnessed');
    assert.equal(eve.row().allowance, before - pieceWealth(swapped), 'charged as a find');
    assert.equal(t.state(grant.uid), 3, 'refused');
    assert.equal(await eve.put({ items: [swapped] }), null, 'found once: the next checkpoint is clean');
    // its lines rolled again, as a reforge, a gem or the Item Maker moves them
    const second = eve.piece(rare(11));
    await t.post([second.grant]);
    const low = eve.row().allowance;
    const reforged = { ...rare(12), uid: second.grant.uid, reforges: 1 };
    assert.equal(await eve.put({ items: [swapped, reforged] }), null);
    assert.equal(t.state(second.grant.uid), 1);
    assert.equal(eve.row().allowance, low - Math.max(0, pieceWealth(reforged) - second.grant.worth), 'witnessed at its granted worth at most');
    // a Magic piece imbued to Rare since its grant
    const third = eve.piece(tiered('magic', 15));
    await t.post([third.grant]);
    const lower = eve.row().allowance;
    const imbued = { ...rare(16), uid: third.grant.uid, imbued: true };
    assert.equal(await eve.put({ items: [swapped, reforged, imbued] }), null);
    assert.equal(t.state(third.grant.uid), 1);
    assert.equal(eve.row().allowance, lower - Math.max(0, pieceWealth(imbued) - third.grant.worth));
  } finally {
    t.done();
  }
});

test('gs grants: a home\'s group commit reads each character\'s owed grants in its own place in the batch, and witnesses each piece', async () => {
  const KEY = 'vault-key-for-the-grants';
  _resetVaultKey();
  const t = await stand({ VAULT_KEY: KEY });
  try {
    t.s.env.IDENTITY_PUBLIC_KEY = Buffer.from(new Uint8Array(await subtle.exportKey('raw', t.s.identityPublic))).toString('base64url');
    const vault = async (path, body) => {
      const res = await worker.fetch(
        new Request(`https://accounts.invalid${path}`, {
          method: 'POST',
          headers: { 'content-type': 'application/json', [VAULT_KEY_HEADER]: KEY },
          body: JSON.stringify(body),
        }),
        t.s.env,
      );
      return { status: res.status, body: await res.json().catch(() => null) };
    };
    const outs = [];
    const pieces = [];
    const grants = [];
    for (const [i, handle] of ['ann', 'cyd', 'dot'].entries()) {
      t.raw.prepare('DELETE FROM rate_limits').run();
      const who = await t.s.seated(handle);
      const tok = (await t.s.call('/v1/auth/token', { character: who.character, home: true }, who.secret)).body.token;
      const out = (await vault(VAULT_CHECKOUT_PATH, { tok, id: who.character })).body;
      assert.ok(out?.lease, 'checked out by a home');
      outs.push(out);
      const it = { ...rare(11 + i), uid: uidOf(700 + i) };
      pieces.push(it);
      grants.push({ uid: it.uid, account: who.id, ci: who.character, room: 'dungeon:m1:m', canon: 'corpse:1', g: 1, p: i, bonus: false, item: it, gold: 0, worth: pieceWealth(it), at: Date.now() });
    }
    assert.deepEqual((await t.post(grants)).body, took({ written: 3 }));
    const allowance = (id) => t.raw.prepare('SELECT allowance FROM realm_characters WHERE id = ?').get(id).allowance;
    const before = outs.map((o) => allowance(o.id));
    const entry = (o, save) => ({ player: o.player, id: o.id, lease: o.lease, epoch: o.epoch, seq: o.seq + 1, save: JSON.stringify(save) });
    const r = await vault(VAULT_COMMIT_PATH, { entries: outs.map((o, i) => entry(o, freshSave({ items: [pieces[i]] }))) });
    assert.deepEqual(r.body.results.map((x) => x.ok ?? x.error), [true, true, true]);
    assert.deepEqual(outs.map((o) => allowance(o.id)), before, 'each piece witnessed by its own grant');
    assert.deepEqual(grants.map((g) => t.state(g.uid)), [1, 1, 1]);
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
    assert.deepEqual(bo.dupes(), []);
  } finally {
    t.done();
  }
});

test('gs grants: the game server\'s feed writes through the real door - a batch signed on a clock gone wrong signed again at the service\'s - and a checkpoint then believes the piece', async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const lines = [];
    const feed = createGrantFeed({
      url: 'https://accounts.invalid',
      key: t.pair.privateKey,
      fetch: (url, init) => worker.fetch(new Request(url, init), t.s.env),
      log: (line) => lines.push(line),
      nowMs: () => Date.now() - GS_GRANT_AGE_MAX_MS * 2,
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
      ['sent', 'written', 'unseated', 'waiting', 'stale'].map((k) => feed.stats()[k]),
      [2, 2, 1, 0, 0],
    );
    const before = eve.row().allowance;
    assert.equal(await eve.put({ items: [it], goldPieces: 100 + 700 }), null);
    assert.equal(eve.row().allowance, before);
    await feed.close(100);
  } finally {
    t.done();
  }
});

test("an elite's Unknown Gem: its grant writes the gem's record once, for who took it, and no other piece writes one", async () => {
  const t = await stand();
  try {
    const eve = await t.seat('eve');
    const bo = await t.seat('bob');
    const gem = mintUnknownGem('armour', uidOf(0xabc));
    const { grant } = eve.piece(gem);
    const again = bo.piece(gem).grant;
    const unkept = eve.piece({ ...mintUnknownGem('weapon', uidOf(0xabd)), provenance: 'made up' }).grant;
    const theirs = bo.piece(mintUnknownGem('weapon', uidOf(0xabe)), { ci: eve.R.id }).grant;
    await t.post([grant, unkept, eve.piece(rare()).grant, eve.grant({ gold: 5, worth: 5 }), theirs]);
    await t.post([grant, again]);
    const rows = t.raw.prepare('SELECT id, kind, type, gem, source, player, char_id, found_at, spent_at FROM gem_records').all();
    assert.deepEqual(
      rows.map((row) => ({ ...row })),
      [
        {
          id: uidOf(0xabc),
          kind: 'unknown',
          type: 'armour',
          gem: null,
          source: `body:${grant.room}`,
          player: eve.who.id,
          char_id: eve.R.id,
          found_at: Math.floor(grant.at / 1000),
          spent_at: null,
        },
      ],
    );
  } finally {
    t.done();
  }
});
