// A building's room on the game server holds the foes its pages ask for, where the server's reach holds indoors
// (game-server/src/interiors.js foesPlace, levels.js). A building lays out no foes of its own: every one is asked.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { existsSync } from 'node:fs';
import { loadGameFiles, createLevelSource } from '../../game-server/src/levels.js';
import { interiorLevel } from '../../game-server/src/interiors.js';
import { RoomFoes } from '../../game-server/src/foes.js';
import { floorLanding } from '../../src/player/enterExit.js';

const ARENA2 = process.env.ARENA2_PATH;
const skip = !ARENA2 || !existsSync(ARENA2) ? 'ARENA2_PATH not set (sh tools/fetch-data.sh)' : false;
const files = skip ? null : loadGameFiles(ARENA2);
const ROOT = new URL('../../', import.meta.url);
/** Tigonus: a jeweller's in Daggerfall's own layout. */
const SHOP = 'interior:m56939654.65792';
const RAT = 0;

const seatAt = (pos, account = 'acct-1') => {
  const sent = [];
  return { rid: `rid-${account}`, account, name: account, sheet: null, shadow: { anchored: true, motor: { pos: [...pos] } }, send: (f) => sent.push(f), sent };
};
/** A spot on the building's floor: the middle of its walls, landed. */
function floorOf(level) {
  const box = level.collider.bounds();
  for (let dx = 0; dx <= 4; dx += 0.5) {
    for (const s of [1, -1]) {
      const at = floorLanding(level.collider, [(box.min[0] + box.max[0]) / 2 + s * dx, box.max[1], (box.min[2] + box.max[2]) / 2]);
      if (at) return at;
    }
  }
  return null;
}

test('indoors: a building\'s level carries what a room\'s foes read only where the reach holds indoors', { skip }, async () => {
  const plain = await interiorLevel(files, SHOP, ROOT);
  assert.ok(plain && !plain.location && !plain.dungeon && !plain.bytes, 'as it was: no foes can stand');
  const level = await interiorLevel(files, SHOP, ROOT, undefined, { foes: true });
  assert.deepEqual(level.dungeon.blocks, []);
  assert.equal(level.location.dungeon.recordElement.header.locationId, 56939654);
  assert.equal(level.location.building, true);
  assert.equal(typeof level.bytes, 'function');
  assert.deepEqual(level.collider.bounds(), plain.collider.bounds(), 'the same walls');
  // the level source asks for it by the server's reach
  const at = (reach) => createLevelSource(ARENA2, ROOT, { reach, loaded: files })(SHOP);
  assert.deepEqual([!!(await at('bay')).location, !!(await at('dungeons')).location, !!(await at('indoors')).location, !!(await at('all')).location], [false, false, true, true]);
});

test('indoors: the foe a page asks for stands in a building, hunts, takes the server\'s blows and leaves a body', { skip }, async () => {
  const level = await interiorLevel(files, SHOP, ROOT, undefined, { foes: true });
  const foes = new RoomFoes({ level, log: () => {} });
  await foes.stand(5);
  assert.equal(foes.foes.length, 0, 'a building lays out none');
  assert.equal(foes.laidOut, true);
  const spot = floorOf(level);
  assert.ok(spot, 'the building has a floor');
  const seat = seatAt(spot);
  const foe = await foes.askStand(seat, { n: 1, t: RAT, p: [...spot], y: null, gender: 'unspecified', passive: false }, 1000).stood;
  assert.ok(foe && foe.enc && foe.asked && foe.i === 1);
  assert.deepEqual(seat.sent, [{ t: 'stood', n: 1, i: 1 }]);
  assert.ok(Math.abs(foe.ai.feet[1] - spot[1]) < 0.5, 'on the floor it was asked on');
  const frame = foes.frame(2000, true);
  assert.deepEqual(frame.x.map((r) => [r.i, r.t, r.d]), [[1, RAT, 0]]);
  assert.equal(frame.f.length, 0);
  const before = foe.entity.health;
  foes.nowMs = 3000;
  const landed = foes.hit(seat, { i: 1, kind: 'melee', dmg: 9999, xs: true }, 3000);
  assert.ok(landed != null && landed >= 0 && landed < 9999);
  assert.equal(foe.entity.health, Math.max(0, before - landed));
  foe.entity.health = 0.001;
  for (let t = 4000; !foe.dead && t < 60_000; t += 1000) foes.hit(seat, { i: 1, kind: 'melee', dmg: 0, xs: true }, t);
  assert.equal(foe.dead, true);
  assert.ok(foes.loot.boxes.has('enc:1'), 'its body is the room\'s loot');
  // outside the building's walls nothing stands
  assert.equal(foes.askStand(seat, { n: 2, t: RAT, p: [spot[0] + 5000, spot[1], spot[2]], y: null, gender: 'unspecified', passive: false }, 5000).refused, 'outside the walls');
});
