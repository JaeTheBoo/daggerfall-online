// The play tour under GS_CELL_PACE=own and GS_PLACES=on (game-server/src/cellPace.js, fieldBody.js): scripted players
// on a real game server in this process (tools/lib/playStage.mjs), the body of a cell held to its character's own
// pace on what its record holds to carry it. A journey's pace counts along the line its page names (src/scenes/
// gsTripTell.js, the bots run the page's own), at the pace the server decides from the ground (a road's, the open
// ground's), or the judge let one go to a far pixel; a wagon's rider is carried by the body beside it; a fall is the
// ground's; a Recall's anchor, a journey's end and a respawn are causes. The cheats are each held: a fast motor, a
// warp, a journey's clock with no journey named or kept after one ends, a road's pace off the road, a body gone off
// its line, and a mate's journey taken from afar. A fight's frame ends no journey: the page travels on through one.
// Under the default law the body is held as it was.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';

// the laws are read once, as the server's modules load: they are set before any of them is imported
process.env.GS_CELL_PACE = 'own';
process.env.GS_PLACES = 'on';
const { CELL, CELL_M, CELL_HOME, CELL_EAST, CELL_EDGE_X, UNITS_PER_M } = await import('../../tools/lib/playStage.mjs');
const { staged, story, breaches } = await import('../../tools/lib/playTour.mjs');
const { setTimeScale, resetTimeScale } = await import('../../src/systems/timeScale.js');
const { createTripTell } = await import('../../src/scenes/gsTripTell.js');
const { FieldBody, FIELD_SLACK_M } = await import('../../game-server/src/fieldBody.js');
const { CELL_PACE, ownCeiling } = await import('../../game-server/src/cellPace.js');
const { PLACE_LAW } = await import('../../game-server/src/placeCause.js');
const { TRANSPORT_MODES } = await import('../../src/systems/transport.js');
const { TRANSPORT_HORSE_TEMPLATE, SMALL_CART_TEMPLATE } = await import('../../src/systems/inventorySession.js');
const { colliderOfPlace } = await import('../../game-server/src/places.js');
const { steedSpeedScale } = await import('../../src/systems/steedCare.js');
const { PIXEL_UNITS, cellRoomOfWire } = await import('../../src/net/wire.js');
const { VIT_RISE_MS } = await import('../../game-server/src/seatVitals.js');

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const START = [12 * CELL_M + 2000, 0, CELL_HOME[2]];
const apart = (a, b) => Math.hypot(a[0] - b[0], a[2] - b[2]);
const bodyOf = (stage, bot) => stage.seat(bot).shadow.motor.pos;
const gap = (stage, bot) => apart(bodyOf(stage, bot), bot.at());
const m = (v) => `${v.toFixed(1)} m`;

/**
 * The bot's page on a journey at `pace`, as the world's frame runs one: the clock is the journey's while the motor
 * steps (systems/timeScale.js), and the page's own trip tell names the journey on its socket unless `tell` is false,
 * a page that keeps it to itself. Its autopilot's way is the bot's goal, or `to` (a point of the cell's frame) where
 * one is given, or none with `to` null: the heading its body moves along, as the helm's and the keys' journeys name.
 * `end` brings the clock back to 1, `stop` takes the journey off the motor.
 */
function journey(stage, bot, pace, { tell = true, to = undefined } = {}) {
  const st = { pace };
  const update = bot.motor.update.bind(bot.motor);
  bot.motor.update = (dt, input, yaw, pitch) => {
    setTimeScale(st.pace);
    try {
      return update(dt, input, yaw, pitch);
    } finally {
      resetTimeScale();
      if (st.pace > 1) bot.free = true;
    }
  };
  const aim = () => (to === undefined ? bot.goal : to);
  const way = () => (aim() ? [[aim()[0] * UNITS_PER_M, aim()[2] * UNITS_PER_M]] : null);
  const trips = createTripTell({ at: () => bot.at(), scale: () => st.pace, line: way, foe: () => 5 });
  const move = Object.getPrototypeOf(bot)._move;
  if (tell) bot._move = (now, ms) => (bot.open && trips.pump((f) => (bot.send(f), true)), move.call(bot, now, ms));
  return {
    end: () => void (st.pace = 1),
    stop: () => void (delete bot.motor.update, delete bot._move),
  };
}

