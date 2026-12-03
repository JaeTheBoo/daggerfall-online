// The staff page's Events tab: its monster names held to the game's (tools/eventKinds.mjs), its town reader held to
// the game's own place list on the player's files, and its view models (staff/app/eventsModel.js) - the timers, the
// facts, the town search and the map click's snap, and a form whose body the service's own staging takes.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync, existsSync } from 'node:fs';
import { join } from 'node:path';
// the service's entry first: its modules load in its own order, as every server test loads them
import '../../server-account/src/index.js';
import { stagedEvent } from '../../server-account/src/staffEvents.js';
import { toyboxStaffEvent } from '../../src/net/staffEvent/toyboxEvent.js';
import { eventKinds } from '../../tools/eventKinds.mjs';
import { KIND_GROUPS, KIND_NAME } from '../../staff/app/monsterKinds.js';
import { bayTownsOf, pastBayCities, TOWN_KINDS } from '../../staff/app/eventPlaces.js';
import {
  durationWords, eventTimer, eventKindWords, eventKindOf, activeEvents, eventMarker, eventFacts, townMatches, snapToTown,
  nearestTown, placeOfTown, placeOfSpot, staffEventBody, staffEventFormFault, toyboxBody, toyboxFault, faultWords,
  STAFF_FORM_DEFAULTS, EVENT_COLOURS, SNAP_PIXELS, FAMILIES,
  BOSS_CONFIRM_WORDS, startConfirmWords,
} from '../../staff/app/eventsModel.js';
import { createEventsMock } from '../../staff/app/eventsMock.js';
import { INVASION_FAMILIES } from '../../src/systems/toybox/toyboxLaw.js';

const ARENA2 = process.env.ARENA2_PATH;
const HAVE_ARENA2 = !!ARENA2 && ['MAPS.BSA', 'CLIMATE.PAK', 'POLITIC.PAK'].every((name) => existsSync(join(ARENA2, name)));
const realSkip = HAVE_ARENA2 ? false : 'ARENA2_PATH not set (sh tools/fetch-data.sh)';
const readArena = (name) => new Uint8Array(readFileSync(join(/** @type {string} */ (ARENA2), name)));

const NOW = 1_800_000_000_000;
const MINUTE = 60_000;
const DAGGERFALL = { name: 'Daggerfall', region: 17, regionName: 'Daggerfall', loc: 1231, mapId: 1291010263, px: 207, py: 213, kind: 'city' };
const DAGGERFALL_HAMLET = { name: 'Daggerford', region: 17, regionName: 'Daggerfall', loc: 40, px: 210, py: 216, kind: 'hamlet' };
const WAYREST = { name: 'Wayrest', region: 23, regionName: 'Wayrest', loc: 601, px: 859, py: 244, kind: 'city' };

test("the page's monster names are the game's own, as tools/eventKinds.mjs makes them", () => {
  assert.deepEqual(
    KIND_GROUPS.map((group) => ({ group: group.group, kinds: group.kinds.map(([kind, name]) => [kind, name]) })),
    eventKinds(),
    'run the tool again when the game adds a monster',
  );
  assert.equal(KIND_NAME.get(7), 'Orc');
  assert.ok(!KIND_NAME.has(39) && !KIND_NAME.has(146), 'the two the event law refuses are left out');
  assert.ok(INVASION_FAMILIES.every((family) => KIND_NAME.has(family.boss) && family.kinds.every((kind) => KIND_NAME.has(kind))), 'every family is named');
});

