// @ts-check
// The portals that stand open, kept on the hub (src/net/realm/leapLaw.js). A home whose character spent a stone tells
// the hub the pixel it stood in and the pixel the portal leads to. Any traveller may step through a portal another
// opened, so the home of one that lands with nothing else to explain it asks the hub whether a portal stood open from
// where it was to where it is. The hub keeps each for LEAP_PORTAL_MS in memory: a hub that restarts forgets them, and
// a landing through one of those is counted as a warp.
import { LEAP_PORTAL_MS, LEAP_NEAR_PX, leapApart, leapPixelOk } from '../../src/net/realm/leapLaw.js';
import { hubCall } from './journeyRide.js';

/** The hub's doors: a portal opened, told by its opener's home, and a traveller's home asking. */
export const PORTAL_OPENED_PATH = '/internal/portal/opened';
export const PORTAL_THROUGH_PATH = '/internal/portal/through';
/** The most portals the hub keeps, the newest. */
export const PORTALS_MAX = 512;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });

/** @type {WeakMap<object, { o: [number, number], to: [number, number], at: number }[]>} each hub's open portals */
const openOn = new WeakMap();

/**
 * The hub's half: a portal told (`opened`) is kept for LEAP_PORTAL_MS; an ask (`through`) answers whether one stands
 * open from within LEAP_NEAR_PX of `o` to within LEAP_NEAR_PX of `to`.
 * @param {any} room the hub's Room (index.js) @param {string} path @param {Request} request @param {number} [now]
 */
export async function portalHubInternal(room, path, request, now = Date.now()) {
  const body = await request.json().catch(() => null);
  if (!leapPixelOk(body?.o) || !leapPixelOk(body?.to)) return json({ error: 'ask' }, 400);
  const open = (openOn.get(room) ?? []).filter((g) => now - g.at <= LEAP_PORTAL_MS);
  if (path === PORTAL_OPENED_PATH) open.push({ o: [body.o[0], body.o[1]], to: [body.to[0], body.to[1]], at: now });
  openOn.set(room, open.slice(-PORTALS_MAX));
  if (path === PORTAL_OPENED_PATH) return json({ ok: true });
  const near = (/** @type {number[]} */ a, /** @type {number[]} */ b) => leapApart(a, b) <= LEAP_NEAR_PX;
  return json({ ok: true, through: open.some((g) => near(g.o, body.o) && near(g.to, body.to)) });
}

/** A portal opened from pixel `o` to pixel `to`, told to the hub. @param {any} env @param {number[]} o @param {number[]} to */
export const portalOpened = (env, o, to) => hubCall(env, PORTAL_OPENED_PATH, { o, to });
/** Whether the hub holds a portal open from pixel `o` to pixel `to`. @param {any} env @param {number[]} o @param {number[]} to */
export const portalThrough = async (env, o, to) => (await hubCall(env, PORTAL_THROUGH_PATH, { o, to }))?.through === true;
