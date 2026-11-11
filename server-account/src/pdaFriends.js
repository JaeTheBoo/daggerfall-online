// @ts-check
// Placeholder while this screen is built; replaced whole by its module.
import { text, note } from './pdaUi.js';
import { frame } from './pdaFrame.js';

export const PROFILE_COMMAND_NAME = 'DFO Profile';
export const friendsPda = {
  key: 'friends',
  /** @param {any} who */
  screen: async (who) => frame(who, 'friends', [text('Not built yet.')]),
  /** @param {any} _who @param {string} _target */
  profileCommand: async (_who, _target) => note('Not built yet.'),
};
