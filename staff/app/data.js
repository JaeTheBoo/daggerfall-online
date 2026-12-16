// The page's reads of the account service: where they go, how the service's gate is heard, and the made-up
// answers that stand in when the page is asked for them. The gate is the service's; this only reacts to it.
import { serviceOf, localServiceOf, isLocalHost, ask, SERVICE_KEY } from './session.js';
import { mockAnswer } from './mock.js';
import { seriesKeysQueries } from './model.js';

/** The most events one read asks for, and the most reads one loading makes of them. */
export const EVENTS_A_READ = 500;
export const EVENT_READS_MOST = 4;

/** What an answer says of the gate: `open`, `signin` (no staff session the service holds, or Discord no longer
 *  vouches for the role: a new sign-in mends both), `staff` (not an Admin), `none` (the service has no such route),
 *  `offline`, or `error`. */
export function gateOf(res) {
  if (res?.ok) return 'open';
  if (res?.status === 401 || res?.error === 'auth' || res?.error === 'staff-session' || res?.error === 'discord-again') return 'signin';
  if (res?.status === 403) return 'staff';
  if (res?.status === 404) return 'none';
  return res?.error === 'offline' ? 'offline' : 'error';
}

/** A query's text from its names and values; an empty value is left out. */
export function queryOf(params) {
  const q = new URLSearchParams();
  for (const [k, v] of Object.entries(params ?? {})) if (v != null && v !== '') q.set(k, String(v));
  const s = q.toString();
  return s ? `?${s}` : '';
}

/** Whether this device keeps a service's address of its own. */
function keepsService(storage) {
  try {
    return !!storage?.getItem?.(SERVICE_KEY);
  } catch {
    return false;
  }
}

/**
 * The page's door to its data. Made-up answers stand in when the address asks (`?mock=1`), and on a developer's
 * own machine when no service was named or the one named does not answer: a local page never asks the public one.
 * Each read carries the tab's staff session (`staffSession`).
 * @param {{ fetch: typeof fetch, storage: any, location: any, staffSession?: () => string | null, now?: () => number }} deps
 */
export function createData({ fetch, storage, location, staffSession = () => null, now = () => Date.now() }) {
  const local = isLocalHost(location?.hostname);
  const pointed = localServiceOf(location);
  let asked = false;
  try {
    asked = new URLSearchParams(location?.search ?? '').get('mock') === '1';
  } catch {
    asked = false;
  }
  let mock = asked || (local && !pointed && !keepsService(storage));
  const base = pointed ?? serviceOf(storage);
  let answered = false;
  return {
    base,
    mock: () => mock,
    signedIn: () => mock || !!staffSession(),
    /** One read. @param {string} path @param {Record<string, any>} [params] */
    async get(path, params = {}) {
      if (mock) return mockAnswer(path, params, now());
      const session = staffSession();
      if (!session) return { ok: false, error: 'auth', status: 401 };
      const res = await ask({ fetch, base, staff: session }, `${path}${queryOf(params)}`);
      if (res.ok) answered = true;
      else if (local && !answered && res.error === 'offline') {
        mock = true;
        return mockAnswer(path, params, now());
      }
      return res;
    },
  };
}

/** The events of a window, newest first, read a page at a time up to the page's bound; `more` says some were left. */
export async function loadEvents(data, { from, to, c = null, r = null }) {
  const ev = [];
  let before = null;
  let more = false;
  for (let i = 0; i < EVENT_READS_MOST; i++) {
    const res = await data.get('/v1/metrics/events', { from, to, c, r, before, limit: EVENTS_A_READ });
    if (!res.ok) return i ? { ok: true, ev, more: true } : res;
    const got = Array.isArray(res.data?.ev) ? res.data.ev : [];
    ev.push(...got);
    more = !!res.data?.more && got.length > 0;
    if (!more) break;
    before = got[got.length - 1].id;
  }
  return { ok: true, ev, more };
}

/**
 * The counters of a window, read a few families at a time and joined. A read the service refuses costs its own
 * families' graphs and no other's; with every read refused, the first refusal is the answer.
 */
export async function loadSeries(data, win) {
  const reads = await Promise.all(seriesKeysQueries().map((keys) => data.get('/v1/metrics/series', { from: win.from, to: win.to, step: win.step, keys })));
  const good = reads.filter((r) => r.ok);
  if (!good.length) return reads[0];
  return { ...good[0], data: { ...good[0].data, keys: Object.assign({}, ...good.map((r) => r.data?.keys ?? {})) }, short: good.length < reads.length };
}

/** Everything the Metrics tab shows for a window: the head, the counters, the rooms and the events. */
export async function loadWindow(data, win, filter = {}) {
  const [now, series, rooms, events] = await Promise.all([
    data.get('/v1/metrics/now'),
    loadSeries(data, win),
    data.get('/v1/metrics/rooms', { from: win.from, to: win.to }),
    loadEvents(data, { from: win.from, to: win.to, c: filter.c, r: filter.r }),
  ]);
  const bad = [now, series, rooms, events].find((r) => !r.ok);
  if (bad) return { ok: false, gate: gateOf(bad), error: bad.error };
  return {
    ok: true,
    now: now.data,
    keys: series.data?.keys ?? {},
    rooms: Array.isArray(rooms.data?.rooms) ? rooms.data.rooms : [],
    events: events.ev,
    more: events.more,
  };
}
