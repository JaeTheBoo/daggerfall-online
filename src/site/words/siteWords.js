// @ts-check
// Every page's words under the page's name, so a page can ask for one as `home.title`.
import { shellWords } from './shellWords.js';
import { homeWords } from './homePageWords.js';
import { gameWords } from './gamePageWords.js';
import { guideWords } from './guidePageWords.js';
import { downloadWords } from './downloadPageWords.js';
import { supportWords } from './supportPageWords.js';
import { creditsWords } from './creditsPageWords.js';
import { worldWords } from './worldPageWords.js';
import { newsWords } from './newsPageWords.js';
import { statusWords } from './statusPageWords.js';
import { accountPageWords } from './accountPageWords.js';
import { hallsWords } from './hallsPageWords.js';
import { characterWords } from './characterPageWords.js';
import { panelPageWords } from './panelPageWords.js';

/** A page's name to the function that reads its words in the language chosen now. */
export const SITE_WORDS = Object.freeze({
  shell: shellWords,
  home: homeWords,
  game: gameWords,
  guide: guideWords,
  download: downloadWords,
  support: supportWords,
  credits: creditsWords,
  world: worldWords,
  news: newsWords,
  status: statusWords,
  account: accountPageWords,
  halls: hallsWords,
  character: characterWords,
  panel: panelPageWords,
});

/**
 * The words `ref` names (`home.title`), or null when no page holds them.
 * @param {string} ref @returns {string|null}
 */
export function siteWord(ref) {
  const [page, name] = String(ref ?? '').split('.');
  const words = /** @type {Record<string, () => Record<string, string>>} */ (SITE_WORDS)[page];
  return words && name ? (words()[name] ?? null) : null;
}
