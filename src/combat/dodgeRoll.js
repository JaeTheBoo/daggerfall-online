// @ts-check

/** A whole chance, in percent. */
const WHOLE_CHANCE = 100;

/**
 * How a share of Dodging grows: `perPoint` percent a point of live Dodging up to `knee`, then ever more slowly toward
 * the knee's share plus `room`, which it never reaches. The first point past the knee still adds `perPoint`.
 * @typedef {{ perPoint: number, knee: number, room: number }} DodgingCurve
 */

/** The share of a foe's hits at a player that Dodging turns aside: 25% at 100, 35% at 140 (trained Dodging's
 *  most), then slower toward 50%. */
export const DODGE_CURVE = Object.freeze({ perPoint: 0.25, knee: 140, room: 15 });
/** The share of the hits that still land that only graze: 15% at 100, 21% at 140, then slower toward 30%. */
export const GRAZE_CURVE = Object.freeze({ perPoint: 0.15, knee: 140, room: 9 });
/** What a grazing blow keeps of its damage, unless the blow's notes hold a share of their own (`grazeKeeps`). */
export const GRAZE_KEEPS = 0.5;

/** Where a foe's roll at a player falls: a clean hit, a graze, a dodge, or a plain miss. */
export const BLOW_BANDS = Object.freeze({ hit: 'hit', graze: 'graze', dodge: 'dodge', miss: 'miss' });

/**
 * The share, in percent, that `dodging` points of live Dodging give on `curve`.
 * @param {number} dodging @param {DodgingCurve} curve @returns {number}
 */
export function dodgingShare(dodging, curve) {
  const points = Math.max(0, Number(dodging) || 0);
  if (points <= curve.knee) return curve.perPoint * points;
  const past = points - curve.knee;
  return curve.perPoint * curve.knee + (curve.room * past) / (past + curve.room / curve.perPoint);
}

/** The chance, in percent, that a player with `dodging` live Dodging dodges a foe's blow that would hit.
 *  @param {number} dodging @returns {number} */
export const dodgeChance = (dodging) => dodgingShare(dodging, DODGE_CURVE);

/** The chance, in percent, that a foe's blow that lands on a player with `dodging` live Dodging only grazes.
 *  @param {number} dodging @returns {number} */
export const grazeChance = (dodging) => dodgingShare(dodging, GRAZE_CURVE);

/** Whether a blow is a foe's at a player: the one blow a player's Dodging rolls against.
 *  @param {any} attacker @param {any} target @returns {boolean} */
export const isFoeBlowAtPlayer = (attacker, target) => !!attacker && !attacker.isPlayer && !!target?.isPlayer;

/**
 * What a player's gear adds to the graze: `chance` percent on Dodging's own, and the share of a hit a graze `keeps`.
 * @typedef {{ chance: number, keeps: number }} GearGraze
 */
const NO_GEAR_GRAZE = Object.freeze({ chance: 0, keeps: GRAZE_KEEPS });

/**
 * Where a foe's roll `roll01` at a player falls. The blow's one roll is split into bands, so Dodging takes no roll
 * of its own: a roll that misses at `hitChance` misses, the top of the rest is dodged, and the top of what lands
 * grazes. Each band is the share its curve says, and a player with no Dodging lands exactly as Dice100 would.
 * @param {number} hitChance the blow's chance to hit, in percent @param {number} dodging the player's live Dodging
 * @param {number} roll01 the blow's roll, 0 up to 1
 * @param {number} [gearGraze] percent the player's gear adds to the graze's chance @returns {string} one of BLOW_BANDS
 */
export function blowBand(hitChance, dodging, roll01, gearGraze = 0) {
  // Dice100 lands a roll under the next whole chance: floor(roll x 100) < chance
  const reach = Math.ceil(hitChance);
  const rolled = roll01 * WHOLE_CHANCE;
  if (!(rolled < reach)) return BLOW_BANDS.miss;
  const lands = reach * (1 - dodgeChance(dodging) / WHOLE_CHANCE);
  if (!(rolled < lands)) return BLOW_BANDS.dodge;
  return rolled < lands * (1 - (grazeChance(dodging) + gearGraze) / WHOLE_CHANCE) ? BLOW_BANDS.hit : BLOW_BANDS.graze;
}

/**
 * Whether a foe's blow at a player lands on its roll, past the player's Dodging (blowBand). A dodge is noted on
 * `notes` (`dodged`), and so is a graze on the blow's first landing (`grazed`): the formula's tail grazes the whole
 * blow, however many of a monster's attacks land.
 * @param {number} hitChance @param {number} dodging @param {number} roll01 @param {any} [notes]
 * @param {GearGraze} [gear] what the player's gear adds to the graze @returns {boolean}
 */
export function landsPastDodging(hitChance, dodging, roll01, notes = null, gear = NO_GEAR_GRAZE) {
  const band = blowBand(hitChance, dodging, roll01, gear.chance);
  if (notes && band === BLOW_BANDS.dodge) notes.dodged = true;
  if (notes && band === BLOW_BANDS.graze && !notes.hit) {
    notes.grazed = true;
    if (gear.keeps !== GRAZE_KEEPS) notes.grazeKeeps = gear.keeps;
  }
  return band === BLOW_BANDS.hit || band === BLOW_BANDS.graze;
}

/** A blow's damage after its graze: a grazing blow that hurt keeps its share of it, never less than 1.
 *  @param {number} damage @param {any} notes the blow's resolution notes @returns {number} */
export const grazedDamage = (damage, notes) =>
  notes?.grazed && damage > 0 ? Math.max(1, Math.round(damage * (notes.grazeKeeps ?? GRAZE_KEEPS))) : damage;

/**
 * The word a foe's blow at a player earns from the player's Dodging, for the HUD to say: `dodge` for a blow Dodging
 * turned aside that landed nothing, `graze` for one that grazed and hurt, else null.
 * @param {any} notes the blow's resolution notes @param {number} damage what the blow landed @returns {string|null}
 */
export function dodgingWord(notes, damage) {
  if (notes?.dodged && !(damage > 0)) return BLOW_BANDS.dodge;
  if (notes?.grazed && damage > 0) return BLOW_BANDS.graze;
  return null;
}

/**
 * Whether something makes a foe's blow at a player miss before it is rolled.
 * @typedef {(attacker: any, target: any, blow: { ranged: boolean, rolls: () => number }) => boolean} FoeBlowMiss
 */
/** @type {FoeBlowMiss | null} */
let foeBlowMiss = null;
/** Names what makes a foe's blow at a player miss, whatever its roll would say; null for nothing.
 *  @param {FoeBlowMiss | null} misses */
export function registerFoeBlowMiss(misses) {
  foeBlowMiss = misses;
}
/** Whether a foe's blow at a player misses before it is rolled. @type {FoeBlowMiss} */
export const foeBlowSpoiled = (attacker, target, blow) =>
  !!foeBlowMiss && isFoeBlowAtPlayer(attacker, target) && foeBlowMiss(attacker, target, blow);
