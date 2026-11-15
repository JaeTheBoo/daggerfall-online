// @ts-check
// The News page's entry: every post the service holds, newest first.
import { startSite } from '../siteShell.js';
import { newsWords } from '../words/newsPageWords.js';
import { siteGet, siteServiceBase } from '../siteApi.js';
import { drawPosts } from '../newsView.js';

if (typeof document !== 'undefined') {
  startSite({ words: { news: newsWords } }).then(async ({ locale, storage }) => {
    const doc = document;
    const words = newsWords();
    const said = doc.getElementById('news-said');
    const list = doc.getElementById('posts');
    if (!said || !list) return;
    said.textContent = words.loading;
    const answer = await siteGet('/v1/site/news', { base: siteServiceBase(storage) });
    if (!answer.ok) {
      said.textContent = words.failed;
      return;
    }
    const drawn = drawPosts(doc, list, answer.data.posts, { locale });
    said.textContent = drawn ? '' : words.none;
    said.hidden = drawn > 0;
  });
}
