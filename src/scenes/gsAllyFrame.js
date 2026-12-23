// @ts-check
// The `ally` frame: a companion of this page's own (a crew hand, a sworn revenant) strikes a foe the game server runs
// or holds, and the server rolls the blow (game-server/src/allyBlows.js). It carries no damage and no number of the
// companion's strength. A sworn revenant is named by its record's id (`rv`), since two of one species may walk at the
// player's side, and the server reads that record's rank, stars, loyalty and kit from the character's save.
import { revenantIdOk } from '../net/gsWire.js';

/** A length in metres to the centimetre, as the frame carries a position. */
export const centimetres = (/** @type {number} */ metres) => Math.round(metres * 100) / 100;

/** A companion's number on this page's lane, as the server keeps its stand-in by it: from one up, or null for none. */
export const companionNumber = (/** @type {any} */ companion) =>
  [companion.seq, companion._ownSeq].find((number) => Number.isInteger(number) && number >= 1) ?? null;

/**
 * The frame for a blow by `companion`, standing at `feet` in the room's frame, on foe `foe` by the room's number for it.
 * `encounter` is a foe the room numbers apart from the layout's: a rest's encounter or a held foe. `part` is what sets
 * the blow apart from a swing: `{ sh: 1 }` a shaft, `{ sp }` a spell's stock index.
 * Null for a companion the server could not know: one with no number, no species or no place.
 * @param {any} companion
 * @param {{ foe: number, feet: number[] | null | undefined, encounter?: boolean, number?: number | null, part?: { sh?: 1, sp?: number } }} blow
 */
export function allyFrame(companion, { foe, feet, encounter = false, number = companionNumber(companion), part = {} }) {
  if (number == null || !feet || !Number.isInteger(companion.mobileType)) return null;
  const revenant = companion.revenantCompanion;
  return {
    t: 'ally',
    i: foe,
    ...(encounter ? { xs: 1 } : {}),
    n: number,
    m: companion.mobileType,
    f: Array.from(feet, centimetres),
    ...(revenantIdOk(revenant) ? { rv: revenant } : {}),
    ...part,
  };
}
