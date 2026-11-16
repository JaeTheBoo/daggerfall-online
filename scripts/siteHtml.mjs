// The website's build seam. A site page is a document that holds its own layout and names its words, its links and
// its menus by key; this plugin fills them in at serve and at build, and lays the game's own look on the page: the
// skin's tokens and fonts, the menu's night, the stone-and-brass kit. So a page never spells a path, a colour or an
// English sentence, and the site cannot drift from the game it opens onto.
import { readFileSync, existsSync } from 'node:fs';
import { createHash } from 'node:crypto';
import { parseStringTableCsv } from '../src/systems/textManager.js';
import { SITE_SKIN, SITE_KIT_ROLES, siteBuildSha } from './siteSkin.mjs';
import {
  SITE_PAGES,
  SITE_NAV,
  SITE_FOOT,
  SITE_LIVE,
  SITE_ORIGIN,
  SITE_LINKS,
  DOWNLOADS,
  sitePageOfPath,
  siteHref,
} from '../src/site/siteMap.js';
import { SITE_WORDS, siteWord } from '../src/site/words/siteWords.js';
import { SITE_LOCALES, SITE_LOCALE_DIR, SITE_KEY_PREFIXES } from '../src/site/siteLocales.js';
import { SITE_WORD_ATTRS } from '../src/site/siteText.js';
import { worldChartSvg } from '../src/site/worldChart.js';
import { SCRIPT_GLYPHS, siteGlyphCss } from '../src/site/siteGlyphs.js';
import { pngOf } from './siteArtCanvas.mjs';
import { SITE_ART } from './siteArtScenes.mjs';

export { SITE_KIT_ROLES };

/**
 * What a site page may load and where it may send: its own scripts and styles, the fonts' two hosts, and any HTTPS
 * address for its calls to the account service. No script from anywhere else runs, so nothing injected into a page
 * can read the session a device keeps.
 */
export const SITE_CONTENT_POLICY = [
  "default-src 'self'",
  "script-src 'self'",
  "style-src 'self' 'unsafe-inline' https://fonts.googleapis.com",
  "font-src 'self' data: https://fonts.gstatic.com",
  "img-src 'self' data: blob:",
  "connect-src 'self' https: wss:",
  "object-src 'none'",
  "base-uri 'none'",
  "form-action 'self'",
].join('; ');

/** Where a page may show pictures from, as the policy says it. */
const PICTURES = "img-src 'self' data: blob:";

/**
 * The policy a page carries. The Discord bot's page alone shows pictures from any HTTPS address: Discord's avatars
 * and emoji, the bot's cards and uploads, and any picture a server's message names. Its scripts are still its own.
 * On a developer's machine a page may also reach a service served there, as the panel's own bot may be.
 * @param {import('../src/site/siteMap.js').SitePage} page @param {{ dev?: boolean }} [opts]
 */
export function sitePolicy(page, { dev = false } = {}) {
  const policy = page.pictures === 'https' ? SITE_CONTENT_POLICY.replace(PICTURES, `${PICTURES} https:`) : SITE_CONTENT_POLICY;
  return dev ? policy.replace(/(img-src [^;]*|connect-src [^;]*)/g, '$1 http://localhost:* http://127.0.0.1:*') : policy;
}

/** The one fonts request a site page makes: the two faces its sheet sets, and no other. */
export const SITE_FONTS_URL = SITE_SKIN.fonts;

/** The site's one stylesheet, as a page one folder deep asks for it. */
export const SITE_CSS_HREF = '../src/site/site.css';

/** The folder of a build that holds the site's pictures (`site-art/hero-back.png`). */
export const SITE_ART_DIR = 'site-art';

const drawn = new Map();

/**
 * A picture by its name: its PNG bytes, its size, and a short mark of its bytes that a page puts on the address,
 * so a browser asks again only when the picture changed.
 * @param {string} name @returns {{ png: Buffer, width: number, height: number, mark: string }|null}
 */
export function siteArt(name) {
  if (!Object.hasOwn(SITE_ART, name)) return null;
  if (!drawn.has(name)) {
    const sheet = SITE_ART[name]();
    const png = pngOf(sheet);
    drawn.set(name, { png, width: sheet.width, height: sheet.height, mark: createHash('sha256').update(png).digest('hex').slice(0, 8) });
  }
  return drawn.get(name);
}

const escapeHtml = (text) =>
  String(text).replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** A word by its page and name (`home.title`), escaped for a page. A name no words module holds stops the build. */
