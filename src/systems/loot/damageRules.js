// @ts-check
// The numbers and sums that the page and a server share for the affixes that add damage (damagePowers.js), so that both
// ends count a hit the same way. It imports nothing, for the relay reads it too.

/** The most, in per cent, that worn gear adds to magic damage: as much as it adds to all spell damage. */
export const ATTUNEMENT_MOST = 30;
/** How near an enemy that fights the wearer stands to count for Outnumbered, in metres, and the most that count. */
export const OUTNUMBERED_M = 8;
export const OUTNUMBERED_FOES = 5;
/** How long each wound goes on hurting, in seconds: a Venom Strike's poison, a bleed and an arrow's poison. */
export const VENOM_S = 6;
export const BLEED_S = 5;
export const ARROW_POISON_S = 6;
/** The share of a hit, in per cent, that an arrow's poison does. */
export const ARROW_POISON_SHARE = 60;
/** How far an arrow's poison jumps from an enemy that dies of anything, in metres. */
export const POISON_JUMP_M = 6;

/** How far an arrow's explosion reaches, in metres, by the least per cent of the hit it does: the strongest first. */
const BLAST_REACHES = Object.freeze([
  Object.freeze({ from: 20, reach: 3 }),
  Object.freeze({ from: 15, reach: 2.5 }),
  Object.freeze({ from: 0, reach: 2 }),
]);
/** How far an explosion of `share` per cent of the hit reaches, in metres. @param {number} share @returns {number} */
export const blastReach = (share) => (BLAST_REACHES.find((row) => share >= row.from) ?? BLAST_REACHES[2]).reach;

/** What Outnumbered adds, in per cent, with `foes` enemies near. @param {number} each @param {number} foes */
export const outnumberedMore = (each, foes) => each * Math.min(OUTNUMBERED_FOES, Math.max(0, foes));
