// The ride's motion in first person (src/systems/horse/rideMotion.js): which forged shot the mount and the hands show.
//
//   - the stride: the riding animator's four frames, its clock's; still, the stand
//   - the turn: read off the look's yaw, right as it rises, held a moment past it, gone after
//   - the ear flicks: standing still and not turning, now and then an ear, frame by frame, then the stand again; never
//     on the move or in a turn
//   - paused: the shot held
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createRideMotion, FIDGET_FRAME_TIME, FIDGET_GAP, TURN_RATE, TURN_HOLD } from '../../../src/systems/horse/rideMotion.js';
import { RIDE_FIDGETS } from '../../../src/systems/horse/rideForge.js';
import { RidingAnimator } from '../../../src/systems/riding.js';
import { TRANSPORT_MODES } from '../../../src/systems/transport.js';

test('RIDE-MOTION the stride: the riding animator\'s four frames on its clock; still, the stand', () => {
  const animator = new RidingAnimator();
  animator.mount(TRANSPORT_MODES.Horse, { rolls: () => 0 });
  const m = createRideMotion({ rand: () => 0.99 });
  const keys = new Set();
  for (let i = 0; i < 200; i++) {
    const r = animator.update(0.05, { mode: TRANSPORT_MODES.Horse, rolls: () => 0 });
    const shot = m.step(0.05, { frame: r.frame, yaw: 0 });
    assert.equal(shot.key, `gallop-${r.frame}`, 'the animator\'s own frame');
    keys.add(shot.key);
  }
  assert.deepEqual([...keys].sort(), ['gallop-0', 'gallop-1', 'gallop-2', 'gallop-3']);
  assert.equal(m.step(0.05, { frame: 2, walking: true, yaw: 0 }).key, 'walk-2');
  assert.equal(m.step(0.05, { frame: 2, standing: true, yaw: 0 }).key, 'stand-0');
});

test('RIDE-MOTION the turn: right as the yaw rises past the rate, left as it falls, held a moment, then gone', () => {
  const m = createRideMotion({ rand: () => 0.99 });
  const dt = 1 / 60;
  let yaw = 0;
  m.step(dt, { frame: 1, yaw });
  yaw += TURN_RATE * 1.5 * dt;
  const right = m.step(dt, { frame: 1, yaw });
  assert.equal(right.turn, 'R');
  assert.equal(right.key, 'gallop-1_tR');
  yaw -= TURN_RATE * 1.5 * dt;
  assert.equal(m.step(dt, { frame: 1, yaw }).turn, 'L', 'the other way at once');
  let held = 0;
  while (m.step(dt, { frame: 1, yaw }).turn) held += dt;
  assert.ok(held > TURN_HOLD - 2 * dt && held < TURN_HOLD + 2 * dt, `held about ${TURN_HOLD} s (${held.toFixed(3)})`);
  yaw += TURN_RATE * 0.5 * dt;
  assert.equal(m.step(dt, { frame: 1, yaw }).turn, '', 'a slow drift is no turn');
  const wrap = createRideMotion({ rand: () => 0.99 });
  wrap.step(dt, { yaw: Math.PI - 0.001 });
  assert.equal(wrap.step(dt, { yaw: -Math.PI + 0.02 }).turn, 'R', 'across the wrap, still the short way');
  assert.equal(m.step(dt, { yaw: null }).turn, '', 'no look, no turn');
});

test('RIDE-MOTION the ear flicks: still and not turning, now and then an ear, frame by frame, then the stand', () => {
  const m = createRideMotion({ rand: () => 0 });
  const dt = 0.05;
  const still = { standing: true, yaw: 0 };
  let t = 0;
  while (m.step(dt, still).key === 'stand-0') t += dt;
  assert.ok(Math.abs(t - FIDGET_GAP[0]) < dt * 1.5, `the first after the least gap (${t.toFixed(2)})`);
  assert.deepEqual(Object.keys(RIDE_FIDGETS), ['earL', 'earR'], 'the ears alone: no head turn standing');
  const seen = [m.now().key];
  for (let i = 0; i < 20; i++) seen.push(m.step(FIDGET_FRAME_TIME / 2, still).key);
  const played = [...new Set(seen.filter((k) => k !== 'stand-0'))];
  assert.deepEqual(played, ['earL-0', 'earL-1', 'earL-2'], 'its frames in order');
  assert.equal(seen.at(-1), 'stand-0', 'then the stand again');
  const moving = createRideMotion({ rand: () => 0 });
  assert.ok(Array.from({ length: 200 }, (_, i) => moving.step(dt, { frame: i % 4, yaw: 0 }).key).every((k) => k.startsWith('gallop-')), 'never on the move');
  const turning = createRideMotion({ rand: () => 0 });
  let yaw = 0;
  const keys = Array.from({ length: 200 }, () => turning.step(dt, { standing: true, yaw: (yaw += TURN_RATE * 2 * dt) }).key);
  assert.ok(keys.slice(1).every((k) => k === 'stand-0_tR'), 'never in a turn');
});

test('RIDE-MOTION paused: the shot held', () => {
  const m = createRideMotion({ rand: () => 0.99 });
  const before = m.step(0.2, { frame: 3, yaw: 0 });
  assert.equal(m.step(1, { frame: 0, yaw: 3, paused: true }), before);
  assert.equal(m.step(Number.NaN, { yaw: 0 }), before);
});

test('RIDE-MOTION the shot held makes none: a frame on the shot the frame before showed answers that very shot, a new shot a shot of its own, and the one before is left as it was (mutants: a new shot every frame; the last one written over)', () => {
  const m = createRideMotion({ rand: () => 0.99 });
  const still = m.step(0.016, { standing: true, yaw: 0 });
  assert.equal(m.step(0.016, { standing: true, yaw: 0 }), still, 'standing on: the same shot');
  const stride = m.step(0.016, { frame: 1, yaw: 0 });
  assert.notEqual(stride, still);
  assert.deepEqual([still.key, stride.key], ['stand-0', 'gallop-1'], 'each keeps its own');
  assert.equal(m.step(0.016, { frame: 1, yaw: 0 }), stride);
  assert.equal(m.step(0.016, { frame: 2, yaw: 0 }).key, 'gallop-2');
});
