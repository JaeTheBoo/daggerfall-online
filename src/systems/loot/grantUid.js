// @ts-check
// The id of a piece the game server grants out of a room's container. It is a pure hash of where the piece came from
// and who took it, so the server that grants the piece and the client that receives it stamp the same id, and a grant
// said twice is one grant to whoever records it.
import { seededRolls } from '../roomLoot.js';

/** What a grant's id hashes: the room, the container and its generation, the place (`b` the bonus's, `p` the base's or
 *  a stored piece's id), and the realm character, `null` for a seat with no record. A stack or gold, which a place can
 *  grant more than once, adds the count granted from that place before (`before`), so each of its grants has its own id. */
export const grantUidKey = (
  /** @type {string} */ room,
  /** @type {string} */ canon,
  /** @type {number} */ generation,
  /** @type {boolean} */ bonus,
  /** @type {number|string} */ place,
  /** @type {string|null} */ character,
  /** @type {number|null} */ before = null,
) => `${room}|${canon}#${generation}|${bonus ? 'b' : 'p'}${place}|${character}${before == null ? '' : `|${before}`}`;

/** One 32-bit word of the stream as eight hex digits. */
const word = (/** @type {() => number} */ rolls) =>
  Math.floor(rolls() * 0x100000000)
    .toString(16)
    .padStart(8, '0');
/** An id off a stream of rolls: 16 lowercase hex digits, the item law's own shape. @param {() => number} rolls */
export const idFromRolls = (rolls) => word(rolls) + word(rolls);

/**
 * A grant's id, in idFromRolls' shape.
 * @param {{ room: string, canon: string, g: number, bonus: boolean, p: number|string, ci: string|null, before?: number|null }} grant
 */
export function grantUid(grant) {
  return idFromRolls(
    seededRolls(grantUidKey(grant.room, grant.canon, grant.g, grant.bonus, grant.p, grant.ci, grant.before ?? null)),
  );
}
