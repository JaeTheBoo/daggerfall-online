// A realm entered through its own website. The app's one window shows the site's entrance, where the player signs in
// with Discord as on the web, and the site takes them on to the game: the same pages and the same session a browser
// would hold, kept in this app's own folder. The window has no bridge to the computer: the site's pages are not ours
// to ship, so they get a plain browser's reach and nothing more.
//
// Discord is never shown here. The entrance opens a blank tab on the press and then hands it Discord's address; the
// tab stays hidden, its address goes to the player's own browser, where Discord already knows them, and the entrance
// waits for the account service's word as it does on the web.
'use strict';

/** The host of an address the window may meet: https, or http on this computer for a developer's own server. */
function hostOf(url) {
  try {
    const u = new URL(String(url));
    const local = u.hostname === '127.0.0.1' || u.hostname === 'localhost';
    return u.protocol === 'https:' || (u.protocol === 'http:' && local) ? u.hostname : null;
  } catch {
    return null;
  }
}

/** Whether `url` is a page of the realm's site: the only pages the window itself shows. */
function sitePage(realm, url) {
  const host = hostOf(url);
  return !!host && Array.isArray(realm?.siteHosts) && realm.siteHosts.includes(host);
}

/**
 * What becomes of a window the site asks for: `tab` for the blank one its sign-in opens on the press, `browser` for
 * an address the player's own browser opens, `no` for anything else.
 */
function openVerdict(url) {
  if (url === '' || url === 'about:blank') return 'tab';
  return hostOf(url) ? 'browser' : 'no';
}

/** What becomes of a navigation the window's own page starts: `stay` on the site, `browser` past it, `no` else. */
function navVerdict(realm, url) {
  if (sitePage(realm, url)) return 'stay';
  return hostOf(url) ? 'browser' : 'no';
}

/** How long after its address was handed on a hidden tab is closed, in milliseconds. */
const TAB_CLOSE_MS = 150;
/**
 * The app's menu: the realm's own entries and, where a renderer can be chosen, the Graphics choice. A choice is
 * saved and the app restarts on it: Chromium takes its renderer at launch or never.
 * @param {any} realm @param {{ vulkan: boolean, choose: (backend: 'default'|'vulkan') => void } | null} graphics
 */
function menuOf(realm, graphics) {
  const pick = (/** @type {'default'|'vulkan'} */ backend) => ({
    label: backend === 'vulkan' ? 'Vulkan (restarts the app)' : 'Direct3D, the default (restarts the app)',
    type: 'radio',
    checked: (backend === 'vulkan') === !!graphics?.vulkan,
    click: () => { if ((backend === 'vulkan') !== !!graphics?.vulkan) graphics?.choose(backend); },
  });
  return [
    { label: realm.title, submenu: [{ role: 'reload' }, { role: 'togglefullscreen' }, { type: 'separator' }, { role: 'quit' }] },
    ...(graphics ? [{ label: 'Graphics', submenu: [pick('default'), pick('vulkan')] }] : []),
  ];
}

/** The options of the hidden tab a sign-in opens: never seen, and no more able than the window that asked. */
const TAB_OPTIONS = Object.freeze({ show: false, width: 480, height: 320, skipTaskbar: true, webPreferences: { sandbox: true, contextIsolation: true, nodeIntegration: false } });

/**
 * The realm's site in the app. `fence(contents)` is laid on every page the app makes (main.cjs web-contents-created);
 * `open()` raises the window, or shows the one that stands.
 * `graphics`, where the platform has a choice of renderer, answers `{ vulkan, choose(backend) }`: whether Vulkan is the
 * saved choice, and the door that saves one and restarts the app (lib/graphicsBackend.cjs).
 * @param {{ realm: any, BrowserWindow: any, shell: any, dialog: any, session: any, Menu: any, app: any, icon?: string|null,
 *   graphics?: (() => { vulkan: boolean, choose: (backend: 'default'|'vulkan') => void } | null) | null }} io
 */
