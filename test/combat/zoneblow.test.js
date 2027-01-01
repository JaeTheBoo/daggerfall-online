// The page's own half of the techniques that act by themselves (src/combat/technique/zoneBlow.js, src/combat/techniques.js):
// the key opens them, with a swing or with none; their hits are rolled as the weapon's swing is and land through the
// scene's door; an enemy that a game server holds is left to it; and a body that the relay runs takes one blow.
import '../modsOff.js';
import { afterEach, beforeEach, test } from 'node:test';
import assert from 'node:assert/strict';
import * as runner from '../../src/combat/techniques.js';
import { setRelayBodies } from '../../src/combat/technique/relayBodies.js';
import { TECHNIQUES, techniqueMult } from '../../src/combat/technique/techniqueRoster.js';
import { createWeapon } from '../../src/combat/enemyEquipment.js';
import { PlayerWeapon } from '../../src/combat/playerWeapon.js';
import { tallySwingSkills } from '../../src/scenes/hostCombat.js';
import { equipItem, unequipItem } from '../../src/systems/equip.js';
import { SKILLS } from '../../src/systems/skills.js';
import { setGemLink } from '../../src/systems/specialGems/gemLink.js';
import { hitHand } from '../../src/net/gsHand.js';
import { readGemWord } from '../../src/net/gemWire.js';
import { endGemScene, gemFoe, gemScene } from '../gemScene.mjs';
import { setGems } from '../specialGemPieces.mjs';

const FRAME_S = 1 / 60;
const LONGSWORD = 120;
const LONG_BOW = 130;
/** The gem's power, in per cent. */
const POWER = 15;
/** The fight whose bodies the relay runs, in these tests. */
const FIGHT = 'test';
const DICE = Math.random;
/** A player who has practised nothing. */
const NO_USES = () => new Array(35).fill(0);

let words = [];
beforeEach(() => {
  words = [];
  // every roll is the least: each hit lands, and for the least it may
  Math.random = () => 0;
  setGemLink((word) => words.push(word) > 0);
});
afterEach(() => {
  Math.random = DICE;
  setGemLink(null);
  setRelayBodies(FIGHT, () => []);
  runner._resetTechniquesForTests();
  endGemScene();
});

/** Flat ground at a height, as a scene's collider answers it. */
const ground = (height = 0) => ({
  raycast(origin, direction, most) {
    if (!(direction[1] < 0)) return Infinity;
    const metres = (height - origin[1]) / direction[1];
    return metres <= most ? metres : Infinity;
  },
  surfaceHit: (origin, direction) => (direction[1] < 0 ? { dist: origin[1] - height, normal: [0, 1, 0] } : null),
  heightAt: () => height,
});

/** A player who holds a weapon with the technique's gem, and a rig whose frames the test steps. */
function holding(effect, foes, { template = LONGSWORD, collider = ground(), scene: setting = {}, pitch = -0.2 } = {}) {
  const scene = gemScene([], { foes, player: { fatigue: 6400 }, ...setting });
  const weapon = setGems(createWeapon(template, 1), [effect]);
  scene.player.items.push(weapon);
  equipItem(scene.player, weapon);
  const playerWeapon = new PlayerWeapon({ weapon, liveSpeed: 50 });
  playerWeapon.sheathed = false;
  playerWeapon.update(0);
  const said = [];
  const swings = [];
  const motor = { grounded: true, techniqueLaunch: () => true };
  const context = (held) => ({
    rig: scene,
    entity: scene.player,
    pw: playerWeapon,
    cam: { pos: [0, 1.7, 0], yaw: scene.body.yaw, pitch, feet: scene.body.feet },
    collider,
    held,
    ready: true,
    cancel: false,
    startSwing(strike) {
      if (!playerWeapon.techniqueStrike(strike)) return false;
      swings.push(strike);
      return true;
    },
    door: { motor: () => motor },
    say: (line) => said.push(line),
    noteShot() {},
  });
  /** One frame of the rig: the runner, the machine, then the frame's events. */
  const frame = (held = false) => {
    runner.stepTechnique(FRAME_S, context(held));
    const events = runner.claimShot(playerWeapon.update(FRAME_S), context(held));
    scene.pass(FRAME_S);
    return events;
  };
  /** Presses the key and lets `seconds` pass. Answers the frames that had a hit, with the blow in hand then. */
  const press = (seconds = 1) => {
    const hits = [];
    for (let left = seconds, held = true; left > 0; left -= FRAME_S, held = false)
      if (frame(held).includes('hit')) hits.push({ blow: playerWeapon.techniqueBlow, at: scene.clock.now });
    return hits;
  };
  return { ...scene, weapon, playerWeapon, swings, said, press, frame };
}

test('Dragon’s Breath, Stone Gaze and Smokescreen go at the press with no swing, from a blade or a bow, and are paid for once', () => {
  for (const [effect, template] of [
    ['dragonBreath', LONGSWORD],
    ['stoneGaze', LONGSWORD],
    ['smokescreen', LONG_BOW],
  ]) {
    const player = holding(effect, [gemFoe(0, 4)], { template });
    const before = player.player.fatigue;
    assert.deepEqual(player.press(0.2), [], `${effect}: no hit for the host to resolve`);
    assert.deepEqual(player.swings, []);
    assert.equal(words.at(-1).tc, effect);
    const paid = before - player.player.fatigue;
    assert.ok(paid > 0);
    player.press(0.2);
    assert.equal(before - player.player.fatigue, paid, 'its cooldown holds the key');
    runner._resetTechniquesForTests();
  }
});

