// @ts-check
// THREE SWINGS A WEAPON. A forge look's attack records hold Daggerfall's swing of its weapon, and past its frames the
// forge's two more of the same kind (tools/sprite-forge/attacks.py): a blade's thrust and backhand, a two-handed
// weapon's chop and sweep, a staff's thrust and overhead blow. Each swing is the record's frame count long, so a frame
// table (DFU EnemyBasics PrimaryAttackAnimFrames, Eye of the Beholder's stroke) plays any of them the same way. Each
// blow picks one by the character's attack count, which every machine already shares, never the one before it.
// Daggerfall draws one swing a class; this is the owner's departure.
import { hasTextureReplacement } from '../textureReplacement.js';
import { PRIMARY_ATTACK_ANIMS } from '../../characters/mobile/mobileUnit.js';

/** Each weapon's swings, Daggerfall's first, in the order a record's frames hold them (attacks.py `VARIANTS`). */
export const SWINGS = Object.freeze({
  attack_sword: Object.freeze(['attack_sword', 'attack_sword_thrust', 'attack_sword_backhand']),
  attack_axe: Object.freeze(['attack_axe', 'attack_axe_chop', 'attack_axe_sweep']),
  attack_staff: Object.freeze(['attack_staff', 'attack_staff_thrust', 'attack_staff_overhead']),
});
/** How many swings a record holds at most. */
export const SWING_COUNT = 3;
/** Every count wraps as the wire's `an` does (net/wire.js validPose, 16 bits). */
const COUNT_WRAP = 0x10000;
const STEP = Math.sqrt(5) - 2;   // an irrational share: the run's second steps fall where its multiples cross a whole number

/** The swings `anim` is one of, Daggerfall's first; just itself for any other animation. @param {string} anim */
export const swingsOf = (anim) => SWINGS[/** @type {keyof typeof SWINGS} */ (anim)] ?? [anim];

/**
 * Which of `n` swings blow `count` plays (0 is Daggerfall's): a step of one or two round the swings each blow, never
 * none, so it never repeats the blow before it; mostly one, so each runs through all three, and two where `STEP`'s
 * multiples cross a whole number, so the run follows no cycle. `seed` sets
 * where a character's run starts. The same on every machine that knows the count and the seed.
 * @param {number} count @param {number} [seed] @param {number} [n]
 */
export function swingOf(count, seed = 0, n = SWING_COUNT) {
  if (!(n > 1)) return 0;
  const c = ((Math.trunc(count) % COUNT_WRAP) + COUNT_WRAP) % COUNT_WRAP;
  const s = (seed >>> 0) % 4096;
  if (n === 2) return (c + s) & 1;
  const at = (/** @type {number} */ k) => (k + s + Math.floor((k + s) * STEP)) % 3;
  const v = at(c);
  // the count wraps after its last: that blow is neither the one before it nor the one after the wrap
  return c === COUNT_WRAP - 1 && v === at(0) ? 3 - v - at(c - 1) : v;
}

/**
 * How many swings record `record` of `archive` holds: Daggerfall's `per` frames, and each further swing whose first
 * frame the texture door has. @param {number} archive @param {number} record @param {number} per
 * @param {(archive: number, record: number, frame: number) => boolean} [has]
 */
export function swingsHeld(archive, record, per, has = hasTextureReplacement) {
  let n = 1;
  while (n < SWING_COUNT && per > 0 && has(archive, record, n * per)) n++;
  return n;
}

/**
 * The frame of an attack record a blow draws: frame `frame` (0 to `per` - 1, as Daggerfall's table steps it) of the
 * swing blow `count` plays among those `archive` holds.
 * @param {number} archive @param {number} record @param {number} frame @param {number} per
 * @param {number} count @param {number} [seed] @param {(archive: number, record: number, frame: number) => boolean} [has]
 */
export function swingFrame(archive, record, frame, per, count, seed = 0, has = hasTextureReplacement) {
  if (!(per > 0) || frame < 0 || frame >= per) return frame;
  return frame + swingOf(count, seed, swingsHeld(archive, record, per, has)) * per;
}

/**
 * A record's frame as the forge drew it: the swing it belongs to and its keyed frame. A record holds its own
 * animation's frames, then each other swing's in `SWINGS` order (forgeLayers.js recordPlays).
 * @param {{ anim: string, frames: number, keys?: number[] }} rec @param {number} frame
 */
export function recordPlayAt(rec, frame) {
  const swings = swingsOf(rec.anim), per = Math.max(1, rec.frames);
  const slot = Math.min(swings.length - 1, Math.floor(frame / per)), at = frame - slot * per;
  return { anim: swings[slot], key: rec.keys?.[at] ?? at };
}

/** The attack records a mobile's swing plays (MobileUnit's PrimaryAttack table). */
const ATTACK_RECORDS = new Set(PRIMARY_ATTACK_ANIMS.map((a) => a.record));

/**
 * The frame a mobile unit's output `out` draws from `archive`: in a melee attack (never a cast or a shot, which play
 * other states), the frame of the swing blow `count` plays (swingFrame); any other frame as the unit gave it.
 * @param {any} unit a MobileUnit @param {{ record: number, frame: number }} out @param {number} archive
 * @param {number} count @param {number} [seed] @param {(archive: number, record: number, frame: number) => boolean} [has]
 */
export function unitSwingFrame(unit, out, archive, count, seed = 0, has = hasTextureReplacement) {
  if (unit?.state !== 'attack' || !ATTACK_RECORDS.has(out.record) || archive == null) return out.frame;
  return swingFrame(archive, out.record, out.frame, unit.frameCount(out.record), count, seed, has);
}
