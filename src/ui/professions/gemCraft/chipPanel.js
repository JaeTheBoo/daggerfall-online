// @ts-check
// The chipping of an Unknown Gem, on the jeweler's page: the stone, the blows left, the two tools, and the press that
// cracks it open at once. systems/chipAct.js judges, chipStage.js draws. It takes a mouse, a finger, or the keyboard:
// the arrows aim, Space strikes and X changes the tool.
import { CHIP_TOOL_NAMES, CHIP_VIEW } from '../../../net/chipStone.js';
import { createChipAct } from '../../../systems/chipAct.js';
import { SPECIAL_GEM_ART_DIR } from '../../../systems/gemArt.js';
import { fetchSiteArt } from '../../../systems/siteArt.js';
import { t } from '../../../systems/textManager.js';
import { decodePng } from '../../../systems/textureReplacement.js';
import { isDomControlTarget, isTextEntryTarget } from '../../input.js';
import { actKey, startActLoop, takeKey, wantsCalm } from '../stationActs.js';
import { createChipStage } from './chipStage.js';
import { loadRoughStone } from './roughStone.js';

/** @typedef {import('../../../systems/chipAct.js').ChipTool} ChipTool */
/** What the page draws the panel on. @typedef {{ canvas: HTMLCanvasElement, left: HTMLElement, said: HTMLElement,
 *    count: HTMLElement, tools: Record<string, HTMLButtonElement>, stage: ReturnType<typeof createChipStage> }} Drawn */

/** @type {Readonly<Record<ChipTool, { name: () => string, does: () => string }>>} */
const TOOL_WORDS = Object.freeze({
  mallet: {
    name: () => t('prof.chip.mallet', 'Mallet'),
    does: () => t('prof.chip.mallet.does', 'breaks a wide patch'),
  },
  chisel: {
    name: () => t('prof.chip.chisel', 'Chisel'),
    does: () => t('prof.chip.chisel.does', 'breaks one flake'),
  },
});
/** The way each arrow key moves the tool. @type {Readonly<Record<string, readonly [number, number]>>} */
const ARROWS = Object.freeze({ ArrowLeft: [-1, 0], ArrowRight: [1, 0], ArrowUp: [0, -1], ArrowDown: [0, 1] });
/** From a pixel's edge to its middle, which is where the tool counts from. */
const HALF_PIXEL = 0.5;
/** The key that changes the tool. */
const TOOL_KEY = 'KeyX';

/** One opening, from its first blow until the gem has shone. The page draws it anew each time it is drawn itself.
 * @param {object} setup
 * @param {import('../../../scenes/refineBenchHost.js').OpenedStone} setup.opened the stone the service opened
 * @param {ReturnType<typeof import('../../../systems/gemBenchSounds.js').createGemBenchEar> | null} setup.ear
 * @param {(report: ReturnType<ReturnType<typeof createChipAct>['report']>) => void} setup.onEnd told when the gem is free
 * @param {() => void} setup.onGone told when the page went away under the stone: the gem is in the pack already
 */
