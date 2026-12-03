// The step law (src/net/realm/stepLaw.js) as tables: a pose judged against the last, the pose's two words as the wire
// keeps them, and what a page says of its own moves (src/net/stepSay.js, fed by the motor's spawn).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { stepJudged, stepOver, stepSaidOf, stepCeilings, paceOk, STEP_MPS, STEP_HEADROOM, STEP_SLACK_M, STEP_GAP_MS, STEP_SAY_MS, STEP_PLACED_MAX } from '../../src/net/realm/stepLaw.js';
import { validPose } from '../../src/net/wire.js';
import { PlayerMotor, liveBody } from '../../src/player/motor.js';
import { readFileSync } from 'node:fs';
import { stepWords, bodyPlaced, poseTrailed, stepBack, _resetStepSay } from '../../src/net/stepSay.js';
import { setTimeScale, resetTimeScale } from '../../src/systems/timeScale.js';

const stood = (more = {}) => ({ x: 0, y: 0, z: 0, at: 0, have: 0, jp: 4, ...more });
const pose = (x, more = {}) => ({ x, y: 0, z: 0, ...more });

test('step law: a pose judged against the last, as a table', () => {
  /** @type {[string, any, any, number, boolean, string, number?][]} name, the state, the pose, when, native, verdict, metres over */
  const rows = [
    ['the first pose', null, pose(900), 5, false, 'first'],
    ['a run on foot', stood(), pose(14), 1000, false, 'ok'],
    ['ten times a run', stood(), pose(140), 1000, false, 'jump', 140 - 16],
    ['a little past a run', stood(), pose(40), 1000, false, 'fast', 40 - 16],
    ['a gallop', stood(), pose(28, { rd: 1 }), 1000, false, 'ok'],
    ['a gallop with no horse', stood(), pose(28), 1000, false, 'fast', 28 - 16],
    ['a dragon', stood(), pose(55, { rd: 3 }), 1000, false, 'ok'],
    ['a minute alone, ridden or not', stood(), pose(1700), 60_000, false, 'ok'],
    ['a minute alone, too far', stood(), pose(2500), 60_000, false, 'jump', 2500 - 1800],
    ['a journey at its pace', stood(), pose(1500, { tv: 100 }), 1000, false, 'ok'],
    ['a jump the page declared', stood(), pose(90_000, { jp: 5 }), 1000, false, 'told'],
    ['a count that did not move declares nothing', stood(), pose(90_000, { jp: 4 }), 1000, false, 'jump', 90_000 - 16],
    ['aboard a boat, as fast as one that flies', stood(), pose(55, { ab: ['x', 0, [0, 0, 0]] }), 1000, false, 'ok'],
    ['aboard a boat, faster than any', stood(), pose(500, { ab: ['x', 0, [0, 0, 0]] }), 1000, false, 'jump', 500 - 60],
    ['on a moving piece: the word frees it of nothing', stood(), pose(500, { pl: [1, 0, 0, 0] }), 1000, false, 'jump', 500 - 16],
    ['a native room counts in the map\'s units', stood(), pose(400), 1000, true, 'ok'],
    ['and a run is a run there too', stood(), pose(4000), 1000, true, 'fast', 100 - 16],
    ['a climb counts with the run', stood(), { x: 0, y: 40, z: 0 }, 1000, false, 'fast', 40 - 16],
    ['a fall is never judged', stood(), { x: 0, y: -400, z: 0 }, 1000, false, 'ok'],
    ['a long silence starts afresh', stood(), pose(90_000), STEP_GAP_MS + 1, false, 'first'],
    ['poses that came bunched spend what the stall earned', stood({ have: 32 }), pose(20), 50, false, 'ok'],
  ];
  for (const [name, last, p, at, native, want, over] of rows) {
    const r = stepJudged(last, p, at, native);
    assert.equal(r.v, want, name);
    if (over !== undefined) assert.ok(Math.abs((r.over ?? 0) - over) < 1e-6, `${name}: ${r.over} over`);
    assert.deepEqual([r.state.x, r.state.at], [p.x, at], `${name}: the state moves to the pose`);
  }
  // a journey's pace counts for no more than its room allows: the same step under a town's cap, and under none
  const fast = stepJudged(stood(), pose(1500, { tv: 100 }), 1000, false, STEP_MPS, true, 5);
  assert.deepEqual([fast.v, fast.over], ['jump', 1500 - 16 * 5]);
  assert.equal(stepJudged(stood(), pose(75, { tv: 100 }), 1000, false, STEP_MPS, true, 5).v, 'ok');
  assert.equal(stepJudged(stood(), pose(75, { tv: 100 }), 1000, false, STEP_MPS, true, 1).v, 'fast');
  // the step keeps the pace the pose said, so a cap that rises before it is judged again lets it by
  assert.equal(fast.step.pace, 100);
  assert.ok(stepOver(fast.step, STEP_MPS, 100).over <= 0 && stepOver(fast.step, STEP_MPS, 60).over > 0);
  // and the allowance it leaves fills at the capped pace
  assert.equal(stepJudged(null, pose(0, { tv: 100 }), 0, false, STEP_MPS, true, 5).state.have, 16 * 5 * 2 + STEP_SLACK_M);
  // the allowance is spent by a step and filled by time, never past two seconds' run and the slack
  const a = stepJudged(stood(), pose(10), 1000, false).state;
  assert.equal(a.have, 6);
  assert.equal(stepJudged(a, pose(10), 61_000, false).state.have, 30 * 60 + STEP_SLACK_M);
  assert.equal(stepJudged(stood({ have: 32 }), pose(0), 500, false).state.have, 32 + STEP_SLACK_M);
  // the slack is the allowance's, once, and no part of each step: twenty poses a second at twice the ceiling drain
  // the allowance and are then over, each one; a run just under the ceiling never is
  const run = (/** @type {number} */ mps, /** @type {number} */ steps) => {
    let s = stepJudged(null, pose(0), 0, false).state;
    let over = 0;
    for (let n = 1; n <= steps; n++) {
      const r = stepJudged(s, pose((n * mps) / 20), n * 50, false);
      s = r.state;
      if (r.v !== 'ok') over++;
    }
    return over;
  };
  assert.deepEqual([run(15, 400), run(32, 40) === 0, run(32, 100) > 50], [0, true, true]);
  // a placement count once heard is kept, so the next move of it is a jump declared
  assert.equal(stepJudged(stood(), pose(1), 1000, false).state.jp, 4);
  assert.equal(stepJudged(stood(), pose(1, { jp: 9 }), 1000, false).state.jp, 9);
});

