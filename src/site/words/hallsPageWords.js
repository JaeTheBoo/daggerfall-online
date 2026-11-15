// @ts-check
// The Halls page's words.
import { t } from '../../systems/textManager.js';

export const hallsWords = () => ({
  title: t('site.halls.title', 'Halls of champions - DFO Online'),
  desc: t('site.halls.desc', 'The champions of each season of DFO Online.'),
  head: t('site.halls.head', 'Halls of champions'),
  lede: t('site.halls.lede', 'The players who finished a season first. Each holds the title in the game.'),
  noScript: t('site.halls.noScript', 'The halls need JavaScript.'),
});