export function createChipping({ opened, ear, onEnd, onGone }) {
  /** @type {Drawn | null} */
  let drawn = null;
  /** @type {ReturnType<typeof startActLoop> | null} */
  let loop = null;
  /** The gem's own picture, once it has landed. @type {import('./chipStage.js').Picture | null} */
  let picture = null;

  const act = createChipAct({
    gemId: opened.gemId,
    seed: opened.seed,
    rank: opened.rank,
    tell: {
      blow: ({ kind, tool, x, y, broken }) => {
        const isSlip = kind === 'slip';
        ear?.blow(tool, isSlip);
        drawn?.stage.threw(broken);
        if (isSlip) drawn?.stage.slipped(x, y);
        else drawn?.stage.struck(tool);
        if (drawn) drawn.said.textContent = isSlip ? t('prof.chip.slip', 'A slip.') : '';
        paintBlows();
      },
      freed: (fallen) => {
        ear?.freed();
        drawn?.stage.threw(fallen);
      },
    },
  });

  /** The blows left, as a bar and in words. */
  function paintBlows() {
    if (!drawn) return;
    const { left, slips } = act.state;
    drawn.left.style.width = `${(100 * left) / act.blowsMost}%`;
    const blows = t('prof.chip.left', '{n, plural, one {# blow left} other {# blows left}}', { n: left });
    const slipped = slips ? t('prof.chip.slips', '{n, plural, one {# slip} other {# slips}}', { n: slips }) : '';
    drawn.count.textContent = [blows, slipped].filter(Boolean).join(', ');
  }
  /** @param {ChipTool} tool */
  function useTool(tool) {
    act.useTool(tool);
    for (const [name, button] of Object.entries(drawn?.tools ?? {}))
      button.setAttribute('aria-pressed', String(name === tool));
  }
  /** Points the tool at the pixel of the stone the pointer is on. @param {any} event */
  function pointAt(event) {
    const box = drawn?.canvas.getBoundingClientRect?.();
    if (!box?.width || !box.height) return;
    act.pointAt(
      ((event.clientX - box.left) * CHIP_VIEW.width) / box.width - HALF_PIXEL,
      ((event.clientY - box.top) * CHIP_VIEW.height) / box.height - HALF_PIXEL,
    );
  }
  /** A key of the game, or nothing for a key that is not its own. @param {any} event */
  function onKey(event) {
    if (isTextEntryTarget(event.target)) return;
    const arrow = ARROWS[event.code];
    if (arrow) {
      takeKey(event);
      act.step(...arrow);
    } else if (event.code === TOOL_KEY) {
      takeKey(event);
      if (!event.repeat) useTool(act.state.tool === 'mallet' ? 'chisel' : 'mallet');
    } else if (!isDomControlTarget(event.target) || event.target === drawn?.canvas) {
      actKey(event, drawn?.canvas, () => act.strike());
    }
  }

  function stop() {
    loop?.stop();
    loop = null;
  }
  function start() {
    void loadRoughStone();
    fetchSiteArt(`${SPECIAL_GEM_ART_DIR}/${opened.gemId}.png`)
      .then(decodePng)
      .then(
        (landed) => {
          picture = landed;
          drawn?.stage.showGem(landed);
        },
        () => {}, // a gem with no picture shows in its type's colour
      );
    loop = startActLoop({
      act: () => act,
      surface: () => drawn?.canvas,
      onGone: () => {
        stop();
        onGone();
      },
      draw: (seconds) => {
        if (act.state.phase !== 'done') return drawn?.stage.draw(seconds);
        stop();
        onEnd(act.report());
        return false;
      },
      keys: { keydown: onKey },
      onAway: () => act.hideAim(),
    });
  }

  return {
    act,
    /** Lets the stone and its keys go. */
    stop,
    /** Draws the panel, and starts the game the first time. @param {Function} el @returns {HTMLElement} */
    draw(el) {
      const panel = el('div', 'grind chip');
      const canvas = /** @type {HTMLCanvasElement} */ (el('canvas', 'chip-stage'));
      canvas.setAttribute('role', 'img');
      canvas.setAttribute(
        'aria-label',
        t('prof.chip.stone', 'The rough stone. Arrow keys aim, Space strikes, X changes the tool.'),
      );
      canvas.onpointermove = pointAt;
      canvas.onpointerdown = (/** @type {any} */ event) => {
        if (event.button) return;
        event.preventDefault?.();
        pointAt(event);
        act.strike();
      };
      canvas.onpointerleave = () => act.hideAim();
      canvas.oncontextmenu = (/** @type {any} */ event) => event.preventDefault?.();
      const bar = el('div', 'chip-blows');
      const left = el('i');
      bar.append(left);
      const count = el('p', 'grind-count');
      const said = el('p', 'grind-said deep', '');
      said.setAttribute('role', 'status');
      const row = el('div', 'chip-tools');
      const tools = /** @type {Record<ChipTool, HTMLButtonElement>} */ ({});
      for (const tool of CHIP_TOOL_NAMES) {
        const button = el('button', 'act', TOOL_WORDS[tool].name());
        button.type = 'button';
        button.append(el('small', null, TOOL_WORDS[tool].does()));
        button.onclick = () => useTool(tool);
        tools[tool] = button;
        row.append(button);
      }
      const bench = el('div', 'chip-bench');
      bench.append(canvas, row);
      panel.append(
        el(
          'p',
          'prof-heatword',
          t('prof.chip.how', 'Break the rock off the gem before the stone splits. A blow on the bare gem is a slip.'),
        ),
        bench,
        bar,
        count,
        said,
        el(
          'p',
          'px-note',
          t(
            'prof.chip.keys',
            'A mouse or a finger aims and strikes. On a keyboard, use the arrows, Space, and X for the other tool.',
          ),
        ),
      );
      const stage = createChipStage(canvas, act, { type: opened.type, isCalm: wantsCalm() });
      if (picture) stage.showGem(picture);
      drawn = { canvas, left, said, count, tools, stage };
      useTool(act.state.tool);
      paintBlows();
      if (!loop) start();
      return panel;
    },
  };
}
