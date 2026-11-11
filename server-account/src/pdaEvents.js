// @ts-check
// Placeholder while this screen is built; replaced whole by its module.
import { text } from './pdaUi.js';
import { frame } from './pdaFrame.js';

export const eventsPda = {
  key: 'events',
  /** @param {any} who */
  screen: async (who) => frame(who, 'events', [text('Not built yet.')]),
};