test('step law: a character is held to its own pace with a little headroom, and to the game\'s top speeds where it has none', () => {
  assert.equal(stepCeilings(null), STEP_MPS);
  for (const bad of [{ foot: 0, ride: 9 }, { foot: 9 }, { foot: 9, ride: Infinity }, { foot: '9', ride: 9 }, { foot: 9, ride: 501 }])
    assert.deepEqual([paceOk(bad), stepCeilings(/** @type {any} */ (bad))], [false, STEP_MPS], JSON.stringify(bad));
  const slow = stepCeilings({ foot: 8, ride: 19, jump: 5 });
  assert.deepEqual(slow, { foot: 8 * STEP_HEADROOM, ride: 19 * STEP_HEADROOM, wing: STEP_MPS.wing, up: 5 * STEP_HEADROOM });
  // a slope climbs as fast as the body runs, and a run up it costs the run alone, not the two together
  assert.equal(stepJudged(stood(), { x: 8, y: 8, z: 0 }, 1000, false, slow).v, 'ok');
  // a jump rises no faster than the character's own leaves the ground: a master of Jumping rises where another cannot
  const leaper = stepCeilings({ foot: 8, ride: 19, jump: 18 });
  const leap = (/** @type {any} */ top) => stepJudged(stood({ have: 0 }), { x: 0, y: 17, z: 0 }, 1000, false, top).v;
  assert.deepEqual([leap(leaper), leap(slow)], ['ok', 'fast']);
  // fourteen metres in a second: within the game's top run, past this character's own
  assert.equal(stepJudged(stood(), pose(14), 1000, false).v, 'ok');
  const held = stepJudged(stood(), pose(14), 1000, false, slow);
  assert.deepEqual([held.v, Math.round((held.over ?? 0) * 10) / 10], ['fast', 5.2]);
  // and a faster character than the game's flat ceiling is given its own
  assert.equal(stepJudged(stood(), pose(19), 1000, false, stepCeilings({ foot: 18, ride: 30 })).v, 'ok');
  const over = stepJudged(stood(), pose(22), 1000, false, slow);
  assert.equal(over.v, 'fast');
  // a step past its allowance carries itself, to be judged again under other ceilings: a buff that reached the pace
  assert.ok(stepOver(/** @type {any} */ (over.step), slow).over > 0);
  assert.ok(stepOver(/** @type {any} */ (over.step), stepCeilings({ foot: 21, ride: 40 })).over <= 0);
  assert.equal(stepJudged(stood(), pose(20, { rd: 1 }), 1000, false, slow).v, 'ok', 'riding, its gallop');
});

test('step law: the pose keeps its two words within their bounds, and a pose that says neither keeps its bytes', () => {
  assert.deepEqual(stepSaidOf(3, 100), { jp: 3, tv: 100 });
  for (const [jp, tv] of [[0, 1], [-1, 0], [STEP_PLACED_MAX + 1, 101], [1.5, 2.5], ['3', '9'], [undefined, undefined]])
    assert.deepEqual(stepSaidOf(jp, tv), {}, JSON.stringify([jp, tv]));
  const p = { x: 1, y: 2, z: 3, yaw: 0, pitch: 0 };
  assert.deepEqual(validPose({ ...p, jp: 7, tv: 60 }), { ...validPose(p), jp: 7, tv: 60 });
  assert.equal(JSON.stringify(validPose({ ...p, jp: 0, tv: 1 })), JSON.stringify(validPose(p)));
});

