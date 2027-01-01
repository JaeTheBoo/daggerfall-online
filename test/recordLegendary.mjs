// @ts-check
// A Legendary for a test of its power or its numbers: a found one rolls its affixes, so they would change what the test
// counts. A piece found before its record rolled them has the record's own, as these do.

/**
 * Gives a minted Legendary its record's own affixes, and no rolled one, in place.
 * @template {{ affixes: any[] }} Piece
 * @param {Piece} item @param {{ affixes?: readonly any[] }} record @returns {Piece} the same piece
 */
export function withRecordAffixes(item, record) {
  item.affixes = (record.affixes ?? []).map((affix) => ({ ...affix }));
  return item;
}
