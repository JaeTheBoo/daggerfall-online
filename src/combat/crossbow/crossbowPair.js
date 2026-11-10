// One crossbow or a pair: a machine a hand (combat/crossbow/crossbowMachine.js), so the second crossbow looses while the
// first is still mid-shot, and the rule for which one a pull fires. The game fires every crossbow on it
// (combat/playerWeapon.js `crossbows`).

import { createCrossbowMachine } from './crossbowMachine.js';
import { CROSSBOW_FEEL } from './crossbowFeel.js';
import { HANDS_MODE, strikeHandOf, otherHand } from '../twoHands/handsLaw.js';

/** How the trigger is pulled with a crossbow in each hand. */
export const PAIR_TRIGGER = Object.freeze({
  /** One crossbow, DFU's one used hand. */
  Single: 'single',
  /** The game's flurry (strikeHandOf): the lead opens, a pull inside FLURRY_WINDOW of the last shot is the other hand's. */
  Alternate: 'alternate',
  /** Both on one pull. */
  Volley: 'volley',
  /** Each hand its own button: the left mouse button the right hand, the right button the left. */
  PerHand: 'perHand',
});

/**
 * THE PAIR. Alternate RUNS the game's flurry law (handsLaw.strikeHandOf, the one the dual wielder's swords obey): the
 * lead opens, and a pull while the last shot is still in flight or inside FLURRY_WINDOW of it ending is the other
 * hand's. ONE DEPARTURE: a sword can always swing, a crossbow mid-reload cannot loose, so when the hand the law names is
 * not loaded the pull falls to the other hand if it is.
 *
 * `t` is the pair's own clock (seconds), advanced by `step`; `sinceLast` is 0 while a shot's frames still play (the
 * hand is mid-blow, the flurry's case) and the seconds since they ended after.
 */
export function createCrossbowPair({
  trigger = PAIR_TRIGGER.Alternate,
  lead = 'R',
  fps,
  cooldownMs,
  hitFrame,
  frames = CROSSBOW_FEEL.frames,
} = {}) {
  const opts = { fps, cooldownMs, hitFrame, frames };
  const pair = {
    trigger,
    lead,
    R: createCrossbowMachine(opts),
    L: createCrossbowMachine(opts),
    t: 0,
    last: null,
    lastEnd: -Infinity,
    /** The hands in the order they fired, most recent last - the draw order (the striking hand is drawn over the other). */
    order: ['L', 'R'],
    lastShot: null,
  };
  const loaded = (h) => pair[h].state === 'Idle';
  const sinceLast = () => (pair.last && pair[pair.last].state === 'Firing' ? 0 : pair.t - pair.lastEnd);
  const shoot = (h, info) => {
    if (!pair[h].fire()) return false;
    pair.last = h;
    pair.order = [otherHand(h), h];
    pair.lastShot = { hand: h, ...info };
    return true;
  };
  /** The hands that would fire on a pull of `button` (0 left mouse, 2 right), as the law answers - before the loaded
   *  check. */
  pair.pick = (button = 0) => {
    if (pair.trigger === PAIR_TRIGGER.Single) return [pair.lead];
    if (pair.trigger === PAIR_TRIGGER.Volley) return [pair.lead, otherHand(pair.lead)];
    if (pair.trigger === PAIR_TRIGGER.PerHand) return [button === 2 ? 'L' : 'R'];
    return [strikeHandOf({ mode: HANDS_MODE.Dual, lead: pair.lead, last: pair.last, sinceLast: sinceLast() }).hand];
  };
  /** A pull of the trigger. Answers the hands that fired. */
  pair.pull = (button = 0) => {
    const fired = [];
    if (pair.trigger === PAIR_TRIGGER.Alternate) {
      const s = strikeHandOf({ mode: HANDS_MODE.Dual, lead: pair.lead, last: pair.last, sinceLast: sinceLast() });
      // the departure: the named hand is reloading, the other is loaded
      const h = loaded(s.hand) ? s.hand : loaded(otherHand(s.hand)) ? otherHand(s.hand) : null;
      if (h && shoot(h, { off: h !== pair.lead, flurry: s.flurry })) fired.push(h);
      return fired;
    }
    for (const h of pair.pick(button)) if (shoot(h, { off: h !== pair.lead, flurry: false })) fired.push(h);
    return fired;
  };
  /** One named hand, if it is loaded - a technique is the lead hand's (combat/techniques.js). Answers the hands that
   *  fired. */
  pair.fireHand = (h) => (loaded(h) && shoot(h, { off: h !== pair.lead, flurry: false }) ? [h] : []);
  /** Both machines, one clock. Answers each hand's event ('hit', 'ready' or null) and records when a shot's frames
   *  end. */
  pair.step = (dt) => {
    pair.t += dt;
    const out = {};
    for (const h of ['R', 'L']) {
      const wasFiring = pair[h].state === 'Firing';
      out[h] = pair[h].step(dt);
      if (wasFiring && pair[h].state !== 'Firing' && pair.last === h) pair.lastEnd = pair.t;
    }
    return out;
  };
  /** The hands drawn: one in Single, both otherwise. */
  pair.hands = () => (pair.trigger === PAIR_TRIGGER.Single ? [pair.lead] : ['R', 'L']);
  return pair;
}
