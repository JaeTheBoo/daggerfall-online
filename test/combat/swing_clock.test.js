// The player's melee clock (src/combat/swingClock.js): a swing takes the time its Speed and weapon give it, not that
// time rounded up to whole frames, so a held button swings as often at any frame rate and a speed bonus pays what it says.
import { test } from 'node:test';
import assert from 'node:assert/strict';

import { swingSchedule } from '../../src/combat/swingClock.js';
import { heldHits, unevenFrames, weaponOf } from '../heldSwings.mjs';
import { createWeaponRig } from '../../src/combat/weapon/weaponRig.js';
import {
  createWeaponMachine, machineAttack, machineStep, getMeleeWeaponAnimTime, registerSwingPaceMod,
  CLICK_ATTACK_DIRECTIONS, HIT_FRAME_MELEE, MELEE_NUM_FRAMES, SWING_FLOOR_S, SWING_FRAME_MIN,
} from '../../src/characters/weaponStates.js';
import { WEAPONS } from '../../src/characters/weapons.js';
import { EQUIP_SLOTS } from '../../src/systems/equip.js';
import { setValue as setSetting } from '../../src/systems/settings/settings.js';
import { setModSetting, _resetModSettings } from '../../src/systems/modSettings.js';
import { eotbBody } from '../../src/player/eyeOfTheBeholder/eotbBody.js';
import { eotbCamera } from '../../src/player/eyeOfTheBeholder/eotbCamera.js';
import { mwViewFrame, setEotbBodyReady } from '../../src/player/mwView.js';
import { take } from '../../game-server/src/bucket.js';

/** 17 is one whose frames never line up with a step at the fastest swing, so a picture can still be on the last blow. */
const FRAME_RATES = [17, 20, 30, 45, 60, 75, 144];
const PACE_MOD = 'swing-clock-test';
/** A bonus that would take any swing far past the fastest one: the bonuses add up with no ceiling, so the floor alone holds it. */
const FAR_PAST_FLOOR = 500;
const longsword = () => ({ group: 'Weapons', name: 'Longsword', templateIndex: WEAPONS.Longsword, material: 0, uid: 'sword' });
const dagger = (uid) => ({ group: 'Weapons', name: 'Dagger', templateIndex: WEAPONS.Dagger, material: 0, uid });
const fighter = (right, left = null) => ({
  isPlayer: true, level: 5, health: 60, maxHealth: 60, activeEffects: [], items: [], spells: [], skills: {},
  stats: { strength: 100, agility: 60, speed: 100, luck: 50, endurance: 60, intelligence: 50, willpower: 50, personality: 50 },
  equip: { slots: { [EQUIP_SLOTS.RightHand]: right, [EQUIP_SLOTS.LeftHand]: left } },
});

/** A weapon in a fighter's hand, on the swing law's own reading of both. */
const weaponInHand = (item) => weaponOf(fighter(item));

/** Runs `body` with every swing `percent` quicker. */
function withPace(percent, body) {
  registerSwingPaceMod(PACE_MOD, () => percent);
  try { return body(); } finally { registerSwingPaceMod(PACE_MOD, null); }
}

test('a held button swings as often at any frame rate, and as often as the swing law says', () => {
  for (const item of [longsword(), dagger('one')]) {
    const lawSwings = 60 / (MELEE_NUM_FRAMES.StrikeDown * getMeleeWeaponAnimTime(100, weaponInHand(item).animCtx()));
    for (const framesPerSecond of FRAME_RATES) {
      for (const frameTime of [() => 1 / framesPerSecond, unevenFrames(framesPerSecond)]) {
        const swings = heldHits(weaponInHand(item), frameTime, 60).length;
        assert.ok(Math.abs(swings - lawSwings) <= 1, `${item.name} at ${framesPerSecond} fps: ${swings} swings a minute, the law's ${lawSwings.toFixed(1)}`);
      }
    }
  }
});

