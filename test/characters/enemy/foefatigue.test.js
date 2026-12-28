// A foe's empty fatigue staggers it (src/characters/enemy/foeFatigue.js, src/ai/tactics.js exhaustionStagger). In
// DFU an enemy's fatigue did nothing, so Hand of Sleep and every fatigue spell landed on foes for no effect. Now a
// drain that leaves a living foe with none staggers it as a broken wind-up does, inside the stagger's own guard; an
// elite or stronger foe then catches a second wind. Every foe pool and the game server drain through the one door.
import '../../modsOff.js';
import { test, beforeEach } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setPref } from '../../../src/systems/uiPrefs.js';
import { Collider } from '../../../src/player/collider.js';
import { EnemyAI } from '../../../src/characters/enemy/enemyMotor.js';
import { EnemyAttack } from '../../../src/characters/enemy/enemyAttack.js';
import { MOBILE_TYPES as M } from '../../../src/characters/mobile/mobileTypes.js';
import { ENEMY_BASICS } from '../../../src/characters/enemy/enemyBasics.js';
import { drainFoeFatigue, drainLeavesEmpty, staggerAtEmptyDrains, restoreFoeFatigue } from '../../../src/characters/enemy/foeFatigue.js';
import { setTacticsClock, resetTactics, noteLocalPlayer, windupStruck, staggeredNow, poiseTrack } from '../../../src/ai/tactics.js';
import { liveBlows, resetBlows, BLOW_CHANCE, BLOW_COOLDOWN_MIN } from '../../../src/ai/foeBlows.js';
import { blowWire } from '../../../src/ai/puppetBlows.js';
import { TELL, catchesSecondWind } from '../../../src/ai/tells.js';

const readSource = (path) => readFileSync(new URL('../../../' + path, import.meta.url), 'utf8');
const FRAME_SECONDS = 1 / 60;
/** A drain larger than any foe's whole fatigue. */
const EMPTYING_DRAIN = 1e6;
/** A bare orc weighs as a medium foe: staggered 1.2 s. */
const ORC_STAGGER_SECONDS = 1.2;
/** A roll that passes the chance to wind up a blow: a foe drawing it winds one up as soon as it may. */
const WINDUP_ROLL = BLOW_CHANCE / 2;
let clockSeconds = 0;
setTacticsClock(() => clockSeconds);
beforeEach(() => {
  resetTactics();
  resetBlows();
  clockSeconds = 0;
  setPref('enhancedAI', true);
});

/** A foe on the real motor and attack component, its entity as a pool's: its kind's row, its fatigue full. */
function makeFoe({ mobileType = M.Orc, at = [0, 0, 8], health = 100, marks = {} } = {}) {
  const collider = new Collider(() => 0);
  const entity = {
    health,
    maxHealth: health,
    mobileType,
    level: 12,
    basics: ENEMY_BASICS[mobileType],
    isClass: mobileType >= 128,
    stats: { strength: 50, endurance: 50 },
    fatigue: 6400,
    ...marks,
  };
  const ai = new EnemyAI(collider, [...at], Math.atan2(-at[0], -at[2]), { vitals: () => entity });
  const attack = new EnemyAttack({ liveSpeed: () => 50, playerLevel: () => 5, reflexes: 2 });
  return { ai, attack, entity, dead: false };
}

/** Runs the foes `seconds` on the brain's clock, the player standing at `player`. */
function runFoes(foes, seconds, player = [0, 0, 0]) {
  for (let frame = 0; frame < Math.round(seconds / FRAME_SECONDS); frame++) {
    clockSeconds += FRAME_SECONDS;
    noteLocalPlayer(player, [0, 0, 1]);
    for (const foe of foes) {
      foe.ai.update(FRAME_SECONDS, player, null, false);
      foe.attack.update(FRAME_SECONDS, foe.ai, player);
    }
  }
}

/** A foe whose brain has thought at least once. */
function thinkingFoe(options) {
  const foe = makeFoe(options);
  runFoes([foe], 0.1);
  assert.ok(foe.ai._tac, 'its brain stands');
  return foe;
}

