// The staff page's Settlements tab: its view models (staff/app/settlementsModel.js) - the places a search offers from the
// Bay's MAPS.BSA and from the service, merged by map id and ranked, a town past the Bay among them - the one-line words
// for notes and listings, the market acts' forms, and its made-up answers (staff/app/settlementsMock.js).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
// the service's entry first: its modules load in its own order, as every server test loads them
import '../../server-account/src/index.js';
import {
  SUGGESTIONS_MAX, MARKET_REASONS, settlementRefusalWords, mapIdOk, regionNameOf, placeOfBayTown, placeOfServiceRow,
  placesOfFindAnswer, mergePlaces, settlementMatches, suggestionWords, settlementBody, shownPlace, noteMarks, noteFacts,
  removedFacts, listingWhatWords, listingLine, marketActFault, marketActRequest, actDoneWords,
} from '../../staff/app/settlementsModel.js';
import { settlementsMockData, MOCK_SETTLEMENTS } from '../../staff/app/settlementsMock.js';
import { actionsMockAnswer } from '../../staff/app/actionsMock.js';
import { refusalWords } from '../../staff/app/actionsModel.js';
import { REMOVE_REASONS } from '../../server-account/src/staffRealm.js';
import { bayTownsOf } from '../../staff/app/eventPlaces.js';

const ARENA2 = process.env.ARENA2_PATH;
const HAVE_ARENA2 = !!ARENA2 && ['MAPS.BSA', 'CLIMATE.PAK', 'POLITIC.PAK'].every((name) => existsSync(join(ARENA2, name)));
const realSkip = HAVE_ARENA2 ? false : 'ARENA2_PATH not set (sh tools/fetch-data.sh)';
const readArena = (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));

const NOW_SECONDS = 1_800_000_000;
/** A time's words, plain enough to read in a test. */
const whenWordsOf = (seconds) => (Number.isFinite(seconds) && seconds > 0 ? `t${seconds}` : '');

const bayDaggerfall = { name: 'Daggerfall', region: 17, regionName: 'Daggerfall', loc: 0, mapId: 1234, px: 207, py: 213, kind: 'city' };
const bayDaggerton = { name: 'Daggerton Hollow', region: 23, regionName: 'Wayrest', loc: 5, mapId: 5678, px: 700, py: 170, kind: 'village' };
/** A town past the Bay, west of it: its pixel is negative, its region Hammerfell's beyond the Bay. */
const pastBayRow = { map: 9_000_001, name: 'Dagger Rock', px: -140, py: 330, region: 63, at: NOW_SECONDS - 600 };

test("a Bay town keeps its MAPS.BSA name and pixel; a service row past the Bay stands as it is, with its province's name", () => {
  const bay = [bayDaggerfall, bayDaggerton].map(placeOfBayTown);
  const service = placesOfFindAnswer({
    places: [
      { map: 1234, name: 'Wrong Name', px: 1, py: 1, region: 4, at: NOW_SECONDS - 60 },
      pastBayRow,
      { map: -1, name: 'No map', px: 0, py: 0, region: 0 },
      { map: 77, name: '   ', px: 0, py: 0, region: 0 },
    ],
  });
  assert.equal(service.length, 2, 'a row with no map id or no name is no place');
  const merged = mergePlaces(bay, service);
  assert.equal(merged.length, 3, 'one place a map id');
  const daggerfall = merged.find((place) => place.map === 1234);
  assert.equal(daggerfall.name, 'Daggerfall');
  assert.deepEqual([daggerfall.px, daggerfall.py, daggerfall.region], [207, 213, 17]);
  assert.equal(daggerfall.seenAt, NOW_SECONDS - 60, "the service's row says when a game named it");
  const past = merged.find((place) => place.map === pastBayRow.map);
  assert.deepEqual([past.name, past.px, past.py, past.regionName, past.kind], ['Dagger Rock', -140, 330, 'Hammerfell', null]);
});

