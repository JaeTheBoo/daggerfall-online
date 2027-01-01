// The grinding of a piece's gems (systems/grindAct.js): the stones at the wheel one after another, a press that lowers a
// stone, the judging of each facet, and what the page is told as it goes. Then the ear that plays it.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { grindStone } from '../../src/net/recipeLaw.js';
import { EDGE_FROM_MIDDLE, createGrindAct, cutCorners, facetAngles } from '../../src/systems/grindAct.js';
import { GRIND_SFX_FILES, createGrindEar } from '../../src/systems/grindSounds.js';

const FRAME_S = 1 / 240;
/** A piece's rough stones, as the station hands them over. */
const stonesOf = (kinds, rank = 0) => kinds.map((kind, index) => ({ kind, ...grindStone(index, rank) }));
/** An act with every draw in the middle, and what it told. */
function standAct(kinds, random = () => 0.5) {
  const told = [];
  const tell = {
    stone: (index) => told.push(['stone', index]),
    facet: ({ stone, verdict }) => told.push(['facet', stone, verdict]),
    grinding: (isGrinding) => told.push(['grinding', isGrinding]),
    end: () => told.push(['end']),
  };
  return { act: createGrindAct({ stones: stonesOf(kinds), tell, random }), told };
}
const runTo = (act, phase) => {
  for (let frames = 0; act.state.phase !== phase; frames += 1) {
    assert.ok(frames < 5000, `never came to ${phase}`);
    act.tick(FRAME_S);
  }
};
/** Lowers the stone until its edge is `above` the middle of the light. */
function lowerTo(act, above) {
  act.press();
  act.tick(FRAME_S);
  while (act.above > above) act.tick(FRAME_S);
}

test('a finished gem has as many equal facets as its stone asks, the first toward the wheel, each as far from its middle', () => {
  for (const facets of [4, 6, 8]) {
    const corners = cutCorners(facets);
    assert.equal(corners.length, facets);
    for (const angle of facetAngles(facets)) {
      const reach = Math.max(...corners.map(([x, y]) => x * Math.cos(angle) + y * Math.sin(angle)));
      assert.ok(Math.abs(reach - EDGE_FROM_MIDDLE) < 1e-9);
    }
    assert.equal(facetAngles(facets)[0], Math.PI / 2, 'down, where the wheel is');
  }
});

test('a rough stone always holds the whole gem, whatever its shape', () => {
  for (let seed = 1; seed < 60; seed += 1) {
    let value = seed;
    const random = () => (value = (value * 16807) % 2147483647) / 2147483647;
    for (const stone of stonesOf(['ruby', 'jade', 'amber'])) {
      const { corners } = createGrindAct({ stones: [stone], random }).state.stone;
      for (const angle of facetAngles(stone.facets)) {
        assert.ok(Math.max(...corners.map(([x, y]) => x * Math.cos(angle) + y * Math.sin(angle))) > EDGE_FROM_MIDDLE);
      }
    }
  }
});

test('let go with the edge in the light is a smooth facet; every facet smooth is a clean cut, and the next stone comes by itself', () => {
  const { act, told } = standAct(['ruby', 'jade']);
  assert.deepEqual([act.state.stone.kind, act.state.stone.facets, act.state.phase], ['ruby', 4, 'arrive']);
  for (const facets of [4, 6]) {
    for (let facet = 0; facet < facets; facet += 1) {
      runTo(act, 'ready');
      lowerTo(act, 0);
      act.release();
    }
    runTo(act, 'shown');
    while (act.state.phase === 'shown' && !act.state.done) act.tick(FRAME_S);
  }
  assert.deepEqual(act.report(), { facets: 10, missed: 0, clean: true });
  assert.deepEqual([act.state.done, told.at(-1)], [true, ['end']]);
  assert.deepEqual(
    told.filter(([kind]) => kind === 'stone'),
    [
      ['stone', 0],
      ['stone', 1],
    ],
  );
  assert.equal(told.filter(([kind, , verdict]) => kind === 'facet' && verdict === 'clean').length, 10);
  assert.deepEqual(
    told
      .filter(([kind]) => kind === 'grinding')
      .map(([, isGrinding]) => isGrinding)
      .slice(0, 4),
    [true, false, true, false],
    'the wheel bites and lets go',
  );
});

