// @ts-check
// The numbers and sums that the page and a server share for the affixes that guard their wearer (supportGuards.js,
// game-server/src/seatGuards.js) and for those that help a spell or a potion (spell/spellHelp.js), so that both ends
// count a hit or a heal the same way. It imports nothing, for the relay reads it too.

/** The most, in per cent, that worn gear adds to a healing spell, to how long a helpful spell lasts, and to a potion. */
export const HEALING_HANDS_MOST = 40;
export const LASTING_MOST = 30;
export const APOTHECARY_MOST = 75;
/** The most worn clothing gives of a chance at one more material from an act of gathering, in per cent. */
export const GATHERER_MOST = 25;
/** The share of the maximum health, in per cent, above which a hit is a big one. */
export const BIG_HIT_ABOVE = 25;
/** How near an enemy that fights the wearer stands to count for Hold Fast, in metres, and the most that count. */
export const HOLD_FAST_M = 8;
export const HOLD_FAST_FOES = 5;
/** How long without damage before a ward stands whole again, in seconds. */
export const WARD_BACK_S = 10;
/** How long Recovery takes to give back its share of a hit, in seconds. */
export const RECOVERY_S = 10;

/**
 * What a cut of `less` per cent off the part of a hit above {@link BIG_HIT_ABOVE} takes, as per cent of the whole hit.
 * @param {number} damage @param {number} maxHealth @param {number} less @returns {number}
 */
export function bigHitLess(damage, maxHealth, less) {
  const over = damage - (maxHealth * BIG_HIT_ABOVE) / 100;
  return over > 0 && maxHealth > 0 ? (less * over) / damage : 0;
}

/** What Hold Fast takes off a hit, in per cent, with `foes` enemies near. @param {number} each @param {number} foes */
export const holdFastLess = (each, foes) => each * Math.min(HOLD_FAST_FOES, Math.max(0, foes));

/** The whole points a ward of `pct` per cent holds on a body of `maxHealth`. @param {number} pct @param {number} maxHealth */
export const wardPoints = (pct, maxHealth) => Math.round((Math.max(0, maxHealth) * pct) / 100);

/** One hit's share still to give back. @typedef {{ points: number, given: number, from: number }} RecoveryHit */

/** The health Recovery owes one wearer: each hit's share, given back evenly over RECOVERY_S. Times are in seconds. */
export class RecoveryDues {
  constructor() {
    /** @type {RecoveryHit[]} */
    this.hits = [];
  }

  /** `points` of a hit taken at `now` come back over time. Answers its entry. @param {number} points @param {number} now */
  add(points, now) {
    const hit = { points: Math.max(0, points), given: 0, from: now };
    if (hit.points > 0) this.hits.push(hit);
    return hit;
  }

  /** The points due since this was last asked. @param {number} now @returns {number} */
  take(now) {
    let due = 0;
    for (const hit of this.hits) {
      const reached = hit.points * Math.min(1, Math.max(0, (now - hit.from) / RECOVERY_S));
      if (reached <= hit.given) continue;
      due += reached - hit.given;
      hit.given = reached;
    }
    this.hits = this.hits.filter((hit) => now - hit.from < RECOVERY_S);
    return due;
  }

  /** Nothing is owed any more: the wearer died. */
  drop() {
    this.hits = [];
  }
}
