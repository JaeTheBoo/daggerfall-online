// @ts-check
// Another player's instrument, heard. Their pose says the instrument up (`ik`), the
// free notes they play (`in`, a count and the last note) and the song they play (`ps`, `pp`, `pt`, `pq` - net/wire.js
// validPose). A free note is played at them the moment its count moves. A song is handed to the songs near me
// (systems/instruments/liveMusic.js), which plays their part from its score on the shared clock, so it keeps the song's
// bars with every other part. The first sight of a peer replays nothing.
import { INSTRUMENT_KINDS } from '../../systems/instruments/instrumentIds.js';
import { SONG_PARTS } from '../../systems/instruments/songScores.js';
import { PERFORM_TS_MOD } from '../../systems/instruments/instrumentPlay.js';
import { setMusicSource, soundLiveNote } from '../../systems/instruments/liveMusic.js';
import { sharedNowMs } from '../sharedClock.js';

/** An instrument is played this far over the feet, m: at the hands. */
export const PEER_INSTRUMENT_HEIGHT_M = 1.2;

/** A song's start said modulo PERFORM_TS_MOD, as a shared time: the one nearest `nowMs`. Pure. */
export function unwrapStart(/** @type {number} */ said, /** @type {number} */ nowMs) {
  const wrap = PERFORM_TS_MOD;
  const start = nowMs - (((nowMs % wrap) + wrap) % wrap) + said;
  return start - nowMs > wrap / 2 ? start - wrap : nowMs - start > wrap / 2 ? start + wrap : start;
}

export class PeerMusic {
  /** @param {{ play?: Function, now?: () => number }} [o] */
  constructor({ play = soundLiveNote, now = sharedNowMs } = {}) {
    this.play = play;
    this.now = now;
    /** @type {Map<string, { in: number }>} */
    this.peers = new Map();
  }

  /** A peer's pose this frame: `feet` in the scene's frame, `heard` whether they are in earshot. */
  update(/** @type {string} */ id, /** @type {any} */ shown, /** @type {number[]} */ feet, heard = true) {
    const kind = INSTRUMENT_KINDS[(shown?.ik | 0) - 1] ?? null;
    const pos = [feet[0], feet[1] + PEER_INSTRUMENT_HEIGHT_M, feet[2]];
    const count = shown?.in | 0;
    const last = this.peers.get(id);
    if (!last) this.peers.set(id, { in: count });
    else if (count !== last.in) {
      last.in = count;
      if (kind && heard && count) this.play(kind, count % 16, pos, 0);
    }
    const part = SONG_PARTS[(shown?.pp | 0) - 1];
    if (kind && part && shown.ps >= 1 && Number.isInteger(shown.pt)) {
      setMusicSource(`peer:${id}`, {
        who: 'peer', song: shown.ps - 1, part, startMs: unwrapStart(shown.pt, this.now()), pos,
        quality: Number.isInteger(shown.pq) ? shown.pq / 100 : 1,
      });
    } else setMusicSource(`peer:${id}`, null);
  }

  /** A peer gone: their song goes with them. */
  forget(/** @type {string} */ id) {
    this.peers.delete(id);
    setMusicSource(`peer:${id}`, null);
  }
}
