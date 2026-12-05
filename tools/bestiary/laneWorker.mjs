// @ts-check
// One job of the bestiary build - a lane, or the enemies' stats - on a fresh copy of the game's modules, so no switch
// one lane sets reaches another. Math.random becomes the job's seeded stream before the game is imported, since a
// few of the game's rolls read it directly; the same seed gives the same numbers.
import { parentPort, workerData } from 'node:worker_threads';

/** A seeded stream in [0, 1): a 32-bit linear congruential generator, plenty for counting drops. */
function seededRandom(seed) {
  let state = seed >>> 0;
  return () => {
    state = (Math.imul(state, 1664525) + 1013904223) >>> 0;
    return state / 4294967296;
  };
}

const random = seededRandom(workerData.seed);
Math.random = random;
const { bootLootGame } = await import('./lootGame.mjs');
const game = await bootLootGame({ arena2Path: workerData.arena2Path });
let result;
if (workerData.job === 'stats') {
  const { enemyStatRows } = await import('./enemyStats.mjs');
  const { gameRules } = await import('./gameRules.mjs');
  result = {
    rows: enemyStatRows({ ...game, random, kitSamples: workerData.kitSamples }),
    rules: gameRules({ random, metalDropCalls: workerData.metalDropCalls }),
  };
} else {
  const { simulateLane } = await import('./simulateLane.mjs');
  result = simulateLane(workerData.lane, { careerOf: game.careerOf, random });
}
parentPort?.postMessage(result);