test('let go too early or held too deep spoils the facet and shows where, and the cut is not clean; the last facet still ends the stone', () => {
  const { act, told } = standAct(['ruby']);
  const half = act.state.stone.light / 2;
  runTo(act, 'ready');
  lowerTo(act, half + 1);
  act.release();
  assert.equal(act.state.stone.verdicts[0], 'early');
  assert.ok(act.state.mark.above > half, 'the line shows how high');
  runTo(act, 'ready');
  act.press();
  while (act.state.stone.verdicts.length < 2) act.tick(FRAME_S);
  assert.deepEqual(told.at(-2), ['facet', 0, 'deep'], 'held on, the stone lifts itself');
  assert.equal(act.state.isHeld, false, 'and the same press starts no other facet');
  for (let facet = 2; facet < 4; facet += 1) {
    runTo(act, 'ready');
    lowerTo(act, 0);
    act.release();
  }
  while (!act.state.done) act.tick(FRAME_S);
  assert.deepEqual(act.report(), { facets: 4, missed: 2, clean: false });
});

test('a press that never reaches the wheel is no facet, and a press while the stone still turns counts from when it is ready', () => {
  const { act } = standAct(['ruby']);
  act.press();
  assert.equal(act.state.phase, 'arrive');
  runTo(act, 'press');
  act.release();
  assert.deepEqual([act.state.phase, act.state.sunk, act.state.stone.verdicts], ['ready', 0, []]);
  lowerTo(act, 5);
  act.lift();
  assert.deepEqual(
    [act.state.phase, act.state.stone.verdicts],
    ['ready', []],
    'the page lost the hand: nothing is judged',
  );
});

test('a press is judged where the stone stood when it was let go, not at the last frame, and a long stall sinks no stone', () => {
  const { act } = standAct(['ruby']);
  runTo(act, 'ready');
  const { speed, light } = act.state.stone;
  lowerTo(act, light / 2 + 1);
  act.release((act.above - light / 4) / speed);
  assert.equal(act.state.stone.verdicts[0], 'clean', 'the moments since the frame carried it into the light');
  runTo(act, 'ready');
  act.press();
  act.tick(FRAME_S);
  const before = act.height;
  act.tick(30);
  assert.ok(before - act.height <= speed * 0.1 + 1e-9, 'a frame counts for a tenth of a second at most');
});

test('stones set down unfinished are no clean cut, and nothing moves after', () => {
  const { act, told } = standAct(['ruby']);
  runTo(act, 'ready');
  lowerTo(act, 4);
  act.cancel();
  assert.deepEqual([act.state.done, act.state.isGrinding, act.report().clean], [true, false, false]);
  const heard = told.length;
  act.press();
  act.tick(1);
  act.release();
  assert.equal(told.length, heard);
});

test('the wheel turns from the first stone to the last, louder under a stone; each facet has its sound; a player who turned the new sounds off hears none', () => {
  const played = [];
  const wheel = {
    setVolume: (volume) => played.push(['volume', volume]),
    fadeStop: (seconds) => played.push(['stop', seconds]),
  };
  const audio = {
    loop: (key, volume) => {
      played.push(['loop', key, volume]);
      return wheel;
    },
    playOneShot: (key) => played.push(['play', key]),
  };
  const ear = createGrindEar(audio, { isOn: () => true });
  ear.start();
  ear.grinding(true);
  ear.facet(true);
  ear.facet(false);
  ear.grinding(false);
  ear.stop();
  ear.stop();
  const [idle, loud, , , quiet] = played;
  assert.deepEqual([idle[0], idle[1]], ['loop', 'gem:wheel']);
  assert.ok(loud[1] > idle[2] && quiet[1] === idle[2]);
  assert.deepEqual(
    played.filter(([kind]) => kind === 'play'),
    [
      ['play', 'gem:facet-clean'],
      ['play', 'gem:facet-spoiled'],
    ],
  );
  assert.equal(played.filter(([kind]) => kind === 'stop').length, 1, 'stopped once');
  assert.deepEqual(Object.keys(GRIND_SFX_FILES), ['gem:wheel', 'gem:facet-clean', 'gem:facet-spoiled']);
  played.length = 0;
  const silent = createGrindEar(audio, { isOn: () => false });
  silent.start();
  silent.grinding(true);
  silent.facet(true);
  silent.stop();
  createGrindEar(null).start();
  assert.deepEqual(played, []);
});
