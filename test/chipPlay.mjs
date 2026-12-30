// The chipping game played by a careful hand, for the tests of the stone and of what a clean opening gives back.
import { CHIP_TOOL_NAMES, CHIP_VIEW, chipBlowsOf, chipStone, chipStrike, isGemBare } from '../src/net/chipStone.js';

/** Where a blow may fall beside a flake's middle, in the drawing's pixels. */
const ASIDE = [-4, -2, 0, 2, 4];
const within = (value, size) => Math.max(0, Math.min(size - 1, Math.round(value)));

/** The layers of rock over the gem that a blow would break, or 0 for one that slips or hits nothing. */
function worthOf(stone, x, y, toolName) {
  const copy = { ...stone, flakes: stone.flakes.map((flake) => ({ ...flake })) };
  const { kind, broken } = chipStrike(copy, x, y, toolName);
  if (kind !== 'break') return 0;
  return broken.reduce((sum, { flake, from, to }) => sum + (stone.flakes[flake].hides ? from - to : 0), 0);
}

/** The best next blow, `[x, y, tool]`, or null where none breaks rock over the gem without a slip. */
function bestBlow(stone) {
  let best = null;
  let most = 0;
  for (const { x: middleX, y: middleY } of stone.flakes.filter((flake) => flake.hides && flake.layers > 0)) {
    for (const across of ASIDE) {
      for (const down of ASIDE) {
        const x = within(middleX + across, CHIP_VIEW.width);
        const y = within(middleY + down, CHIP_VIEW.height);
        CHIP_TOOL_NAMES.forEach((toolName, tool) => {
          const worth = worthOf(stone, x, y, toolName);
          if (worth > most) [best, most] = [[x, y, tool], worth];
        });
      }
    }
  }
  return best;
}

/** A blow that slips on the gem a careful hand has bared so far, or null. @param {any} stone */
export function slipOn(stone) {
  for (let y = 0; y < CHIP_VIEW.height; y++)
    for (let x = 0; x < CHIP_VIEW.width; x++) {
      const copy = { ...stone, flakes: stone.flakes.map((flake) => ({ ...flake })) };
      const tool = CHIP_TOOL_NAMES.findIndex((toolName) => chipStrike(copy, x, y, toolName).kind === 'slip');
      if (tool >= 0) return [x, y, tool];
    }
  return null;
}

/** The blows of a careful hand on one stone, with no slip among them, until the gem is bare or the blows run out. */
export function cleanBlows(gemId, seed, rank) {
  const stone = chipStone(gemId, seed);
  const blows = [];
  for (let left = chipBlowsOf(stone, rank); left > 0 && !isGemBare(stone); left--) {
    const blow = bestBlow(stone);
    if (!blow) break;
    chipStrike(stone, blow[0], blow[1], CHIP_TOOL_NAMES[blow[2]]);
    blows.push(blow);
  }
  return blows;
}
