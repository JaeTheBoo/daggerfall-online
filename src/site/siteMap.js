// @ts-check
// The website's pages, its two menus and the addresses it links to. The build seam (scripts/siteHtml.mjs), the pages'
// own code and the tests all read this one list, so a page cannot ship without a place in it.

/**
 * While false, every page asks search engines not to list it and nothing outside the site links to it. The owner
 * turns it on when the new site takes over the old landing page.
 */
export const SITE_LIVE = false;

/** The site's own address once it is live: what a shared link's card and a page's canonical address are built on. */
export const SITE_ORIGIN = 'https://daggerfallonline.com';

/** @typedef {object} SitePage
 * @property {string} id      the page's name in code and in its words' keys (`site.<id>.title`)
 * @property {string} dir     its folder at the site's root; the page is `<dir>/index.html`
 * @property {string} entry   the module under `src/site/pages/` the page loads
 * @property {readonly string[]} [reads] the other pages whose words this page also says, which its entry loads
 * @property {'https'} [pictures] it shows pictures from any HTTPS address, which no other page may (scripts/siteHtml.mjs)
 */

/** Every page of the site. Each is one folder deep, so a link between two of them is always `../<dir>/`. */
export const SITE_PAGES = /** @type {readonly SitePage[]} */ (
  Object.freeze([
    { id: 'home', dir: 'home', entry: 'homePage.js', reads: ['game', 'guide'] },
    { id: 'game', dir: 'game', entry: 'plainPage.js' },
    { id: 'guide', dir: 'guide', entry: 'plainPage.js' },
    { id: 'download', dir: 'download', entry: 'downloadPage.js' },
    { id: 'world', dir: 'world', entry: 'worldPage.js', reads: ['home'] },
    { id: 'news', dir: 'news', entry: 'newsPage.js' },
    { id: 'account', dir: 'account', entry: 'accountPage.js', reads: ['guide'] },
    { id: 'support', dir: 'support', entry: 'plainPage.js' },
    { id: 'status', dir: 'status', entry: 'statusPage.js' },
    { id: 'credits', dir: 'credits', entry: 'plainPage.js' },
    { id: 'halls', dir: 'halls', entry: 'hallsPage.js' },
    { id: 'character', dir: 'character', entry: 'characterPage.js' },
    { id: 'panel', dir: 'panel', entry: 'panelPage.js', pictures: 'https' },
  ].map((page) => Object.freeze(page)))
);

/** The pages the top bar names, in order. Play and Account stand apart at its end. */
export const SITE_NAV = Object.freeze(['game', 'world', 'news', 'guide', 'support']);

/** Where the game itself lives, beside the site's folders. */
export const PLAY_DIR = 'play';

/** The places the site sends people that are not its own pages. */
export const SITE_LINKS = Object.freeze({
  discord: 'https://discord.gg/jM2JdwSM8w',
  patreon: 'https://www.patreon.com/c/dfenhanced',
  kofi: 'https://ko-fi.com/daggerfallonline',
  source: 'https://github.com/Lattymoy/daggerfall-js-source',
  issues: 'https://github.com/Lattymoy/daggerfall-js-source/issues',
  releases: 'https://github.com/Lattymoy/daggerfall-js-source/releases/latest',
  steam: 'https://store.steampowered.com/app/1812390/',
  gog: 'https://www.gog.com/game/the_elder_scrolls_chapter_ii_daggerfall',
  gameFiles: 'https://forums.dfworkshop.net/viewtopic.php?t=2360',
  dfu: 'https://github.com/Interkarma/daggerfall-unity',
  workshop: 'https://www.dfworkshop.net/',
  uesp: 'https://en.uesp.net/wiki/Daggerfall:Daggerfall',
});

/** The desktop app's files, each by the name its release keeps for good. */
export const DOWNLOADS = Object.freeze({
  windows: `${SITE_LINKS.releases}/download/DFO-Online-win-x64-setup.exe`,
  windowsPortable: `${SITE_LINKS.releases}/download/DFO-Online-win-x64-portable.exe`,
  mac: `${SITE_LINKS.releases}/download/DFO-Online-mac-arm64.dmg`,
  linux: `${SITE_LINKS.releases}/download/DFO-Online-linux-x86_64.AppImage`,
});

/**
 * The foot's four columns. An entry is a page id, `play`, `terms`, `privacy`, or a key of SITE_LINKS; `hash` adds a
 * section of a page.
 */
export const SITE_FOOT = Object.freeze([
  { head: 'play', items: [{ to: 'play' }, { to: 'download' }, { to: 'guide' }] },
  { head: 'game', items: [{ to: 'game' }, { to: 'world' }, { to: 'news' }, { to: 'halls' }] },
  { head: 'help', items: [{ to: 'support' }, { to: 'status' }, { to: 'account' }, { to: 'discord' }, { to: 'panel' }] },
  { head: 'about', items: [{ to: 'credits' }, { to: 'terms' }, { to: 'privacy' }, { to: 'source' }] },
]);

/** @param {string} id @returns {SitePage|null} */
export const sitePage = (id) => SITE_PAGES.find((page) => page.id === id) ?? null;

/** The page a build path names (`/world/index.html`), or null for a path that is not the site's. @param {string} path */
export function sitePageOfPath(path) {
  const found = /^\/?([a-z][a-z0-9-]*)\/index\.html$/.exec(String(path ?? ''));
  return found ? (SITE_PAGES.find((page) => page.dir === found[1]) ?? null) : null;
}

/**
 * The link from one site page to a place a menu names: another page, the game, a document or an outside address.
 * Every page is one folder deep, so the way to a neighbour is always up one and down one.
 * @param {string} to @returns {{ href: string, outside: boolean }|null}
 */
export function siteHref(to) {
  if (to === 'play') return { href: `../${PLAY_DIR}/`, outside: false };
  if (to === 'terms' || to === 'privacy') return { href: `../${to}/`, outside: false };
  const page = sitePage(to);
  if (page) return { href: `../${page.dir}/`, outside: false };
  const link = /** @type {Record<string, string>} */ (SITE_LINKS)[to];
  return link ? { href: link, outside: true } : null;
}
