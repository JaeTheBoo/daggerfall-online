// Where a swing sees a body the relay runs (world/gate/gateBoss.js bodySight): the surface point bossReach measures the
// reach to, else the point the look aims at. Driven through the game's own projection and view test, at its own eye
// height and reach, against the Sky Ketch's tuning-fork and the Tonal Warden. tools/mutants/forkhits.json.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { bodySight, bodyAimPoint, bossReach } from '../../../src/world/gate/gateBoss.js';
import { perspective, lookAt, multiply, mirrorProjectionX } from '../../../src/world/mat4.js';
import { makeInView } from '../../../src/player/cameraView.js';
import { WEAPON_REACH, playerMeleeCanHit } from '../../../src/combat/playerWeapon.js';
import { EYE_HEIGHT } from '../../../src/player/motor.js';
import { KW_FORK, KW_BODY } from '../../../src/net/ketch/ketchWarden.js';

/** The default view: 65 degrees high, a wide screen, mirrored as the game draws it. */
const PROJECTION = mirrorProjectionX(perspective((65 * Math.PI) / 180, 16 / 9, 0.05, 500));
const FORK = Object.freeze({ feet: [0, 0, 0], height: KW_FORK.h, radius: KW_FORK.r });
const WARDEN = Object.freeze({ feet: [0, 0, 0], height: KW_BODY.h, radius: KW_BODY.r });
const OPEN = () => Infinity;

/** A player whose eye stands `distance` m south of the body's axis, looking at `target`: the eye, the look, the view test. */
function lookingAt(distance, target) {
  const eye = [0, EYE_HEIGHT, -distance];
  const look = [target[0] - eye[0], target[1] - eye[1], target[2] - eye[2]];
  return { eye, look, inView: makeInView(PROJECTION, lookAt(eye, target, [0, 1, 0]), multiply) };
}
/** Whether that player's swing meets the body, by the swing's own test. */
function swingMeets({ eye, look, inView }, body, raycast = OPEN) {
  const sight = bodySight(eye, look, body, inView, raycast);
  return playerMeleeCanHit(sight.dist, sight.inView, sight.losClear);
}

const TINES = [0, KW_FORK.h - 0.1, 0];
const STEM = [0, 0.6, 0];

test('A FORK IS MET WHERE THE PLAYER AIMS: from inside its body and from close by, a swing at its glowing tines or its stem meets it; its surface point alone, low by the eye, left the screen there (mutants: the aimed point never tried; the aim unclamped)', () => {
  for (const distance of [0.3, 0.5, 0.85, 1, 1.2, 1.5, 2.5]) {
    for (const [part, target] of [['tines', TINES], ['stem', STEM]]) {
      assert.equal(swingMeets(lookingAt(distance, target), FORK), true, `${distance} m from its axis, at its ${part}`);
    }
  }
  const close = lookingAt(1, TINES);
  assert.equal(close.inView(bossReach(close.eye, FORK).point), false, 'its surface point is off the screen there');
  const inside = lookingAt(0.3, STEM);
  assert.equal(inside.inView(bossReach(inside.eye, FORK).point), false, 'and behind the eye from inside it');
  assert.equal(bodySight(close.eye, null, FORK, close.inView, OPEN).inView, false, 'with no look to aim by, none');
});

test('THE AIMED POINT ASKS NO MORE REACH AND NO LESS SIGHT: a fork past the swing\'s reach is not met however it is aimed at; a look away from it never meets it; a wall between the eye and the aimed point turns the swing (mutants: the wall not asked at the aimed point; a look behind aiming)', () => {
  const far = lookingAt(KW_FORK.r + WEAPON_REACH + 0.3, TINES);
  assert.equal(swingMeets(far, FORK), false, 'past its reach');
  const away = lookingAt(1, [0, TINES[1], -10]);
  assert.equal(swingMeets(away, FORK), false, 'looking away from it');
  assert.equal(bodyAimPoint(away.eye, away.look, FORK), null, 'no point aimed at behind the eye');
  const close = lookingAt(1, TINES);
  assert.equal(swingMeets(close, FORK, () => 0.4), false, 'a wall 0.4 m out');
});

test('THE AIMED POINT IS ON THE AXIS, FROM ITS FEET TO ITS CROWN: where the look passes nearest it; a look over its crown aims at the crown, under its feet at its feet; straight down at the feet, straight up at the crown', () => {
  const at = (eye, look) => bodyAimPoint(eye, look, FORK);
  const close = (p, q) => p.every((v, k) => Math.abs(v - q[k]) < 1e-9);
  assert.ok(close(at([0, 1.7, -1], [0, 0, 1]), [0, 1.7, 0]), 'level: at the eye\'s height');
  assert.ok(close(at([0, 1.7, -1], [0, 0.42, 1]), [0, 2.12, 0]), 'up at the tines');
  assert.ok(close(at([0, 1.7, -1], [0, 5, 1]), [0, KW_FORK.h, 0]), 'over its crown: the crown');
  assert.ok(close(at([0, 1.7, -1], [0, -5, 1]), [0, 0, 0]), 'under its feet: the feet');
  assert.ok(close(at([0.2, 1.7, 0], [0, -1, 0]), [0, 0, 0]), 'straight down: the feet');
  assert.ok(close(at([0.2, 1.7, 0], [0, 1, 0]), [0, KW_FORK.h, 0]), 'straight up: the crown');
});

test('A TALL BODY IS SEEN AS IT WAS: where its surface point is on the screen, the sight is that point\'s - the wall asked there, the reach to its skin (mutants: the surface point never tried)', () => {
  const view = lookingAt(KW_BODY.r + 1.5, [0, EYE_HEIGHT, 0]);
  const asked = [];
  const sight = bodySight(view.eye, view.look, WARDEN, view.inView, (from, dir, length) => (asked.push(length), Infinity));
  const reach = bossReach(view.eye, WARDEN);
  assert.deepEqual(sight, { dist: reach.dist, inView: true, losClear: true });
  assert.equal(asked.length, 1, 'one wall asked');
  assert.ok(Math.abs(asked[0] - Math.hypot(...reach.point.map((v, k) => v - view.eye[k]))) < 1e-9, 'at its surface point');
});