test('step say: a placement is said for a while after the game made it, and a journey\'s top pace for a while after it ran', () => {
  _resetStepSay();
  resetTimeScale();
  assert.deepEqual(stepWords(1000), {}, 'a body nobody placed says nothing');
  bodyPlaced(2000);
  assert.deepEqual(stepWords(2000), { jp: 1 });
  assert.deepEqual(stepWords(2000 + STEP_SAY_MS - 1), { jp: 1 }, 'still said a minute on: a lone page says one pose a minute');
  assert.deepEqual(stepWords(2000 + STEP_SAY_MS), {});
  // any mode's motor is the player's body: its spawn is a placement, said from the real clock
  new PlayerMotor({}).spawn(9, 0, 9);
  assert.deepEqual(stepWords(), { jp: 2 });
  for (let n = 2; n < STEP_PLACED_MAX; n++) bodyPlaced(0);
  assert.equal(stepWords(1).jp, STEP_PLACED_MAX);
  bodyPlaced(0);
  assert.equal(stepWords(1).jp, 1, 'the count goes round past its top, never to nothing');
  // a journey: its top pace, held for the while, then the pace that still runs, then none
  _resetStepSay();
  setTimeScale(100);
  assert.deepEqual(stepWords(1000), { tv: 100 });
  setTimeScale(60);
  assert.deepEqual(stepWords(2000), { tv: 100 }, 'the road\'s pace stands over the open ground\'s for its while');
  assert.deepEqual(stepWords(1000 + STEP_SAY_MS), { tv: 60 });
  resetTimeScale();
  assert.deepEqual(stepWords(1000 + STEP_SAY_MS + 5), { tv: 60 }, 'said a while after the journey ended');
  assert.deepEqual(stepWords(1000 + 2 * STEP_SAY_MS + 5), {});
  _resetStepSay();
});

test('step back: the body is put back where it stood when it said the pose a room names, through a shift of the world\'s origin', () => {
  _resetStepSay();
  const body = new PlayerMotor({});
  body.spawn(100, 5, 100);
  body.update(0, {}, 0);
  assert.equal(liveBody(), body, 'the body that stepped last is the live one');
  // three poses said as it walks; the wire's frame is not the scene's
  for (const n of [0, 1, 2]) {
    body.pos[0] = 100 + n * 10;
    poseTrailed({ x: 5000 + n * 400, y: 5, z: 7000 });
  }
  // the world's origin shifts under it: the ground it stood on is the same ground
  body.offsetOrigin([-1000, 0, 250]);
  assert.deepEqual([...body.pos], [-880, 5, 350]);
  const before = stepWords().jp ?? 0;
  assert.equal(stepBack({ x: 5410, y: 5, z: 7000 }), true, 'the pose nearest the one named');
  assert.deepEqual([...body.pos], [110 - 1000, 5, 100 + 250]);
  assert.equal(stepWords().jp, before + 1, 'placed as the game places it: its next pose says the jump');
  assert.equal(stepBack({ x: 5410, y: 5, z: 7000 }), false, 'the trail starts afresh from where it was put');
  // a word that names no place, and a body that is live no more, move nothing
  poseTrailed({ x: 1, y: 1, z: 1 });
  assert.equal(stepBack({ x: 1, y: NaN, z: 1 }), false);
  new PlayerMotor({}).update(0, {}, 0);
  assert.equal(stepBack({ x: 1, y: 1, z: 1 }), false);
  _resetStepSay();
});

test('step say: the session lays the words on every pose it sends, and a server\'s motor says nothing', () => {
  const read = (/** @type {string} */ p) => readFileSync(new URL(`../../${p}`, import.meta.url), 'utf8');
  assert.match(read('src/net/online.js'), /\.\.\.\(ab \? \{ ab \} : \{\}\), \.\.\.stepWords\(\), ts: this\._stampTs\(\) \};/);
  assert.match(read('src/net/loneSleep.js'), /\.\.\.\(ab \? \{ ab \} : \{\}\), \.\.\.stepWords\(\), ts: s\._stampTs\(\) \};/);
  // the motor only calls what a page set: the relay and the game server import no stepSay
  assert.doesNotMatch(read('src/player/motor.js'), /stepSay\.js'/);
  assert.match(read('src/player/motor.js'), /_placed\?\.\(\);/);
  // and the session keeps where the body stood beside each pose, and obeys its own room's word that puts it back
  assert.match(read('src/net/online.js'), /_poseOut\(pose\) \{\n\s*poseTrailed\(pose\);/);
  assert.match(read('src/net/online.js'), /\} else if \(m\.t === 'back'\) \{\n[^\n]*\n\s*if \(primary\) stepBack\(m\.p\);/);
});
