// @ts-check
// The skill uses a swing earns where a server judges it: the weapon's skill and Critical Strike, as the page's
// tallySwingSkills counts a swing (src/scenes/hostCombat.js), at most one credit a SWING_FLOOR_S (a pair's flurry, one a
// SWING_PAIR_FLOOR_S), two banked for the two hands. The game server paces each seat's swings across all its foes
// (game-server/src/seatEvents.js); the relay paces each striker's believed blows across all its targets in a room
// (server/src/refereeCredit.js); the character's home paces them all again, on each batch's send time
// (src/net/realm/ownUses.js). Pure: no clock, no network, no game files, so the relay can hold it. The weapons' skills
// are pinned to characters/weapons.js weaponSkillUsed by test.
import { SWING_FLOOR_S, MELEE_NUM_FRAMES } from '../characters/weaponStates.js';
import { DUAL } from '../combat/twoHands/handsLaw.js';

export { SWING_FLOOR_S };
/** Swing credits a striker banks: one in each hand. */
export const SWING_CREDIT_BANK = 2;
/** A pair's quickest swing: a flurry's blow starts DUAL.FLURRY_FROM_FRAME frames into its five, so a held button swings
 *  1.25 times as often as one weapon (src/combat/playerWeapon.js). */
export const SWING_PAIR_FLOOR_S =
  (SWING_FLOOR_S * (MELEE_NUM_FRAMES.StrikeDown - DUAL.FLURRY_FROM_FRAME)) / MELEE_NUM_FRAMES.StrikeDown;
/** How long the relay's rooms gather their referees' uses before they hand them to the homes. */
export const REFEREE_SEND_MS = 5000;
/** The most credits one relay batch names for a character: past a batch's worth of a pair's swings. */
export const REFEREE_CREDITS_MAX = 64;
/** The swing credits a character's home banks across its seats and the relay: the two hands, and a relay batch's
 *  REFEREE_SEND_MS of a pair's swings. */
export const HOME_SWING_BANK = SWING_CREDIT_BANK + Math.ceil(REFEREE_SEND_MS / 1000 / SWING_PAIR_FLOOR_S);
/** The skills a swing counts, as src/systems/skills.js SKILLS numbers them (pinned by test). */
export const SWING_SKILLS = Object.freeze({ ShortBlade: 28, LongBlade: 29, HandToHand: 30, Axe: 31, BluntWeapon: 32, Archery: 33, CriticalStrike: 34 });
const S = SWING_SKILLS;
/** Each weapon template's skill: DFU's weapons, Roleplay Realism's two, the port's Thunderlock and Pistolet (fired), and
 *  its hand wraps. */
export const WEAPON_SKILLS = Object.freeze({
  113: S.ShortBlade,
  114: S.ShortBlade,
  115: S.BluntWeapon,
  116: S.ShortBlade,
  117: S.ShortBlade,
  118: S.LongBlade,
  119: S.LongBlade,
  120: S.LongBlade,
  121: S.LongBlade,
  122: S.LongBlade,
  123: S.LongBlade,
  124: S.BluntWeapon,
  125: S.BluntWeapon,
  126: S.BluntWeapon,
  127: S.Axe,
  128: S.Axe,
  129: S.Archery,
  130: S.Archery,
  513: S.Axe,
  514: S.BluntWeapon,
  560: S.Archery,
  562: S.Archery,
  563: S.HandToHand,
});

/** The skill a weapon template swings with: Hand-to-Hand for none (-1), null for one this table does not know. */
export const swingSkillOf = (/** @type {number | null | undefined} */ w) =>
  w === -1 ? S.HandToHand : w == null ? null : (/** @type {Record<number, number>} */ (WEAPON_SKILLS)[w] ?? null);

/**
 * Whether hands holding weapon templates `right` and `left` (-1 for none) swing as a pair, the page's flurry: a weapon
 * in each, or neither (the fists).
 * @param {number} right @param {number} left
 */
export const pairedHands = (right, left) => (right === -1) === (left === -1);

/**
 * A token bucket of `cap` credits, refilled at one a `floorS` seconds: takes up to `want` and answers how many it took.
 * `now` is in ms; a time before the bucket's last refills nothing.
 * @param {{ n: number, at: number }} bank @param {number} now @param {number} want
 */
export function drawSwingCredits(bank, now, want, floorS = SWING_FLOOR_S, cap = SWING_CREDIT_BANK) {
  bank.n = Math.min(cap, bank.n + Math.max(0, now - bank.at) / 1000 / floorS);
  bank.at = Math.max(bank.at, now);
  const got = Math.max(0, Math.min(Math.floor(bank.n), Math.floor(want)));
  bank.n -= got;
  return got;
}

/**
 * One credit of a striker's bucket (drawSwingCredits), banked to SWING_CREDIT_BANK: answers whether it took it.
 * @param {{ n: number, at: number }} bank @param {number} now
 */
export const takeSwingCredit = (bank, now, floorS = SWING_FLOOR_S) => drawSwingCredits(bank, now, 1, floorS) === 1;

/**
 * The skills a referee credits beside a swing's, as src/systems/skills.js SKILLS numbers them (pinned by test): a
 * damaging cast's Destruction and a heal's Restoration, as a damage or a heal effect's school counts (hostMagic.js
 * tallyCastSkills); a relay foe's blow in reach of a player, Dodging; a melee blow on a foe facing away, Backstabbing.
 */
export const REFEREE_SKILLS = Object.freeze({ Backstabbing: 19, Dodging: 20, Destruction: 22, Restoration: 23 });
/** The quickest one cast follows another, as the game server paces a seat's casts (game-server/src/spells.js
 *  CAST_FLOOR_S, pinned by test), and the casts a striker banks. */
export const CAST_CREDIT_FLOOR_S = 0.35;
export const CAST_CREDIT_BANK = 2;

/**
 * Whether a foe facing `yaw` (radians, `atan2(dx, dz)` toward where it looks) at (`fx`, `fz`) has its back to a
 * striker at (`sx`, `sz`): the page's eight-way rule (characters/enemy/enemyMotor.js isBackFacing, pinned by test).
 * @param {number} yaw @param {number} fx @param {number} fz @param {number} sx @param {number} sz
 */
export function backTurned(yaw, fx, fz, sx, sz) {
  const a = Math.atan2(sx - fx, sz - fz) - yaw;
  const r = Math.abs((((a * 180) / Math.PI + 540) % 360) - 180) / 45;
  const base = Math.floor(r);
  const frac = r - base;
  const o = frac > 0.5 ? base + 1 : frac < 0.5 ? base : base % 2 === 0 ? base : base + 1;
  return (o > 4 ? 8 - o : o) % 5 > 2;
}
