// A staff act on a realm character in play reaches its player at once (server-account/src/liveMove.js): the service
// signs a service move order and pushes it through the relay's law door after the act lands, and answers `live` with
// the relay's word. Driven through the real Worker on the node:sqlite database (test/accountDb.mjs) with R2 beside it
// (test/realmSeat.mjs), the relay a fake binding that keeps every order it is handed.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { seatRealm, freshSave, recordOf } from '../realmSeat.mjs';
import { STAFF_SESSION_HEADER } from '../../server-account/src/staff.js';
import { STAFF_GAME_DOOR_PATH } from '../../server-account/src/staffGameDoor.js';
import { verifyOrder, mintServiceMoveOrder, orderValid, ORDER_KINDS } from '../../src/net/identityToken.js';
import { SAFE_LAW_PATH } from '../../src/net/wire.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { applyRarity } from '../../src/systems/loot/lootRarity.js';
import { seeded } from '../honestItems.mjs';
import { createBankAccounts } from '../../src/systems/banking.js';

const { subtle } = globalThis.crypto;
const nowSeconds = () => Math.floor(Date.now() / 1000);
/** A Rare dagger with its ledger id (systems/item/itemIds.js: a valuable piece's key). */
const piece = (uid, seed = 11) => ({ ...applyRarity(createWeapon(113, 1, seeded(7)), 'rare', seeded(seed)), uid });

/** The Worker with the game door open: Chief an Admin, Asynian a Moderator; the relay a binding that keeps orders. */
async function stand({ relayLive = true } = {}) {
  const service = await standService({ STAFF_GAME_DOOR: 'on', DEVELOPER_HANDLES: 'Chief', MODERATOR_HANDLES: 'Asynian' });
  const orders = [];
  service.env.RELAY_LAW_URL = `https://relay.invalid${SAFE_LAW_PATH}`;
  service.env.RELAY = {
    fetch: async (request) => {
      orders.push((await request.json()).order);
      return new Response(JSON.stringify({ ok: true, live: relayLive }), { status: 200, headers: { 'content-type': 'application/json' } });
    },
  };
  const staff = async (path, body, token) => {
    const response = await service.fetch(`https://accounts.invalid${path}`, {
      method: 'POST',
      headers: { 'content-type': 'application/json', 'cf-connecting-ip': '203.0.113.11', [STAFF_SESSION_HEADER]: token },
      body: JSON.stringify(body),
    });
    return { status: response.status, body: await response.json().catch(() => null) };
  };
  const chief = await service.registered('Chief');
  const session = (await service.call(STAFF_GAME_DOOR_PATH, {}, chief.secret)).body.session;
  assert.ok(session, 'the Admin opens a staff session');
  const admin = (path, body = {}) => staff(path, body, session);
  const row = (id) => ({ ...service.env.DB._raw.prepare('SELECT * FROM realm_characters WHERE id = ?').get(id) });
  /** A character seated by its own account: its record holds a lease, as one in play. */
  const seat = async (handle, save) => {
    const who = await service.registered(handle);
    const seated = await seatRealm(service.env, who.secret, handle, save);
    return { id: seated.id, player: row(seated.id).player };
  };
  /** Each order the relay was handed, its claims read under the service's own key. */
  const claimsOf = async () =>
    Promise.all(orders.map(async (order) => (await verifyOrder(order, service.identityPublic, { subtle, nowS: nowSeconds(), kind: 'svcmove' })).claims ?? null));
  return { ...service, orders, admin, row, seat, claimsOf };
}

test('the service move order: its own fields alone, a realm character and a sequence, minted and refused as the law says', async () => {
  assert.ok(ORDER_KINDS.includes('svcmove'));
  const base = { o: 'svcmove', s: 'p0123456789abcdef', ci: `r${'a'.repeat(20)}`, sq: 7, i: 100, e: 160 };
  assert.equal(orderValid(base), true);
  assert.equal(orderValid({ ...base, ci: 'not-a-character' }), false);
  assert.equal(orderValid({ ...base, sq: 0 }), false);
  assert.equal(orderValid({ ...base, sq: 1.5 }), false);
  assert.equal(orderValid({ ...base, mu: 1 }), false, 'no field of another kind');
  assert.equal(orderValid({ o: 'mute', s: base.s, mu: 0, ci: base.ci, i: 100, e: 160 }), false, 'no other kind carries a character and a sequence');
  const pair = await subtle.generateKey({ name: 'Ed25519' }, true, ['sign', 'verify']);
  await assert.rejects(mintServiceMoveOrder({ s: base.s, ci: 'bad', sq: 3 }, pair.privateKey, { subtle, nowS: 100 }), TypeError);
  const order = await mintServiceMoveOrder({ s: base.s, ci: base.ci, sq: 3 }, pair.privateKey, { subtle, nowS: nowSeconds() });
  const read = await verifyOrder(order, pair.publicKey, { subtle, nowS: nowSeconds(), kind: 'svcmove' });
  assert.deepEqual([read.ok, read.claims.ci, read.claims.sq], [true, base.ci, 3]);
  assert.equal((await verifyOrder(order, pair.publicKey, { subtle, nowS: nowSeconds(), kind: 'mute' })).ok, false, 'read only as its own kind');
});