test("the Bay's towns are the game's own on the player's files: each name, region, location and pixel", { skip: realSkip }, async () => {
  const { MapsFile } = await import('../../src/formats/mapsFile.js');
  const { staffPlaces } = await import('../../src/net/staffPlaces.js');
  const maps = new MapsFile();
  maps.load(readArena('MAPS.BSA'), readArena('CLIMATE.PAK'), readArena('POLITIC.PAK'));
  const game = [];
  for (let region = 0; region < maps.regionCount; region++) {
    for (const place of staffPlaces(maps, region).list) if (place.kind === 'town') game.push(`${region}:${place.loc}:${place.name}:${place.px}:${place.py}`);
  }
  const page = bayTownsOf(readArena('MAPS.BSA'));
  assert.deepEqual(page.map((town) => `${town.region}:${town.loc}:${town.name}:${town.px}:${town.py}`).sort(), game.sort());
  assert.ok(page.length > 3000);
  assert.deepEqual(page.find((town) => town.name === 'Daggerfall' && town.kind === 'city'), DAGGERFALL);
  assert.ok(page.every((town) => Object.values(TOWN_KINDS).includes(town.kind)));
});

test('bytes that are no MAPS.BSA give no towns, and the cities past the Bay stand outside it, each in its province', () => {
  assert.deepEqual(bayTownsOf(null), []);
  assert.deepEqual(bayTownsOf(new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8])), []);
  const cities = pastBayCities();
  assert.ok(cities.length > 40);
  assert.ok(cities.every((city) => city.past && city.loc === -1 && city.region >= 62 && city.region <= 70), 'a bare spot each, in a province region');
  assert.ok(cities.every((city) => !(city.px >= 0 && city.px <= 999 && city.py >= 0 && city.py <= 499)), 'none on the Bay\'s own map');
  assert.equal(cities.find((city) => city.name === 'Imperial City')?.regionName, 'Cyrodiil');
});

test('an event\'s timer: a toybox event waits, an event with an end counts down, one with none runs on, one past its end is up', () => {
  assert.deepEqual([durationWords(45_000), durationWords(252_000), durationWords(3_900_000)], ['45 s', '4 min 12 s', '1 h 05 min']);
  const invasion = { at: NOW - MINUTE, go: NOW + 5 * MINUTE, ue: NOW + 125 * MINUTE, tb: 1, fm: 3 };
  assert.deepEqual(eventTimer(invasion, NOW), { phase: 'waiting', milliseconds: 5 * MINUTE, words: 'begins in 5 min 00 s' });
  assert.equal(eventTimer(invasion, NOW + 6 * MINUTE).phase, 'running');
  assert.deepEqual(eventTimer({ at: NOW - MINUTE, ue: NOW + 2 * MINUTE }, NOW).words, '2 min 00 s left');
  assert.equal(eventTimer({ at: NOW - MINUTE, ue: 0 }, NOW).phase, 'endless');
  assert.equal(eventTimer({ at: NOW - 2 * MINUTE, ue: NOW - MINUTE }, NOW).phase, 'over');
  assert.deepEqual([eventKindWords({ tb: 1, fm: 3 }), eventKindWords({ tb: 2 }), eventKindWords({})], ['Invasion: Orcs', 'Dragon Attack', 'Staff event']);
  assert.equal(eventKindOf({ tb: 2 }), 'dragon');
});

