// The six techniques that only a gem gives act by themselves for a time (src/systems/specialGems/zones.js): whom each
// meets, when, with what share of a hit, what it leaves on them, and when it ends. The hits are the opener's to roll, so
// a stand-in rolls them here.
import '../../modsOff.js';
import { afterEach, test } from 'node:test';
import assert from 'node:assert/strict';
import { TECHNIQUES, techniqueMult } from '../../../src/combat/technique/techniqueRoster.js';
import { payWounds } from '../../../src/systems/loot/damageWounds.js';
import { STONE_AGAIN_S, foeHeldBy, foeLure } from '../../../src/systems/specialGems/foeHolds.js';
import { gemStateOf } from '../../../src/systems/specialGems/gemState.js';
import { openZone, strikesFromSmoke } from '../../../src/systems/specialGems/zones.js';
import { endGemScene, gemFoe, gemScene } from '../../gemScene.mjs';

afterEach(endGemScene);

/** The power of a gem's technique, in per cent. */
const POWER = 15;
/** What each hit of the stand-in rolls before its share. */
const ROLL = 100;
/** How much time passes at once, in seconds. */
const STEP_S = 0.05;

/** A scene where the player opens a technique, and what its hits did. `misses` makes every hit miss. */
function opened(id, foes, { misses = false, setting = {} } = {}) {
  const scene = gemScene([], { foes, ...setting });
  const hits = [];
  const passed = [];
  const open = (which = id) =>
    openZone(scene.player, which, POWER, {
      strike(foe, hit) {
        const dealt = misses ? 0 : ROLL * hit.times;
        hits.push({ foe, at: scene.clock.now, dealt, ...hit });
        return dealt;
      },
      pass: (foe) => void passed.push(foe),
    });
  open();
  /** Lets time pass for the technique, and for what it left burning. */
  const pass = (seconds) => {
    for (let left = seconds; left > 1e-9; left -= STEP_S) {
      scene.pass(Math.min(left, STEP_S));
      payWounds();
    }
  };
  return { ...scene, pass, hits, passed, open, on: (foe) => hits.filter((hit) => hit.foe === foe) };
}

/** Whether two numbers are the same but for the last digits. */
const isNear = (actual, expected) => Math.abs(actual - expected) < 1e-6;

test('Tornado strikes every enemy around its player 12 times in 3 s, goes along with the player, and only its first hit on each sets anything off', () => {
  const near = gemFoe(2);
  const far = gemFoe(9);
  const scene = opened('tornado', [near, far]);
  assert.equal(scene.on(near).length, 1, 'the first as it opens');
  scene.pass(1);
  assert.equal(scene.on(near).length, 5);
  assert.equal(scene.on(far).length, 0);
  scene.body.feet = [7, 0, 0];
  scene.pass(3);
  const { hits, base, radius } = TECHNIQUES.tornado;
  assert.ok(scene.on(far).length === hits - 5 && 9 - 7 <= radius, 'carried to the other');
  assert.deepEqual(
    [near, far].map((foe) =>
      scene
        .on(foe)
        .map(({ quiet }) => quiet)
        .indexOf(false),
    ),
    [0, 0],
  );
  assert.equal(scene.hits.filter(({ quiet }) => !quiet).length, 2);
  assert.ok(scene.hits.every(({ times }) => isNear(times, techniqueMult(base, POWER))));
  assert.ok(scene.hits.every(({ bladeless, element }) => bladeless === true && element === null));
  assert.equal(gemStateOf(scene.player).zones.length, 0, 'over');
});

test('Dragon’s Breath burns each enemy in a cone that follows the look, once, and its fire burns on', () => {
  const [ahead, beside, behind, tooFar] = [gemFoe(0, 5), gemFoe(5, 0), gemFoe(0, -4), gemFoe(0, 12)];
  const scene = opened('dragonBreath', [ahead, beside, behind, tooFar]);
  assert.deepEqual(
    scene.hits.map(({ foe }) => foe),
    [ahead],
  );
  scene.body.yaw = Math.PI / 2;
  scene.pass(1);
  assert.deepEqual(
    scene.hits.map(({ foe }) => foe),
    [ahead, beside],
    'the look turned to the second',
  );
  assert.equal(scene.hits[0].element, 'fire');
  scene.pass(1);
  scene.body.yaw = Math.PI;
  scene.pass(6);
  assert.equal(scene.on(behind).length, 0, 'it was over before the look came round');
  const { base, burn } = TECHNIQUES.dragonBreath;
  assert.ok(isNear(scene.hits[0].times, techniqueMult(base, POWER)));
  assert.ok(isNear(scene.harmTo(ahead), ROLL * techniqueMult(burn, POWER)), 'the gem’s power counts for the burn too');
});

test('a burn starts again with what the last had left, and a hit that misses leaves none', () => {
  const foe = gemFoe(0, 5);
  const scene = opened('dragonBreath', [foe]);
  scene.pass(2);
  scene.open();
  scene.pass(10);
  assert.ok(
    isNear(scene.harmTo(foe), 2 * ROLL * techniqueMult(TECHNIQUES.dragonBreath.burn, POWER)),
    'nothing is lost',
  );
  const missed = opened('dragonBreath', [gemFoe(0, 5)], { misses: true });
  missed.pass(6);
  assert.equal(missed.told.harms.length, 0);
});

