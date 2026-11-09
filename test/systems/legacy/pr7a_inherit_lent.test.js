// @ts-check
// A fallen's deed taken up through the heir's home. A home keeps `houses` as the server's, so the inherit writes the deed
// into the heir's lent record in the same batch as the row's move; a bought home has no deed and moves alone.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService, T0 } from '../../accountDb.mjs';
import { seatRealm, recordOf, layRecord } from '../../realmSeat.mjs';
import { deedIntoSave, homeDeedOf, HOME_CAP } from '../../../src/net/homeLaw.js';

const src = (p) => readFileSync(new URL(`../../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
/** A town whose map id MAPS.BSA reads signed, in a region past the Iliac Bay. */
const TOWN = 0x9a5f3c21, FAR = 65, KEY = 0x10200, BOUGHT = 0x10230;

/** One account's line: the fallen holds an order's deed and a bought home, the heir lives. */
async function line(t) {
  t.mock.method(Date, 'now', () => T0 * 1000);
  const S = await standService();
  const A = await S.registered('Ysolde');
  const raw = S.env.DB._raw;
  const dead = await seatRealm(S.env, A.secret, 'Ysolde', { name: 'Ysolde', level: 30, goldPieces: 1_000_000, items: [] });
  const held = await S.call('/v1/homes/deed', { mapId: TOWN, buildingKey: KEY, region: FAR, character: dead.id, layout: null, realm: dead.at(), location: 'Ilessan Hills' }, A.secret);
  assert.equal(held.status, 200, JSON.stringify(held.body));
  const bought = await S.call('/v1/homes/claim', { mapId: TOWN, buildingKey: BOUGHT, region: FAR, price: 5000, character: dead.id, realm: dead.at(), layout: null }, A.secret);
  assert.equal(bought.status, 200, JSON.stringify(bought.body));
  const heir = await seatRealm(S.env, A.secret, 'Heir', { name: 'Heir', level: 1, goldPieces: 100, items: [] });
  raw.prepare("UPDATE realm_characters SET lineage_id = 'L1', person_id = 1 WHERE id = ?").run(dead.id);
  raw.prepare("UPDATE realm_characters SET lineage_id = 'L1', person_id = 2 WHERE id = ?").run(heir.id);
  raw.prepare("UPDATE realm_characters SET dead_at = 5, dead_why = 'fell' WHERE id = ?").run(dead.id);
  const ask = (body = {}) => S.call('/v1/homes/inherit', { mapId: TOWN, buildingKey: KEY, character: heir.id, from: dead.id, realm: heir.at(), location: 'Ilessan Hills', ...body }, A.secret);
  const owner = (key = KEY) => raw.prepare('SELECT char_id FROM homes WHERE map_id = ? AND building_key = ?').get(TOWN, key)?.char_id;
  const deedOf = (R, key = KEY) => homeDeedOf(recordOf(S.env, R.id)?.houses, FAR, TOWN, key);
  return { S, dead, heir, ask, owner, deedOf };
}

test('through the heir\'s home the deed goes into the heir\'s record with the row, one sequence on; asked again it moves nothing; lost, it is written again (mutants: the deed unwritten; the row moved alone; a repeat rewrites)', async (t) => {
  const { S, dead, heir, ask, owner, deedOf } = await line(t);
  assert.ok(deedOf(dead), 'the fallen\'s record held it');
  const seq = heir.at().seq;
  const r = await ask();
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.home.character, r.body.home.deed, r.body.repeat, r.body.realm.seq], [heir.id, true, undefined, seq + 1]);
  assert.equal(owner(), heir.id, 'the heir\'s row');
  assert.deepEqual(deedOf(heir), { regionIndex: FAR, location: 'Ilessan Hills', mapId: TOWN | 0, buildingKey: KEY });
  assert.equal(heir.at().seq, seq + 1);
  const again = await ask();
  assert.deepEqual([again.status, again.body.repeat, again.body.realm], [200, true, undefined]);
  assert.equal(heir.at().seq, seq + 1, 'a repeat moves nothing');
  layRecord(S.env, heir.id, { ...recordOf(S.env, heir.id), houses: [] });
  const back = await ask();
  assert.deepEqual([back.body.repeat, back.body.realm.seq], [true, seq + 2]);
  assert.ok(deedOf(heir), 'written again');
});

test('an inherit at an old sequence is answered where the record stands; a full region refuses and moves nothing (mutants: the route unsaid)', async (t) => {
  const { S, heir, ask, owner, dead, deedOf } = await line(t);
  const full = { ...recordOf(S.env, heir.id), houses: [] };
  for (let i = 1; i <= HOME_CAP; i++) deedIntoSave(full, FAR, { mapId: TOWN, buildingKey: KEY + 1 + i });
  layRecord(S.env, heir.id, full);
  const seq = heir.at().seq;
  const over = await ask();
  assert.deepEqual([over.status, over.body.error], [400, 'home-full']);
  assert.equal(owner(), dead.id, 'the fallen still hold it');
  assert.equal(heir.at().seq, seq);
  layRecord(S.env, heir.id, { ...full, houses: [] });
  const old = heir.at();
  assert.equal((await ask()).status, 200);
  const replay = await ask({ realm: old });
  assert.deepEqual([replay.status, replay.body.error, replay.body.seq], [409, 'seq', old.seq + 1]);
  assert.ok(deedOf(heir));
});

test('a bought home has no deed: through the heir\'s home its row moves alone and the record is not asked to move', async (t) => {
  const { heir, ask, owner, deedOf } = await line(t);
  const seq = heir.at().seq;
  const r = await ask({ buildingKey: BOUGHT });
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.home.character, r.body.home.deed, r.body.realm], [heir.id, undefined, undefined]);
  assert.equal(owner(BOUGHT), heir.id);
  assert.equal(deedOf(heir, BOUGHT), null);
  assert.equal(heir.at().seq, seq);
});

test('the host: through a home a deed\'s inherit is a lent act, asked again while the record lacks it; the route answers where the record stands', () => {
  const w = src('src/scenes/world.js');
  assert.match(w, /const lent = deed && realmSession\.home;\n\s*if \(!mine \|\| lent\) \{/);
  assert.match(w, /const r = lent \? await realmGoldAct\(\{ session: realmSession, checkpoint: \(\) => onlineCheckpoint\(\), call: ask \}\) : await ask\(null\);/);
  const idx = src('server-account/src/index.js');
  const route = idx.slice(idx.indexOf("if (path === '/v1/homes/inherit') {"), idx.indexOf("if (path === '/v1/homes/claim') {"));
  assert.match(route, /const said = realmNo\(r\);[^\n]*\n\s*if \(said\) return said;/);
});
