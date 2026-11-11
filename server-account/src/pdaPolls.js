// @ts-check
// Placeholder while this screen is built; replaced whole by its module.
import { text } from './pdaUi.js';
import { frame } from './pdaFrame.js';

export const pollsPda = {
  key: 'polls',
  /** @param {any} who */
  screen: async (who) => frame(who, 'polls', [text('Not built yet.')]),
};