test('Fire Tornado spreads from where it began and burns each enemy as the fire comes to them', () => {
  const [near, far, past] = [gemFoe(1), gemFoe(6), gemFoe(12)];
  const scene = opened('fireTornado', [near, far, past]);
  scene.body.feet = [40, 0, 0];
  scene.pass(4);
  const [first, second, ...others] = scene.hits;
  assert.deepEqual([first.foe, second.foe, others.length], [near, far, 0]);
  const { seconds, radius, base, burn } = TECHNIQUES.fireTornado;
  assert.ok(second.at - first.at > (seconds * 4) / radius, 'the far one later');
  scene.pass(4);
  assert.ok(isNear(first.times, techniqueMult(base, POWER)));
  assert.ok(isNear(scene.harmTo(near), ROLL * techniqueMult(burn, POWER)));
});

test('Basalt Wave’s pillars rise in three bands from the inside out, each weaker than the last, and strike an enemy once', () => {
  const foes = [gemFoe(1), gemFoe(5), gemFoe(8), gemFoe(14)];
  const scene = opened('basaltWave', foes);
  scene.pass(2);
  const { bands, every, base } = TECHNIQUES.basaltWave;
  assert.deepEqual(
    scene.hits.map(({ foe }) => foe),
    foes.slice(0, 3),
  );
  scene.hits.forEach(({ times, at, quiet }, band) => {
    assert.ok(isNear(times, techniqueMult(base * bands[band].share, POWER)));
    assert.ok(Math.abs(at - scene.hits[0].at - band * every) < 0.06, `band ${band} in its time`);
    assert.equal(quiet, false);
  });
  assert.ok(scene.hits[0].times > scene.hits[1].times && scene.hits[1].times > scene.hits[2].times);
});

test('Stone Gaze turns the enemies ahead to stone, the strong for half as long, a boss not at all, and none again at once', () => {
  const [plain, strong, champion, boss, behind] = [
    gemFoe(0, 4),
    gemFoe(1, 5, { eliteFoe: true }),
    gemFoe(-1, 5, { champion: 0 }),
    gemFoe(0, 6, { bossTraits: ['warded'] }),
    gemFoe(0, -4),
  ];
  const scene = opened('stoneGaze', [plain, strong, champion, boss, behind]);
  const isStone = () => [plain, strong, champion, boss, behind].map(({ entity }) => foeHeldBy(entity, 'stone'));
  assert.deepEqual(isStone(), [true, true, true, false, false]);
  const { stone, strongStone } = TECHNIQUES.stoneGaze;
  scene.pass(strongStone + 0.1);
  assert.deepEqual(isStone(), [true, false, false, false, false]);
  scene.pass(stone);
  scene.open();
  assert.equal(foeHeldBy(plain.entity, 'stone'), false, 'not again so soon');
  scene.pass(STONE_AGAIN_S);
  scene.open();
  assert.equal(foeHeldBy(plain.entity, 'stone'), true);
  assert.equal(scene.hits.length, 0, 'and it hurts none');
});

test('Smokescreen hides its player while they stand in it: enemies go where it was made, a boss for a moment only, and every hit from inside is one from behind', () => {
  const [hunter, boss, far] = [gemFoe(10), gemFoe(6, 0, { bossTraits: ['warded'] }), gemFoe(80)];
  const scene = opened('smokescreen', [hunter, boss, far]);
  assert.equal(strikesFromSmoke(scene.player), true);
  assert.deepEqual(foeLure(hunter.entity), [0, 0, 0]);
  assert.ok(foeHeldBy(boss.entity, 'fooled'));
  assert.equal(foeHeldBy(far.entity, 'fooled'), false);
  scene.body.feet = [3, 0, 0];
  scene.pass(3);
  assert.equal(strikesFromSmoke(scene.player), true);
  assert.deepEqual(foeLure(hunter.entity), [0, 0, 0], 'still where it was made');
  assert.equal(foeHeldBy(boss.entity, 'fooled'), false, 'a boss sees through it');
  scene.body.feet = [7, 0, 0];
  scene.pass(0.5);
  assert.deepEqual([strikesFromSmoke(scene.player), foeHeldBy(hunter.entity, 'fooled')], [false, false], 'outside it');
  scene.body.feet = [0, 0, 0];
  scene.pass(0.5);
  assert.equal(strikesFromSmoke(scene.player), true, 'and in again');
  scene.pass(2);
  assert.equal(strikesFromSmoke(scene.player), false, 'the smoke is gone');
});

test('an enemy that hunts another is not drawn to the smoke', () => {
  const foe = gemFoe(5);
  const scene = opened('smokescreen', [foe]);
  scene.pass(0.5);
  scene.door.gems.hunts = () => false;
  scene.pass(0.5);
  assert.equal(foeHeldBy(foe.entity, 'fooled'), false);
});

test('an enemy that the other end runs is passed on once and never struck, burned or turned to stone here', () => {
  const [mine, theirs] = [gemFoe(1, 1), Object.assign(gemFoe(-1, 1), { elsewhere: true })];
  const scene = opened('tornado', [mine, theirs]);
  scene.open('stoneGaze');
  scene.pass(4);
  assert.deepEqual([scene.on(theirs).length, scene.passed.length, scene.passed[0]], [0, 1, theirs]);
  assert.equal(foeHeldBy(theirs.entity, 'stone'), false);
  assert.ok(scene.on(mine).length > 1);
});

test('a technique ends with its player’s life', () => {
  const foe = gemFoe(1);
  const scene = opened('tornado', [foe]);
  scene.pass(0.5);
  const { length } = scene.hits;
  scene.player.health = 0;
  scene.pass(2);
  assert.equal(scene.hits.length, length);
  assert.equal(gemStateOf(scene.player).zones.length, 0);
});
