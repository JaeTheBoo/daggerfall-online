// @ts-check
// The land's questions to the game server's judge (src/net/realm/landLaw.js): a region's climates and a day's
// Motherlode sites. The account service builds on what an answer names, so an answer that is not whole is no answer.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import {
  REGION_LAND_KIND,
  LODE_SITES_KIND,
  landRequest,
  lodeSitesRequest,
  landRegionOf,
  lodeDayOf,
  landAnswerOf,
  lodeSitesAnswerOf,
} from '../../src/net/realm/landLaw.js';
import { WATCH_VEIL_BOX } from '../../src/net/watchReceipt.js';
import { CLIMATES } from '../../src/formats/mapsTables.js';

const ANTICLERE = 21;
/** The last region of the world, past the Bay. */
const LAST_REGION = 70;
/** A day the clock may ask. */
const DAY = 20_400;

/** A whole site, with `change` laid over it. @param {object} [change] */
const site = (change = {}) => ({ k: 0, x: 300, y: 200, climate: CLIMATES.Mountain, region: ANTICLERE, ...change });

test('LAND LAW: a request names its region or its day, and a reader takes only a request of its own kind naming a region of the world or a day a key can name (mutants: the region unread; the day unread)', () => {
  assert.deepEqual(landRequest(ANTICLERE), { k: REGION_LAND_KIND, region: ANTICLERE });
  assert.deepEqual(lodeSitesRequest(DAY), { k: LODE_SITES_KIND, day: DAY });
  assert.equal(landRegionOf(landRequest(ANTICLERE)), ANTICLERE);
  assert.equal(landRegionOf(landRequest(LAST_REGION)), LAST_REGION, 'a region past the Bay');
  for (const region of [-1, LAST_REGION + 1, 2.5, '21', null]) assert.equal(landRegionOf({ k: REGION_LAND_KIND, region }), null, `region ${region}`);
  assert.equal(landRegionOf({ k: LODE_SITES_KIND, region: ANTICLERE }), null, 'another kind');
  assert.equal(landRegionOf(null), null);
  assert.equal(lodeDayOf(lodeSitesRequest(DAY)), DAY);
  for (const day of [-1, 1.5, '20400', null, 10_000_000]) assert.equal(lodeDayOf({ k: LODE_SITES_KIND, day }), null, `day ${day}`);
  assert.equal(lodeDayOf({ k: REGION_LAND_KIND, day: DAY }), null, 'another kind');
});

test('LAND LAW: a land answer is its climates, each once in rising order, none for a region with no land; an answer not ok, too long or naming no climate is none (mutants: the order; the bound; the climate unread)', () => {
  const { Woodlands, Mountain, Desert } = CLIMATES;
  assert.deepEqual(landAnswerOf({ ok: true, climates: [Woodlands, Desert, Woodlands, Mountain] }), [Desert, Mountain, Woodlands]);
  assert.deepEqual(landAnswerOf({ ok: true, climates: [] }), [], 'a region with no land');
  assert.equal(landAnswerOf({ ok: false, why: 'unread' }), null);
  assert.equal(landAnswerOf({ ok: true }), null);
  assert.equal(landAnswerOf({ ok: true, climates: Array.from({ length: 33 }, (_, i) => i) }), null, 'past the most');
  assert.equal(landAnswerOf({ ok: true, climates: Array.from({ length: 32 }, (_, i) => i) })?.length, 32, 'the most');
  for (const climate of [-1, 256, 1.5, '231', null]) assert.equal(landAnswerOf({ ok: true, climates: [Woodlands, climate] }), null, `climate ${climate}`);
  assert.equal(landAnswerOf(null), null);
});

test('LAND LAW: a lodes answer is its sites, each a place in the day once, on a pixel the Watch vouches for, on a mountain or a desert, in a region; one site not whole and the answer is none (mutants: the place; a place twice; the Veil; the climate; the region; the count)', () => {
  const sites = [site(), site({ k: 1, x: -1200, y: 900, climate: CLIMATES.Desert, region: LAST_REGION }), site({ k: 2, climate: CLIMATES.MountainWoods })];
  assert.deepEqual(lodeSitesAnswerOf({ ok: true, sites }), sites);
  assert.deepEqual(lodeSitesAnswerOf({ ok: true, sites: [] }), [], 'a day with no land to rise on');
  assert.deepEqual(lodeSitesAnswerOf({ ok: true, sites: [{ ...site(), extra: 1 }] }), [site()], 'only the site\'s own fields');
  const broken = [
    ['a place past the day', site({ k: 3 })],
    ['no place', site({ k: -1 })],
    ['past the Veil', site({ x: WATCH_VEIL_BOX.x0, y: WATCH_VEIL_BOX.y0 })],
    ['woods', site({ climate: CLIMATES.Woodlands })],
    ['no region', site({ region: LAST_REGION + 1 })],
    ['a pixel not whole', site({ x: 300.5 })],
  ];
  for (const [what, brokenSite] of broken) assert.equal(lodeSitesAnswerOf({ ok: true, sites: [site({ k: 1 }), brokenSite] }), null, what);
  assert.equal(lodeSitesAnswerOf({ ok: true, sites: [site(), site({ x: 400 })] }), null, 'a place twice');
  assert.equal(lodeSitesAnswerOf({ ok: true, sites: [...sites, site({ x: 400 })] }), null, 'past the day\'s three');
  assert.equal(lodeSitesAnswerOf({ ok: false, sites }), null);
  assert.equal(lodeSitesAnswerOf(null), null);
});
