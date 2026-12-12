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
const U = require('../../app/lib/realmUpdate.cjs');
const rd = (/** @type {string} */ f) => readFileSync(new URL(`../../${f}`, import.meta.url), 'utf8');
/** A realm that names an entrance, made up here: the app's own realms are signed in by their launchers (lib/realm.cjs). */
const SITE = Object.freeze({ ...R.realmOf({ env: { DAGGER_REALM: 'ptr' } }), entrance: 'https://www.realm.example/enter/?to=play', siteHosts: Object.freeze(['www.realm.example', 'realm.example']) });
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
function stood(realm = SITE) {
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

test('realm site: a realm with an entrance is entered by it, the entrance goes on to the game, and only the site\'s own pages are the window\'s', () => {
  assert.equal(SITE.entrance, 'https://www.realm.example/enter/?to=play');
  assert.deepEqual([...SITE.siteHosts], ['www.realm.example', 'realm.example']);
  assert.deepEqual(['https://www.realm.example/play/', 'https://realm.example/enter/', 'http://www.realm.example/play/', 'https://discord.com/oauth2/authorize', 'https://www.realm.example.evil.example/', 'file:///c:/x', 'javascript:1', ''].map((u) => S.sitePage(SITE, u)),
    [true, true, false, false, false, false, false, false]);
  assert.deepEqual(['', 'about:blank', 'https://discord.com/x', 'http://example.org/', 'file:///c:/x', 'javascript:1', 'dagger://game/x'].map(S.openVerdict), ['tab', 'tab', 'browser', 'no', 'no', 'no', 'no']);
  assert.deepEqual(['https://www.realm.example/home/', 'https://beta.daggerfalljs.dev/play/', 'file:///c:/x'].map((u) => S.navVerdict(SITE, u)), ['stay', 'browser', 'no']);
  // a developer's own server on this computer may stand in for a site, over http
  assert.deepEqual([S.hostOf('http://127.0.0.1:5173/'), S.hostOf('http://localhost/'), S.hostOf('http://192.168.1.4/')], ['127.0.0.1', 'localhost', null]);
});

test('realm site: the window opens the entrance with no bridge, stays on the site, and sends any other address to the player\'s browser (mutants: any address shown in the window)', () => {
  const { main, win, browser, loaded } = stood();
  assert.deepEqual(loaded, [SITE.entrance]);
  assert.deepEqual([win.options.webPreferences.sandbox, win.options.webPreferences.contextIsolation, win.options.webPreferences.nodeIntegration, 'preload' in win.options.webPreferences], [true, true, false, false]);
  assert.equal(win.options.title, SITE.product);
  assert.equal(main.raise('will-navigate', 'https://www.realm.example/play/'), false, 'on to the game');
  assert.equal(main.raise('will-redirect', 'https://www.realm.example/enter/?why=signed-out'), false);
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

test('realm site: the menu offers the renderer where there is a choice, marks the saved one, and a choice of the other is the only one heard', () => {
  assert.deepEqual(S.menuOf(SITE, null).map((m) => m.label), [SITE.title], 'no Graphics entry where the platform has no choice');
  /** @type {string[]} */
  const chosen = [];
  const menu = (/** @type {boolean} */ vulkan) => S.menuOf(SITE, { vulkan, choose: (b) => void chosen.push(b) }).find((m) => m.label === 'Graphics')?.submenu ?? [];
  const [d3d, vulkan] = menu(false);
  assert.deepEqual([d3d.checked, vulkan.checked, d3d.type, /Vulkan/.test(vulkan.label)], [true, false, 'radio', true]);
  d3d.click();
  assert.deepEqual(chosen, [], 'the one already running restarts nothing');
  vulkan.click();
  assert.deepEqual(chosen, ['vulkan']);
  const [d3d2, vulkan2] = menu(true);
  assert.deepEqual([d3d2.checked, vulkan2.checked], [false, true]);
  vulkan2.click();
  d3d2.click();
  assert.deepEqual(chosen, ['vulkan', 'default']);
});

test('realm update: an installed copy asks its own feed at the start and again later, a newer version is offered once and installed on a yes; a copy that cannot update asks nothing (mutants: a portable copy asks; asked at every download)', async () => {
  const INSTALLED = { packaged: true, feed: true, portable: false, off: false };
  assert.deepEqual([U.updateOff(INSTALLED), U.updateOff({ ...INSTALLED, packaged: false }), U.updateOff({ ...INSTALLED, portable: true }), U.updateOff({ ...INSTALLED, feed: false }), U.updateOff({ ...INSTALLED, off: true })],
    [null, 'not packed', 'portable', 'no feed', 'switched off']);
  const rig = (/** @type {any} */ at, /** @type {number} */ answer = 1) => {
    const updater = /** @type {any} */ (new EventEmitter());
    const seen = { checks: 0, installs: /** @type {any[]} */ ([]), boxes: /** @type {any[]} */ ([]), loaded: 0, timers: /** @type {any[]} */ ([]) };
    updater.checkForUpdates = async () => void (seen.checks += 1);
    updater.quitAndInstall = (/** @type {any[]} */ ...a) => seen.installs.push(a);
    const up = U.createRealmUpdate({
      updaterOf: () => { seen.loaded += 1; return updater; },
      dialog: { showMessageBox: async (/** @type {any[]} */ ...a) => { seen.boxes.push(a.at(-1)); return { response: answer }; } },
      product: SITE.product,
      window: () => null,
      at,
      every: (fn, ms) => seen.timers.push([fn, ms]),
    });
    return { up, updater, seen };
  };
  // a copy that cannot take an update loads no updater and asks nothing
  for (const at of [{ ...INSTALLED, packaged: false }, { ...INSTALLED, portable: true }, { ...INSTALLED, feed: false }, { ...INSTALLED, off: true }]) {
    const { up, seen } = rig(at);
    assert.equal(typeof up.start(), 'string');
    assert.deepEqual([seen.loaded, seen.checks, seen.timers.length], [0, 0, 0], JSON.stringify(at));
  }
  // an installed one: downloads by itself, installs on quit, never a prerelease or a downgrade
  const { up, updater, seen } = rig(INSTALLED, 1);
  assert.equal(up.start(), null);
  await wait(5);
  assert.deepEqual([updater.autoDownload, updater.autoInstallOnAppQuit, updater.allowPrerelease, updater.allowDowngrade], [true, true, false, false]);
  assert.deepEqual([seen.checks, seen.timers.map((t) => t[1])], [1, [U.RECHECK_MS]]);
  seen.timers[0][0]();
  await wait(5);
  assert.equal(seen.checks, 2, 'and again later');
  updater.emit('error', new Error('offline'));
  updater.emit('update-downloaded', { version: '0.2.1' });
  updater.emit('update-downloaded', { version: '0.2.1' });
  await wait(5);
  assert.equal(seen.boxes.length, 1, 'asked once');
  assert.deepEqual([seen.boxes[0].message, seen.boxes[0].buttons], [`${SITE.product} 0.2.1 is ready`, ['Restart now', 'Later']]);
  assert.deepEqual(seen.installs, [], 'Later installs nothing now: the quit does');
  const yes = rig(INSTALLED, 0);
  yes.up.start();
  yes.updater.emit('update-downloaded', { version: '0.2.1' });
  await wait(5);
  assert.deepEqual(yes.seen.installs, [[true, true]], 'Restart now installs and starts the app again');
});

test('realm site: the shell raises the site in place of the launcher, by seams that leave the main app as it was', () => {
  const main = rd('app/main.cjs');
  assert.ok(main.includes("const realmSite = REALM?.entrance ? createRealmSite({ realm: REALM, BrowserWindow, shell, dialog, session, Menu, app, graphics: () => realmGraphics() }) : null;"));
  assert.match(main, /app\.on\('web-contents-created', \(_e, contents\) => \{\n\s*\/\/[^\n]*\n\s*if \(realmSite\) \{ realmSite\.fence\(contents\); return; \}/, 'its fences come before the main app\'s own');
  assert.match(main, /if \(!isSingleInstance\) return;[^\n]*\n\s*\/\/[^\n]*\n\s*if \(realmSite\) \{\n\s*realmSite\.open\(\);\n[\s\S]{0,900}?\n\s*return;\n\s*\}\n\s*protocol\.handle\('dagger', handleDagger\);/, 'and no launcher is raised');
  // the modules ask Electron for nothing themselves: every door is handed to them
  assert.equal(/require\(/.test(rd('app/lib/realmSite.cjs')) || /require\(/.test(rd('app/lib/realmUpdate.cjs')), false);
  // the realm's own updater is started with the window, on the word the probes switch checks off with, read before a
  // realm's copy turns the main game's notice off
  assert.ok(main.includes('const realmUpdatesOff = !!process.env.DAGGER_NO_UPDATE_CHECK;\nif (REALM) process.env.DAGGER_NO_UPDATE_CHECK = \'1\';'));
  assert.match(main, /realmSite\.open\(\);\n\s*\/\/[^\n]*\n\s*startRealmUpdate\(\(\) => realmSite\.window\);/);
  assert.match(main, /function startRealmUpdate\(windowOf\) \{\n\s*return createRealmUpdate\(\{\n\s*updaterOf: \(\) => require\('electron-updater'\)\.autoUpdater,/);
  assert.ok(main.includes('off: realmUpdatesOff },'));
  // and the renderer's choice is the launcher's own door, with the launcher's own restart
  assert.match(main, /vulkan: backendOption\(root, BACKEND_LAUNCH\)\.chosen === 'vulkan',\n\s*choose: \(backend\) => \{\n\s*if \(!chooseBackend\(root, backend, \{ loadConfig, saveConfig \}\)\) return;\n\s*app\.relaunch\(relaunchOptions\(restartArgs\(process\.argv\)\)\);/);
  const pack = JSON.parse(rd('app/ptr.builder.json'));
  assert.deepEqual([pack.win.target, 'portable' in pack, /^\d+\.\d+\.\d+$/.test(pack.extraMetadata.version)], [['nsis'], false, true], 'an installer alone, which can update itself, with a version of its own');
  assert.deepEqual(pack.files.filter((/** @type {any} */ f) => typeof f === 'object').at(-1), { from: 'stage-ptr', to: '.', filter: ['**/*'] }, 'packed from the staged copy of the shell (scripts/ptrShell.mjs)');
});
