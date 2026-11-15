// @ts-check
// The panel's end of the bridge to game pages (src/net/staffBridge.js). The panel speaks only with game pages it
// asked for itself: a frame of its own page, or a tab it opened. It answers the words only a staff session can: a
// follow token for a room, Hide me turned on or off, and the tags over players staff are watching. A message from
// any other window, of this site or not, is not read.
import { STAFF_BRIDGE_MARK, STAFF_SESSION_KEY } from '../../src/net/staffBridge.js';

/** How long the tags a game asks for are kept before the panel reads them again, ms. */
export const TAGS_KEPT_MS = 30_000;

/** The rows of a tags answer the game reads, at most (src/net/staffHook.js TAGS_MAX). */
export const TAG_ROWS_MAX = 200;
/** The pages of open cases one tags answer reads, at most: enough for every row the game reads. */
export const CASE_PAGES_MAX = 8;

/** Every open case this member may see, a page at a time, until the service names no next page. */
async function openCases(/** @type {(path: string, body?: object) => Promise<any>} */ call) {
  const rows = [];
  let from = 0;
  for (let i = 0; i < CASE_PAGES_MAX; i++) {
    const page = await call('/v1/staff/cases', { poll: true, ...(from ? { from } : {}) });
    if (!page.ok) break;
    rows.push(...(page.data.cases ?? []));
    if (!Number.isSafeInteger(page.data.next) || page.data.next <= from) break;
    from = page.data.next;
  }
  return rows;
}

/**
 * The tags the game draws over players: every open case's account at its level, and every watched account, with the
 * member's own view settings (the `nameplates` part of Your settings: `dist`, `esp`, `lines`, as the game reads them).
 * A watched account is never cut for a case: the cases fill what the watchlist leaves of the rows the game reads.
 * @param {(path: string, body?: object) => Promise<any>} call
 */
export async function staffTags(call) {
  const [cases, watch, settings] = await Promise.all([openCases(call), call('/v1/staff/watch', { poll: true }), call('/v1/staff/settings', { poll: true })]);
  const watched = [];
  for (const each of watch.ok ? (watch.data.watch ?? []) : []) {
    const sub = each?.sub ?? each?.target;
    if (sub) watched.push({ sub, level: null, why: '', watch: true });
  }
  const list = [];
  for (const each of cases.slice(0, TAG_ROWS_MAX - watched.length)) if (each?.target) list.push({ sub: each.target, level: each.level ?? null, why: String(each.why ?? '').slice(0, 80), watch: false });
  const plates = settings.ok ? settings.data.settings?.nameplates : null;
  return { dist: plates?.dist, esp: plates?.esp !== false, lines: plates?.lines !== false, list: [...list, ...watched] };
}

/**
 * Open the bridge on the panel's window. `call` asks a staff route on the panel's session. Answers `frame(element)`
 * and `open(url)`, which each make a game page this panel asked for and answer the name it is spoken to by;
 * `send(said, tab)` to speak to those pages (every one that has answered, or one); `on(word, fn)` to hear a word;
 * `tabs()` the pages that have answered; `drop(tab)`; and `close()`.
 * @param {{ call: (path: string, body?: object) => Promise<any>, win?: any, now?: () => number }} io
 */
