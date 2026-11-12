// The server's rules about where a player stands are no stricter than the page they judge (game-server/src/sight.js).
// A page swings at a foe whose middle its eye sees within the weapon's reach (scenes/dungeonContext.js canSee,
// combat/playerWeapon.js playerMeleeCanHit), so from every floor spot where that holds, the server's reach holds too.
// The seats here stand on the floor a player stands on, never at the foe's own place.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { WEAPON_REACH } from '../../src/combat/playerWeapon.js';
import { EYE_HEIGHT } from '../../src/player/motor.js';
import { floorLanding } from '../../src/player/enterExit.js';
import { RoomFoes, MELEE_SLACK_M, MELEE_UP_M, TRAIL_TICKS } from '../../game-server/src/foes.js';
import { bodySees, marksAcross, swingNear, CHEST_M } from '../../game-server/src/sight.js';
import { skip, PARITY, seatAt, roomFoes } from './gsLootSeats.mjs';

const round = (v) => Math.round(v * 100) / 100;

test('sight: a body sees a mark from its chest, then from its eyes; a point\'s marks lie to each side across the line', () => {
  const feet = [10, 5, 20];
  const marks = [[12, 6, 20], [12, 5.2, 20]];
  const tried = [];
  const lines = (open) => (tried.length = 0, bodySees((p, q) => (tried.push([round(p[1] - feet[1]), q]), open(p, q)), feet, marks));
  assert.equal(lines(() => false), false, 'a wall on every line');
  assert.deepEqual(tried, [[CHEST_M, marks[0]], [CHEST_M, marks[1]], [round(EYE_HEIGHT), marks[0]], [round(EYE_HEIGHT), marks[1]]], 'the chest to each mark, then the eyes to each');
  assert.equal(lines(() => true), true);
  assert.equal(tried.length, 1, 'the first clear line is enough');
  assert.equal(lines((p, q) => p[1] - feet[1] > 1.5 && q === marks[1]), true, 'seen from the eyes alone, by its second mark alone');
  // along x the sides lie along z; along z, along x; straight over it there is no side to take
  assert.deepEqual(marksAcross([0, 0, 0], [2, 1, 0], 0.5).map((m) => m.map(round)), [[2, 1, 0], [2, 1, 0.5], [2, 1, -0.5]]);
  assert.deepEqual(marksAcross([0, 0, 0], [0, 1, 3], 0.5).map((m) => m.map(round)), [[0, 1, 3], [-0.5, 1, 3], [0.5, 1, 3]]);
  assert.deepEqual(marksAcross([4, 0, 4], [4, 2, 4], 0.5).map((m) => m.map(round)), [[4, 2, 4], [4, 2, 4], [4, 2, 4]]);
});

test('sight: a foe is near a swing by the ground and the height between the feet, or from the striker\'s eyes to its middle as the page measures', () => {
  const reach = WEAPON_REACH + MELEE_SLACK_M;
  const near = (p, half = 0.9) => swingNear([0, 0, 0], p, half, reach, MELEE_UP_M);
  assert.equal(near([reach - 0.1, 0, 0]), true);
  assert.equal(near([reach + 0.1, 0, 0]), false, 'past the reach across the ground');
  assert.equal(near([1, MELEE_UP_M, 0]), true);
  assert.equal(near([1, -MELEE_UP_M - 0.1, 0]), false, 'too far under');
  // a small flyer overhead: its feet past the height between feet, its middle within reach of the eyes
  assert.equal(near([0.5, 3.6, 0], 0.25), true, 'the page\'s eye reaches it');
  assert.equal(near([0.5, 6, 0], 0.25), false);
  assert.equal(near([3, 3.6, 0], 0.25), false, 'nor one that far up and across');
});

test('melee reach: a table between the two refuses nothing, a wall refuses the swing, and each place of the foe\'s trail is tried', () => {
  const seat = seatAt([0, 0, 0]);
  const foe = (feet, more = {}) => ({ ai: { feet, height: 1.8 }, trailN: 0, trail: new Float32Array(TRAIL_TICKS * 3), ...more });
  const reaches = (sees, f) => RoomFoes.prototype.reaches.call({ sees }, seat, f);
  // a table top at chest height: the level line from chest to chest meets it, the line from the eyes to the foe's middle does not
  const table = (p, q) => !(Math.abs(p[1] - 1) < 1e-6 && Math.abs(q[1] - 1) < 1e-6);
  assert.equal(reaches(table, foe([2, 0, 0])), true, 'the page\'s own line stands');
  assert.equal(reaches(() => false, foe([2, 0, 0])), false, 'a wall on every line');
  const lines = [];
  reaches((p, q) => (lines.push([round(p[1]), round(q[1])]), false), foe([2, 0, 0]));
  assert.deepEqual(lines, [[1, 1], [1, 0.9], [1.7, 1], [1.7, 0.9]], 'chest and eyes, to the foe\'s chest and its middle');
  // the foe stepped out of reach a moment ago: the place it stood at a tick back is within it
  const moved = foe([9, 0, 0], { trailN: 1 });
  moved.trail.set([2, 0, 0], 0);
  assert.equal(reaches(() => true, moved), true, 'struck where the page\'s puppet still stands');
  assert.equal(reaches(() => true, foe([9, 0, 0])), false, 'and not with no trail');
  assert.equal(RoomFoes.prototype.reaches.call({ sees: () => true }, { shadow: { anchored: false } }, foe([2, 0, 0])), false, 'a seat with no body swings at nothing');
});

test('melee reach on the game files: from every floor spot where the page\'s eye sees a foe\'s middle within the weapon\'s reach, the server lands the swing; behind a wall it does not', { skip }, async () => {
  const { foes } = await roomFoes(PARITY);
  const collider = foes.level.collider;
  const seat = seatAt([0, 0, 0]);
  let pages = 0;
  let walled = 0;
  for (const f of foes.foes) {
    if (!f || f.dead) continue;
    const at = Array.from(f.ai.feet);
    const half = (f.ai.height ?? 1.8) / 2;
    const middle = [at[0], at[1] + half, at[2]];
    for (let dz = -3; dz <= 3; dz += 0.5) {
      for (let dx = -3; dx <= 3; dx += 0.5) {
        if (Math.hypot(dx, dz) < 0.5) continue;
        // each floor at this spot near the foe's level: the storey's own, and a low space's
        const floors = [];
        for (const up of [1.8, 0.9, 0.3]) {
          const feet = floorLanding(collider, [at[0] + dx, at[1] + up, at[2] + dz]);
          if (feet && Math.abs(feet[1] - at[1]) <= 2.5 && !floors.some((g) => Math.abs(g[1] - feet[1]) < 0.05)) floors.push(feet);
        }
        for (const feet of floors) {
          seat.shadow.motor.pos = feet;
          const eye = [feet[0], feet[1] + EYE_HEIGHT, feet[2]];
          const page = Math.hypot(middle[0] - eye[0], middle[1] - eye[1], middle[2] - eye[2]) <= WEAPON_REACH && foes.sees(eye, middle);
          const lands = foes.reaches(seat, f);
          if (page) {
            pages++;
            assert.equal(lands, true, `foe ${f.i} at ${at.map(round)}: the page swings from ${feet.map(round)}, so the server lands it`);
          } else if (!lands && Math.hypot(dx, dz) <= WEAPON_REACH) walled++;
        }
      }
    }
  }
  assert.ok(pages >= 500, `floor spots where the page swings (guard), ${pages}`);
  assert.ok(walled >= 10, `spots within reach across the ground with a wall between (guard), ${walled}`);
});
