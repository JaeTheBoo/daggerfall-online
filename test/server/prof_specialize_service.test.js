// Specialize at the account service (server-account/src/craftSpecialize.js): a craft at rank 50 rises past it only once
// its player specializes in it, and three crafts at most hold a place past Journeyman. Driven through the real Worker
// over the real migrations.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { standService } from '../accountDb.mjs';
import { trackXpForRank } from '../../src/net/professionLaw.js';

/** Mac with his tracks at `ranks` (`{ smithing: 50 }`), each on its own curve, and the crafts in `places` specialized in. */
async function stood({ ranks = { smithing: 50 }, places = [], env = {} } = {}) {
  const S = await standService({ PROFESSIONS_OPEN: 'on', MARKS_OPEN: 'on', ...env });
  const raw = S.env.DB._raw;
  const mac = await S.seated('Mac');
  for (const [profession, rank] of Object.entries(ranks))
    raw.prepare('INSERT INTO prof_tracks (player, char_id, profession, xp, updated_at) VALUES (?, ?, ?, ?, 1)').run(mac.id, mac.character, profession, trackXpForRank(profession, rank));
  for (const profession of places)
    raw.prepare('INSERT INTO prof_places (player, char_id, profession, at) VALUES (?, ?, ?, 1)').run(mac.id, mac.character, profession);
  const specialize = (profession) => S.call('/v1/prof/specialize', { character: mac.character, profession }, mac.secret);
  const placesNow = () => raw.prepare('SELECT profession FROM prof_places WHERE player = ? AND char_id = ? ORDER BY profession').all(mac.id, mac.character).map((row) => row.profession);
  return { S, raw, mac, specialize, placesNow };
}

test('prof specialize service: a craft at rank 50 is specialized in, its track answered with the place; asked again it answers as made, one place (mutants: the place unwritten; the view unmarked)', async () => {
  const t = await stood();
  const r = await t.specialize('smithing');
  assert.equal(r.status, 200, JSON.stringify(r.body));
  assert.deepEqual([r.body.ok, r.body.track.profession, r.body.track.rank, r.body.track.pastJourneyman], [true, 'smithing', 50, true]);
  assert.deepEqual(t.placesNow(), ['smithing']);
  const again = await t.specialize('smithing');
  assert.equal(again.body.ok, true, JSON.stringify(again.body));
  assert.deepEqual(t.placesNow(), ['smithing']);
  const state = await t.S.call('/v1/prof/state', { character: t.mac.character }, t.mac.secret);
  assert.equal(state.body.tracks.find((view) => view.profession === 'smithing').pastJourneyman, true, 'the state says it too');
});

test('prof specialize service: a discipline named is its craft; a craft already past 50 holds its place by its XP and writes none', async () => {
  const t = await stood({ ranks: { smithing: 50, building: 70 } });
  assert.equal((await t.specialize('jewelcrafting')).body.track.profession, 'smithing');
  const past = await t.specialize('building');
  assert.equal(past.body.ok, true, JSON.stringify(past.body));
  assert.deepEqual(t.placesNow(), ['smithing']);
});

test('prof specialize service: below rank 50, a gathering track, a track never raised, or with every place taken it is refused and writes nothing (mutants: the rank unchecked; the count unread; a gathering track taken)', async () => {
  const low = await stood({ ranks: { smithing: 49 } });
  assert.equal((await low.specialize('smithing')).body.error, 'prof-rank');
  assert.equal((await low.specialize('outfitting')).body.error, 'prof-rank', 'a track never raised');
  const gather = await stood({ ranks: { mining: 50 } });
  assert.equal((await gather.specialize('mining')).body.error, 'prof-specialize');
  const full = await stood({ ranks: { smithing: 50, building: 60, outfitting: 55, provisioning: 50 }, places: ['provisioning'] });
  assert.equal((await full.specialize('smithing')).body.error, 'prof-specialize-full');
  const threePast = await stood({ ranks: { smithing: 50, building: 60, enchanting: 51, alchemy: 51 } });
  assert.equal((await threePast.specialize('smithing')).body.error, 'prof-specialize-full', 'three crafts past 50, Alchemy on its own curve, hold every place');
  for (const t of [low, gather, full, threePast]) assert.deepEqual(t.placesNow(), t === full ? ['provisioning'] : []);
});

test('prof specialize service: Alchemy is specialized in at its own rank 50, beside two crafts past (mutants: the shared curve read)', async () => {
  const t = await stood({ ranks: { alchemy: 50, building: 60, enchanting: 51 } });
  const r = await t.specialize('alchemy');
  assert.equal(r.body.ok, true, JSON.stringify(r.body));
  assert.deepEqual([r.body.track.rank, r.body.track.pastJourneyman], [50, true]);
  assert.deepEqual(t.placesNow(), ['alchemy']);
});

test('prof specialize service: closed professions are refused', async () => {
  const closed = await stood({ env: { PROFESSIONS_OPEN: 'off' } });
  assert.equal((await closed.specialize('smithing')).body.error, 'prof-closed');
  assert.deepEqual(closed.placesNow(), []);
});
