// @ts-check
// The world's door to a realm character's home (systems/realmHome.js), behind the page's switch. Off, which is the
// default, the boot joins and the page writes its own save, as it always has. On, the boot says hello to the
// character's home on the relay and the session sends its checkpoints there. A page with homes on never joins a
// character a home holds, since a join takes a new lease and fences the home.
import { openRealmBoot as joinBoot, createRealmSession as joinSession } from '../systems/realmSaves.js';
import { openHomeBoot } from '../systems/realmHome.js';
import { createRollTracker as rollTracker, rollDoorLent } from '../net/npcRollTracker.js';
import { relayUrl } from '../net/wire.js';
import { DEFAULT_SERVER } from '../net/online.js';
import { getPref } from '../systems/uiPrefs.js';

/** The page's switch: `?charhome=1` on the boot's address. The beta's page sets it beside its relay. */
export const CHAR_HOME_PARAM = 'charhome';
export const charHomeOn = (/** @type {URLSearchParams} */ params) => params?.get?.(CHAR_HOME_PARAM) === '1';

/** The relay this page plays on, as the world's sessions name it. */
export const realmRelayOf = (/** @type {URLSearchParams} */ params) =>
  relayUrl(params.get('server') || getPref('onlineServer') || DEFAULT_SERVER);

const bootParams = () => new URLSearchParams(globalThis.location?.search ?? '');

/** The home boots this page made, by the lease each answers, until the world asks for its session; then the sessions,
 *  by the same name, for the Roll. A home's boot names its lease after the page, so no join's lease is ever one. */
const homeBoots = new Map();
const homeSessions = new Map();

/**
 * The realm character's boot: through its home when the switch is on, else the join. Both answer the one shape
 * (realmSaves.js openRealmBoot); the home's adds `home(o)`, the session over its open socket.
 * @param {{ io: any, id: string }} at @param {{ params?: URLSearchParams, WS?: any }} [o]
 */
export async function openRealmBoot({ io, id }, { params = bootParams(), WS = globalThis.WebSocket } = {}) {
  if (!charHomeOn(params)) return joinBoot({ io, id });
  const boot = await openHomeBoot({ io, id, relay: realmRelayOf(params), WS });
  if (boot.ok) homeBoots.set(/** @type {any} */ (boot).lease, boot);
  return boot;
}

/**
 * The world's session over the booted character: the home's, over the socket its boot opened, for a home's boot; else
 * the realm session (realmSaves.js createRealmSession) under the join's lease.
 * @param {any} o
 */
export function createRealmSession(o) {
  const boot = homeBoots.get(o?.lease);
  if (!boot) return joinSession(o);
  homeBoots.delete(o.lease);
  const s = boot.home({ onLost: o.onLost });
  homeSessions.set(o.lease, s);
  return s;
}

/**
 * The Roll (net/npcRollTracker.js createRollTracker). Over a home's session, its calls that name the lease borrow the
 * home's.
 * @param {any} o
 */
export function createRollTracker(o) {
  const s = homeSessions.get(o?.lease?.());
  return rollTracker(s ? { ...o, io: rollDoorLent(o.io, s.borrow) } : o);
}