function wordOf(ref) {
  const text = siteWord(ref);
  if (text == null) throw new Error(`site page: no words for "${ref}"`);
  return escapeHtml(text);
}

/** Set `name="value"` on a tag's text, replacing the attribute where the tag already has it. */
function setAttr(tag, name, value) {
  const has = new RegExp(`\\s${name}="[^"]*"`);
  // the value goes in through a function: laid in as a pattern, a `$` in a word would be read as part of one
  if (has.test(tag)) return tag.replace(has, () => ` ${name}="${value}"`);
  return tag.replace(/\s*(\/?)>$/, (_all, slash) => ` ${name}="${value}"${slash ? ' /' : ''}>`);
}

/** Where a `data-to` leads: a page, the game, a document or an outside address, with an optional `#section`. */
function hrefOf(to) {
  const [name, hash] = String(to).split('#');
  const link = siteHref(name);
  if (!link) throw new Error(`site page: nowhere to send "${to}"`);
  return { href: hash ? `${link.href}#${hash}` : link.href, outside: link.outside };
}

/**
 * Fill a page's keys. `data-t="page.name"` on an empty element gives it its words; `data-t-<attr>="page.name"` sets
 * an attribute; `data-to="page"` and `data-dl="windows"` give a link its address; `data-art="hero-back"` gives a
 * picture its file and its size.
 * @param {string} html
 */
export function fillSiteKeys(html) {
  let out = html.replace(/<[a-zA-Z][^>]*\sdata-(?:to|dl|art|t-[a-z-]+)="[^"]*"[^>]*>/g, (tag) => {
    let next = tag;
    for (const [, attr, ref] of tag.matchAll(/\sdata-t-([a-z-]+)="([^"]*)"/g)) {
      if (!SITE_WORD_ATTRS.includes(attr)) throw new Error(`site page: words cannot go into the attribute "${attr}"`);
      next = setAttr(next, attr, wordOf(ref));
    }
    const to = /\sdata-to="([^"]*)"/.exec(tag)?.[1];
    if (to) {
      const link = hrefOf(to);
      next = setAttr(next, 'href', link.href);
      if (link.outside) next = setAttr(next, 'rel', 'noopener');
    }
    const file = /\sdata-dl="([^"]*)"/.exec(tag)?.[1];
    if (file) {
      const address = /** @type {Record<string, string>} */ (DOWNLOADS)[file];
      if (!address) throw new Error(`site page: no download named "${file}"`);
      next = setAttr(setAttr(next, 'href', address), 'rel', 'noopener');
    }
    const picture = /\sdata-art="([^"]*)"/.exec(tag)?.[1];
    if (picture) {
      const art = siteArt(picture);
      if (!art) throw new Error(`site page: no picture named "${picture}"`);
      next = setAttr(next, 'src', `../${SITE_ART_DIR}/${picture}.png?v=${art.mark}`);
      next = setAttr(setAttr(next, 'width', String(art.width)), 'height', String(art.height));
      if (!/\salt="/.test(next)) next = setAttr(next, 'alt', '');
      next = setAttr(next, 'decoding', 'async');
    }
    return next;
  });
  const named = [...out.matchAll(/\sdata-t="([^"]*)"/g)].map((found) => found[1]);
  const filled = [];
  out = out.replace(
    /(<([a-zA-Z][a-zA-Z0-9]*)\b[^>]*\sdata-t="([^"]*)"[^>]*>)(<\/\2>)/g,
    (_all, open, _name, ref, close) => {
      filled.push(ref);
      return `${open}${wordOf(ref)}${close}`;
    },
  );
  // words go only into an element that holds nothing: one with children or text of its own would be overwritten or skipped
  for (const ref of filled) named.splice(named.indexOf(ref), 1);
  if (named.length) throw new Error(`site page: "${named[0]}" sits on an element that is not empty`);
  return out;
}

/** One link of a menu: its words by key, its address by name, marked when it is the page being read. */
function menuLink(to, wordKey, { current = false, cls = '' } = {}) {
  const here = current ? ' aria-current="page"' : '';
  const kind = cls ? ` class="${cls}"` : '';
  return `<a${kind} data-to="${to}" data-t="shell.${wordKey}"${here}></a>`;
}

const NAV_WORDS = Object.freeze({
  game: 'navGame',
  world: 'navWorld',
  news: 'navNews',
  guide: 'navGuide',
  support: 'navSupport',
  status: 'navStatus',
  download: 'navDownload',
  credits: 'navCredits',
  account: 'navAccount',
  halls: 'navHalls',
  play: 'navPlayLong',
  terms: 'navTerms',
  privacy: 'navPrivacy',
  source: 'navSource',
  discord: 'navDiscord',
  panel: 'navPanel',
});
const FOOT_HEADS = Object.freeze({ play: 'footPlay', game: 'footGame', help: 'footHelp', about: 'footAbout' });

