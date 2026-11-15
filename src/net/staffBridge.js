// @ts-check
// THE STAFF WEB PANEL'S BRIDGE. The game's staff hook (staffHook.js) speaks in messages on its own window, to a
// panel that runs inside the game's page. The web panel is a page of its own, so this bridge stands in the game's
// page for it. It speaks to one window only: the panel that framed this page, or opened it. No other page of the
// site hears it or is heard by it. The bridge holds no session and decides nothing: the hook's own checks stand,
// and a follow token is still minted by the panel, on its staff session.

import { pageHas } from '../systems/pageQuery.js';

/** What marks a message as the bridge's own, between the game's page and the panel's. */
export const STAFF_BRIDGE_MARK = 'dfoStaffBridge';
/** The words the bridge remembers having spoken, at most, so it never carries its own words back. */
export const BRIDGE_ECHO_MAX = 64;
/** Where the panel keeps its staff session in its own tab's storage. The game reads it nowhere. */
export const STAFF_SESSION_KEY = 'dfo.staff.session';
/** The name the panel gives its own tab. A tab keeps its name when its address changes, and a tab it opens has none. */
export const STAFF_PANEL_TAB = 'dfo-staff-panel';

/** The window that asked for this page: the one that frames it, else the one that opened it, else null. @param {any} win */
export function bridgePeer(win) {
  try {
    if (win?.parent && win.parent !== win) return win.parent;
    return win?.opener ?? null;
  } catch {
    return null;
  }
}

/** Whether a game page should start the bridge: its address asks (`?staff`) and a window asked for the page. @param {any} win */
export function staffBridgeWanted(win) {
  try {
    return pageHas('staff', win?.location?.search ?? '') && !!bridgePeer(win);
  } catch {
    return false;
  }
}

/**
 * Whether a game page holds a copy of another tab's staff session. A browser hands a tab that a page opened a copy of
 * that page's tab storage, so a tab opened from a panel's tab, by any page, starts with the panel's session. A frame
 * shares the panel's own storage, and a tab the panel named is the panel's own tab, taken to the game by its address:
 * neither holds a copy. The game's entry asks the same of its own window before it loads anything.
 * @param {any} win
 */
export function holdsCopiedSession(win) {
  try {
    const framed = !!win?.parent && win.parent !== win;
    return pageHas('staff', win?.location?.search ?? '') && !framed && !!win?.opener && win.name !== STAFF_PANEL_TAB;
  } catch {
    return false;
  }
}

/**
 * Drop the copy of the staff session from a game tab that holds one. The game has no use for it and would hold it
 * after the panel is closed. The panel opens its tabs without a copy, so this is the second line.
 * @param {any} win
 */
export function dropCopiedSession(win) {
  try {
    if (holdsCopiedSession(win)) win.sessionStorage?.removeItem?.(STAFF_SESSION_KEY);
  } catch {
    /* a tab with no storage holds no copy */
  }
}

/**
 * Start the bridge on a game window. Answers `stop()`, or null where no window asked for this page.
 * @param {any} win
 */
export function startStaffBridge(win) {
  dropCopiedSession(win);
  const origin = win?.location?.origin;
  const peer = bridgePeer(win);
  if (!peer || typeof origin !== 'string' || !origin || origin === 'null') return null;
  /** The words this bridge spoke on the window, each until the window hands it back. */
  const spoken = /** @type {string[]} */ ([]);
  const toPanel = (/** @type {object} */ said) => {
    try {
      peer.postMessage({ [STAFF_BRIDGE_MARK]: 1, said }, origin);
    } catch {
      /* a panel that has gone hears nothing */
    }
  };
  const heard = (/** @type {any} */ event) => {
    if (event?.origin !== origin) return;
    const data = event.data;
    if (event.source === peer) {
      // the panel's word, spoken on this window as the hook expects
      const said = data?.[STAFF_BRIDGE_MARK] === 1 ? data.said : null;
      if (!said || typeof said.dfoStaff !== 'string') return;
      spoken.push(JSON.stringify(said));
      if (spoken.length > BRIDGE_ECHO_MAX) spoken.shift();
      win.postMessage(said, origin);
      return;
    }
    if (event.source !== win || !data || typeof data.dfoStaff !== 'string') return;
    const echo = spoken.indexOf(JSON.stringify(data));
    if (echo >= 0) {
      spoken.splice(echo, 1);
      return;
    }
    toPanel(data);
  };
  let stopped = false;
  const stop = () => {
    if (stopped) return;
    stopped = true;
    win.removeEventListener('message', heard);
    toPanel({ dfoStaff: 'bridge', on: false });
  };
  win.addEventListener('message', heard);
  win.addEventListener('pagehide', stop);
  toPanel({ dfoStaff: 'bridge', on: true });
  return stop;
}
