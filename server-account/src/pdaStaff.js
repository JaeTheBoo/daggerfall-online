// @ts-check
// Placeholder while this screen is built; replaced whole by its module.
import { text } from './pdaUi.js';
import { frame } from './pdaFrame.js';

export const staffPda = {
  key: 'staff',
  /** @param {any} who */
  screen: async (who) => frame(who, 'staff', [text('Not built yet.')]),
};
