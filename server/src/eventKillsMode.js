// @ts-check
// Who credits a world event's kills (src/net/eventKillLaw.js), as every room and the Worker's door read it: one
// setting, `eventKills`, which a developer sets at the hub or the deploy sets as the Worker's EVENT_KILLS.
import { eventKillsModeOf } from '../../src/net/eventKillLaw.js';
import { RELAY_CFG_TTL_MS, RELAY_INTERNAL_CFG, relayCfgValue } from '../../src/net/relayCfg.js';
import { SOCIAL_ROOM } from './relay.js';

/** How long the hub is waited on for the settings, ms. */
const CFG_ASK_MS = 2_000;
/** The relay's settings as the hub last said them to this isolate, when they were last asked, and that ask. */
let held = { at: -Infinity, cfg: /** @type {any} */ (null), ask: /** @type {Promise<void>|null} */ (null) };
/** The settings forgotten, so the next read asks the hub again. */
export const eventKillsForget = () => {
  held = { at: -Infinity, cfg: null, ask: null };
};

/**
 * Who credits a world event's kills now: the hub's `eventKills`, else the Worker's EVENT_KILLS, else `page`. The
 * hub is asked again once RELAY_CFG_TTL_MS has passed. An isolate that has heard nothing yet waits for that first
 * answer, so its first word is not judged by a var the hub stands over. @param {any} env
 */
export async function eventKillsMode(env, now = Date.now()) {
  const rooms = env?.ROOMS;
  if (now - held.at >= RELAY_CFG_TTL_MS && rooms?.idFromName && rooms?.get) {
    held.at = now;
    held.ask = Promise.resolve()
      .then(() => rooms.get(rooms.idFromName(SOCIAL_ROOM)).fetch(new Request(`https://relay.internal${RELAY_INTERNAL_CFG}`, { signal: AbortSignal.timeout(CFG_ASK_MS) })))
      .then((/** @type {any} */ res) => (res?.ok ? res.json() : null))
      .then((/** @type {any} */ v) => {
        if (v && typeof v === 'object' && !Array.isArray(v)) held.cfg = v;
      })
      .catch((/** @type {any} */ e) => console.warn('[event kills] the hub did not say the settings', e?.message ?? e));
  }
  // every read before the first answer waits on that one ask
  if (held.cfg === null && held.ask) await held.ask;
  return eventKillsModeOf(relayCfgValue(held.cfg, env, 'eventKills'));
}