test('a strike takes the same time whichever way it goes, with a blade, bare hands or a werewolf\'s claws', () => {
  const clawsInHand = () => {
    const beast = weaponInHand(null);
    beast.weapon = { werecreatureClaws: true };
    return beast;
  };
  const wielders = { Longsword: () => weaponInHand(longsword()), 'bare hands': () => weaponInHand(null), claws: clawsInHand };
  for (const [name, wield] of Object.entries(wielders)) {
    const frameSeconds = getMeleeWeaponAnimTime(100, wield().animCtx());
    CLICK_ATTACK_DIRECTIONS.forEach((direction, index) => {
      const directionRoll = () => (index + 0.5) / CLICK_ATTACK_DIRECTIONS.length;
      const weapon = wield();
      const hits = heldHits(weapon, () => 1 / 144, 30, () => {}, directionRoll);
      const apart = (hits.at(-1) - hits[0]) / (hits.length - 1);
      const what = `${name}, ${direction}`;
      assert.ok(Math.abs(apart - MELEE_NUM_FRAMES.StrikeDown * frameSeconds) < 0.002, `${what}: a blow each ${apart.toFixed(3)} s`);
      assert.ok(Math.abs(hits[0] - HIT_FRAME_MELEE * frameSeconds) <= 1 / 144 + 1e-9, `${what}: the hit lands ${hits[0].toFixed(3)} s in`);
    });
  }
});

test('a swing speed bonus pays what it says at any frame rate', () => {
  for (const framesPerSecond of FRAME_RATES) {
    const swingsAt = (percent) => withPace(percent, () => heldHits(weaponInHand(longsword()), () => 1 / framesPerSecond, 120).length);
    const plain = swingsAt(0);
    for (const percent of [5, 10, 20, 30]) {
      const gained = (swingsAt(percent) / plain - 1) * 100;
      assert.ok(Math.abs(gained - percent) < 1.5, `${framesPerSecond} fps: +${percent}% gave +${gained.toFixed(1)}%`);
    }
  }
});

test('no frame rate swings past the fastest swing, and the game server takes every blow at it', () => {
  const swingBank = 2; // game-server/src/foes.js SWING_BANK, which loads the whole room to import
  for (const framesPerSecond of FRAME_RATES) {
    withPace(FAR_PAST_FLOOR, () => {
      const weapon = weaponInHand(dagger('one'));
      const hits = heldHits(weapon, unevenFrames(framesPerSecond), 300);
      assert.ok(hits.length <= 300 / SWING_FLOOR_S + 1, `${framesPerSecond} fps: ${hits.length} swings in 300 s`);
      const bank = { n: swingBank, at: hits[0] * 1000 };
      const refused = hits.filter((time) => !take(bank, time * 1000, 1 / SWING_FLOOR_S, swingBank)).length;
      assert.equal(refused, 0, `${framesPerSecond} fps: blows refused at ${SWING_FRAME_MIN} s a step`);
    });
  }
});

test('the time a swing leaves is the next frame\'s swing\'s alone: a rest between swings drops it', () => {
  const dt = 1 / 30;
  const swingOnce = (weapon) => { let frames = 0; do { frames++; } while (!weapon.update(dt).includes('done')); return frames; };
  const weapon = weaponInHand(longsword());
  weapon.clickAttack(() => 0.5);
  swingOnce(weapon);
  assert.equal(weapon.machine.tick, null, 'at rest the machine holds no swing\'s tick');
  weapon.clickAttack(() => 0.5);
  assert.ok(weapon.machine.acc > 0 && weapon.machine.acc < dt, `begun at once: the last swing's leftover ${weapon.machine.acc}`);
  swingOnce(weapon);
  weapon.update(dt);
  weapon.clickAttack(() => 0.5);
  assert.equal(weapon.machine.acc, 0, 'a frame of rest: none');
});

test('the Morrowind arm is told when the hit lands and the swing ends, less the time the swing began with', () => {
  const weapon = weaponInHand(longsword());
  weapon.clickAttack(() => 0.5);
  const tick = getMeleeWeaponAnimTime(100, weapon.animCtx());
  assert.deepEqual(weapon.strikeSchedule(1 / 30), { seconds: MELEE_NUM_FRAMES.StrikeDown * tick, hitAt: HIT_FRAME_MELEE * tick, step: tick });
  weapon.machine.acc = 0.02;
  assert.equal(weapon.strikeSchedule(1 / 30).hitAt, HIT_FRAME_MELEE * tick - 0.02);
  assert.equal(swingSchedule(createWeaponMachine(false), 50), null, 'nothing for a machine at rest');
});