test('the live events are the map\'s markers, each in its kind\'s colour, and an event\'s facts say what it is', () => {
  const rows = [
    { id: 'a', state: 'live', at: NOW / 1000 - 60, kills: 9, boss: 'up', fighters: 3, staff: { name: 'Chief' }, top: [['Ann', 5, 1]], ev: { px: 207, py: 213, nm: 'Daggerfall', loc: 1231, mt: [7], n: 30, m: 12, b: 24, bs: 200, bh: 10, hp: 0, eb: 1, at: NOW - MINUTE, ue: NOW + MINUTE } },
    { id: 'b', state: 'starting', at: NOW / 1000, kills: 30, boss: 'none', fighters: 0, staff: { name: 'Chief' }, ev: { px: 859, py: 244, nm: 'Wayrest', loc: 601, mt: [25], n: 500, m: 105, b: 31, bs: 300, bh: 10, hp: 60000, eb: 1, at: NOW, go: NOW + 10 * MINUTE, ue: NOW + 130 * MINUTE, tb: 1, fm: 0 } },
    { id: 'c', state: 'ended', ev: { px: 1, py: 1, nm: 'Gone', loc: -1, at: NOW - 9 * MINUTE, ue: 0 } },
  ];
  assert.deepEqual(activeEvents(rows).map((row) => row.id), ['a', 'b']);
  const marker = eventMarker(rows[1], NOW);
  assert.deepEqual([marker.x, marker.y, marker.colour, marker.live], [859, 244, EVENT_COLOURS.invasion, false]);
  assert.equal(marker.tip[0], 'Invasion: Daedra');
  assert.match(marker.tip[1], /^begins in 10 min/, 'the time left has a line of its own, so the tip never cuts it');
  const facts = new Map(eventFacts(rows[0], NOW, (seconds) => `at ${seconds}`));
  assert.equal(facts.get('Kills'), '9 of 12');
  assert.equal(facts.get('Monsters'), '30 of Orc');
  assert.equal(facts.get('Mini boss'), 'Orc Warlord, 200% size, 10 times its health');
  assert.equal(facts.get('Boss'), 'up and fighting');
  assert.equal(new Map(eventFacts(rows[1], NOW, String)).get('Wave'), '5 of 10', 'waves of 6, 7, 8 and 9 make thirty kills: the fifth is under way');
  assert.match(new Map(eventFacts({ ...rows[0], ev: { ...rows[0].ev, loc: -1 } }, NOW, String)).get('Place'), /bare spot/);
});

test('a typed name finds the towns that begin with it first; a map click stands at the town within reach, or at a bare spot', () => {
  const towns = [DAGGERFALL, DAGGERFALL_HAMLET, WAYREST, { ...DAGGERFALL, name: 'Old Daggerfall', loc: 7, px: 300, py: 300 }];
  assert.deepEqual(townMatches('dagger', towns).map((town) => town.name), ['Daggerfall', 'Daggerford', 'Old Daggerfall']);
  assert.deepEqual(townMatches('  ', towns), []);
  assert.equal(snapToTown(209, 214, towns)?.town.name, 'Daggerfall', 'the nearest of two near towns');
  assert.equal(snapToTown(207 + SNAP_PIXELS + 1, 213 - 40, towns), null, 'nothing within reach');
  assert.equal(nearestTown(600, 260, towns)?.name, 'Wayrest');
  assert.deepEqual(placeOfTown(DAGGERFALL), { rg: 17, loc: 1231, px: 207, py: 213, nm: 'Daggerfall', ct: 1, area: false, past: false });
  const past = placeOfTown(pastBayCities()[0]);
  assert.deepEqual([past.loc, past.ct, past.area, past.past], [-1, 0, true, true], 'a city past the Bay is a bare spot');
  assert.deepEqual(placeOfSpot(500, 260, 'Iliac Bay', 23), { rg: 23, loc: -1, px: 500, py: 260, nm: 'Iliac Bay', ct: 0, area: true, past: false });
});

test("a staff event's form: the defaults at a town are a body the service's own staging takes, and each field the law refuses is named", () => {
  const place = placeOfTown(DAGGERFALL);
  const form = { ...STAFF_FORM_DEFAULTS, kinds: [...STAFF_FORM_DEFAULTS.kinds] };
  assert.equal(staffEventFormFault(form, place, NOW), null);
  const body = staffEventBody(form, place);
  assert.equal(body.op, 'start');
  assert.ok(stagedEvent(body.ev, 'pageform01', NOW / 1000, 'Chief'), "the service's staging takes the page's body whole");
  assert.ok(stagedEvent(staffEventBody(form, placeOfSpot(5000, -3000, 'Open sea')).ev, 'pageform02', NOW / 1000, 'Chief'), 'and a bare spot past the Bay');
  const faultOf = (change, at = place) => staffEventFormFault({ ...form, ...change }, at, NOW);
  assert.equal(faultOf({}, null), 'place');
  assert.equal(faultOf({ kinds: [] }), 'monsters');
  assert.equal(faultOf({ kinds: Array.from({ length: 13 }, (_, index) => index) }), 'monsters');
  assert.equal(faultOf({ kinds: [39] }), 'monsters', 'a kind the law bars');
  assert.equal(faultOf({ total: 0 }), 'total');
  assert.equal(faultOf({ total: 10, meter: 11 }), 'meter');
  assert.equal(faultOf({ size: 140 }), 'size');
  assert.equal(faultOf({ healthTimes: 101 }), 'health');
  assert.equal(faultOf({ minutes: 1441 }), 'runs');
  assert.equal(faultOf({ minutes: Number.NaN }), 'runs');
  assert.equal(faultOf({}, { ...place, loc: 5, px: 1500 }), 'town', "a Bay town's index off the Bay's map");
  assert.match(faultWords('meter'), /kill meter/);
  assert.equal(faultWords(null), '');
});

