// What the running game hands the stations (src/scenes/): which station a work is done at and what it says it did
// (workStations.js), and the gem crafting of the player at the bench (gemBenchHost.js).
import '../chargenDom.mjs';
import test from 'node:test';
import assert from 'node:assert/strict';

import { WORK_RECIPES } from '../../src/net/professionLaw.js';
import { grindBand } from '../../src/net/recipeLaw.js';
import { createGemBench } from '../../src/scenes/gemBenchHost.js';
import { workDoneText, workHeldText, workStationOf } from '../../src/scenes/workStations.js';
import { hostText } from '../hostText.mjs';

test('every work has a station the mode machine reads, and one that names none is done at the forge', () => {
  const machine = hostText('src/scenes/worldModes.js');
  const heard = new Set();
  for (const work of WORK_RECIPES) {
    const station = workStationOf(work);
    assert.equal(station === workStationOf(null), work.station === 'forge', work.id);
    heard.add(station.here);
  }
  assert.equal(heard.size, 6, [...heard].join());
  for (const here of heard) assert.match(machine, new RegExp(`\\b${here}\\b`), here);
  assert.deepEqual(
    [workStationOf(null), workStationOf({}), workStationOf({ station: 'no-such' })].map(({ who }) => who),
    ['smith', 'smith', 'smith'],
  );
  assert.equal(workStationOf({ station: 'jewel' }).who, 'jeweler');
});

test('a work says what it did in its own words, and one held up says why', () => {
  const words = new Map(WORK_RECIPES.map(({ id }) => [id.split(':')[0], workDoneText(id, '2 things')]));
  for (const [verb, said] of words) assert.match(said, /2 things$/, verb);
  assert.equal(workDoneText('combine:flawed-ruby', '1 Ruby'), 'Combined gems into 1 Ruby');
  assert.equal(workDoneText('spin:wool', '3 Yarn'), 'Spun 3 Yarn');
  assert.equal(workDoneText('ingot:iron', '4 Iron Ingots'), 'Smelted 4 Iron Ingots');
  const smelts = [...words].filter(([, said]) => said.startsWith('Smelted')).map(([verb]) => verb);
  assert.deepEqual(smelts, ['ingot', 'metal'], 'a work that is no smelt never says it is one');
  assert.match(workHeldText(), /not at the station/);
  assert.match(workHeldText(25), /25 gold/);
});

test("the bench asks the book whether gems are open, and reads the player's hand off Willpower and Luck", () => {
  const wakes = [];
  const player = { stats: { willpower: 90, luck: 90 } };
  const installed = [];
  const bench = createGemBench({
    book: { regional: { gemCraftingOpen: (wake) => (wakes.push(wake), true) } },
    player,
    audio: { install: (...clips) => installed.push(clips) },
  });
  const wake = () => {};
  assert.equal(bench.gemsOpen(wake), true);
  assert.deepEqual(wakes, [wake], 'the page is woken by the book');
  assert.equal(bench.grindBand(), grindBand({ willpower: 90, luck: 90 }));
  player.stats.willpower = 10;
  player.stats.luck = 10;
  assert.equal(bench.grindBand(), grindBand({ willpower: 10, luck: 10 }), 'as they stand now');
  assert.notEqual(grindBand({ willpower: 90, luck: 90 }), grindBand({ willpower: 10, luck: 10 }));
  assert.equal(typeof bench.grindEar.start, 'function');
});
