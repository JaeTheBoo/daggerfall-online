// @ts-check
// Placeholder while this screen is built; replaced whole by its module.
import { text } from './pdaUi.js';
import { frame } from './pdaFrame.js';

export const feedbackPda = {
  key: 'feedback',
  /** @param {any} who */
  screen: async (who) => frame(who, 'feedback', [text('Not built yet.')]),
};
