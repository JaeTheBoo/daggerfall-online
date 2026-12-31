// @ts-check
// How big a body is drawn while Giant Form takes hold of it, lasts, and lets go of it. It grows in a few steps, as the
// game's own pictures move. One's own body has one of these for every scene, and each drawn body of another player its own.
import { GEM_EFFECTS } from './effectNumbers.js';

/** How many times its size a giant is drawn. */
export const GIANT_SCALE = 1 + GEM_EFFECTS.giantForm.height / 100;
/** How long a body takes to grow, or to shrink again, in seconds, and in how many steps. */
const GROWS_S = 0.5;
const STEPS = 6;

/** The size of one body. */
export class GiantSize {
  /** How far it has grown, from 0 to 1. */
  share = 0;

  /** Lets time pass. Answers how many times its size the body is drawn now. @param {boolean} isGiant @param {number} dt */
  step(isGiant, dt) {
    this.share = Math.max(0, Math.min(1, this.share + ((isGiant ? 1 : -1) * dt) / GROWS_S));
    return this.times;
  }

  /** How many times its size the body is drawn. */
  get times() {
    return 1 + ((GIANT_SCALE - 1) * Math.round(this.share * STEPS)) / STEPS;
  }
}

/** The player's own body. */
export const ownGiant = new GiantSize();
