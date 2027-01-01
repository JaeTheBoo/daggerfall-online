// Flurry, Swift Technique and Thrifty Quiver as the game server counts them from a seat's record (game-server/src/shots.js,
// seatSwing.js, bossBlows.js, seatHands.js, swingWatch.js): a bow's arrow and its wait for full damage, a technique's
// wait, the arrows a quiver keeps, and the least time between two swings at a foe and at another player.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { SWING_FLOOR_S } from '../../src/characters/weaponStates.js';
import { TECHNIQUES } from '../../src/combat/technique/techniqueRoster.js';
import { BOSS_KINDS } from '../../src/net/bossBlowLaw.js';
import { readGsHit, readGsShot } from '../../src/net/gsWire.js';
import { computeEntityMods } from '../../src/systems/entityMods.js';
import { equipItem } from '../../src/systems/equip.js';
import { ARROW_FLIGHT_SPEED } from '../../src/systems/spellcast.js';
import { rollBossBlow } from '../../game-server/src/bossBlows.js';
import { swingFloorOf } from '../../game-server/src/seatHands.js';
import { SHOT_CLOCK_SLACK_MS } from '../../game-server/src/shots.js';
import { ownSwing } from '../../game-server/src/swingWatch.js';
import { affix, wearSupport } from '../supportPieces.mjs';
import { caster, fly, room, skip } from './spellRoom.mjs';

const [LONGSWORD, LONG_BOW, ARROWS] = [120, 130, 131];
const AWAY = [-8, 0, -8];
const piece = (template, affixes = []) =>
  Object.assign(
    createWeapon(template, 0, () => 0.5),
    { rarity: 'rare', isIdentified: true, affixes },
  );
const quiver = (stackCount) =>
  Object.assign(
    createWeapon(ARROWS, 0, () => 0.5),
    { stackCount },
  );
/** A seat at the room's middle whose record holds `items`, the first in its hands, and wears one ring or amulet for each line. */
function recordSeat(items, lines = [], rid = 'seat0001') {
  const seat = caster([0, 0, 0], [], rid);
  Object.assign(seat.shadow.motor, { height: 1.8, eye: [0, 1.6, 0] });
  Object.assign(seat.sheet, { servedPlayer: true, _online: true, items: [...items] });
  seat.sheetFrom = 'record';
  equipItem(seat.sheet, items[0]);
  wearSupport(seat.sheet, ...lines.map((line) => [line]));
  computeEntityMods(seat.sheet);
  return seat;
}
/** Shot `n` of `seat` at the foe that stands AWAY, conjured when `summoned`, with a technique's part `tc`. */
function loose(foes, seat, n, nowMs, { summoned = false, tc = null } = {}) {
  const eye = seat.shadow.motor.eye;
  const way = [AWAY[0] - eye[0], 0.9 - eye[1], AWAY[2] - eye[2]];
  const length = Math.hypot(...way);
  const frame = { t: 'shot', n, o: eye, d: way.map((part) => part / length), dr: 0, w: [LONG_BOW, 0] };
  const shot = readGsShot({ ...frame, ...(summoned ? { s: 1 } : {}), ...(tc ? { tc } : {}) });
  const flight = foes.shots.loose(seat, shot, nowMs);
  fly(foes);
  return flight;
}

test('a Flurry’s arrow flies faster, and its bow is whole again sooner', { skip }, async () => {
  const { foes } = await room([AWAY]);
  const lines = [affix('flurry', 5), affix('flurry', 5)];
  const [plain, quick] = [
    recordSeat([piece(LONG_BOW), quiver(20)]),
    recordSeat([piece(LONG_BOW), quiver(20)], lines, 'seat0002'),
  ];
  assert.equal(loose(foes, plain, 1, 1000).speed, ARROW_FLIGHT_SPEED);
  assert.ok(Math.abs(loose(foes, quick, 1, 1000).speed - ARROW_FLIGHT_SPEED * 1.1) < 1e-9);
  // each shot comes 0.92 s after the last: sooner than a Long Bow's 1.25 s less the slack, not than a tenth quicker one's
  const stacks = (seat) => [2, 3, 4].map((n) => loose(foes, seat, n, 1000 + (n - 1) * 920).data.fast);
  assert.deepEqual(stacks(quick), [0, 1, 2], 'the slack is given once');
  assert.deepEqual(stacks(plain), [1, 2, 3]);
});

