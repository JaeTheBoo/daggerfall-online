// @ts-check
// A building's room is measured before anyone is stood in it: its floor walked out from the way in, a body's step at a
// time, a tenth of a second and more for a tavern. Done in the frame the player came in, that frame froze. So the
// measure is taken a slice a frame, and the people come in once it is done. While the frame's rates are off it is taken
// at once, as a tool and a test read it.
import { FRAME_RATES } from '../../systems/frameRates.js';

/** The most of one frame the measure of a room takes (ms): the room is known within a second, at a steady picture. */
export const ROOM_SLICE_MS = 8;

/**
 * The measure of the one room the player is in. `Room` is whatever its steps answer.
 * @template Room
 * @param {{ now?: () => number }} [clock] the clock, in ms
 */
export function createRoomMeasure({ now = () => performance.now() } = {}) {
  /** @type {{ key: number, collider: any, steps: Iterator<any, Room> } | null} */
  let underWay = null;
  return {
    /** Whether a measure is under way. */
    get underWay() {
      return underWay !== null;
    },
    /** Whether the measure under way is this building's, by this visit's collider: a building left and entered again has
     *  a new one.
     *  @param {number} key @param {any} collider */
    isOf: (key, collider) => underWay !== null && underWay.key === key && underWay.collider === collider,
    /** Begin a room's measure, in place of any other.
     *  @param {number} key @param {any} collider @param {Iterator<any, Room>} steps */
    begin(key, collider, steps) {
      underWay = { key, collider, steps };
    },
    /** Take this frame's slice. A step that throws ends the measure, so the next frame begins it again.
     *  @returns {Room | null} the room once it is measured, null until then */
    advance() {
      if (!underWay) return null;
      const { steps } = underWay;
      const until = FRAME_RATES.on ? now() + ROOM_SLICE_MS : Infinity;
      let step;
      try {
        do step = steps.next();
        while (!step.done && now() < until);
      } catch (error) {
        underWay = null;
        throw error;
      }
      if (!step.done) return null;
      underWay = null;
      return step.value;
    },
    /** Let the measure go: the player left, or the room is loading. */
    forget() {
      underWay = null;
    },
  };
}
