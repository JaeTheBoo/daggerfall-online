// @ts-check
// A gem the service has no record of goes to no other player (server-account/src/gemRecords.js gemRefusal): not by a
// Market listing, by the one door of every route that hands a piece on, or by a trade of two characters.
import test from 'node:test';
import assert from 'node:assert/strict';

import worker from '../../server-account/src/index.js';
import { gemRefusal } from '../../server-account/src/gemRecords.js';
import { ledgerPieces } from '../../server-account/src/judge.js';
import { prepareRealmRecord } from '../../server-account/src/realm.js';
import { SPECIAL_GEMS } from '../../src/net/specialGemLaw.js';
import { realmTradeRefusalText, takeTradeGoods } from '../../src/net/realm/realmTradeLaw.js';
import { mintSpecialGem } from '../../src/systems/gems.js';
import { setGemValue } from '../../src/systems/specialGems/setGems.js';
import { standService, T0 } from '../accountDb.mjs';
import { freshRecord, keepGemRows, specialGem, unknownGem } from '../gemRecords.mjs';
import { freshSave, realmAt, seatRealm } from '../realmSeat.mjs';

const realNow = Date.now;
Date.now = () => T0 * 1000;
test.after(() => {
  Date.now = realNow;
});

/** The service with characters whose saves come in as their pages send them. */
async function stand() {
  const s = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', BOARD_OPEN: 'on' });
  const seat = async (/** @type {string} */ handle) => {
    const who = await s.registered(handle);
    return { who, id: (await seatRealm(s.env, who.secret, handle)).id, handle };
  };
  /** A checkpoint with `items` in the pack, as the character's page sends it. */
  const save = async (/** @type {any} */ { who, id, handle }, /** @type {any[]} */ items) => {
    const at = realmAt(s.env, id);
    const headers = {
      authorization: `Bearer ${who.secret}`,
      'x-realm-lease': at.lease,
      'x-realm-seq': String(at.seq + 1),
    };
    const body = JSON.stringify(freshSave({ name: handle, items }));
    const request = new Request(`https://accounts.invalid/v1/realm/${id}/data`, { method: 'PUT', headers, body });
    const answer = await worker.fetch(request, s.env);
    assert.equal(answer.status, 200);
    assert.equal((await answer.json()).tradeHeld ?? null, null, 'nothing is held yet');
  };
  return { ...s, seat, save, raw: s.env.DB._raw };
}
const offered = (/** @type {any[]} */ ...items) => ({ items: JSON.parse(JSON.stringify(items)), gold: 0 });

test('a gem with no record leaves by no door: not to the Market, not by a route that hands a piece on, and not in a trade; one with its record does', async () => {
  const s = await stand();
  const [ann, bea] = [await s.seat('ann'), await s.seat('bea')];
  const [made, found] = [unknownGem('armour').item, unknownGem('armour')];
  keepGemRows(s.raw, [found]);
  await s.save(ann, [made, found.item]);
  const list = (/** @type {number} */ pick) =>
    s.call(
      '/v1/market/list',
      {
        character: ann.id,
        region: 17,
        kind: 'item',
        item: [made, found.item][pick],
        pick,
        price: 5000,
        hubs: null,
        rid: `gemhandover-0${pick}`,
        currency: 'gold',
        realm: realmAt(s.env, ann.id),
      },
      ann.who.secret,
    );
  const refused = await list(0);
  assert.deepEqual([refused.status, refused.body.error], [409, 'prof-gem-new']);

  const context = {
    db: s.env.DB,
    bucket: s.env.SAVES,
    rand: (/** @type {any} */ bytes) => globalThis.crypto.getRandomValues(bytes),
    nowS: T0,
  };
  /** The record's piece at `pick` handed out, by a move that is for another player or is not. */
  const handOut = (/** @type {number} */ pick, /** @type {boolean} */ outbound) =>
    prepareRealmRecord(
      /** @type {any} */ (context),
      ann.who.id,
      realmAt(s.env, ann.id),
      (record) => (takeTradeGoods(record, offered(record.items[pick]), [pick]) ? null : 'gone'),
      { outbound },
    );
  assert.deepEqual(await handOut(0, true), { error: 'prof-gem-new' });
  assert.equal((await handOut(0, false)).error, undefined, 'its own character may still use it');
  assert.equal((await handOut(1, true)).error, undefined);

  const half = (/** @type {any} */ side, /** @type {string} */ sid, ...rest) => {
    const [give, get, pick] = rest;
    return s.call('/v1/realm/trade', { ...realmAt(s.env, side.id), sid, give, get, pick }, side.who.secret);
  };
  assert.deepEqual((await half(bea, 'gemtrade1', offered(), offered(made), [])).body, { state: 'waiting' });
  assert.deepEqual((await half(ann, 'gemtrade1', offered(made), offered(), [0])).body, {
    state: 'refused',
    why: 'prof-gem-new',
  });
  assert.deepEqual((await half(ann, 'gemtrade2', offered(made), offered(), [0])).body, { state: 'waiting' });
  assert.deepEqual((await half(bea, 'gemtrade2', offered(), offered(made), [])).body, {
    state: 'refused',
    why: 'prof-gem-new',
  });
  assert.match(realmTradeRefusalText('prof-gem-new'), /found a moment ago/);
  assert.deepEqual((await half(bea, 'gemtrade3', offered(), offered(found.item), [])).body, { state: 'waiting' });
  assert.equal((await half(ann, 'gemtrade3', offered(found.item), offered(), [1])).body.state, 'done');
});

test('only the gems that leave are asked about, loose or set in a piece', async () => {
  const s = await stand();
  const [gem] = SPECIAL_GEMS;
  const [kept, unproved] = [specialGem(gem), freshRecord()];
  keepGemRows(s.raw, [kept]);
  const piece = (/** @type {string} */ uid, /** @type {string} */ record) => ({
    group: 'Weapons',
    templateIndex: 120,
    material: 5,
    rarity: 'rare',
    uid,
    sockets: [setGemValue(gem.id, record)],
  });
  const [good, bad] = [piece('a'.repeat(16), kept.item.provenance), piece('b'.repeat(16), unproved)];
  const refusal = (/** @type {any[]} */ items, /** @type {any[]} */ ...leaving) =>
    gemRefusal(
      s.env.DB,
      ledgerPieces({ items }),
      ledgerPieces({ items: leaving }).map((followed) => followed.key),
    );
  assert.equal(await refusal([good, bad], good), null);
  assert.equal(await refusal([good, bad], bad), 'prof-gem-new');
  const loose = mintSpecialGem(gem.id, freshRecord());
  assert.equal(await refusal([good, loose]), null, 'none leaves');
  assert.equal(await refusal([good, loose], loose), 'prof-gem-new');
});
