// @ts-check
// THE STAFF WEB PANEL'S BRIDGE. The game's staff hook (staffHook.js) speaks in messages on its own window, to a
// panel that runs inside the game's page. The web panel is a page of its own, so this bridge stands in the game's
// page for it: every staff word the game says is carried to the panel on a channel only this site's pages can open,
// and every word the panel says is spoken on the game's window as the hook expects. The bridge holds no session and
// decides nothing: the hook's own checks stand, and a follow token is still minted by the panel, on its staff session.

/** The channel's name. Only pages of this origin can open it. */
export const STAFF_CHANNEL = 'dfo-staff';
/** Where the panel says, on this device, that game pages should start the bridge. */
export const STAFF_BRIDGE_KEY = 'dfo.staff.bridge';
/** The words the bridge remembers having spoken, at most, so it never carries its own words back. */
export const BRIDGE_ECHO_MAX = 64;

/** Whether a game page should start the bridge: the address asks (`?staff`), or the panel is signed in on this device. @param {any} win */
export function staffBridgeWanted(win) {
  try {
    if (new URLSearchParams(win?.location?.search ?? '').has('staff')) return true;
    return win?.localStorage?.getItem(STAFF_BRIDGE_KEY) === '1';
  } catch {
    return false;
  }
}

/**
 * Start the bridge on a game window. Answers `stop()`, or null where the page has no channel to open.
 * @param {any} win @param {{ Channel?: any, tab?: string }} [how]
 */
export function startStaffBridge(win, { Channel = globalThis.BroadcastChannel, tab = Math.random().toString(36).slice(2, 10) } = {}) {
  const origin = win?.location?.origin;
  if (typeof Channel !== 'function' || typeof origin !== 'string' || !origin || origin === 'null') return null;
  const channel = new Channel(STAFF_CHANNEL);
  /** The words this bridge spoke on the window, each until the window hands it back. */
  const spoken = /** @type {string[]} */ ([]);
  const heard = (/** @type {any} */ event) => {
    const said = event?.data;
    if (event?.source !== win || event?.origin !== origin || !said || typeof said.dfoStaff !== 'string') return;
    const text = JSON.stringify(said);
    const echo = spoken.indexOf(text);
    if (echo >= 0) {
      spoken.splice(echo, 1);
      return;
    }
    channel.postMessage({ to: 'panel', tab, said });
  };
  channel.onmessage = (/** @type {any} */ event) => {
    const word = event?.data;
    if (word?.to !== 'game' || (word.tab != null && word.tab !== tab) || !word.said || typeof word.said.dfoStaff !== 'string') return;
    spoken.push(JSON.stringify(word.said));
    if (spoken.length > BRIDGE_ECHO_MAX) spoken.shift();
    win.postMessage(word.said, origin);
  };
  win.addEventListener('message', heard);
  channel.postMessage({ to: 'panel', tab, said: { dfoStaff: 'bridge', on: true } });
  return () => {
    win.removeEventListener('message', heard);
    channel.postMessage({ to: 'panel', tab, said: { dfoStaff: 'bridge', on: false } });
    channel.close();
  };
}
