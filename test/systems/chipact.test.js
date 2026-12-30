// The chipping of an Unknown Gem (src/systems/chipAct.js): a careful hand, a slip, blows that run out, and the blows it
// reports, which the account service plays again (src/net/chipStone.js isCleanOpening).
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { cleanBlows } from '../chipPlay.mjs';
import {
  CHIP_MIDDLE,
  CHIP_TOOL_NAMES,
  CHIP_VIEW,
  chipBlowsOf,
  chipPixel,
  chipStone,
  chipStrike,
  isCleanOpening,
} from '../../src/net/chipStone.js';
import { createChipAct } from '../../src/systems/chipAct.js';

const GEM = { gemId: 'fire-opal', seed: 77, rank: 25 };

/** A stone that has arrived, and what it told. */
function stand(setup = GEM) {
  const told = /** @type {any[]} */ ([]);
  const act = createChipAct({
    ...setup,
    tell: { blow: (done) => told.push(done), freed: (fallen) => told.push({ kind: 'freed', fallen }) },
  });
  act.tick(1);
  return { act, told };
}
/** Strikes each blow of a list. @param {ReturnType<typeof createChipAct>} act @param {readonly number[][]} blows */
function play(act, blows) {
  for (const [x, y, tool] of blows) {
    act.useTool(CHIP_TOOL_NAMES[tool]);
    act.pointAt(x, y);
    act.strike();
  }
}

test('a careful hand frees the gem with no slip, the gem shines and the act ends, and the service agrees with its blows', () => {
  const { act, told } = stand();
  const blows = cleanBlows(GEM.gemId, GEM.seed, GEM.rank);
  play(act, blows);
  assert.equal(act.state.phase, 'shown');
  assert.equal(told.at(-1).kind, 'freed');
  assert.deepEqual([told.at(-2).isLast, told.at(-2).left], [true, act.blowsMost - blows.length]);
  act.tick(0.5);
  assert.equal(act.state.phase, 'shown');
  act.tick(1);
  assert.equal(act.state.phase, 'done');
  const report = act.report();
  assert.deepEqual([report.isClean, report.slips, report.isSplit], [true, 0, false]);
  assert.deepEqual(report.blows, blows);
  assert.equal(isCleanOpening(GEM.gemId, GEM.seed, GEM.rank, report.blows), true);
});

test('a blow on the bare gem is a slip: it costs a blow, breaks nothing, and the opening is not clean', () => {
  const { act, told } = stand();
  const blows = cleanBlows(GEM.gemId, GEM.seed, GEM.rank);
  // one blow on a place already bare, before the last
  let isSlipped = false;
  for (const blow of blows) {
    play(act, [blow]);
    if (act.state.phase !== 'work' || isSlipped) continue;
    for (let y = 0; y < CHIP_VIEW.height && !isSlipped; y++) {
      for (let x = 0; x < CHIP_VIEW.width && !isSlipped; x++) {
        const isBare = [-1, 0, 1].every((down) =>
          [-1, 0, 1].every((across) => {
            const pixel = (y + down) * CHIP_VIEW.width + x + across;
            return act.stone.gem[pixel] === 1 && act.stone.flakes[act.stone.owner[pixel]]?.layers === 0;
          }),
        );
        if (!isBare) continue;
        const left = act.state.left;
        play(act, [[x, y, 1]]);
        isSlipped = true;
        assert.deepEqual([told.at(-1).kind, told.at(-1).broken, act.state.left], ['slip', [], left - 1]);
      }
    }
  }
  assert.equal(isSlipped, true);
  const report = act.report();
  assert.deepEqual([report.isClean, report.slips], [false, 1]);
  assert.equal(isCleanOpening(GEM.gemId, GEM.seed, GEM.rank, report.blows), false);
});

