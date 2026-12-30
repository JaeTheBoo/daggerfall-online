// @ts-check
// What the special gems ask of the scene the player stands in, beyond its door (systems/playerDoor.js). A game server's
// room brings its own means on the door (`door.gems`), and a page has the ones its host set. Each end acts only on the
// enemies it runs, so no effect lands twice, and what a gem gives the player comes from the server where one counts them.
import { showFollowUp } from '../../ui/hitNumbers.js';
import { oweFoe, playerDoor } from '../playerDoor.js';
import { apartOnGround, elementShare, near } from '../loot/foeReach.js';
import { elementTimes } from '../loot/damagePowers.js';
import { gemEffectName } from './effectWords.js';
import { gemStateOf } from './gemState.js';

/** @typedef {import('./effectNumbers.js').GemEffect} GemEffect */
/**
 * @typedef {object} GemShow where an effect's picture goes: the enemy it is on, the enemies it reached, a place, how many,
 *   how long, and the element it wears
 * @property {any} [foe] @property {any[]} [foes] @property {number[]} [at] @property {number} [count]
 * @property {number} [seconds] @property {string | null} [element]
 */
/** @typedef {{ health?: number, magicka?: number, fatigue?: number }} GemGift */

const NO_MEANS = Object.freeze({
  body: () => /** @type {GemBody | null} */ (null),
  /** Those alive in the scene, wherever they stand. */
  allies: () => /** @type {GemAlly[]} */ ([]),
  /** What a gem costs the player. */
  takeMagicka(/** @type {number} */ _points) {},
  /** Ends poison and paralysis on the player. */
  cure() {},
  /** Whether this end rolls what happens to the enemy. @type {(foe: any) => boolean} */
  runs: () => true,
  /** Whether the enemy fights this player, and no other or ally. @type {(foe: any) => boolean} */
  hunts: () => true,
  stagger(/** @type {any} */ _foe) {},
  /** Metres east and north. */
  shove(/** @type {any} */ _foe, /** @type {number} */ _x, /** @type {number} */ _z) {},
  /** A lasting spell of the player's went onto the enemy, whose rounds must run. */
  afflict(/** @type {any} */ _foe) {},
  /** Whether this end gives the player what a gem gives them. @type {() => boolean} */
  givesPlayer: () => true,
  give(/** @type {GemGift} */ _gift, /** @type {GemEffect} */ _effect) {},
  show(/** @type {GemEffect} */ _effect, /** @type {GemShow} */ _show) {},
});
/** @typedef {typeof NO_MEANS} GemMeans */
/** @type {GemMeans} */
let pageMeans = NO_MEANS;
/** The page's own means, from its host; null for none. @param {GemMeans | null} means */
export function setPageGemMeans(means) {
  pageMeans = means ?? NO_MEANS;
}
/** @returns {GemMeans} */
const means = () => playerDoor()?.gems ?? pageMeans;

/** Whether a body runs over the ground on its own feet. @param {any} motor the page's, or a server's copy of it */
export const runsOnFoot = (motor) =>
  motor.isRunning === true && motor.grounded === true && motor.standing !== true && !motor.riding;

/** Whether this end runs what happens to an enemy. @param {any} foe */
export const runsFoe = (foe) => means().runs(foe);
/** Whether an enemy fights this player. @param {any} foe */
export const huntsPlayer = (foe) => means().hunts(foe);
/** Whether this end gives the player what a gem gives them. */
export const givesPlayer = () => means().givesPlayer();
/**
 * @typedef {object} GemBody the player's body now, as this end knows it: `runs` is whether it runs on foot, `ill` whether
 *   poison is in it or it is paralysed (null at an end that cannot say), `yaw` the way it looks (radians, north to east)
 * @property {number[]} feet @property {number} health @property {number} maxHealth @property {number} magicka
 * @property {number} maxMagicka @property {number} maxFatigue @property {boolean} runs @property {boolean | null} ill
 * @property {number} [yaw]
 */
/** The player's body now, or null where this end does not know it. */
export const gemBody = () => means().body();
/**
 * @typedef {object} GemAlly a party mate or a sworn Revenant of the player's
 * @property {number[]} feet @property {number} maxHealth @property {boolean} isSworn
 * @property {(points: number, effect: GemEffect) => void} heal
 * @property {(points: number) => void} hurt an enemy's blow that a sworn Revenant takes for the player
 */
