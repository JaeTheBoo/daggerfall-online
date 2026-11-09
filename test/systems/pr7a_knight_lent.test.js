// @ts-check
// A Knightly Order's house through a realm character's home. A home keeps `houses` as the server's, so the hold writes
// the deed into the lent record in the same batch as the building's row, and the order's flag waits for that answer:
// a refused grant leaves it clear. The grant itself, the order's rank and flag, is still the page's word.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';

import { standService, T0 } from '../accountDb.mjs';
import { seatRealm, recordOf, layRecord } from '../realmSeat.mjs';
import { deedIntoSave, homeDeedOf, regionDeedsOf, HOME_CAP, DEED_LOCATION_MAX } from '../../src/net/homeLaw.js';
import { createHouses, allocateHouseToPlayer, regionDeeds } from '../../src/systems/banking.js';
import { HOUSE_FLAG_MASK } from '../../src/systems/knightlyGifts.js';
import { createSceneCache, addPermanentScene, containsPermanentScene, interiorSceneName } from '../../src/systems/sceneCache.js';
import { createOrderHouseHold, heldDeedOffer } from '../../src/scenes/orderHouseHost.js';
import { setActHome } from '../../src/systems/realmActs.js';

const src = (p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8').replace(/\r\n/g, '\n');
/** A town whose map id MAPS.BSA reads signed, in a region past the Iliac Bay. */
const TOWN = 0x9a5f3c21, FAR = 65, KEY = 0x10200;

test('deedIntoSave: the region\'s slot first, then beside it, the map id signed as the save keeps it, never twice, never past the cap (mutants: the deed written twice; the cap unread)', () => {
  const save = {};
  assert.equal(deedIntoSave(save, FAR, { mapId: TOWN, buildingKey: KEY, location: 'Ilessan Hills' }), null);
  assert.equal(save.houses.length, FAR + 1, 'the houses grow to a region past the Bay');
  assert.deepEqual(save.houses[FAR], { regionIndex: FAR, location: 'Ilessan Hills', mapId: TOWN | 0, buildingKey: KEY });
  assert.deepEqual(save.houses[3], { regionIndex: 3, location: '', mapId: 0, buildingKey: 0 }, 'an empty slot for the regions before it');
  assert.ok(homeDeedOf(save.houses, FAR, TOWN, KEY), 'the door reads it');
  const before = JSON.stringify(save);
  assert.equal(deedIntoSave(save, FAR, { mapId: TOWN | 0, buildingKey: KEY }), null, 'a deed the save holds stands');
  assert.equal(JSON.stringify(save), before, 'and nothing is written twice');
  assert.equal(deedIntoSave(save, FAR, { mapId: TOWN, buildingKey: KEY + 1, layout: 'beautiful-villages@1.4.2' }), null);
  assert.deepEqual(save.houses[FAR].more, [{ regionIndex: FAR, location: '', mapId: TOWN | 0, buildingKey: KEY + 1, layout: 'beautiful-villages@1.4.2' }]);
  assert.equal(deedIntoSave(save, FAR, { mapId: TOWN, buildingKey: KEY + 2 }), null);
  assert.equal(regionDeedsOf(save.houses, FAR).length, HOME_CAP);
  assert.equal(deedIntoSave(save, FAR, { mapId: TOWN, buildingKey: KEY + 3 }), 'home-full');
  assert.equal(regionDeedsOf(save.houses, FAR).length, HOME_CAP, 'nothing past the cap');
  assert.equal(deedIntoSave({}, 71, { mapId: TOWN, buildingKey: KEY }), 'bad-home', 'regions stop at 70');
  assert.equal(deedIntoSave({}, 3, { mapId: 0, buildingKey: KEY }), 'bad-home');
  assert.equal(deedIntoSave(null, 3, { mapId: TOWN, buildingKey: KEY }), 'bad-home');
  const long = {};
  deedIntoSave(long, 3, { mapId: TOWN, buildingKey: KEY, location: 'x'.repeat(200) });
  assert.equal(long.houses[3].location.length, DEED_LOCATION_MAX);
  // a deed customs carried in is an offline house: the gift is written beside it
  const crossed = { houses: [{ regionIndex: 0, location: 'Old', mapId: TOWN | 0, buildingKey: KEY, crossed: true }] };
  assert.equal(deedIntoSave(crossed, 0, { mapId: TOWN, buildingKey: KEY }), null);
  assert.ok(homeDeedOf(crossed.houses, 0, TOWN, KEY));
});

/** The Seneschal's grant as worldModes.js makes it: the deed in the page's houses, then the hold. */
function granted({ lent, answer }) {
  const player = { houses: createHouses(70) };
  const cache = createSceneCache();
  const membership = { rank: 9, flags: 0 };
  const given = allocateHouseToPlayer(player.houses, FAR, { buildingKey: KEY, mapId: TOWN | 0, location: 'Ilessan Hills' }, {
    addPermanentScene: (mapId, key) => addPermanentScene(cache, interiorSceneName(mapId, key)),
  });
  const said = [], asked = [];
  let saved = 0;
  const host = {
    deedLent: () => lent,
    holdRealmDeed: async (d) => { asked.push(d); return answer; },
    saveSoon: () => { saved++; },
    hearHomeLayouts: () => {},
  };
  const hold = createOrderHouseHold({ host, player: () => player, sceneCache: () => cache, locationId: () => null, say: (t) => said.push(t) });
  const flagged = () => (membership.flags & HOUSE_FLAG_MASK) > 0;
  const deeded = () => regionDeeds(player.houses, FAR).some((d) => d.buildingKey === KEY);
  const scened = () => containsPermanentScene(cache, interiorSceneName(TOWN | 0, KEY));
  return { done: hold(FAR, membership, given, 'Ilessan Hills'), flagged, deeded, scened, said, asked, saved: () => saved };
}

test('through a home the order\'s flag waits for the record: given once the hold lands, clear on any refusal, the gift given back (mutants: the flag given before the hold; a refusal through a home keeps the deed)', async () => {
  const ok = granted({ lent: true, answer: { ok: true } });
  assert.equal(ok.flagged(), false, 'no flag before the record holds the deed');
  await ok.done;
  assert.deepEqual([ok.flagged(), ok.deeded(), ok.saved()], [true, true, 1]);
  assert.deepEqual(ok.asked, [{ region: FAR, mapId: TOWN, buildingKey: KEY, location: 'Ilessan Hills' }], 'the town\'s name goes with it');
  for (const error of ['home-full', 'realm-only', 'home-taken']) {
    const no = granted({ lent: true, answer: { ok: false, error } });
    await no.done;
    assert.deepEqual([no.flagged(), no.deeded(), no.scened()], [false, false, false], `${error}: the gift given back`);
    assert.equal(no.said.length, 1);
  }
  // a lost answer ends the session: the join reads whether the record took the deed
  const lost = granted({ lent: true, answer: { ok: false, error: 'offline', unknown: true } });
  await lost.done;
  assert.deepEqual([lost.flagged(), lost.deeded(), lost.said.length], [false, true, 0]);
});

test('with no home the order\'s flag is given at once, and only a taken building or another layout gives the gift back', async () => {
  const off = granted({ lent: false, answer: { ok: false, error: 'offline' } });
  assert.equal(off.flagged(), true, 'given with the deed');
  await off.done;
  assert.deepEqual([off.flagged(), off.deeded()], [true, true], 'held at the next boot');
  const taken = granted({ lent: false, answer: { ok: false, error: 'home-taken' } });
  await taken.done;
  assert.deepEqual([taken.flagged(), taken.deeded(), taken.scened()], [false, false, false]);
});

/** The real service: Arde and Mara seated as realm characters, neither record holding a deed. */
async function stood(t) {
  t.mock.method(Date, 'now', () => T0 * 1000);
  const S = await standService();
  const arde = await S.registered('Arde'), mara = await S.registered('Mara');
  const RA = await seatRealm(S.env, arde.secret, 'Arde', { name: 'Arde', level: 30, goldPieces: 500, items: [] });
  const RM = await seatRealm(S.env, mara.secret, 'Mara', { name: 'Mara', level: 9, goldPieces: 500, items: [] });
  const hold = (who, R, body = {}) => S.call('/v1/homes/deed', { mapId: TOWN, buildingKey: KEY, region: FAR, character: R.id, layout: null, realm: R.at(), location: 'Ilessan Hills', ...body }, who.secret);
  const rowOf = (key = KEY) => S.env.DB._raw.prepare('SELECT * FROM homes WHERE map_id = ? AND building_key = ?').get(TOWN, key) ?? null;
  const deedOf = (R, key = KEY) => homeDeedOf(recordOf(S.env, R.id)?.houses, FAR, TOWN, key);
  return { S, arde, mara, RA, RM, hold, rowOf, deedOf };
}

test('the service writes the deed into the lent record with the hold, one sequence on; asked again it moves nothing (mutants: the deed unwritten; the hold written without the record)', async (t) => {
  const { S, arde, RA, hold, rowOf, deedOf } = await stood(t);
  const seq = RA.at().seq;
  const r = await hold(arde, RA);
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.equal(r.body.realm.seq, seq + 1, 'the record\'s new sequence, for the home to read');
  assert.equal(RA.at().seq, seq + 1);
  assert.deepEqual(deedOf(RA), { regionIndex: FAR, location: 'Ilessan Hills', mapId: TOWN | 0, buildingKey: KEY });
  assert.deepEqual([rowOf().deed, rowOf().paid, rowOf().price, rowOf().char_id], [1, 0, 0, RA.id], 'held, never bought');
  const again = await hold(arde, RA);
  assert.deepEqual(again.body, { ok: true, repeat: true });
  assert.equal(RA.at().seq, seq + 1, 'a repeat moves nothing');
  // a record that lost the deed (a checkpoint took it back) is written again
  layRecord(S.env, RA.id, { ...recordOf(S.env, RA.id), houses: [] });
  const back = await hold(arde, RA);
  assert.equal(back.body.repeat, true);
  assert.equal(back.body.realm.seq, seq + 2);
  assert.ok(deedOf(RA), 'the deed stands again');
});

test('a hold asked at an old sequence is answered where the record stands, and pays nothing twice (mutants: the route unsaid)', async (t) => {
  const { arde, RA, hold, deedOf } = await stood(t);
  const old = RA.at();
  assert.equal((await hold(arde, RA)).status, 200);
  const replay = await hold(arde, RA, { realm: old });
  assert.deepEqual([replay.status, replay.body.error, replay.body.seq], [409, 'seq', old.seq + 1], 'the act landed: one sequence on');
  assert.equal(RA.at().seq, old.seq + 1);
  assert.ok(deedOf(RA));
});

test('a refused grant writes nothing: the building another\'s, or the region full', async (t) => {
  const { S, arde, mara, RA, RM, hold, rowOf, deedOf } = await stood(t);
  assert.equal((await hold(arde, RA)).status, 200);
  const seq = RM.at().seq;
  const theirs = await hold(mara, RM);
  assert.deepEqual([theirs.status, theirs.body.error], [409, 'home-taken']);
  assert.equal(deedOf(RM), null);
  assert.equal(RM.at().seq, seq, 'Mara\'s record unmoved');
  const full = { ...recordOf(S.env, RM.id), houses: [] };
  for (let i = 1; i <= HOME_CAP; i++) deedIntoSave(full, FAR, { mapId: TOWN, buildingKey: KEY + 10 * i });
  layRecord(S.env, RM.id, full);
  const over = await hold(mara, RM, { buildingKey: KEY + 1 });
  assert.deepEqual([over.status, over.body.error], [400, 'home-full']);
  assert.equal(rowOf(KEY + 1), null, 'the building is not held');
  assert.equal(RM.at().seq, seq);
});

test('the hosts: through a home the hold is a lent act, the route answers where the record stands, and the grant waits for it', () => {
  const w = src('src/scenes/world.js');
  assert.match(w, /if \(onlineHomes && realmSession\?\.home\) return realmGoldAct\(\{ session: realmSession, checkpoint: \(\) => onlineCheckpoint\(\), call: \(realm\) => onlineHomes\.holdDeed\(\{ region, mapId, buildingKey, layout: homeClaimLayout\(mapId\), location, realm \}\) \}\);/);
  assert.match(w, /deedLent: \(\) => !!\(onlineHomes && realmSession\?\.home\),/);
  const idx = src('server-account/src/index.js');
  const route = idx.slice(idx.indexOf("if (path === '/v1/homes/deed') {"), idx.indexOf("if (path === '/v1/homes/inherit') {"));
  assert.match(route, /const said = realmNo\(r\);[^\n]*\n\s*if \(said\) return said;/);
  assert.match(src('src/systems/online/onlineHomes.js'), /if \(r\?\.ok\) return \{ ok: true, repeat: r\.data\?\.repeat === true, \.\.\.realmOf\(r\) \};\n\s*if \(r\?\.error === 'home-taken'\) ensure\(id, \{ force: true \}\);/);
});

test('through a home the bank never offers a deed the realm holds for gold: it passes it by with its words, and no sale is asked; with no home, and for any other deed, the offer stands (mutants: the deed offered at no price; offered with no home; the offer unwired)', () => {
  const houses = createHouses(FAR + 1);
  assert.equal(deedIntoSave({ houses }, FAR, { mapId: TOWN, buildingKey: KEY }), null);
  const deed = regionDeeds(houses, FAR)[0];
  assert.equal(heldDeedOffer(houses, FAR, deed), null, 'no home: the bank buys it as Daggerfall does');
  try {
    setActHome({ lost: null, act: () => Promise.resolve({ ok: false }) }, { houses });
    assert.deepEqual(heldDeedOffer(houses, FAR, deed), { price: 0, crossed: ['The realm holds this deed. It sells for nothing.'] });
    assert.equal(heldDeedOffer(houses, FAR, { ...deed, buildingKey: KEY + 1 }), null, 'a deed the realm did not give');
    assert.equal(heldDeedOffer(houses, FAR, null), null);
  } finally {
    setActHome(null);
  }
  const m = src('src/scenes/worldModes.js');
  assert.ok(m.includes('houseOffers: () => townHouses().map(({ deed, summary }) => heldDeedOffer(playerEntity.houses, bankRegion(), deed) ?? ({'));
  assert.ok(src('src/ui/bankWindow.js').includes('      if (offers[i].crossed) continue;'), 'an offer with words is passed by');
});
