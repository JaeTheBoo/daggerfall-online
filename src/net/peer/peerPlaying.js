// @ts-check
// Another player with an instrument up, drawn holding it. A peer drawn as a forged class sprite (remotePlayers.js
// _syncMobilePeer) stands in its class's playing archive (systems/studioArt/forgePlaying.js) while it stands still with
// its instrument up: the instrument in its hands, no weapon. A song's player strums through the four frames; a free
// note is one stroke through them; otherwise the first frame holds. A walk, a seat, a ride or an act is drawn as before.
// The class sprite stands until the playing archive has loaded, so a peer is never drawn from an archive with nothing
// in it. remotePlayers wires it: one call a peer drawn.
import { INSTRUMENT_KINDS } from '../../systems/instruments/instrumentIds.js';
import { forgePlayingArchive, forgePlayingView, hasForgePlaying } from '../../systems/studioArt/forgePlaying.js';
import { studioPaints } from '../../systems/studioArt/studioArt.js';

/** The frames of a playing animation (playing.py `PLAY`), and how fast they go, frames a second. */
export const PLAYING_FRAMES = 4;
export const PEER_STRUM_FPS = 8;

/** The frame of a playing animation at `nowMs`: a song strummed round, a free note's one stroke, else the first. Pure. */
export function playingFrame(/** @type {boolean} */ song, /** @type {number} */ struckMs, /** @type {number} */ nowMs) {
  const step = 1000 / PEER_STRUM_FPS;
  if (song) return Math.floor(nowMs / step) % PLAYING_FRAMES;
  const since = nowMs - struckMs;
  return since >= 0 && since < PLAYING_FRAMES * step ? (Math.floor(since / step) + 1) % PLAYING_FRAMES : 0;
}

/**
 * The playing pictures of the peers. `frameOf(classArchive, shown, orientation, struckMs, nowMs)` answers the picture
 * a peer standing with its instrument up is drawn as - `{ archive, tex, record, frame, flip }` - or null where it is
 * drawn as its class sprite: no instrument up, a class the forge has not drawn playing that instrument, or its archive
 * still loading.
 * @param {{ getTexture: (archive: number) => any, paints?: () => ReadonlyArray<{archive: number, record: number}> }} o
 */
export function createPeerPlaying({ getTexture, paints = studioPaints }) {
  /** @type {Map<number, any>} each playing archive's texture once it has loaded, `null` while it loads or failed */
  const textures = new Map();
  const loaded = (/** @type {number} */ archive) => {
    if (!textures.has(archive)) {
      textures.set(archive, null);
      Promise.resolve()
        .then(() => getTexture(archive))
        .then((tex) => { if (tex) textures.set(archive, tex); })
        .catch(() => {});
    }
    return textures.get(archive);
  };
  return {
    frameOf(/** @type {number} */ classArchive, /** @type {any} */ shown, /** @type {number} */ orientation, /** @type {number} */ struckMs, /** @type {number} */ nowMs) {
      const kind = INSTRUMENT_KINDS[(shown?.ik | 0) - 1];
      const archive = forgePlayingArchive(classArchive);
      if (!kind || archive == null || !hasForgePlaying(classArchive, kind, paints())) return null;
      const tex = loaded(archive);
      const at = tex ? forgePlayingView(kind, orientation) : null;
      if (!at) return null;
      return { archive, tex, record: at.record, frame: playingFrame(shown.ps >= 1, struckMs, nowMs), flip: at.flip };
    },
  };
}
