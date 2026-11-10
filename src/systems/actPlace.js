// @ts-check
// Where an act with a place is asked (net/realm/actKinds.js SEAT_OF), as its rule reads it. Through a home the act
// carries the seat the home read (`a.at`), and the judge answers what stands there from the game's files
// (game-server/src/judgePlaces.js sets the reader). The page's own run carries no seat: its rule reads no place, since
// the page stands where it stands, and the judge's run is the one that counts.

/** @type {((room: string) => ActPlace | null) | null} */ let reader = null;

/**
 * A place as a rule reads it: `kind` the seat's room kind, `regionIndex` 0..70 (past the Bay too), `mapPixel` the
 * world's pixel, `mapId` MAPS.BSA's id, `building` the seat's own as the files say, an unnamed quality or guild null.
 * @typedef {{ room: string, kind: 'town' | 'interior' | 'dungeon' | 'world', regionIndex: number,
 *   mapPixel: { x: number, y: number } | null, mapId: number | null, locationType?: number | null, name?: string | null,
 *   building?: { type: number, quality: number | null, factionId: number | null, beds?: number } | null }} ActPlace
 */

/** The judge's door: the reader of a seat's place, or null for none. @param {((room: string) => ActPlace | null) | null} fn */
export function setActPlaces(fn) {
  reader = typeof fn === 'function' ? fn : null;
}

/** Whether act `a` carries a seat: the home's word, so the rule checks the place it names. @param {any} a */
export const actSeated = (a) => typeof a?.at === 'string' && a.at.length > 0;

/**
 * The place act `a` is asked at: null when it carries no seat (the page's own run), `false` when it carries one no
 * reader can place (the rule refuses it), else the place. @param {any} a @returns {ActPlace | null | false}
 */
export function actPlaceOf(a) {
  if (!actSeated(a)) return null;
  try {
    return reader?.(a.at) ?? false;
  } catch {
    return false;
  }
}