/** The bot goes toward `goal` for `ticks`, running when `run`. Answers the most its server's body trailed its page. */
async function goes(stage, bot, goal, ticks, run = true) {
  bot.goal = goal;
  bot.run = run;
  let most = 0;
  for (let k = 0; k < ticks; k++) {
    await stage.tick();
    most = Math.max(most, gap(stage, bot));
  }
  bot.goal = null;
  return most;
}

/** Flat ground at height `high` west of the bot's start and 0 east of it: a cliff, in the bot's own frame. */
function cliff(high, r = 20_000) {
  const top = [-r, high, -r, 0, high, -r, 0, high, r, -r, high, -r, 0, high, r, -r, high, r];
  const floor = [0, 0, -r, r, 0, -r, r, 0, r, 0, 0, -r, r, 0, r, 0, 0, r];
  return colliderOfPlace({ v: 1, room: 'dungeon:m1', buckets: [{ key: 'ground', tris: [...top, ...floor] }] });
}

/** A point of map pixel `px` in a cell's frame, `dx` and `dz` metres from its corner. */
const inPixel = (px, dx = 300, dz = 300) => [(px[0] * PIXEL_UNITS) / UNITS_PER_M + dx, 0, ((499 - px[1]) * PIXEL_UNITS) / UNITS_PER_M + dz];
const pixelOf = (p) => [Math.floor((p[0] * UNITS_PER_M) / PIXEL_UNITS), 499 - Math.floor((p[2] * UNITS_PER_M) / PIXEL_UNITS)];

test('cell pace, honest: a walk, a run, a fall off a cliff, a Travel Options journey across a cell and a walk through a town stand where the page is', { skip, timeout: 240_000 }, async (t) => {
  assert.deepEqual([CELL_PACE, PLACE_LAW], ['own', 'on'], 'the laws this file runs under (guard)');
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: START });
  // its page stands on a cliff's top, 40 m up, as its first word says
  bot.motor.collider = bot.ground.collider = cliff(40);
  bot.motor.spawn(-30, 40.5, 0);
  await stage.tick(20);
  const seat = stage.seat(bot);
  assert.ok(seat.shadow instanceof FieldBody && seat.shadow.cellPace === 'own');
  const mps = ownCeiling(seat.sheet).mps;
  // it walks off the edge, falls 40 m, and walks on, then runs
  const fell = await goes(stage, bot, [START[0] + 20, 0, START[2]], 300, false);
  assert.ok(Math.abs(bodyOf(stage, bot)[1] - bot.at()[1]) < 0.5 && bot.at()[1] < 1, `the fall is the ground's: ${bodyOf(stage, bot)} against ${bot.at()}`);
  const ran = await goes(stage, bot, [START[0] + 200, 0, START[2]], 200);
  t.diagnostic(`own pace ${m(mps)} a second; trailed ${m(fell)} at most in the walk and the fall, ${m(ran)} in the run; ${seat.shadow.summary()}`);
  assert.ok(fell <= FIELD_SLACK_M && ran <= FIELD_SLACK_M, 'the server’s body kept up');
  // a Travel Options journey at x60 across the cell, its page telling its pace: the body keeps up
  const trip = journey(stage, bot, 60);
  const from = bot.at();
  const far = await goes(stage, bot, [from[0] + 2000, 0, from[2]], 160);
  assert.ok(apart(bot.at(), from) > 1500, `the journey ran: ${m(apart(bot.at(), from))}`);
  assert.ok(far <= 30 && gap(stage, bot) <= FIELD_SLACK_M, `kept up at x60: trailed ${m(far)} at most, ${m(gap(stage, bot))} at the end`);
  trip.end();
  await stage.tick(5);
  trip.stop();
  // a walk through a town's streets, at the street's pace (systems/travel/townWalk.js, x5)
  const town = journey(stage, bot, 5);
  const streets = await goes(stage, bot, [bot.at()[0] + 300, 0, bot.at()[2]], 120, false);
  town.end();
  await stage.tick(5);
  town.stop();
  t.diagnostic(`x60 trailed ${m(far)}; the streets ${m(streets)}; ${seat.shadow.summary()}`);
  assert.ok(streets <= FIELD_SLACK_M, 'kept up in the streets');
  assert.deepEqual(bot.fixes, []);
  assert.deepEqual(breaches(stage), [], story(stage, bot));
});