test('the search ranks names that begin with the text first, then names holding it, and offers at most a dozen', () => {
  const places = mergePlaces([bayDaggerfall, bayDaggerton].map(placeOfBayTown), placesOfFindAnswer({ places: [pastBayRow, { map: 42, name: 'Old Dagger Ford', px: 300, py: 300, region: 20 }] }));
  assert.deepEqual(settlementMatches('dagger', places).map((place) => place.name), ['Dagger Rock', 'Daggerfall', 'Daggerton Hollow', 'Old Dagger Ford']);
  assert.deepEqual(settlementMatches('  DAGGERF ', places).map((place) => place.name), ['Daggerfall']);
  assert.deepEqual(settlementMatches('', places), []);
  const many = Array.from({ length: 40 }, (_, index) => placeOfServiceRow({ map: index, name: `Town ${String(index).padStart(2, '0')}`, px: index, py: 1, region: 1 }));
  assert.equal(settlementMatches('town', many).length, SUGGESTIONS_MAX);
  assert.equal(suggestionWords(placeOfBayTown(bayDaggerfall)), 'Daggerfall · Daggerfall · city');
  assert.equal(suggestionWords(placeOfServiceRow(pastBayRow)), 'Dagger Rock · Hammerfell');
});

test('a region is named on the Bay and past it, and nothing names a region the map does not have', () => {
  assert.equal(regionNameOf(17), 'Daggerfall');
  assert.equal(regionNameOf(63), 'Hammerfell');
  assert.equal(regionNameOf(70), 'Cyrodiil');
  for (const none of [-1, 71, 1.5, null, '17']) assert.equal(regionNameOf(none), '');
  assert.ok(mapIdOk(0) && mapIdOk(0xffffffff));
  for (const bad of [-1, 0x100000000, 1.5, '12', null]) assert.equal(mapIdOk(bad), false);
});

test('a settlement is asked by its map id, with its pixel when it has one, a negative one too', () => {
  assert.deepEqual(settlementBody(placeOfBayTown(bayDaggerfall)), { map: 1234, px: 207, py: 213 });
  assert.deepEqual(settlementBody(placeOfServiceRow(pastBayRow)), { map: 9_000_001, px: -140, py: 330 });
  assert.deepEqual(settlementBody(placeOfServiceRow({ map: 5, name: 'Somewhere', region: 3 })), { map: 5 });
  const shown = shownPlace(placeOfServiceRow({ map: 5, name: 'Somewhere' }), { place: { name: 'Somewhere', px: -3, py: 40, region: 66 } });
  assert.deepEqual([shown.px, shown.py, shown.region, shown.regionName], [-3, 40, 66, 'Sumurset Isle']);
});

test("a note's line says its author, times, reports and marks; a removed note says who removed it", () => {
  const note = { author: 'p1', authorName: 'Sela', at: 100, expiresAt: 900, reports: 3, hidden: true, restored: false };
  assert.deepEqual(noteMarks(note), ['Hidden by reports']);
  assert.deepEqual(noteMarks({ hidden: false, restored: true }), ['Restored']);
  assert.deepEqual(noteMarks({}), []);
  assert.equal(noteFacts(note, whenWordsOf), 'by Sela · posted t100 · runs out t900 · 3 reports · Hidden by reports');
  assert.equal(noteFacts({ author: 'p2', reports: 1, restored: true }, whenWordsOf), 'by p2 · 1 report · Restored');
  assert.equal(
    removedFacts({ authorName: 'Copyhand', removedAt: 500, removedBy: { id: 's1', name: 'Mock Aedra' }, until: 2000 }, whenWordsOf),
    'by Copyhand · removed by Mock Aedra t500 · kept until t2000',
  );
});

test('a listing says what it sells, its units, price in gold or silver, seller and reports in one line', () => {
  assert.equal(listingWhatWords({ type: 'listing', kind: 'item', item: { name: 'Ebony Longsword' } }), 'Ebony Longsword');
  assert.equal(listingWhatWords({ type: 'listing', kind: 'material', material: 'Iron Ore' }), 'Iron Ore');
  assert.equal(listingWhatWords({ type: 'auction', kind: 'piece', item: null }), 'Auction: A crafted piece');
  assert.deepEqual(listingLine({ type: 'listing', kind: 'material', material: 'Iron Ore', units: 40, price: 6, currency: 'marks', sellerName: 'Brenna', reports: 0 }, whenWordsOf), {
    title: 'Iron Ore',
    facts: 'x40 · 6 silver each · seller Brenna',
  });
  assert.deepEqual(listingLine({ type: 'auction', kind: 'piece', units: 1, price: 2500, currency: null, seller: 'p3', endsAt: 77, reports: 2 }, whenWordsOf), {
    title: 'Auction: A crafted piece',
    facts: 'bid 2,500 · seller p3 · ends t77 · 2 reports',
  });
});

