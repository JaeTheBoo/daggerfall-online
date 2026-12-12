// @ts-check
// The Update button's source: an update this copy can put in place now, and the press that does it. In a browser that
// is a newer build on the site, asked every BUILD_POLL_MS from the page's start, in play or not. In the desktop app it
// is what the app has downloaded and can apply by itself; an update the player must download by hand shows no button.
// The press saves first, through what the running game registered; a page with no game in play has nothing to save.
import { BUILD_POLL_MS, askLiveBuildTag } from '../net/updateNotice.js';
import { BUILD_TAG } from '../buildTag.js';
import { releaseUnloadGuard } from './unloadGuard.js';
import { shellApplies, updateVersionOf } from './shellUpdates.js';

/**
 * What putting the update in place takes. 'page': the browser reloads onto the site's build. 'game': the app reloads
 * the page onto a version of the game it brought. 'code' and 'installer': the app restarts.
 * @typedef {'page'|'game'|'code'|'installer'} UpdateKind
 * @typedef {{ kind: UpdateKind, version: string|null }} ReadyUpdate
 */

/** The kinds the app names in its news; a shell that names none restarts. */
const APP_KINDS = Object.freeze(['game', 'code', 'installer']);

/** How long a press waits on a save that lands later (a realm character's, sent to the service), ms. Past it the
 *  page goes anyway: its own leave keeps the last save on the device. */
export const UPDATE_SAVE_WAIT_MS = 5_000;

/** @type {ReadyUpdate|null} */
let ready = null;
/** @type {Set<(update: ReadyUpdate|null) => void>} */
const listeners = new Set();
/** @type {{ save: () => unknown, busy: () => boolean } | null} the running game's save and what holds a press */
let game = null;
let applying = false;

/** The update ready to put in place now, or null. */
export const readyUpdate = () => ready;

/**
 * Hear each change to the ready update. Answers the unsubscribe.
 * @param {(update: ReadyUpdate|null) => void} listener
 */
export function onReadyUpdate(listener) {
  listeners.add(listener);
  return () => {
    listeners.delete(listener);
  };
}

/** @param {ReadyUpdate|null} next */
function setReady(next) {
  if (ready?.kind === next?.kind && ready?.version === next?.version) return;
  ready = next;
  for (const listener of [...listeners]) {
    try {
      listener(next);
    } catch (e) {
      console.warn('[update] a listener of the ready update threw:', e);
    }
  }
}

/**
 * The app's news: an update it holds whole and can put in place itself is ready. Answers whether it listens: false in
 * a browser, or in a shell that cannot apply one.
 * @param {any} shell  globalThis.daggerShell
 */
export function watchShellUpdates(shell) {
  if (typeof shell?.onUpdateReady !== 'function' || !shellApplies(shell)) return false;
  shell.onUpdateReady((/** @type {any} */ info) => {
    if (!info || info.manual) return;
    const kind = APP_KINDS.includes(info.kind) ? info.kind : 'installer';
    setReady({ kind, version: updateVersionOf(info) });
  });
  return true;
}

/**
 * The browser's watch: the site asked every `every` ms, the answer shared with the world's own poll. A build other
 * than this page's is ready; the site serving this page's build again (a rollback) clears it. Answers the stop.
 * @param {{ every?: number, ask?: () => Promise<string|null>, own?: string, timers?: any }} [opts]
 */
export function watchLiveBuild({
  every = BUILD_POLL_MS,
  ask = () => askLiveBuildTag(globalThis.location?.href ?? ''),
  own = BUILD_TAG,
  timers = globalThis,
} = {}) {
  const check = () =>
    Promise.resolve()
      .then(ask)
      .then(
        (tag) => {
          if (!tag || !own) return;
          setReady(tag === own ? null : { kind: 'page', version: null });
        },
        () => {},
      );
  const timer = timers.setInterval(check, every);
  return () => timers.clearInterval(timer);
}

/**
 * Start watching for updates on this page: the app's news where a shell is, else the site.
 * @param {any} [shell]  globalThis.daggerShell
 */
export function watchForUpdates(shell = globalThis.daggerShell) {
  if (shell) return watchShellUpdates(shell);
  watchLiveBuild();
  return true;
}

/**
 * The running game's part in a press: `save` writes the character (false when it cannot save here; a promise for a
 * save that lands later) and `busy` holds the press (a fight, a death screen). Answers the release, for a game that goes.
 * @param {{ save: () => unknown, busy: () => boolean }} part
 */
export function registerUpdateSave(part) {
  game = part;
  return () => {
    if (game === part) game = null;
  };
}

/** @param {unknown} saving  @param {number} wait */
function savedWithin(saving, wait) {
  if (!(saving instanceof Promise)) return Promise.resolve(saving !== false);
  /** @type {ReturnType<typeof setTimeout> | undefined} */
  let timer;
  const late = new Promise((resolve) => {
    timer = setTimeout(() => resolve(true), wait);
  });
  const landed = saving.then((answer) => answer !== false, () => false);
  return Promise.race([landed, late]).finally(() => clearTimeout(timer));
}

/**
 * The press. Answers what happened: 'none' (nothing is ready, or a press is already saving), 'held' (a fight or a
 * death screen is up), 'unsaved' (the game cannot save here), or 'going' (the page reloads or the app puts it in place).
 * @param {{ shell?: any, reload?: () => void, wait?: number }} [opts]
 * @returns {Promise<'none'|'held'|'unsaved'|'going'>}
 */
export async function applyReadyUpdate({
  shell = globalThis.daggerShell,
  reload = () => globalThis.location?.reload?.(),
  wait = UPDATE_SAVE_WAIT_MS,
} = {}) {
  const update = ready;
  if (!update || applying) return 'none';
  if (game?.busy()) return 'held';
  applying = true;
  try {
    let saved = true;
    try {
      saved = await savedWithin(game ? game.save() : true, wait);
    } catch (e) {
      console.warn('[update] the save before the update threw:', e);
      saved = false;
    }
    if (!saved) return 'unsaved';
    releaseUnloadGuard(); // the game leaves on purpose: no "Leave site?" between the player and the update
    if (update.kind === 'page') reload();
    else if (typeof shell?.applyUpdate === 'function') shell.applyUpdate();
    else shell?.restartForUpdate?.();
    return 'going';
  } finally {
    applying = false;
  }
}

/** The tests drive a fresh page per case. */
export function resetReadyUpdate() {
  ready = null;
  listeners.clear();
  game = null;
  applying = false;
}