export function createPanelBridge({ call, win = globalThis.window, now = () => Date.now() }) {
  const origin = win?.location?.origin;
  if (typeof win?.addEventListener !== 'function' || typeof origin !== 'string' || !origin || origin === 'null') return null;
  /** @type {Map<string, Set<(said: any, tab: string) => void>>} */
  const ears = new Map();
  /** The game pages this panel asked for, each by the way its window is found. */
  const peers = /** @type {Map<string, () => any>} */ (new Map());
  const live = /** @type {Set<string>} */ (new Set());
  let minted = 0;
  let tags = /** @type {{ at: number, said: any }|null} */ (null);
  const windowOf = (/** @type {string} */ tab) => {
    try {
      return peers.get(tab)?.() ?? null;
    } catch {
      return null;
    }
  };
  const drop = (/** @type {string} */ tab) => {
    peers.delete(tab);
    live.delete(tab);
  };
  // A frame has no window until it is on the page, and has none again once it is off: a word for it then is not
  // sent, and the frame is kept. A tab that was closed is forgotten.
  const post = (/** @type {string} */ tab, /** @type {object} */ said) => {
    const peer = windowOf(tab);
    if (!peer) return undefined;
    if (peer.closed) return drop(tab);
    try {
      return peer.postMessage({ [STAFF_BRIDGE_MARK]: 1, said }, origin);
    } catch {
      return undefined;
    }
  };
  const send = (/** @type {object} */ said, /** @type {string|null} */ tab = null) => {
    for (const each of tab == null ? [...live] : [tab]) post(each, said);
  };

  const heard = async (/** @type {any} */ event) => {
    if (event?.origin !== origin || !event.source) return;
    const tab = [...peers.keys()].find((each) => windowOf(each) === event.source);
    const said = event.data?.[STAFF_BRIDGE_MARK] === 1 ? event.data.said : null;
    if (!tab || !said || typeof said.dfoStaff !== 'string') return;
    if (said.dfoStaff === 'bridge') {
      if (said.on) live.add(tab);
      else live.delete(tab);
    } else if (said.dfoStaff === 'token' && !('tok' in said)) {
      const made = await call('/v1/staff/follow', { sub: said.sub, room: said.room ?? null });
      send({ dfoStaff: 'token', sub: said.sub, room: said.room, tok: made.ok ? made.data.token : null }, tab);
    } else if (said.dfoStaff === 'hide' && !('ok' in said)) {
      const done = await call('/v1/staff/hide', { on: said.on === true });
      send({ dfoStaff: 'hide', on: said.on === true, ok: done.ok }, tab);
      if (done.ok) send({ dfoStaff: 'relink' });
    } else if (said.dfoStaff === 'tags?') {
      if (!tags || now() - tags.at > TAGS_KEPT_MS) tags = { at: now(), said: await staffTags(call) };
      send({ dfoStaff: 'tags', ...tags.said }, tab);
    }
    for (const fn of ears.get(said.dfoStaff) ?? []) fn(said, tab);
  };
  win.addEventListener('message', heard);

  return {
    send,
    /** @param {string} word @param {(said: any, tab: string) => void} fn */
    on(word, fn) {
      if (!ears.has(word)) ears.set(word, new Set());
      ears.get(word)?.add(fn);
      return () => ears.get(word)?.delete(fn);
    },
    tabs: () => [...live],
    /** A frame of this page that shows the game. @param {{ contentWindow: any }} element */
    frame(element) {
      const tab = `frame-${++minted}`;
      peers.set(tab, () => element.contentWindow);
      return tab;
    },
    /**
     * Open the game in a tab of its own, which keeps this page as its opener. Null where the browser opened none.
     * A browser hands the new tab a copy of this tab's storage as it stands at the call. So the staff session is out
     * of the storage for the length of the call, and the tab is born without one.
     * @param {string} url
     */
    open(url) {
      let store = null;
      let session = null;
      try {
        store = win.sessionStorage;
        session = store.getItem(STAFF_SESSION_KEY);
        store.removeItem(STAFF_SESSION_KEY);
      } catch {
        session = null;
      }
      let opened = null;
      try {
        opened = win.open(url, '_blank');
      } finally {
        try {
          if (session !== null) store.setItem(STAFF_SESSION_KEY, session);
        } catch {
          /* the panel holds its session in memory as well */
        }
      }
      if (!opened) return null;
      const tab = `tab-${++minted}`;
      peers.set(tab, () => opened);
      return tab;
    },
    drop,
    close() {
      win.removeEventListener('message', heard);
      peers.clear();
      live.clear();
    },
  };
}