/** The player's allies within `metres` of a place, the nearest first. @param {number[]} at @param {number} metres */
export const alliesNear = (at, metres) =>
  means()
    .allies()
    .filter((ally) => apartOnGround(ally.feet, at) <= metres)
    .sort((one, other) => apartOnGround(one.feet, at) - apartOnGround(other.feet, at));
/** Takes a gem's price in magicka. @param {number} points */
export const takeMagicka = (points) => means().takeMagicka(points);
/** Ends poison and paralysis on the player. */
export const cureIll = () => means().cure();
/** Staggers an enemy, if anything can. @param {any} foe */
export const staggerFoe = (foe) => means().stagger(foe);
/** Shoves an enemy over the ground. @param {any} foe @param {number} x @param {number} z */
export const pushFoe = (foe, x, z) => means().shove(foe, x, z);
/** Has the rounds run of what a gem put on an enemy. @param {any} foe */
export const afflictFoe = (foe) => means().afflict(foe);
/** Shows an effect where it happened. @param {GemEffect} effect @param {GemShow} [show] */
export const showGem = (effect, show = {}) => means().show(effect, show);

/** Gives the player health, magicka or fatigue, in whole points. Nothing at an end that leaves it to the server.
 *  @param {GemGift} gift @param {GemEffect} effect */
export function giveFromGem(gift, effect) {
  const whole = Object.fromEntries(Object.entries(gift).map(([what, points]) => [what, Math.round(points ?? 0)]));
  if (givesPlayer() && Object.values(whole).some((points) => points > 0)) means().give(whole, effect);
}

/** The live enemies nearest to `feet` first, within `metres`, whichever end runs them. @param {number[]} feet
 *  @param {number} metres @param {any} [except] an enemy's entity @returns {any[]} */
export function allFoesNear(feet, metres, except) {
  const door = playerDoor();
  if (!door || !feet) return [];
  return near(door, feet, metres, except).sort(
    (one, other) => apartOnGround(one.ai.feet, feet) - apartOnGround(other.ai.feet, feet),
  );
}
/** The live enemies this end runs, nearest to `feet` first, within `metres`. @param {number[]} feet
 *  @param {number} metres @param {any} [except] an enemy's entity @returns {any[]} */
export const foesNear = (feet, metres, except) => allFoesNear(feet, metres, except).filter(runsFoe);

/** The scene's record of an enemy this end runs, or null. @param {any} entity @returns {any} */
export const foeOf = (entity) =>
  playerDoor()
    ?.foes()
    .find((/** @type {any} */ foe) => foe.entity === entity && runsFoe(foe)) ?? null;

/**
 * A gem's own damage on an enemy: it shows under the effect's name, and sets nothing else off. An element's damage grows
 * with the player's affix of it, and an enemy that resists the element takes less.
 * @param {any} player @param {any} foe @param {number} points @param {GemEffect} effect
 * @param {'fire'|'frost'|'shock'|'poison'|'magic'|null} [element] none for physical damage
 */
export function hurtWithGem(player, foe, points, effect, element = null) {
  const door = playerDoor();
  if (!door || !foe || foe.dead) return;
  const share = element ? elementTimes(player, element) * elementShare(foe.entity, element) : 1;
  const whole = Math.round(points * share);
  if (whole < 1) return;
  const word = gemEffectName(effect);
  const { felled } = gemStateOf(player);
  felled.add(foe.entity);
  showFollowUp(whole, word, foe.entity);
  door.hurtFoe(foe, whole, word);
  if (!foe.dead && foe.entity.health > 0) felled.delete(foe.entity);
}

/** A gem's own damage on a body that no scene holds, which the relay runs: it rides the hit that set it off.
 *  @param {any} player @param {any} entity @param {number} points
 *  @param {'fire'|'frost'|'shock'|'poison'|'magic'|null} [element] */
export function oweWithGem(player, entity, points, element = null) {
  const share = element ? elementTimes(player, element) * elementShare(entity, element) : 1;
  oweFoe(entity, Math.round(points * share));
}
