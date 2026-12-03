// The fatigue a seat's body owes by the game's own band, from its replayed steps (shadow.js, through seatEvents.js
// tallyMotion). DFU PlayerEntity.cs charges each game minute: ClimbingFatigueLoss, RunningFatigueLoss,
// SwimmingFatigueLoss on a failed roll, else DefaultFatigueLoss, and JumpingFatigueLoss a jump; the page charges none
// standing still on the ground (systems/worldTick.js) and scales each by its multiplier and FATIGUE_DRAIN_SCALE. The
// server does not know where the page's minute falls, so it owes the least the band charges: in any stretch of unbroken
// motion as long as a minute, at least one minute ends; a climb or a swim owes as a walk does.
import { FATIGUE_LOSS, FATIGUE_DRAIN_SCALE } from '../../src/systems/statMods.js';
import { CLASSIC_MINUTES_PER_SECOND } from '../../src/systems/worldTick.js';

/** A game minute in seconds, as the page's band counts it. */
const MINUTE_S = 1 / CLASSIC_MINUTES_PER_SECOND;

/** The room that counts each seat's pools (seatVitals.js join). @type {WeakMap<object, { exerted: Function }>} */
export const poolRooms = new WeakMap();

/** One replayed step of `dt` seconds of the seat's body `m`, told to the room that counts its pools. */
export function exerted(/** @type {any} */ seat, /** @type {any} */ m, /** @type {number} */ dt) {
  poolRooms.get(seat)?.exerted(seat, m, dt);
}

/** A count's clocks of unbroken motion and unbroken running, in seconds. */
export const exertion = () => ({ moveS: 0, runS: 0 });

/**
 * The fatigue one step owes at the multiplier `mult`, each charge cut to whole points as the page's are: a jump's, a
 * walk's for each minute of unbroken motion, and a run's more for each minute of unbroken running. The flags are the
 * motor's own, as the page's band reads them (scenes/dungeon.js reportActivity).
 */
export function stepDue(/** @type {{ moveS: number, runS: number }} */ x, /** @type {any} */ m, /** @type {number} */ dt, /** @type {number} */ mult) {
  if (!(dt > 0)) return 0;
  const at = (/** @type {number} */ loss) => Math.trunc(loss * mult * FATIGUE_DRAIN_SCALE);
  let due = m.jumped ? at(FATIGUE_LOSS.Jumping) : 0;
  const moving = !m.standing || !!m.swimming;
  const running = !!m.isRunning && !m.standing && !m.climb?.isClimbing;
  const walked = moving ? Math.floor((x.moveS + dt) / MINUTE_S) - Math.floor(x.moveS / MINUTE_S) : 0;
  const ran = running ? Math.floor((x.runS + dt) / MINUTE_S) - Math.floor(x.runS / MINUTE_S) : 0;
  x.moveS = moving ? x.moveS + dt : 0;
  x.runS = running ? x.runS + dt : 0;
  return due + walked * at(FATIGUE_LOSS.Default) + ran * (at(FATIGUE_LOSS.Running) - at(FATIGUE_LOSS.Default));
}
