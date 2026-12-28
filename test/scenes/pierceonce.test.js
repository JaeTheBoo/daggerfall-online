// A Piercing Shot strikes each body once and flies on (combat/technique/struckBodies.js), on the bodies the relay runs
// too: a boss, a crystal or a tuning-fork, and one of a boss's host. Their records are made anew each time the dungeon is
// asked, so these run the dungeon's own lane (test/dungeonShaftLane.mjs) over the real stand-ins.
import '../modsOff.js';
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { dungeonShaftLane } from '../dungeonShaftLane.mjs';
import { ArrowFlight, techniquePierces, shaftBodies } from '../../src/combat/arrowFlight.js';
import { dungeonMissileBodies } from '../../src/systems/spellcast.js';
import { TECHNIQUES } from '../../src/combat/technique/techniqueRoster.js';
import { bossStandIn, crystalStandIn, hostStandIn } from '../../src/world/gate/gateBoss.js';
import { KW_BODY, KW_FORK } from '../../src/net/ketch/ketchWarden.js';
import { KT_KINDS } from '../../src/net/ketch/ketchConstructs.js';
import { KT_WARDEN_LOOK } from '../../src/scenes/ketch/ketchFight.js';

const PIERCE = TECHNIQUES.pierce;
const FRAME_RATES = [30, 60, 144];
const LOOK = { mobile: KT_WARDEN_LOOK.mobile };
const CONSTRUCT = Object.values(KT_KINDS)[0];
/** A Piercing Shot as the technique runner looses it (combat/techniques.js), of the roster's own number and pace. */
const piercingShot = (framesPerSecond) => ({ technique: { id: 'pierce', mult: 1, pierce: PIERCE.through }, speedScale: PIERCE.speed, framesPerSecond });

/** The outer host's doors: each asked again answers a new record over the one kept stand-in, as the live ones do. */
function bossDoor(name, z, { warded = false } = {}) {
  const entity = bossStandIn(LOOK, name);
  return () => ({ feet: [0, 0, z], yaw: 0, height: KW_BODY.h, radius: KW_BODY.r, warded, entity, mobile: LOOK.mobile });
}
function crystalsDoor(names, places) {
  const entities = names.map((name, number) => Object.assign(crystalStandIn(LOOK, number), { name }));
  return () => entities.map((entity, c) => ({ c, feet: [0, 0, places[c]], height: KW_FORK.h, radius: KW_FORK.r, entity }));
}
function hostDoor(names, places) {
  const entities = names.map((name, number) => hostStandIn({ ...LOOK, name }, number));
  return () => entities.map((entity, i) => ({ i, m: 100, feet: [0, 0, places[i]], height: CONSTRUCT.h, radius: CONSTRUCT.r, entity, mobile: LOOK.mobile }));
}
const foeAt = (name, z) => ({ dead: false, entity: { name }, ai: { feet: [0, 0, z], height: 1.8 } });

for (const framesPerSecond of FRAME_RATES) {
  test(`a Piercing Shot strikes a boss, a crystal and one of a boss's host once each, at ${framesPerSecond} frames a second`, () => {
    for (const [name, doors] of [
      ['the boss', { boss: bossDoor('the boss', 10) }],
      ['the crystal', { crystals: crystalsDoor(['the crystal'], [10]) }],
      ['the construct', { host: hostDoor(['the construct'], [10]) }],
    ]) {
      const lane = dungeonShaftLane(doors);
      assert.equal(lane.loose(piercingShot(framesPerSecond)), true, `${name}: the shaft flies on`);
      assert.deepEqual(lane.strikes, [name]);
    }
  });

  test(`a Piercing Shot flies on through every kind of body to the next, at ${framesPerSecond} frames a second`, () => {
    const lane = dungeonShaftLane({
      boss: bossDoor('the boss', 8),
      crystals: crystalsDoor(['the first fork', 'the second fork'], [14, 18]),
      host: hostDoor(['the construct'], [22]),
      foes: [foeAt('the rat', 26), foeAt('the bat', 30)],
    });
    assert.equal(lane.loose(piercingShot(framesPerSecond)), false, 'its number struck, it stops');
    assert.deepEqual(lane.strikes, ['the boss', 'the first fork', 'the second fork', 'the construct', 'the rat'], 'the sixth body is not met');
  });
}

test('two of a boss\'s host in one place are each struck, as each has its own stand-in', () => {
  const lane = dungeonShaftLane({ host: hostDoor(['the first', 'the second'], [10, 10]) });
  lane.loose(piercingShot(60));
  assert.deepEqual(lane.strikes, ['the first', 'the second']);
});

test('a ward stops a Piercing Shot, and it strikes nothing behind', () => {
  const lane = dungeonShaftLane({ boss: bossDoor('the boss', 10, { warded: true }), host: hostDoor(['the construct'], [16]) });
  assert.equal(lane.loose(piercingShot(60)), false);
  assert.deepEqual([lane.turned, lane.strikes], [['the boss'], []]);
});

test('a second Piercing Shot strikes the same boss again', () => {
  const lane = dungeonShaftLane({ boss: bossDoor('the boss', 10) });
  lane.loose(piercingShot(60));
  lane.loose(piercingShot(60));
  assert.deepEqual(lane.strikes, ['the boss', 'the boss']);
});

test('a Volley\'s shafts and a plain shaft each stop on the boss they strike, so all six of a Volley land', () => {
  const lane = dungeonShaftLane({ boss: bossDoor('the boss', 10), host: hostDoor(['the construct'], [16]) });
  for (let place = 0; place < TECHNIQUES.volley.arrows; place++) {
    assert.equal(lane.loose({ technique: { id: 'volley', mult: 1, pierce: 1, place } }), false);
  }
  assert.equal(lane.loose(), false, 'the plain shaft');
  assert.deepEqual(lane.strikes, new Array(TECHNIQUES.volley.arrows + 1).fill('the boss'));
});

test('a body the relay runs that a shaft has struck holds no cover open for it, though its record is new', () => {
  const door = bossDoor('the boss', 10);
  const record = () => ({ boss: true, dead: false, entity: door().entity, ai: { feet: [0, 0, 10], height: KW_BODY.h, radius: KW_BODY.r } });
  const shaft = { fromPlayer: true, arrow: true, technique: { pierce: PIERCE.through } };
  const ahead = () => dungeonMissileBodies(shaft, [], [0, 0, 0], undefined, [record()]).length;
  assert.equal(ahead(), 1);
  techniquePierces(shaft, record());
  assert.equal(ahead(), 0);
});

test('a foe of the street or a building is told by its own record: struck once, and out of the bodies ahead', () => {
  const flight = new ArrowFlight({ getGpuMesh: () => null, collider: { raycast: () => Infinity, heightAt: () => -100 } });
  const foes = [foeAt('the thief', 6), foeAt('the guard', 10)];
  const targets = () => foes.map((foe) => ({ feet: foe.ai.feet, ref: foe }));
  const strikes = [];
  flight.fire([0, 1, 0], [0, 0, 1], { fromPlayer: true, muzzle: { world: [0, 1, 0] }, technique: { pierce: PIERCE.through } });
  const [shaft] = flight.arrows;
  for (let frame = 0; frame < 60; frame++) flight.update(1 / 60, { foeTargets: targets(), onPlayerArrowHitFoe: (_shaft, foe) => strikes.push(foe.entity.name) });
  assert.deepEqual(strikes, ['the thief', 'the guard']);
  assert.deepEqual(shaftBodies(shaft, targets(), null, 1.8, false, true), []);
});
