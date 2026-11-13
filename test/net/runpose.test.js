// The pose's move bit as world.js sends it: `mv` 2 says the run to the others, so it says it only where my own sprite
// shows the run (eotbMoves.js spriteMoveOf): never swimming or levitating, where the motor keeps the last run flag
// (motor.js sets isRunning only on the ground). The statement is mounted from comment-stripped source.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { spriteMoveOf } from '../../src/player/eyeOfTheBeholder/eotbMoves.js';

const strip = (s) => s.replace(/\/\*[\s\S]*?\*\//g, ' ').replace(/\/\/[^\n]*/g, ' ');
const W = strip(readFileSync(new URL('../../src/scenes/world.js', import.meta.url), 'utf8'));

/** world.js's `const mv = ...;` statement. */
function mvStatement() {
  const at = W.indexOf('const mv = !moved ? 0 : riding ?');
  assert.ok(at >= 0, 'world.js sends the move bit');
  return W.slice(at, W.indexOf(';', W.indexOf('isRunning', at)) + 1);
}
const mvOf = (player, { moved = true, riding = false } = {}) =>
  new Function('player', 'moved', 'riding', 'chooseTable', 'tableMoveSpeed', `${mvStatement()}\nreturn mv;`)(
    player, moved, riding, () => 'WalkHorse', () => 0);

test('RUNPOSE1: the run bit goes out only where my own sprite runs: never swimming or aloft', () => {
  assert.equal(mvOf({ isRunning: true }), 2, 'running on foot');
  assert.equal(mvOf({ isRunning: false }), 1, 'walking');
  assert.equal(mvOf({ isRunning: true }, { moved: false }), 0, 'still');
  assert.equal(mvOf({ isRunning: true, swimming: true }), 1, 'swimming: no run, though the motor kept its flag');
  assert.equal(mvOf({ isRunning: true, levitating: true }), 1, 'levitating: no run');
  for (const s of [{ swimming: true }, { levitating: true }]) assert.equal(spriteMoveOf({ running: true, moving: true, ...s }), null, 'nor on mine');
});
