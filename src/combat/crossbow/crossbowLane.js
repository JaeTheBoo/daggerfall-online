// THE CROSSBOW LANE: one crossbow or a pair on the screen, as the rig wires them. The machines are the player weapon's
// (combat/playerWeapon.js `crossbows`, one machine a crossbow); each hand's frame is combat/crossbow/crossbowHands.js.
// This holds each hand's frame state for the rig and says what the game holds - the player's speed, motion, look and
// cursor, the holster, the handedness, the player's own Offset and Bob switches (HOST-SPLIT: the module the rig wires,
// never grown into the rig).

import {
  CROSSBOW_HANDS,
  CROSSBOW_PANEL,
  createCrossbowHands,
  crossbowHandFired,
  crossbowHandsStep,
  crossbowReloadVoice,
  crossbowHandRect,
  crossbowDrawOrder,
  crossbowPanelSettings,
} from './crossbowHands.js';
import { crossbowMotion } from './crossbowRig.js';
import { handOnLeft } from '../twoHands/handsLaw.js';

/** Is hand `h` drawn on the screen's left: a pair's left hand (a left-handed player's pair is the mirror - handsLaw.js
 *  handOnLeft); one crossbow, where DFU draws the one weapon in use - the Handedness setting's side, whichever hand
 *  holds it. A blade-and-crossbow pair's crossbow is a hand of a pair (`inPair`, combat/playerWeapon.js _crossbowsFor),
 *  drawn on its own hand's side, the blade on the other. */
const flipFor = (crossbows, h, leftHanded) =>
  crossbows.hands().length === 2 || crossbows.inPair ? handOnLeft(h, leftHanded) : leftHanded;

export function createCrossbowLane() {
  const hands = createCrossbowHands();
  let of = null;
  const shots = { R: 0, L: 0 };
  const lane = {
    hands,
    /** Is hand `h` of these crossbows drawn on the screen's left (flipFor, above). */
    flipOf: (crossbows, h, leftHanded = false) => flipFor(crossbows, h, leftHanded),
    /** The crossbows that loosed since the last frame - each machine's own count of its shots - each punched at the
     *  row's kick. */
    fired(crossbows, feel) {
      if (of !== crossbows) {
        of = crossbows;
        shots.R = 0;
        shots.L = 0;
      } // a new pair's machines start at no shots - one pulled before its first frame still sounds
      const out = [];
      for (const h of CROSSBOW_HANDS) {
        if (crossbows[h].shots === shots[h]) continue;
        shots[h] = crossbows[h].shots;
        crossbowHandFired(hands, h, feel.kick);
        out.push(h);
      }
      return out;
    },
    /** One frame of the hands (crossbowHandsStep) - `frame` the rig's screen, motion and look. */
    step(
      dt,
      crossbows,
      { feel, switches = null, frame = null, leftHanded = false, sheathed = false, liveSpeed = 50, cursorActive = false, lowered = () => false },
    ) {
      crossbowHandsStep(hands, dt, {
        lowered, // the other hand strikes - a blade's blow, a spell's cast - so this crossbow lowers (its guard)
        machines: crossbows,
        drawn: crossbows.hands(),
        spring: feel,
        settings: crossbowPanelSettings(CROSSBOW_PANEL, switches), // the crossbow's own bob and slide
        screenRect: { width: frame?.width ?? 320, height: frame?.height ?? 200 },
        motion: frame?.motion ?? crossbowMotion({}),
        look: frame?.look ?? [0, 0],
        liveSpeed,
        cursorActive,
        hiddenTarget: feel.hiddenTarget,
        away: sheathed,
        awayTarget: feel.sheathTarget,
        flipOf: (h) => flipFor(crossbows, h, leftHanded),
      });
    },
    /** Each crossbow's reload, its two sounds (crossbowReloadVoice). */
    voice(crossbows, feel, play) {
      crossbowReloadVoice(hands, crossbows, feel.reloadMs, play);
    },
    /** The art a hand is drawn from: a pair's own (each in its own half) when it is a hand of a pair, else the one
     *  crossbow's. */
    artOf: (crossbows, art) => ((crossbows.hands().length === 2 || crossbows.inPair) && art?.pair ? art.pair : art),
    /** Where hand `h` is drawn (crossbowHandRect), at the art's pose. */
    rect(crossbows, h, art, canvas, leftHanded = false) {
      return crossbowHandRect(hands, h, {
        canvasW: canvas.width,
        canvasH: canvas.height,
        anchor: art.anchor,
        union: art.unionBox,
        widthPct: art.pose.widthPct,
        offset: art.pose.offset ?? 0,
        raise: art.pose.raise,
        heightPx: art.anchor.h,
        flip: flipFor(crossbows, h, leftHanded),
      });
    },
    /** The hands drawn, in the pair's order: the hand that fired last over the other. */
    order: (crossbows) => crossbowDrawOrder(crossbows.order, crossbows.hands()),
    /** Is a drawn crossbow still on screen while they are put away - the Offset module easing it off the bottom. */
    sliding: (crossbows, feel) =>
      crossbows.hands().some((h) => Math.abs(hands[h].rig.offsetCurrent[1]) < Math.abs(feel.sheathTarget[1]) - 1e-3),
  };
  return lane;
}