test('Hold, Release, Remove, Revoke and Remove gold on a character in play each tell the relay, and say its player went to the title screen', async () => {
  const service = await stand();
  const worn = { ...piece('a1a1a1a1a1a1a1a1', 12), equipSlot: 'RightHand' };
  const player = await service.seat('Runner', freshSave({ name: 'Runner', goldPieces: 100, items: [piece('b2b2b2b2b2b2b2b2'), worn, piece('c3c3c3c3c3c3c3c3', 13)] }));
  assert.ok(service.row(player.id).lease, 'seated, so in play');

  const held = await service.admin('/v1/staff/item/hold', { id: player.id, at: [0, 1], seq: service.row(player.id).seq, note: 'looks copied' });
  assert.equal(held.status, 200, JSON.stringify(held.body));
  assert.equal(held.body.live, true);
  assert.equal(recordOf(service.env, player.id).items.length, 2);
  const afterHold = service.row(player.id);
  assert.equal(afterHold.lease, null, 'the act cleared the lease, so no home commits over it');

  // the record's lease is gone now: every act after the first finds no one in play, and tells no relay
  const released = await service.admin('/v1/staff/item/release', { evidence: held.body.evidence, note: 'clean' });
  assert.deepEqual([released.status, released.body.live], [200, false]);
  assert.equal(service.orders.length, 1, 'one order, for the act that met a lease');
  const [claims] = await service.claimsOf();
  assert.deepEqual([claims.o, claims.s, claims.ci, claims.sq], ['svcmove', player.player, player.id, afterHold.seq], 'the account, its character and the sequence the act left');

  // each act on a character that holds a lease tells the relay
  const lease = () => service.env.DB._raw.prepare("UPDATE realm_characters SET lease = 'f'||substr(hex(randomblob(16)),2), lease_at = ? WHERE id = ?").run(nowSeconds(), player.id);
  lease();
  const taken = await service.admin('/v1/staff/item/take', { id: player.id, at: [0, 0], seq: service.row(player.id).seq, confirm: true, reason: 'other', note: 'a removal' });
  assert.deepEqual([taken.status, taken.body.live], [200, true], JSON.stringify(taken.body));
  lease();
  const revoked = await service.admin('/v1/staff/item/revoke', { id: player.id, at: [0, 0], seq: service.row(player.id).seq, confirm: true, note: 'for good' });
  assert.deepEqual([revoked.status, revoked.body.live], [200, true], JSON.stringify(revoked.body));
  lease();
  const gold = await service.admin('/v1/staff/character/gold', { id: player.id, amount: 40, seq: service.row(player.id).seq, note: 'duped gold' });
  assert.deepEqual([gold.status, gold.body.live, gold.body.purse], [200, true, 60], JSON.stringify(gold.body));
  lease();
  const heldAgain = await service.admin('/v1/staff/item/hold', { id: player.id, at: [0, 0], seq: service.row(player.id).seq, note: 'again' });
  assert.deepEqual([heldAgain.status, heldAgain.body.live], [200, true], JSON.stringify(heldAgain.body));
  lease();
  const releasedAgain = await service.admin('/v1/staff/item/release', { evidence: heldAgain.body.evidence, note: 'clean after all' });
  assert.deepEqual([releasedAgain.status, releasedAgain.body.live], [200, true], 'a release tells the relay too, so the piece is back at once');
  const all = await service.claimsOf();
  assert.equal(all.length, 6);
  assert.deepEqual(all.slice(1).map((order) => order.sq), [taken.body.seq, revoked.body.seq, gold.body.seq, heldAgain.body.seq, releasedAgain.body.seq], "each names the sequence its act left");
});

