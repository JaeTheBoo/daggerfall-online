// @ts-check
// A box to choose how many: a press for one less and one more, a field to type in, and a press for the most. The presses
// are the kit's own buttons, so every theme paints them.
import { t } from '../systems/textManager.js';
import { element } from './domElement.js';

/** A whole number from `least` to `most`: an empty field counts as the least.
 *  @param {string | number} typed @param {number} least @param {number} most */
const countIn = (typed, least, most) => Math.max(least, Math.min(most, Math.floor(Number(typed) || least)));

/** @param {string} className @param {string} words @param {string} label what a screen reader says @param {() => void} press */
function stepButton(className, words, label, press) {
  const button = element('button', `act ${className}`, words);
  button.type = 'button';
  button.setAttribute('aria-label', label);
  button.title = label;
  button.onclick = press;
  return button;
}

/**
 * The box, and the count it holds. A change is told as it is made, so a page that only repaints what the count changes
 * keeps the focus in the field.
 * @param {{ value: number, most: number, least?: number, label?: string, isShut?: boolean, change: (count: number) => void }} how
 *   `label` says what is counted, `isShut` a box that takes no press now
 */
export function numberBox({ value, most, least = 1, label = t('count.label', 'How many'), isShut = false, change }) {
  const top = Math.max(least, most);
  const box = element('span', 'num-box');
  box.setAttribute('role', 'group');
  box.setAttribute('aria-label', label);
  const field = element('input', 'prof-qty');
  Object.assign(field, {
    type: 'number',
    min: String(least),
    max: String(top),
    value: String(countIn(value, least, top)),
  });
  field.inputMode = 'numeric';
  field.setAttribute('aria-label', label);

  /** Shuts the presses that would change nothing. @param {number} count */
  const shutEnds = (count) => {
    less.disabled = isShut || count <= least;
    more.disabled = isShut || count >= top;
    all.disabled = more.disabled;
  };
  /** @param {number} count */
  const set = (count) => {
    field.value = String(count);
    shutEnds(count);
    change(count);
  };
  const now = () => countIn(field.value, least, top);
  /** @param {number} by */
  const step = (by) => () => set(countIn(now() + by, least, top));
  const less = stepButton('num-step', '\u2212', t('count.less', 'One less'), step(-1));
  const more = stepButton('num-step', '+', t('count.more', 'One more'), step(1));
  const all = stepButton('num-most', t('count.most', 'Max'), t('count.mostLabel', 'As many as you can'), () =>
    set(top),
  );
  field.disabled = isShut;
  field.oninput = () => {
    shutEnds(now());
    change(now());
  };
  field.onchange = () => {
    field.value = String(now());
  };
  shutEnds(now());
  box.append(less, field, more, all);
  return box;
}

/** The box's look: one well, its presses at its sides. Appended to the Plus sheet (ui/enhanced/enhancedPlusStyle.js). */
export const NUMBER_BOX_CSS = `/* A BOX TO CHOOSE HOW MANY */
.num-box { display: inline-flex; align-items: stretch; gap: 4px; }
.num-box > .act { min-width: 0; min-height: 34px; margin: 0; padding: 2px 10px; font-size: 14px; letter-spacing: 0; text-indent: 0; }
.num-box > .num-step { width: 34px; padding: 0; font-size: 18px; line-height: 1; }
.num-box > .prof-qty { width: 64px; min-height: 34px; box-sizing: border-box; padding: 2px 4px; font-size: 15px; text-align: center; font-variant-numeric: tabular-nums;
  appearance: textfield; -moz-appearance: textfield; color: #efe0b8; background: #090b0f; border: 2px solid; border-color: #22262e #7d7460 #7d7460 #22262e; }
.num-box > .prof-qty::-webkit-inner-spin-button, .num-box > .prof-qty::-webkit-outer-spin-button { appearance: none; -webkit-appearance: none; margin: 0; }
.num-box > .prof-qty:focus { outline: none; border-color: #f3cf86; }
.num-box > .prof-qty:disabled { opacity: 0.55; }
@media (pointer: coarse) { .num-box > .act, .num-box > .prof-qty { min-height: 44px; } .num-box > .num-step { width: 44px; } }
`;
