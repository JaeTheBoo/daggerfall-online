// @ts-check
// The grinding of a piece's gems, on the jeweler's page: the wheel and the stone, the button that holds the stone to it,
// and the piece's gems under them, each with its facets so far. systems/grindAct.js judges, grindStage.js draws.
import { createGrindAct } from '../../../systems/grindAct.js';
import { grindStone } from '../../../net/recipeLaw.js';
import { t } from '../../../systems/textManager.js';
import { capturePointer } from '../../pointerCapture.js';
import { isActKey, startActLoop, takeKey, wantsCalm } from '../stationActs.js';
import { createGrindStage } from './grindStage.js';
import { loadRoughStone } from './roughStone.js';

/** A gem of the piece: its kind, its name, and its picture as the page draws one, or null for none.
 *  @typedef {{ kind: string, name: string, picture: () => HTMLElement | null }} GroundGem */
/** What the page draws the panel on. @typedef {{ canvas: HTMLCanvasElement, hold: HTMLButtonElement, said: HTMLElement,
 *    count: HTMLElement, stones: HTMLElement[], pips: HTMLElement[][], stage: { draw: (seconds: number) => void } }} Drawn */

/** @type {Readonly<Record<string, () => string>>} */
const VERDICTS = Object.freeze({
  clean: () => t('prof.grind.clean', 'Smooth.'),
  early: () => t('prof.grind.early', 'Too early.'),
  deep: () => t('prof.grind.deep', 'Too deep.'),
});

/** One grinding, from the press that starts it to its last facet. The page draws it anew each time it is drawn itself.
 * @param {object} setup
 * @param {readonly GroundGem[]} setup.gems in the order of their places @param {number} setup.rank
 * @param {number} setup.band the crafter's attributes' band (net/recipeLaw.js grindBand)
 * @param {ReturnType<typeof import('../../../systems/grindSounds.js').createGrindEar> | null} setup.ear
 * @param {(isClean: boolean) => void} setup.onEnd told when the last gem is ground
 * @param {() => void} setup.onGone told when the page went away under the wheel: nothing is spent
 */
