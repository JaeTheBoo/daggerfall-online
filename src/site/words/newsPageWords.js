// @ts-check
// The News page's words.
import { t } from '../../systems/textManager.js';

export const newsWords = () => ({
  title: t('site.news.title', 'News - DFO Online'),
  desc: t('site.news.desc', 'Patch notes for every update of DFO Online, newest first.'),
  head: t('site.news.head', 'News'),
  lede: t('site.news.lede', 'The patch notes of every update, newest first.'),
  loading: t('site.news.loading', 'Loading the news.'),
  none: t('site.news.none', 'There is no news yet.'),
  failed: t('site.news.failed', 'The news could not be loaded. Try again in a while.'),
  noScript: t('site.news.noScript', 'The news needs JavaScript. The launcher of the desktop app shows the same notes.'),
});
