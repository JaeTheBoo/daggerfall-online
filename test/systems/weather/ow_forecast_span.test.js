// A place's next hours on the Overworld - standing, and on a place's card - are read from one walk of the weather map
// over those hours. Pinned against the forecast as it read them before, a walk of the map for each quarter hour and one
// for each step of the bisection that finds a change to the minute: the same line, at places in the Bay and past it,
// over days of minutes, with the ground's law and without, at the ground and at a height. A card's refresh walks the
// map once, counted call by call, and allocates a fraction of what those walks made; and a span answers for no minute
// it does not hold.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { Session } from 'node:inspector/promises';
import * as weatherMap from '../../../src/systems/weather/weatherMap.js';
import { createOverworldForecast, FORECAST_EVERY_MS } from '../../../src/scenes/overworldForecastHost.js';
import { hereLine, HERE_HOURS, HERE_STEP_MIN } from '../../../src/systems/weather/owForecast.js';
import { setWeatherMapLaw, mapGround } from '../../../src/systems/weather/weatherSim.js';
import { nativeFromField, fieldFromNative, pixelOfField } from '../../../src/systems/weather/weatherField.js';
import { CLIMATES } from '../../../src/formats/mapsFile.js';
import { inBay } from '../../../src/world/tamriel/tamrielFrame.js';
import { tamrielClimateAt } from '../../../src/world/tamriel/tamrielGround.js';

/** The Bay's woodlands, and past the Bay the continent's own climates. */
const continent = (px, py) => (inBay(px, py) ? CLIMATES.Woodlands : tamrielClimateAt(px, py));
const pastBay = (x, z) => {
  const pixel = pixelOfField(x, z);
  return !inBay(pixel.x, pixel.y);
};
/** Field places: two in the Bay, the rest past it. */
const PLACES = [
  [300000, 200000],
  [150000, 120000],
  [-409600, -245760],
  [1100000, 640000],
  [900000, -700000],
  [-150000, 380000],
];
const natives = (x, z) => {
  const [nx, nz] = nativeFromField(x, z);
  return { x: nx, z: nz };
};

/** The forecast's hours as they were read: a walk of the map at each quarter hour. */
function forecastBefore(x, z, minutes, hours, step, ground, alt) {
  const read = (at) => weatherMap.weatherAt(x, z, at, continent, { ground, alt });
  const now = read(minutes),
    steps = [];
  let next = null;
  for (let at = minutes + step; at <= minutes + hours * 60; at += step) {
    const w = read(at);
    steps.push({ at, word: w.word, intensity: w.intensity });
    if (!next && w.word !== now.word) next = { at, word: w.word };
  }
  return { at: minutes, now, steps, next };
}
/** A place's line as the host said it: those hours, and the first change found to the minute by a bisection that
 *  walked the map at each of its steps. */
function lineBefore(n, minute, ground, alt) {
  const [x, z] = fieldFromNative(n.x, n.z),
    m = Math.floor(minute);
  const fc = forecastBefore(x, z, m, HERE_HOURS, HERE_STEP_MIN, ground, alt);
  const k = fc.steps.findIndex((s) => s.word !== fc.now.word);
  if (k >= 0) {
    const word = k ? fc.steps[k - 1].word : fc.now.word;
    let lo = k ? fc.steps[k - 1].at : m,
      hi = fc.steps[k].at;
    while (hi - lo > 1) {
      const mid = Math.floor((lo + hi) / 2);
      if (weatherMap.weatherAt(x, z, mid, continent, { ground, alt }).word === word) lo = mid;
      else hi = mid;
    }
    fc.steps[k] = { ...fc.steps[k], at: hi };
  }
  return { line: hereLine(fc), changed: k >= 0 };
}

test('A PLACE\'S NEXT HOURS READ FROM ONE WALK SAY WHAT A WALK EACH READING SAID: a place\'s card and the line said standing, at places in the Bay and past it, over three days of minutes (whole and between), with the ground\'s law and without, at the ground\'s height and the traveller\'s - the same line, the change found to the same minute', () => {
  setWeatherMapLaw(true);
  try {
    let said = 0,
      changes = 0,
      pastChanges = 0;
    for (const ground of [mapGround(continent), null]) {
      let minute = 0,
        here = natives(0, 0),
        height = null,
        nowMs = 0;
      const host = createOverworldForecast({
        climateAt: continent,
        ground,
        minuteNow: () => minute,
        here: () => here,
        alt: () => height,
        tvTrip: { natives: [] },
        tvTripLive: () => false,
        travel: () => null,
      });
      for (const [x, z] of PLACES) {
        const n = natives(x, z);
        for (let k = 0; k < 16; k++) {
          minute = 2000000 + k * 263.37;
          const card = lineBefore(n, minute, ground, null);
          assert.equal(host.placeLine(n), card.line, `the card at (${x}, ${z}), minute ${minute}`);
          here = n;
          height = k % 3 ? 140 + 37 * k : null;
          nowMs += FORECAST_EVERY_MS;
          const standing = lineBefore(n, minute, ground, height);
          assert.equal(host.line(nowMs), standing.line, `standing at (${x}, ${z}), minute ${minute}, ${height} m`);
          said += 2;
          changes += Number(card.changed) + Number(standing.changed);
          if (pastBay(x, z)) pastChanges += Number(card.changed);
        }
      }
    }
    assert.ok(PLACES.filter(([x, z]) => pastBay(x, z)).length >= 4, 'most of the places past the Bay');
    assert.ok(changes >= 40 && pastChanges >= 12, `${said} lines said, ${changes} with a change found to the minute (${pastChanges} cards past the Bay)`);
  } finally {
    setWeatherMapLaw(null);
  }
});