export function createGrinding({ gems, rank, band, ear, onEnd, onGone }) {
  /** @type {Drawn | null} */
  let drawn = null;
  /** @type {ReturnType<typeof startActLoop> | null} */
  let loop = null;

  const act = createGrindAct({
    stones: gems.map((gem, index) => ({ kind: gem.kind, ...grindStone(index, rank, band) })),
    tell: {
      stone: (index) => paintStone(index),
      facet: ({ stone, verdict }) => {
        ear?.facet(verdict === 'clean');
        paintFacet(stone, verdict);
      },
      grinding: (isGrinding) => ear?.grinding(isGrinding),
    },
  });

  /** The gem at the wheel, and how far it is ground. */
  function paintCount() {
    if (!drawn) return; // the first stone is told while the act is still being made
    const { stone } = act.state;
    const { name } = gems[stone.index];
    const n = stone.verdicts.length;
    drawn.count.textContent =
      n === stone.facets
        ? t('prof.grind.done', '{gem} is done', { gem: name })
        : t('prof.grind.facet', '{gem}: facet {n} of {of}', { gem: name, n: n + 1, of: stone.facets });
  }
  /** @param {number} index */
  function paintStone(index) {
    drawn?.stones.forEach((node, at) => {
      node.classList.toggle('now', at === index);
      node.classList.toggle('done', at < index);
    });
    paintCount();
  }
  /** @param {number} stone @param {string} verdict */
  function paintFacet(stone, verdict) {
    if (!drawn) return;
    const facets = act.state.stone.verdicts.length;
    drawn.pips[stone][facets - 1]?.classList.add(verdict === 'clean' ? 'hit' : 'miss');
    drawn.said.textContent = VERDICTS[verdict]();
    drawn.said.className = `grind-said ${verdict}`;
    drawn.hold.classList.remove('held');
    paintCount();
  }

  const press = () => {
    act.press();
    drawn?.hold.classList.add('held');
  };
  /** @param {any} [event] */
  const release = (event) => {
    act.release(loop?.lead(event) ?? 0);
    drawn?.hold.classList.remove('held');
  };
  const lift = () => {
    act.lift();
    drawn?.hold.classList.remove('held');
  };
  /** The stone is held by a pointer on `node` until it is let go, wherever the pointer went. @param {any} node */
  function holds(node) {
    node.onpointerdown = (/** @type {any} */ event) => {
      if (event?.button) return; // the second button opens a menu
      event?.preventDefault?.();
      capturePointer(node, event?.pointerId);
      press();
    };
    node.onpointerup = release;
    node.onpointercancel = lift;
    node.onlostpointercapture = lift;
    node.oncontextmenu = (/** @type {any} */ event) => event?.preventDefault?.();
  }

  function stop() {
    loop?.stop();
    loop = null;
    ear?.stop();
  }
  function start() {
    void loadRoughStone();
    ear?.start();
    loop = startActLoop({
      act: () => act,
      surface: () => drawn?.canvas,
      onGone: () => {
        stop();
        onGone();
      },
      draw: (seconds) => {
        if (!act.state.done) return drawn?.stage.draw(seconds);
        stop();
        onEnd(act.report().clean);
        return false;
      },
      keys: {
        keydown: (event) => {
          if (!isActKey(event, drawn?.hold)) return;
          takeKey(event);
          if (!event.repeat) press();
        },
        keyup: (event) => {
          if (!isActKey(event, drawn?.hold)) return;
          takeKey(event);
          release(event);
        },
      },
      onAway: lift,
    });
  }

  return {
    act,
    /** Lets the wheel, its sound and its keys go. */
    stop,
    /** Draws the panel, and starts the wheel the first time. @param {Function} el @returns {HTMLElement} */
    draw(el) {
      const panel = el('div', 'grind');
      const canvas = /** @type {HTMLCanvasElement} */ (el('canvas', 'grind-stage'));
      canvas.setAttribute('aria-hidden', 'true');
      const count = el('p', 'grind-count');
      const said = el('p', 'grind-said', '');
      said.setAttribute('role', 'status');
      const hold = el('button', 'act primary grind-hold', t('prof.grind.hold', 'Hold to grind (Space)'));
      hold.type = 'button';
      const row = el('div', 'grind-stones');
      /** @type {HTMLElement[][]} */
      const pips = [];
      const stones = gems.map((gem, index) => {
        const { finished, stone } = act.state;
        const verdicts = finished[index] ?? (index === stone.index ? stone.verdicts : []);
        const node = el(
          'div',
          `grind-stone${index < finished.length ? ' done' : ''}${index === stone.index ? ' now' : ''}`,
        );
        const marks = el('div', 'prof-strikes');
        pips.push(
          Array.from({ length: grindStone(index, rank, band).facets }, (_, facet) => {
            const verdict = verdicts[facet];
            const pip = el('span', `prof-strike${verdict ? (verdict === 'clean' ? ' hit' : ' miss') : ''}`);
            marks.append(pip);
            return pip;
          }),
        );
        const picture = gem.picture();
        node.append(...(picture ? [picture] : [el('span', null, gem.name)]), marks);
        row.append(node);
        return node;
      });
      holds(canvas);
      holds(hold);
      panel.append(
        el(
          'p',
          'prof-heatword',
          t('prof.grind.how', 'Hold to grind the stone. Let go when the white line is between the gold lines.'),
        ),
        canvas,
        count,
        said,
        hold,
        row,
      );
      drawn = {
        canvas,
        hold,
        said,
        count,
        stones,
        pips,
        stage: createGrindStage(canvas, act, { isCalm: wantsCalm() }),
      };
      paintCount();
      if (!loop) start();
      return panel;
    },
  };
}
