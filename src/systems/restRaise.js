// @ts-check
// When a rest raises a skill that has earned its rise: the one answer the Skills ready tile (ui/hud/hudAdvance.js) and
// the Stats page's line under each skill (ui/enhanced/enhancedMenu.js skillTickText) share, so the two never disagree.
// A rest runs the raise pass once two waits are over: the six hours on the character's clock (advancement.js
// skillCheckWait) and, for a character its home plays, the home's raise wait (heldWaits.js). Online a rest that
// sleeps a night moves both clocks eight hours, past both waits, so an open night is enough. Offline there is no night
// to ask, and the character's clock alone decides.
import { countReadyToImprove } from './advancement.js';
import { heldWaitMs } from './heldWaits.js';
import { nightOpen, nightRealMinutesLeft } from './rest/restAct.js';
import { ownMinutes, sharedClockOn } from './worldTick.js';

const MILLISECONDS_PER_MINUTE = 60_000;

/** Whether a rest now sleeps a night online, which passes both raise waits. Never offline.
 *  @param {any} entity @param {number | null} [ownNow] the character's clock */
export const restSleepsNight = (entity, ownNow = ownMinutes()) => sharedClockOn() && nightOpen(entity, ownNow);

/** The real minutes before a rest raises a ready skill while only the home's raise wait holds it: the sooner of that
 *  wait's end and the next night. 0 when the home's wait is over or a night is open now.
 *  @param {any} entity @param {number | null} [ownNow] the character's clock */
export function homeRaiseWaitMinutes(entity, ownNow = ownMinutes()) {
  const homeMinutes = Math.ceil(heldWaitMs('raise') / MILLISECONDS_PER_MINUTE);
  if (homeMinutes <= 0 || restSleepsNight(entity, ownNow)) return 0;
  const nightMinutes = nightRealMinutesLeft(entity, ownNow);
  return Math.max(1, nightMinutes > 0 ? Math.min(homeMinutes, nightMinutes) : homeMinutes);
}

/** How many skills a rest now raises, building nothing: the Skills ready tile's count.
 *  @param {any} entity @param {number | null} [ownNow] the character's clock */
export const skillsRestRaises = (entity, ownNow = ownMinutes()) =>
  countReadyToImprove(entity, { now: ownNow, night: restSleepsNight(entity, ownNow) });

/**
 * A skill's reading (advancement.js skillAdvanceProgress) with what a rest does about it. `byNight`: a wait holds the
 * raise, and a rest now passes it by sleeping a night, so only a rest raises it. `homeWait`: the real minutes the
 * home's raise wait still holds it (homeRaiseWaitMinutes).
 * @template {{ wait: number }} Reading
 * @param {Reading} reading @param {any} entity @param {number | null} [ownNow] the character's clock
 */
export function withRestRaise(reading, entity, ownNow = ownMinutes()) {
  const night = restSleepsNight(entity, ownNow);
  const waitHolds = reading.wait > 0 || heldWaitMs('raise') > 0;
  return { ...reading, byNight: night && waitHolds, homeWait: homeRaiseWaitMinutes(entity, ownNow) };
}
