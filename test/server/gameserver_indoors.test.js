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

test('indoors: a foe its page leads stands in a building with no brain of the server\'s: its page moves it, the server holds its health and rolls every blow, and it goes when its page takes it down or leaves', { skip }, async () => {
  const level = await interiorLevel(files, SHOP, ROOT, undefined, { foes: true });
  const foes = new RoomFoes({ level, log: () => {} });
  await foes.stand(5);
  const spot = floorOf(level);
  const seat = Object.assign(seatAt(spot), { level: 6 });
  const led = (n, p, more = {}) => ({ n, t: RAT, p: [...p], y: null, gender: 'unspecified', passive: false, led: true, ...more });
  const near = [spot[0] + 1.2, spot[1], spot[2]];
  const foe = await foes.askStand(seat, led(41, near), 1000).stood;
  assert.ok(foe.led && foe.asked && foe.i === 1 && foe.askN === 41);
  assert.deepEqual([...foe.ai.feet], near, 'on the feet its page named, the page\'s own floor');
  assert.equal(foe.entity.progression ?? null, null, 'a building scales no foe, as its page’s build scales none there');
  // outside the building, or far from its asker, it stands nowhere
  assert.equal(foes.askStand(seat, led(42, [spot[0] + 5000, spot[1], spot[2]]), 1000).refused, 'outside the walls');
  // the room steps: the server runs no brain for it, so it stands where its page put it and swings at nobody
  const players = new Map([[seat.rid, seat]]);
  for (let t = 1050; t <= 3000; t += 50) foes.step(t, players);
  assert.deepEqual([...foe.ai.feet], near);
  assert.equal(seat.sent.filter((f) => f.t === 'harm').length, 0);
  // the server's stream names its asker and the ask's number, so each page finds its own foe, or its puppet of it
  const rec = foes.frame(3000, true).x[0];
  assert.deepEqual([rec.i, rec.an, rec.ao, rec.ld, rec.h], [1, 41, seat.rid, 1, foe.entity.health]);
  assert.equal('an' in (foes.frame(3100, false)?.x?.[0] ?? {}), false, 'said once, and on each full frame');
  // its page leads it, the server rolls a melee blow on it and the blow it lands
  assert.equal(foes.ledMoved(seat, [{ i: 1, p: [spot[0] + 0.8, spot[1], spot[2]], y: 1 }], 3200), 1);
  const before = foe.entity.health;
  const landed = foes.hit(seat, { i: 1, kind: 'melee', dmg: 9999, xs: true }, 4000);
  assert.ok(landed != null && landed < 9999);
  const harm = foes.swing(seat, { i: 1 }, 4500);
  assert.ok(harm && harm.t === 'harm' && harm.xs === 1 && harm.far === undefined, JSON.stringify(harm));
  // a shaft or a spell its page resolved is taken as the page says, counted on the seat; on a foe the server runs, refused
  const struck = foe.entity.health;
  assert.equal(foes.hit(seat, { i: 1, kind: 'spell', dmg: 3, xs: true }, 5000), Math.min(3, struck));
  assert.equal(foe.entity.health, Math.max(0, struck - 3));
  assert.ok(before >= foe.entity.health);
  assert.match(foes.summary(seat), /3 damage on led foes as its page said/);
  const full = await foes.askStand(seat, led(43, near, { led: false }), 6000).stood;
  assert.equal(foes.hit(seat, { i: full.i, kind: 'spell', dmg: 3, xs: true }, 7000), null, 'the server casts at its own');
  // its page took it down: it is gone with no body; another account's word takes down nothing
  const other = seatAt(spot, 'acct-2');
  assert.equal(foes.ledGone(other, { i: 1 }), 0);
  assert.equal(foes.ledGone(seat, { i: 1 }), 1);
  assert.equal(foes.rest.get(1), null);
  assert.equal(foes.loot.boxes.has('enc:1'), false);
  // its seat leaves: every led foe it asked for goes, and the one the server runs stays
  await foes.askStand(seat, led(44, near), 8000).stood;
  await foes.askStand(seat, led(45, near), 8000).stood;
  assert.equal(foes.ledGone(seat), 2);
  assert.deepEqual([...foes.rest.values()].map((f) => f.i), [full.i]);
});
