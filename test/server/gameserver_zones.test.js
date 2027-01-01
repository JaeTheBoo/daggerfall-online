// A seat's technique that acts by itself, in the game server's room (game-server/src/seatZones.js): the page's word that
// it went is held to the record, the seat's own clock and its count, each hit is rolled as the seat's swing is, and the
// seat's page is told what each hit did.
import '../modsOff.js';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { GEM_STEP_MS, stepSeatGems } from '../../game-server/src/seatGems.js';
import { zoneAsked } from '../../game-server/src/seatZones.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { TECHNIQUES } from '../../src/combat/technique/techniqueRoster.js';
import { readGemWord } from '../../src/net/gemWire.js';
import { hitHand } from '../../src/net/gsHand.js';
import { readGsBlow } from '../../src/net/gsWire.js';
import { SWING_FATIGUE_COST } from '../../src/scenes/hostCombat.js';
import { techniqueFatigue } from '../../src/combat/techniques.js';
import { equipItem } from '../../src/systems/equip.js';
import { foeHeldBy } from '../../src/systems/specialGems/foeHolds.js';
import { gemStateOf } from '../../src/systems/specialGems/gemState.js';
import { setGems } from '../specialGemPieces.mjs';
import { endGemRoom, gemRoom, roomFoe } from './gemRoom.mjs';

afterEach(endGemRoom);

/**
 * A room whose seat holds a weapon with the technique's gem.
 * @param {string} effect @param {any[]} foes @param {{ template?: number, rolls?: () => number, others?: string[] }} [setting]
 */
function holding(effect, foes, { template = WEAPONS.Longsword, rolls = () => 0, others = [] } = {}) {
  const scene = gemRoom([], { foes, rolls });
  const { room, seat } = scene;
  const weapon = setGems(createWeapon(template, 1), [effect, ...others]);
  seat.sheet.items.push(weapon);
  equipItem(seat.sheet, weapon);
  const clocks = { ready: new Map() };
  room.shots = { _seat: () => clocks };
  const landed = [];
  room._land = (foe, _seat, points, nowMs, how, source) => {
    landed.push({ foe, points, at: nowMs, how, source });
    foe.entity.health -= points;
    return points;
  };
  room.blowOnFelledFoe = room._land;
  const spent = [];
  const { spent: count } = room.vitals;
  room.vitals.spent = (of, pool, points, nowMs) => (
    spent.push([pool, points]),
    count.call(room.vitals, of, pool, points, nowMs)
  );
  return {
    ...scene,
    weapon,
    landed,
    spent,
    /** The page's word that the technique went from the weapon in its hand. */
    say: (tc = effect, more = {}) =>
      zoneAsked(room, seat, readGemWord({ e: 'technique', tc, ...hitHand(weapon), ...more }), scene.clock.ms),
    /** Steps the room for `seconds`. */
    pass(seconds) {
      for (const until = scene.clock.ms + seconds * 1000; scene.clock.ms < until;) {
        scene.clock.ms += GEM_STEP_MS;
        stepSeatGems(room, scene.clock.ms);
      }
    },
    /** The verdicts that the seat's page was told, as it reads them. */
    verdicts: () => seat.sent.filter(({ t }) => t === 'blow').map(readGsBlow),
  };
}

test('Tornado strikes the room’s enemies on the server’s clock, and the page is told of each hit, the first one marked', () => {
  const [near, far] = [roomFoe(1, 2), roomFoe(2, 20)];
  const scene = holding('tornado', [near, far]);
  scene.say();
  assert.equal(scene.landed.length, 1, 'the first as the word is heard');
  assert.equal(gemStateOf(scene.seat.sheet).zones.length, 1);
  scene.pass(4);
  const { hits } = TECHNIQUES.tornado;
  assert.equal(scene.landed.length, hits);
  assert.ok(scene.landed.every(({ foe, points }) => foe === near && points >= 1));
  const verdicts = scene.verdicts();
  assert.deepEqual(
    verdicts.map(({ i, zh }) => [i, zh]),
    Array.from({ length: hits }, (_, at) => [1, at ? 2 : 1]),
  );
  assert.deepEqual(
    verdicts.map(({ d }) => d),
    scene.landed.map(({ points }) => points),
  );
  const [first, second] = scene.landed;
  assert.deepEqual([first.how.quiet, second.how.quiet, first.how.weapon], [false, true, scene.weapon]);
  assert.equal(first.source.power, 'Tornado');
  assert.equal(gemStateOf(scene.seat.sheet).zones.length, 0);
});

