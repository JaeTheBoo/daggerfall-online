// @ts-check
// The panel's end of the bridge to game pages (src/net/staffBridge.js). A game page on this device, in a frame of
// the panel or a tab of its own, carries its staff hook's words here. The panel answers the ones only a staff
// session can: a follow token for a room, Hide me turned on or off, and the tags over players staff are watching.
import { STAFF_CHANNEL, STAFF_BRIDGE_KEY } from '../../src/net/staffBridge.js';

/** How long the tags a game asks for are kept before the panel reads them again, ms. */
export const TAGS_KEPT_MS = 30_000;

/**
 * The tags the game draws over players: every open case's account at its level, and every watched account.
 * @param {(path: string, body?: object) => Promise<any>} call
 */
export async function staffTags(call) {
  const [cases, watch, settings] = await Promise.all([call('/v1/staff/cases', { poll: true }), call('/v1/staff/watch', { poll: true }), call('/v1/staff/settings', { poll: true })]);
  const list = [];
  for (const each of cases.ok ? (cases.data.cases ?? []) : []) if (each?.target) list.push({ sub: each.target, level: each.level ?? null, why: String(each.why ?? '').slice(0, 80), watch: false });
  for (const each of watch.ok ? (watch.data.watch ?? watch.data.list ?? []) : []) if (each?.target) list.push({ sub: each.target, level: null, why: '', watch: true });
  const kept = settings.ok ? (settings.data.settings ?? settings.data) : {};
  return { dist: kept?.dist, esp: kept?.esp !== false, lines: kept?.lines !== false, list };
}

/**
 * Open the bridge. `call` asks a staff route on the panel's session. Answers `send(said, tab)` to speak to game
 * pages (every one, or one tab), `on(word, fn)` to hear a word, `tabs()` the game pages now bridged, and `close()`.
 * @param {{ call: (path: string, body?: object) => Promise<any>, Channel?: any, storage?: any, now?: () => number }} io
 */
export function createPanelBridge({ call, Channel = globalThis.BroadcastChannel, storage = null, now = () => Date.now() }) {
  if (typeof Channel !== 'function') return null;
  const channel = new Channel(STAFF_CHANNEL);
  /** @type {Map<string, Set<(said: any, tab: string) => void>>} */
  const ears = new Map();
  const tabs = new Set();
  let tags = /** @type {{ at: number, said: any }|null} */ (null);
  const send = (/** @type {object} */ said, /** @type {string|null} */ tab = null) => channel.postMessage({ to: 'game', tab, said });
  try {
    storage?.setItem?.(STAFF_BRIDGE_KEY, '1');
  } catch {
    /* a game page then starts its bridge only where its address asks */
  }

  channel.onmessage = async (/** @type {any} */ event) => {
    const word = event?.data;
    const said = word?.said;
    if (word?.to !== 'panel' || !said || typeof said.dfoStaff !== 'string') return;
    if (said.dfoStaff === 'bridge') {
      if (said.on) tabs.add(word.tab);
      else tabs.delete(word.tab);
    } else if (said.dfoStaff === 'token' && !('tok' in said)) {
      const minted = await call('/v1/staff/follow', { sub: said.sub, room: said.room ?? null });
      send({ dfoStaff: 'token', sub: said.sub, room: said.room, tok: minted.ok ? minted.data.token : null }, word.tab);
    } else if (said.dfoStaff === 'hide' && !('ok' in said)) {
      const done = await call('/v1/staff/hide', { on: said.on === true });
      send({ dfoStaff: 'hide', on: said.on === true, ok: done.ok }, word.tab);
      if (done.ok) send({ dfoStaff: 'relink' });
    } else if (said.dfoStaff === 'tags?') {
      if (!tags || now() - tags.at > TAGS_KEPT_MS) tags = { at: now(), said: await staffTags(call) };
      send({ dfoStaff: 'tags', ...tags.said }, word.tab);
    }
    for (const fn of ears.get(said.dfoStaff) ?? []) fn(said, word.tab);
  };

  return {
    send,
    /** @param {string} word @param {(said: any, tab: string) => void} fn */
    on(word, fn) {
      if (!ears.has(word)) ears.set(word, new Set());
      ears.get(word)?.add(fn);
      return () => ears.get(word)?.delete(fn);
    },
    tabs: () => [...tabs],
    close() {
      try {
        storage?.removeItem?.(STAFF_BRIDGE_KEY);
      } catch {
        /* nothing was kept */
      }
      channel.close();
    },
  };
}
