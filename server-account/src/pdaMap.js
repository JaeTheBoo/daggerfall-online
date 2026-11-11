// @ts-check
// Placeholder while this screen is built; replaced whole by its module.
import { text } from './pdaUi.js';
import { frame } from './pdaFrame.js';

export const mapPda = {
  key: 'map',
  /** @param {any} who */
  screen: async (who) => frame(who, 'map', [text('Not built yet.')]),
};
