// A station's fee held to the seat it is asked from (server/src/homeStationSeat.js), played under `claims on` over the
// real vault, account service, judge and stock (tools/lib/redHome.mjs openRealm). An honest crafter pays the forge's fee
// at a smith, crafts a Steel Longsword at the account service and keeps it; pays the joinery's fee in a town's street;
// and pays where the relay seats no room (a caravan, a private house) and at sea (a ship's cabin). A cheating crafter
// asks the forge's or the alchemy station's fee from a dungeon, or the forge's from a street: refused, no gold taken,
// and the work it would have paid for is not made.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { openRealm } from '../../tools/lib/redHome.mjs';
import { xpForRank } from '../../src/net/professionLaw.js';
import { MINT_VERSION } from '../../src/net/productRecord.js';
import { mintPieces } from '../../src/systems/smithItems.js';
import { worldRoom } from '../../src/net/wire.js';
import { stationSeatOk } from '../../server/src/homeStationSeat.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
/** A Bay town's smith, its town, and the starting dungeon (tools/lib/redDoors.mjs). */
const SMITH = `interior:m233992630.${266 + 3 * 0x1000000}`;
const TOWN = 'town:m233992630';
const DUNGEON = 'dungeon:m187853213';
/** The open sea off the Bay, where a ship's cabin sails. */
const SEA = worldRoom(420, 160);
const hex = (/** @type {number} */ n) => n.toString(16).padStart(16, '0');
let works = 0;

/** A crafter at the tenth rank of Smithing, with steel and fittings in the Stores, and its doors. */
async function crafter(/** @type {any} */ realm) {
  const x = await realm.character({ gold: 5000 });
  realm.S.env.PROFESSIONS_OPEN = 'on';
  const raw = realm.S.env.DB._raw;
  const who = x.H.a;
  raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1) ON CONFLICT (player, char_id, profession) DO UPDATE SET xp = excluded.xp').run(who.id, who.character, 'smithing', xpForRank(10));
  const give = (/** @type {string} */ key, /** @type {number} */ qty) =>
    raw.prepare('INSERT INTO prof_stores (player, char_id, material, origin, qty) VALUES (?, ?, ?, ?, ?) ON CONFLICT (player, char_id, material, origin) DO UPDATE SET qty = excluded.qty').run(who.id, who.character, key, 'own', qty);
  give('ingot:steel', 5);
  give('metal:copper', 1);
  give('leather:cured', 1);
  const fee = (/** @type {string} */ f) => x.act('stationFee', { w: hex(0xb000 + ++works), f });
  const craft = (/** @type {any} */ v) =>
    realm.S.call('/v1/prof/craft', { character: x.id, recipe: 'longsword:steel', mint: MINT_VERSION, rid: `seat-${String(++works).padStart(6, '0')}`, ...(v ? { v } : {}) }, who.secret);
  return { x, fee, craft };
}

test('station seats: a station stands in a building, a room the relay seats nowhere and a cell at sea; the joinery\'s workbench in a street; none in a dungeon (mutants: the dungeon let in; the street let in)', () => {
  for (const f of ['forge', 'alchemy', 'workbench', 'enchant']) {
    assert.equal(stationSeatOk(f, SMITH), true, f);
    assert.equal(stationSeatOk(f, null), true, `${f}: a caravan or a private house`);
    assert.equal(stationSeatOk(f, SEA), true, `${f}: a ship's cabin`);
    assert.equal(stationSeatOk(f, DUNGEON), false, `${f}: a dungeon`);
  }
  assert.equal(stationSeatOk('workbench', TOWN), true, "the joinery's yard");
  assert.equal(stationSeatOk('forge', TOWN), false, 'no forge in a street');
});

test('station seats played under claims on: the forge\'s fee paid at a smith and its Steel Longsword kept; the joinery\'s in a street, a caravan\'s and a cabin\'s paid (mutants: the fee held to no seat)', { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const c = await crafter(realm);
  await c.x.seat(SMITH);
  const before = c.x.gold();
  const paid = await c.fee('forge');
  assert.deepEqual([paid?.ok, typeof paid?.v], [true, 'string'], JSON.stringify(paid));
  const r = await c.craft(paid.v);
  assert.deepEqual([r.status, r.body?.ok], [200, true], JSON.stringify(r.body).slice(0, 200));
  const [piece] = mintPieces(r.body);
  const a = await c.x.pack({ as: [{ i: c.x.nextId(), k: 'made', it: piece, pf: { mg: [r.body.pieces[0].record] } }] });
  const uid = a?.rs?.[0]?.uid;
  assert.ok(uid, JSON.stringify(a?.rs));
  await c.x.checkpoint({ items: [...c.x.items(), { ...piece, uid }] });
  assert.ok(c.x.held().prints.some((/** @type {string} */ p) => p.startsWith(uid)), 'the sword is kept');
  assert.ok(before - c.x.gold() > 0, 'the fee came off the gold the home holds');
  // the joinery's workbench stands in a town's street
  await c.x.seat(SMITH, false);
  await c.x.seat(TOWN);
  assert.equal((await c.fee('workbench'))?.ok, true, "the joinery's fee");
  // a caravan's room is seated nowhere, and a ship's cabin rides the cell it sails in
  await c.x.seat(TOWN, false);
  assert.equal((await c.fee('forge'))?.ok, true, "a caravan's forge");
  await c.x.seat(SEA);
  assert.equal((await c.fee('alchemy'))?.ok, true, "a cabin's alchemy station");
});

test('station seats, a cheating crafter under claims on: the forge\'s and the alchemy station\'s fee from a dungeon, the forge\'s from a street, refused with no gold taken and no sword made; under log it is paid and counted (mutants: the seat unread; the refusal only logged)', { skip }, async (t) => {
  const realm = await openRealm({ arena2: /** @type {string} */ (ARENA2) });
  t.after(() => realm.release());
  const c = await crafter(realm);
  await c.x.seat(DUNGEON);
  const before = c.x.gold();
  const forge = await c.fee('forge');
  assert.deepEqual([forge?.ok, forge?.why, forge?.v], [false, 'seat', undefined], JSON.stringify(forge));
  assert.deepEqual([(await c.fee('alchemy'))?.ok], [false]);
  // with no voucher the service makes no work for a character a home holds
  const r = await c.craft(undefined);
  assert.notEqual(r.body?.ok, true, JSON.stringify(r.body).slice(0, 200));
  // the street of a town holds no forge
  await c.x.seat(DUNGEON, false);
  await c.x.seat(TOWN);
  assert.deepEqual([(await c.fee('forge'))?.ok], [false], 'no forge in a street');
  assert.equal(c.x.gold(), before, 'no refusal took gold');
  // under log the home only counts it: the fee is paid as before
  const L = await openRealm({ arena2: /** @type {string} */ (ARENA2), settings: { ...realm.settings, claims: 'log' } });
  t.after(() => L.release());
  const d = await crafter(L);
  await d.x.seat(DUNGEON);
  assert.equal((await d.fee('forge'))?.ok, true, 'paid under log');
});