test('cell pace, honest: a horse’s gallop and a cart’s drive on a Travel Options journey keep up; the same gallop with no horse is held', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const horse = { group: 'Transportation', templateIndex: TRANSPORT_HORSE_TEMPLATE, name: 'Horse' };
  const cart = { group: 'Transportation', templateIndex: SMALL_CART_TEMPLATE, name: 'Small Cart' };
  const rider = await stage.enter({ name: 'Rider', room: CELL, character: { kit: { pack: [horse, cart] } }, home: START });
  const walker = await stage.enter({ name: 'Walker', room: CELL, character: {}, home: [START[0], 0, START[2] + 400] });
  await stage.tick(20);
  const mine = stage.seat(rider);
  assert.ok(ownCeiling(mine.sheet).mps > ownCeiling(stage.seat(walker).sheet).mps, 'its record holds a horse (guard)');
  // both gallop on the best of steeds (sheetPace.js), as a horse carries a body; only the one whose record holds a
  // horse may
  for (const b of [rider, walker]) Object.assign(b.motor, { transportMode: TRANSPORT_MODES.Horse, rideSpeedScale: steedSpeedScale(1000) });
  rider.goal = [START[0] + 600, 0, START[2]];
  walker.goal = [START[0] + 600, 0, START[2] + 400];
  rider.run = walker.run = true;
  let most = 0;
  for (let k = 0; k < 200; k++) {
    await stage.tick();
    most = Math.max(most, gap(stage, rider));
  }
  t.diagnostic(`the gallop: the rider trailed ${m(most)} at most and went ${m(apart(rider.at(), START))}; the walker went ${m(apart(walker.at(), [START[0], 0, START[2] + 400]))} and stands ${m(gap(stage, walker))} short of its page`);
  assert.ok(most <= FIELD_SLACK_M, 'the horse’s gallop kept up');
  assert.ok(gap(stage, walker) > 10, 'a gallop with no horse is held to its feet');
  // the cart, driven on a journey at x60
  rider.motor.transportMode = TRANSPORT_MODES.Cart;
  const trip = journey(stage, rider, 60);
  const from = rider.at();
  const drove = await goes(stage, rider, [from[0] + 2500, 0, from[2]], 160);
  trip.end();
  await stage.tick(5);
  trip.stop();
  assert.ok(apart(rider.at(), from) > 1500 && drove <= 60 && gap(stage, rider) <= FIELD_SLACK_M, `the cart kept up: ${m(drove)} at most`);
  assert.deepEqual(rider.fixes, []);
});

test('cell pace, honest: a journey goes on through a fight: a foe’s swing its page tells, and the page’s own blow, leave the journey named and its body keeps up', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: START });
  await stage.tick(20);
  const seat = stage.seat(bot);
  const trip = journey(stage, bot, 60);
  const from = bot.at();
  const goal = [from[0] + 6000, 0, from[2]];
  const before = await goes(stage, bot, goal, 30);
  // a wild foe the page leads swings at the traveller: its page tells the swing and travels on, its way unchanged
  for (const frame of [{ t: 'swing', i: 1 }, { t: 'hit', i: 1, d: 1 }]) {
    bot.send(frame);
    await stage.tick(2);
  }
  assert.equal(bot.open, true, 'the seat took the frames (guard)');
  const mid = bot.at();
  const after = await goes(stage, bot, goal, 60);
  t.diagnostic(`trailed ${m(before)} before the swing and ${m(after)} after it; ran ${m(apart(bot.at(), mid))} after; ${seat.shadow.summary()}`);
  assert.ok(apart(bot.at(), mid) > 1000, `the journey went on: ${m(apart(bot.at(), mid))}`);
  assert.ok(after <= 30 && gap(stage, bot) <= FIELD_SLACK_M, `kept up after the swing: trailed ${m(after)} at most, ${m(gap(stage, bot))} at the end`);
  trip.end();
  await stage.tick(5);
  trip.stop();
  assert.deepEqual(bot.fixes, []);
});

