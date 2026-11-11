// @ts-check
// The bard's instruments played on a forged class body (tools/sprite-forge/playing.py `PLAY`): each class look composed
// in the four playing animations, the instrument in its hands and no weapon, in an archive of its own beside the class
// archive's. Five records an instrument, one a view, front to back, in the instruments' order; four frames each. A look
// plays an instrument only where every piece it wears is drawn in that animation, so nobody plays half dressed.
import { INSTRUMENT_KINDS } from '../instruments/instrumentIds.js';
import { forgeView } from './forgeMoves.js';

/** The base of the playing archives: class archive `a`'s is this plus `a`. A literal, for the registry's sweep. */
export const FORGE_PLAYING_ARCHIVE = 60416;
/** The last of the playing archives. */
export const FORGE_PLAYING_LAST = FORGE_PLAYING_ARCHIVE + 511;
/** The views an instrument is drawn in, front to back: its records. */
export const PLAYING_VIEWS = 5;
/** The staff's spark rides in a staff look's gear (layers.py), and goes with the staff, so it is never worn playing. */
const STAFF_SPARK = 'spark';

/** The playing animation of instrument `kind`. */
export const playingAnim = (/** @type {string} */ kind) => `play_${kind}`;
/** The instrument held in animation `anim`, a layer of its own, or null for an animation that plays none. */
export const playingLayerOf = (/** @type {string} */ anim) => {
  const kind = typeof anim === 'string' && anim.startsWith('play_') ? anim.slice('play_'.length) : null;
  return kind && INSTRUMENT_KINDS.includes(kind) ? kind : null;
};

/** Class archive `archive`'s playing archive, or null for an archive it cannot hold (past TEXTURE.511). */
export const forgePlayingArchive = (/** @type {number} */ archive) =>
  Number.isInteger(archive) && archive > 0 && archive <= 511 ? FORGE_PLAYING_ARCHIVE + archive : null;
export const isForgePlayingArchive = (/** @type {number} */ archive) =>
  archive > FORGE_PLAYING_ARCHIVE && archive <= FORGE_PLAYING_LAST;

/** The record of instrument `kind` seen from MobileUnit's `orientation`, and whether it is drawn mirrored; null for no
 *  such instrument. */
export function forgePlayingView(/** @type {string} */ kind, orientation = 0) {
  const order = INSTRUMENT_KINDS.indexOf(kind);
  if (order < 0) return null;
  const { view, flip } = forgeView(orientation);
  return { record: order * PLAYING_VIEWS + view, flip };
}

/** Whether look `look` can play `anim`: its body draws the instrument there, and every piece it wears. */
export function lookPlays(/** @type {any} */ look, /** @type {string} */ anim, /** @type {any} */ looks) {
  const drawn = looks?.bodies?.[look?.body]?.layers ?? {};
  const kind = playingLayerOf(anim);
  if (!kind || !drawn[kind]?.includes(anim) || !drawn.body?.includes(anim)) return false;
  return (look.gear ?? []).every((/** @type {string} */ piece) => piece === STAFF_SPARK || drawn[piece]?.includes(anim));
}

/** Whether `worn` (the studio's pictures - studioArt.js studioPaints) holds class archive `archive` playing `kind`: its
 *  front view's first frame. @param {ReadonlyArray<{archive: number, record: number}>} worn */
export function hasForgePlaying(/** @type {number} */ archive, /** @type {string} */ kind, worn) {
  const own = forgePlayingArchive(archive);
  const at = forgePlayingView(kind, 0);
  return own != null && at != null && (worn ?? []).some((e) => e.archive === own && e.record === at.record);
}
