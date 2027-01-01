// @ts-check
// A held key presses nothing. The browser clicks a focused button at every repeat of Enter or Space, so a held key would
// press again on whatever the first press brought up: an act that asks twice would ask and act on one press.
import { isTextEntryTarget } from './input.js';

/** Makes a window take the first press of a held Enter or Space alone. In a field both still type.
 *  @param {HTMLElement} node the window's own node */
export function ignoreHeldPresses(node) {
  node.addEventListener?.(
    'keydown',
    (event) => {
      if (!event.repeat || (event.key !== 'Enter' && event.key !== ' ') || isTextEntryTarget(event.target)) return;
      event.preventDefault();
      event.stopPropagation();
    },
    true,
  );
}