test('A SPAN OF THE MAP ANSWERS THE MAP AT EVERY WHOLE MINUTE OF IT: weatherAmong over weatherSpan is weatherAt at each minute from the first to the last, in the Bay and past it, with the ground\'s law and without; and forecastAt read from a span is forecastAt read a walk a quarter hour', () => {
  setWeatherMapLaw(true);
  try {
    const ground = mapGround(continent);
    let minutes = 0;
    for (const [x, z] of PLACES) {
      const first = 2000000 + Math.round(x / 1000),
        last = first + 240;
      const span = weatherMap.weatherSpan(x, z, first, last, continent);
      for (let at = first; at <= last; at++) {
        for (const law of [ground, null]) {
          const w = weatherMap.weatherAt(x, z, at, continent, { ground: law, alt: 400 });
          assert.deepEqual(weatherMap.weatherAmong(span, at, { ground: law, alt: 400 }), w, `(${x}, ${z}) at ${at}`);
          minutes++;
        }
      }
      const fc = weatherMap.forecastAt(x, z, first, continent, { hours: 4, step: 15, ground, span });
      assert.deepEqual(fc, forecastBefore(x, z, first, 4, 15, ground, null), `(${x}, ${z}): the forecast`);
      assert.deepEqual(weatherMap.forecastAt(x, z, first, continent, { hours: 4, step: 15, ground }), fc, 'and without a span');
    }
    assert.equal(minutes, PLACES.length * 241 * 2);
  } finally {
    setWeatherMapLaw(null);
  }
});

test('A SPAN ANSWERS FOR NO MINUTE IT DOES NOT HOLD: before its first minute, past its last and between whole minutes, weatherAmong is weatherAt, in the Bay and past it, with the ground\'s law and without, where the span\'s own systems said another word at many of those minutes', () => {
  setWeatherMapLaw(true);
  try {
    const ground = mapGround(continent);
    let read = 0,
      wrong = 0;
    for (const [x, z] of PLACES) {
      const first = 2000000 + Math.round(x / 1000),
        last = first + 240;
      const span = weatherMap.weatherSpan(x, z, first, last, continent);
      const outside = [first - 1440, first - 600, first - 30, first - 1, last + 1, last + 90, last + 900, last + 1440];
      for (const at of [...outside, first + 10.5, first + 120.25]) {
        for (const law of [ground, null]) {
          const want = weatherMap.weatherAt(x, z, at, continent, { ground: law, alt: 400 });
          assert.deepEqual(weatherMap.weatherAmong(span, at, { ground: law, alt: 400 }), want, `(${x}, ${z}) at ${at}`);
          const lawAt = law && ((word, px, pz) => law(word, px, pz, at)),
            air = law?.lawAir?.(at, 400) ?? null;
          const spanOnly = weatherMap.wornAmong(weatherMap.systemsAmong(span, at), x, z, lawAt, air);
          wrong += Number(spanOnly.word !== want.word);
          read++;
        }
      }
    }
    assert.ok(wrong >= 10, `the span's own systems said another word at ${wrong} of ${read} minutes`);
  } finally {
    setWeatherMapLaw(null);
  }
});

/** Bytes a call of `fn` allocates in frames of the forecast's and the weather map's own sources, by V8's sampling heap
 *  profiler over `n` calls after `warm`: every sampled allocation, collected or not. */
async function sampledBytes(fn, n, warm) {
  for (let k = 0; k < warm; k++) fn();
  const session = new Session();
  session.connect();
  await session.post('HeapProfiler.enable');
  await session.post('HeapProfiler.startSampling', {
    samplingInterval: 256,
    includeObjectsCollectedByMajorGC: true,
    includeObjectsCollectedByMinorGC: true,
  });
  for (let k = 0; k < n; k++) fn();
  const { profile } = await session.post('HeapProfiler.stopSampling');
  await session.post('HeapProfiler.disable');
  session.disconnect();
  const files = ['systems/weather/weatherMap.js', 'scenes/overworldForecastHost.js', 'systems/weather/owForecast.js'];
  let bytes = 0;
  const visit = (node) => {
    if (files.some((f) => node.callFrame.url.endsWith(f))) bytes += node.selfSize;
    for (const child of node.children ?? []) visit(child);
  };
  visit(profile.head);
  return bytes / n;
}

