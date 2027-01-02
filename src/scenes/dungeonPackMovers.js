// @ts-check
// A dungeon pack's entrance may have models that move on their own (world/dungeonPacks/packAnimation.js). The streamed
// world draws them here: each has its own clock while its map pixel stands. They have no walls, as nothing outdoors
// carries or pushes the body it meets.
import { advanceAnimation, animatedMatrix, animationClock } from '../world/dungeonPacks/packAnimation.js';

/** @typedef {{ local: ArrayLike<number>, _box: number[], _worldGen?: number }} DrawnModel a map pixel's model, as scenes/pixelBuild.js draws it */
/** @typedef {{ drawn: DrawnModel, animation: import('../world/dungeonPacks/packFormat.js').PackAnimation, clock: import('../world/dungeonPacks/packAnimation.js').AnimationClock, base: ArrayLike<number> }} PackMover */

/**
 * A model that moves from where it was placed. Its box is made to hold every pose of a round.
 * @param {DrawnModel} drawn @param {PackMover['animation']} animation @param {ArrayLike<number>} positions its corners
 * @returns {PackMover}
 */
export function packMover(drawn, animation, positions) {
  const base = drawn.local;
  const [wide, tall, deep] = [0, 4, 8].map((c) => Math.hypot(base[c], base[c + 1], base[c + 2]));
  let reach = 0;
  for (let i = 0; i < positions.length; i += 3) reach = Math.max(reach, Math.hypot(positions[i] * wide, positions[i + 1] * tall, positions[i + 2] * deep));
  for (const step of animation.steps) if (step.do === 'move') reach += Math.hypot(...step.by);
  drawn._box = [-reach, -reach, -reach, reach, reach, reach].map((v, i) => base[12 + (i % 3)] + v);
  return { drawn, animation, clock: animationClock(), base };
}

/** A frame of a pixel's moving models. @param {readonly PackMover[]} movers @param {number} dt seconds */
export function movePackModels(movers, dt) {
  for (const { drawn, animation, clock, base } of movers) {
    advanceAnimation(animation, clock, Math.max(0, dt || 0));
    drawn.local = animatedMatrix(animation, clock, base);
    drawn._worldGen = -1; // its place in the world is worked out again
  }
}
