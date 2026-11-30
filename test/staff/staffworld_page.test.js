// The staff page's world events (staff/app/worldEvents.js): each kind's timer held to its own law at the law's own
// instants, the wild dragon shown only once landed whatever the hub said, the rows' places (an agreed site, a ketch's
// city, an Abyss region's towns, a seat's pixel) and their markers, and the Abyss start's lanes and regions.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import {
  gateTimer, serpentTimer, ketchTimer, abyssTimer, windowTimer, dragonShown, worldRows, worldMarker, laneWords, abyssLanes, abyssRegions,
  regionSpot, townNamed, WORLD_KINDS,
} from '../../staff/app/worldEvents.js';
import { gateAt } from '../../src/net/gate/gateLaw.js';
import { serpentAt } from '../../src/net/serpent/serpentLaw.js';
import { ketchVoyageAt, KT_STATION_CITIES } from '../../src/net/ketch/ketchLaw.js';
import { REGION_NAMES, BAY_REGION_COUNT } from '../../src/formats/mapsTables.js';

const NOW = Date.UTC(2026, 10, 29, 18, 0, 0);
const MINUTE = 60_000;
const TOWNS = [
  { name: 'Daggerfall', region: 17, regionName: 'Daggerfall', loc: 1231, px: 207, py: 213, kind: 'city' },
  { name: 'Glenpoint', region: 17, regionName: 'Daggerfall', loc: 3, px: 201, py: 221, kind: 'village' },
  { name: 'Solitude', region: 64, regionName: 'Skyrim', loc: -1, px: 1500, py: -200, kind: 'city', past: true },
];

test("a gate's and the serpent's timer read their laws' own instants: each phase from its instant on", () => {
  const times = gateAt(NOW, 0);
  const gate = { lane: 0, n: times.day, ...times, site: null, fell: false };
  assert.equal(gateTimer(gate, times.omenAt - 1).phase, 'quiet');
  assert.equal(gateTimer(gate, times.omenAt).phase, 'omen');
  assert.equal(gateTimer(gate, times.riseAt).phase, 'rising');
  assert.equal(gateTimer(gate, times.openAt).phase, 'open');
  assert.equal(gateTimer(gate, times.sealAt).phase, 'sealed');
  assert.equal(gateTimer(gate, times.wrathAt).phase, 'gone');
  assert.match(gateTimer(gate, times.openAt + MINUTE).words, /^open, it seals in /);
  assert.equal(gateTimer({ ...gate, fell: true }, times.openAt).phase, 'fallen');

  const serpent = serpentAt(NOW);
  const row = { n: serpent.day, ...serpent, site: null, fell: false };
  assert.deepEqual(
    [serpent.omenAt - 1, serpent.omenAt, serpent.riseAt, serpent.sealAt, serpent.soundAt].map((at) => serpentTimer(row, at).phase),
    ['quiet', 'omen', 'hunt', 'late', 'gone'],
  );
});

test("a ketch's phase is her law's at every instant of her voyage", () => {
  const voyage = ketchVoyageAt(NOW, 0);
  const row = { lane: 0, ...voyage, city: KT_STATION_CITIES[0] };
  for (const at of [voyage.sightAt - 1, voyage.sightAt, voyage.at - 1, voyage.at, voyage.departAt - 1, voyage.departAt, voyage.endAt - 1]) {
    const law = ketchVoyageAt(at, 0);
    const lawPhase = law.n === voyage.n ? law.phase : 'away';
    assert.equal(ketchTimer(row, at).phase, lawPhase, `at ${at - voyage.at} ms from her arrival`);
  }
});

test('the Abyss, raids and battles say their state; a wild dragon is never shown before it lands', () => {
  assert.match(abyssTimer({ phase: 'risen', until: NOW + 60 * MINUTE }, NOW).words, /^risen, not yet found, it fades in 1 h/);
  assert.match(abyssTimer({ phase: 'found', finder: 'Sela', until: NOW + MINUTE }, NOW).words, /^found by Sela/);
  assert.equal(abyssTimer({ phase: 'gone', nextAt: null }, NOW).words, 'none stands');
  assert.deepEqual([windowTimer(NOW + 1, NOW + 2, NOW).phase, windowTimer(NOW, NOW + 2, NOW).phase, windowTimer(NOW - 2, NOW, NOW).phase], ['coming', 'running', 'over']);
  const dragon = { w: 1, landAt: NOW + 1, leaveAt: NOW + 40 * MINUTE, px: 600, py: 140, cell: 16, shiny: false };
  assert.equal(dragonShown(dragon, NOW), false);
  assert.equal(dragonShown(dragon, NOW + 1), true);
  const early = worldRows({ dragons: [dragon] }, [], TOWNS, NOW);
  assert.deepEqual(early, [], 'a hub that said one early still shows none');
  assert.equal(worldRows({ dragons: [dragon] }, [], TOWNS, NOW + 1)[0].kind, 'wilddragon');
});