test('when the blows run out the stone splits by itself, and the gem is free all the same', () => {
  const { act, told } = stand();
  const flakes = () => act.stone.flakes.findIndex(({ hides, layers }) => !hides && layers > 0);
  while (act.state.phase === 'work') {
    const { x, y } = act.stone.flakes[flakes()];
    play(act, [[Math.round(x), Math.round(y), 1]]);
  }
  assert.deepEqual([act.state.left, act.state.isSplit, told.at(-1).kind], [0, true, 'freed']);
  assert.ok(told.at(-1).fallen.length > 0, 'the rock that was left falls');
  assert.equal(act.report().isClean, false);
});

test('nothing is struck before the stone has arrived, or where there is no rock, and a blow there costs none', () => {
  const act = createChipAct(GEM);
  act.pointAt(CHIP_MIDDLE.x, CHIP_MIDDLE.y);
  act.strike();
  assert.equal(act.state.left, act.blowsMost);
  act.tick(1);
  act.pointAt(0, 0);
  act.strike();
  assert.equal(act.state.left, act.blowsMost);
  act.pointAt(CHIP_MIDDLE.x, CHIP_MIDDLE.y);
  act.strike();
  assert.equal(act.state.left, act.blowsMost - 1);
  assert.equal(act.state.turn, 1);
});

test('the tool stays on the drawing, on whole pixels, and the arrow keys move it', () => {
  const { act } = stand();
  act.pointAt(-20, 1000);
  assert.deepEqual([act.state.aim.x, act.state.aim.y], [0, CHIP_VIEW.height - 1]);
  act.pointAt(10.4, 20.6);
  act.step(1, -1);
  assert.deepEqual([act.state.aim.x, act.state.aim.y, act.state.aim.isShown], [13, 18, true]);
  act.hideAim();
  assert.equal(act.state.aim.isShown, false);
  act.cancel();
  act.strike();
  assert.deepEqual([act.state.phase, act.state.left], ['done', act.blowsMost]);
});

test('a better jeweler has more blows: 19 for each hundred layers over the gem at rank 25, and 26 at rank 100', () => {
  const stone = chipStone('pyrope', 7);
  const layers = stone.flakes.reduce((sum, flake) => sum + (flake.hides ? flake.layers : 0), 0);
  const blowsAt = (rank) => chipBlowsOf(stone, rank);
  assert.deepEqual([blowsAt(25), blowsAt(100)], [Math.round(layers * 0.19), Math.round(layers * 0.26)]);
  assert.deepEqual([blowsAt(1), blowsAt(140)], [blowsAt(25), blowsAt(100)], 'never fewer, never more');
  assert.ok(blowsAt(60) > blowsAt(25) && blowsAt(60) < blowsAt(100));
});

test('rock over the gem that hangs by one piece or none falls with the blow; rock beside the gem stays', () => {
  const rock = (/** @type {number} */ x, hides, near) => ({ x, y: 50, layers: 3, hides, near: new Set(near) });
  const owner = new Int16Array(CHIP_VIEW.width * CHIP_VIEW.height).fill(-1);
  owner[chipPixel(40, 50)] = 0;
  const flakes = [rock(40, false, [1, 2]), rock(60, true, [0]), rock(80, false, [0])];
  flakes[0].layers = 1;
  const stone = { flakes, owner, gem: new Uint8Array(owner.length) };
  const { kind, broken } = chipStrike(stone, 40, 50, 'chisel');
  assert.deepEqual(
    [kind, broken.map(({ flake, to }) => [flake, to])],
    [
      'break',
      [
        [0, 0],
        [1, 0],
      ],
    ],
  );
  assert.equal(flakes[2].layers, 3);
});

test('an opening is not clean with more blows than the stone gives, however well they fall', () => {
  const [gemId, seed, rank] = ['pyrope', 7, 25];
  const stone = chipStone(gemId, seed);
  const clean = cleanBlows(gemId, seed, rank);
  const beside = stone.flakes
    .filter((flake) => !flake.hides)
    .map(({ x, y }) => [Math.round(x), Math.round(y), CHIP_TOOL_NAMES.indexOf('chisel')]);
  assert.ok(beside.length + clean.length > chipBlowsOf(stone, rank));
  assert.equal(isCleanOpening(gemId, seed, rank, clean), true);
  assert.equal(isCleanOpening(gemId, seed, rank, [...beside, ...clean]), false);
});