/** The tab's icon and a home screen's: the mark, drawn small by the build. */
function iconTags() {
  const address = (/** @type {string} */ name) => `../${SITE_ART_DIR}/${name}.png?v=${siteArt(name).mark}`;
  return [
    { tag: 'link', attrs: { rel: 'icon', type: 'image/png', sizes: '64x64', href: address('icon-tab') }, injectTo: 'head' },
    { tag: 'link', attrs: { rel: 'apple-touch-icon', href: address('icon-touch') }, injectTo: 'head' },
  ];
}

/**
 * The top of every page: the night behind it, the skip link, and the bar with the logo, the menu, Account and Play.
 * On a narrow screen the menu folds behind a tick box and its label, so it folds with no script and nothing jumps
 * when one arrives; there the menu also holds the way to Account, which the bar has no room for.
 */
export function siteTop(page) {
  const links = SITE_NAV.map((id) => menuLink(id, NAV_WORDS[id], { current: id === page.id })).join('\n      ');
  return `<div class="night" aria-hidden="true"></div>
  <a class="skip" href="#main" data-t="shell.skip"></a>
  <header class="bar" id="bar">
    <a class="bar-brand" data-to="home" data-t-aria-label="shell.brand">
      <img data-art="logo-bar" />
    </a>
    <input class="bar-check" id="bar-check" type="checkbox" aria-controls="bar-nav" data-t-aria-label="shell.menu" />
    <label class="btn small bar-toggle" for="bar-check" aria-hidden="true" data-t="shell.menu"></label>
    <nav id="bar-nav" data-t-aria-label="shell.navLabel">
      ${links}
      ${menuLink('account', 'navAccount', { cls: 'nav-account' })}
    </nav>
    <div class="bar-acts">
${menuLink('account', 'navAccount', { cls: 'btn small bar-account' })}
      ${menuLink('play', 'navPlay', { cls: 'btn primary small bar-play' })}
    </div>
  </header>`;
}

/**
 * The foot of every page: a line of dark woods, the logo and what the game is, four columns of links, the ways to
 * support it, the language, the fan-project line and the build.
 */
export function siteFoot(sha = '') {
  const columns = SITE_FOOT.map(
    (column) => `<div>
        <h2 data-t="shell.${FOOT_HEADS[column.head]}"></h2>
        <ul>
          ${column.items.map((item) => `<li>${menuLink(item.to, NAV_WORDS[item.to])}</li>`).join('\n          ')}
        </ul>
      </div>`,
  ).join('\n      ');
  const build = sha ? `<span class="foot-build"><span data-t="shell.footBuild"></span> ${escapeHtml(sha)}</span>` : '';
  return `<footer class="foot">
    <img class="foot-ridge" data-art="foot-ridge" />
    <div class="foot-in">
      <div class="foot-top">
        <div class="foot-brand">
          <img data-art="logo-foot" loading="lazy" />
          <p data-t="shell.footAbout2"></p>
          <div class="foot-asks">
            <a class="btn small" href="${SITE_LINKS.discord}" rel="noopener" data-glyph="talk"><span data-t="shell.navDiscord"></span></a>
            <a class="btn small" href="${SITE_LINKS.patreon}" rel="noopener"><i class="supmark supmark-patreon" aria-hidden="true"></i><span data-t="shell.supportPatreon"></span></a>
            <a class="btn small" href="${SITE_LINKS.kofi}" rel="noopener"><i class="supmark supmark-kofi" aria-hidden="true"></i><span data-t="shell.supportKofi"></span></a>
          </div>
        </div>
        <nav class="foot-cols" data-t-aria-label="shell.footLabel">
      ${columns}
        </nav>
      </div>
      <div class="foot-end">
        <p class="foot-fan" data-t="shell.footFan"></p>
        <label class="foot-lang"><span data-t="shell.footLanguage"></span>
          <select id="site-lang"></select>
        </label>
      </div>
      <p class="foot-line"><span data-t="shell.brand"></span>${build}</p>
    </div>
  </footer>`;
}

/**
 * What a live page tells a search engine and a chat that shows a link as a card: its one true address, its name,
 * what it is, and the site's picture. A page that is not live says none of it.
 * @param {import('../src/site/siteMap.js').SitePage} page
 */
