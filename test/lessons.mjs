// The tutorial pages the game asks for while a test plays: every trigger (src/systems/tutorials.js noteFirstUse), in
// order, with nothing read before.
import { forgetTutorialsSeen, setTutorialHandler, setTutorialPopups } from '../src/systems/tutorials.js';

/** The ids of the pages asked for while `play` runs. @param {() => unknown} play @returns {Promise<string[]>} */
export async function lessonsAsked(play) {
  forgetTutorialsSeen();
  setTutorialPopups(true);
  /** @type {string[]} */
  const early = [];
  const drop = setTutorialHandler((/** @type {string} */ id) => early.push(id));
  drop(); // what an earlier test left waiting is not this one's
  /** @type {string[]} */
  const asked = [];
  const stop = setTutorialHandler((/** @type {string} */ id) => {
    asked.push(id);
    return true;
  });
  try {
    await play();
  } finally {
    stop();
  }
  return asked;
}