test("Pull and Remove need a reason the service takes and a note, and send the listing's id", () => {
  assert.deepEqual(MARKET_REASONS.map((choice) => choice.key), [...REMOVE_REASONS], "the service's own reasons");
  assert.equal(marketActFault('', 'why'), 'staff-reason');
  assert.equal(marketActFault('stolen', 'why'), 'staff-reason');
  assert.equal(marketActFault('other', '   '), 'staff-note');
  assert.equal(marketActFault('duplicated', 'Seen copied'), null);
  assert.deepEqual(marketActRequest('pull', 'L1', 'other', ' because '), { path: '/v1/staff/market/pull', body: { listing: 'L1', reason: 'other', note: 'because' } });
  assert.deepEqual(marketActRequest('remove', 'L2', 'duped-gold', 'x'), { path: '/v1/staff/market/remove', body: { listing: 'L2', reason: 'duped-gold', note: 'x' } });
  assert.match(actDoneWords('note-remove', 'Free gold'), /kept for 30 days/);
  assert.match(actDoneWords('market-pull', 'Iron Ore'), /back to the seller/);
});

test("the tab's refusals have their own words, and any other is the Characters tab's", () => {
  assert.equal(settlementRefusalWords('staff-trail'), "This piece's trail needs checking first.");
  assert.equal(settlementRefusalWords('discord-again'), 'Discord did not confirm your role. Sign in again.');
  assert.equal(settlementRefusalWords('no-note'), 'That note is no longer on the board.');
  assert.equal(settlementRefusalWords('staff-admin'), refusalWords('staff-admin'));
  assert.equal(settlementRefusalWords('something-new'), refusalWords('something-new'));
  assert.equal(settlementRefusalWords('toString'), refusalWords('toString'), 'an inherited name is no refusal of ours');
});

test('the made-up answers: a find by name, a board with notes, removed notes and listings, one town past the Bay', () => {
  const found = settlementsMockData('/v1/staff/settlement/find', { q: 'mock s' }, NOW_SECONDS);
  assert.deepEqual(placesOfFindAnswer(found).map((place) => place.name), ['Mock Stros']);
  assert.ok(MOCK_SETTLEMENTS.some((place) => place.px < 0), 'a town past the Bay, at a negative pixel');
  const answer = actionsMockAnswer('/v1/staff/settlement', { map: MOCK_SETTLEMENTS[2].map, px: -140, py: 330 }, NOW_SECONDS * 1000);
  assert.equal(answer.ok, true);
  assert.equal(answer.data.place.name, 'Mock Stros');
  assert.ok(answer.data.notes.some((note) => note.hidden) && answer.data.notes.some((note) => note.restored));
  assert.equal(answer.data.removed.length, 1);
  assert.ok(answer.data.listings.some((listing) => listing.type === 'auction'));
  for (const listing of answer.data.listings) assert.ok(listingLine(listing, whenWordsOf).facts.includes('seller'));
  assert.equal(actionsMockAnswer('/v1/staff/board/moderate', { id: 'n', act: 'remove' }, NOW_SECONDS * 1000).ok, true);
  assert.equal(actionsMockAnswer('/v1/staff/market/remove', { listing: 'l' }, NOW_SECONDS * 1000).data.until, NOW_SECONDS + 30 * 24 * 3600);
  assert.equal(settlementsMockData('/v1/staff/characters', {}, NOW_SECONDS), null, 'another tab answers its own routes');
});

test("each Bay town's map id is the one the game keys its notice board by, on the player's files", { skip: realSkip }, async () => {
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const maps = new MapsFile();
  maps.load(readArena('MAPS.BSA'), readArena('CLIMATE.PAK'), readArena('POLITIC.PAK'));
  const towns = bayTownsOf(readArena('MAPS.BSA'));
  assert.ok(towns.length > 3000);
  for (const town of towns) assert.equal(town.mapId, maps.getRegion(town.region).mapTable[town.loc].mapId >>> 0, `${town.name}'s map id`);
  const places = mergePlaces(towns.map(placeOfBayTown), []);
  assert.equal(places.length, new Set(towns.map((town) => town.mapId)).size, 'one place a map id');
});