test('Swift Technique opens a technique sooner, for a shaft and for a swing', { skip }, async () => {
  const { foes } = await room([AWAY]);
  const bow = piece(LONG_BOW, [affix('technique', 20, 'pierce')]);
  const seat = recordSeat([bow, quiver(20)], [affix('swiftTechnique', 18), affix('swiftTechnique', 12)]);
  const ready = 1000 + TECHNIQUES.pierce.cooldown * 700 - SHOT_CLOCK_SLACK_MS;
  const shot = (n, nowMs) => loose(foes, seat, n, nowMs, { tc: { i: 'pierce' } });
  assert.ok(shot(1, 1000));
  assert.equal(shot(2, ready - 1), null, 'three tenths sooner, and no more');
  assert.ok(shot(3, ready));
});

test('a quiver that keeps arrows spends none of the record’s rounds, and only so many', { skip }, async () => {
  const { foes } = await room([AWAY]);
  const lines = [];
  foes.log = (line) => /past the \d+ (conjured )?rounds/.test(line) && lines.push(line);
  const thrifty = recordSeat([piece(LONG_BOW, [affix('thriftyQuiver', 30)]), quiver(1)]);
  const shots = (seat, count, terms) =>
    Array.from({ length: count }, (_, k) => loose(foes, seat, k + 1, 1000 + k * 1000, terms)?.data.summoned);
  assert.deepEqual(shots(thrifty, 12, { summoned: true }), Array(12).fill(true), 'each flies as a conjured one');
  assert.deepEqual(lines, [], 'none past the rounds');
  assert.equal(foes.shots._seat(thrifty, 0).spent, 0);
  shots(thrifty, 40, { summoned: true });
  assert.equal(lines.length, 1, 'a page that keeps every arrow is told of');
  const plain = recordSeat([piece(LONG_BOW), quiver(1)], [], 'seat0002');
  shots(plain, 1, { summoned: true });
  assert.equal(lines.length, 2, 'a plain bow keeps none');
});

test('on a boss the relay runs, a Thrifty Quiver’s record lasts for more shafts', () => {
  const shafts = (bow) => {
    const seat = recordSeat([bow, quiver(10)]);
    const clocks = {};
    const roll = (k) =>
      rollBossBlow(
        seat.sheet,
        { name: 'stand-in', health: 1e6, maxHealth: 1e6, stats: {}, career: {} },
        { r: BOSS_KINDS.Shaft, t: { k: 'b', b: 'ruhn' }, at: 1000 + k * 3000 },
        clocks,
        () => 0.5,
      );
    let flown = 0;
    while (flown < 50 && !/past the rounds/.test(roll(flown).why ?? '')) flown++;
    return flown;
  };
  assert.equal(shafts(piece(LONG_BOW)), 10);
  assert.equal(shafts(piece(LONG_BOW, [affix('thriftyQuiver', 20)])), 13);
});

test(
  'a swing at a foe may follow in 0.25 s, one at a player in 0.45 s, and the watch counts Flurry',
  { skip },
  async () => {
    const seat = recordSeat([piece(LONGSWORD)]);
    assert.equal(swingFloorOf(seat.sheet), SWING_FLOOR_S);
    assert.ok(Math.abs(swingFloorOf(seat.sheet, true) - 0.45) < 1e-9);
    const { foes } = await room([[1.5, 0, 0]]);
    let landed = 0;
    for (let k = 0; k < 12; k++)
      if (foes.hit(seat, readGsHit({ t: 'hit', i: 0, kind: 'melee', q: k + 1 }), 1000 + k * 250) !== null) landed++;
    assert.equal(landed, 12, 'four swings a second');
    const quick = recordSeat([piece(LONGSWORD)], [affix('flurry', 5), affix('flurry', 5)]);
    const own = (/** @type {any} */ who) => ownSwing(who, who.sheet.items[0], 1000).seconds;
    assert.ok(Math.abs(own(seat) / own(quick) - 1.1) < 1e-9, 'its own swing a tenth quicker');
  },
);
