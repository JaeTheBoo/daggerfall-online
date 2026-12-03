// The updates of a realm's copy that is entered through its website (lib/realmSite.cjs). Its game is the site's and
// is always the newest; this is for the app itself. An installed copy asks its own feed (the build's `publish`, a
// realm's own address, never the main app's) as it starts and now and then after: a newer version is downloaded
// behind the game, the player is asked once to restart into it, and it is installed when the app closes either way.
// A copy that cannot take an update (unpacked, portable, with no feed packed in) asks nothing.
'use strict';

/** How long after a check the next one is made, in milliseconds. */
const RECHECK_MS = 30 * 60 * 1000;

/**
 * Why this copy asks for no update, or null where it does.
 * @param {{ packaged: boolean, feed: boolean, portable: boolean, off: boolean }} at
 */
function updateOff({ packaged, feed, portable, off }) {
  if (off) return 'switched off';
  if (!packaged) return 'not packed';
  if (portable) return 'portable';
  return feed ? null : 'no feed';
}

/** The box that says a newer version is ready. @param {string} product @param {string|null} version */
const readyAsk = (product, version) => ({
  type: 'info',
  message: `${product} ${version ?? ''} is ready`.replace(/\s+/g, ' ').trim(),
  detail: 'Restart to use the new version now. It is installed when you close the app in any case.',
  buttons: ['Restart now', 'Later'],
  defaultId: 0,
  cancelId: 1,
});

/**
 * `updaterOf` answers electron-updater's own updater, and is asked only by a copy that checks.
 * @param {{ updaterOf: () => any, dialog: any, product: string, window: () => any, at: Parameters<typeof updateOff>[0],
 *   log?: (line: string) => void, every?: (fn: () => void, ms: number) => any }} io
 */
function createRealmUpdate({ updaterOf, dialog, product, window, at, log = () => {}, every = (fn, ms) => { const t = setInterval(fn, ms); t.unref?.(); return t; } }) {
  let asked = false;
  /** @type {any} */
  let updater = null;
  const check = () => Promise.resolve().then(() => updater.checkForUpdates()).catch((e) => log(`[update] the check failed: ${e?.message ?? e}`));

  /** Starts the checks. Answers why none is made, or null. */
  function start() {
    const why = updateOff(at);
    if (why) {
      log(`[update] no check: ${why}`);
      return why;
    }
    updater = updaterOf();
    updater.autoDownload = true;
    updater.autoInstallOnAppQuit = true;
    updater.allowPrerelease = false;
    updater.allowDowngrade = false;
    updater.logger = null;
    updater.on('error', (e) => log(`[update] ${e?.message ?? e}`));
    updater.on('update-downloaded', async (info) => {
      if (asked) return;
      asked = true;
      const win = window();
      const box = readyAsk(product, typeof info?.version === 'string' ? info.version : null);
      const { response } = await (win && !win.isDestroyed() ? dialog.showMessageBox(win, box) : dialog.showMessageBox(box));
      if (response === 0) updater.quitAndInstall(true, true);
    });
    check();
    every(check, RECHECK_MS);
    return null;
  }

  return { start };
}

module.exports = { createRealmUpdate, updateOff, readyAsk, RECHECK_MS };