export function shareTags(page) {
  const address = `${SITE_ORIGIN}/${page.dir}/`;
  const picture = siteArt('share');
  const said = [
    ['og:type', 'website'],
    ['og:site_name', siteWord('shell.brand')],
    ['og:title', siteWord(`${page.id}.title`)],
    ['og:description', siteWord(`${page.id}.desc`)],
    ['og:url', address],
    ['og:image', `${SITE_ORIGIN}/${SITE_ART_DIR}/share.png?v=${picture.mark}`],
    ['og:image:width', String(picture.width)],
    ['og:image:height', String(picture.height)],
  ];
  return [
    { tag: 'link', attrs: { rel: 'canonical', href: address }, injectTo: 'head' },
    ...said.map(([property, content]) => ({ tag: 'meta', attrs: { property, content: String(content ?? '') }, injectTo: 'head' })),
    { tag: 'meta', attrs: { name: 'twitter:card', content: 'summary_large_image' }, injectTo: 'head' },
  ];
}

/**
 * A site page made whole: its top and foot laid in, its keys filled, its entry and its look attached.
 * Returns Vite's `{ html, tags }`.
 * @param {string} html @param {import('../src/site/siteMap.js').SitePage} page
 * @param {{ sha?: string, tokens?: string, fonts?: string, live?: boolean, dev?: boolean }} [opts]
 */
