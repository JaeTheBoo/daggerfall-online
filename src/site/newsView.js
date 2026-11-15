// @ts-check
// The news drawn on a page: a post as a card, with its day in the reader's own calendar.
import { t } from '../systems/textManager.js';
import { newsParts, drawNews } from './newsText.js';

/** The furthest time a post may carry, in seconds: past it a date cannot be written. */
export const NEWS_TIME_MAX_S = 8_640_000_000_000;

/** A post's day, written for the language the page reads in. @param {number} atS @param {string} locale */
export function newsDay(atS, locale) {
  try {
    return new Intl.DateTimeFormat(locale, { year: 'numeric', month: 'long', day: 'numeric' }).format(new Date(atS * 1000));
  } catch {
    return new Date(atS * 1000).toISOString().slice(0, 10);
  }
}

/** A post's heading: its own title, else the update it is. @param {{ title?: string, update?: string|null }} post */
export const newsTitle = (post) => post.title || (post.update ? t('site.news.update', 'Update {n}', { n: post.update }) : t('site.news.untitled', 'Update'));

/**
 * One post as an article. `limit` cuts it to its first lines, for a card on the home page.
 * @param {any} doc @param {{ id: string, at: number, title: string, update: string|null, notes: string }} post
 * @param {{ locale?: string, limit?: number, headingTag?: string }} [how]
 */
export function newsCard(doc, post, { locale = 'en', limit = Infinity, headingTag = 'h2' } = {}) {
  const card = doc.createElement('article');
  card.className = 'panel post';
  card.id = `post-${String(post.id).replace(/[^A-Za-z0-9_-]/g, '-')}`;
  const day = doc.createElement('time');
  day.setAttribute('datetime', new Date(post.at * 1000).toISOString());
  day.textContent = newsDay(post.at, locale);
  const heading = doc.createElement(headingTag);
  heading.textContent = newsTitle(post);
  card.append(day, heading);
  // a post's own title heading repeats the card's: its parts start under it
  const parts = newsParts(post.notes).filter((part, index) => !(index === 0 && part.kind === 'title' && part.text === post.title));
  drawNews(doc, card, parts, { limit, titleTag: 'h3', headTag: 'h4' });
  return card;
}

/**
 * Draw posts into an element, replacing what it held. Answers how many were drawn.
 * @param {any} doc @param {any} into @param {any[]} posts @param {{ locale?: string, limit?: number, most?: number, headingTag?: string }} [how]
 */
export function drawPosts(doc, into, posts, { most = Infinity, ...how } = {}) {
  const good = (Array.isArray(posts) ? posts : [])
    .filter((post) => post && typeof post.id === 'string' && Number.isFinite(post.at) && Math.abs(post.at) < NEWS_TIME_MAX_S && typeof post.notes === 'string')
    .slice(0, most);
  into.replaceChildren(...good.map((post) => newsCard(doc, post, how)));
  return good.length;
}