test('cell pace, honest and cheat: the server decides a journey’s pace: x100 along a road and a helm’s heading keep up; x100 off the road is held to x60, and a body gone off its line to its own', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  // a straight road three map pixels long in this cell (vendor/roads-hazelnut), and the open ground 200 m off it
  const road = [(203 * PIXEL_UNITS + PIXEL_UNITS / 2) / UNITS_PER_M, 0, ((499 - 442) * PIXEL_UNITS + PIXEL_UNITS / 2) / UNITS_PER_M];
  const end = [road[0] + 1600, 0, road[2]];
  assert.equal(cellRoomOfWire(end[0] * UNITS_PER_M, end[2] * UNITS_PER_M), CELL, 'the road is in this cell (guard)');
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: road });
  const off = await stage.enter({ name: 'Rhea', room: CELL, character: { kind: 'fighter' }, home: [road[0], 0, road[2] + 300] });
  await stage.tick(20);
  // honest: x100 along the road, the autopilot's way its end
  const trip = journey(stage, bot, 100);
  const kept = await goes(stage, bot, end, 60);
  trip.end();
  await stage.tick(5);
  trip.stop();
  assert.ok(apart(bot.at(), road) > 1200, `the journey ran: ${m(apart(bot.at(), road))}`);
  assert.ok(kept <= 40 && gap(stage, bot) <= FIELD_SLACK_M, `kept up at x100 on the road: trailed ${m(kept)} at most`);
  // the cheat: the same x100 on the open ground, its way named: the server counts the open ground's x60
  const fast = journey(stage, off, 100);
  const from = bodyOf(stage, off).slice();
  const page = off.at();
  await goes(stage, off, [page[0] + 3000, 0, page[2]], 40);
  fast.stop();
  const ran = { page: apart(off.at(), page), body: apart(bodyOf(stage, off), from) };
  t.diagnostic(`x100 on the road trailed ${m(kept)}; x100 off it: body ${m(ran.body)} of the page's ${m(ran.page)}`);
  assert.ok(ran.page - ran.body > 300 && ran.body < ran.page * 0.75, 'held to the open ground’s pace');
  off.placeAt(bodyOf(stage, off).slice(), stage.clock.now);
  await stage.tick(5);
  // the cheat: a journey named east, its body gone north at x60: off its line is the character's own
  const east = off.at();
  const astray = journey(stage, off, 60, { to: [east[0] + 3000, 0, east[2]] });
  const top = ownCeiling(stage.seat(off).sheet).mps;
  const north = bodyOf(stage, off).slice();
  await goes(stage, off, [east[0], 0, east[2] + 3000], 40);
  astray.stop();
  const went = apart(bodyOf(stage, off), north);
  t.diagnostic(`astray: body ${m(went)} of the page's ${m(apart(off.at(), east))}`);
  assert.ok(apart(off.at(), east) > 500 && went <= top * 2 + 64 + top * 0.5 + 10, 'held to its own pace');
  // honest: a helm's heading, no autopilot, x30 straight on
  const helm = journey(stage, bot, 30, { to: null });
  const sail = bot.at();
  const sailed = await goes(stage, bot, [sail[0] - 1500, 0, sail[2]], 60);
  helm.end();
  await stage.tick(5);
  helm.stop();
  t.diagnostic(`the heading at x30 trailed ${m(sailed)} at most, went ${m(apart(bot.at(), sail))}`);
  assert.ok(apart(bot.at(), sail) > 500 && sailed <= 30 && gap(stage, bot) <= FIELD_SLACK_M, 'a heading kept up');
  assert.deepEqual(bot.fixes, []);
});

