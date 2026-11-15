// @ts-check
// The home page's entry: the shell, the next moments of the shared clock, and the newest news.
import { startSite } from '../siteShell.js';
import { homeWords } from '../words/homePageWords.js';
import { gameWords } from '../words/gamePageWords.js';
import { guideWords } from '../words/guidePageWords.js';
import { clockHeadlines } from '../siteClock.js';
import { runClock } from '../clockView.js';
import { siteGet, siteServiceBase } from '../siteApi.js';
import { drawPosts } from '../newsView.js';

/** The posts the home page shows, and how many lines of each. */
export const HOME_POSTS = 3;
export const HOME_POST_LINES = 5;

if (typeof document !== 'undefined') {
  startSite({ words: { home: homeWords, game: gameWords, guide: guideWords } }).then(async ({ locale, storage }) => {
    const doc = document;
    const list = doc.getElementById('live');
    if (list) {
      runClock(doc, [[list, clockHeadlines]]);
      doc.getElementById('now')?.removeAttribute('hidden');
    }
    const posts = doc.getElementById('posts');
    if (!posts) return;
    const answer = await siteGet('/v1/site/news', { base: siteServiceBase(storage) });
    if (answer.ok && drawPosts(doc, posts, answer.data.posts, { locale, most: HOME_POSTS, limit: HOME_POST_LINES, headingTag: 'h3' }))
      doc.getElementById('news')?.removeAttribute('hidden');
  });
}