test('an invasion or a dragon attack comes down on a town of the Bay, and its body is what the toybox stages', () => {
  const place = placeOfTown(WAYREST);
  assert.equal(toyboxFault('invasion', 'orcs', place), null);
  assert.equal(toyboxFault('dragon', null, place), null);
  assert.equal(toyboxFault('invasion', 'gnomes', place), 'family');
  assert.equal(toyboxFault('dragon', null, placeOfSpot(500, 260, 'Iliac Bay')), 'town');
  assert.equal(toyboxFault('dragon', null, null), 'place');
  const body = toyboxBody('invasion', 'orcs', place);
  assert.deepEqual(body, { op: 'toybox', kind: 'invasion', city: { rg: 23, loc: 601, px: 859, py: 244, nm: 'Wayrest' }, family: 'orcs' });
  assert.ok('ev' in toyboxStaffEvent({ kind: body.kind, place: body.city, family: body.family, id: 'pagetoybox1', at: NOW, by: 'Chief' }));
  assert.equal('family' in toyboxBody('dragon', 'orcs', place), false);
  assert.deepEqual(FAMILIES.map((family) => family.key), INVASION_FAMILIES.map((family) => family.id));
});

test('the made-up events answer as the routes do: a start, a boss call, an end, and a full book', () => {
  let clock = NOW;
  const mock = createEventsMock(() => clock);
  const first = mock.answer('/v1/staff/events', {});
  assert.ok(first.ok && first.data.events.length === 3 && first.data.max === 4);
  const started = mock.answer('/v1/staff/event', staffEventBody({ ...STAFF_FORM_DEFAULTS, kinds: [7] }, placeOfTown(DAGGERFALL)));
  assert.ok(started.ok && started.data.event.state === 'live');
  clock += MINUTE;
  assert.equal(mock.answer('/v1/staff/event', { op: 'boss', id: started.data.event.id }).data.event.boss, 'due');
  assert.equal(mock.answer('/v1/staff/event', { op: 'end', id: started.data.event.id }).data.event.state, 'ended');
  assert.deepEqual(mock.answer('/v1/staff/event', { op: 'end', id: started.data.event.id }), { ok: false, error: 'event-gone', status: 404 });
  mock.answer('/v1/staff/event', toyboxBody('dragon', null, placeOfTown(WAYREST)));
  mock.answer('/v1/staff/event', toyboxBody('dragon', null, placeOfTown(WAYREST)));
  assert.deepEqual(mock.answer('/v1/staff/event', toyboxBody('dragon', null, placeOfTown(WAYREST))), { ok: false, error: 'event-full', status: 409 });
});

test("every act players see asks first: Start Event names the event and its place, or the Abyss Dungeon's lane, and Call mini boss says what it does", () => {
  assert.equal(startConfirmWords('invasion', { nm: 'Daggerfall' }, ''), 'Start Invasion at Daggerfall now? Every player online sees it.');
  assert.equal(startConfirmWords('abyss', null, 'the west lane'), 'Raise an Abyss Dungeon in the west lane now? Every player online sees it.');
  assert.match(BOSS_CONFIRM_WORDS, /mini boss/);
});
