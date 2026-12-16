// A town's roads' word readied before its first tick (scenes/livingWorld/livingWarm.js, livingBooks.js warmSteps): the
// trips of the town and of the towns about it asked a traveller a step into the trips' own book, so the tick's asks
// make nothing new - the same trips and visitors a cold ask gives - worked a slice a turn, and never waited on for long.
import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { synthMap } from '../lwRoads.mjs';
import { TripBook, createLivingBooks, livingBooksNow } from '../../src/scenes/livingWorld/livingBooks.js';
import { runSliced, warmLivingTown, LIVING_WARM_SLICE_MS, LIVING_WARM_WAIT_MS } from '../../src/scenes/livingWorld/livingWarm.js';
import { createRelations } from '../../src/systems/livingWorld/relations.js';
import { townTrips, visitorsOf, CALENDAR_MPM, TRIP_REACH_PX } from '../../src/systems/livingWorld/trips.js';

/** The living world's books over the synthetic map, the ways counted as they are asked. */
function host() {
  const m = synthMap({ dives: true, n: 9 });
  const byId = new Map(m.towns.map((t) => [t.mapId, t]));
  const counts = { routeAsks: 0, fresh: 0 };
  const world = { ...m.world, routeOf: (a, b) => { counts.routeAsks++; return m.world.routeOf(a, b); } };
  const rel = createRelations();
  const book = new TripBook();
  const books = createLivingBooks({ book, world, townOfId: (id) => byId.get(id) ?? null, relations: () => rel, mpm: () => CALENDAR_MPM, fresh: () => { counts.fresh++; } });
  world.holderOf = (res, k) => books.placeOf(res, k).holder;
  const o = () => ({ mpm: CALENDAR_MPM, memo: book });
  const town = m.towns[Math.floor(m.towns.length / 2)];
  return { m, world, book, books, counts, o, town };
}
const DAY = 40, NOON = DAY * 1440 + 240 + 720;
const idsOf = (list) => (list ?? []).map((x) => x.id ?? x.trip?.id).sort();

test('the warm asks the town\'s trips and those of every town about it a traveller a step, and the tick\'s asks then make nothing new - the trips and visitors a cold ask gives', () => {
  const cold = host();
  const coldTrips = townTrips(cold.town, NOON, cold.world, cold.o()), coldVisitors = visitorsOf(cold.town, DAY, cold.world, cold.o());
  assert.ok(coldTrips !== undefined && coldVisitors !== undefined && cold.counts.routeAsks > 0, 'a cold ask asks ways');

  const h = host();
  let steps = 0;
  for (const _ of h.books.warmSteps(h.town, DAY)) steps++;
  const near = [...h.world.townsNear(h.town.px, h.town.py, TRIP_REACH_PX)];
  assert.ok(near.length > 2, 'towns about it');
  assert.ok(steps >= near.length - 1, `a step a town at the least (${steps} steps, ${near.length} towns)`);
  for (const t of [h.town, ...near]) assert.ok(h.book.has(`town:${t.mapId}:${DAY}`), `town ${t.mapId}'s day is in the book`);
  assert.ok(h.counts.fresh >= 1, 'the book kept to the network first');
  const asked = h.counts.routeAsks;
  const trips = townTrips(h.town, NOON, h.world, h.o()), visitors = visitorsOf(h.town, DAY, h.world, h.o());
  assert.equal(h.counts.routeAsks, asked, 'the tick\'s asks find the book warm: no way asked again');
  assert.deepEqual(idsOf(trips), idsOf(coldTrips), 'the same trips');
  assert.deepEqual(idsOf(visitors), idsOf(coldVisitors), 'the same visitors');
  assert.equal(livingBooksNow(), h.books, 'the world\'s books are the last made');
});

test('steps are worked a slice a turn, with a wait between, and a step that throws ends the warm quietly', async () => {
  let t = 0, waits = 0, made = 0;
  function* steps() { for (let i = 0; i < 10; i++) { made++; t += 1; yield; } }
  const done = await runSliced(steps(), { sliceMs: 3, now: () => t, wait: async () => { waits++; } });
  assert.equal(done, true);
  assert.equal(made, 10);
  assert.equal(waits, 3, 'three steps a slice of 3 ms: a wait after each full slice');
  assert.ok(LIVING_WARM_SLICE_MS > 0 && LIVING_WARM_SLICE_MS <= 4, 'a slice a frame can spare');
  const said = [];
  function* bad() { yield; throw new Error('a way unread'); }
  assert.equal(await runSliced(bad(), { now: () => 0, wait: async () => {}, log: { warn: (...a) => said.push(a.join(' ')) } }), false);
  assert.equal(said.length, 1);
});

test('a build waits on its town\'s warm only a short while, and not at all where no books stand', async () => {
  assert.equal(await warmLivingTown({}, 1, { books: () => null }), false);
  assert.equal(await warmLivingTown({}, 1, { books: () => ({}) }), false, 'books that warm nothing');
  // done before the wait is over: its answer
  const asked = [];
  const quick = await warmLivingTown({ mapId: 5 }, 9, { books: () => ({ warmSteps: (town, day) => { asked.push([town.mapId, day]); return [][Symbol.iterator](); } }), run: async () => true, after: () => new Promise(() => {}) });
  assert.equal(quick, true);
  assert.deepEqual(asked, [[5, 9]]);
  // still working when the wait is over: the build goes on, the warm with it
  let finish = null;
  const slow = warmLivingTown({}, 1, { books: () => ({ warmSteps: () => [][Symbol.iterator]() }), run: () => new Promise((r) => { finish = r; }), after: async () => {} });
  assert.equal(await slow, false);
  finish(true);
  assert.ok(LIVING_WARM_WAIT_MS >= 500 && LIVING_WARM_WAIT_MS <= 5000);
});

test('the build begins the warm as it makes the town\'s people and waits on it before it publishes, unless the land in view is owed (then its people wait: test/scenes/landfirst.test.js)', () => {
  const pb = readFileSync(new URL('../../src/scenes/pixelBuild.js', import.meta.url), 'utf8');
  const made = pb.indexOf('population = livingWorldOn() ? new LivingTown(nav, {'), begun = pb.indexOf('made.livingWarm = warmLivingTown(livingTown, population.dayOf(population.o.clock()));'), waited = pb.indexOf('await made.livingWarm;'), published = pb.indexOf('swap.publish(px, py, key, made, {');
  assert.ok(made > 0 && begun > made && waited > begun && published > waited, 'made, begun, waited on, published - in that order');
});