test('a purge of copies on a character in play tells the relay; on one at rest, and where the relay holds no home, nothing goes or says so', async () => {
  const service = await stand();
  const doubled = piece('d4d4d4d4d4d4d4d4');
  const flagged = await service.seat('Flagged', freshSave({ name: 'Flagged', items: [doubled, { ...doubled }] }));
  service.env.DB._raw.prepare('INSERT INTO item_dupes (uid, char_id, at) VALUES (?, ?, ?)').run('d4d4d4d4d4d4d4d4', flagged.id, nowSeconds());
  const preview = await service.admin('/v1/staff/item/purge-dupes', { id: flagged.id });
  const purged = await service.admin('/v1/staff/item/purge-dupes', { id: flagged.id, confirm: true, reason: 'duplicated', note: 'clear them', seq: preview.body.seq });
  assert.deepEqual([purged.status, purged.body.live], [200, true], JSON.stringify(purged.body));
  assert.deepEqual((await service.claimsOf()).map((order) => [order.ci, order.sq]), [[flagged.id, purged.body.seq]]);

  const resting = await service.seat('Resting', freshSave({ name: 'Resting', goldPieces: 50 }));
  service.env.DB._raw.prepare('UPDATE realm_characters SET lease = NULL WHERE id = ?').run(resting.id);
  const gold = await service.admin('/v1/staff/character/gold', { id: resting.id, amount: 5, seq: service.row(resting.id).seq, note: 'n' });
  assert.deepEqual([gold.status, gold.body.live], [200, false]);
  assert.equal(service.orders.length, 1, 'no order for a character no one holds');

  const quiet = await stand({ relayLive: false });
  const away = await quiet.seat('Away', freshSave({ name: 'Away', goldPieces: 50 }));
  const told = await quiet.admin('/v1/staff/character/gold', { id: away.id, amount: 5, seq: quiet.row(away.id).seq, note: 'n' });
  assert.deepEqual([told.status, told.body.live, quiet.orders.length], [200, false, 1], 'told, but no home held it');
});

test("a Moderator opens no staff session at the game door, so no act of theirs reaches the relay", async () => {
  const service = await stand();
  const moderator = await service.registered('Asynian');
  const door = await service.call(STAFF_GAME_DOOR_PATH, {}, moderator.secret);
  assert.deepEqual([door.status, door.body], [403, { error: 'staff-admin' }]);
  assert.equal(service.orders.length, 0);
});

test("a gift, a bank set and a rollback on a character in play tell the relay too, and an answer says so only when a game went", async () => {
  const service = await stand();
  const banks = createBankAccounts().map((account) => ({ ...account, accountGold: account.regionIndex === 17 ? 700 : 0 }));
  const player = await service.seat('Giftee', freshSave({ name: 'Giftee', goldPieces: 10, bankAccounts: banks }));
  const lease = () => service.env.DB._raw.prepare("UPDATE realm_characters SET lease = 'f'||substr(hex(randomblob(16)),2), lease_at = ? WHERE id = ?").run(nowSeconds(), player.id);

  const given = await service.admin('/v1/staff/item/give', { id: player.id, template: 131, count: 5, seq: service.row(player.id).seq, confirm: true, reason: 'testing', note: 'arrows' });
  assert.deepEqual([given.status, given.body.live], [200, true], JSON.stringify(given.body));
  lease();
  const banked = await service.admin('/v1/staff/fix/bank', { id: player.id, ticket: 'live-bank-1', note: 'set from the ticket', was: 700, gold: 100 });
  assert.deepEqual([banked.status, banked.body.live], [200, true], JSON.stringify(banked.body));
  lease();
  const again = await service.admin('/v1/staff/fix/bank', { id: player.id, ticket: 'live-bank-1', note: 'set from the ticket', was: 700, gold: 100 });
  assert.deepEqual([again.body.repeat, again.body.live], [true, undefined], 'a spent ticket moves nothing and tells nobody');
  const roller = await service.seat('Roller', freshSave({ name: 'Roller', goldPieces: 40 }));
  assert.ok(service.row(roller.id).clean_obj && service.row(roller.id).lease, 'a clean save to go back to, and in play');
  const rolled = await service.admin('/v1/staff/rollback', { id: roller.id, confirm: true, note: 'back to clean' });
  assert.deepEqual([rolled.status, rolled.body.live], [200, true], JSON.stringify(rolled.body));
  const claims = await service.claimsOf();
  assert.deepEqual(claims.map((order) => [order.ci, order.sq]), [[player.id, given.body.seq], [player.id, banked.body.seq], [roller.id, rolled.body.seq]]);

  // at rest, the answer reads as it always did: no `live` word at all
  service.env.DB._raw.prepare('UPDATE realm_characters SET lease = NULL WHERE id = ?').run(player.id);
  const quietBank = await service.admin('/v1/staff/fix/bank', { id: player.id, ticket: 'live-bank-2', note: 'set from the ticket', was: 100, gold: 50 });
  assert.deepEqual([quietBank.status, 'live' in quietBank.body, service.orders.length], [200, false, 3], JSON.stringify(quietBank.body));
});