test('A CARD\'S REFRESH ALLOCATES A FRACTION OF WHAT ITS WALKS MADE: a place\'s card read anew each minute of the weather\'s clock allocates under 2 MB a refresh in the forecast\'s and the weather map\'s frames, past the Bay and in it (a walk a quarter hour and a walk a step of the bisection made several times that)', async () => {
  setWeatherMapLaw(true);
  try {
    let minute = 2000000;
    const host = createOverworldForecast({
      climateAt: continent,
      ground: mapGround(continent),
      minuteNow: () => minute,
      here: () => natives(0, 0),
      tvTrip: { natives: [] },
      tvTripLive: () => false,
      travel: () => null,
    });
    const made = {};
    for (const [x, z] of [
      [-409600, -245760],
      [300000, 200000],
    ]) {
      const n = natives(x, z);
      const refresh = () => {
        minute += 1;
        host.placeLine(n);
      };
      made[`${x}, ${z}`] = Math.round(await sampledBytes(refresh, 30, 100));
    }
    for (const [at, bytes] of Object.entries(made)) {
      assert.ok(bytes < 2 * 1024 * 1024, `a card at (${at}) allocates ${bytes} bytes a refresh (${JSON.stringify(made)})`);
    }
  } finally {
    setWeatherMapLaw(null);
  }
});

/** V8's precise coverage, counting calls: while it counts, the optimiser stands down, so no call goes uncounted.
 *  `count(names)` answers how often each of the weather map's functions `names` ran since the last count. */
async function callCounter() {
  const session = new Session();
  session.connect();
  await session.post('Profiler.enable');
  await session.post('Profiler.startPreciseCoverage', { callCount: true, detailed: false });
  await session.post('Profiler.takePreciseCoverage');
  return {
    async count(names) {
      const { result } = await session.post('Profiler.takePreciseCoverage');
      const calls = Object.fromEntries(names.map((name) => [name, 0]));
      for (const script of result) {
        if (!script.url.endsWith('systems/weather/weatherMap.js')) continue;
        for (const fn of script.functions) {
          if (Object.hasOwn(calls, fn.functionName)) calls[fn.functionName] += fn.ranges[0].count;
        }
      }
      return calls;
    },
    async stop() {
      await session.post('Profiler.stopPreciseCoverage');
      await session.post('Profiler.disable');
      session.disconnect();
    },
  };
}

test('A CARD\'S REFRESH WALKS THE MAP ONCE: counted call by call, each refresh of a place\'s card walks the map over its hours once (weatherSpan) and never at a single minute (systemsNear), and asks at most twice the lattice nodes one walk asks, past the Bay and in it; read a walk a quarter hour and a walk a step of the bisection, the same refreshes walked it 25 times and more each', async () => {
  setWeatherMapLaw(true);
  const counter = await callCounter();
  try {
    const ground = mapGround(continent);
    let minute = 0;
    const host = createOverworldForecast({
      climateAt: continent,
      ground,
      minuteNow: () => minute,
      here: () => natives(0, 0),
      tvTrip: { natives: [] },
      tvTripLive: () => false,
      travel: () => null,
    });
    const names = ['weatherSpan', 'systemsNear', 'birthsIn'],
      places = [
        [-409600, -245760],
        [300000, 200000],
      ];
    assert.ok(pastBay(...places[0]) && !pastBay(...places[1]), 'one place past the Bay, one in it');
    let bisected = 0;
    for (const [x, z] of places) {
      const n = natives(x, z),
        at = `(${x}, ${z})`,
        minutes = Array.from({ length: 8 }, (_, k) => 2000000 + k * 263);
      await counter.count(names);
      weatherMap.systemsNear(x, z, minutes[0], continent, 0);
      const one = await counter.count(names);
      for (const m of minutes) {
        minute = m;
        host.placeLine(n);
      }
      const now = await counter.count(names);
      for (const m of minutes) bisected += Number(lineBefore(n, m, ground, null).changed);
      const before = await counter.count(names);
      assert.equal(now.weatherSpan, minutes.length, `${at}: one walk over the hours a refresh`);
      assert.equal(now.systemsNear, 0, `${at}: and no walk of a single minute`);
      const asked = `${now.birthsIn} nodes asked in ${minutes.length} refreshes, ${one.birthsIn} in one walk`;
      assert.ok(now.birthsIn <= 2 * one.birthsIn * minutes.length, `${at}: ${asked}`);
      assert.ok(before.systemsNear >= 25 * minutes.length, `${at}: a walk a reading made ${before.systemsNear} walks`);
      assert.ok(before.birthsIn >= 10 * now.birthsIn, `${at}: and asked ${before.birthsIn} nodes, where ${asked}`);
    }
    assert.ok(bisected >= 4, `${bisected} of the refreshes found a change to the minute`);
  } finally {
    await counter.stop();
    setWeatherMapLaw(null);
  }
});