test('a foe\'s machine keeps DFU\'s clock: one step a frame, the time left over dropped', () => {
  const machine = createWeaponMachine(false);
  machineAttack(machine, 'StrikeDown');
  const dt = 1 / 20;
  let frames = 0;
  do { frames++; } while (!machineStep(machine, dt, 50).includes('done'));
  assert.equal(frames, MELEE_NUM_FRAMES.StrikeDown * Math.ceil(getMeleeWeaponAnimTime(50) / dt));
  assert.equal(machine.tick, null);
});

/** Ten seconds of a held button through the whole rig: the hits, and the blows the sprite and the body drew. */
function drawnBlows(framesPerSecond, { right, left = null, swingsModule = true, thirdPerson = false }) {
  _resetModSettings();
  setModSetting('weapon-widget', 'Modules.Swings', swingsModule);
  const dt = 1 / framesPerSecond;
  const drawn = { hits: 0, sprite: 0, body: 0 };
  const rig = createWeaponRig({
    renderer: { uploadTexture: () => null, drawScreenQuad() {} }, canvas: { width: 1280, height: 800, clientWidth: 1280, clientHeight: 800 },
    fetchBytes: () => { throw new Error('no art'); }, palette: null, audio: { playOneShot() { drawn.sprite++; } }, entity: fighter(right, left),
    camera: () => ({ pos: [0, 0, 0], yaw: 0, pitch: 0, move: { baseSpeed: 3, grounded: true, standing: true } }),
  });
  rig.playerWeapon.sheathed = false;
  const view = { fpEye: [0, 1.6, 0], feet: [0, 0, 0], yaw: 0, pitch: 0, dt };
  const frame = () => { const events = rig.frame(dt); if (thirdPerson) mwViewFrame(view); return events; };
  try {
    setEotbBodyReady(() => true);
    eotbCamera.toggleOffset(thirdPerson);
    for (let time = 0; time < 1; time += dt) { frame(); rig.draw(); }
    drawn.sprite = 0;
    let clipFrame = -1;
    for (let k = 0; k < 10 * framesPerSecond; k++) {
      rig.attackInput(0, 0, true);
      if (frame().includes('hit')) drawn.hits++;
      const clip = thirdPerson ? eotbBody.state().clip : null;
      const now = clip?.table === 'AttackMelee' ? clip.i : -1;
      if (now >= 0 && (clipFrame < 0 || now < clipFrame)) drawn.body++;
      clipFrame = now;
      rig.draw();
    }
  } finally {
    setEotbBodyReady(null);
    eotbCamera.toggleOffset(false);
    eotbBody.attach(null, null);
    _resetModSettings();
  }
  return drawn;
}

test('at the fastest swing the sprite and the third-person body draw every blow, one weapon or a pair, at any frame rate', () => {
  setSetting('Controls', 'WeaponSwingMode', '2'); // a held button swings
  try {
    withPace(FAR_PAST_FLOOR, () => {
      for (const framesPerSecond of FRAME_RATES) {
        for (const left of [null, dagger('two')]) {
          const hands = { right: dagger('one'), left };
          const said = `${framesPerSecond} fps, ${left ? 'a pair' : 'one dagger'}`;
          for (const swingsModule of [true, false]) {
            const { hits, sprite } = drawnBlows(framesPerSecond, { ...hands, swingsModule });
            assert.ok(hits > 20 && Math.abs(sprite - hits) <= 1, `${said}, Swings ${swingsModule}: the sprite drew ${sprite} of ${hits}`);
          }
          const { hits, body } = drawnBlows(framesPerSecond, { ...hands, thirdPerson: true });
          assert.ok(Math.abs(body - hits) <= 1, `${said}: the body drew ${body} of ${hits}`);
        }
      }
    });
  } finally {
    setSetting('Controls', 'WeaponSwingMode', '0');
  }
});
