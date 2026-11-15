// @ts-check
// The website's paths on the account service, in one leaf both the route list and the doors read.

export const SITE_NEWS_PATH = '/v1/site/news';
export const SITE_STATUS_PATH = '/v1/site/status';

/** The site's doors that take no session: each is a public read, or proven by what it carries. */
export const SITE_OPEN_ROUTES = new Set([SITE_NEWS_PATH, SITE_STATUS_PATH]);

/** Every path the site adds to the service. */
export const SITE_PATHS = Object.freeze([...SITE_OPEN_ROUTES]);