/** Fixes every random roll at WINDUP_ROLL until the test of context `t` ends, so each run of it is the same run: on
 *  live rolls a foe can wait longer for its next wind-up than a second wind lasts. */
function fixRolls(t) {
  t.mock.method(Math, 'random', () => WINDUP_ROLL);
}

/** Steps until the foe winds up a blow; answers the blow, or null. */
function untilWindup(foe, seconds = 60) {
  for (let frame = 0; frame < Math.round(seconds / FRAME_SECONDS); frame++) {
    runFoes([foe], FRAME_SECONDS);
    if (foe.ai._tac?.state === 'windup') return liveBlows().get(foe.ai) ?? null;
  }
  return null;
}

test('a drain that leaves the foe some fatigue staggers nothing', () => {
  const foe = thinkingFoe();
  assert.equal(drainFoeFatigue(foe, 6000), false);
  assert.equal(foe.entity.fatigue, 400);
  assert.notEqual(foe.ai._tac.state, 'staggered');
  assert.equal(staggeredNow(foe.entity), false);
});

test('a drain that empties a living foe staggers it for its weight\'s length, the motor holds it, and its record says so', () => {
  const foe = thinkingFoe();
  const start = clockSeconds;
  assert.equal(drainFoeFatigue(foe, EMPTYING_DRAIN), true);
  assert.equal(foe.entity.fatigue, 0, 'never below none');
  assert.equal(foe.ai._tac.state, 'staggered');
  assert.equal(foe.ai.staggerUntil, start + ORC_STAGGER_SECONDS);
  assert.equal(foe.entity.staggerUntil, start + ORC_STAGGER_SECONDS);
  assert.equal(staggeredNow(foe.entity), true, 'it takes the stagger\'s quarter more');
  assert.equal(blowWire(foe.ai).ws, 1, 'peers and the server\'s seats see the stagger');
  assert.deepEqual(poiseTrack(foe.ai), { state: 'staggered', fill: 1, word: 'Staggered' }, 'the target bar\'s track, full');
  runFoes([foe], ORC_STAGGER_SECONDS / 2);
  const half = poiseTrack(foe.ai).fill;
  assert.ok(Math.abs(half - 0.5) < 0.02, `half its length gone, half the track left: ${half}`);
  runFoes([foe], ORC_STAGGER_SECONDS / 2 - 0.05);
  assert.equal(foe.ai.staggered, true, 'the motor holds it');
  assert.equal(foe.ai.canAct, false, 'it can do nothing through the stagger');
  runFoes([foe], 0.2);
  assert.equal(foe.ai.staggered, false, 'then it is over');
});

test('each fatigue drain on an empty foe staggers it again, but never inside the 3 s guard', () => {
  const foe = thinkingFoe();
  assert.equal(drainFoeFatigue(foe, EMPTYING_DRAIN), true);
  const guardEnds = foe.ai.staggerUntil + TELL.STAGGER_IMMUNE;
  assert.equal(drainFoeFatigue(foe, 100), false, 'still staggered');
  runFoes([foe], guardEnds - clockSeconds - 0.1);
  assert.equal(drainFoeFatigue(foe, 100), false, 'inside the guard');
  runFoes([foe], 0.2);
  assert.equal(drainFoeFatigue(foe, 100), true, 'past the guard, a round of a fatigue spell staggers it again');
  assert.equal(drainFoeFatigue(foe, 0), false, 'a round the foe wholly resisted drains nothing and staggers nothing');
});

test('an elite or stronger foe catches a second wind: no fatigue stagger for SECOND_WIND after one ends', () => {
  assert.equal(catchesSecondWind({}), false, 'an ordinary foe');
  for (const marks of [{ eliteFoe: true }, { elite: true }, { champion: { trait: 'x' } }, { revenant: { rank: 1 } }, { worldBoss: true }])
    assert.equal(catchesSecondWind(marks), true, JSON.stringify(marks));
  const foe = thinkingFoe({ marks: { eliteFoe: true } });
  assert.equal(drainFoeFatigue(foe, EMPTYING_DRAIN), true);
  const windEnds = foe.ai.staggerUntil + TELL.SECOND_WIND;
  runFoes([foe], foe.ai.staggerUntil + TELL.STAGGER_IMMUNE + 0.1 - clockSeconds);
  assert.equal(drainFoeFatigue(foe, 100), false, 'past the 3 s guard, its second wind holds');
  runFoes([foe], windEnds - clockSeconds - 0.1);
  assert.equal(drainFoeFatigue(foe, 100), false, 'still inside its second wind');
  runFoes([foe], 0.2);
  assert.equal(drainFoeFatigue(foe, 100), true, 'its second wind spent');
});

