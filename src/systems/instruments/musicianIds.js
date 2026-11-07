// @ts-check
// Daggerfall's musicians and the minstrel's instrument, the numbers alone: a leaf the character and sprite code asks
// without the songs' engine (npcMusicians.js plays them). TEXTURE.182 pictures each instrument's musician: the lutist,
// the flutist, the flute player (the green-clad piper) and the drummer with the tambourine.
import { INSTRUMENT_KINDS } from './instrumentIds.js';

/** Each instrument's musician in TEXTURE.182: [archive, record]. */
export const MUSICIAN_FLATS = Object.freeze({
  lute: Object.freeze([182, 51]),
  flute: Object.freeze([182, 50]),
  recorder: Object.freeze([182, 37]),
  tambourine: Object.freeze([182, 52]),
});

/** A stable 32-bit hash of a string (FNV-1a). */
export function nameHash(/** @type {string} */ s) {
  let h = 0x811c9dc5;
  for (let i = 0; i < s.length; i++) h = Math.imul(h ^ s.charCodeAt(i), 0x01000193) >>> 0;
  return h >>> 0;
}

/** The instrument a flat plays, or null for one that is no musician. */
export function musicianKindOf(/** @type {number} */ archive, /** @type {number} */ record) {
  for (const kind of INSTRUMENT_KINDS) {
    const f = MUSICIAN_FLATS[/** @type {keyof typeof MUSICIAN_FLATS} */ (kind)];
    if (f[0] === archive && f[1] === record) return kind;
  }
  return null;
}
/** Whether a flat is one of the musicians (a Morrowind body never dresses one: its instrument is the picture). */
export const isMusicianFlat = (/** @type {number} */ archive, /** @type {number} */ record) => musicianKindOf(archive, record) != null;

/** A minstrel's instrument, seeded by its name: the same for every player. */
export const minstrelKindOf = (/** @type {{ id: string }} */ res) => INSTRUMENT_KINDS[nameHash(`${res.id}:instrument`) % INSTRUMENT_KINDS.length];
/** The flat a playing minstrel stands as: Daggerfall's musician of its instrument. */
export function minstrelFlatOf(/** @type {{ id: string }} */ res) {
  const f = MUSICIAN_FLATS[/** @type {keyof typeof MUSICIAN_FLATS} */ (minstrelKindOf(res))];
  return { archive: f[0], record: f[1] };
}
