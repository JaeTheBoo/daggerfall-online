// @ts-check
// The chipping of an Unknown Gem. The gem lies under layers of rock, and the player breaks them off with a mallet and a
// chisel before the blows run out. A blow on the bare gem is a slip. The service picked the gem before the first blow, so
// nothing here changes it: a clean opening only gives the Essence back.
//
// This holds the stone, the tool and the judging, and draws nothing: ui/professions/gemCraft/chipStage.js draws it, and
// net/chipStone.js says what a blow breaks. Blows fall on whole pixels, so the service plays the same ones again.
import {
  CHIP_MIDDLE,
  CHIP_TOOL_NAMES,
  CHIP_VIEW,
  chipBlowsOf,
  chipSplit,
  chipStone,
  chipStrike,
  isGemBare,
} from '../net/chipStone.js';

/** How long the stone takes to arrive, and how long the found gem shines before the act ends. */
const ARRIVE_S = 0.3;
const SHOWN_S = 1.1;
/** How far an arrow key moves the tool, in pixels of the drawing. */
const KEY_STEP = 3;

/** @typedef {'mallet'|'chisel'} ChipTool */
/** What one blow did, for the page to show and sound. @typedef {{ kind: 'slip'|'break', tool: ChipTool, x: number,
 *    y: number, broken: import('../net/chipStone.js').ChipBreak[], left: number, slips: number, isLast: boolean }} ChipDone */
/** What the act tells as it goes: a blow that counted, and all the rock fallen at the end.
 *  @typedef {{ blow?: (done: ChipDone) => void, freed?: (fallen: import('../net/chipStone.js').ChipBreak[]) => void }} ChipTell */

const within = (/** @type {number} */ value, /** @type {number} */ size) => Math.max(0, Math.min(size - 1, value));

/**
 * One stone, from its arrival until its gem has shone.
 * @param {{ gemId: string, seed: number, rank: number, tell?: ChipTell }} setup the gem in it, the opening's seed, and the
 *   jeweler's rank at the opening
 */
export function createChipAct({ gemId, seed, rank, tell = {} }) {
  const stone = chipStone(gemId, seed);
  const blowsMost = chipBlowsOf(stone, rank);
  /** @type {import('../net/chipStone.js').ChipBlow[]} */
  const blows = [];
  const state = {
    /** @type {'arrive'|'work'|'shown'|'done'} */
    phase: 'arrive',
    /** How far the phase has gone, 0 to 1. */
    share: 0,
    /** @type {ChipTool} */
    tool: CHIP_TOOL_NAMES[0],
    /** Where the tool points, and whether the player points it now. @type {{ x: number, y: number, isShown: boolean }} */
    aim: { ...CHIP_MIDDLE, isShown: false },
    left: blowsMost,
    slips: 0,
    /** Whether the blows ran out and the stone split by itself. */
    isSplit: false,
    /** Moves on at every blow, so a drawing knows when to paint the stone again. */
    turn: 0,
  };

  /** All the rock falls, and the gem shows. @param {boolean} isSplit */
  function free(isSplit) {
    Object.assign(state, { phase: 'shown', share: 0, isSplit });
    tell.freed?.(chipSplit(stone));
  }

  return {
    stone,
    state,
    blowsMost,
    /** Points the tool at a place of the drawing. @param {number} x @param {number} y */
    pointAt(x, y) {
      state.aim = {
        x: within(Math.round(x), CHIP_VIEW.width),
        y: within(Math.round(y), CHIP_VIEW.height),
        isShown: true,
      };
    },
    /** Moves the tool by the arrow keys. @param {number} across @param {number} down each -1, 0 or 1 */
    step(across, down) {
      this.pointAt(state.aim.x + across * KEY_STEP, state.aim.y + down * KEY_STEP);
    },
    /** The player points nowhere now. */
    hideAim() {
      state.aim.isShown = false;
    },
    /** @param {ChipTool} tool */
    useTool(tool) {
      state.tool = tool;
    },
    /** One blow where the tool points. A blow at nothing costs none. */
    strike() {
      if (state.phase !== 'work') return;
      const { tool, aim } = state;
      const { kind, broken } = chipStrike(stone, aim.x, aim.y, tool);
      if (kind === 'air') return;
      blows.push([aim.x, aim.y, CHIP_TOOL_NAMES.indexOf(tool)]);
      state.left--;
      state.turn++;
      if (kind === 'slip') state.slips++;
      const isBare = isGemBare(stone);
      const isLast = isBare || state.left === 0;
      tell.blow?.({ kind, tool, x: aim.x, y: aim.y, broken, left: state.left, slips: state.slips, isLast });
      if (isLast) free(!isBare);
    },
    /** Moves the act on. @param {number} seconds */
    tick(seconds) {
      if (state.phase !== 'arrive' && state.phase !== 'shown') return;
      state.share += seconds / (state.phase === 'arrive' ? ARRIVE_S : SHOWN_S);
      if (state.share < 1) return;
      Object.assign(state, { phase: state.phase === 'arrive' ? 'work' : 'done', share: 0 });
    },
    /** Stops the act where it stands. */
    cancel() {
      state.phase = 'done';
    },
    /** How the opening went, with its blows as the service reads them. */
    report: () => ({
      isClean: state.slips === 0 && !state.isSplit && isGemBare(stone),
      slips: state.slips,
      isSplit: state.isSplit,
      blows: [...blows],
    }),
  };
}
