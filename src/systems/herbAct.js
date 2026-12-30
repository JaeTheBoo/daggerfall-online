// @ts-check
// Herbalism's acts, as machines the host feeds a frame at a time: the frame's time, whether Interact is held, the view
// and the player's place. A common herb comes up in HERB_ACT.commonS with no moment. An uncommon or rarer one is the
// steady hand: Interact is held for HERB_ACT.steadyS, and a turn past the window or a step past HERB_ACT.moveM bruises
// it. The window is the band's, a Botanist's wider and the rain's narrower. Letting go, or Esc, cancels with nothing
// lost. Gentle acts finish plain, with no bruise and no clean bonus.
import { HERB_ACT } from '../net/professionLaw.js';
import { firmActMult } from './firmamentLive.js';

/** The shortest angle between two headings, degrees. */
const turnDeg = (a, b) => {
  let d = (a - b) % 360;
  if (d > 180) d -= 360;
  if (d < -180) d += 360;
  return Math.abs(d);
};

/**
 * An herb's act.
 * @param {{ kind: 'hand'|'steady', band?: number, haste?: number, botanist?: boolean, gentle?: boolean, wet?: boolean }} o
 *   `band` how much wider the window is (the attribute band, professionLaw actBand, and the tool's Steady Hand); `haste`
 *   the share of the act the tool's Quick Work saves; `wet` rain or thunder over the patch, which narrows the window
 */
export function createHerbAct({ kind, band = 1, haste = 0, botanist = false, gentle = false, wet = false }) {
  // the Firmament's `act.herbalism` widens the steady hand's window, or a keystone's price narrows it
  const sky = firmActMult('herbalism');
  const window = HERB_ACT.steadyDeg * band * (botanist ? HERB_ACT.botanist : 1) * sky * (wet ? HERB_ACT.wet : 1);
  const length = (kind === 'hand' ? HERB_ACT.commonS : HERB_ACT.steadyS) * (1 - haste);
  const st = {
    kind,
    t: 0,
    length,
    done: false,
    cancelled: false,
    bruised: false,
    window,
    gentle,
    /** the steady hand's start: the view and the place it measures from */
    from: /** @type {{ yaw: number, pitch: number, x: number, z: number }|null} */ (null),
  };

  return {
    state: st,
    /** How far the act has come, 0 to 1. */
    get progress() {
      return Math.min(1, st.t / st.length);
    },
    /**
     * One frame. `held` - Interact held; `view` - `{ yaw, pitch }` in degrees and `pos` - `{ x, z }` in metres, for
     * the steady hand. Answers the act's state.
     * @param {number} dt seconds
     * @param {{ held?: boolean, view?: { yaw: number, pitch: number }, pos?: { x: number, z: number } }} input
     */
    tick(dt, { held = true, view = { yaw: 0, pitch: 0 }, pos = { x: 0, z: 0 } } = {}) {
      if (st.done || st.cancelled) return st;
      const step = Math.max(0, Math.min(0.25, Number(dt) || 0));
      if (kind === 'steady') {
        if (!held) {
          st.cancelled = true;
          return st;
        } // let go before the end: nothing lost
        st.from ??= { yaw: view.yaw, pitch: view.pitch, x: pos.x, z: pos.z };
        const turned = Math.max(turnDeg(view.yaw, st.from.yaw), Math.abs(view.pitch - st.from.pitch));
        const moved = Math.hypot(pos.x - st.from.x, pos.z - st.from.z);
        if (!gentle && (turned > st.window || moved > HERB_ACT.moveM)) st.bruised = true;
      }
      st.t += step;
      if (st.t >= st.length) st.done = true;
      return st;
    },
    /** Esc: the act ends with nothing lost. */
    cancel() {
      if (!st.done) st.cancelled = true;
      return st;
    },
    /** The report a finished act's harvest carries (professions.js reads it, bounded): the steady hand's
     *  `{ clean, bruised }`, a hand's plain. Null before the end or after a cancel. */
    report() {
      if (!st.done || st.cancelled) return null;
      if (kind === 'steady') return { clean: !gentle && !st.bruised, bruised: !gentle && st.bruised };
      return { clean: false, bruised: false };
    },
  };
}