test("each row's place: an agreed site, a ketch's city, an Abyss region's towns, a seat's pixel; none where none is known", () => {
  const times = gateAt(NOW, 0);
  const world = {
    gates: [
      { lane: 0, n: times.day, ...times, site: { px: 189, py: 196, nm: 'Glenpoint' }, fell: false },
      { lane: 3, n: times.day, ...times, site: null, fell: false },
    ],
    ketches: [{ lane: 3, n: 1, phase: 'docked', sightAt: NOW - 2 * 60 * MINUTE, at: NOW - 60 * MINUTE, departAt: NOW + 60 * MINUTE, endAt: NOW + 105 * MINUTE, city: 'Solitude' }],
    abyss: [{ lane: 0, s: 3, phase: 'risen', r: 17, at: NOW, until: NOW + 60 * MINUTE, nextAt: null }],
    raids: [{ key: '17:3:900', region: 17, startAt: NOW + MINUTE, endAt: NOW + 11 * MINUTE, target: 20, party: 1, px: 201, py: 221 }],
    starfall: { runs: false, festival: null, stars: [] },
    elite: { live: 0, between: true, until: null },
  };
  const seats = [{ key: 9, kind: 'siege', tier: 'palace', startsAt: NOW / 1000 + 60, endsAt: NOW / 1000 + 1800, name: 'Wayrest', region: 23, px: 859, py: 244 }];
  const rows = worldRows(world, seats, TOWNS, NOW - 20 * MINUTE);
  const byId = new Map(rows.map((row) => [row.id, row]));
  const placed = (id) => [byId.get(id)?.x, byId.get(id)?.y];
  assert.deepEqual(placed(`gate:0:${times.day}`), [189, 196]);
  assert.deepEqual(placed(`gate:3:${times.day}`), [undefined, undefined], 'no site agreed: listed, not placed');
  assert.deepEqual(placed('ketch:3'), [1500, -200], 'her city, past the Bay');
  assert.deepEqual(placed('abyss:0'), [204, 217], "the middle of its region's towns");
  assert.deepEqual(placed('raid:17:3:900'), [201, 221]);
  assert.deepEqual(placed('seat:9:' + (NOW / 1000 + 60)), [859, 244]);
  assert.equal(byId.get('starfall').timer.words, 'no star falls: no festival is set');
  assert.equal(byId.get('elite').timer.words, 'none live');
  const resting = worldRows({ abyss: [{ lane: 1, phase: 'gone', nextAt: NOW + 30 * MINUTE }, { lane: 2, phase: 'gone', nextAt: NOW + 10 * MINUTE }] }, [], TOWNS, NOW);
  assert.deepEqual(resting.map((row) => [row.id, row.timer.words]), [['abyss:resting', 'none stands on 2 lanes, the soonest may rise in 10 min 00 s']], 'the lanes at rest are one line');
  assert.equal(worldMarker(byId.get('elite')), null, 'an Elite Breach has no place');
  const marker = worldMarker(byId.get(`gate:0:${times.day}`));
  assert.deepEqual([marker.id, marker.x, marker.colour, marker.tip.length], [`w:gate:0:${times.day}`, 189, WORLD_KINDS[0].colour, 2]);
  assert.deepEqual(regionSpot(99, TOWNS), null);
  assert.equal(townNamed('daggerfall', TOWNS).loc, 1231);
});

test("an Abyss start's lanes are the hub's, a standing one marked; its regions the census's, the great cities and the lane's own", () => {
  assert.equal(laneWords(0), 'the Iliac Bay');
  assert.equal(laneWords(3), 'Skyrim');
  const lanes = abyssLanes({ abyss: [{ lane: 0, phase: 'found' }, { lane: 3, phase: 'gone' }] });
  assert.deepEqual(lanes, [{ lane: 0, words: 'the Iliac Bay', standing: true }, { lane: 3, words: 'Skyrim', standing: false }]);
  assert.deepEqual(abyssLanes(null), []);
  const bay = abyssRegions(0);
  assert.deepEqual(bay.slice(0, 2).map((choice) => choice.key), [-2, -1]);
  assert.equal(bay.length, 2 + BAY_REGION_COUNT);
  assert.deepEqual(abyssRegions(3).map((choice) => [choice.key, choice.words]).slice(2), [[BAY_REGION_COUNT + 2, REGION_NAMES[BAY_REGION_COUNT + 2]]]);
});
