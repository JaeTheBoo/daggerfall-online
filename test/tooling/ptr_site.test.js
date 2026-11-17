// A realm entered through its own website (app/lib/realmSite.cjs): the app's one window shows the site's entrance,
// stays on the site's pages, and hands every other address to the player's own browser. The blank tab the entrance's
// sign-in opens stays hidden, and the address it is given (Discord's) goes to the player's browser. The module runs
// here against stand-ins for Electron's windows; the shell's wiring is held by source, since it runs in Electron.
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { EventEmitter } from 'node:events';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const R = require('../../app/lib/realm.cjs');
const S = require('../../app/lib/realmSite.cjs');
const rd = (/** @type {string} */ f) => readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8');
const PTR = R.realmOf({ env: { DAGGER_REALM: 'ptr' } });
const wait = (/** @type {number} */ ms) => new Promise((r) => setTimeout(r, ms));

/** A stand-in for a page's contents: its window-open handler kept, its events raised by the test. */
function contentsOf() {
  const c = /** @type {any} */ (new EventEmitter());
  c.opener = null;
  c.setWindowOpenHandler = (/** @type {any} */ fn) => (c.opener = fn);
  c.isDestroyed = () => false;
  c.getURL = () => c.url ?? '';
  /** Raises a navigation's event, and answers whether the page was kept from it. */
  c.raise = (/** @type {string} */ name, /** @type {any[]} */ ...args) => {
    let kept = false;
    c.emit(name, { preventDefault: () => (kept = true) }, ...args);
    return kept;
  };
  return c;
}

/** The realm's site over stand-ins: the main window's contents, the addresses handed to the browser, the tabs closed. */
function stood(realm = PTR) {
  /** @type {string[]} */
  const browser = [];
  /** @type {any[]} */
  const closed = [];
  /** @type {any[]} */
  const loaded = [];
  const main = contentsOf();
  class Win extends EventEmitter {
    constructor(/** @type {any} */ o) {
      super();
      this.options = o;
      this.webContents = main;
    }
    isDestroyed() { return false; }
    isMinimized() { return false; }
    focus() {}
    loadURL(/** @type {string} */ url) { loaded.push(url); return Promise.resolve(); }
    static fromWebContents(/** @type {any} */ c) { return { isDestroyed: () => false, close: () => closed.push(c) }; }
  }
  const noop = () => {};
  const site = S.createRealmSite({
    realm,
    BrowserWindow: Win,
    shell: { openExternal: async (/** @type {string} */ url) => void browser.push(url) },
    dialog: { showMessageBox: async () => ({ response: 1 }) },
    session: { defaultSession: { setPermissionRequestHandler: noop, setPermissionCheckHandler: noop } },
    Menu: { setApplicationMenu: noop, buildFromTemplate: (/** @type {any} */ t) => t },
    app: { quit: noop },
  });
  site.fence(main);
  const win = site.open();
  return { site, main, win, browser, closed, loaded };
}

test('realm site: the PTR is entered by its website\'s entrance, which goes on to the game, and only the site\'s own pages are the window\'s', () => {
  assert.equal(PTR.entrance, 'https://www.daggerfallonline.com/enter/?to=play');
  assert.deepEqual([...PTR.siteHosts], ['www.daggerfallonline.com', 'daggerfallonline.com']);
  assert.deepEqual(['https://www.daggerfallonline.com/play/', 'https://daggerfallonline.com/enter/', 'http://www.daggerfallonline.com/play/', 'https://discord.com/oauth2/authorize', 'https://www.daggerfallonline.com.evil.example/', 'file:///c:/x', 'javascript:1', ''].map((u) => S.sitePage(PTR, u)),
    [true, true, false, false, false, false, false, false]);
  assert.deepEqual(['', 'about:blank', 'https://discord.com/x', 'http://example.org/', 'file:///c:/x', 'javascript:1', 'dagger://game/x'].map(S.openVerdict), ['tab', 'tab', 'browser', 'no', 'no', 'no', 'no']);
  assert.deepEqual(['https://www.daggerfallonline.com/home/', 'https://beta.daggerfalljs.dev/play/', 'file:///c:/x'].map((u) => S.navVerdict(PTR, u)), ['stay', 'browser', 'no']);
  // a developer's own server on this computer may stand in for a site, over http
  assert.deepEqual([S.hostOf('http://127.0.0.1:5173/'), S.hostOf('http://localhost/'), S.hostOf('http://192.168.1.4/')], ['127.0.0.1', 'localhost', null]);
});

