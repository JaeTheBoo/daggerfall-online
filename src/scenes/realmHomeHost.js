// @ts-check
// The world's door to a realm character's home (systems/realmHome.js), behind the page's switch. Off, which is the
// default, the boot joins and the page writes its own save, as it always has. On, the boot says hello to the
// character's home on the relay and the session sends its checkpoints there. A page with homes on never joins a
// character a home holds, since a join takes a new lease and fences the home.
import { openRealmBoot as joinBoot } from '../systems/realmSaves.js';
import { openHomeBoot } from '../systems/realmHome.js';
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

/**
 * The realm character's boot: through its home when the switch is on, else the join. Both answer the one shape
 * (realmSaves.js openRealmBoot); the home's adds `home(o)`, the session over its open socket.
 * @param {{ io: any, id: string }} at @param {{ params?: URLSearchParams, WS?: any }} [o]
 */
export function openRealmBoot({ io, id }, { params = bootParams(), WS = globalThis.WebSocket } = {}) {
  if (!charHomeOn(params)) return joinBoot({ io, id });
  return openHomeBoot({ io, id, relay: realmRelayOf(params), WS });
}
