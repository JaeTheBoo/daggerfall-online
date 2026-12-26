// @ts-check
// A held attack button on the page's own weapon (src/combat/playerWeapon.js), stepped a frame at a time: when its hits
// land. For the tests that hold the page's swings against the swing law and against the game server's clocks.
import { PlayerWeapon } from '../src/combat/playerWeapon.js';
import { equipTableOf, EQUIP_SLOTS } from '../src/systems/equip.js';
import { liveStat } from '../src/systems/statMods.js';

/**
 * The weapon `entity` holds, drawn and read as its page reads it: both hands, and the live Speed.
 * @param {any} entity
 */
export function weaponOf(entity) {
  const table = equipTableOf(entity);
  const weapon = /** @type {any} */ (new PlayerWeapon({ liveSpeed: liveStat(entity, 'speed') }));
  weapon.updateHands(table[EQUIP_SLOTS.RightHand] ?? null, table[EQUIP_SLOTS.LeftHand] ?? null);
  weapon.applyWeapon();
  weapon.animCtx = () => weapon.swingCtx(entity);
  return weapon;
}

/**
 * The times, in seconds, a held attack button lands its hits over `seconds`, on the frame times `frameTime` answers.
 * `onHit` hears each hit as it lands, with the weapon that struck still in the hand. `directionRoll` answers the roll,
 * 0 to 1, that picks each strike's direction (CLICK_ATTACK_DIRECTIONS).
 * @param {any} weapon @param {() => number} frameTime @param {number} seconds @param {(time: number) => void} [onHit]
 * @param {() => number} [directionRoll]
 */
export function heldHits(weapon, frameTime, seconds, onHit = () => {}, directionRoll = () => 0.5) {
  /** @type {number[]} */
  const hits = [];
  for (let time = 0; time < seconds;) {
    const dt = frameTime();
    weapon.clickAttack(directionRoll);
    time += dt;
    if (!weapon.update(dt).includes('hit')) continue;
    hits.push(time);
    onHit(time);
  }
  return hits;
}

/** Numbers from 0 to 1 that wander, the same every run. */
export function wandering(seed = 7) {
  return () => {
    seed = (seed * 1103515245 + 12345) & 0x7fffffff;
    return seed / 0x7fffffff;
  };
}

/** Frame times that wander a fifth either side of the frame rate's own, the same every run. @param {number} framesPerSecond */
export function unevenFrames(framesPerSecond) {
  const next = wandering();
  return () => (0.8 + 0.4 * next()) / framesPerSecond;
}
