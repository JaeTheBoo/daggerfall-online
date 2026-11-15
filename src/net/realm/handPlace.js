// @ts-check
// Where a character put things down for others, as its home read the seat the relay told: a hand-over stands in a
// place. The giver's home keeps the rooms its character put a piece or gold down in, and gives up what another home
// asks only to a taker whose own seat, its home's word and never the page's, stands in one of them.

/** The most rooms a home keeps of where its character put things down. */
export const HAND_PLACES_MAX = 8;
/** The longest room key kept. */
const ROOM_MAX = 160;
const ROOM_RE = /^[a-z]+:[^\u0000-\u001f]+$/;

/** A room key as a hand place, or null. @param {unknown} v */
const roomOf = (v) => (typeof v === 'string' && v.length <= ROOM_MAX && ROOM_RE.test(v) ? v : null);

/** `v` as the rooms a character put things down in, newest last, or null for none. @param {unknown} v @returns {string[] | null} */
export function handPlacesOf(v) {
  if (!Array.isArray(v)) return null;
  const out = [...new Set(v.map(roomOf).filter((r) => r !== null))].slice(-HAND_PLACES_MAX);
  return out.length ? /** @type {string[]} */ (out) : null;
}

/** The rooms with `room` put down in, newest last; a room already there moves to the end. @param {unknown} places @param {unknown} room */
export function handPlaced(places, room) {
  const r = roomOf(room);
  const was = handPlacesOf(places) ?? [];
  if (!r) return was.length ? was : null;
  return handPlacesOf([...was.filter((x) => x !== r), r]);
}

/**
 * Why a taker's home may not be given what this character put down, or null where it may: the taker's seat `at`,
 * its own home's word, stands in a room this character put something down in. `none` where the taker's home told no
 * seat, `place` where it sits somewhere else. @param {unknown} places @param {unknown} at
 */
export function handPlaceRefused(places, at) {
  const r = roomOf(at);
  if (!r) return 'none';
  return (handPlacesOf(places) ?? []).includes(r) ? null : 'place';
}