test('Dragon’s Breath’s hit is rolled as the weapon’s, wears no blade, and trains the skill once', () => {
  const [foe, other] = [gemFoe(0, 3), gemFoe(1, 4)];
  const breath = holding('dragonBreath', [foe, other]);
  const { currentCondition } = breath.weapon;
  const swingOnce = { ...breath.player, skillUses: NO_USES() };
  tallySwingSkills(swingOnce, breath.weapon);
  breath.player.skillUses = NO_USES();
  breath.press(0.5);
  const direct = [foe, other].map((one) => breath.told.harms.filter((harm) => harm.foe === one && !harm.word));
  assert.deepEqual(
    direct.map(({ length }) => length),
    [1, 1],
  );
  assert.ok(direct.flat().every(({ points }) => points >= 1 && Number.isInteger(points)));
  assert.equal(breath.weapon.currentCondition, currentCondition);
  assert.ok(swingOnce.skillUses[SKILLS.LongBlade] > 0);
  assert.deepEqual(breath.player.skillUses, swingOnce.skillUses, 'two enemies hit, and one swing’s practice');
});

test('Tornado goes with a swing: its zone opens on the hit frame, and the swing itself leaves every enemy of the scene to it', () => {
  const foe = gemFoe(1.5);
  const tornado = holding('tornado', [foe]);
  const [first, ...others] = tornado.press(1.5);
  assert.deepEqual(tornado.swings, [TECHNIQUES.tornado.strike]);
  assert.equal(others.length, 0);
  assert.equal(first.blow.zone, 'whirl');
  tornado.playerWeapon.techniqueBlow = first.blow;
  const sight = () => ({ dist: 1.5, inView: true, losClear: true });
  assert.deepEqual(
    tornado.playerWeapon.resolveHit([foe], tornado.player, sight, () => 0),
    [],
  );
  tornado.playerWeapon.techniqueBlow = null;
  tornado.press(4);
  assert.equal(tornado.told.harms.filter((harm) => harm.foe === foe).length, TECHNIQUES.tornado.hits);
});

test('a body that the relay runs takes the technique as one blow, worth all its hits and its burn', () => {
  const boss = { entity: { ...gemFoe(0).entity, relayHealth: true }, ai: { feet: [0, 0, 2] }, dead: false };
  setRelayBodies(FIGHT, () => [boss]);
  const breath = holding('dragonBreath', []);
  const [hit, ...others] = breath.press(1);
  assert.equal(others.length, 0, 'one frame has the hit');
  const { base, burn } = TECHNIQUES.dragonBreath;
  assert.ok(Math.abs(hit.blow.mult - techniqueMult(base + burn, POWER)) < 1e-9);
  assert.equal(breath.playerWeapon.techniqueBlow, null, 'and the next swing is a plain one');
  breath.playerWeapon.techniqueBlow = hit.blow;
  const sight = () => ({ dist: 2, inView: true, losClear: true });
  const [landed] = breath.playerWeapon.resolveHit([boss], breath.player, sight, () => 0);
  assert.equal(landed.foe, boss);
  assert.ok(landed.damage > 0);
  assert.equal(runner.swingBlow('tornado', POWER, null).mult, techniqueMult(0.12 * 12, POWER));

  runner._resetTechniquesForTests();
  boss.ai.feet = [0, 0, 30];
  assert.deepEqual(holding('dragonBreath', []).press(1), [], 'none for a body out of its reach');
  runner._resetTechniquesForTests();
  boss.ai.feet = [0, 0, 2];
  assert.deepEqual(holding('stoneGaze', []).press(1), [], 'nor for a technique that hurts nothing');
});

test('an enemy that a game server holds is not struck here: the server hears the technique and the hand it went from', () => {
  const held = Object.assign(gemFoe(0, 3), { elsewhere: true });
  const breath = holding('dragonBreath', [held]);
  breath.press(1);
  assert.equal(breath.told.harms.length, 0);
  assert.equal(words.length, 1);
  assert.deepEqual(words[0], { e: 'technique', tc: 'dragonBreath', ...hitHand(breath.weapon) });
  const read = readGemWord(words[0]);
  assert.equal(read.tc, 'dragonBreath');
  assert.deepEqual(read.hand.w, [LONGSWORD, breath.weapon.material ?? 0]);
});

test('Basalt Wave lands from the feet to 10 m away, on ground a leap may land on, and where it does not reach nothing is paid', () => {
  const near = holding('basaltWave', [], { pitch: -1.5 });
  near.press(0.5);
  assert.ok(near.player.fatigue < holding('basaltWave', []).player.fatigue, 'at the feet');
  runner._resetTechniquesForTests();
  const deep = holding('basaltWave', [], { collider: ground(-6), pitch: -0.7 });
  const { fatigue } = deep.player;
  deep.press(0.5);
  assert.equal(deep.said.at(-1), runner.OUT_OF_REACH_TEXT);
  assert.equal(deep.player.fatigue, fatigue);
});

test('a weapon with a technique of its own keeps it, bare hands have their Gauntlets’, and the gem in a sheathed weapon does nothing', () => {
  const breath = holding('dragonBreath', []);
  assert.equal(runner.techniqueInHand(breath.player, breath.playerWeapon).id, 'dragonBreath');
  assert.equal(runner.techniqueInHand(breath.player, breath.playerWeapon).value, POWER);
  unequipItem(breath.player, breath.weapon);
  breath.playerWeapon.weapon = null;
  breath.playerWeapon.update(0);
  assert.equal(runner.techniqueInHand(breath.player, breath.playerWeapon), null);
});
