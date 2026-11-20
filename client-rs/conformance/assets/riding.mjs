// The riding sprite's trot and sound (dfo_fpview::riding) against src/systems/riding.js: a scripted ride - mount,
// trot, walk, gallop, stop, leave the saddle - on a seeded roll, every frame's answer, and some screen rects. Read
// by crates/dfo-fpview/tests/riding.rs.
import { RidingAnimator, ridingRect } from '../../../src/systems/riding.js';

function mulberry32(a) {
  return () => {
    a |= 0;
    a = (a + 0x6d2b79f5) | 0;
    let t = Math.imul(a ^ (a >>> 15), 1 | a);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
}

export const MODES = ['Foot', 'Horse', 'Cart', 'Ship', 'Dragon'];
export function input(i) {
  return {
    mode: MODES[[1, 1, 1, 2, 1, 0, 4][Math.floor(i / 60) % 7]],
    standingStill: i % 47 < 6,
    grounded: i % 89 !== 3,
    paused: i % 131 === 7,
    movingLessThanHalfSpeed: Math.floor(i / 23) % 3 === 0,
    running: i % 5 === 0,
    walking: Math.floor(i / 37) % 4 === 1,
    soundVolume: (i % 10) / 9,
  };
}

export default function riding() {
  const rolls = mulberry32(5);
  const a = new RidingAnimator();
  const frames = [];
  for (let i = 0; i < 900; i++) {
    if (i % 300 === 0) a.mount(i % 600 ? 'Cart' : 'Horse', { rolls });
    frames.push(a.update([0.016, 0.05, 0.13, 0.3][i % 4], { ...input(i), rolls }));
  }
  const rects = [[[640, 400], [320, 88], 0], [[1920, 1080], [301, 70], 46.5]].map(([c, art, hud]) => [c, art, hud, ridingRect({ width: c[0], height: c[1] }, { width: art[0], height: art[1] }, hud)]);
  return { frames, rects };
}
