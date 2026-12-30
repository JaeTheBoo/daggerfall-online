// Pieces made with gems for the tests: a craft rolled until its seed gives what is asked, its record as the service writes
// one, and the item the record mints.
import { mintPiece } from '../src/systems/smithItems.js';
import { mintProductRecord, readProductRecord, madeOfClaims, MINT_V_GEMCRAFT } from '../src/net/productRecord.js';
import { rollGemCraft } from '../src/net/gemCraftLaw.js';

export const PROVENANCE = '0123456789abcdef';
export const NOW_S = 1_800_000_000;

/** A record of a craft, unsigned, as the service writes one. */
export const recordOf = (recipe, quality, made, more = {}) =>
  mintProductRecord(
    {
      p: PROVENANCE,
      s: 'player_0001',
      h: 'char_0001',
      r: recipe.id,
      q: quality,
      m: 'Silverthorn',
      c: 7,
      v: MINT_V_GEMCRAFT,
      gemCraft: made,
      ...more,
    },
    null,
    { subtle: /** @type {any} */ (null), nowS: NOW_S },
  );
/** The item a record mints. */
export const pieceOf = (record) => mintPiece(madeOfClaims(readProductRecord(record)), PROVENANCE);
/** One craft rolled until a seed gives what is asked. */
export function rolledWith(recipe, gems, quality, wanted) {
  for (let seed = 1; seed < 60_000; seed += 1) {
    const made = rollGemCraft({ recipe, gems, quality, seed });
    if (wanted(made)) return made;
  }
  throw new Error('no seed gave the craft asked');
}