test('the second wind holds off fatigue staggers only: a blow past its poise still staggers an elite after the 3 s guard', (t) => {
  fixRolls(t);
  const foe = thinkingFoe({ marks: { eliteFoe: true } });
  assert.equal(drainFoeFatigue(foe, EMPTYING_DRAIN), true);
  runFoes([foe], foe.ai.staggerUntil + TELL.STAGGER_IMMUNE + 0.1 - clockSeconds);
  foe.ai._tac.blowReady = 0;
  assert.ok(untilWindup(foe, 30), 'it winds up again');
  assert.ok(clockSeconds < foe.ai._tac.secondWindUntil, 'inside its second wind');
  foe.ai._tac.blow.guard = 'poise'; // the fixed roll makes an elite's blow iron, and iron never breaks
  assert.equal(windupStruck(foe.ai, foe.entity, 600, 999), 'stagger');
});

test('an empty foe winding up: its wind-up breaks, its mark shatters and its blow\'s cooldown begins', (t) => {
  fixRolls(t);
  const foe = thinkingFoe();
  assert.ok(untilWindup(foe), 'it wound one up');
  const start = clockSeconds;
  assert.equal(drainFoeFatigue(foe, EMPTYING_DRAIN), true);
  assert.equal(liveBlows().has(foe.ai), false, 'the mark is gone');
  assert.equal(foe.ai._tac.blow, null);
  assert.ok(foe.ai._tac.blowReady >= start + BLOW_COOLDOWN_MIN, 'the cooldown begun');
  assert.equal(foe.ai._tac.state, 'staggered');
});

test('never: a staff event\'s boss, a dead foe, a puppet, the Enhanced AI switch off - the fatigue still drains', () => {
  const boss = thinkingFoe({ marks: { staffBoss: true } });
  assert.equal(drainFoeFatigue(boss, EMPTYING_DRAIN), false);
  assert.equal(boss.entity.fatigue, 0);
  const dead = thinkingFoe();
  dead.dead = true;
  assert.equal(drainFoeFatigue(dead, EMPTYING_DRAIN), false);
  const unhealthy = thinkingFoe();
  unhealthy.entity.health = 0;
  assert.equal(drainFoeFatigue(unhealthy, EMPTYING_DRAIN), false);
  const puppet = thinkingFoe();
  puppet.ai._tac.puppet = true;
  assert.equal(drainFoeFatigue(puppet, EMPTYING_DRAIN), false, 'its owner says whether it staggers');
  const classic = thinkingFoe();
  setPref('enhancedAI', false);
  assert.equal(drainFoeFatigue(classic, EMPTYING_DRAIN), false);
  assert.equal(classic.entity.fatigue, 0);
  assert.equal(drainFoeFatigue(null, EMPTYING_DRAIN), false);
});

test('a restore gives a foe fatigue up to its most and no further', () => {
  const foe = makeFoe();
  foe.entity.fatigue = 100;
  restoreFoeFatigue(foe, 500);
  assert.equal(foe.entity.fatigue, 600);
  restoreFoeFatigue(foe, EMPTYING_DRAIN);
  assert.equal(foe.entity.fatigue, (50 + 50) * 64, 'its most: (Strength + Endurance) x 64');
  restoreFoeFatigue(foe, -5);
  assert.equal(foe.entity.fatigue, 6400);
});