test('one press costs its fatigue once, a swing’s with it where it goes with a swing, and none comes again before its cooldown', () => {
  const foe = roomFoe(1, 0, { ai: { feet: [0, 0, 3], yaw: 0, isHostile: true } });
  const tornado = holding('tornado', [foe]);
  tornado.say();
  tornado.say();
  tornado.pass(4);
  assert.equal(tornado.landed.length, TECHNIQUES.tornado.hits, 'the second word came too soon');
  const cost = techniqueFatigue(TECHNIQUES.tornado) + SWING_FATIGUE_COST;
  assert.deepEqual(
    tornado.spent.filter(([pool]) => pool === 'f'),
    [['f', cost]],
  );
  tornado.pass(TECHNIQUES.tornado.cooldown);
  tornado.say();
  assert.equal(tornado.landed.length, TECHNIQUES.tornado.hits + 1);

  const breath = holding('dragonBreath', [foe]);
  breath.say();
  assert.deepEqual(
    breath.spent.filter(([pool]) => pool === 'f'),
    [['f', techniqueFatigue(TECHNIQUES.dragonBreath)]],
  );
  assert.equal(breath.landed[0].how.element, 'fire');
});

test('a technique that the record’s piece does not carry does nothing, nor one of a seat that is out or cannot move', () => {
  const foe = roomFoe(1, 2);
  const scene = holding('tornado', [foe]);
  scene.say('fireTornado');
  scene.say('cleave');
  scene.say('nonesuch');
  zoneAsked(scene.room, scene.seat, readGemWord({ e: 'technique', tc: 'tornado', bh: 1 }), scene.clock.ms);
  scene.magic.paralysedMs = 1000;
  scene.say();
  scene.magic.paralysedMs = 0;
  const { out } = scene.room.vitals;
  scene.room.vitals.out = () => true;
  scene.say();
  scene.room.vitals.out = out;
  assert.equal(scene.landed.length, 0);
  assert.equal(scene.spent.length, 0);
  scene.seat.sheet = null;
  assert.doesNotThrow(() => scene.say());
});

test('Dragon’s Breath goes from a bow in the record’s pack, and Stone Gaze holds the room’s enemies and hurts none', () => {
  const ahead = () => roomFoe(1, 0, { ai: { feet: [0, 0, 4], yaw: 0, isHostile: true } });
  const bow = holding('dragonBreath', [ahead()], { template: WEAPONS.Long_Bow });
  bow.say();
  assert.equal(bow.landed.length, 1);
  assert.equal(bow.landed[0].how.weapon, bow.weapon);
  const foe = ahead();
  const gaze = holding('stoneGaze', [foe]);
  gaze.say();
  assert.equal(foeHeldBy(foe.entity, 'stone'), true);
  assert.equal(gaze.landed.length, 0);
});

test('a hit that misses is told as a miss, and an enemy of an encounter by its own number', () => {
  const foe = roomFoe(7, 2, { enc: true });
  const scene = holding('tornado', [foe], { rolls: () => 0.9999 });
  scene.say();
  const [verdict] = scene.verdicts();
  assert.deepEqual([verdict.i, verdict.d, verdict.xs, verdict.zh], [7, 0, true, 1]);
});

test('a technique’s first hit on an enemy sets off a gem of the weapon, and the later ones do not', () => {
  const foe = roomFoe(1, 1);
  const beside = roomFoe(2, 2);
  const scene = holding('tornado', [foe, beside], { others: ['frostbite'] });
  const chills = () => scene.shows().filter(({ e }) => e === 'frostbite').length;
  scene.say();
  scene.pass(0.1);
  assert.equal(chills(), 2, 'one for the first hit on each');
  scene.pass(2);
  assert.equal(chills(), 2);
});