test('cell pace, honest and cheat: a paid journey’s landing in its far pixel stands, a carriage’s to the next cell, and a Recall back; a warp with no cause is held', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: START });
  await stage.tick(20);
  const seat = stage.seat(bot);
  // the page lays a Recall's anchor where it stands, and says so (gsMarkTell.js)
  const anchor = bot.at();
  bot.send({ t: 'mark' });
  await stage.tick(5);
  assert.equal(seat.events.carry.mark?.room, CELL, 'the anchor is kept with the character');
  // the judge lets a fast journey go to a pixel 5 km on, in this cell: the landing there is its end
  const to = pixelOf([START[0] + 5000, 0, START[2]]);
  const there = inPixel(to);
  assert.equal(cellRoomOfWire(there[0] * UNITS_PER_M, there[2] * UNITS_PER_M), CELL, 'the far pixel is in this cell (guard)');
  stage.gs.journeyed(bot.ci, { minutes: 300, cautious: false, to });
  await stage.tick();
  bot.placeAt(there, stage.clock.now);
  await stage.tick(5);
  assert.ok(gap(stage, bot) <= FIELD_SLACK_M && seat.shadow.uncaused === 0, `stands at the journey's end: ${m(gap(stage, bot))}`);
  // a Recall back to the anchor
  bot.placeAt(anchor, stage.clock.now);
  await stage.tick(5);
  assert.ok(gap(stage, bot) <= FIELD_SLACK_M && seat.shadow.uncaused === 0, `stands at its anchor: ${m(gap(stage, bot))}`);
  // the cheat: placed 5 km off with no cause the server knows
  bot.placeAt([anchor[0] + 5000, 0, anchor[2]], stage.clock.now);
  await stage.tick(200);
  t.diagnostic(`the warp: ${m(gap(stage, bot))} short after 10 s; ${seat.shadow.summary()}`);
  assert.ok(gap(stage, bot) > 4000 && seat.shadow.uncaused === 1, 'held to its own pace');
  // back where it stood is a cause; then an Immersive Travel carriage's fare to the next cell: a new room, a first word
  bot.placeAt(anchor, stage.clock.now);
  await stage.tick(5);
  const east = [CELL_EDGE_X + 300, 0, START[2]];
  stage.gs.journeyed(bot.ci, { minutes: 200, cautious: true, to: pixelOf(east) });
  bot.placeAt(east, stage.clock.now);
  await stage.move(bot, CELL_EAST, { home: east });
  await stage.tick(10);
  assert.ok(gap(stage, bot) <= FIELD_SLACK_M, `stands in the next cell: ${m(gap(stage, bot))}`);
  assert.deepEqual(bot.fixes, []);
});

test('cell pace, cheats: a motor three times its run, a pace said with no journey, and one kept after the journey ends, are held to its own pace', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter' }, home: START });
  await stage.tick(20);
  const seat = stage.seat(bot);
  const fast = async (pace, ticks = 40) => {
    const from = bodyOf(stage, bot).slice();
    const page = bot.at();
    await goes(stage, bot, [page[0] + 5000, 0, page[2]], ticks);
    return { page: apart(bot.at(), page), body: apart(bodyOf(stage, bot), from) };
  };
  const top = ownCeiling(seat.sheet).mps;
  const most = (ticks) => top * ticks * 0.05 + top * 0.5 + 10;
  // the speed-cell motor: three times as far as its frames say
  const update = bot.motor.update.bind(bot.motor);
  bot.motor.update = (dt, input, yaw, pitch) => update(dt * 3, input, yaw, pitch);
  const three = await fast(3);
  delete bot.motor.update;
  bot.placeAt(bodyOf(stage, bot).slice(), stage.clock.now);
  await stage.tick(5);
  // a journey's clock no word of the page's told the server
  const quiet = journey(stage, bot, 60, { tell: false });
  const unsaid = await fast(60);
  quiet.stop();
  bot.placeAt(bodyOf(stage, bot).slice(), stage.clock.now);
  await stage.tick(5);
  // a journey told, then over: its clock kept on with no word
  const told = journey(stage, bot, 60);
  const ran = await fast(60, 20);
  told.end();
  await stage.tick(2);
  told.stop();
  const kept = journey(stage, bot, 60, { tell: false });
  const after = await fast(60);
  kept.stop();
  t.diagnostic(`own pace ${m(top)} a second; three times: body ${m(three.body)} of the page's ${m(three.page)}; unsaid ${m(unsaid.body)} of ${m(unsaid.page)}; told ${m(ran.body)} of ${m(ran.page)}; after its end ${m(after.body)} of ${m(after.page)}`);
  assert.ok(three.page - three.body > 20 && three.body <= most(40), 'the speed-cell motor is held');
  assert.ok(unsaid.page > 1000 && unsaid.body <= most(40), 'a pace no journey said is held');
  assert.ok(ran.body >= ran.page - 30, 'the journey told is believed');
  assert.ok(after.page > 1000 && after.body <= most(40), 'a pace kept after the journey ends is held');
  assert.ok(stage.lines.every((l) => !/threw/.test(l.line)));
});