function createRealmSite({ realm, BrowserWindow, shell, dialog, session, Menu, app, icon = null, graphics = null }) {
  /** @type {any} */
  let win = null;
  const isMain = (contents) => !!win && !win.isDestroyed() && win.webContents === contents;
  const outside = (url) => {
    if (hostOf(url)) shell.openExternal(String(url)).catch?.(() => {});
  };
  /** A hidden tab was told an address: the player's browser takes it, and the tab goes. */
  const handOver = (contents, url) => {
    if (contents.isDestroyed?.() || contents._realmHanded) return;
    contents._realmHanded = true;
    outside(url);
    // closed a moment later: a window torn down inside its own navigation's callback takes the app with it
    setTimeout(() => {
      const tab = contents.isDestroyed?.() ? null : BrowserWindow.fromWebContents(contents);
      if (tab && !tab.isDestroyed()) tab.close();
    }, TAB_CLOSE_MS);
  };

  function fence(contents) {
    contents.setWindowOpenHandler(({ url }) => {
      const verdict = isMain(contents) ? openVerdict(url) : 'no';
      if (verdict === 'tab') return { action: 'allow', overrideBrowserWindowOptions: TAB_OPTIONS };
      if (verdict === 'browser') outside(url);
      return { action: 'deny' };
    });
    const leave = (e, url) => {
      if (isMain(contents)) {
        const verdict = navVerdict(realm, url);
        if (verdict === 'stay') return;
        e.preventDefault();
        if (verdict === 'browser') outside(url);
        return;
      }
      e.preventDefault();
      handOver(contents, url);
    };
    contents.on('will-navigate', leave);
    contents.on('will-redirect', leave);
    // an address a hidden tab was given by the page that opened it raises no will-navigate on some paths
    contents.on('did-start-navigation', (_e, url, _inPlace, isMainFrame) => {
      if (isMain(contents) || !isMainFrame || url === 'about:blank' || url === '') return;
      handOver(contents, url);
    });
  }

  function open() {
    if (win && !win.isDestroyed()) {
      if (win.isMinimized()) win.restore();
      win.focus();
      return win;
    }
    // a page of the site may ask what a browser lets it ask; no other page is granted anything
    const granted = (wc, url) => sitePage(realm, url || wc?.getURL?.() || '');
    session.defaultSession.setPermissionRequestHandler((wc, _permission, callback, details) => callback(granted(wc, details?.requestingUrl)));
    session.defaultSession.setPermissionCheckHandler((wc, _permission, origin) => granted(wc, origin));
    Menu.setApplicationMenu(Menu.buildFromTemplate(menuOf(realm, graphics?.() ?? null)));
    win = new BrowserWindow({
      width: 1280,
      height: 800,
      backgroundColor: '#0a0c11',
      title: realm.product,
      autoHideMenuBar: true,
      ...(icon ? { icon } : {}),
      webPreferences: { sandbox: true, contextIsolation: true, nodeIntegration: false },
    });
    const said = win;
    // the site's own titles would name the web page; the window keeps the app's name
    said.on('page-title-updated', (e) => e.preventDefault());
    said.webContents.on('did-fail-load', async (_e, code, text, _url, isMainFrame) => {
      if (!isMainFrame || code === -3 || said.isDestroyed()) return;
      const { response } = await dialog.showMessageBox(said, {
        type: 'warning',
        message: `${realm.title} could not be reached`,
        detail: `${text || 'The page did not load.'}\nCheck your connection, then try again.`,
        buttons: ['Try again', 'Quit'],
        defaultId: 0,
        cancelId: 1,
      });
      if (said.isDestroyed()) return;
      if (response === 0) said.loadURL(realm.entrance).catch(() => {});
      else app.quit();
    });
    said.on('closed', () => {
      if (win === said) win = null;
    });
    said.loadURL(realm.entrance).catch(() => {});
    return said;
  }

  return { fence, open, get window() { return win; } };
}

module.exports = { hostOf, sitePage, openVerdict, navVerdict, menuOf, createRealmSite, TAB_OPTIONS, TAB_CLOSE_MS };
