// @ts-check
// Where an act with a place is asked (net/realm/actKinds.js SEAT_OF), as its rule reads it. Through a home the act
// carries the seat the home read (`a.at`), and the judge answers what stands there from the game's files
// (game-server/src/judgePlaces.js sets the reader). The page's own run carries no seat: its rule reads no place, since
// the page stands where it stands, and the judge's run is the one that counts.
import { worldPixelOk, worldRoom } from '../net/wire.js';

/** The answer to an act whose pixel stands outside the road cell the home holds: a code the page asks again on
 *  (actKinds.js ACT_ASK_AGAIN), after it has said its place. */
export const SEAT_TRAILS = 'again';

/**
 * A place as a rule reads it: `kind` the seat's room kind, `regionIndex` 0..70 (past the Bay too), `mapPixel` the
 * world's pixel, `mapId` MAPS.BSA's id, `building` the seat's own as the files say, an unnamed quality or guild null.
 * @typedef {{ room: string, kind: 'town' | 'interior' | 'dungeon' | 'world', regionIndex: number,
 *   mapPixel: { x: number, y: number } | null, mapId: number | null, locationType?: number | null, name?: string | null,
 *   building?: { type: number, quality: number | null, factionId: number | null, beds?: number } | null }} ActPlace
 */

/** @type {((room: string) => ActPlace | null) | null} */ let reader = null;
/** @type {((x: number, y: number) => number | null) | null} */ let regionAtPixel = null;

/**
 * The judge's door: the reader of a seat's place, and the region a map pixel stands in (the maps' politic index, as
 * the page reads its own), or null for none. @param {((room: string) => ActPlace | null) | null} fn
 * @param {((x: number, y: number) => number | null) | null} [regionAt]
 */
export function setActPlaces(fn, regionAt = null) {
  reader = typeof fn === 'function' ? fn : null;
  regionAtPixel = reader && typeof regionAt === 'function' ? regionAt : null;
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

/**
 * The place a street act `a` is asked at (actKinds.js SEAT_OF `street`), as actPlaceOf answers it, but on the road's
 * cell the place under the map pixel the page names (`a.o`), whose region the act reads: a cell spans many places
 * and often more than one region. `false` where that pixel is missing or not in the seated cell, or no reader says
 * its region: the page says its place to the relay and asks again.
 * @param {any} a @returns {ActPlace | null | false}
 */
export function actStreetPlaceOf(a) {
  const place = actPlaceOf(a);
  if (!place || place.kind !== 'world') return place;
  const o = a?.o;
  const pixel = Array.isArray(o) && o.length === 2 && worldPixelOk(o[0]) && worldPixelOk(o[1]) ? { x: o[0], y: o[1] } : null;
  if (!pixel || worldRoom(pixel.x, pixel.y) !== place.room) return false;
  const region = regionAtPixel?.(pixel.x, pixel.y);
  return Number.isSafeInteger(region) ? { ...place, mapPixel: pixel, regionIndex: /** @type {number} */ (region) } : false;
}

/** Whether street act `a` is seated in the road's cell with no pixel of the page's in it (actStreetPlaceOf): the
 *  relay has not heard the page there yet, so its rule answers SEAT_TRAILS. @param {any} a */
export const streetTrails = (a) => /** @type {any} */ (actPlaceOf(a))?.kind === 'world' && !actStreetPlaceOf(a);

/** Whether a place stands in the road's cell `room`: its map pixel is one of the cell's. @param {ActPlace} place @param {string} room */
export const placeInCell = (place, room) => !!place.mapPixel && worldRoom(place.mapPixel.x, place.mapPixel.y) === room;
