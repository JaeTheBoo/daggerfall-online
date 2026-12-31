// @ts-check
// A Legendary for a test of its power: a found one holds five affixes, and those past its record's own are rolled, so they
// would change what the test counts.

/**
 * Leaves a minted Legendary the affixes its record gives it, and no rolled one, in place.
 * @template {{ affixes: any[] }} Piece
 * @param {Piece} item @param {{ affixes?: readonly any[] }} record @returns {Piece} the same piece
 */
export function withRecordAffixes(item, record) {
  item.affixes = item.affixes.slice(0, record.affixes?.length ?? 0);
  return item;
}
