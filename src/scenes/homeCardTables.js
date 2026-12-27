// @ts-check
// THE CARD TABLES PLAYERS PLACE, PLAYED AT. Each home card table standing in a room (world/card/homeCardTable.js) is put
// among the room's card tables, where the interior host already seats, deals and watches a tavern's own. This module
// keeps that list true as the room's owner places, moves and removes them, and answers the press on one.
//
// Not a DFU member: Daggerfall Unity has no card games.
import { HOLDEM_TABLES_MAX } from '../net/holdemTable.js';
import { TAVERN_CARD_TABLES } from '../world/placedCardTable.js';
import { homeTableFault, homeTableOf, isHomeCardTable, HOME_CARD_TABLE_ENTRY } from '../world/card/homeCardTable.js';
import { hashStream } from '../systems/seededRolls.js';
import { t } from '../systems/textManager.js';

/** The first place in a room's list a placed table may take: the ones before it are a tavern's own. */
export const FIRST_HOME_TABLE = TAVERN_CARD_TABLES;
/** How many placed tables a room can play at: the rest of the tables the relay keeps for a room. */
export const HOME_TABLES_MAX = HOLDEM_TABLES_MAX - FIRST_HOME_TABLE;

/** Whether the table at a place in a room's list is one a player placed.
 *  @param {number|null|undefined} table */
export const isHomeTable = (table) => table != null && table >= FIRST_HOME_TABLE;

/** The table whose purses the regulars play from at a place: all of a home's tables share one evening's, so a second
 *  table pays out nothing the first did not. @param {number} table */
export const purseTable = (table) => Math.min(table, FIRST_HOME_TABLE);

/** What a player is told when a table cannot be played at as it stands. */
const REFUSALS = Object.freeze({
  size: () => t('decor.cardTable.size', 'Nobody can play at a table this size. Set it near its first size.'),
  lean: () => t('decor.cardTable.lean', 'The cards would slide off this table. Set it level.'),
  crowded: () => t('decor.cardTable.crowded', 'This room has too many card tables. Remove one to play at this one.'),
  noRoom: () => t('decor.cardTable.noRoom', 'There is no room to sit here. Clear the floor round the table.'),
});

/**
 * The place in the room's list each placed table takes, by its piece's id. The place is the relay's own number for the
 * table, so every player in the room must reach the same one: it comes from the id alone, and tables that meet on one
 * place are moved on in the order of their ids. A table with no place left has none.
 * @param {string[]} pieceIds @returns {Map<string, number>}
 */
export function homeTablePlaces(pieceIds) {
  /** @type {Map<string, number>} */
  const places = new Map();
  const taken = new Set();
  for (const id of [...pieceIds].sort()) {
    if (taken.size === HOME_TABLES_MAX) break;
    let place = hashStream(id)() % HOME_TABLES_MAX;
    while (taken.has(place)) place = (place + 1) % HOME_TABLES_MAX;
    taken.add(place);
    places.set(id, FIRST_HOME_TABLE + place);
  }
  return places;
}

/** Whether the relay deals in a room: in the buildings players share. An owner's own rooms and a caravan's have no
 *  table on it, and the regulars are played there instead.
 *  @param {string|null|undefined} roomKey */
export const relayKeepsTables = (roomKey) => typeof roomKey === 'string' && roomKey.startsWith('interior:');

/** Whether two readings of a placed table are the same table in the same spot.
 *  @param {any} before @param {any} after */
const sameTable = (before, after) =>
  before?.pieceId === after?.pieceId &&
  before.rail === after.rail &&
  before.matrix.every((/** @type {number} */ value, /** @type {number} */ i) => value === after.matrix[i]);

/**
 * The placed tables of the room the player stands in. The host answers for the interior: `room` the one the player is
 * in, `decor` its placed pieces and a stamp that changes with them, `origin` where its frame stands in the world,
 * `seats` a table's free seats, `seatedAt` the table the player sits at; `forget` lets go of one that moved or went.
 * @param {{ room: () => { tables: any[] } | null, decor: { live: () => any[], stamp: () => number },
 *   origin: () => number[], seats: (table: number) => any[], seatedAt: () => number | null, sit: (table: number) => void,
 *   stand: () => void, forget: (table: number) => void, decorating: () => boolean, say: (text: string) => void }} host
 */
export function createHomeCardTables(host) {
  /** @type {{ tables: any[] } | null} */
  let syncedRoom = null;
  let syncedStamp = -1;

  /** The room's list told of the pieces that stand now. Whoever sits at a table that moved or went stands up first.
   *  @param {{ tables: any[] }} room */
  function sync(room) {
    const pieces = host.decor.live().filter((piece) => isHomeCardTable(piece) && !homeTableFault(piece));
    const places = homeTablePlaces(pieces.map((piece) => piece.id));
    /** @type {Map<number, any>} */
    const standing = new Map();
    for (const piece of pieces) {
      const place = places.get(piece.id);
      if (place !== undefined) standing.set(place, homeTableOf(piece, host.origin()));
    }
    for (let place = FIRST_HOME_TABLE; place < HOLDEM_TABLES_MAX; place++) {
      const before = room.tables[place];
      const after = standing.get(place);
      if (before && after && sameTable(before, after)) {
        if (host.seatedAt() !== place) before.seats = null; // the floor round it may have changed: asked again
        continue;
      }
      if (before) {
        if (host.seatedAt() === place) host.stand();
        host.forget(place);
        delete room.tables[place];
      }
      if (after) room.tables[place] = after;
    }
  }

  /** The frame's turn: the list kept true, and nobody left seated while the room is being decorated. */
  function frame() {
    const room = host.room();
    if (!room) {
      syncedRoom = null;
      return;
    }
    if (isHomeTable(host.seatedAt()) && host.decorating()) host.stand();
    const stamp = host.decor.stamp();
    if (room === syncedRoom && stamp === syncedStamp) return;
    sync(room);
    syncedRoom = room;
    syncedStamp = stamp;
  }

  /** A placed piece pressed: a card table seats the player, or says why it cannot. Answers whether it was one.
   *  @param {any} piece */
  function press(piece) {
    if (!isHomeCardTable(piece)) return false;
    frame();
    const table = host.room()?.tables.findIndex((standing) => standing?.pieceId === piece.id) ?? -1;
    const refusal =
      homeTableFault(piece) ??
      (table < 0 ? 'crowded' : host.seats(table).length ? null : 'noRoom');
    if (refusal) host.say(REFUSALS[refusal]());
    else host.sit(table);
    return true;
  }

  return {
    frame,
    press,
    /** A pressed table's name on its plaque, or null for any other piece. @param {any} piece */
    title: (piece) => (isHomeCardTable(piece) ? HOME_CARD_TABLE_ENTRY.name : null),
  };
}