export function transformSitePage(html, page, { sha = '', tokens = SITE_SKIN.tokens, fonts = SITE_FONTS_URL, live = SITE_LIVE, dev = false } = {}) {
  for (const mark of ['<!--site:top-->', '<!--site:foot-->'])
    if (!html.includes(mark)) throw new Error(`site page ${page.dir}: no ${mark}`);
  // a page loads one module, the entry the map names for it: the page says so itself, so a reader of the file sees it
  const scripts = [...html.matchAll(/<script\b[^>]*>/g)].map((found) => found[0]);
  if (scripts.length !== 1 || scripts[0] !== `<script type="module" src="../src/site/pages/${page.entry}">`)
    throw new Error(`site page ${page.dir}: its one script must be ../src/site/pages/${page.entry}`);
  const laid = html
    .replace('<!--site:top-->', siteTop(page))
    .replace('<!--site:foot-->', siteFoot(sha))
    .replace('<!--site:chart-->', () => worldChartSvg(`../${SITE_ART_DIR}/chart-tamriel.png?v=${siteArt('chart-tamriel').mark}`))
    .replace(/<body(\s[^>]*)?>/, (_all, rest = '') => `<body${rest} data-page="${page.id}">`);
  // a page carries the glyphs its own markup names and the few its scripts draw, not the whole set
  const glyphs = [...SCRIPT_GLYPHS, ...[...laid.matchAll(/\sdata-glyph="([a-z-]+)"/g)].map((found) => found[1])];
  const ink = tokens.match(/--ink:\s*(#[0-9a-fA-F]{6})/)?.[1];
  return {
    html: fillSiteKeys(laid),
    tags: [
      { tag: 'style', attrs: { id: 'enhanced-tokens' }, children: tokens, injectTo: 'head-prepend' },
      { tag: 'meta', attrs: { 'http-equiv': 'Content-Security-Policy', content: sitePolicy(page, { dev }) }, injectTo: 'head-prepend' },
      { tag: 'style', attrs: { id: 'pixel-five' }, children: SITE_SKIN.face, injectTo: 'head' },
      { tag: 'style', attrs: { id: 'pixel-ground' }, children: SITE_SKIN.ground, injectTo: 'head' },
      { tag: 'style', attrs: { id: 'support-marks' }, children: SITE_SKIN.marks, injectTo: 'head' },
      { tag: 'style', attrs: { id: 'site-glyphs' }, children: siteGlyphCss(glyphs), injectTo: 'head' },
      { tag: 'link', attrs: { rel: 'stylesheet', href: SITE_CSS_HREF }, injectTo: 'head' },
      // after the site's own sheet: the page gives each box its edge and room, the kit its stone and brass
      { tag: 'style', attrs: { id: 'site-kit' }, children: SITE_SKIN.kit, injectTo: 'head' },
      ...(live ? shareTags(page) : [{ tag: 'meta', attrs: { name: 'robots', content: 'noindex, nofollow' }, injectTo: 'head' }]),
      ...(ink ? [{ tag: 'meta', attrs: { name: 'theme-color', content: ink }, injectTo: 'head' }] : []),
      ...iconTags(),
      { tag: 'link', attrs: { rel: 'preconnect', href: 'https://fonts.googleapis.com' }, injectTo: 'head' },
      { tag: 'link', attrs: { rel: 'preconnect', href: 'https://fonts.gstatic.com', crossorigin: '' }, injectTo: 'head' },
      { tag: 'link', attrs: { rel: 'stylesheet', href: fonts }, injectTo: 'head' },
    ],
  };
}

/** A language's site words, cut from its string table: `{ key: text }` for the keys the site's pages read. */
export function siteLocaleTable(csvText) {
  const table = {};
  for (const [key, value] of parseStringTableCsv(String(csvText ?? '').replace(/^﻿/, '')))
    if (SITE_KEY_PREFIXES.some((prefix) => key.startsWith(prefix))) table[key] = value;
  return table;
}

/** The site's words in `code`, read off the tree; a language with no table yet answers none. */
export function readSiteLocale(code, read = (path) => readFileSync(new URL(`../${path}`, import.meta.url), 'utf8')) {
  try {
    return siteLocaleTable(read(`locales/${code}/Port_Strings.csv`));
  } catch {
    return {};
  }
}

/** The Account page's push worker: one plain file, served beside the page it belongs to. */
export const PUSH_WORKER_FILE = 'account/push-sw.js';

/** The Staff Panel: a page of its own beside the site's, English only, built from its own folder. */
export const STAFF_PANEL_DIR = 'staff';
export const STAFF_PANEL_INPUT = 'staff_panel';

/** Whether this tree holds the Staff Panel. The panel is the game's: the website's own repository has none. */
const staffPanelHere = () => existsSync(new URL(`../${STAFF_PANEL_DIR}/index.html`, import.meta.url));

/** The pages as Vite's inputs, each under its own key, and the Staff Panel beside them where the tree holds it. */
export const siteInputs = () => ({
  ...Object.fromEntries(SITE_PAGES.map((page) => [`site_${page.id}`, `${page.dir}/index.html`])),
  ...(staffPanelHere() ? { [STAFF_PANEL_INPUT]: `${STAFF_PANEL_DIR}/index.html` } : {}),
});

/** Every word a page can name, for the tests. */
export const allSiteWords = () => SITE_WORDS;

export function siteHtml() {
  let building = false;
  return {
    name: 'site-html',
    configResolved(config) {
      building = config.command === 'build';
    },
    transformIndexHtml: {
      order: 'pre',
      handler(html, ctx) {
        const page = sitePageOfPath(ctx.path);
        if (!page) return html;
        // the stamp is a build's alone: a dev serve holds whatever the last build left behind
        return transformSitePage(html, page, { sha: ctx.server ? '' : siteBuildSha(), dev: Boolean(ctx.server) });
      },
    },
    // each language's site words as a small file of its own, so a page fetches a few kilobytes and not the game's table
    buildStart() {
      if (!building) return;
      for (const code of SITE_LOCALES) {
        const table = readSiteLocale(code);
        // a language the site offers ships with its words, or the build stops: an empty file would show English under its name
        if (!Object.keys(table).length) throw new Error(`site locale: ${code} is offered and has no words`);
        this.emitFile({ type: 'asset', fileName: `${SITE_LOCALE_DIR}/${code}.json`, source: JSON.stringify(table) });
      }
      for (const name of Object.keys(SITE_ART)) this.emitFile({ type: 'asset', fileName: `${SITE_ART_DIR}/${name}.png`, source: siteArt(name).png });
      // the Account page's push worker, as it is written: a worker's address must not change with its bytes
      this.emitFile({ type: 'asset', fileName: PUSH_WORKER_FILE, source: readFileSync(new URL(`../${PUSH_WORKER_FILE}`, import.meta.url), 'utf8') });
    },
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const art = siteArt(new RegExp(`^/${SITE_ART_DIR}/([a-z0-9-]+)\\.png(?:\\?.*)?$`).exec(req.url ?? '')?.[1] ?? '');
        if (art) {
          res.setHeader('content-type', 'image/png');
          res.end(art.png);
          return;
        }
        const code = new RegExp(`^/${SITE_LOCALE_DIR}/([A-Za-z-]+)\\.json(?:\\?.*)?$`).exec(req.url ?? '')?.[1];
        if (!code || !SITE_LOCALES.includes(code)) return next();
        res.setHeader('content-type', 'application/json; charset=utf-8');
        res.end(JSON.stringify(readSiteLocale(code)));
      });
    },
  };
}
