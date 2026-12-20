// @ts-check
// Which land past the Bay a record was made on. A save and the server's leap book carry the stamp, so a record made on
// an older land is moved onto this one once (world/tamriel/landCarry.js), and never read as if it stood here. No import:
// the server's leap law reads it too.

/** The land past the Bay today: 1, the lore land. A record with no stamp was made on 0, Daggerfall's map traced. */
export const LAND_LAW = 1;

/** The land a stamp names: 0 for a record with none. @param {unknown} v */
export const landOfStamp = (v) => (Number.isSafeInteger(v) && /** @type {number} */ (v) > 0 ? /** @type {number} */ (v) : 0);