test('every foe pool and the game server drain and restore a foe\'s fatigue through the one door', () => {
  const sites = [
    ['src/scenes/exteriorFoes.js', 'f'],
    ['src/scenes/dungeonContext.js', 'f'],
    ['src/scenes/exterior.js', 'g'],
    ['src/scenes/world.js', 'g'],
    ['src/scenes/worldModes.js', 'foe'],
  ];
  for (const [path, foeName] of sites) {
    const source = readSource(path);
    assert.ok(source.includes(`drainFatigue: (n) => drainFoeFatigue(${foeName}, n),`), `${path} drains through the door`);
    assert.ok(source.includes(`restoreFatigue: (n) => restoreFoeFatigue(${foeName}, n),`), `${path} restores through it`);
    assert.equal(/\.entity\.fatigue = Math\.max\(0,/.test(source), false, `${path} keeps no drain of its own`);
  }
  // the game server: a foe it steps drains through the door, a led foe's drain is counted for its page
  const server = readSource('game-server/src/spells.js');
  assert.ok(server.includes('drainFatigue: (n) => (f.led ? ledFatigueDrain(f, n) : drainFoeFatigue(f, n)),'), 'the server drains through the door');
  assert.ok(server.includes('restoreFatigue: (n) => restoreFoeFatigue(f, n),'), 'and restores through it');
  assert.ok(readSource('game-server/src/ledFoes.js').includes('if (drainLeavesEmpty(f, amount)) f.emptyDrains = (f.emptyDrains ?? 0) + 1;'), 'a led foe\'s empty drains are counted');
  assert.ok(readSource('game-server/src/foes.js').includes('if (f.led && !f.dead && f.emptyDrains) r.xd = f.emptyDrains;'), 'and ride its record');
  assert.ok(readSource('src/scenes/gsLedHost.js').includes('if (!f.puppet && !f.dead) staggerAtEmptyDrains(f, r.xd, r.i);'), 'which staggers the page\'s own held foe');
});

test('a drain says whether it left a living foe with none, each time: the game server counts these for a held foe', () => {
  const held = { entity: { health: 30, fatigue: 500 }, dead: false };
  assert.equal(drainLeavesEmpty(held, 400), false);
  assert.equal(held.entity.fatigue, 100);
  assert.equal(drainLeavesEmpty(held, EMPTYING_DRAIN), true);
  assert.equal(held.entity.fatigue, 0, 'never below none');
  assert.equal(drainLeavesEmpty(held, 10), true, 'each drain on an empty foe counts again');
  assert.equal(drainLeavesEmpty(held, 0), false, 'no drain, no count');
  held.entity.health = 0;
  assert.equal(drainLeavesEmpty(held, 10), false, 'never a body\'s');
  assert.equal(drainLeavesEmpty(null, 10), false);
});

test('a held foe staggers on its page at each new count of empty drains the server sends: once a count, inside the stagger\'s guards', () => {
  const foe = thinkingFoe();
  assert.equal(staggerAtEmptyDrains(foe, undefined, 7), false, 'a record with no count');
  assert.equal(staggerAtEmptyDrains(foe, 1, 7), true);
  assert.equal(foe.ai._tac.state, 'staggered');
  assert.equal(blowWire(foe.ai).ws, 1, 'the page\'s own stream tells the other players');
  assert.equal(foe.entity.fatigue, 6400, 'its fatigue is the server\'s: the page drains nothing');
  runFoes([foe], ORC_STAGGER_SECONDS + TELL.STAGGER_IMMUNE + 0.1);
  assert.equal(staggerAtEmptyDrains(foe, 1, 7), false, 'the stream repeats a count already seen');
  assert.equal(staggerAtEmptyDrains(foe, 2, 7), true, 'a new count past the guard');
  assert.equal(staggerAtEmptyDrains(foe, 3, 7), false, 'one inside the guard is refused');
  runFoes([foe], ORC_STAGGER_SECONDS + TELL.STAGGER_IMMUNE + 0.1);
  assert.equal(staggerAtEmptyDrains(foe, 3, 7), false, 'and spent: it is not tried again');
  assert.equal(staggerAtEmptyDrains(foe, 1, 9), true, 'a new copy of the foe on the server counts afresh');
  const dead = thinkingFoe();
  dead.dead = true;
  assert.equal(staggerAtEmptyDrains(dead, 1, 7), false);
});