test('cell pace: a wagon’s rider beside its driver on a journey is carried; a mate 200 m off at the journey’s pace is held', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const driver = await stage.enter({ name: 'Driver', room: CELL, character: { kind: 'fighter' }, home: START });
  const rider = await stage.enter({ name: 'Rider', room: CELL, character: { kind: 'ranger' }, home: [START[0], 0, START[2] + 1.5] });
  const mate = await stage.enter({ name: 'Mate', room: CELL, character: { kind: 'mage' }, home: [START[0], 0, START[2] + 200] });
  await stage.tick(20);
  // the driver's page tells its journey; the rider's page sits on the wagon's seat beside it and says nothing, its
  // body where the seat is (the stage steps the driver's page first); the mate's clock runs with it, far off
  const trips = [journey(stage, driver, 60), journey(stage, mate, 60, { tell: false })];
  rider.motor.update = () => {
    for (let i = 0; i < 3; i++) rider.motor.pos[i] = driver.motor.pos[i];
  };
  const from = [driver, rider, mate].map((b) => b.at());
  const rode = [0, 0, 0];
  for (const b of [driver, mate]) {
    b.goal = [b.at()[0] + 3000, 0, b.at()[2]];
    b.run = true;
  }
  for (let k = 0; k < 80; k++) {
    await stage.tick();
    [driver, rider, mate].forEach((b, i) => (rode[i] = Math.max(rode[i], gap(stage, b))));
  }
  for (const trip of trips) trip.stop();
  delete rider.motor.update;
  const went = [driver, rider, mate].map((b, i) => apart(b.at(), from[i]));
  t.diagnostic(`went ${went.map(m).join(', ')}; trailed ${rode.map(m).join(', ')} at most`);
  assert.ok(went[0] > 1000 && rode[0] <= 30, 'the driver on its journey');
  assert.ok(rode[1] <= 30, 'its rider, carried');
  assert.ok(gap(stage, mate) > 500, `the mate apart is held: ${m(gap(stage, mate))}`);
});

test('cell pace: a respawn in the same cell lands at once; the default law holds the body to a journey’s top as it was', { skip, timeout: 240_000 }, async (t) => {
  const stage = await staged(t, { heldSwings: 'server' });
  const bot = await stage.enter({ name: 'Brakka', room: CELL, character: { kind: 'fighter', level: 1 }, home: START });
  await stage.tick(20);
  const seat = stage.seat(bot);
  bot._hurt(bot.entity.health * 10, stage.clock.now, 'a fall');
  bot._hurt(bot.entity.health * 10, stage.clock.now, 'a fall');
  assert.ok(await stage.until(() => seat.vitals?.dead === true, 100), 'the server counted the death');
  await stage.until(() => stage.clock.now - bot.deaths[0].at > VIT_RISE_MS + 500, 200);
  // its respawn: raised at its temple, 3 km off in the same cell
  bot.rise(stage.clock.now, 50);
  bot.placeAt([START[0] + 3000, 0, START[2]], stage.clock.now);
  await stage.tick(10);
  t.diagnostic(`${m(gap(stage, bot))} from its page; ${seat.shadow.summary()}; ${seat.shadow.caused} caused`);
  assert.ok(gap(stage, bot) <= FIELD_SLACK_M && seat.shadow.uncaused === 0, 'the respawn stands');
  // the default law: the same fast motor is believed whole, to a journey's top
  seat.shadow.cellPace = 'journey';
  const page = bot.at();
  const update = bot.motor.update.bind(bot.motor);
  bot.motor.update = (dt, input, yaw, pitch) => update(dt * 3, input, yaw, pitch);
  await goes(stage, bot, [page[0] + 2000, 0, page[2]], 40);
  delete bot.motor.update;
  assert.ok(apart(bot.at(), page) > 50 && gap(stage, bot) <= FIELD_SLACK_M, `today's law: ${m(gap(stage, bot))}`);
});