test('realm site: the window opens the entrance with no bridge, stays on the site, and sends any other address to the player\'s browser (mutants: any address shown in the window)', () => {
  const { main, win, browser, loaded } = stood();
  assert.deepEqual(loaded, [PTR.entrance]);
  assert.deepEqual([win.options.webPreferences.sandbox, win.options.webPreferences.contextIsolation, win.options.webPreferences.nodeIntegration, 'preload' in win.options.webPreferences], [true, true, false, false]);
  assert.equal(win.options.title, PTR.product);
  assert.equal(main.raise('will-navigate', 'https://www.daggerfallonline.com/play/'), false, 'on to the game');
  assert.equal(main.raise('will-redirect', 'https://www.daggerfallonline.com/enter/?why=signed-out'), false);
  assert.equal(main.raise('will-navigate', 'https://example.org/somewhere'), true);
  assert.equal(main.raise('will-redirect', 'https://discord.com/oauth2/authorize?x=1'), true, 'Discord is never shown in the window');
  assert.equal(main.raise('will-navigate', 'file:///c:/secrets.txt'), true);
  assert.deepEqual(browser, ['https://example.org/somewhere', 'https://discord.com/oauth2/authorize?x=1'], 'a file is handed to nobody');
  // a link the site opens in a new tab is the browser's too
  assert.deepEqual(main.opener({ url: 'https://daggerfalljs.dev/terms/' }), { action: 'deny' });
  assert.equal(browser.at(-1), 'https://daggerfalljs.dev/terms/');
  assert.deepEqual(main.opener({ url: 'javascript:alert(1)' }), { action: 'deny' });
  assert.equal(browser.length, 3);
});

test('realm site: the blank tab a sign-in opens stays hidden, and the address it is given goes to the player\'s browser, once (mutants: the tab shown; Discord loaded in the app)', async () => {
  const { site, main, browser, closed } = stood();
  const allowed = main.opener({ url: 'about:blank' });
  assert.deepEqual([allowed.action, allowed.overrideBrowserWindowOptions.show, allowed.overrideBrowserWindowOptions.webPreferences.sandbox], ['allow', false, true]);
  assert.equal(main.opener({ url: '' }).action, 'allow');
  // the tab's own page, fenced as every page the app makes is
  const tab = contentsOf();
  site.fence(tab);
  assert.deepEqual(tab.opener({ url: 'about:blank' }), { action: 'deny' }, 'a tab opens nothing');
  const discord = 'https://discord.com/oauth2/authorize?client_id=1&state=abc';
  assert.equal(tab.raise('will-navigate', discord), true, 'never loaded here');
  tab.emit('did-start-navigation', {}, discord, false, true);
  tab.emit('did-start-navigation', {}, 'about:blank', false, true);
  assert.deepEqual(browser, [discord], 'handed on once');
  await wait(S.TAB_CLOSE_MS + 80);
  assert.deepEqual(closed, [tab], 'and the tab is closed');
  // a tab told an address with no will-navigate is caught as its navigation starts
  const other = contentsOf();
  site.fence(other);
  other.emit('did-start-navigation', {}, discord, false, true);
  assert.deepEqual(browser, [discord, discord]);
  // a frame inside a page is no tab's own navigation
  const third = contentsOf();
  site.fence(third);
  third.emit('did-start-navigation', {}, 'https://example.org/frame', false, false);
  assert.equal(browser.length, 2);
});

test('realm site: the shell raises the site in place of the launcher, by seams that leave the main app as it was', () => {
  const main = rd('app/main.cjs');
  assert.ok(main.includes("const realmSite = REALM?.entrance ? createRealmSite({ realm: REALM, BrowserWindow, shell, dialog, session, Menu, app }) : null;"));
  assert.match(main, /app\.on\('web-contents-created', \(_e, contents\) => \{\n\s*\/\/[^\n]*\n\s*if \(realmSite\) \{ realmSite\.fence\(contents\); return; \}/, 'its fences come before the main app\'s own');
  assert.match(main, /if \(!isSingleInstance\) return;[^\n]*\n\s*\/\/[^\n]*\n\s*if \(realmSite\) \{\n\s*realmSite\.open\(\);\n[^\n]*\n\s*return;\n\s*\}\n\s*protocol\.handle\('dagger', handleDagger\);/, 'and no launcher is raised');
  // the module asks Electron for nothing itself: every door is handed to it
  assert.equal(/require\(/.test(rd('app/lib/realmSite.cjs')), false);
  assert.ok(rd('app/ptr.builder.json').includes('"lib/**"'), 'packed with the PTR\'s copy');
});
