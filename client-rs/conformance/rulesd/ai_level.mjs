// The enemy-motor parts' one level (ai_enemy_motor.mjs, ai_tactics_brain.mjs, ai_enhanced_motor.mjs): named buckets
// of triangles on a collider.js Collider. tests/ai_kit builds the same level on dfo-motor's Collider. Run alone it
// writes nothing.
import { Collider } from '../../../src/player/collider.js';

const IDENTITY = [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];

/** The level, as named buckets of triangles (x, y, z per corner), shifted by `o` (a run past the Iliac Bay). */
export function level(o = [0, 0, 0]) {
  const buckets = {};
  const put = (key) => (buckets[key] ??= []);
  const quad = (key, a, b, c, d) => {
    const t = put(key);
    for (const p of [a, b, c, a, c, d]) t.push(p[0] + o[0], p[1] + o[1], p[2] + o[2]);
  };
  const box = (key, x0, z0, x1, z1, y0, y1) => {
    quad(key, [x0, y1, z0], [x0, y1, z1], [x1, y1, z1], [x1, y1, z0]);
    quad(key, [x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]);
    quad(key, [x0, y0, z1], [x0, y1, z1], [x1, y1, z1], [x1, y0, z1]);
    quad(key, [x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]);
    quad(key, [x1, y0, z0], [x1, y0, z1], [x1, y1, z1], [x1, y1, z0]);
  };
  quad('floor', [-30, 0, -30], [-30, 0, 30], [30, 0, 30], [30, 0, -30]);
  box('wall', 6, -12, 6.3, -1, 0, 3); // a wall at x = 6 with a doorway at z -1..1
  box('wall', 6, 1, 6.3, 12, 0, 3);
  box('door', 6.05, -1, 6.25, 1, 0, 2.4); // the action door in it
  box('ledge', -20, -6, -12, 6, 0, 2); // a 2 m platform
  quad('ramp', [-4, 0, 12], [0, 0, 12], [0, 2, 18], [-4, 2, 18]); // a ramp up to a landing
  box('ramp', -4, 18, 0, 22, 0, 2);
  box('pillar', 2, -7, 3, -6, 0, 3);
  box('tower', 14, 14, 18, 18, 0, 7); // a drop past the fall damage threshold
  return buckets;
}

export function build(buckets, ground) {
  const col = new Collider(ground ? (x, z) => 0.02 * (x - ground) : undefined);
  for (const [k, t] of Object.entries(buckets)) col.addMesh(k, t, t.map((_, i) => i).filter((i) => i < t.length / 3), IDENTITY);
  // dfo-motor's MoveOut carries no `sides` (CollidedSides), so the door crouch never starts on the Rust side: it is
  // dropped here too, and tests/ai_enemy_motor.rs holds HeightAdjust on its own.
  const move = col.move.bind(col);
  col.move = (...a) => ({ ...move(...a), sides: false });
  return col;
}

/** A motor's state as the runs record it; tests/ai_kit's `fields` reads the same off the Rust foe. */
export const FIELDS = (ai) => [
  ai.feet[0], ai.feet[1], ai.feet[2], ai.yaw, ai.moving, ai.detected, ai.inSight, ai.obstacleDetected, ai.fallDetected,
  ai.giveUpTimer, ai.avoidObstaclesTimer, V3(ai.destination), ai.searchMult, ai.velY, ai.isGrounded, ai.lastHadLOSTimer,
  ai.doorKey ?? null, ai.landedFall, ai.wouldBeSpawned, ai.hasEncounteredPlayer, ai.justEncountered, ai.canAct ?? null,
  ai.hurtKnock, ai.knockbackSpeed, ai.fleeLeft, ai.walkArrived ?? null, V3(ai.predictedTargetPos), ai.stopDistance,
  ai.lastGroundedY, ai._dist, ai._following, ai.checkingClockwise, V3(ai.detourDestination), ai.foundDoor,
];
const V3 = (p) => (p ? [p[0], p[1], p[2]] : null);
