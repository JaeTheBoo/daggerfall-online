// @ts-check
// A wagon rider's free seat (systems/travel/journeyAct.js). A leader's home that keeps a journey with riders aboard
// (`rd`) tells the hub where it went. A rider's home asks the hub once whether a member of the rider's relay party
// journeyed there within JOURNEY_RIDE_MS, and only then hands the judge `rp` (homeActs.js actArgs). The hub keeps each
// account's last such journey in memory for that long: a hub that restarts forgets them, and the rider pays the map's
// fare. Each journey costs one internal call, off the room tick; a slow hub holds the home's queue JOURNEY_HUB_MS.
import { SOCIAL_ROOM } from '../../src/net/wire.js';
import { JOURNEY_RIDE_MS, JOURNEY_WAYS } from '../../src/net/realm/actKinds.js';

/** The hub's doors: a leader's journey told, and a rider's home asking. */
export const JOURNEY_LED_PATH = '/internal/journey/led';
export const JOURNEY_RODE_PATH = '/internal/journey/rode';
/** How long a home waits on the hub. */
export const JOURNEY_HUB_MS = 1500;

const json = (/** @type {unknown} */ body, status = 200) =>
  new Response(JSON.stringify(body), { status, headers: { 'content-type': 'application/json' } });
const account = (/** @type {unknown} */ a) => typeof a === 'string' && a.length > 0 && a.length <= 128;
const pair = (/** @type {unknown} */ v) => Array.isArray(v) && v.length === 2 && v.every((n) => Number.isSafeInteger(n));

/** @type {WeakMap<object, Map<string, { to: string, at: number }>>} each hub's journeys led, by account */
const ledBy = new WeakMap();

/**
 * The hub's half: a journey told (`led`) is kept for JOURNEY_RIDE_MS; an ask (`rode`) answers whether a member of the
 * asker's party other than the asker told one to the same pixel within that time.
 * @param {any} room the hub's Room (index.js) @param {string} path @param {Request} request @param {number} [now]
 */
export async function journeyHubInternal(room, path, request, now = Date.now()) {
  const body = await request.json().catch(() => null);
  if (!account(body?.a) || !pair(body?.to)) return json({ error: 'ask' }, 400);
  let led = ledBy.get(room);
  if (!led) ledBy.set(room, (led = new Map()));
  for (const [a, j] of led) if (now - j.at > JOURNEY_RIDE_MS) led.delete(a);
  const to = `${body.to[0]},${body.to[1]}`;
  if (path === JOURNEY_LED_PATH) {
    led.set(body.a, { to, at: now });
    return json({ ok: true });
  }
  const rec = await room._acct(body.a);
  const party = rec ? (await room._myParty(body.a, rec, now))[0] : null;
  const members = Array.isArray(party?.members) ? party.members : [];
  const rode = members.some((/** @type {unknown} */ m) => typeof m === 'string' && m !== body.a && led.get(m)?.to === to);
  return json({ ok: true, rode });
}

/** A home's call to the hub. @param {any} env @param {string} path @param {any} body */
export async function hubCall(env, path, body) {
  const rooms = env?.ROOMS;
  if (!rooms?.idFromName || !rooms?.get) return null;
  try {
    const res = await rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(
      new Request(`https://relay.internal${path}`, { method: 'POST', body: JSON.stringify(body), signal: AbortSignal.timeout(JOURNEY_HUB_MS) }),
    );
    return res?.ok ? await res.json() : null;
  } catch {
    return null;
  }
}

/**
 * A leader's journey kept, at the home of held character `h`: told the hub when riders sat in its wagon (`a.rd`), so
 * they ride free. @param {any} env @param {any} h @param {any} a the act's arguments as the judge read them
 */
export async function journeyLed(env, h, a) {
  if (a?.rd !== 1 || a.w === JOURNEY_WAYS.rider || !account(h?.player) || !pair(a.to)) return;
  await hubCall(env, JOURNEY_LED_PATH, { a: h.player, to: a.to });
}

/**
 * Whether a wagon rider's journey `m` rides free, at the home of held character `h`: the hub's word that a member of
 * its party led a journey there within JOURNEY_RIDE_MS. Any other journey asks nothing. @param {any} env @param {any} h @param {any} m
 */
export async function journeyRode(env, h, m) {
  if (m?.k !== 'journey' || m.a?.w !== JOURNEY_WAYS.rider || !account(h?.player) || !pair(m.a.to)) return false;
  return (await hubCall(env, JOURNEY_RODE_PATH, { a: h.player, to: m.a.to }))?.rode === true;
}
